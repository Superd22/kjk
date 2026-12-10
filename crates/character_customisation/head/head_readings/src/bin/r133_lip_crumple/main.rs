//! Reading 133, crumpled skin round the mouth. A crumpled mouth shows small dents and lumps on the lips and on the skin over the upper
//! lip, and a wavy line between the lips. In the viewer's light they show as dark marks a few millimetres wide.
//!
//! Every head is our shared base mesh moved. The shared base's mouth is smooth, and a smooth change keeps it so, so a crumple is the part
//! of the head's change from the shared base that varies from one vertex to the next. At each front-facing skin vertex near the lips, the
//! reading takes the change less the mean change of its neighbours, along the vertex's normal (mm). Only that part changes the light on
//! the skin. A vertex that slides along the skin with a steep but smooth movement leaves the surface as smooth as it was. MakeHuman's
//! "Chin height", for example, moves the mouth by up to 20 mm and looks smooth. The zone is the lips and the skin within NEAR (5 mm) of
//! the lip paint's outer borders, seen from the front (head_paint's `lips.rs`). A head's value is the root mean square over the zone.
//!
//! A head is flagged when its value is over MARK (0.25 mm). The from-scratch KOTOR-average base (set `zk0`) and its heads (`zk3`), whose
//! mouths look crumpled, read 0.29 to 0.46 mm. MakeHuman's own sex base reads 0.08 mm. The heads solved on today's shared base (`zc3`),
//! and on the smoothed KOTOR-average bases, read 0.04 to 0.15 mm. Today's slider heads read 0.11 to 0.25 mm.
//!
//! Usage: `r133_lip_crumple <label=build dir> ...`, env `OUT` (json { "flagged": { label: [heads] }, "values": { label: { head: value } } }), `MARK`, `NEAR`, `BASE` (the shared base the heads are built on, as 4,750 float64 positions in metres; by default
//! `sliders/input/base.bin`), `DUMP` (a folder for
//! each head's zone, as lines of x y z and value).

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

/// Whether (x, y) lies inside the polygon.
fn inside(poly: &[[f64; 2]], x: f64, y: f64) -> bool {
    let mut c = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + n - 1) % n]);
        if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
    }
    c
}

/// The distance in x and y from (x, y) to the polyline.
fn to_line(line: &[[f64; 2]], x: f64, y: f64) -> f64 {
    line.windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let d = [b[0] - a[0], b[1] - a[1]];
            let l2 = d[0] * d[0] + d[1] * d[1];
            let t = if l2 > 0.0 {
                (((x - a[0]) * d[0] + (y - a[1]) * d[1]) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            ((a[0] + t * d[0] - x).powi(2) + (a[1] + t * d[1] - y).powi(2)).sqrt()
        })
        .fold(f64::INFINITY, f64::min)
}

struct Mesh {
    /// the vertex that stands for each vertex's merged vertex (the mesh splits some vertices along its texture seams)
    rep: Vec<usize>,
    tris: Vec<[usize; 3]>,
    nb: Vec<Vec<usize>>,
    upper: Curve,
    lower: Curve,
    base: Vec<P3>,
}

fn mesh(fr: &Frame) -> Mesh {
    let input = data().join("sliders/input");
    let group: Vec<usize> = io::u32s(&input.join("group.bin"))
        .iter()
        .map(|&g| g as usize)
        .collect();
    let first: Vec<usize> = io::u32s(&input.join("first.bin"))
        .iter()
        .map(|&f| f as usize)
        .collect();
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
    let base = io::f64s(&std::env::var("BASE").map(std::path::PathBuf::from).unwrap_or_else(|_| input.join("base.bin")))
        .as_chunks::<3>()
        .0
        .iter()
        .map(|c| fr.local(*c))
        .collect();
    Mesh {
        rep,
        tris,
        nb,
        upper: anchors("UPPER"),
        lower: anchors("LOWER"),
        base,
    }
}

/// Each zone vertex and how far its change moves it in or out of the skin, along its normal, beyond its neighbours' mean change (mm).
fn read(m: &Mesh, p: &[P3], near: f64) -> Vec<(usize, f64)> {
    let xy = |c: &Curve| -> Vec<[f64; 2]> {
        c.iter().map(|r| dot(r, p)).map(|q| [q[0], q[1]]).collect()
    };
    let ring: Vec<[f64; 2]> = xy(&m.upper)
        .into_iter()
        .chain(xy(&m.lower).into_iter().rev())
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
        if m.rep[v] != v || m.nb[v].len() < 3 || n[v][2] <= 0.0 {
            continue;
        }
        let q = p[v];
        if !inside(&ring, q[0], q[1]) && to_line(&ring, q[0], q[1]) >= near {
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
    let mark = env_f64("MARK", 0.25);
    let near = env_f64("NEAR", 5.0);
    let fr = Frame::load();
    let m = mesh(&fr);
    let heads = heads();
    let mut out = serde_json::Map::new();
    let mut flagged = serde_json::Map::new();
    for a in std::env::args().skip(1) {
        let (lab, d) = labelled(&a);
        let mut per = serde_json::Map::new();
        let mut flags = Vec::new();
        let mut names = Vec::new();
        let mut vals = Vec::new();
        for h in &heads {
            let p = fr.read_dir(&d, h);
            let zone = read(&m, &p, near);
            let rms =
                (zone.iter().map(|x| x.1 * x.1).sum::<f64>() / zone.len().max(1) as f64).sqrt();
            if let Ok(dir) = std::env::var("DUMP") {
                let t: String = zone
                    .iter()
                    .map(|&(v, x)| format!("{} {} {} {x}\n", p[v][0], p[v][1], p[v][2]))
                    .collect();
                std::fs::write(format!("{dir}/{lab}_{h}.txt"), t).unwrap();
            }
            vals.push(rms);
            if rms > mark {
                flags.push(format!("{h} ({rms:.2} mm)"));
                names.push(h.clone());
            }
            per.insert(h.clone(), serde_json::json!(rms));
        }
        println!(
            "{lab}: crumpled skin round the mouth {:.2} mm on a typical head; {} heads flagged: {}",
            median(&vals),
            flags.len(),
            flags.join(", ")
        );
        flagged.insert(lab.clone(), serde_json::json!(names));
        out.insert(lab, serde_json::Value::Object(per));
    }
    if let Ok(path) = std::env::var("OUT") {
        let all = serde_json::json!({ "flagged": flagged, "values": out });
        std::fs::write(path, serde_json::to_string(&all).unwrap()).unwrap();
    }
}
