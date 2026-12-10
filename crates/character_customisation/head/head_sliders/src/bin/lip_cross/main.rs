//! Whether the lips pass through each other: on each head of a build, the skin edges round the mouth that cross a triangle of that skin
//! (`base_build`'s `slit::crossings`, within RADIUS mm of the opening's middle, default 20). With PAIRS=<head>, it lists that head's
//! crossings.
//!
//! Usage: `lip_cross <label=build dir> ...`   A build dir holds `<head>.bin` (4,750 float32 positions in metres) for the 57 heads.

#[allow(dead_code)]
#[path = "../base_build/mesh.rs"]
mod mesh;
#[allow(dead_code)]
#[path = "../base_build/slit.rs"]
mod slit;

use mesh::*;
use std::path::PathBuf;

fn main() {
    let data = PathBuf::from(std::env::var("HOME").unwrap()).join(".claude/tools/likeness-fit-data");
    let m = Mesh::load(&data.join("sliders/input"));
    let radius: f64 = std::env::var("RADIUS").ok().and_then(|r| r.parse().ok()).unwrap_or(20.0);
    let heads: Vec<String> = serde_json::from_slice::<serde_json::Value>(&read_bytes(&data.join("sliders/web/heads.json"))).unwrap().as_array().unwrap().iter().map(|h| h["name"].as_str().unwrap().to_string()).collect();
    for arg in std::env::args().skip(1) {
        let (lab, dir) = arg.split_once('=').expect("label=build dir");
        let mut flagged = Vec::new();
        for h in &heads {
            let full: Vec<P3> = points(&f32s(&PathBuf::from(dir).join(format!("{h}.bin"))).iter().map(|&x| x as f64).collect::<Vec<_>>());
            let hits = slit::crossings(&m, &full, radius);
            if std::env::var("PAIRS").is_ok_and(|w| w == *h) {
                let fr = Frame::new(m.eyes);
                let x: Vec<P3> = m.merged(&full).iter().map(|&q| fr.local(q)).collect();
                let n = m.normals(&x);
                let mut vs: Vec<usize> = hits.iter().flat_map(|(e, t, _)| [e.0, e.1, t[0], t[1], t[2]]).collect();
                vs.sort_unstable();
                vs.dedup();
                for v in vs {
                    println!("  vertex {v}: x {:.2} y {:.2} z {:.2}, normal {:.2} {:.2} {:.2}, lip line {}", x[v][0], x[v][1], x[v][2], n[v][0], n[v][1], n[v][2], m.lip_line[m.first[v]]);
                }
                for (e, t, p) in &hits {
                    println!("  edge {}-{} crosses triangle {t:?} at x {:.2}, y {:.2}, z {:.2}", e.0, e.1, p[0], p[1], p[2]);
                }
            }
            if !hits.is_empty() {
                flagged.push(format!("{h} {}", hits.len()));
            }
        }
        println!("{lab}: {} heads with lips passing through each other: {}", flagged.len(), flagged.join(", "));
    }
}
