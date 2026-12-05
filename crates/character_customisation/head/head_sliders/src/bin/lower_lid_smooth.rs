//! A test of whether smoothing the lower lid's first rings of outer skin removes the fold that reading 144 sees as a hole under the outer
//! lower lid. Copies a solved set and moves each vertex of the lower paths' rings 1 to `RINGS` (3 if unset) toward the mean of its mesh
//! neighbours, `ITER` times (10 if unset), with the edge and the skin past those rings held. Only the heads' `.bin` files change, so the
//! result is for the readings, not for viewer 2.
//!
//! Usage: `lower_lid_smooth <bases dir> <solved set dir> <out set dir>`.

#[path = "base_build/mesh.rs"]
#[allow(dead_code)]
mod mesh;

use head_eyes::piece::{EyeEdge, LidRig};
use mesh::*;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (bases, set, out) = (PathBuf::from(&args[0]), PathBuf::from(&args[1]), PathBuf::from(&args[2]));
    let rings: usize = std::env::var("RINGS").ok().map_or(3, |v| v.parse().expect("RINGS"));
    let iters: usize = std::env::var("ITER").ok().map_or(10, |v| v.parse().expect("ITER"));
    let data = Path::new(&std::env::var("HOME").unwrap()).join(".claude/tools/likeness-fit-data");
    let lids: Value = serde_json::from_slice(&read_bytes(&data.join("lids/lid_edges.json"))).unwrap();
    let u = |v: &Value| v.as_u64().unwrap() as u32;
    let eyes: Vec<EyeEdge> = ["L", "R"]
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
    let tris: Vec<[u32; 3]> = read_bytes(&data.join("sliders/web/triangles.bin")).as_chunks::<12>().0.iter().map(|c| [0, 1, 2].map(|k| u32::from_le_bytes(c[4 * k..4 * k + 4].try_into().unwrap()))).collect();
    let base: Vec<P3> = f64s(&bases.join("base.bin")).as_chunks::<3>().0.to_vec();
    let rig = LidRig::new(&tris, &base, &eyes);
    let n = base.len();
    let mut free = vec![false; n];
    for eye in &rig.eyes {
        for path in &eye.lower {
            for &v in path.iter().skip(1).take(rings) {
                free[v as usize] = true;
            }
        }
    }
    let mut nb: Vec<Vec<usize>> = vec![Vec::new(); n];
    for t in &tris {
        for a in 0..3 {
            for b in 0..3 {
                if a != b {
                    nb[t[a] as usize].push(t[b] as usize);
                }
            }
        }
    }
    std::fs::create_dir_all(&out).unwrap();
    for entry in std::fs::read_dir(&set).unwrap() {
        let p = entry.unwrap().path();
        let name = p.file_name().unwrap().to_owned();
        if p.is_dir() {
            continue;
        }
        if p.extension().is_none_or(|e| e != "bin") {
            std::fs::copy(&p, out.join(&name)).unwrap();
            continue;
        }
        let mut q: Vec<[f32; 3]> = read_bytes(&p).as_chunks::<12>().0.iter().map(|c| [0, 1, 2].map(|k| f32::from_le_bytes(c[4 * k..4 * k + 4].try_into().unwrap()))).collect();
        for _ in 0..iters {
            let prev = q.clone();
            for v in (0..n).filter(|&v| free[v]) {
                let k = nb[v].len() as f32;
                let m = nb[v].iter().fold([0.0f32; 3], |s, &w| [s[0] + prev[w][0] / k, s[1] + prev[w][1] / k, s[2] + prev[w][2] / k]);
                q[v] = [0, 1, 2].map(|a| 0.5 * prev[v][a] + 0.5 * m[a]);
            }
        }
        let bytes: Vec<u8> = q.iter().flat_map(|x| x.iter().flat_map(|f| f.to_le_bytes())).collect();
        std::fs::write(out.join(&name), bytes).unwrap();
    }
    println!("{} vertices smoothed", free.iter().filter(|&&f| f).count());
}
