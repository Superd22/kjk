//! The sliders' own movements at the mouth corners.
//!
//! The bases close the slit between the lips at each corner of the mouth. Many of MakeHuman's movements then open it again, because
//! they move the upper and the lower lip by different amounts near the corners. The two lips' edges lie less than a millimetre apart
//! there, but they are far apart on the mesh, and MakeHuman's targets were made for a mouth whose corners are open. A slider that
//! lifts the upper lip a little more than the lower one, or pulls one of them back, reopens the pocket at its full value.
//!
//! This step makes the two lips move together near each corner. Each movement is replaced there by its average over the space round
//! each vertex: the movements of every vertex within reach, weighted by a Gaussian of `sigma_mm` on the distance between the vertices
//! on the cleaned shared base. The average does not know which lip a vertex belongs to, so the upper and the lower lip's edges, which
//! lie close together, get almost the same movement. The replaced share is 1 within `reach_mm[0]` of a corner and falls smoothly to 0
//! at `reach_mm[1]`. Beyond that the movement keeps its values exactly. The step works on each field of a slider file and on the moves
//! of a slider without keys, so every slider made from them changes the same way. The step is linear, so a mix of sliders at any values
//! is the mix of the changed movements.

use crate::mesh::*;
use crate::mouth::corners;
use head_paint::lips::{OPENING_LOWER, OPENING_UPPER};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
pub struct Params {
    pub sigma_mm: f64,
    pub reach_mm: [f64; 2],
    pub rounds: usize,
    pub slit_mm: [f64; 2],
    pub link_fall_mm: f64,
    pub files: Vec<String>,
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The weights of the average: for each merged vertex near a corner, its share of the replaced movement and its neighbours in space
/// with their normalised Gaussian weights.
pub struct Blend {
    share: Vec<f64>,
    corner: Vec<f64>,
    link: crate::slit::Link,
    near: Vec<Vec<(usize, f64)>>,
}

pub fn blend(m: &Mesh, shared: &[P3], p: &Params) -> Blend {
    let fr = Frame::new(m.eyes);
    let k = corners(&fr, shared);
    let x: Vec<P3> = m.merged(shared).iter().map(|&q| fr.local(q)).collect();
    let line: Vec<P3> = OPENING_UPPER
        .iter()
        .chain(OPENING_LOWER.iter())
        .map(|a| fr.local((0..3).fold([0.0; 3], |s, k| add(s, scale(shared[a.vertices[k] as usize], a.weights[k])))))
        .collect();
    if std::env::var("DIAG").is_ok() {
        let ll: Vec<P3> = (0..x.len()).filter(|&v| m.lip_line[m.first[v]]).map(|v| x[v]).collect();
        let far = line.iter().map(|a| ll.iter().map(|q| norm(sub(*a, *q))).fold(f64::INFINITY, f64::min)).fold(0.0, f64::max);
        println!("the opening's points lie up to {far:.2} mm from the lip line mask");
    }
    let corner: Vec<f64> = x
        .iter()
        .map(|v| k.iter().map(|c| 1.0 - smooth((norm(sub(*v, *c)) - p.reach_mm[0]) / (p.reach_mm[1] - p.reach_mm[0]))).fold(0.0, f64::max))
        .collect();
    let share: Vec<f64> = x
        .iter()
        .zip(&corner)
        .map(|(v, c)| {
            let d = line.iter().map(|q| norm(sub(*v, *q))).fold(f64::INFINITY, f64::min);
            c.max(1.0 - smooth((d - p.slit_mm[0]) / (p.slit_mm[1] - p.slit_mm[0])))
        })
        .collect();
    let cut = 3.0 * p.sigma_mm;
    let near = (0..x.len())
        .map(|v| {
            if share[v] == 0.0 {
                return Vec::new();
            }
            let w: Vec<(usize, f64)> = (0..x.len())
                .filter_map(|j| {
                    let d = norm(sub(x[v], x[j]));
                    (d < cut).then(|| (j, (-0.5 * (d / p.sigma_mm).powi(2)).exp()))
                })
                .collect();
            let s: f64 = w.iter().map(|(_, a)| a).sum();
            w.into_iter().map(|(j, a)| (j, a / s)).collect()
        })
        .collect();
    Blend { share, corner, link: crate::slit::link_weights(m, shared, p.link_fall_mm), near }
}

/// One movement over the merged vertices, with its share near the corners replaced by the average, `rounds` times.
fn apply(b: &Blend, mv: &[P3], rounds: usize) -> Vec<P3> {
    let mut out = mv.to_vec();
    for _ in 0..rounds {
        let prev = out.clone();
        for v in 0..out.len() {
            if b.share[v] > 0.0 {
                let avg = b.near[v].iter().fold([0.0; 3], |s, &(j, w)| add(s, scale(prev[j], w)));
                out[v] = add(scale(mv[v], 1.0 - b.share[v]), scale(avg, b.share[v]));
            }
        }
    }
    out
}

/// A sparse movement (`vertices`, `moves` on the 4,750 vertices) with its corners changed. Returns whether it changed.
fn change(m: &Mesh, b: &Blend, o: &mut Value, rounds: usize) -> bool {
    let mut full = vec![[0.0; 3]; m.group.len()];
    let vs: Vec<usize> = o["vertices"].as_array().expect("vertices").iter().map(|v| v.as_u64().unwrap() as usize).collect();
    let mvs: Vec<f64> = o["moves"].as_array().expect("moves").iter().map(|v| v.as_f64().unwrap()).collect();
    for (i, &v) in vs.iter().enumerate() {
        full[v] = [mvs[3 * i], mvs[3 * i + 1], mvs[3 * i + 2]];
    }
    let merged = m.merged(&full);
    let new = crate::slit::link(m, &b.link, &apply(b, &merged, rounds));
    if new == merged {
        return false;
    }
    let mut vertices = Vec::new();
    let mut moves = Vec::new();
    for v in 0..full.len() {
        let g = m.group[v];
        let q = if new[g] != merged[g] { new[g] } else { full[v] };
        if q != [0.0; 3] {
            vertices.push(Value::from(v as u64));
            moves.extend(q.iter().map(|&c| Value::from(c)));
        }
    }
    o["vertices"] = Value::Array(vertices);
    o["moves"] = Value::Array(moves);
    true
}

/// A slider file with every field and every keyless slider's moves changed at the corners. Returns the file and how many movements
/// changed.
pub fn file(m: &Mesh, b: &Blend, mut d: Value, rounds: usize) -> (Value, usize) {
    let mut n = 0;
    if let Some(fields) = d.get_mut("fields").and_then(|f| f.as_array_mut()) {
        for f in fields {
            n += change(m, b, f, rounds) as usize;
        }
    }
    for s in d["sliders"].as_array_mut().expect("sliders") {
        if s["keys"].as_array().is_none_or(|k| k.is_empty()) && s.get("vertices").is_some() {
            n += change(m, b, s, rounds) as usize;
        }
    }
    (d, n)
}

/// The pairs across the slit near the corners, on the cleaned shared base: each skin vertex within `reach_mm[0]` of a corner whose
/// normal faces down by more than 0.5, and the nearest skin vertex below it, within 1.2 mm in height and 0.5 mm in x and z, that faces
/// down less. Each pair is (upper, lower, share), with the share of the corner weight at the upper vertex.
pub fn pairs(m: &Mesh, shared: &[P3], b: &Blend) -> Vec<(usize, usize, f64)> {
    let fr = Frame::new(m.eyes);
    let x: Vec<P3> = m.merged(shared).iter().map(|&q| fr.local(q)).collect();
    let n = m.normals(&x);
    let skin = |v: usize| m.skin[m.first[v]];
    let mut out = Vec::new();
    for u in 0..x.len() {
        if b.corner[u] < 1.0 || !skin(u) || n[u][1] > -0.5 {
            continue;
        }
        let below = (0..x.len())
            .filter(|&l| skin(l) && n[l][1] > -0.5 && x[l][1] < x[u][1] && x[u][1] - x[l][1] < 1.2)
            .filter(|&l| (x[l][0] - x[u][0]).abs() < 0.5 && (x[l][2] - x[u][2]).abs() < 0.5)
            .min_by(|&a, &c| (x[u][1] - x[a][1]).total_cmp(&(x[u][1] - x[c][1])));
        if let Some(l) = below {
            out.push((u, l, b.corner[u]));
        }
    }
    out
}

/// The largest difference between the movements of the two vertices of a pair across the slit, in mm of the head frame.
pub fn split(m: &Mesh, pairs: &[(usize, usize, f64)], mv: &[P3]) -> f64 {
    let fr = Frame::new(m.eyes);
    let merged = m.merged(mv);
    pairs.iter().map(|&(u, l, _)| norm(sub(fr.local(merged[u]), fr.local(merged[l])))).fold(0.0, f64::max)
}
