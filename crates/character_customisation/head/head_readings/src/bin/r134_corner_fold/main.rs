//! Reading 134, folded skin at the mouth corners. Our shared base mesh has a small pleat on the lower lip by each corner of the mouth:
//! the lip's rim curls under itself, so the skin folds back. In the viewer's light it shows as a small dark notch at the corner and a
//! faint fold on the lower lip. Reading 133 cannot see it, because it reads each head's change from the shared base, and the pleat is
//! in the shared base itself.
//!
//! A fold turns the skin away from the camera and back. The reading looks at the corners from the front and from YAW (35) degrees to
//! each side, and adds up the length of the skin edges within NEAR (4 mm) of each corner where one of the two triangles faces the
//! camera and the other faces away. The line between the lips is left out: an edge whose one triangle faces up by more than 0.5 and
//! whose other faces down by more is the lips' own crease. A corner is the point where the lip paint's upper and lower opening edges
//! meet. A head's value is its larger corner (mm).
//!
//! A head is flagged when its value is over MARK (0.5 mm). The shared base mesh reads 1.40 mm at the head's left corner and 0 at its
//! right corner. The shared base after the clean-up of the base-building command (head_sliders' `base_build`) reads 0 at both.
//!
//! Usage: `r134_corner_fold <label=build dir> ...`, env `OUT` (json { "flagged": { label: [heads] }, "values": { label: { head: value } } }), `MARK`, `NEAR`, `YAW`.

#[path = "../mouth_a_common/mod.rs"]
#[allow(dead_code)]
mod common;

use common::*;
use head_readings::io;

fn env_f64(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot3(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn len(a: P3) -> f64 {
    dot3(a, a).sqrt()
}

/// The merged skin triangles outside the mouth bag: the mesh splits some vertices along its texture seams, and a fold is read across
/// them as across any other edge.
fn triangles() -> Vec<[usize; 3]> {
    let input = data().join("sliders/input");
    let group = io::u32s(&input.join("group.bin"));
    let first = io::u32s(&input.join("first.bin"));
    let bag = io::u8s(&input.join("extra/mouth_bag.bin"));
    let rep: Vec<usize> = (0..VC).map(|v| first[group[v] as usize] as usize).collect();
    skin_triangles()
        .into_iter()
        .filter(|t| t.iter().all(|&v| bag[v] == 0))
        .map(|t| t.map(|v| rep[v]))
        .filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2])
        .collect()
}

/// The length of folded edges within `near` of each corner (mm).
fn read(tris: &[[usize; 3]], corner: [&Curve; 2], p: &[P3], near: f64, yaw: f64) -> [f64; 2] {
    let c = corner.map(|k| dot(&k[0], p));
    let mut edges: std::collections::BTreeMap<(usize, usize), Vec<P3>> = Default::default();
    for t in tris {
        let n = cross(sub(p[t[1]], p[t[0]]), sub(p[t[2]], p[t[0]]));
        let l = len(n).max(1e-30);
        let n = n.map(|x| x / l);
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            edges.entry((a.min(b), a.max(b))).or_default().push(n);
        }
    }
    let mut out = [0.0; 2];
    for (&(a, b), ns) in &edges {
        if ns.len() != 2 || (ns[0][1].max(ns[1][1]) > 0.5 && ns[0][1].min(ns[1][1]) < -0.5) {
            continue;
        }
        let mid = [0, 1, 2].map(|k| (p[a][k] + p[b][k]) / 2.0);
        for y in [-yaw, 0.0, yaw] {
            let d = [y.to_radians().sin(), 0.0, y.to_radians().cos()];
            if dot3(ns[0], d) * dot3(ns[1], d) < 0.0 {
                for k in 0..2 {
                    if len(sub(mid, c[k])) < near {
                        out[k] += len(sub(p[a], p[b]));
                    }
                }
            }
        }
    }
    out
}

fn main() {
    let mark = env_f64("MARK", 0.5);
    let near = env_f64("NEAR", 4.0);
    let yaw = env_f64("YAW", 35.0);
    let fr = Frame::load();
    let tris = triangles();
    let op = opening();
    let ends: Curve = vec![op.upper[0].clone(), op.upper[42].clone()];
    let (c0, c1): (Curve, Curve) = (vec![ends[0].clone()], vec![ends[1].clone()]);
    let heads = heads();
    let mut out = serde_json::Map::new();
    let mut flagged = serde_json::Map::new();
    for a in std::env::args().skip(1) {
        let (lab, d) = labelled(&a);
        let mut per = serde_json::Map::new();
        let (mut flags, mut names, mut vals) = (Vec::new(), Vec::new(), Vec::new());
        for h in &heads {
            let p = fr.read_dir(&d, h);
            let r = read(&tris, [&c0, &c1], &p, near, yaw);
            let v = r[0].max(r[1]);
            vals.push(v);
            if v > mark {
                flags.push(format!("{h} ({:.2} mm at the head's right corner, {:.2} mm at its left)", r[0], r[1]));
                names.push(h.clone());
            }
            per.insert(h.clone(), serde_json::json!(v));
        }
        println!("{lab}: folded skin at the mouth corners {:.2} mm on a typical head; {} heads flagged: {}", median(&vals), flags.len(), flags.join(", "));
        flagged.insert(lab.clone(), serde_json::json!(names));
        out.insert(lab, serde_json::Value::Object(per));
    }
    if let Ok(path) = std::env::var("OUT") {
        std::fs::write(path, serde_json::to_string(&serde_json::json!({ "flagged": flagged, "values": out })).unwrap()).unwrap();
    }
}
