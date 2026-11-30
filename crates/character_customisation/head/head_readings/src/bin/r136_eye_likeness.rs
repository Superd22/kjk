//! Reading 136, the eyes' likeness to KOTOR's: each eye opening's place, width, height, tilt and the shape of its two lid lines.
//!
//! With a folder of pushes after the builds dir (`label=builds dir:push dir`), the eyeball is the pushed eyeball of
//! `head_eyes::ball` that viewer 2 draws, read from `<push dir>/<head>.bin`.
//!
//! An eye's opening is the white of the eye that shows, and nothing else. KOTOR paints its eye openings on its eyeball instead of
//! modelling them. Their outlines are the upper and lower arches of `top_face_v4_inputs/link8/targets_w/<head>.json` (KOTOR's painted
//! outline, cleaned of its low-poly points, link 8 of the top of the face), which run from the inner corner to the outer corner. KOTOR's
//! 3D eyelid piece is left out. Ours is where our skin stops hiding our eyeball, seen from the front: the reading draws each eye as a
//! depth map, 22 mm to each side of the eyeball's centre, of every triangle in front of that centre and of the eyeball, the sphere the viewer draws round its 8 ring
//! vertices, with pixels of 0.1 mm. The eyeball shows where its front lies more than 0.05 mm in front of all the skin. The largest such
//! patch is the opening. Its corners are its furthest columns in and out, and its lids are the top and the bottom of each column, at
//! the eyeball's front. MakeHuman's fold of skin round the eye can stand off the eyeball, so the ring of edge vertices
//! (`lids/lid_edges.json`) is not the opening. `EDGE_RING=1` reads that ring instead, as the reading did before. Both are read in the
//! head frame, in mm, and seen from the front (x and y).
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
//! `TILT` and `LID`. Kreia (`p_kreiah`) is read like the others. A head listed in `top_face_v4_inputs/link8/eye_exceptions.json`'s
//! "inner_corner_broken" (KOTOR's mesh is broken at its inner corners, David's call) is held only to the height mark; its values are
//! still written.
//!
//! `LINING_BIAS` and `LINING_LOWER` draw the lids' lining behind the eyeball as viewer 2 does (`head_readings::lining`).
//!
//! Usage: `r136_eye_likeness <label=builds dir> ...` (the folder that holds `<head>.bin`, 4,750 float32 positions in metres in the
//! kit's frame), env `OUT` (json of every value), `DUMP` (a folder for each head's outlines, ours, KOTOR's and the edge ring's, in the
//! head frame).

#[path = "top_a_common/mod.rs"]
mod common;

use common::{Frame, P3, data_dir, env_f64, median, read_heads};
use head_readings::io::u32s;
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

/// The white's width along the axis at `ang`: how far the opening runs along that axis where it is at least `min_h` mm tall across it.
/// The thin slivers at the corners, under `min_h`, do not count.
fn white_width(o: &Opening, ang: f64, min_h: f64) -> f64 {
    let (u, v) = ([ang.cos(), ang.sin()], [-ang.sin(), ang.cos()]);
    let q: Vec<[f64; 2]> = outline(o).iter().map(|p| [p[0] * u[0] + p[1] * u[1], p[0] * v[0] + p[1] * v[1]]).collect();
    let (lo, hi) = q.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[0]), b.max(p[0])));
    let (mut first, mut last) = (f64::NAN, f64::NAN);
    let mut t = lo + 0.5 * STEP;
    while t < hi {
        let (mut top, mut bottom) = (f64::MIN, f64::MAX);
        for i in 0..q.len() {
            let (a, b) = (q[i], q[(i + 1) % q.len()]);
            if (a[0] - t) * (b[0] - t) < 0.0 {
                let y = a[1] + (t - a[0]) / (b[0] - a[0]) * (b[1] - a[1]);
                top = top.max(y);
                bottom = bottom.min(y);
            }
        }
        if top - bottom >= min_h {
            if first.is_nan() {
                first = t;
            }
            last = t;
        }
        t += STEP;
    }
    if first.is_nan() { 0.0 } else { last - first + STEP }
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

/// Our opening as the white of the eye that shows from the front (see the top). `ring` is the eyeball's 8 vertices, `tris` the head's
/// triangles. Returns None when no eyeball shows.
/// `ball` holds the pushed eyeball as triangles in the head frame (`head_eyes::ball`), or is None for the plain sphere.
fn visible(p: &[P3], tris: &[[usize; 3]], ring: &[usize], ball: Option<&[[P3; 3]]>) -> Option<Opening> {
    const PX: f64 = 0.1;
    const HALF: f64 = 22.0;
    let k = ring.len() as f64;
    let c = ring.iter().fold([0.0; 3], |s, &v| [s[0] + p[v][0] / k, s[1] + p[v][1] / k, s[2] + p[v][2] / k]);
    let spread = (ring.iter().map(|&v| (0..3).map(|a| (p[v][a] - c[a]).powi(2)).sum::<f64>()).sum::<f64>() / k).sqrt();
    let r = 12.3 * spread / 6.907;
    let n = (2.0 * HALF / PX) as usize;
    let mut zb = vec![f64::NEG_INFINITY; n * n];
    let bias = head_readings::lining::bias(p);
    for t in tris {
        let [a, b, cc] = t.map(|v| [p[v][0] - c[0], p[v][1] - c[1], p[v][2] - c[2] - bias.as_ref().map_or(0.0, |b| b[v])]);
        // a triangle counts when it overlaps the window seen from the front and lies partly in front of the eyeball's centre: the
        // brow's large triangles reach far up the forehead, and leaving them out would show a large eyeball through the brow
        let off = |k: usize| [a, b, cc].iter().all(|q| q[k] > HALF) || [a, b, cc].iter().all(|q| q[k] < -HALF);
        if off(0) || off(1) || [a, b, cc].iter().all(|q| q[2] < 0.0) {
            continue;
        }
        let den = (b[1] - cc[1]) * (a[0] - cc[0]) + (cc[0] - b[0]) * (a[1] - cc[1]);
        if den.abs() < 1e-12 {
            continue;
        }
        let ij = |x: f64| ((x + HALF) / PX).floor().clamp(0.0, (n - 1) as f64) as usize;
        let (i0, i1) = (ij(a[0].min(b[0]).min(cc[0])), ij(a[0].max(b[0]).max(cc[0])));
        let (j0, j1) = (ij(a[1].min(b[1]).min(cc[1])), ij(a[1].max(b[1]).max(cc[1])));
        for j in j0..=j1 {
            let y = -HALF + (j as f64 + 0.5) * PX;
            for i in i0..=i1 {
                let x = -HALF + (i as f64 + 0.5) * PX;
                let w0 = ((b[1] - cc[1]) * (x - cc[0]) + (cc[0] - b[0]) * (y - cc[1])) / den;
                let w1 = ((cc[1] - a[1]) * (x - cc[0]) + (a[0] - cc[0]) * (y - cc[1])) / den;
                let w2 = 1.0 - w0 - w1;
                if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                    let z = w0 * a[2] + w1 * b[2] + w2 * cc[2];
                    let o = &mut zb[j * n + i];
                    *o = o.max(z);
                }
            }
        }
    }
    // the pushed eyeball's front, drawn like the skin
    let mut zball = vec![f64::NEG_INFINITY; n * n];
    for t in ball.unwrap_or(&[]) {
        let [a, b, cc] = t.map(|q| [q[0] - c[0], q[1] - c[1], q[2] - c[2]]);
        let den = (b[1] - cc[1]) * (a[0] - cc[0]) + (cc[0] - b[0]) * (a[1] - cc[1]);
        if den.abs() < 1e-12 || [a, b, cc].iter().all(|q| q[2] < 0.0) {
            continue;
        }
        let ij = |x: f64| ((x + HALF) / PX).floor().clamp(0.0, (n - 1) as f64) as usize;
        let (i0, i1) = (ij(a[0].min(b[0]).min(cc[0])), ij(a[0].max(b[0]).max(cc[0])));
        let (j0, j1) = (ij(a[1].min(b[1]).min(cc[1])), ij(a[1].max(b[1]).max(cc[1])));
        for j in j0..=j1 {
            let y = -HALF + (j as f64 + 0.5) * PX;
            for i in i0..=i1 {
                let x = -HALF + (i as f64 + 0.5) * PX;
                let w0 = ((b[1] - cc[1]) * (x - cc[0]) + (cc[0] - b[0]) * (y - cc[1])) / den;
                let w1 = ((cc[1] - a[1]) * (x - cc[0]) + (a[0] - cc[0]) * (y - cc[1])) / den;
                let w2 = 1.0 - w0 - w1;
                if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                    let o = &mut zball[j * n + i];
                    *o = o.max(w0 * a[2] + w1 * b[2] + w2 * cc[2]);
                }
            }
        }
    }
    let front = |i: usize, j: usize| -> Option<f64> {
        let (x, y) = (-HALF + (i as f64 + 0.5) * PX, -HALF + (j as f64 + 0.5) * PX);
        if ball.is_some() {
            let z = zball[j * n + i];
            return z.is_finite().then_some(z);
        }
        let d2 = x * x + y * y;
        (d2 < r * r).then(|| (r * r - d2).sqrt())
    };
    let shows: Vec<bool> = (0..n * n).map(|ix| front(ix % n, ix / n).is_some_and(|f| f > zb[ix] + 0.05)).collect();
    // the largest patch where the eyeball shows
    let mut label = vec![0u32; n * n];
    let (mut best, mut best_n, mut next) = (0u32, 0usize, 0u32);
    for start in 0..n * n {
        if !shows[start] || label[start] != 0 {
            continue;
        }
        next += 1;
        let (mut stack, mut count) = (vec![start], 0usize);
        label[start] = next;
        while let Some(ix) = stack.pop() {
            count += 1;
            let (i, j) = (ix % n, ix / n);
            for (di, dj) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
                let (a, b) = (i as i64 + di, j as i64 + dj);
                if a >= 0 && b >= 0 && (a as usize) < n && (b as usize) < n {
                    let q = b as usize * n + a as usize;
                    if shows[q] && label[q] == 0 {
                        label[q] = next;
                        stack.push(q);
                    }
                }
            }
        }
        if count > best_n {
            (best, best_n) = (next, count);
        }
    }
    if best_n == 0 {
        return None;
    }
    let mut cols: Vec<(usize, usize, usize)> = Vec::new();
    for i in 0..n {
        let js: Vec<usize> = (0..n).filter(|&j| label[j * n + i] == best).collect();
        if let (Some(&lo), Some(&hi)) = (js.first(), js.last()) {
            cols.push((i, lo, hi));
        }
    }
    let at = |i: usize, y: f64| -> P3 {
        let x = -HALF + (i as f64 + 0.5) * PX;
        let z = (r * r - x * x - y * y).max(0.0).sqrt();
        [c[0] + x, c[1] + y, c[2] + z]
    };
    let yc = |j: usize| -HALF + (j as f64 + 0.5) * PX;
    // from the inner corner (nearer the head's middle) to the outer
    if c[0] < 0.0 {
        cols.reverse();
    }
    let (first, last) = (cols[0], cols[cols.len() - 1]);
    let inner = at(first.0, 0.5 * (yc(first.1) + yc(first.2)));
    let outer = at(last.0, 0.5 * (yc(last.1) + yc(last.2)));
    let mid = &cols[1..cols.len().saturating_sub(1).max(1)];
    let upper = std::iter::once(inner).chain(mid.iter().map(|&(i, _, hi)| at(i, yc(hi) + 0.5 * PX))).chain(std::iter::once(outer)).collect();
    let lower = std::iter::once(inner).chain(mid.iter().map(|&(i, lo, _)| at(i, yc(lo) - 0.5 * PX))).chain(std::iter::once(outer)).collect();
    Some(Opening { upper, lower })
}

fn main() {
    let (miss, broken) = (env_f64("MISS", 1.0), env_f64("BROKEN", 2.0));
    let (size_mark, size_h) = (env_f64("SIZE", 3.0), env_f64("SIZE_H", 1.0));
    let broken_inner: Vec<String> = std::fs::read(data_dir().join("top_face_v4_inputs/link8/eye_exceptions.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .and_then(|e| e["inner_corner_broken"].as_object().map(|o| o.keys().cloned().collect()))
        .unwrap_or_default();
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
    let edge_ring = std::env::var("EDGE_RING").is_ok_and(|v| v == "1");
    let tris: Vec<[usize; 3]> = u32s(&data_dir().join("sliders/web/triangles.bin")).as_chunks::<3>().0.iter().map(|t| t.map(|v| v as usize)).collect();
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
            let o = io::json(&data_dir().join(format!("{}/{h}.json", std::env::var("KOTOR_OUTLINES").unwrap_or_else(|_| "top_face_v4_inputs/link8/targets_w".into()))));
            let side = |s: &str| -> Opening {
                let arch = |l: &str| -> Vec<P3> { o[s][l].as_array().unwrap().iter().map(&pt).collect() };
                Opening { upper: arch("upper"), lower: arch("lower") }
            };
            [side("left"), side("right")]
        })
        .collect();
    let mut json = String::from("{");
    for (n, arg) in std::env::args().skip(1).enumerate() {
        let (lab, spec) = arg.split_once('=').expect("label=builds dir");
        let (dir, pushes) = match spec.split_once(':') {
            Some((d, l)) => (PathBuf::from(d), Some(PathBuf::from(l))),
            None => (PathBuf::from(spec), None),
        };
        let _ = write!(json, "{}\"{lab}\": {{", if n > 0 { ", " } else { "" });
        let mut all: Vec<Parts> = Vec::new();
        let (mut missed, mut bad) = (Vec::new(), Vec::new());
        let mut counts = [0usize; 7];
        let mut sized = Vec::new();
        for (hi, h) in heads.iter().enumerate() {
            let path = dir.join(format!("{h}.bin"));
            if !path.exists() {
                continue;
            }
            let raw: Vec<P3> = io::f32s(&path).as_chunks::<3>().0.iter().map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
            let p: Vec<P3> = raw.iter().map(|q| frame.local(*q)).collect();
            // each eye's pushed eyeball, made in metres as viewer 2 makes it and taken to the head frame
            let balls: Option<[Vec<[P3; 3]>; 2]> = pushes.as_ref().map(|l| {
                let bt = head_eyes::ball::triangles();
                head_readings::eyeballs::points(&raw, h, Some(l)).map(|pts| {
                    let pts: Vec<P3> = pts.iter().map(|q| frame.local(*q)).collect();
                    bt.iter().map(|t| t.map(|v| pts[v as usize])).collect()
                })
            });
            let our = |key: &str| -> Opening {
                if edge_ring {
                    return ours(&p, key);
                }
                let ring: Vec<usize> = lids["eyes"][key]["eyeball_centre_vertices"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect();
                let ball = balls.as_ref().map(|b| b[usize::from(key == "R")].as_slice());
                visible(&p, &tris, &ring, ball).unwrap_or_else(|| ours(&p, key))
            };
            let (ol, or) = (our("L"), our("R"));
            if let Ok(d) = std::env::var("DUMP") {
                let pts = |l: &[P3]| l.iter().map(|q| format!("[{:.3},{:.3},{:.3}]", q[0], q[1], q[2])).collect::<Vec<_>>().join(",");
                let eye = |o: &Opening, k: &Opening, r: &Opening| {
                    format!("{{\"upper\":[{}],\"lower\":[{}],\"kotor_upper\":[{}],\"kotor_lower\":[{}],\"ring_upper\":[{}],\"ring_lower\":[{}]}}", pts(&o.upper), pts(&o.lower), pts(&k.upper), pts(&k.lower), pts(&r.upper), pts(&r.lower))
                };
                let t = format!("{{\"L\":{},\"R\":{}}}", eye(&ol, &kotor[hi][0], &ours(&p, "L")), eye(&or, &kotor[hi][1], &ours(&p, "R")));
                std::fs::write(format!("{d}/{lab}_{h}.json"), t).expect("DUMP");
            }
            let eyes = [compare(&ol, &kotor[hi][0], true), compare(&or, &kotor[hi][1], false)];
            // the white's width where it is at least size_h tall, ours less KOTOR's, and KOTOR's, along KOTOR's own axis
            let sizes = [(&ol, &kotor[hi][0]), (&or, &kotor[hi][1])].map(|(o, k)| {
                let ang = moments(&outline(k)).1;
                let kw = white_width(k, ang, size_h);
                [white_width(o, ang, size_h) - kw, kw]
            });
            let size = if sizes[0][0].abs() >= sizes[1][0].abs() { sizes[0][0] } else { sizes[1][0] };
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
            // a head whose inner corner KOTOR's mesh breaks (eye_exceptions.json) is held only to its height, which does not hang on
            // the inner corner; every other part is read from both corners
            let v = if broken_inner.contains(h) { Parts { gap: 0.0, upper: 0.0, lower: 0.0, place: 0.0, width: 0.0, tilt: 0.0, ..v } } else { v };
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
            let size_off = !broken_inner.contains(h) && size.abs() > size_mark;
            if size_off {
                sized.push(format!("{h} ({size:+.1} mm)"));
            }
            if v.gap > broken || size_off {
                bad.push(h.clone());
            } else if v.gap > miss {
                missed.push(h.clone());
            }
            let side = |e: &(Parts, [f64; 3]), s: [f64; 2]| {
                format!(
                    "{{\"gap\": {:.3}, \"upper\": {:.3}, \"lower\": {:.3}, \"place\": {:.3}, \"width\": {:.3}, \"height\": {:.3}, \"tilt\": {:.2}, \"size\": {:.2}, \"kotor_width\": {:.2}, \"kotor_height\": {:.2}, \"kotor_tilt\": {:.1}, \"kotor_size\": {:.2}}}",
                    e.0.gap, e.0.upper, e.0.lower, e.0.place, e.0.width, e.0.height, e.0.tilt, s[0], e.1[0], e.1[1], e.1[2], s[1]
                )
            };
            let _ = write!(
                json,
                "{}\"{h}\": {{\"gap\": {:.3}, \"upper\": {:.3}, \"lower\": {:.3}, \"place\": {:.3}, \"width\": {:.3}, \"height\": {:.3}, \"tilt\": {:.2}, \"size\": {:.2}, \"left\": {}, \"right\": {}}}",
                if all.is_empty() { "" } else { ", " },
                v.gap, v.upper, v.lower, v.place, v.width, v.height, v.tilt, size, side(&eyes[0], sizes[0]), side(&eyes[1], sizes[1])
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
        println!("  white more than {size_mark} mm narrower or wider than KOTOR's (where at least {size_h} mm tall): {}", sized.join(", "));
        println!("  broken: {}", bad.join(" "));
        println!("  off: {}", missed.join(" "));
    }
    json.push('}');
    if let Ok(out) = std::env::var("OUT") {
        std::fs::write(out, json).expect("write OUT");
    }
}
