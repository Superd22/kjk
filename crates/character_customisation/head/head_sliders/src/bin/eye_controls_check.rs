//! How closely the eye opening's controls reproduce KOTOR's painted outlines.
//!
//! The opening is built in the eye's own frame: round KOTOR's eyeball's centre, on a sphere through KOTOR's painted outline. Each point
//! of the opening's edge is a direction from that centre, given by two angles: round the eyeball toward the temple (seen from above) and
//! up. The controls are:
//! - the inner corner's two angles (the inner corner's place round the eyeball and its height),
//! - the outer corner's two angles (how far back the corner reaches round the eyeball, and its height),
//! - each lid's height above the straight line between the corners at a quarter, half and three quarters of the way from the inner
//!   corner to the outer corner (inner, middle and outer).
//!
//! - each corner's roundness: how blunt the corner is. At 0 the lids meet in a point. Above 0 both lids open away from each other
//!   near the corner, as the square root of the distance from it, so the corner turns into a round end.
//!
//! A lid's height runs between those three points and the corners as a smooth curve (a cubic spline with Catmull-Rom slopes). The
//! command fits the twelve numbers of each eye to KOTOR's outline, and reports the distance between the two outlines in head-frame mm, both
//! in 3D and seen from the front.
//!
//! `eye_controls_check <out.json>` reads KOTOR's outlines (`top_face_v4_inputs/link8/targets_w`, traced by `kotor_white` from the white
//! of KOTOR's eyeball; `KOTOR_OUTLINES` names another folder) and `kballs_rim` (KOTOR's eyeballs) under `~/.claude/tools/likeness-fit-data`.
//! `link8/eye_exceptions.json` lists David's calls: a head in "not_learned" is fitted and written but left out of the summary, and on a
//! head in "inner_corner_broken" the inner quarter of each arch is left out of the fit.

#[path = "base_build/mesh.rs"]
#[allow(dead_code)]
mod mesh;

use mesh::*;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const SAMPLES: usize = 161;
/// The share of each arch from the inner corner that a head with a broken inner corner leaves out of its fit.
const INNER_SKIP: f64 = 0.25;

/// The twelve controls of one eye, in radians: inner corner (round, up), outer corner (round, up), upper lid's three heights, lower
/// lid's three heights, and the inner and outer corner's roundness.
type Controls = [f64; 12];
const N: usize = 12;

/// How far a corner's roundness opens a lid at share t from that corner: as the square root of t, fading to nothing at a quarter.
fn round(t: f64) -> f64 {
    if t >= 0.25 {
        0.0
    } else {
        let u = 1.0 - t / 0.25;
        t.sqrt() * u * u
    }
}

/// The height of a lid at share t from the inner corner, through 0 at both corners and the three heights at a quarter, a half and three
/// quarters.
fn lid(h: &[f64], t: f64) -> f64 {
    let y = [0.0, h[0], h[1], h[2], 0.0];
    let s = (t * 4.0).clamp(0.0, 4.0 - 1e-12);
    let i = s.floor() as usize;
    let f = s - i as f64;
    let m = |k: usize| -> f64 {
        if k == 0 {
            y[1] - y[0]
        } else if k == 4 {
            y[4] - y[3]
        } else {
            0.5 * (y[k + 1] - y[k - 1])
        }
    };
    let (f2, f3) = (f * f, f * f * f);
    (2.0 * f3 - 3.0 * f2 + 1.0) * y[i] + (f3 - 2.0 * f2 + f) * m(i) + (-2.0 * f3 + 3.0 * f2) * y[i + 1] + (f3 - f2) * m(i + 1)
}

/// The two arches (upper, lower) of the opening, as angles (round, up).
fn arches(c: &Controls, n: usize) -> [Vec<[f64; 2]>; 2] {
    let one = |h: &[f64], sign: f64| -> Vec<[f64; 2]> {
        (0..n)
            .map(|k| {
                let t = k as f64 / (n - 1) as f64;
                [c[0] + t * (c[2] - c[0]), c[1] + t * (c[3] - c[1]) + lid(h, t) + sign * (c[10] * round(t) + c[11] * round(1.0 - t))]
            })
            .collect()
    };
    [one(&c[4..7], 1.0), one(&c[7..10], -1.0)]
}

fn dir(a: [f64; 2]) -> P3 {
    [a[0].sin() * a[1].cos(), a[1].sin(), a[0].cos() * a[1].cos()]
}

fn angles(d: P3) -> [f64; 2] {
    [d[0].atan2(d[2]), d[1].atan2(d[0].hypot(d[2]))]
}

/// The distance from a point to a polyline.
fn to_line(p: P3, l: &[P3]) -> f64 {
    l.windows(2)
        .map(|w| {
            let e = sub(w[1], w[0]);
            let t = (dot(sub(p, w[0]), e) / dot(e, e).max(1e-30)).clamp(0.0, 1.0);
            norm(sub(p, add(w[0], scale(e, t))))
        })
        .fold(f64::MAX, f64::min)
}

/// The mean of both ways' mean distances between two outlines (each a pair of arches), and the largest distance either way.
fn gap(a: &[Vec<P3>; 2], b: &[Vec<P3>; 2]) -> (f64, f64) {
    let (mut s, mut n, mut mx) = (0.0, 0.0, 0.0f64);
    for (x, y) in [(a, b), (b, a)] {
        for k in 0..2 {
            for &p in &x[k] {
                let d = to_line(p, &y[k]);
                s += d;
                n += 1.0;
                mx = mx.max(d);
            }
        }
    }
    (s / n, mx)
}

fn flat(a: &[Vec<P3>; 2]) -> [Vec<P3>; 2] {
    a.clone().map(|l| l.into_iter().map(|p| [p[0], p[1], 0.0]).collect())
}

struct Eye {
    centre: P3,
    radius: f64,
    /// the painted outline, head-frame mm, with x toward the temple
    kotor: [Vec<P3>; 2],
    /// the share of each arch from the inner corner left out of the fit
    skip: f64,
}

impl Eye {
    fn build(&self, c: &Controls) -> [Vec<P3>; 2] {
        arches(c, SAMPLES).map(|l| l.into_iter().map(|a| add(self.centre, scale(dir(a), self.radius))).collect())
    }

    fn cost(&self, c: &Controls) -> f64 {
        let b = self.build(c);
        let from = (self.skip * (SAMPLES - 1) as f64).round() as usize;
        let (kt, bt) = (self.kotor.clone().map(|l| l[from..].to_vec()), b.map(|l| l[from..].to_vec()));
        let mut s = 0.0;
        for (x, y) in [(&kt, &bt), (&bt, &kt)] {
            for k in 0..2 {
                for &p in x[k].iter().step_by(4) {
                    s += to_line(p, &y[k]).powi(2);
                }
            }
        }
        s
    }

    /// The start: the corners from the outline's ends, the heights by least squares on each point's angles.
    fn start(&self) -> Controls {
        let ang = |p: P3| angles(sub(p, self.centre));
        let (i, o) = (ang(self.kotor[0][0]), ang(*self.kotor[0].last().unwrap()));
        let mut c: Controls = [i[0], i[1], o[0], o[1], 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        for k in 0..2 {
            // the spline is linear in its three heights: fit them on the basis of each height
            let mut ata = nalgebra::Matrix3::<f64>::zeros();
            let mut atb = nalgebra::Vector3::<f64>::zeros();
            for &p in &self.kotor[k] {
                let a = ang(p);
                let t = ((a[0] - i[0]) / (o[0] - i[0])).clamp(0.0, 1.0);
                let r = a[1] - (i[1] + t * (o[1] - i[1]));
                let basis = nalgebra::Vector3::from_fn(|j, _| {
                    let mut h = [0.0; 3];
                    h[j] = 1.0;
                    lid(&h, t)
                });
                ata += basis * basis.transpose();
                atb += basis * r;
            }
            let h = ata.try_inverse().map_or_else(nalgebra::Vector3::zeros, |m| m * atb);
            c[4 + 3 * k..7 + 3 * k].copy_from_slice(h.as_slice());
        }
        c
    }
}

/// Nelder-Mead on the twelve controls, restarted until it stops improving.
fn fit(e: &Eye) -> Controls {
    let mut x = e.start();
    let mut best = e.cost(&x);
    for _ in 0..6 {
        let y = simplex(e, x);
        let c = e.cost(&y);
        x = y;
        if c > best - 1e-9 {
            break;
        }
        best = c;
    }
    x
}

fn simplex(e: &Eye, x0: Controls) -> Controls {
    let mut pts: Vec<(Controls, f64)> = (0..=N)
        .map(|k| {
            let mut x = x0;
            if k > 0 {
                x[k - 1] += 0.02;
            }
            (x, e.cost(&x))
        })
        .collect();
    for _ in 0..6000 {
        pts.sort_by(|a, b| a.1.total_cmp(&b.1));
        if pts[N].1 - pts[0].1 < 1e-10 {
            break;
        }
        let mut mid = [0.0; N];
        for p in &pts[..N] {
            for j in 0..N {
                mid[j] += p.0[j] / N as f64;
            }
        }
        let along = |s: f64| -> Controls { std::array::from_fn(|j| mid[j] + s * (pts[N].0[j] - mid[j])) };
        let r = along(-1.0);
        let fr = e.cost(&r);
        if fr < pts[0].1 {
            let x = along(-2.0);
            let fx = e.cost(&x);
            pts[N] = if fx < fr { (x, fx) } else { (r, fr) };
        } else if fr < pts[N - 1].1 {
            pts[N] = (r, fr);
        } else {
            let x = along(if fr < pts[N].1 { -0.5 } else { 0.5 });
            let fx = e.cost(&x);
            if fx < pts[N].1.min(fr) {
                pts[N] = (x, fx);
            } else {
                let best = pts[0].0;
                for p in pts.iter_mut().skip(1) {
                    p.0 = std::array::from_fn(|j| best[j] + 0.5 * (p.0[j] - best[j]));
                    p.1 = e.cost(&p.0);
                }
            }
        }
    }
    pts.sort_by(|a, b| a.1.total_cmp(&b.1));
    pts[0].0
}

fn arr(v: &Value) -> P3 {
    [v[0].as_f64().unwrap(), v[1].as_f64().unwrap(), v[2].as_f64().unwrap()]
}

fn main() {
    let out = std::env::args().nth(1).expect("eye_controls_check <out.json>");
    let data = std::env::var("LIKENESS_DATA").map(PathBuf::from).unwrap_or_else(|_| Path::new(&std::env::var("HOME").unwrap()).join(".claude/tools/likeness-fit-data"));
    let input = data.join("sliders/input");
    let e = f64s(&input.join("base_eyes.bin"));
    let fr = Frame::new([[e[0], e[1], e[2]], [e[3], e[4], e[5]]]);
    let link8 = data.join("top_face_v4_inputs/link8");
    let outlines = std::env::var("KOTOR_OUTLINES").map(|o| o.trim_start_matches("top_face_v4_inputs/link8/").to_string()).unwrap_or_else(|_| "targets_w".into());
    let mut heads: Vec<String> = std::fs::read_dir(link8.join(&outlines)).unwrap().filter_map(|d| d.ok()?.file_name().into_string().ok()?.strip_suffix(".json").map(String::from)).collect();
    heads.sort();
    let exceptions: Value = serde_json::from_slice(&read_bytes(&link8.join("eye_exceptions.json"))).unwrap();
    let learned = |h: &str| exceptions["not_learned"].get(h).is_none();
    let mut all = serde_json::Map::new();
    let mut rows = Vec::new();
    for h in &heads {
        let ball_file = link8.join("kballs_rim").join(format!("{h}.json"));
        if !ball_file.exists() {
            continue;
        }
        let opening: Value = serde_json::from_slice(&read_bytes(&link8.join(&outlines).join(format!("{h}.json")))).unwrap();
        let balls: Value = serde_json::from_slice(&read_bytes(&ball_file)).unwrap();
        let mut eyes = serde_json::Map::new();
        for side in ["left", "right"] {
            let m = if side == "left" { 1.0 } else { -1.0 };
            let local = |p: P3| {
                let q = fr.local(p);
                [q[0] * m, q[1], q[2]]
            };
            let world = |q: P3| fr.world([q[0] * m, q[1], q[2]]);
            let kb = balls.as_array().unwrap().iter().find(|b| (b["centre"][0].as_f64().unwrap() > 0.0) == (m > 0.0)).unwrap();
            // the eye's frame: KOTOR's eyeball's own sphere when the outlines carry it, else link 8's
            let centre = opening[side].get("ball").map_or_else(|| local(arr(&kb["centre"])), |b| local(arr(&b["centre"])));
            let kotor = ["upper", "lower"].map(|l| opening[side][l].as_array().unwrap().iter().map(|p| local(arr(p))).collect::<Vec<P3>>());
            let radius = kotor.iter().flatten().map(|p| norm(sub(*p, centre))).sum::<f64>() / (2 * SAMPLES) as f64;
            let off_sphere = kotor.iter().flatten().map(|p| (norm(sub(*p, centre)) - radius).abs()).fold(0.0, f64::max);
            let skip = if exceptions["inner_corner_broken"].get(h.as_str()).is_some() { INNER_SKIP } else { 0.0 };
            let eye = Eye { centre, radius, kotor, skip };
            let c = fit(&eye);
            let b = eye.build(&c);
            let from = (skip * (SAMPLES - 1) as f64).round() as usize;
            let cut = |a: &[Vec<P3>; 2]| a.clone().map(|l| l[from..].to_vec());
            let (g3, m3) = gap(&cut(&eye.kotor), &cut(&b));
            let (g2, m2) = gap(&flat(&cut(&eye.kotor)), &flat(&cut(&b)));
            if learned(h) {
                rows.push((h.clone(), side, g3, m3, g2, m2, c));
            }
            let deg = |x: f64| x.to_degrees();
            eyes.insert(
                side.into(),
                json!({
                    "learned": learned(h), "inner_skipped": skip > 0.0, "mean_mm": g3, "max_mm": m3, "front_mean_mm": g2, "front_max_mm": m2, "radius_mm": radius, "off_sphere_mm": off_sphere,
                    "controls_deg": {
                        "inner_corner_round": deg(c[0]), "inner_corner_up": deg(c[1]), "outer_corner_round": deg(c[2]), "outer_corner_up": deg(c[3]),
                        "upper": [deg(c[4]), deg(c[5]), deg(c[6])], "lower": [deg(c[7]), deg(c[8]), deg(c[9])],
                        "inner_corner_roundness": deg(c[10]), "outer_corner_roundness": deg(c[11]),
                    },
                    "kotor": eye.kotor.iter().map(|l| l.iter().map(|q| world(*q)).collect::<Vec<_>>()).collect::<Vec<_>>(),
                    "fit": b.iter().map(|l| l.iter().map(|q| world(*q)).collect::<Vec<_>>()).collect::<Vec<_>>(),
                }),
            );
        }
        all.insert(h.clone(), Value::Object(eyes));
    }
    std::fs::write(&out, serde_json::to_vec(&Value::Object(all)).unwrap()).unwrap();
    rows.sort_by(|a, b| b.2.total_cmp(&a.2));
    let n = rows.len() as f64;
    println!("{} eyes; mean 3D gap {:.3} mm, mean front gap {:.3} mm", rows.len(), rows.iter().map(|r| r.2).sum::<f64>() / n, rows.iter().map(|r| r.4).sum::<f64>() / n);
    println!("worst eyes (head, side, mean 3D, max 3D, mean front, max front, outer corner round deg):");
    for r in rows.iter().take(15) {
        println!("  {} {} {:.3} {:.3} {:.3} {:.3} {:.1}", r.0, r.1, r.2, r.3, r.4, r.5, r.6[2].to_degrees());
    }
    let over: Vec<_> = rows.iter().filter(|r| r.2 > 0.3).map(|r| format!("{} {}", r.0, r.1)).collect();
    println!("eyes over 0.3 mm: {} {:?}", over.len(), over);
}
