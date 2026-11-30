//! How far behind KOTOR's painted eye outline its real surface lies, seen from the front.
//!
//! `kotor_white` traced each opening on KOTOR's own eyeball sphere. KOTOR's eyeball mesh is a cap of 16 to 33 triangles whose faces lie
//! well inside that sphere toward the corners, and KOTOR's skin beside the outer corner and under the lower lid lies inside it too. So
//! for each point of each arch (`top_face_v4_inputs/link8/targets_w`), this reads the front-most surface of KOTOR's skin and eyeball
//! (not its lid pieces) straight behind the point, seen from the front, and gives how far behind the point it lies, in head-frame mm.
//! A point with no surface within `REACH` mm behind or in front gets 0.
//!
//! `kotor_rim_depth <served viewer2 folder> <out dir>` writes one `<head>.json` per head, { side: { "upper": [mm, ...], "lower": [...] } },
//! and prints the medians.

#[path = "base_build/mesh.rs"]
#[allow(dead_code)]
mod mesh;

use base64::Engine;
use mesh::*;
use serde_json::Value;
use std::path::{Path, PathBuf};

const REACH: f64 = 8.0;

fn floats(b64: &str) -> Vec<f32> {
    let b = base64::engine::general_purpose::STANDARD.decode(b64).expect("base64");
    b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect()
}

fn arr(v: &Value) -> P3 {
    [0, 1, 2].map(|k| v[k].as_f64().unwrap())
}

fn json(p: &Path) -> Value {
    serde_json::from_slice(&read_bytes(p)).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    if v.is_empty() { f64::NAN } else { v[v.len() / 2] }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let served = PathBuf::from(&args[0]);
    let out = PathBuf::from(&args[1]);
    std::fs::create_dir_all(&out).expect("out dir");
    let data = Path::new(&std::env::var("HOME").unwrap()).join(".claude/tools/likeness-fit-data");
    let e = f64s(&data.join("sliders/input/base_eyes.bin"));
    let fr = Frame::new([[e[0], e[1], e[2]], [e[3], e[4], e[5]]]);
    let tw = data.join("top_face_v4_inputs/link8/targets_w");
    let parts = json(&served.join("kotor_eye_tris.json"));
    let mut heads: Vec<String> = std::fs::read_dir(&tw).unwrap().filter_map(|d| d.ok()?.file_name().into_string().ok()?.strip_suffix(".json").map(String::from)).collect();
    heads.sort();
    let (mut corner, mut lower_outer, mut upper_mid) = (Vec::new(), Vec::new(), Vec::new());
    for h in &heads {
        let t = json(&tw.join(format!("{h}.json")));
        let head = json(&served.join("data/heads").join(format!("{h}.json")));
        let mut tris: Vec<[P3; 3]> = Vec::new();
        for (mi, m) in head["kotor"]["materials"].as_array().unwrap().iter().enumerate() {
            let pos = floats(m["pos"].as_str().unwrap());
            let lid: Vec<usize> = parts[h.as_str()][mi]["lid"].as_array().map(|a| a.iter().map(|x| x.as_u64().unwrap() as usize).collect()).unwrap_or_default();
            for (k, c) in pos.chunks_exact(9).enumerate() {
                if !lid.contains(&k) {
                    tris.push([0, 1, 2].map(|j| fr.local([c[3 * j] as f64, c[3 * j + 1] as f64, c[3 * j + 2] as f64])));
                }
            }
        }
        // the front-most surface at (x, y), seen from the front, within REACH of z
        let front = |x: f64, y: f64, z: f64| -> Option<f64> {
            let mut best: Option<f64> = None;
            for [a, b, c] in &tris {
                let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
                if den.abs() < 1e-12 {
                    continue;
                }
                let w0 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
                let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
                let w2 = 1.0 - w0 - w1;
                if w0 >= -1e-9 && w1 >= -1e-9 && w2 >= -1e-9 {
                    let zz = w0 * a[2] + w1 * b[2] + w2 * c[2];
                    if (zz - z).abs() < REACH && best.is_none_or(|q| zz > q) {
                        best = Some(zz);
                    }
                }
            }
            best
        };
        let mut sides = serde_json::Map::new();
        for side in ["left", "right"] {
            let mut lids = serde_json::Map::new();
            for lid in ["upper", "lower"] {
                let d: Vec<f64> = t[side][lid].as_array().unwrap().iter().map(|p| { let q = fr.local(arr(p)); front(q[0], q[1], q[2]).map_or(0.0, |z| q[2] - z) }).collect();
                if lid == "upper" {
                    corner.push(*d.last().unwrap());
                    upper_mid.push(d[d.len() / 2]);
                } else {
                    lower_outer.push(d[(d.len() * 4) / 5]);
                }
                lids.insert(lid.into(), serde_json::json!(d.iter().map(|x| (x * 1000.0).round() / 1000.0).collect::<Vec<_>>()));
            }
            sides.insert(side.into(), Value::Object(lids));
        }
        std::fs::write(out.join(format!("{h}.json")), serde_json::to_string(&Value::Object(sides)).unwrap()).expect("out file");
    }
    println!("median mm behind the outline: outer corner {:.2}, lower lid at 80% {:.2}, upper lid middle {:.2}", median(corner), median(lower_outer), median(upper_mid));
}
