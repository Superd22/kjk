//! Reading 136, the eyes' likeness to KOTOR's: each eye opening's place, width, height, tilt and the shape of its two lid lines.
//!
//! KOTOR paints its eye openings instead of modelling them. Their outlines are the upper and lower arches of
//! `top_face_v4_inputs/link8/targets/<head>.json`, which run from the inner corner to the outer corner. Ours is the skin's edge round
//! the eyeball on the 4,750 vertices (`lids/lid_edges.json`). Both are read in the head frame, in mm, and seen from the front (x and y).
//!
//! Per eye:
//! - `place`: how far the middle of our two corners lies from the middle of KOTOR's, in 3D.
//! - `width`: our corner-to-corner distance less KOTOR's.
//! - `height`: our largest gap between the lids, square to the corner line, less KOTOR's.
//! - `tilt`: the corner line's angle (the outer corner up is positive), ours less KOTOR's, in degrees.
//! - `upper` and `lower`: the lid line's shape. Each lid is laid on its eye's own corner line, scaled to a width of 1, and read at 19
//!   points from 5% to 95% of the way. The value is the root mean square of our height less KOTOR's at those points, times KOTOR's
//!   width. So it is a shape alone: an opening that is only too wide, too high or tilted reads 0.
//!
//! A head's value of each part is the mean over its two eyes of the size of the difference. A head misses when one part is past its
//! mark: place 1.5 mm, width 2 mm, height 1.5 mm, tilt 5 degrees, upper or lower 0.6 mm. The marks are env `PLACE`, `WIDTH`, `HEIGHT`,
//! `TILT` and `LID`. Kreia (`p_kreiah`) is read like the others.
//!
//! Usage: `r136_eye_likeness <label=builds dir> ...` (the folder that holds `<head>.bin`, 4,750 float32 positions in metres in the
//! kit's frame), env `OUT` (json of every value).

#[path = "top_a_common/mod.rs"]
mod common;

use common::{Frame, P3, data_dir, env_f64, median, read_heads};
use head_readings::io;
use std::fmt::Write as _;
use std::path::PathBuf;

const STEP: f64 = 0.1;

struct Opening {
    upper: Vec<P3>,
    lower: Vec<P3>,
}

#[derive(Clone, Copy, Default)]
struct Parts {
    gap: f64,
    upper: f64,
    lower: f64,
    place: f64,
    width: f64,
    height: f64,
    tilt: f64,
}

/// The opening seen from the front, as one closed outline: the upper lid from the inner corner to the outer corner, then the lower lid
/// back.
fn outline(o: &Opening) -> Vec<[f64; 2]> {
    o.upper.iter().chain(o.lower.iter().rev()).map(|p| [p[0], p[1]]).collect()
}

/// The area's centre, the major axis's angle from the head's x axis, and the extents along the major and minor axes.
fn moments(poly: &[[f64; 2]]) -> ([f64; 2], f64, f64, f64) {
    let n = poly.len();
    let (mut a, mut cx, mut cy) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let (p, q) = (poly[i], poly[(i + 1) % n]);
        let c = p[0] * q[1] - q[0] * p[1];
        a += c;
        cx += (p[0] + q[0]) * c;
        cy += (p[1] + q[1]) * c;
    }
    let c = [cx / (3.0 * a), cy / (3.0 * a)];
    let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let (p, q) = ([poly[i][0] - c[0], poly[i][1] - c[1]], [poly[(i + 1) % n][0] - c[0], poly[(i + 1) % n][1] - c[1]]);
        let k = p[0] * q[1] - q[0] * p[1];
        sxx += (p[1] * p[1] + p[1] * q[1] + q[1] * q[1]) * k;
        syy += (p[0] * p[0] + p[0] * q[0] + q[0] * q[0]) * k;
        sxy += (p[0] * q[1] + 2.0 * p[0] * p[1] + 2.0 * q[0] * q[1] + q[0] * p[1]) * k;
    }
    // the sums share a factor of 1/12 (1/24 for the product), and the outline's winding gives them the area's sign
    let sg = a.signum();
    let ang = 0.5 * (sg * sxy).atan2(sg * (syy - sxx));
    let (u, v) = ([ang.cos(), ang.sin()], [-ang.sin(), ang.cos()]);
    let ext = |d: [f64; 2]| {
        let t: Vec<f64> = poly.iter().map(|p| (p[0] - c[0]) * d[0] + (p[1] - c[1]) * d[1]).collect();
        t.iter().copied().fold(f64::MIN, f64::max) - t.iter().copied().fold(f64::MAX, f64::min)
    };
    (c, ang, ext(u), ext(v))
}

/// Points every STEP mm along a polyline.
fn dense(l: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut out = vec![l[0]];
    for w in l.windows(2) {
        let len = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        let k = (len / STEP).ceil().max(1.0) as usize;
        for j in 1..=k {
            let t = j as f64 / k as f64;
            out.push([w[0][0] + t * (w[1][0] - w[0][0]), w[0][1] + t * (w[1][1] - w[0][1])]);
        }
    }
    out
}

fn closest(p: [f64; 2], to: &[[f64; 2]]) -> f64 {
    to.iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, f64::min)
}

/// The mean distance between two lid lines, both ways round.
fn lid_gap(a: &[P3], b: &[P3]) -> f64 {
    let (a, b) = (dense(&a.iter().map(|p| [p[0], p[1]]).collect::<Vec<_>>()), dense(&b.iter().map(|p| [p[0], p[1]]).collect::<Vec<_>>()));
    let one = |x: &[[f64; 2]], y: &[[f64; 2]]| x.iter().map(|&p| closest(p, y)).sum::<f64>() / x.len() as f64;
    0.5 * (one(&a, &b) + one(&b, &a))
}

fn depth(o: &Opening) -> f64 {
    let all: Vec<&P3> = o.upper.iter().chain(&o.lower).collect();
    all.iter().map(|p| p[2]).sum::<f64>() / all.len() as f64
}

/// The tilt of the major axis, with the outer corner up positive. The head's left eye (x > 0) has its outer corner at larger x.
fn tilt(ang: f64, left: bool) -> f64 {
    let mut a = ang.to_degrees();
    while a > 90.0 {
        a -= 180.0;
    }
    while a < -90.0 {
        a += 180.0;
    }
    if left { a } else { -a }
}

fn compare(ours: &Opening, kotor: &Opening, left: bool) -> (Parts, [f64; 3]) {
    let (co, ao, wo, ho) = moments(&outline(ours));
    let (ck, ak, wk, hk) = moments(&outline(kotor));
    let dz = depth(ours) - depth(kotor);
    let (upper, lower) = (lid_gap(&ours.upper, &kotor.upper), lid_gap(&ours.lower, &kotor.lower));
    let parts = Parts {
        gap: 0.5 * (upper + lower),
        upper,
        lower,
        place: ((co[0] - ck[0]).powi(2) + (co[1] - ck[1]).powi(2) + dz * dz).sqrt(),
        width: wo - wk,
        height: ho - hk,
        tilt: tilt(ao, left) - tilt(ak, left),
    };
    (parts, [wk, hk, tilt(ak, left)])
}

fn main() {
    let (miss, broken) = (env_f64("MISS", 1.0), env_f64("BROKEN", 2.0));
    let marks = Parts {
        gap: miss,
        upper: miss,
        lower: miss,
        place: env_f64("PLACE", 1.5),
        width: env_f64("WIDTH", 2.0),
        height: env_f64("HEIGHT", 1.5),
        tilt: env_f64("TILT", 5.0),
    };
    let frame = Frame::head();
    let heads = read_heads();
    let lids = io::json(&data_dir().join("lids/lid_edges.json"));
    let pt = |v: &serde_json::Value| -> P3 { frame.local([v[0].as_f64().unwrap(), v[1].as_f64().unwrap(), v[2].as_f64().unwrap()]) };
    // our two eyes: the head's left eye (x > 0) is "L"
    let ours = |p: &[P3], key: &str| -> Opening {
        let e = &lids["eyes"][key];
        let ix = |k: &str| e[k].as_u64().unwrap() as usize;
        let (inner, outer) = (ix("inner_corner"), ix("outer_corner"));
        let mut by: [Vec<(f64, usize)>; 2] = [Vec::new(), Vec::new()];
        for ((v, l), s) in e["edge"].as_array().unwrap().iter().zip(e["lid"].as_array().unwrap()).zip(e["share_from_inner_corner"].as_array().unwrap()) {
            let v = v.as_u64().unwrap() as usize;
            if v != inner && v != outer {
                by[usize::from(l.as_str() == Some("lower"))].push((s.as_f64().unwrap(), v));
            }
        }
        let line = |mut l: Vec<(f64, usize)>| -> Vec<P3> {
            l.sort_by(|a, b| a.0.total_cmp(&b.0));
            std::iter::once(p[inner]).chain(l.iter().map(|&(_, v)| p[v])).chain(std::iter::once(p[outer])).collect()
        };
        let [u, d] = by;
        Opening { upper: line(u), lower: line(d) }
    };
    let kotor: Vec<[Opening; 2]> = heads
        .iter()
        .map(|h| {
            let o = io::json(&data_dir().join(format!("top_face_v4_inputs/link8/targets/{h}.json")));
            let side = |s: &str| -> Opening {
                let arch = |l: &str| -> Vec<P3> { o[s][l].as_array().unwrap().iter().map(&pt).collect() };
                Opening { upper: arch("upper"), lower: arch("lower") }
            };
            [side("left"), side("right")]
        })
        .collect();
    let mut json = String::from("{");
    for (n, arg) in std::env::args().skip(1).enumerate() {
        let (lab, dir) = arg.split_once('=').expect("label=builds dir");
        let dir = PathBuf::from(dir);
        let _ = write!(json, "{}\"{lab}\": {{", if n > 0 { ", " } else { "" });
        let mut all: Vec<Parts> = Vec::new();
        let (mut missed, mut bad) = (Vec::new(), Vec::new());
        let mut counts = [0usize; 7];
        for (hi, h) in heads.iter().enumerate() {
            let path = dir.join(format!("{h}.bin"));
            if !path.exists() {
                continue;
            }
            let p: Vec<P3> = io::f32s(&path).as_chunks::<3>().0.iter().map(|c| frame.local([f64::from(c[0]), f64::from(c[1]), f64::from(c[2])])).collect();
            let eyes = [compare(&ours(&p, "L"), &kotor[hi][0], true), compare(&ours(&p, "R"), &kotor[hi][1], false)];
            let m = |f: fn(&Parts) -> f64| 0.5 * (f(&eyes[0].0).abs() + f(&eyes[1].0).abs());
            let v = Parts {
                gap: m(|p| p.gap),
                upper: m(|p| p.upper),
                lower: m(|p| p.lower),
                place: m(|p| p.place),
                width: m(|p| p.width),
                height: m(|p| p.height),
                tilt: m(|p| p.tilt),
            };
            let over = [
                v.gap > marks.gap,
                v.upper > marks.upper,
                v.lower > marks.lower,
                v.place > marks.place,
                v.width > marks.width,
                v.height > marks.height,
                v.tilt > marks.tilt,
            ];
            for (c, o) in counts.iter_mut().zip(over) {
                *c += usize::from(o);
            }
            if v.gap > broken {
                bad.push(h.clone());
            } else if v.gap > miss {
                missed.push(h.clone());
            }
            let side = |e: &(Parts, [f64; 3])| {
                format!(
                    "{{\"gap\": {:.3}, \"upper\": {:.3}, \"lower\": {:.3}, \"place\": {:.3}, \"width\": {:.3}, \"height\": {:.3}, \"tilt\": {:.2}, \"kotor_width\": {:.2}, \"kotor_height\": {:.2}, \"kotor_tilt\": {:.1}}}",
                    e.0.gap, e.0.upper, e.0.lower, e.0.place, e.0.width, e.0.height, e.0.tilt, e.1[0], e.1[1], e.1[2]
                )
            };
            let _ = write!(
                json,
                "{}\"{h}\": {{\"gap\": {:.3}, \"upper\": {:.3}, \"lower\": {:.3}, \"place\": {:.3}, \"width\": {:.3}, \"height\": {:.3}, \"tilt\": {:.2}, \"left\": {}, \"right\": {}}}",
                if all.is_empty() { "" } else { ", " },
                v.gap, v.upper, v.lower, v.place, v.width, v.height, v.tilt, side(&eyes[0]), side(&eyes[1])
            );
            all.push(v);
        }
        json.push('}');
        let med = |f: fn(&Parts) -> f64| median(&all.iter().map(f).collect::<Vec<f64>>());
        println!(
            "{lab}: {} heads, {} off and {} broken. Medians: outline gap {:.2} mm (upper lid {:.2}, lower lid {:.2}), place {:.2} mm, width {:.2} mm, height {:.2} mm, tilt {:.1} deg.",
            all.len(),
            missed.len() + bad.len(),
            bad.len(),
            med(|p| p.gap),
            med(|p| p.upper),
            med(|p| p.lower),
            med(|p| p.place),
            med(|p| p.width),
            med(|p| p.height),
            med(|p| p.tilt)
        );
        println!(
            "  past the mark: outline gap {}, upper lid {}, lower lid {}, place {}, width {}, height {}, tilt {}",
            counts[0], counts[1], counts[2], counts[3], counts[4], counts[5], counts[6]
        );
        println!("  broken: {}", bad.join(" "));
        println!("  off: {}", missed.join(" "));
    }
    json.push('}');
    if let Ok(out) = std::env::var("OUT") {
        std::fs::write(out, json).expect("write OUT");
    }
}
