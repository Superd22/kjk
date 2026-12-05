//! The KOTOR-average base of each sex, on the cleaned shared base.
//!
//! The male base is the average of the 32 male heads' free fits, and the female base the average of the 25 female heads' free fits.
//! These free fits start from MakeHuman's own sex base and hold nothing round the eyes (free-fit-v2's `free_fit`). Away from the mouth,
//! a base is that average exactly. Round the mouth, the fits follow KOTOR's coarse lip triangles and the slit between its lips, and
//! their average keeps the dents and lumps this leaves. So within `near_mm[0]` of the line between the lips, a base is the cleaned
//! shared base plus the fits' average change from it, smoothed by `rounds` rounds of Taubin smoothing (a step toward the mean of the
//! neighbours, then a slightly larger step back). Beyond `near_mm[1]` it is the average itself, and in between the share of the
//! smoothed change falls smoothly. Distances are measured on the cleaned shared base.
//!
//! With `link_slit`, the smoothing also treats the two edges of the slit as neighbours: the vertex that carries most of each point of
//! the lip paint's upper opening edge is linked to the one that carries most of the same point of the lower edge. Without the links,
//! the two lips are far apart on the mesh, so the fits' average could move them differently and make the lips pass through each other.

use crate::mesh::*;
use head_paint::lips::{OPENING_LOWER, OPENING_UPPER};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Params {
    pub rounds: usize,
    pub near_mm: [f64; 2],
    pub link_slit: bool,
}

/// The neighbours used by the smoothing: the mesh's, plus the links across the slit.
fn neighbours(m: &Mesh, p: &Params) -> Vec<Vec<usize>> {
    let mut nb = m.nb.clone();
    if p.link_slit {
        let top = |a: &head_paint::folds::Anchor| {
            let k = (0..3).max_by(|&i, &j| a.weights[i].total_cmp(&a.weights[j])).unwrap();
            m.group[a.vertices[k] as usize]
        };
        for k in 1..42 {
            let (u, l) = (top(&OPENING_UPPER[k]), top(&OPENING_LOWER[k]));
            if u != l && !nb[u].contains(&l) {
                nb[u].push(l);
                nb[l].push(u);
            }
        }
    }
    nb
}

/// The share of the smoothed change at each merged vertex.
fn shares(m: &Mesh, shared: &[P3], p: &Params) -> Vec<f64> {
    let line: Vec<P3> = (0..shared.len()).filter(|&v| m.lip_line[v]).map(|v| scale(shared[v], 1000.0)).collect();
    m.first
        .iter()
        .map(|&f| {
            let q = scale(shared[f], 1000.0);
            let d = line.iter().map(|l| norm(sub(q, *l))).fold(f64::INFINITY, f64::min);
            let t = ((d - p.near_mm[0]) / (p.near_mm[1] - p.near_mm[0])).clamp(0.0, 1.0);
            1.0 - t * t * (3.0 - 2.0 * t)
        })
        .collect()
}

/// The base of a sex from its fits (full meshes in metres) on the cleaned shared base.
pub fn base(m: &Mesh, shared: &[P3], fits: &[Vec<P3>], p: &Params) -> Vec<P3> {
    let n = fits.len() as f64;
    let avg: Vec<P3> = (0..shared.len()).map(|v| fits.iter().fold([0.0; 3], |s, f| add(s, f[v])).map(|c| c / n)).collect();
    let b = m.merged(shared);
    let own: Vec<P3> = m.merged(&avg).iter().zip(&b).map(|(a, b)| sub(*a, *b)).collect();
    let nb = neighbours(m, p);
    let mut d = own.clone();
    for _ in 0..p.rounds {
        for lam in [0.5, -0.53] {
            let step: Vec<P3> = (0..d.len())
                .map(|i| {
                    if nb[i].is_empty() {
                        return [0.0; 3];
                    }
                    let k = nb[i].len() as f64;
                    scale(sub(nb[i].iter().fold([0.0; 3], |s, &j| add(s, d[j])).map(|c| c / k), d[i]), lam)
                })
                .collect();
            for (q, s) in d.iter_mut().zip(&step) {
                *q = add(*q, *s);
            }
        }
    }
    let w = shares(m, shared, p);
    let merged: Vec<P3> = (0..b.len()).map(|i| add(b[i], add(scale(d[i], w[i]), scale(own[i], 1.0 - w[i])))).collect();
    m.full(&merged)
}
