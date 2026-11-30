//! The step from the lower lid's rim down to the eyeball, on KOTOR's meshes and on a solved set.
//!
//! For each eye, at shares 0.5 to 0.9 of KOTOR's painted lower arch (`top_face_v4_inputs/link8/targets_w`), this walks up the column of
//! the painted point, seen from the front, from 5 mm under the point, until the eyeball is the front-most surface. The shelf is how far
//! the lid's front-most surface in the 1.5 mm under that height stands in front of the eyeball just above it, in head-frame mm. Our lid
//! is our skin with its lining (a triangle with a hidden vertex or a vertex of the opening's edge, as reading 143 tells it); KOTOR's lid
//! is its skin, without its lid pieces. Ours also gives how much of that column's 3 mm under the eyeball shows lining.
//!
//! Usage: `lid_shelf <served viewer2 folder> [<set dir> ...]`. Each set's eyeballs are the pushed eyeballs of `<set>/eyeballs` when that
//! folder exists. Prints one line per head with each set's widest outer shelf (the mean over shares 0.7 to 0.9 of the worse eye), and
//! the medians. With `OUT=<file>` writes { label: { head: { side: [[share, shelf, lining], ...] } } }.

#[path = "base_build/mesh.rs"]
#[allow(dead_code)]
mod mesh;

use base64::Engine;
use mesh::*;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const SHARES: [f64; 5] = [0.5, 0.6, 0.7, 0.8, 0.9];
const STEP: f64 = 0.05;
const NONE: u8 = 0;
const SKIN: u8 = 1;
const LINING: u8 = 2;
const BALL: u8 = 3;

fn floats(b64: &str) -> Vec<f32> {
    let b = base64::engine::general_purpose::STANDARD.decode(b64).expect("base64");
    b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect()
}

fn arr(v: &Value) -> P3 {
    [0, 1, 2].map(|k| v[k].as_f64().unwrap())
}

fn json_file(p: &Path) -> Value {
    serde_json::from_slice(&read_bytes(p)).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn median(mut v: Vec<f64>) -> f64 {
    v.retain(|x| x.is_finite());
    v.sort_by(f64::total_cmp);
    if v.is_empty() { f64::NAN } else { v[v.len() / 2] }
}

/// The front-most surface and its label at (x, y), seen from the front, among triangles near the column.
fn front(tris: &[([P3; 3], u8)], x: f64, y: f64) -> (f64, u8) {
    let mut best = (f64::NEG_INFINITY, NONE);
    for ([a, b, c], l) in tris {
        let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if den.abs() < 1e-12 {
            continue;
        }
        let w0 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
        let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
        let w2 = 1.0 - w0 - w1;
        if w0 >= -1e-9 && w1 >= -1e-9 && w2 >= -1e-9 {
            let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
            if z > best.0 {
                best = (z, *l);
            }
        }
    }
    best
}

/// (shelf, lining) at the painted point p: the walk up its column described in the header.
fn shelf(tris: &[([P3; 3], u8)], p: P3) -> (f64, f64) {
    let near: Vec<([P3; 3], u8)> = tris.iter().filter(|(t, _)| t.iter().any(|q| (q[0] - p[0]).abs() < 6.0 && (q[1] - p[1]).abs() < 12.0)).copied().collect();
    let col: Vec<(f64, f64, u8)> = (0..=240).map(|i| p[1] - 5.0 + i as f64 * STEP).map(|y| { let (z, l) = front(&near, p[0], y); (y, z, l) }).collect();
    let Some(top) = col.iter().position(|c| c.2 == BALL) else { return (f64::NAN, f64::NAN) };
    let yb = col[top].0;
    let rim = col[..top].iter().filter(|c| c.0 >= yb - 1.5 && c.2 != NONE).map(|c| c.1).fold(f64::NEG_INFINITY, f64::max);
    let ball = col[top..].iter().take(6).filter(|c| c.2 == BALL).map(|c| c.1).fold(f64::NEG_INFINITY, f64::max);
    let lining = col[..top].iter().filter(|c| c.0 >= yb - 3.0 && c.2 == LINING).count() as f64 * STEP;
    (if rim.is_finite() { rim - ball } else { 0.0 }, lining)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let served = PathBuf::from(&args[0]);
    let data = Path::new(&std::env::var("HOME").unwrap()).join(".claude/tools/likeness-fit-data");
    let e = f64s(&data.join("sliders/input/base_eyes.bin"));
    let fr = Frame::new([[e[0], e[1], e[2]], [e[3], e[4], e[5]]]);
    let tw = data.join("top_face_v4_inputs/link8/targets_w");
    let parts = json_file(&served.join("kotor_eye_tris.json"));
    let lids = json_file(&data.join("lids/lid_edges.json"));
    let ids = |v: &Value| -> Vec<usize> { v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect() };
    let our_tris: Vec<[usize; 3]> = read_bytes(&data.join("sliders/web/triangles.bin")).as_chunks::<12>().0.iter().map(|c| [0, 1, 2].map(|k| u32::from_le_bytes(c[4 * k..4 * k + 4].try_into().unwrap()) as usize)).collect();
    let input = data.join("sliders/input");
    let group: Vec<usize> = read_bytes(&input.join("group.bin")).as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c) as usize).collect();
    let hidden = read_bytes(&input.join("hidden.bin"));
    let mut on_edge = vec![false; hidden.len()];
    for k in ["L", "R"] {
        for v in ids(&lids["eyes"][k]["edge"]) {
            on_edge[group[v]] = true;
        }
        for pair in lids["eyes"][k]["edge_copies"].as_array().unwrap() {
            for v in ids(pair) {
                on_edge[group[v]] = true;
            }
        }
    }
    let our_lab: Vec<u8> = our_tris.iter().map(|t| if t.iter().all(|&v| hidden[group[v]] == 0 && !on_edge[group[v]]) { SKIN } else { LINING }).collect();
    let rings: Vec<Vec<u32>> = ["L", "R"].iter().map(|k| ids(&lids["eyes"][*k]["eyeball_centre_vertices"]).into_iter().map(|v| v as u32).collect()).collect();
    let ball_tris = head_eyes::ball::triangles();
    let mut heads: Vec<String> = std::fs::read_dir(&tw).unwrap().filter_map(|d| d.ok()?.file_name().into_string().ok()?.strip_suffix(".json").map(String::from)).collect();
    heads.sort();
    let sets: Vec<PathBuf> = args[1..].iter().map(PathBuf::from).collect();
    let labels: Vec<String> = std::iter::once("kotor".to_string()).chain(sets.iter().map(|s| s.file_name().unwrap().to_string_lossy().to_string())).collect();
    let mut out: Vec<serde_json::Map<String, Value>> = vec![serde_json::Map::new(); labels.len()];
    let mut worst: Vec<Vec<f64>> = vec![Vec::new(); labels.len()];
    for h in &heads {
        let t = json_file(&tw.join(format!("{h}.json")));
        let mut meshes: Vec<Option<Vec<([P3; 3], u8)>>> = Vec::new();
        // KOTOR: skin and eyeball, without lid pieces
        let head = json_file(&served.join("data/heads").join(format!("{h}.json")));
        let mut kt = Vec::new();
        for (mi, m) in head["kotor"]["materials"].as_array().unwrap().iter().enumerate() {
            let pos = floats(m["pos"].as_str().unwrap());
            let list = |key: &str| -> Vec<usize> { parts[h.as_str()][mi][key].as_array().map(|a| a.iter().map(|x| x.as_u64().unwrap() as usize).collect()).unwrap_or_default() };
            let (lid, ball) = (list("lid"), list("ball"));
            for (k, c) in pos.chunks_exact(9).enumerate() {
                if !lid.contains(&k) {
                    kt.push(([0, 1, 2].map(|j| fr.local([c[3 * j] as f64, c[3 * j + 1] as f64, c[3 * j + 2] as f64])), if ball.contains(&k) { BALL } else { SKIN }));
                }
            }
        }
        meshes.push(Some(kt));
        for s in &sets {
            let f = s.join(format!("{h}.bin"));
            if !f.exists() {
                meshes.push(None);
                continue;
            }
            let raw: Vec<P3> = read_bytes(&f).as_chunks::<12>().0.iter().map(|c| [0, 1, 2].map(|k| f64::from(f32::from_le_bytes(c[4 * k..4 * k + 4].try_into().unwrap())))).collect();
            let v: Vec<P3> = raw.iter().map(|q| fr.local(*q)).collect();
            let mut m: Vec<([P3; 3], u8)> = our_tris.iter().zip(&our_lab).map(|(t, &l)| (t.map(|i| v[i]), l)).collect();
            let pf = s.join("eyeballs").join(format!("{h}.bin"));
            let push = pf.exists().then(|| head_eyes::ball::read(&read_bytes(&pf)));
            for (ei, ring) in rings.iter().enumerate() {
                let n = ring.len() as f64;
                let c = ring.iter().fold([0.0; 3], |a, &i| [0, 1, 2].map(|k| a[k] + raw[i as usize][k] / n));
                let pu = push.as_ref().map_or(&[][..], |p| p[ei].as_slice());
                let pts: Vec<P3> = head_eyes::ball::points(c, head_eyes::piece::eyeball_radius(&raw, ring) / 1000.0, pu).iter().map(|x| fr.local(*x)).collect();
                m.extend(ball_tris.iter().map(|t| (t.map(|i| pts[i as usize]), BALL)));
            }
            meshes.push(Some(m));
        }
        let mut line = format!("{h:<22}");
        for (li, m) in meshes.iter().enumerate() {
            let Some(m) = m else { line += "      -"; continue };
            let mut sides = serde_json::Map::new();
            let mut w = f64::NEG_INFINITY;
            for side in ["left", "right"] {
                let lower: Vec<P3> = t[side]["lower"].as_array().unwrap().iter().map(|p| fr.local(arr(p))).collect();
                let rows: Vec<(f64, f64, f64)> = SHARES.iter().map(|&f| { let (a, b) = shelf(m, lower[((lower.len() - 1) as f64 * f).round() as usize]); (f, a, b) }).collect();
                let outer: Vec<f64> = rows.iter().filter(|r| r.0 >= 0.7 && r.1.is_finite()).map(|r| r.1).collect();
                if !outer.is_empty() {
                    w = w.max(outer.iter().sum::<f64>() / outer.len() as f64);
                }
                sides.insert(side.into(), json!(rows.iter().map(|r| [r.0, (r.1 * 100.0).round() / 100.0, (r.2 * 100.0).round() / 100.0]).collect::<Vec<_>>()));
            }
            line += &format!(" {w:6.2}");
            worst[li].push(w);
            out[li].insert(h.clone(), Value::Object(sides));
        }
        println!("{line}");
    }
    println!("median outer shelf, mm: {}", labels.iter().zip(&worst).map(|(l, w)| format!("{l} {:.2}", median(w.clone()))).collect::<Vec<_>>().join(", "));
    if let Ok(p) = std::env::var("OUT") {
        let all: serde_json::Map<String, Value> = labels.into_iter().zip(out).map(|(l, o)| (l, Value::Object(o))).collect();
        std::fs::write(p, serde_json::to_string(&Value::Object(all)).unwrap()).expect("OUT");
    }
}
