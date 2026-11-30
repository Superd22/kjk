//! Prints the ellipsoid eyeball fitted to each head of a set: its radii, how far its centre lies from the old sphere's, how far behind
//! the rim's skin it lies (median and 90th percentile), how far the fit moved it back to clear the skin, and the share of the hole's
//! border it leaves uncovered, in mm.
//!
//! Usage: `ellipsoid_probe <set dir> <data dir> [head ...]`, where the data dir is likeness-fit-data (lids/lid_edges.json,
//! sliders/web/triangles.bin, sliders/input/group.bin and hidden.bin), env `CLEAR`, `MIN_CLEAR`, `ROUND`, `DEEP` (`ellipsoid::Fit`).

use head_eyes::ellipsoid::{fit, Fit};
use head_eyes::piece::{eyeball_radius, V3};

fn env(k: &str, d: f64) -> f64 {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (dir, data) = (std::path::PathBuf::from(&args[0]), std::path::PathBuf::from(&args[1]));
    let lids: serde_json::Value = serde_json::from_slice(&std::fs::read(data.join("lids/lid_edges.json")).unwrap()).unwrap();
    let u32s = |f: &str| -> Vec<u32> { std::fs::read(data.join(f)).unwrap().chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect() };
    let tris: Vec<[u32; 3]> = u32s("sliders/web/triangles.bin").chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    let group = u32s("sliders/input/group.bin");
    let hidden = std::fs::read(data.join("sliders/input/hidden.bin")).unwrap();
    let by_vertex: Vec<u8> = group.iter().map(|&g| hidden[g as usize]).collect();
    let seen = head_eyes::ellipsoid::seen(&tris, &by_vertex);
    let d = Fit::default();
    let s = Fit { clear: env("CLEAR", d.clear), min_clear: env("MIN_CLEAR", d.min_clear), cap_mm: env("CAP_MM", d.cap_mm), round: env("ROUND", d.round), deep: env("DEEP", d.deep) };
    let mut names: Vec<String> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()?.file_name().to_str()?.strip_suffix(".bin").map(String::from)).collect();
    names.sort();
    if args.len() > 2 {
        names.retain(|n| args[2..].contains(n));
    }
    for h in names {
        let b = std::fs::read(dir.join(format!("{h}.bin"))).unwrap();
        let head: Vec<V3> = b.chunks_exact(12).map(|c| [0, 1, 2].map(|k| f64::from(f32::from_le_bytes(c[4 * k..4 * k + 4].try_into().unwrap())))).collect();
        let mut line = format!("{h:22}");
        for key in ["L", "R"] {
            let e = &lids["eyes"][key];
            let ids = |k: &str| -> Vec<u32> { e[k].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect() };
            let (edge, ring) = (ids("edge"), ids("eyeball_centre_vertices"));
            let (inner, outer) = (e["inner_corner"].as_u64().unwrap() as u32, e["outer_corner"].as_u64().unwrap() as u32);
            let r_old = eyeball_radius(&head, &ring);
            let Some((el, info)) = fit(&head, &tris, &seen, &edge, inner, outer, &s) else {
                line += &format!("  {key}: no hole");
                continue;
            };
            let c_old = ring.iter().fold([0.0; 3], |m, &v| [0, 1, 2].map(|k| m[k] + head[v as usize][k] / ring.len() as f64));
            // each edge vertex's height in front of the surface along +z, in mm
            let mut gaps = Vec::new();
            for &v in &edge {
                let p = head[v as usize];
                let l = [0, 1, 2].map(|a| (0..3).map(|k| (p[k] - el.centre[k]) * el.axes[a][k]).sum::<f64>() / el.radii[a]);
                let g = 1.0 - l[0] * l[0] - l[1] * l[1];
                if g > 0.0 {
                    gaps.push(1000.0 * el.radii[2] * (l[2] - g.sqrt()));
                }
            }
            if std::env::var("EACH").is_ok() {
                let lid = e["lid"].as_array().unwrap();
                let share = e["share_from_inner_corner"].as_array().unwrap();
                for (k, &v) in edge.iter().enumerate() {
                    let p = head[v as usize];
                    let l = [0, 1, 2].map(|a| (0..3).map(|c| (p[c] - el.centre[c]) * el.axes[a][c]).sum::<f64>() / el.radii[a]);
                    let g = 1.0 - l[0] * l[0] - l[1] * l[1];
                    println!("  {key} {} {:.2}: xy {:.2} gap {:.2}", lid[k].as_str().unwrap(), share[k].as_f64().unwrap(), (l[0] * l[0] + l[1] * l[1]).sqrt(), if g > 0.0 { 1000.0 * el.radii[2] * (l[2] - g.sqrt()) } else { f64::NAN });
                }
            }
            let (lo, hi) = gaps.iter().fold((f64::MAX, f64::MIN), |(a, b), &x| (a.min(x), b.max(x)));
            let dc = [0, 1, 2].map(|k| 1000.0 * (el.centre[k] - c_old[k]));
            line += &format!(
                "  {key}: r {:.1} {:.1} {:.1} (old {:.1}) centre {:+.1} {:+.1} {:+.1} rim gap {:.2}/{:.2} back {:.2} uncovered {:.2} edge in front {:.2}..{:.2} ({} of {})",
                1000.0 * el.radii[0], 1000.0 * el.radii[1], 1000.0 * el.radii[2], r_old, dc[0], dc[1], dc[2], info.rim_gap[0], info.rim_gap[1], info.moved_back, info.uncovered, lo, hi, gaps.len(), edge.len()
            );
        }
        println!("{line}");
    }
}
