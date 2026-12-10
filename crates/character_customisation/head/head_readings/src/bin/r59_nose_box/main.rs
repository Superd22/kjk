//! Reading 59, the lumps under the nose (`makehuman_test/mouth_box.py`).
//!
//! Usage: `r59_nose_box <reference dir> <label=build dir> ...`, env `OUT` (json), `LIMIT` (0.6) and `AT` (a build dir that gives the
//! heights to cut at, such as the target; each build is its own when it is not set).

#[path = "../lowlip_common/mod.rs"]
mod common;

use common::stats::{fixed, median};
use common::{Frame, J, Opening, V3, par_map};
use nalgebra::{DMatrix, DVector};
use std::path::PathBuf;

/// The three cuts, as the fraction of the way from the lip paint's upper border up to the nose's base.
const CUTS: [f64; 3] = [0.25, 0.5, 0.75];

/// The lip paint's upper border at the middle: the 22nd of the 43 points of its `UPPER` curve, each a weighted sum of vertices.
fn upper_border_row() -> Vec<(usize, f64)> {
    let src = include_str!("../../../../head_paint/src/lips.rs");
    let from = src
        .find("pub const UPPER: [Anchor; 43] = [")
        .expect("UPPER not found");
    let block = &src[from..];
    let block = &block[..block.find("];").expect("block end")];
    let parts: Vec<&str> = block.split("vertices: [").skip(1).collect();
    assert_eq!(
        parts.len(),
        43,
        "UPPER: {} anchors read, not 43",
        parts.len()
    );
    let (verts, rest) = parts[21].split_once(']').expect("vertices");
    let weights = rest
        .split("weights: [")
        .nth(1)
        .expect("weights")
        .split_once(']')
        .expect("weights end")
        .0;
    let verts: Vec<usize> = verts
        .split(',')
        .map(|s| s.trim().parse().expect("vertex"))
        .collect();
    let weights: Vec<f64> = weights
        .split(',')
        .map(|s| s.trim().parse().expect("weight"))
        .collect();
    // numpy's `A[i, v] += w` reads every old value first, so a vertex named twice keeps only the last weight added to its old value
    let mut row: Vec<(usize, f64)> = Vec::new();
    for (&v, &w) in verts.iter().zip(&weights) {
        match row.iter_mut().find(|r| r.0 == v) {
            Some(at) => at.1 = w,
            None => row.push((v, w)),
        }
    }
    row
}

type Pt = [f64; 2];

/// The point of the profile chosen over the heights lo to hi: the first smallest or largest. A crest that lands on either end of its window
/// is no crest, unless `edge`.
fn pick(z: &[f64], lo: f64, hi: f64, largest: bool, edge: bool) -> Option<Pt> {
    let idx: Vec<usize> = (0..common::YS_LEN)
        .filter(|&i| common::ys(i) >= lo && common::ys(i) <= hi && !z[i].is_nan())
        .collect();
    let mut k = 0;
    for (n, &i) in idx.iter().enumerate() {
        if if largest {
            z[i] > z[idx[k]]
        } else {
            z[i] < z[idx[k]]
        } {
            k = n;
        }
    }
    if idx.is_empty() || (!edge && (k == 0 || k == idx.len() - 1)) {
        return None;
    }
    Some([common::ys(idx[k]), z[idx[k]]])
}

/// The point deepest behind the chord from a to b, between them in height.
fn deepest(z: &[f64], a: Pt, b: Pt) -> Option<Pt> {
    let (lo, hi) = (a[0].min(b[0]), a[0].max(b[0]));
    let mut best: Option<(usize, f64)> = None;
    for (i, &zi) in z.iter().enumerate() {
        let y = common::ys(i);
        if !(y > lo && y < hi) || zi.is_nan() {
            continue;
        }
        let depth = a[1] + (y - a[0]) / (b[0] - a[0]) * (b[1] - a[1]) - zi;
        if best.is_none_or(|(_, d)| depth > d) {
            best = Some((i, depth));
        }
    }
    best.map(|(i, _)| [common::ys(i), z[i]])
}

/// The height of the nose's base on a build: the point of its middle profile deepest behind the line from the nose tip to the line between
/// the lips (`face_place.landmarks`' "nose base").
fn nose_base_y(a: &[V3], skin: &[[u32; 3]], opening: &Opening) -> f64 {
    let z = common::profile(a, skin, 0.0);
    let line_y = opening.points(a)[21][1];
    let tip = pick(&z, -60.0, -20.0, true, true).expect("TypeError: no nose tip");
    let line = pick(&z, line_y - 2.5, line_y + 2.5, false, true)
        .expect("TypeError: no line between the lips");
    deepest(&z, tip, line).expect("TypeError: no nose base")[0]
}

/// Points over the triangles near the middle and in front, about `step` mm apart.
fn sample(p: &[V3], f: &[[u32; 3]], step: f64) -> Vec<V3> {
    let mut out = Vec::new();
    for t in f {
        let [a, b, c] = [0, 1, 2].map(|k| p[t[k] as usize]);
        if !(a[0].abs().min(b[0].abs()).min(c[0].abs()) < 20.0 && a[2].max(b[2]).max(c[2]) > 10.0) {
            continue;
        }
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cross = [
            ab[1] * ac[2] - ab[2] * ac[1],
            ab[2] * ac[0] - ab[0] * ac[2],
            ab[0] * ac[1] - ab[1] * ac[0],
        ];
        let area = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
        let k = ((area / 2.0).sqrt() / step).ceil() as i64 + 1;
        for ui in 0..=k {
            let u = ui as f64 / k as f64;
            for wi in 0..=(k - ui) {
                let w = wi as f64 / k as f64;
                out.push([
                    a[0] + u * ab[0] + w * ac[0],
                    a[1] + u * ab[1] + w * ac[1],
                    a[2] + u * ab[2] + w * ac[2],
                ]);
            }
        }
    }
    out
}

/// `np.polyfit(x, y, 4)` as numpy does it: least squares by SVD on the Vandermonde matrix with its columns scaled to unit length. The
/// coefficients come highest power first.
fn polyfit4(x: &[f64], y: &[f64]) -> [f64; 5] {
    let n = x.len();
    let mut m = DMatrix::<f64>::zeros(n, 5);
    for (r, &xv) in x.iter().enumerate() {
        for c in 0..5 {
            m[(r, c)] = xv.powi(4 - c as i32);
        }
    }
    let scale: Vec<f64> = (0..5).map(|c| m.column(c).norm()).collect();
    for (c, s) in scale.iter().enumerate() {
        m.column_mut(c).iter_mut().for_each(|v| *v /= s);
    }
    let svd = m.svd(true, true);
    let smax = svd.singular_values.max();
    let sol = svd
        .solve(
            &DVector::from_column_slice(y),
            n as f64 * f64::EPSILON * smax,
        )
        .expect("lstsq");
    std::array::from_fn(|c| sol[c] / scale[c])
}

fn polyval(c: &[f64; 5], x: f64) -> f64 {
    c.iter().fold(0.0, |acc, &k| acc * x + k)
}

/// The largest distance of a cut across the groove under the nose from its smooth curve, in mm, over the three cuts.
fn lumps(
    p: &[V3],
    at: Option<&[V3]>,
    skin: &[[u32; 3]],
    opening: &Opening,
    border_row: &[(usize, f64)],
) -> f64 {
    let a = at.unwrap_or(p);
    let border = border_row.iter().map(|&(j, w)| w * a[j][1]).sum::<f64>();
    let nose = nose_base_y(a, skin, opening);
    let pts = sample(p, skin, 0.3);
    let xs: Vec<f64> = (0..)
        .map(|i| -13.0 + 0.5 * i as f64)
        .take_while(|&x| x <= 13.01)
        .collect();
    let mut worst = 0.0f64;
    for f in CUTS {
        let y = border + f * (nose - border);
        let mut z = vec![f64::NAN; xs.len()];
        for q in pts.iter().filter(|q| (q[1] - y).abs() < 0.4) {
            let k = ((q[0] + 13.0) / 0.5).round_ties_even();
            if k >= 0.0 && (k as usize) < xs.len() {
                let slot = &mut z[k as usize];
                if slot.is_nan() || q[2] > *slot {
                    *slot = q[2];
                }
            }
        }
        let (mx, mz): (Vec<f64>, Vec<f64>) = xs
            .iter()
            .zip(&z)
            .filter(|(_, z)| !z.is_nan())
            .map(|(x, z)| (*x, *z))
            .unzip();
        if mx.len() < 20 {
            continue;
        }
        let c = polyfit4(&mx, &mz);
        let off = mx
            .iter()
            .zip(&mz)
            .map(|(x, z)| (z - polyval(&c, *x)).abs())
            .fold(0.0, f64::max);
        worst = worst.max(off);
    }
    worst
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let limit: f64 = std::env::var("LIMIT").map_or(0.6, |s| s.parse().expect("LIMIT"));
    let at = std::env::var("AT")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let hs = common::heads();
    let frame = Frame::load();
    let opening = Opening::load();
    let skin = common::skin_triangles();
    let border_row = upper_border_row();
    let targets: Vec<Option<Vec<V3>>> = hs
        .iter()
        .map(|h| at.as_ref().map(|d| common::read_dir(&frame, d, h)))
        .collect();
    let read = |dir: &str| -> Vec<f64> {
        let dir = PathBuf::from(dir);
        let idx: Vec<usize> = (0..hs.len()).collect();
        par_map(&idx, |&i| {
            let p = common::read_dir(&frame, &dir, &hs[i]);
            lumps(&p, targets[i].as_deref(), &skin, &opening, &border_row)
        })
    };
    let mut sets: Vec<(String, Vec<f64>)> = vec![("reference".into(), read(&args[0]))];
    for a in &args[1..] {
        let (lab, d) = a.split_once('=').expect("label=build dir");
        sets.push((lab.to_string(), read(d)));
    }
    for (lab, r) in &sets {
        let mut bad: Vec<usize> = (0..hs.len())
            .filter(|&i| r[i] > limit && r[i] > sets[0].1[i] + 0.3)
            .collect();
        bad.sort_by(|&a, &b| r[b].total_cmp(&r[a]));
        let worst = r.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let list: Vec<String> = bad
            .iter()
            .take(12)
            .map(|&i| format!("{} {}", hs[i], fixed(r[i], 2)))
            .collect();
        println!(
            "{lab}: median {} mm, worst {}; {} heads flagged: {}",
            fixed(median(r), 2),
            fixed(worst, 2),
            bad.len(),
            list.join(", ")
        );
    }
    if let Ok(path) = std::env::var("OUT")
        && !path.is_empty()
    {
        let top = sets
            .iter()
            .map(|(lab, r)| {
                (
                    lab.clone(),
                    J::obj(
                        hs.iter()
                            .zip(r)
                            .map(|(h, v)| (h.clone(), J::Num(*v)))
                            .collect(),
                    ),
                )
            })
            .collect();
        std::fs::write(&path, J::Obj(top).render()).unwrap_or_else(|e| panic!("{path}: {e}"));
    }
}
