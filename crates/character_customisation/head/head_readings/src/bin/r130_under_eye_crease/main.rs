//! Reading 130, a long crease under the eye. On a broken head, the skin under the eye is a pad outlined by one sharp edge, like the edge
//! of a region held apart from the rest of the face. The edge runs under the eye and down beside the nose, where KOTOR's skin is smooth.
//! It shows because the light changes suddenly along a line.
//!
//! The reading follows the light. It reads the normals the viewer draws (each vertex's normal, changing evenly across a triangle) on the
//! skin of the cheek under each eye (head frame: 10 to 48 mm from the middle, 12 to 46 mm below the eyes' line, the front half of the
//! head), sampled every 0.4 mm. At each point, the turn is the largest angle between its normal and the normal of a point SPAN mm (2 mm)
//! away across the skin (the line to it leaves the skin's plane by less than 30 degrees), in degrees per mm. A point whose turn is over
//! SHARP (12 degrees per mm) lies on a crease. Crease points closer than 1 mm to each other form one line. A line's length is its extent
//! along its main direction. A side's value is the length of its longest line, and a head's value the larger of its two sides'.
//!
//! Rough skin makes many short creases, so its longest line stays short. The broken pad's outline is one line 25 mm long or more.
//! KOTOR's skin is read the same way on its own mesh. A head is flagged when its longest line is over its own KOTOR head's by more than
//! MARGIN (10 mm) and over KOTOR's 90th percentile among the 57 heads.
//!
//! Usage: `r130_under_eye_crease <out.json> <label=full build dir> ...` (KOTOR is added as "kotor"). It prints each build's median and its
//! flagged heads, with the worse side of each.

#[path = "../rough_common/mod.rs"]
mod common;

use common::{Frame, FxMap, V3, dot, env_f64, f32_points, fixed, heads, json_opt, kotor, load_mesh, median, need, par_map, percentile, sample, sub};
use std::fmt::Write as _;
use std::path::PathBuf;

const SPAN: f64 = 2.0;
const STEP_MM: f64 = 0.4;
const LINK: f64 = 1.0;

fn in_zone(p: V3, side: f64, pad: f64) -> bool {
    let x = side * p[0];
    (10.0 - pad..=48.0 + pad).contains(&x) && (-46.0 - pad..=-12.0 + pad).contains(&p[1]) && p[2] > 0.0
}

/// The triangles on welded vertices: copies at one place (the layout's seams) become one vertex, as the viewer welds their normals.
fn weld(v: &[V3], t: &[[usize; 3]]) -> Vec<[usize; 3]> {
    let mut first_of: FxMap<(i64, i64, i64), usize> = FxMap::default();
    let key = |p: &V3| ((p[0] * 1e4).round() as i64, (p[1] * 1e4).round() as i64, (p[2] * 1e4).round() as i64);
    for (i, p) in v.iter().enumerate() {
        first_of.entry(key(p)).or_insert(i);
    }
    let map: Vec<usize> = v.iter().map(|p| first_of[&key(p)]).collect();
    t.iter().map(|tri| [map[tri[0]], map[tri[1]], map[tri[2]]]).collect()
}

/// The points of a cloud within `r` of each point, through a grid of cell `r`.
fn neighbours(p: &[V3], r: f64) -> Vec<Vec<usize>> {
    let key = |q: V3| ((q[0] / r).floor() as i64, (q[1] / r).floor() as i64, (q[2] / r).floor() as i64);
    let mut grid: FxMap<(i64, i64, i64), Vec<usize>> = FxMap::default();
    for (i, q) in p.iter().enumerate() {
        grid.entry(key(*q)).or_default().push(i);
    }
    p.iter()
        .enumerate()
        .map(|(i, q)| {
            let c = key(*q);
            let mut out = Vec::new();
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        for &j in grid.get(&(c.0 + dx, c.1 + dy, c.2 + dz)).map_or(&[][..], |v| v.as_slice()) {
                            if j != i && common::dist(p[j], *q) <= r {
                                out.push(j);
                            }
                        }
                    }
                }
            }
            out
        })
        .collect()
}

/// The length of the longest line of crease points of one side.
fn side_value(sp: &[V3], sn: &[V3], side: f64, sharp: f64) -> Option<f64> {
    let near: Vec<usize> = (0..sp.len()).filter(|&i| in_zone(sp[i], side, SPAN + 0.5)).collect();
    let p: Vec<V3> = near.iter().map(|&i| sp[i]).collect();
    let n: Vec<V3> = near.iter().map(|&i| sn[i]).collect();
    if p.len() < 200 {
        return None;
    }
    let nb = neighbours(&p, SPAN + 0.3);
    let hot: Vec<usize> = (0..p.len())
        .filter(|&i| in_zone(p[i], side, 0.0))
        .filter(|&i| {
            nb[i].iter().any(|&j| {
                let d = common::dist(p[j], p[i]);
                let along = dot(n[i], sub(p[j], p[i])).abs() < 0.5 * d;
                d >= SPAN - 0.3 && along && dot(n[i], n[j]).clamp(-1.0, 1.0).acos().to_degrees() / d > sharp
            })
        })
        .collect();
    let h: Vec<V3> = hot.iter().map(|&i| p[i]).collect();
    let links = neighbours(&h, LINK);
    let mut seen = vec![false; h.len()];
    let mut best = 0.0f64;
    for s in 0..h.len() {
        if seen[s] {
            continue;
        }
        let mut stack = vec![s];
        seen[s] = true;
        let mut members = Vec::new();
        while let Some(a) = stack.pop() {
            members.push(h[a]);
            for &b in &links[a] {
                if !seen[b] {
                    seen[b] = true;
                    stack.push(b);
                }
            }
        }
        if members.len() < 5 {
            continue;
        }
        let k = members.len() as f64;
        let c = [0, 1, 2].map(|d| members.iter().map(|q| q[d]).sum::<f64>() / k);
        let mut m = nalgebra::Matrix3::<f64>::zeros();
        for q in &members {
            let d = nalgebra::Vector3::new(q[0] - c[0], q[1] - c[1], q[2] - c[2]);
            m += d * d.transpose();
        }
        let e = m.symmetric_eigen();
        let a = (0..3).max_by(|&x, &y| e.eigenvalues[x].total_cmp(&e.eigenvalues[y])).expect("an axis");
        let u = e.eigenvectors.column(a);
        let along: Vec<f64> = members.iter().map(|q| (q[0] - c[0]) * u[0] + (q[1] - c[1]) * u[1] + (q[2] - c[2]) * u[2]).collect();
        let lo = along.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = along.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        best = best.max(hi - lo);
    }
    Some(best)
}

/// Both sides' values (the head's left first) of a mesh's skin triangles.
fn head_value(v: &[V3], t: &[[usize; 3]], sharp: f64) -> [Option<f64>; 2] {
    let t: Vec<[usize; 3]> = weld(v, t)
        .into_iter()
        .filter(|tri| tri.iter().any(|&i| in_zone(v[i], 1.0, SPAN + 2.0) || in_zone(v[i], -1.0, SPAN + 2.0)))
        .collect();
    let s = sample(v, &t, env_f64("STEP", STEP_MM), None);
    [1.0, -1.0].map(|side| side_value(&s.p, &s.n, side, sharp))
}

fn worst(s: [Option<f64>; 2]) -> Option<f64> {
    match s {
        [Some(a), Some(b)] => Some(a.max(b)),
        [a, b] => a.or(b),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out_file = args.first().expect("usage: r130_under_eye_crease <out.json> <label=full build dir> ...");
    let srcs: Vec<(String, PathBuf)> = args[1..].iter().map(|a| a.split_once('=').map(|(l, d)| (l.to_string(), PathBuf::from(d))).expect("label=directory")).collect();
    let margin = env_f64("MARGIN", 10.0);
    let sharp = env_f64("SHARP", 12.0);
    let frame = Frame::load();
    let meshes: Vec<Vec<[usize; 3]>> = srcs
        .iter()
        .map(|(_, d)| {
            let m = load_mesh(d);
            m.tris.iter().filter(|t| t.iter().all(|&i| m.skin[i])).copied().collect()
        })
        .collect();
    let names = heads();
    let rows: Vec<Vec<[Option<f64>; 2]>> = par_map(names.len(), |i| {
        let (kv, kt) = kotor(&names[i]);
        let mut r = vec![head_value(&kv, &kt, sharp)];
        for ((_, d), skin) in srcs.iter().zip(&meshes) {
            let v: Vec<V3> = f32_points(&need(d.join(format!("{}.full.bin", names[i])))).into_iter().map(|p| frame.local(p)).collect();
            r.push(head_value(&v, skin, sharp));
        }
        r
    });
    let kv: Vec<f64> = rows.iter().filter_map(|r| worst(r[0])).collect();
    let k90 = percentile(&kv, 90.0);
    let labels: Vec<&str> = std::iter::once("kotor").chain(srcs.iter().map(|(l, _)| l.as_str())).collect();
    let mut json = format!("{{\"kotor_p90\": {}, \"margin\": {}, \"sharp\": {}", json_opt(Some(k90)), json_opt(Some(margin)), json_opt(Some(sharp)));
    for (k, l) in labels.iter().enumerate() {
        let _ = write!(json, ", \"{l}\": {{");
        for (h, (name, row)) in names.iter().zip(&rows).enumerate() {
            let _ = write!(json, "{}\"{name}\": [{}, {}]", if h > 0 { ", " } else { "" }, json_opt(row[k][0]), json_opt(row[k][1]));
        }
        json.push('}');
    }
    println!(
        "KOTOR: longest crease under the eye, median {} mm, 90th percentile {} mm (the mark: over the head's KOTOR value by {margin} mm and over {} mm)",
        fixed(median(&kv), 1),
        fixed(k90, 1),
        fixed(k90, 1)
    );
    let mut flagged_json = String::from("{");
    for (k, l) in labels.iter().enumerate().skip(1) {
        let v: Vec<f64> = rows.iter().filter_map(|r| worst(r[k])).collect();
        let mut flags = Vec::new();
        for (name, row) in names.iter().zip(&rows) {
            let (Some(a), Some(b)) = (worst(row[k]), worst(row[0])) else { continue };
            if a > b + margin && a > k90 {
                let side = match row[k] {
                    [Some(x), Some(y)] if y > x => "right",
                    _ => "left",
                };
                flags.push((name.clone(), format!("a crease {} mm long under the {side} eye, KOTOR's longest {} mm", fixed(a, 0), fixed(b, 0))));
            }
        }
        println!("{l}: median {} mm", fixed(median(&v), 1));
        println!("  {} heads flagged: {}", flags.len(), flags.iter().map(|(h, w)| format!("{h} ({w})")).collect::<Vec<_>>().join("; "));
        let _ = write!(flagged_json, "{}\"{l}\": [{}]", if k > 1 { ", " } else { "" }, flags.iter().map(|(h, _)| format!("\"{h}\"")).collect::<Vec<_>>().join(", "));
    }
    flagged_json.push('}');
    let _ = write!(json, ", \"flagged\": {flagged_json}}}");
    std::fs::write(out_file, json).unwrap_or_else(|e| panic!("{out_file}: {e}"));
}
