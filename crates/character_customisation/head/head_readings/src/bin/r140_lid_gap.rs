//! Reading 140, the gap between the lids and the eyeball. On our heads the lid's margin can stand off the eyeball, so that a ledge
//! with a shadow under it shows where the white meets the lid.
//!
//! The reading draws each eye as viewer 2 draws it: the skin without the faces that the upper lid piece hides, the upper lid piece
//! (`head_eyes::piece`, with the viewer's settings, without its lash strip) and the eyeball. The eyeball is a sphere, or the pushed
//! eyeball of `head_eyes::ball` when the build has a folder of pushes. Each eye is a depth map with pixels of PX (0.05 mm), seen from
//! the front and from 35 degrees to each side, turned about the eyeball's centre. The visible white is the largest patch of pixels
//! where the eyeball is the front-most surface. The lid margin is every pixel next to that patch where the lid is front-most. The
//! lid is skin or piece whose corners lie within LID_MM (6 mm) of the eyeball's surface, so a nose or a brow in front of the eye is
//! not taken for a lid. At a margin pixel, the gap is the least air, along the line of sight, between the eyeball and the lid surface
//! nearest in front of it, over the lid within RIM (0.3 mm) of the pixel. So a lid whose rounded edge lies on the eyeball reads no gap,
//! and a lid whose margin stands off the eyeball reads how far it stands off. Where the eyeball does not reach behind a margin pixel, the opening reaches past
//! the eyeball's outline, and the gap is how far the skin seen there lies in front of or behind the white next to it.
//!
//! An eye's value in a view is the mean gap along its margin (mm). A head's value is the larger of each eye's values over the three
//! views, averaged over both eyes. A head is flagged when its value is over MARK (0.25 mm). The output also gives, per head, the share
//! of the margin where the gap is over WIDE (0.5 mm), in the view where it is largest, and the mean gap on four parts of the margin:
//! the upper lid, the lower lid, the inner corner and the outer corner. A margin pixel's part is read from its direction from the
//! visible white's centre: within 35 degrees of level it belongs to a corner, otherwise to the lid above or below.
//!
//! Usage: `r140_lid_gap <label=set dir[:push dir]> ...`. A set dir holds `<head>.bin` and `values.json`, whose `start` names the bases
//! (the upper lid piece is rigged on their `base.bin`, as in the viewer). The push dir holds `<head>.bin` pushes. Env `OUT` (json of
//! the values, the flagged heads and the parts), `MARK`, `WIDE`, `HEADS` (a comma list), `DUMP` (a folder: each head's margin pixels
//! as lines of eye, view, x, y, gap and part).

#[path = "mouth_a_common/mod.rs"]
#[allow(dead_code)]
mod common;

use common::*;
use head_eyes::ball;
use head_eyes::piece::{build, EyeEdge, LidRig, Settings};
use head_readings::io;
use std::path::{Path, PathBuf};

const BALL_MM: f64 = 12.3;
const RING_MM: f64 = 6.907;
const PX: f64 = 0.05;
const HALF: f64 = 24.0;
/// How far round a margin pixel the lid's underside is looked for, in mm.
const RIM: f64 = 0.3;
/// How far from the eyeball's surface a triangle may lie to count as lid.
const LID_MM: f64 = 6.0;
/// The most a margin pixel's gap counts, in mm.
const CAP: f64 = 5.0;
const VIEWS: [f64; 3] = [0.0, 35.0, -35.0];
const PARTS: [&str; 4] = ["upper", "lower", "inner corner", "outer corner"];

fn env_f64(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn len(a: P3) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

fn turn(q: P3, c: P3, yaw: f64) -> P3 {
    let (s, co) = yaw.to_radians().sin_cos();
    let d = sub(q, c);
    [co * d[0] + s * d[2], d[1], -s * d[0] + co * d[2]]
}

pub struct Eyes {
    pub edges: Vec<EyeEdge>,
    pub tris: Vec<[u32; 3]>,
}

fn eyes() -> Eyes {
    let lids = io::json(&data().join("lids/lid_edges.json"));
    let u = |v: &serde_json::Value| v.as_u64().unwrap() as u32;
    let edges = ["L", "R"]
        .iter()
        .map(|k| {
            let e = &lids["eyes"][*k];
            EyeEdge {
                edge: e["edge"].as_array().unwrap().iter().map(u).collect(),
                upper: e["lid"].as_array().unwrap().iter().map(|v| v.as_str() == Some("upper")).collect(),
                inner_corner: u(&e["inner_corner"]),
                outer_corner: u(&e["outer_corner"]),
                centre: e["eyeball_centre_vertices"].as_array().unwrap().iter().map(u).collect(),
                temple_plus_x: e["temple_is_plus_x"].as_bool().unwrap(),
            }
        })
        .collect();
    let tris = io::u32s(&data().join("sliders/web/triangles.bin")).as_chunks::<3>().0.to_vec();
    Eyes { edges, tris }
}

/// A depth map: per pixel, the front-most depth of the lids and of the eyeball, and the depth of the lid surface nearest in front of
/// the eyeball. The eyeball must be drawn first.
struct Map {
    n: usize,
    z: Vec<f64>,
    ball: Vec<f64>,
    near: Vec<f64>,
    /// whether the front-most lid surface lies near the eyeball (`LID_MM`), and not a nose or brow in front of the eye
    lid: Vec<bool>,
}

impl Map {
    fn new() -> Map {
        let n = (2.0 * HALF / PX) as usize;
        Map { n, z: vec![f64::NEG_INFINITY; n * n], ball: vec![f64::NEG_INFINITY; n * n], near: vec![f64::INFINITY; n * n], lid: vec![false; n * n] }
    }

    fn tri(&mut self, a: P3, b: P3, c: P3, is_ball: bool, is_lid: bool) {
        let n = self.n;
        let (x0, x1) = (a[0].min(b[0]).min(c[0]), a[0].max(b[0]).max(c[0]));
        let (y0, y1) = (a[1].min(b[1]).min(c[1]), a[1].max(b[1]).max(c[1]));
        if x1 < -HALF || x0 > HALF || y1 < -HALF || y0 > HALF {
            return;
        }
        let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if den.abs() < 1e-14 {
            return;
        }
        let i0 = ((x0 + HALF) / PX).floor().max(0.0) as usize;
        let i1 = (((x1 + HALF) / PX).ceil() as usize).min(n - 1);
        let j0 = ((y0 + HALF) / PX).floor().max(0.0) as usize;
        let j1 = (((y1 + HALF) / PX).ceil() as usize).min(n - 1);
        for j in j0..=j1 {
            let y = -HALF + (j as f64 + 0.5) * PX;
            for i in i0..=i1 {
                let x = -HALF + (i as f64 + 0.5) * PX;
                let w0 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
                let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
                let w2 = 1.0 - w0 - w1;
                if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                    let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                    let s = j * n + i;
                    if is_ball {
                        self.ball[s] = self.ball[s].max(z);
                    } else {
                        if z > self.z[s] {
                            self.z[s] = z;
                            self.lid[s] = is_lid;
                        }
                        if is_lid && z > self.ball[s] && z < self.near[s] {
                            self.near[s] = z;
                        }
                    }
                }
            }
        }
    }
}

/// One margin pixel: eye, view, x, y, gap (mm) and part.
type Hit = (usize, usize, f64, f64, f64, usize);

/// The margin pixels of one head. `p` is the head in metres, `lift` the stored pushes or none.
fn read(ey: &Eyes, rig: &LidRig, fr: &Frame, p: &[P3], lift: &Option<[Vec<i16>; 2]>) -> Vec<Hit> {
    let pieces = build(rig, p, &Settings::default());
    let mut hidden = vec![false; ey.tris.len()];
    for pc in &pieces {
        for &f in &pc.hidden_faces {
            hidden[f as usize] = true;
        }
    }
    let q: Vec<P3> = p.iter().map(|x| fr.local(*x)).collect();
    let piece_tris: Vec<[P3; 3]> = pieces
        .iter()
        .flat_map(|pc| pc.triangles.iter().map(|t| t.map(|v| { let a = pc.positions[v as usize]; fr.local([a[0] as f64, a[1] as f64, a[2] as f64]) })))
        .collect();
    let mut out = Vec::new();
    for (e, ed) in ey.edges.iter().enumerate() {
        let k = ed.centre.len() as f64;
        let c = ed.centre.iter().fold([0.0; 3], |s, &v| { let x = q[v as usize]; [s[0] + x[0] / k, s[1] + x[1] / k, s[2] + x[2] / k] });
        let spread = (ed.centre.iter().map(|&v| len(sub(q[v as usize], c)).powi(2)).sum::<f64>() / k).sqrt();
        let r = BALL_MM * spread / RING_MM;
        // the pushed eyeball, made in metres round the eyeball as the viewer makes it, then taken to the head frame
        let ball_pts: Option<Vec<P3>> = lift.as_ref().map(|l| {
            let cm = ed.centre.iter().fold([0.0; 3], |s, &v| { let x = p[v as usize]; [s[0] + x[0] / k, s[1] + x[1] / k, s[2] + x[2] / k] });
            let rm = head_eyes::piece::eyeball_radius(p, &ed.centre) / 1000.0;
            ball::points(cm, rm, &l[e]).iter().map(|x| fr.local(*x)).collect()
        });
        let ball_tris = ball::triangles();
        // the inner corner lies toward the other eye
        let inner_sign = if c[0] > 0.0 { -1.0 } else { 1.0 };
        for (vi, &yaw) in VIEWS.iter().enumerate() {
            let mut m = Map::new();
            let t = |x: P3| turn(x, c, yaw);
            match &ball_pts {
                Some(bp) => {
                    for tr in &ball_tris {
                        m.tri(t(bp[tr[0] as usize]), t(bp[tr[1] as usize]), t(bp[tr[2] as usize]), true, false);
                    }
                }
                None => {
                    for j in 0..m.n {
                        let y = -HALF + (j as f64 + 0.5) * PX;
                        for i in 0..m.n {
                            let x = -HALF + (i as f64 + 0.5) * PX;
                            let d2 = x * x + y * y;
                            if d2 < r * r {
                                m.ball[j * m.n + i] = (r * r - d2).sqrt();
                            }
                        }
                    }
                }
            }
            for (ti, tr) in ey.tris.iter().enumerate() {
                if hidden[ti] {
                    continue;
                }
                let (a, b, cc) = (q[tr[0] as usize], q[tr[1] as usize], q[tr[2] as usize]);
                let lid = [a, b, cc].iter().all(|x| len(sub(*x, c)) < r + LID_MM);
                m.tri(t(a), t(b), t(cc), false, lid);
            }
            for tr in &piece_tris {
                m.tri(t(tr[0]), t(tr[1]), t(tr[2]), false, true);
            }
            let n = m.n;
            let white: Vec<bool> = (0..n * n).map(|i| m.ball[i].is_finite() && m.ball[i] > m.z[i]).collect();
            // the largest patch of white
            let mut label = vec![0u32; n * n];
            let (mut best, mut best_size, mut next) = (0u32, 0usize, 0u32);
            for s in 0..n * n {
                if !white[s] || label[s] != 0 {
                    continue;
                }
                next += 1;
                let (mut stack, mut size) = (vec![s], 0usize);
                label[s] = next;
                while let Some(v) = stack.pop() {
                    size += 1;
                    let (i, j) = (v % n, v / n);
                    for (di, dj) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
                        let (a, b) = (i as i64 + di, j as i64 + dj);
                        if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                            continue;
                        }
                        let w = b as usize * n + a as usize;
                        if white[w] && label[w] == 0 {
                            label[w] = next;
                            stack.push(w);
                        }
                    }
                }
                if size > best_size {
                    (best, best_size) = (next, size);
                }
            }
            if best_size == 0 {
                continue;
            }
            let (mut cx, mut cy) = (0.0, 0.0);
            for s in 0..n * n {
                if label[s] == best {
                    cx += (s % n) as f64;
                    cy += (s / n) as f64;
                }
            }
            cx = -HALF + (cx / best_size as f64 + 0.5) * PX;
            cy = -HALF + (cy / best_size as f64 + 0.5) * PX;
            for s in 0..n * n {
                if white[s] || !m.z[s].is_finite() || !m.lid[s] {
                    continue;
                }
                let (i, j) = (s % n, s / n);
                let mut behind = None;
                for (di, dj) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
                    let (a, b) = (i as i64 + di, j as i64 + dj);
                    if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                        continue;
                    }
                    let w = b as usize * n + a as usize;
                    if label[w] == best {
                        behind = Some(m.ball[w]);
                    }
                }
                let Some(nb) = behind else { continue };
                // the least air between the eyeball and the lid surface nearest in front of it, over the lid within RIM of this
                // pixel; past the eyeball's outline, the depth between the skin seen there and the white next to it
                let reach = (RIM / PX).round() as i64;
                let mut gap = f64::INFINITY;
                for dj in -reach..=reach {
                    for di in -reach..=reach {
                        let (a, b) = (i as i64 + di, j as i64 + dj);
                        if di * di + dj * dj > reach * reach || a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                            continue;
                        }
                        let t = b as usize * n + a as usize;
                        if !white[t] && m.lid[t] && m.ball[t].is_finite() && m.near[t].is_finite() {
                            gap = gap.min(m.near[t] - m.ball[t]);
                        }
                    }
                }
                if !gap.is_finite() {
                    gap = (m.z[s] - nb).abs();
                }
                let (x, y) = (-HALF + (i as f64 + 0.5) * PX, -HALF + (j as f64 + 0.5) * PX);
                let ang = (y - cy).atan2((x - cx) * inner_sign).to_degrees();
                let part = if ang.abs() > 145.0 {
                    3
                } else if ang.abs() < 35.0 {
                    2
                } else if ang > 0.0 {
                    0
                } else {
                    1
                };
                out.push((e, vi, x, y, gap.clamp(0.0, CAP), part));
            }
        }
    }
    out
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 }
}

fn main() {
    let mark = env_f64("MARK", 0.25);
    let wide = env_f64("WIDE", 0.5);
    let only: Option<Vec<String>> = std::env::var("HEADS").ok().map(|s| s.split(',').map(String::from).collect());
    let fr = Frame::load();
    let ey = eyes();
    let mut all = serde_json::Map::new();
    let mut flagged_all = serde_json::Map::new();
    let mut parts_all = serde_json::Map::new();
    let mut wide_all = serde_json::Map::new();
    for a in std::env::args().skip(1) {
        let (lab, spec) = labelled(&a);
        let spec = spec.to_string_lossy().to_string();
        let (d, lifts) = match spec.split_once(':') {
            Some((d, l)) => (PathBuf::from(d), Some(PathBuf::from(l))),
            None => (PathBuf::from(&spec), None),
        };
        let start = io::json(&d.join("values.json"))["start"].as_str().expect("values.json start").to_string();
        let base: Vec<P3> = io::f64s(&d.parent().unwrap().join(&start).join("base.bin")).as_chunks::<3>().0.to_vec();
        let rig = LidRig::new(&ey.tris, &base, &ey.edges);
        let (mut per, mut parts, mut wides, mut flags, mut vals) = (serde_json::Map::new(), serde_json::Map::new(), serde_json::Map::new(), Vec::new(), Vec::new());
        for h in heads() {
            if !d.join(format!("{h}.bin")).exists() || only.as_ref().is_some_and(|o| !o.contains(&h)) {
                continue;
            }
            let p: Vec<P3> = io::f32s(&d.join(format!("{h}.bin"))).as_chunks::<3>().0.iter().map(|c| [c[0] as f64, c[1] as f64, c[2] as f64]).collect();
            let lift = lifts.as_ref().map(|l: &PathBuf| ball::read(&std::fs::read(l.join(format!("{h}.bin"))).unwrap_or_else(|e| panic!("{}: {e}", l.display()))));
            let hits = read(&ey, &rig, &fr, &p, &lift);
            // per eye, the view with the largest mean gap
            let mut value = 0.0;
            let mut part_sum = [0.0f64; 4];
            let mut part_n = [0usize; 4];
            let mut wide_share = 0.0;
            for e in 0..2 {
                let (mut worst, mut worst_view) = (0.0f64, 0usize);
                for v in 0..3 {
                    let g: Vec<f64> = hits.iter().filter(|x| x.0 == e && x.1 == v).map(|x| x.4).collect();
                    let mg = mean(&g);
                    if mg > worst {
                        (worst, worst_view) = (mg, v);
                    }
                }
                value += worst / 2.0;
                let g: Vec<&Hit> = hits.iter().filter(|x| x.0 == e && x.1 == worst_view).collect();
                wide_share += g.iter().filter(|x| x.4 > wide).count() as f64 / g.len().max(1) as f64 / 2.0;
                for x in hits.iter().filter(|x| x.0 == e && x.1 == 0) {
                    part_sum[x.5] += x.4;
                    part_n[x.5] += 1;
                }
            }
            let pm: Vec<f64> = (0..4).map(|k| part_sum[k] / part_n[k].max(1) as f64).collect();
            if value > mark {
                flags.push(format!("{h} ({value:.2} mm)"));
            }
            if let Ok(dir) = std::env::var("DUMP") {
                let t: String = hits.iter().map(|(e, v, x, y, g, k)| format!("{e} {v} {x:.3} {y:.3} {g:.4} {k}\n")).collect();
                std::fs::write(Path::new(&dir).join(format!("{lab}_{h}.txt")), t).unwrap();
            }
            vals.push(value);
            per.insert(h.clone(), serde_json::json!(value));
            parts.insert(h.clone(), serde_json::json!(PARTS.iter().zip(&pm).map(|(k, v)| (k.to_string(), serde_json::json!(v))).collect::<serde_json::Map<_, _>>()));
            wides.insert(h.clone(), serde_json::json!(wide_share));
        }
        let pmed: Vec<String> = (0..4)
            .map(|k| {
                let v: Vec<f64> = parts.values().map(|x| x[PARTS[k]].as_f64().unwrap()).collect();
                format!("{} {:.2}", PARTS[k], median(&v))
            })
            .collect();
        let wmed: Vec<f64> = wides.values().map(|x| x.as_f64().unwrap()).collect();
        println!(
            "{lab}: the lid stands {:.2} mm off the eyeball on a typical head (front view by part: {}); {:.0}% of the margin over {wide} mm; {} heads flagged: {}",
            median(&vals),
            pmed.join(", "),
            100.0 * median(&wmed),
            flags.len(),
            flags.join(", ")
        );
        flagged_all.insert(lab.clone(), serde_json::json!(flags));
        all.insert(lab.clone(), serde_json::Value::Object(per));
        parts_all.insert(lab.clone(), serde_json::Value::Object(parts));
        wide_all.insert(lab, serde_json::Value::Object(wides));
    }
    if let Ok(path) = std::env::var("OUT") {
        let j = serde_json::json!({ "values": all, "flagged": flagged_all, "parts": parts_all, "wide_share": wide_all });
        std::fs::write(path, serde_json::to_string(&j).unwrap()).unwrap();
    }
}
