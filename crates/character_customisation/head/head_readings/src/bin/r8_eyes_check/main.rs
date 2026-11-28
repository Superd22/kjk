//! Reading 8, the eye check: is a head cross-eyed, or has its face moved? This is `eyes_check.py`.
//!
//! For each build (the page's eyeballs read by eyes_read.mjs, and the kit's build of the same page), per eye, in head-frame mm:
//! - off: the eye opening's centre against the eyeball's centre, across (positive toward the nose) and up. The opening is the skin's ring
//!   round the eyeball: the edges of only one skin triangle within 22 mm of its centre.
//! - aim: the eyeball's forward axis (its centre to the eye mesh's front pole, where the pupil is) against the head's forward axis, across
//!   (positive toward the nose) and up, in degrees.
//!
//! And per head, against the reference build (the first one given): the height change of the eye openings, the nose tip, the line between
//! the lips and the chin's bottom, in mm.
//!
//! A head is flagged when an eye's opening moved by more than LIMIT_MM (1.0) against the reference, an eye's aim moved by more than
//! LIMIT_DEG (2) degrees, or the eye openings moved up or down by more than LIMIT_MM.
//!
//! Usage: r8_eyes_check <label=eyes dir:build dir> ...   (the first is the reference)   env OUT (json of every reading)

mod base;
mod profile;

use base::*;
use head_readings::io;
use profile::{landmarks, profile};
use std::collections::HashMap;
use std::path::Path;

struct Skin {
    frame: Frame,
    tris: Vec<[usize; 3]>,
    bound: Vec<[usize; 2]>,
    opening: Vec<Vec<(usize, f64)>>,
}

#[derive(Clone)]
struct Side {
    ball: V3,
    ring: V3,
    off_in: f64,
    off_up: f64,
    aim_in: f64,
    aim_up: f64,
    ring_n: usize,
}

struct Head {
    left: Side,
    right: Side,
    /// nose tip, lip line, chin bottom and eye openings, in this order
    face: [Option<f64>; 4],
}

fn setup() -> Skin {
    let frame = Frame::new();
    let skin = skin();
    let tris: Vec<[usize; 3]> = tris()
        .into_iter()
        .filter(|t| t.iter().all(|&v| skin[v]))
        .collect();
    let mut count: HashMap<(usize, usize), usize> = HashMap::new();
    let mut order = Vec::new();
    for t in &tris {
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let k = (t[a].min(t[b]), t[a].max(t[b]));
            let c = count.entry(k).or_insert_with(|| {
                order.push(k);
                0
            });
            *c += 1;
        }
    }
    let bound = order
        .into_iter()
        .filter(|k| count[k] == 1)
        .map(|k| [k.0, k.1])
        .collect();
    // the opening between the lips is the mean of the upper and lower edges of the lip paint's opening
    let (up, lo) = (anchors("OPENING_UPPER"), anchors("OPENING_LOWER"));
    let opening = up
        .iter()
        .zip(&lo)
        .map(|(u, l)| {
            u.iter()
                .map(|&(v, w)| (v, 0.5 * w))
                .chain(l.iter().map(|&(v, w)| (v, 0.5 * w)))
                .collect()
        })
        .collect();
    Skin {
        frame,
        tris,
        bound,
        opening,
    }
}

fn read(s: &Skin, eyes_dir: &Path, build_dir: &Path, h: &str) -> Head {
    let r = io::json(&eyes_dir.join(format!("{h}.json")));
    let p = read_dir(&s.frame, build_dir, h);
    let w: Vec<V3> = r["eye"]
        .as_array()
        .unwrap()
        .chunks(3)
        .map(|c| [0, 1, 2].map(|i| c[i].as_f64().unwrap()))
        .collect();
    let mut sides: HashMap<&str, Side> = HashMap::new();
    for ball in r["balls"].as_array().unwrap() {
        let cw: V3 = [0, 1, 2].map(|i| ball["c"][i].as_f64().unwrap());
        let radius = ball["r"].as_f64().unwrap();
        let c = s.frame.local(cw);
        let (side, inward) = if c[0] > 0.0 {
            ("left", -1.0)
        } else {
            ("right", 1.0)
        };
        // the eye mesh is a plain sphere: its pupil is the front pole, where its vertex rings meet (the position repeated most often)
        let mut on: HashMap<[i64; 3], usize> = HashMap::new();
        for v in &w {
            if (norm(sub(*v, cw)) - radius).abs() < 2e-4 {
                *on.entry([0, 1, 2].map(|i| (v[i] * 1e6).round_ties_even() as i64))
                    .or_default() += 1;
            }
        }
        let mut u: Vec<([i64; 3], usize)> = on.into_iter().collect();
        u.sort();
        let mut by_count: Vec<usize> = (0..u.len()).collect();
        by_count.sort_by_key(|&i| std::cmp::Reverse(u[i].1));
        let poles: Vec<V3> = by_count
            .iter()
            .take(2)
            .map(|&i| s.frame.local(u[i].0.map(|x| x as f64 / 1e6)))
            .collect();
        let apex = if poles.len() == 2 && poles[1][2] > poles[0][2] {
            poles[1]
        } else {
            poles[0]
        };
        let d = sub(apex, c);
        let l = norm(d);
        let ax = d.map(|x| x / l);
        let mut ring: Vec<usize> = s
            .bound
            .iter()
            .filter(|e| norm(sub(p[e[0]], c)) < 22.0 && norm(sub(p[e[1]], c)) < 22.0)
            .flat_map(|e| [e[0], e[1]])
            .collect();
        ring.sort();
        ring.dedup();
        let mut rc = [0.0; 3];
        for &i in &ring {
            for k in 0..3 {
                rc[k] += p[i][k];
            }
        }
        rc = rc.map(|x| x / ring.len() as f64);
        sides.insert(
            side,
            Side {
                ball: c,
                ring: rc,
                off_in: inward * (rc[0] - c[0]),
                off_up: rc[1] - c[1],
                aim_in: (inward * ax[0]).atan2(ax[2]).to_degrees(),
                aim_up: ax[1].atan2(ax[2]).to_degrees(),
                ring_n: ring.len(),
            },
        );
    }
    let (left, right) = (
        sides.remove("left").expect("left eye"),
        sides.remove("right").expect("right eye"),
    );
    let (ys, z) = profile(&p, &s.tris);
    let line_y = s.opening[21].iter().map(|&(v, w)| w * p[v][1]).sum::<f64>();
    let lm = landmarks(&ys, &z, line_y);
    let face = [
        lm.nose_tip.map(|q| q[0]),
        lm.lip_line.map(|q| q[0]),
        lm.chin_bottom.map(|q| q[0]),
        Some((left.ring[1] + right.ring[1]) / 2.0),
    ];
    Head { left, right, face }
}

const FACE: [&str; 4] = ["nose tip", "lip line", "chin bottom", "eye openings"];

fn num(v: Option<f64>) -> String {
    v.map_or("null".to_string(), |x| format!("{x:?}"))
}

fn json_side(s: &Side) -> String {
    format!(
        "{{\"ball\": [{:?}, {:?}, {:?}], \"ring\": [{:?}, {:?}, {:?}], \"off_in\": {:?}, \"off_up\": {:?}, \"aim_in\": {:?}, \"aim_up\": {:?}, \"ring_n\": {}}}",
        s.ball[0],
        s.ball[1],
        s.ball[2],
        s.ring[0],
        s.ring[1],
        s.ring[2],
        s.off_in,
        s.off_up,
        s.aim_in,
        s.aim_up,
        s.ring_n
    )
}

/// numpy's median of the values that are not NaN (NaN when none is left).
fn nanmedian(v: &[f64]) -> f64 {
    let k: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    if k.is_empty() { f64::NAN } else { median(&k) }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let env_f = |k: &str, d: f64| {
        std::env::var(k)
            .map(|v| v.parse::<f64>().unwrap())
            .unwrap_or(d)
    };
    let (limit_mm, limit_deg) = (env_f("LIMIT_MM", 1.0), env_f("LIMIT_DEG", 2.0));
    let rows: Vec<(String, String, String)> = args
        .iter()
        .map(|a| {
            let (lab, d) = a.split_once('=').expect("label=eyes dir:build dir");
            let (e, b) = d.split_once(':').expect("eyes dir:build dir");
            (lab.to_string(), e.to_string(), b.to_string())
        })
        .collect();
    let s = setup();
    let hs = heads();
    let all: Vec<Vec<Head>> = rows
        .iter()
        .map(|(_, e, b)| {
            std::thread::scope(|sc| {
                let jobs: Vec<_> = hs
                    .iter()
                    .map(|h| sc.spawn(|| read(&s, Path::new(e), Path::new(b), h)))
                    .collect();
                jobs.into_iter().map(|j| j.join().unwrap()).collect()
            })
        })
        .collect();
    let ref_lab = &rows[0].0;
    for (ri, (lab, _, _)) in rows.iter().enumerate() {
        let r = &all[ri];
        let col = |f: fn(&Side) -> f64| -> Vec<f64> {
            r.iter().flat_map(|h| [f(&h.left), f(&h.right)]).collect()
        };
        println!(
            "{lab}: opening against eyeball, toward the nose {:+.2} mm, up {:+.2} mm; aim toward the nose {:+.1} deg, up {:+.1} deg (medians)",
            median(&col(|s| s.off_in)),
            median(&col(|s| s.off_up)),
            median(&col(|s| s.aim_in)),
            median(&col(|s| s.aim_up))
        );
        if ri == 0 {
            continue;
        }
        let mut flags = 0;
        for (hi, h) in hs.iter().enumerate() {
            let (a, b) = (&all[ri][hi], &all[0][hi]);
            let diff = |x: &Side, y: &Side| {
                [
                    x.off_in - y.off_in,
                    x.off_up - y.off_up,
                    x.aim_in - y.aim_in,
                    x.aim_up - y.aim_up,
                ]
            };
            let d = [diff(&a.left, &b.left), diff(&a.right, &b.right)];
            let fs: Vec<Option<f64>> = (0..4)
                .map(|n| a.face[n].zip(b.face[n]).map(|(x, y)| x - y))
                .collect();
            let bad = d.iter().any(|s| s[..2].iter().any(|x| x.abs() > limit_mm))
                || d.iter().any(|s| s[2..].iter().any(|x| x.abs() > limit_deg))
                || fs[3].unwrap().abs() > limit_mm;
            flags += bad as usize;
            if ["p_bastilah", "pmhc04", "pmha06"].contains(&h.as_str()) || bad {
                let face: Vec<String> = FACE
                    .iter()
                    .zip(&fs)
                    .map(|(n, v)| {
                        format!(
                            "{n} {}",
                            v.map_or("unread".to_string(), |x| format!("{x:+.1}"))
                        )
                    })
                    .collect();
                println!(
                    "  {h:<22}{} vs {ref_lab}: opening toward the nose L {:+.2} R {:+.2} mm, up L {:+.2} R {:+.2} mm; aim toward the nose L {:+.1} R {:+.1} deg; face height: {}",
                    if bad { " FLAG" } else { "     " },
                    d[0][0],
                    d[1][0],
                    d[0][1],
                    d[1][1],
                    d[0][2],
                    d[1][2],
                    face.join(", ")
                );
            }
        }
        // the shifts of the eye openings, the nose tip, the lip line and the chin's bottom
        let order = [3, 0, 1, 2];
        let sh: Vec<[f64; 4]> = (0..hs.len())
            .map(|hi| {
                order.map(|n| match (r[hi].face[n], all[0][hi].face[n]) {
                    (Some(x), Some(y)) => x - y,
                    _ => f64::NAN,
                })
            })
            .collect();
        let text: Vec<String> = order
            .iter()
            .enumerate()
            .map(|(i, &n)| {
                let col: Vec<f64> = sh.iter().map(|x| x[i]).collect();
                let big = col
                    .iter()
                    .filter(|x| !x.is_nan())
                    .map(|x| x.abs())
                    .fold(f64::NAN, f64::max);
                format!(
                    "{} {} ({})",
                    FACE[n],
                    format_args!("{:+.1}", nanmedian(&col)),
                    format_args!("{:.1}", big)
                )
            })
            .collect();
        println!(
            "  {flags} heads flagged; face height against {ref_lab}, median (largest): {}",
            text.join(", ")
        );
    }
    if let Ok(path) = std::env::var("OUT") {
        let mut labs = Vec::new();
        for (ri, (lab, _, _)) in rows.iter().enumerate() {
            let hj: Vec<String> = hs
                .iter()
                .enumerate()
                .map(|(hi, h)| {
                    let x = &all[ri][hi];
                    let face: Vec<String> = FACE
                        .iter()
                        .zip(&x.face)
                        .map(|(n, v)| format!("\"{n}\": {}", num(*v)))
                        .collect();
                    format!(
                        "\"{h}\": {{\"left\": {}, \"right\": {}, \"face\": {{{}}}}}",
                        json_side(&x.left),
                        json_side(&x.right),
                        face.join(", ")
                    )
                })
                .collect();
            labs.push(format!("\"{lab}\": {{{}}}", hj.join(", ")));
        }
        std::fs::write(&path, format!("{{{}}}", labs.join(", ")))
            .unwrap_or_else(|e| panic!("{path}: {e}"));
    }
}
