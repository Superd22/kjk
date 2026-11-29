//! Reading 139, the bags under the eyes read below the lower lid. It is reading 25's measure, started under each head's own lower lid.
//!
//! Reading 25 reads the skin's profile from 3 to 28 mm under the eyes' line, and skips a slice where any row has no skin. KOTOR paints
//! its eyes on closed skin, so every one of its slices counts. Ours are open, so on our heads only the slices past the outer corner
//! count, 40 to 44 mm from the middle, where our lower lid wraps the eyeball. The two medians then come from different places.
//!
//! Here each slice starts GAP (1.5 mm) under the lower lid at the slice's x. Our lower lid is the opening's edge (`lids/lid_edges.json`,
//! the lower lid's vertices and both corners). KOTOR's is its painted lower arch (`top_face_v4_inputs/link8/targets`). Past a corner,
//! the lid's height is the corner's. The slices are those of reading 25: 20 to 44 mm from the middle, every 2 mm, on both sides. On each
//! slice, the profile is the front-most point of the skin every 1 mm, from 28 mm under the eyes' line up to the start. A trough is a
//! place lower than the skin on both sides of it. Its depth is the smaller of the highest point above it and the highest point below
//! it, less its own height. A head's value is the median over its slices of the deepest trough, in mm.
//!
//! A head is flagged when its value is deeper than KOTOR's by more than MARGIN (0.5 mm).
//!
//! Usage: `r139_bags_below_lid <out.json> <label=full build dir> ...` (KOTOR is added as "kotor").

#[path = "../top_a_common/mod.rs"]
mod common;

use common::{Frame, Mesh, P3, corners, data_dir, env_f64, fixed, head_vertices, json_opt, kotor_mesh, median, par_map, read_heads, sample, sources};
use head_readings::io;
use std::fmt::Write as _;

/// The lowest row read, under the eyes' line (mm).
const BOTTOM: f64 = -28.0;
/// The fewest rows a slice needs to be read.
const LEAST_ROWS: usize = 8;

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
            hi(0) > -46.0 && lo(0) < 46.0 && lo(0).abs().max(hi(0).abs()) > 18.0 && hi(1) > BOTTOM - 3.0 && lo(1) < 8.0 && hi(2) > -2.0
        })
        .collect()
}

/// The lower lid's height at x, from a line of (x, y) points: its lowest y over the line at x, or past an end, the end's y.
fn lid_at(line: &[[f64; 2]], x: f64) -> f64 {
    let (lo, hi) = line.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[0]), b.max(p[0])));
    if x <= lo || x >= hi {
        let end = line.iter().min_by(|a, b| (a[0] - x).abs().total_cmp(&(b[0] - x).abs())).unwrap();
        return end[1];
    }
    let mut y = f64::INFINITY;
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        if (a[0] - x) * (b[0] - x) <= 0.0 && a[0] != b[0] {
            y = y.min(a[1] + (x - a[0]) / (b[0] - a[0]) * (b[1] - a[1]));
        }
    }
    y
}

/// The median over the slices of the deepest trough of the profile under the lower lid, and how many slices were read. `lids` holds
/// the lower lid's line of the +x eye, then the -x eye.
fn troughs(p: &[P3], xs: &[f64], lids: &[Vec<[f64; 2]>; 2], gap: f64) -> Option<(f64, usize)> {
    let mut out = Vec::new();
    for &x in xs {
        let top = lid_at(&lids[usize::from(x < 0.0)], x) - gap;
        let rows = ((top - BOTTOM).floor() as usize) + 1;
        if rows < LEAST_ROWS {
            continue;
        }
        let mut z = vec![f64::NEG_INFINITY; rows];
        for q in p.iter().filter(|q| (q[0] - x).abs() < 0.5 && q[2] > 0.0) {
            for (j, zj) in z.iter_mut().enumerate() {
                let y = BOTTOM + j as f64;
                if (q[1] - y).abs() < 0.5 && q[2] > *zj {
                    *zj = q[2];
                }
            }
        }
        if !z.iter().all(|v| v.is_finite()) {
            continue;
        }
        let mut above = z.clone();
        for j in (0..rows - 1).rev() {
            above[j] = above[j].max(above[j + 1]);
        }
        let mut below = z.clone();
        for j in 1..rows {
            below[j] = below[j].max(below[j - 1]);
        }
        out.push((0..rows).map(|j| above[j].min(below[j]) - z[j]).fold(f64::NEG_INFINITY, f64::max));
    }
    (!out.is_empty()).then(|| (median(&out), out.len()))
}

fn ids(v: &serde_json::Value) -> Vec<usize> {
    v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect()
}

/// Our lower lids on a head: per eye, the inner corner, the lower lid's edge vertices from the inner corner out, and the outer corner,
/// as (x, y). The +x eye comes first.
fn our_lids(v: &[P3], lids: &serde_json::Value) -> [Vec<[f64; 2]>; 2] {
    let mut out = [Vec::new(), Vec::new()];
    for k in ["L", "R"] {
        let e = &lids["eyes"][k];
        let edge = ids(&e["edge"]);
        let share: Vec<f64> = e["share_from_inner_corner"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        let mut low: Vec<(f64, usize)> = (0..edge.len()).filter(|&i| e["lid"][i].as_str() == Some("lower")).map(|i| (share[i], edge[i])).collect();
        low.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut line = vec![e["inner_corner"].as_u64().unwrap() as usize];
        line.extend(low.into_iter().map(|x| x.1));
        line.push(e["outer_corner"].as_u64().unwrap() as usize);
        let pts: Vec<[f64; 2]> = line.into_iter().map(|i| [v[i][0], v[i][1]]).collect();
        let k = usize::from(pts[0][0] < 0.0);
        out[k] = pts;
    }
    out
}

/// KOTOR's painted lower arches of a head, as (x, y) in the head frame. The +x eye comes first.
fn kotor_lids(h: &str, frame: &Frame) -> Option<[Vec<[f64; 2]>; 2]> {
    let path = data_dir().join("top_face_v4_inputs/link8/targets").join(format!("{h}.json"));
    if !path.exists() {
        return None;
    }
    let o = io::json(&path);
    let mut out = [Vec::new(), Vec::new()];
    for side in ["left", "right"] {
        let pts: Vec<[f64; 2]> = o[side]["lower"]
            .as_array()
            .unwrap()
            .iter()
            .map(|q| {
                let l = frame.local([q[0].as_f64().unwrap(), q[1].as_f64().unwrap(), q[2].as_f64().unwrap()]);
                [l[0], l[1]]
            })
            .collect();
        let k = usize::from(pts[0][0] < 0.0);
        out[k] = pts;
    }
    Some(out)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out_file = args.first().expect("usage: r139_bags_below_lid <out.json> <label=full build dir> ...");
    let srcs = sources(&args[1..]);
    let margin = env_f64("MARGIN", 0.5);
    let gap = env_f64("GAP", 1.5);
    let frame = Frame::head();
    let lids = io::json(&data_dir().join("lids/lid_edges.json"));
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
    let rows: Vec<Vec<Option<(f64, usize)>>> = par_map(heads.len(), |i| {
        let Some(kl) = kotor_lids(&heads[i], &frame) else {
            return vec![None; srcs.len() + 1];
        };
        let (kv, kt) = kotor_mesh(&heads[i]);
        let mut r = vec![troughs(&sample(&kv, &patch(&kv, &kt), 0.4), &xs, &kl, gap)];
        for ((_, d), (_, skin)) in srcs.iter().zip(&meshes) {
            let v = head_vertices(d, &heads[i], &frame);
            r.push(troughs(&sample(&v, &patch(&v, skin), 0.4), &xs, &our_lids(&v, &lids), gap));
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
            let _ = write!(json, "{}\"{l}\": {}, \"{l}_slices\": {}", if k > 0 { ", " } else { "" }, json_opt(v.map(|x| x.0)), v.map_or(0, |x| x.1));
        }
        json.push('}');
    }
    json.push('}');
    std::fs::write(out_file, json).unwrap_or_else(|e| panic!("{out_file}: {e}"));
    for (k, l) in labels.iter().enumerate() {
        let v: Vec<f64> = rows.iter().filter_map(|r| r[k].map(|x| x.0)).collect();
        let slices: Vec<f64> = rows.iter().filter_map(|r| r[k].map(|x| x.1 as f64)).collect();
        if k == 0 {
            println!("{l}: deepest trough under the lower lid {} mm on a typical head, {} slices read", fixed(median(&v), 2), fixed(median(&slices), 0));
            continue;
        }
        let flags: Vec<String> = heads
            .iter()
            .zip(&rows)
            .filter_map(|(h, r)| match (r[k], r[0]) {
                (Some(a), Some(b)) if a.0 > b.0 + margin => Some(format!("{h} ({:.2} mm against KOTOR's {:.2})", a.0, b.0)),
                _ => None,
            })
            .collect();
        println!(
            "{l}: deepest trough under the lower lid {} mm on a typical head, {} slices read; {} heads flagged: {}",
            fixed(median(&v), 2),
            fixed(median(&slices), 0),
            flags.len(),
            flags.join(", ")
        );
    }
}
