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
//! Since 2026-12-01 the reading also reads KOTOR's own corners the same way, from the scorecard's file of KOTOR's lips, and a head is
//! flagged only when its value is over KOTOR's own by MARK, because KOTOR's corners do have folds and pockets of their own (set
//! `AGAINST_KOTOR=0` for the old absolute mark).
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
    read_at(tris, corner.map(|k| dot(&k[0], p)), p, near, yaw)
}

fn read_at(tris: &[[usize; 3]], c: [P3; 2], p: &[P3], near: f64, yaw: f64) -> [f64; 2] {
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

/// KOTOR's own mouth corners of a head, from the scorecard's file of KOTOR's lips: at each half width, at the line's height there, on
/// the front-most skin of KOTOR's mesh within 1.5 mm.
fn kotor_corners(lips: &serde_json::Value, h: &str, fr: &Frame) -> Option<([P3; 2], Vec<P3>, Vec<[usize; 3]>)> {
    let k = &lips[h];
    let halves = [k["halves"][0].as_f64()?, k["halves"][1].as_f64()?];
    let (v, f) = kotor_mesh(fr, h);
    let mut out = [[0.0; 3]; 2];
    for s in 0..2 {
        let cols = k["columns"][s].as_array()?;
        let last = cols.iter().filter(|c| c["line"][1].as_f64().is_some()).max_by(|a, b| a["x"].as_f64().unwrap().total_cmp(&b["x"].as_f64().unwrap()))?;
        let (x, y) = ([1.0, -1.0][s] * halves[s], last["line"][1].as_f64()?);
        // the front-most vertex within 2.5 mm of the corner, else the nearest vertex within 6 mm
        let mut z = v.iter().filter(|p| (p[0] - x).abs() < 2.5 && (p[1] - y).abs() < 2.5).map(|p| p[2]).fold(f64::NEG_INFINITY, f64::max);
        if !z.is_finite() {
            let near = v.iter().min_by(|a, b| ((a[0] - x).powi(2) + (a[1] - y).powi(2)).total_cmp(&((b[0] - x).powi(2) + (b[1] - y).powi(2))))?;
            if (near[0] - x).powi(2) + (near[1] - y).powi(2) > 36.0 {
                return None;
            }
            z = near[2];
        }
        out[s] = [x, y, z];
    }
    Some((out, v, f))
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
    let kl = lips(&data().join("makehuman_test/mouth/mouth13/values/lips_kotor_m13.json"));
    let against_kotor = std::env::var("AGAINST_KOTOR").map(|v| v != "0").unwrap_or(true);
    // KOTOR's own value per head: its corners read the same way on its own mesh
    let kotor: std::collections::HashMap<String, f64> = heads
        .iter()
        .filter_map(|h| {
            let (c, v, f) = kotor_corners(&kl, h, &fr)?;
            let r = read_at(&f, c, &v, near, yaw);
            Some((h.clone(), r[0].max(r[1])))
        })
        .collect();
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
            let Some(k) = kotor.get(h).copied() else {
                eprintln!("{h}: no KOTOR corner, not flagged");
                per.insert(h.clone(), serde_json::json!(v));
                continue;
            };
            if v > mark + if against_kotor { k } else { 0.0 } {
                flags.push(format!("{h} ({:.2} mm at the head's right corner, {:.2} mm at its left; KOTOR {k:.2})", r[0], r[1]));
                names.push(h.clone());
            }
            per.insert(h.clone(), serde_json::json!(v));
        }
        println!("{lab}: folded skin at the mouth corners {:.2} mm on a typical head (KOTOR {:.2}); {} heads flagged{}: {}", median(&vals), median(&kotor.values().copied().collect::<Vec<_>>()), flags.len(), if against_kotor { " beyond KOTOR's own corners" } else { "" }, flags.join(", "));
        flagged.insert(lab.clone(), serde_json::json!(names));
        out.insert(lab, serde_json::Value::Object(per));
    }
    if let Ok(path) = std::env::var("OUT") {
        std::fs::write(path, serde_json::to_string(&serde_json::json!({ "flagged": flagged, "values": out })).unwrap()).unwrap();
    }
}
