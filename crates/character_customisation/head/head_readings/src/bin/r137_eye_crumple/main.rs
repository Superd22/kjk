//! Reading 137, crumpled skin round the eyes. A crumpled eye shows small dents, creases and lumps on the lids and on the skin under the
//! eye. In the viewer's light they show as dark lines a few millimetres long, and the eye can look like a slit.
//!
//! It is reading 133's measure on the eyes instead of the mouth. Every head is our shared base mesh moved. A crumple is the part of the
//! head's change from the shared base that varies from one vertex to the next. At each front-facing skin vertex near the eyes, the
//! reading takes the change less the mean change of its neighbours, along the vertex's normal (mm). The zone is the skin within NEAR
//! (18 mm) of either eyeball's centre (`lids/lid_edges.json`), less the opening's own edge, whose neighbours lie on one side only. A
//! head's value is the root mean square over the zone.
//!
//! A head is flagged when its value is over MARK (0.2 mm).
//!
//! Usage: `r137_eye_crumple <label=build dir> ...`, env `OUT` (json { "flagged": { label: [heads] }, "values": { label: { head: value } } }),
//! `MARK`, `NEAR`, `BASE` (the shared base the heads are built on, as 4,750 float64 positions in metres; by default
//! `sliders/input/base.bin`), `SEXBASE` (a folder with each sex's base as `start_m.bin` and `start_f.bin`, float32 metres; when set,
//! each head's change is read from its own sex's base, and the sex comes from the set's `values.json`, or else from the base folder's
//! `mhonly.json`), `DUMP` (a folder for each head's zone, as lines of x y z and value).

#[path = "../mouth_a_common/mod.rs"]
#[allow(dead_code)]
mod common;

use common::*;
use head_readings::io;

fn env_f64(name: &str, default: f64) -> f64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot3(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

struct SexBase<'a> {
    dir: std::path::PathBuf,
    fr: &'a Frame,
}

impl SexBase<'_> {
    fn read_dir(&self, sex: &str) -> Vec<P3> {
        self.fr.read_dir(&self.dir, &format!("start_{sex}"))
    }
}

#[derive(Clone)]
struct Mesh {
    /// the vertex that stands for each vertex's merged vertex (the mesh splits some vertices along its texture seams)
    rep: Vec<usize>,
    nb: Vec<Vec<usize>>,
    tris: Vec<[usize; 3]>,
    edge: Vec<bool>,
    balls: [Vec<usize>; 2],
    base: Vec<P3>,
}

fn mesh(fr: &Frame) -> Mesh {
    let input = data().join("sliders/input");
    let group: Vec<usize> = io::u32s(&input.join("group.bin")).iter().map(|&g| g as usize).collect();
    let first: Vec<usize> = io::u32s(&input.join("first.bin")).iter().map(|&f| f as usize).collect();
    let rep: Vec<usize> = (0..VC).map(|v| first[group[v]]).collect();
    let tris: Vec<[usize; 3]> = skin_triangles()
        .into_iter()
        .map(|t| t.map(|v| rep[v]))
        .filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2])
        .collect();
    let mut nb = vec![Vec::new(); VC];
    for t in &tris {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if !nb[a].contains(&b) {
                nb[a].push(b);
            }
            if !nb[b].contains(&a) {
                nb[b].push(a);
            }
        }
    }
    let lids = io::json(&data().join("lids/lid_edges.json"));
    let mut edge = vec![false; VC];
    let ball = |k: &str| -> Vec<usize> {
        lids["eyes"][k]["eyeball_centre_vertices"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect()
    };
    for k in ["L", "R"] {
        for v in lids["eyes"][k]["edge"].as_array().unwrap() {
            edge[rep[v.as_u64().unwrap() as usize]] = true;
        }
    }
    let base = io::f64s(&std::env::var("BASE").map(std::path::PathBuf::from).unwrap_or_else(|_| input.join("base.bin")))
        .as_chunks::<3>()
        .0
        .iter()
        .map(|c| fr.local(*c))
        .collect();
    Mesh { rep, nb, tris, edge, balls: [ball("L"), ball("R")], base }
}

/// Each zone vertex and how far its change moves it in or out of the skin, along its normal, beyond its neighbours' mean change (mm).
fn read(m: &Mesh, p: &[P3], near: f64) -> Vec<(usize, f64)> {
    let centres: Vec<P3> = m
        .balls
        .iter()
        .map(|b| {
            let mut c = [0.0; 3];
            for &v in b {
                for k in 0..3 {
                    c[k] += p[v][k] / b.len() as f64;
                }
            }
            c
        })
        .collect();
    let d: Vec<P3> = p.iter().zip(&m.base).map(|(a, b)| sub(*a, *b)).collect();
    let mut n = vec![[0.0; 3]; VC];
    for t in &m.tris {
        let c = cross(sub(p[t[1]], p[t[0]]), sub(p[t[2]], p[t[0]]));
        let l = dot3(c, c).sqrt().max(1e-12);
        for &v in t {
            for k in 0..3 {
                n[v][k] += c[k] / l;
            }
        }
    }
    let mut out = Vec::new();
    for v in 0..VC {
        if m.rep[v] != v || m.edge[v] || m.nb[v].len() < 3 || n[v][2] <= 0.0 {
            continue;
        }
        if centres.iter().all(|c| dot3(sub(p[v], *c), sub(p[v], *c)).sqrt() > near) {
            continue;
        }
        let k = m.nb[v].len() as f64;
        let mut l = d[v];
        for &j in &m.nb[v] {
            for c in 0..3 {
                l[c] -= d[j][c] / k;
            }
        }
        out.push((v, (dot3(l, n[v]) / dot3(n[v], n[v]).sqrt()).abs()));
    }
    out
}

fn main() {
    let mark = env_f64("MARK", 0.2);
    let near = env_f64("NEAR", 18.0);
    let fr = Frame::load();
    let m = mesh(&fr);
    let heads = heads();
    let sexbase = std::env::var("SEXBASE").ok().map(|d| SexBase { dir: std::path::PathBuf::from(d), fr: &fr });
    let mut out = serde_json::Map::new();
    let mut flagged = serde_json::Map::new();
    for a in std::env::args().skip(1) {
        let (lab, d) = labelled(&a);
        let mut per = serde_json::Map::new();
        let mut flags = Vec::new();
        let mut names = Vec::new();
        let mut vals = Vec::new();
        for h in &heads {
            if !d.join(format!("{h}.bin")).exists() {
                continue;
            }
            let p = fr.read_dir(&d, h);
            let zone = match &sexbase {
                Some(sb) => {
                    let sexes = if d.join("values.json").exists() { io::json(&d.join("values.json")) } else { io::json(&sb.dir.join("mhonly.json")) };
                    let sex = sexes["sex"][h.as_str()].as_str().expect("the head's sex").to_string();
                    let base = sb.read_dir(&sex);
                    read(&Mesh { base, ..m.clone() }, &p, near)
                }
                None => read(&m, &p, near),
            };
            let rms = (zone.iter().map(|x| x.1 * x.1).sum::<f64>() / zone.len().max(1) as f64).sqrt();
            if let Ok(dir) = std::env::var("DUMP") {
                let t: String = zone.iter().map(|&(v, x)| format!("{} {} {} {x}\n", p[v][0], p[v][1], p[v][2])).collect();
                std::fs::write(format!("{dir}/{lab}_{h}.txt"), t).unwrap();
            }
            vals.push(rms);
            if rms > mark {
                flags.push(format!("{h} ({rms:.2} mm)"));
                names.push(h.clone());
            }
            per.insert(h.clone(), serde_json::json!(rms));
        }
        println!("{lab}: crumpled skin round the eyes {:.3} mm on a typical head; {} heads flagged: {}", median(&vals), flags.len(), flags.join(", "));
        flagged.insert(lab.clone(), serde_json::json!(names));
        out.insert(lab, serde_json::Value::Object(per));
    }
    if let Ok(path) = std::env::var("OUT") {
        let all = serde_json::json!({ "flagged": flagged, "values": out });
        std::fs::write(path, serde_json::to_string(&all).unwrap()).unwrap();
    }
}
