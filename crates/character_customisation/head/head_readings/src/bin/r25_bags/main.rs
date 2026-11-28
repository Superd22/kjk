//! Reading 25, the bags under the eyes: how deep a trough the skin makes under each eye, seen in profile, against KOTOR's. It gives the same
//! numbers as `top_bags.py` of the MakeHuman slider test.
//!
//! The skin is read on vertical slices 20 to 44 mm from the middle, every 2 mm, on both sides. On each slice, the profile is the front-most
//! point of the skin every 1 mm from 3 to 28 mm under the eyes' line (head frame, mm). A trough is a place lower than the skin on both sides
//! of it. Its depth is the smaller of the highest point above it and the highest point below it, less its own height. A head's value is the
//! median over its slices of the deepest trough, in mm.
//!
//! Usage: `r25_bags <out.json> <label=full build dir> ...` (KOTOR is added as "kotor"). It prints the median over the heads, and how many
//! heads have troughs deeper than KOTOR's by more than MARGIN (0.5) mm.

#[path = "../top_a_common/mod.rs"]
mod common;

use common::{P3, Frame, Mesh, corners, env_f64, fixed, head_vertices, json_opt, kotor_mesh, median, par_map, read_heads, sample, sources};
use std::fmt::Write as _;

const ROWS: usize = 26;

fn xs() -> Vec<f64> {
    [1.0, -1.0].iter().flat_map(|s| (20..45).step_by(2).map(move |x| s * f64::from(x))).collect()
}

/// The triangles that reach the skin `troughs` reads, with 2 mm to spare.
fn patch(v: &[P3], t: &[[u32; 3]]) -> Vec<[u32; 3]> {
    t.iter()
        .copied()
        .filter(|tri| {
            let c = corners(v, tri);
            let lo = |k: usize| c[0][k].min(c[1][k]).min(c[2][k]);
            let hi = |k: usize| c[0][k].max(c[1][k]).max(c[2][k]);
            hi(0) > -46.0 && lo(0) < 46.0 && lo(0).abs().max(hi(0).abs()) > 18.0 && hi(1) > -31.0 && lo(1) < -1.0 && hi(2) > -2.0
        })
        .collect()
}

/// The median over the slices of the deepest trough of the profile under the eye.
fn troughs(p: &[P3], xs: &[f64]) -> Option<f64> {
    let mut out = Vec::new();
    for &x in xs {
        let mut z = [f64::NEG_INFINITY; ROWS];
        for q in p.iter().filter(|q| (q[0] - x).abs() < 0.5 && q[2] > 0.0) {
            for (j, zj) in z.iter_mut().enumerate() {
                let y = -28.0 + j as f64;
                if (q[1] - y).abs() < 0.5 && q[2] > *zj {
                    *zj = q[2];
                }
            }
        }
        if !z.iter().all(|v| v.is_finite()) {
            continue;
        }
        let mut above = z;
        for j in (0..ROWS - 1).rev() {
            above[j] = above[j].max(above[j + 1]);
        }
        let mut below = z;
        for j in 1..ROWS {
            below[j] = below[j].max(below[j - 1]);
        }
        out.push((0..ROWS).map(|j| above[j].min(below[j]) - z[j]).fold(f64::NEG_INFINITY, f64::max));
    }
    (!out.is_empty()).then(|| median(&out))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out_file = args.first().expect("usage: r25_bags <out.json> <label=full build dir> ...");
    let srcs = sources(&args[1..]);
    let margin = env_f64("MARGIN", 0.5);
    let frame = Frame::head();
    let meshes: Vec<(Mesh, Vec<[u32; 3]>)> = srcs
        .iter()
        .map(|(_, d)| {
            let m = Mesh::load(d);
            let skin = m.skin_tris();
            (m, skin)
        })
        .collect();
    let heads = read_heads();
    let xs = xs();
    let rows: Vec<Vec<Option<f64>>> = par_map(heads.len(), |i| {
        let (kv, kt) = kotor_mesh(&heads[i]);
        let mut r = vec![troughs(&sample(&kv, &patch(&kv, &kt), 0.4), &xs)];
        for ((_, d), (_, skin)) in srcs.iter().zip(&meshes) {
            let v = head_vertices(d, &heads[i], &frame);
            r.push(troughs(&sample(&v, &patch(&v, skin), 0.4), &xs));
        }
        r
    });
    let labels: Vec<&str> = std::iter::once("kotor").chain(srcs.iter().map(|(l, _)| l.as_str())).collect();
    let mut json = String::from("{");
    for (h, (name, row)) in heads.iter().zip(&rows).enumerate() {
        if h > 0 {
            json.push_str(", ");
        }
        let _ = write!(json, "\"{name}\": {{");
        for (k, (l, v)) in labels.iter().zip(row).enumerate() {
            let _ = write!(json, "{}\"{l}\": {}", if k > 0 { ", " } else { "" }, json_opt(*v));
        }
        json.push('}');
    }
    json.push('}');
    std::fs::write(out_file, json).unwrap_or_else(|e| panic!("{out_file}: {e}"));
    println!("| Build | Deepest trough under the eye, mm (median of heads) | Heads deeper than KOTOR by more than {margin:.1} mm |");
    println!("|---|---|---|");
    for (k, l) in labels.iter().enumerate() {
        let v: Vec<f64> = rows.iter().filter_map(|r| r[k]).collect();
        let n = rows.iter().filter(|r| matches!((r[k], r[0]), (Some(a), Some(b)) if a > b + margin)).count();
        println!("| {l} | {} | {} |", fixed(median(&v), 2), if k == 0 { String::new() } else { n.to_string() });
    }
}
