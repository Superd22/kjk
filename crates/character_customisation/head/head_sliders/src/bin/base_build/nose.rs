//! The nose's tip.
//!
//! The bases' nose tip is sharper than KOTOR's. Reading 128 measures each vertex's relief, its offset along the normal from the skin
//! smoothed by 12 rounds of Laplacian smoothing. On the tip and down the middle of the nose, the cleaned shared base stands about
//! 1.5 mm further out from its smoothed skin than KOTOR's heads do, on every head. The free fits' average takes a little of it off, and
//! the solve a little more, but no slider takes the rest off: on `zb2s3`, 16 heads still read past reading 128's broken mark.
//!
//! The step smooths the skin the way reading 128 does (`rounds` steps, each moving every vertex half way to the mean of its neighbours),
//! and keeps only `keep` of each vertex's relief over that smoothed skin near the tip. The share taken off is full within `reach_mm[0]`
//! of the tip and falls smoothly to nothing at `reach_mm[1]`. The tip is the skin vertex that lies furthest forward between 15 mm and
//! 45 mm below the eyes' line.

use crate::mesh::*;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Params {
    pub rounds: usize,
    pub keep: f64,
    pub reach_mm: [f64; 2],
    pub roundness: Roundness,
}

/// The "Nose tip roundness" slider.
#[derive(Deserialize)]
pub struct Roundness {
    pub name: String,
    pub reach_mm: [f64; 2],
    pub ridge: f64,
    pub fine_rounds: usize,
    pub scale: f64,
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The merged vertices in the head frame, the nose tip among them, and the skin smoothed `rounds` times.
fn tip_and_smoothed(m: &Mesh, full: &[P3], rounds: usize) -> (Frame, Vec<P3>, usize, Vec<P3>) {
    let fr = Frame::new(m.eyes);
    let x: Vec<P3> = m.merged(full).iter().map(|&q| fr.local(q)).collect();
    let tip = (0..x.len())
        .filter(|&v| m.skin[m.first[v]] && x[v][1] < -15.0 && x[v][1] > -45.0)
        .max_by(|&a, &b| x[a][2].total_cmp(&x[b][2]))
        .expect("a nose tip");
    let mut s = x.clone();
    for _ in 0..rounds {
        let prev = s.clone();
        for v in 0..s.len() {
            let k = m.nb[v].len() as f64;
            let mean = m.nb[v].iter().fold([0.0; 3], |a, &j| add(a, prev[j])).map(|c| c / k);
            s[v] = add(prev[v], scale(sub(mean, prev[v]), 0.5));
        }
    }
    (fr, x, tip, s)
}

fn reach(x: &[P3], tip: usize, v: usize, r: [f64; 2]) -> f64 {
    1.0 - smooth((norm(sub(x[v], x[tip])) - r[0]) / (r[1] - r[0]))
}

/// The full mesh with its nose tip softened.
pub fn soften(m: &Mesh, full: &[P3], p: &Params) -> Vec<P3> {
    let (fr, x, tip, s) = tip_and_smoothed(m, full, p.rounds);
    let mut out = m.merged(full);
    for v in 0..x.len() {
        let w = reach(&x, tip, v, p.reach_mm);
        if w > 0.0 && m.skin[m.first[v]] {
            out[v] = fr.world(sub(x[v], scale(sub(x[v], s[v]), (1.0 - p.keep) * w)));
        }
    }
    m.full(&out)
}

/// The "Nose tip roundness" slider as a slider without keys: at +1 every skin vertex near the tip moves by `scale` times the difference
/// between the skin smoothed `fine_rounds` times and the skin smoothed `rounds` times, so the tip loses that share of its relief and is
/// rounder; at -1 it moves the same way out, and the tip is sharper. The light smoothing keeps the base's small dents and lumps
/// out of the movement, so the slider does not deepen them. The movement is full within `reach_mm[0]` of the tip and falls smoothly to nothing at `reach_mm[1]`.
pub fn roundness(m: &Mesh, base: &[P3], p: &Params) -> serde_json::Value {
    let (fr, x, tip, s) = tip_and_smoothed(m, base, p.rounds);
    let (_, _, _, fine) = tip_and_smoothed(m, base, p.roundness.fine_rounds);
    let mut mv = vec![[0.0; 3]; x.len()];
    for v in 0..x.len() {
        let w = reach(&x, tip, v, p.roundness.reach_mm);
        if w > 0.0 && m.skin[m.first[v]] {
            mv[v] = sub(fr.world(add(x[v], scale(sub(s[v], fine[v]), w * p.roundness.scale))), fr.world(x[v]));
        }
    }
    let full = m.full(&mv);
    let vertices: Vec<usize> = (0..full.len()).filter(|&v| full[v] != [0.0; 3]).collect();
    let moves: Vec<f64> = vertices.iter().flat_map(|&v| full[v]).collect();
    serde_json::json!({
        "name": p.roundness.name, "kind": "shape", "zone": "nose", "unit": "", "low": -1.0, "high": 1.0, "group": "base", "ridge": p.roundness.ridge,
        "hint": "Rounder at +1, sharper at -1. Made by base_build from the shared base's own relief at the nose tip.",
        "keys": [], "vertices": vertices, "moves": moves,
    })
}
