//! The clean-up of the mouth corners.
//!
//! The shared base mesh has a small pleat on the lower lip at each corner of the mouth. The lip's rim curls under itself, so the skin
//! folds back: at the head's left corner, neighbouring triangles turn by up to 120 degrees, and two rim vertices face down and inward
//! while the lip round them faces forward. Past the head's right corner, the crease between the lips runs on 1 to 2 mm into the cheek.
//! In the viewer's light this shows as a small dark notch at each corner, and as a faint fold on the lower lip by the head's left corner.
//! No slider removes it, because the sliders move the pleat's vertices together with their neighbours.
//!
//! The clean-up frees the skin round each corner (the point where the lip paint's upper and lower opening edges meet), within
//! `radius_mm`: the vertices below the corner that face forward, and the vertices above it that face forward by more than
//! `upper_facing` (the z of their normal in the head frame). The crease inside the slit and the hidden mouth bag stay put. The freed
//! skin is then faired: `rounds` steps, each moving every freed vertex `step` of the way down its bending (the mean of its
//! neighbours' Laplacians less its own). The bending of a smooth patch is zero, so the pleat unfolds and the patch joins the fixed skin
//! round it without a kink. Every other vertex keeps its place exactly.

use crate::mesh::*;
use head_paint::lips::OPENING_UPPER;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Params {
    pub radius_mm: f64,
    pub upper_facing: f64,
    pub rounds: usize,
    pub step: f64,
}

/// The two corners of the mouth, in head-frame mm.
pub fn corners(fr: &Frame, full: &[P3]) -> [P3; 2] {
    [&OPENING_UPPER[0], &OPENING_UPPER[42]].map(|a| fr.local((0..3).fold([0.0; 3], |s, k| add(s, scale(full[a.vertices[k] as usize], a.weights[k])))))
}

/// The merged vertices that the clean-up frees.
pub fn freed(m: &Mesh, fr: &Frame, full: &[P3], p: &Params) -> Vec<bool> {
    let c = corners(fr, full);
    let x: Vec<P3> = m.merged(full).iter().map(|&q| fr.local(q)).collect();
    let n = m.normals(&x);
    (0..x.len())
        .map(|v| {
            let f = m.first[v];
            m.skin[f]
                && !m.mouth_bag[f]
                && c.iter().any(|c| norm(sub(x[v], *c)) < p.radius_mm && n[v][2] > if x[v][1] < c[1] { 0.0 } else { p.upper_facing })
        })
        .collect()
}

/// The full mesh with its mouth corners cleaned.
pub fn clean(m: &Mesh, full: &[P3], p: &Params) -> Vec<P3> {
    let fr = Frame::new(m.eyes);
    let free = freed(m, &fr, full, p);
    let mut x = m.merged(full);
    let ring: Vec<usize> = (0..x.len()).filter(|&v| free[v] || m.nb[v].iter().any(|&j| free[j])).collect();
    let mean = |v: usize, a: &[P3]| {
        let k = m.nb[v].len() as f64;
        m.nb[v].iter().fold([0.0; 3], |s, &j| add(s, a[j])).map(|c| c / k)
    };
    for _ in 0..p.rounds {
        let mut l = vec![[0.0; 3]; x.len()];
        for &v in &ring {
            l[v] = sub(mean(v, &x), x[v]);
        }
        for v in 0..x.len() {
            if free[v] {
                x[v] = sub(x[v], scale(sub(mean(v, &l), l[v]), p.step));
            }
        }
    }
    m.full(&x)
}
