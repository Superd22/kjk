//! The slit between the lips on the KOTOR-average bases.
//!
//! The average's change closes the slit. On the female base, the lip paint's upper opening edge ends up 0.22 mm under the lower one in
//! the middle of the mouth, so the lips pass through each other there, and the sliders that lower the upper lip a little more than the
//! lower one take it to 0.3 to 0.6 mm (reading 52). On the cleaned shared base the slit is 0.6 to 0.8 mm high in the middle.
//!
//! The step gives each base the shared base's slit height again. At each of the 43 points of the opening, from corner to corner, it
//! reads the height between the two edges on the shared base and on the average, and the average's middle. Each vertex within
//! `fall_mm` of the middle (in height) then moves up or down by half the difference, read at its x along the lip. Which lip a vertex
//! belongs to is read on the shared base, where the slit is open: above its middle is the upper lip. A vertex inside the slit takes a
//! share of the move in proportion to its height from the middle, so the slit's inner walls stay in one piece. The move falls smoothly
//! to nothing at `fall_mm` above and below the middle, and outside the lip's width.

use crate::mesh::*;
use head_paint::folds::Anchor;
use head_paint::lips::{OPENING_LOWER, OPENING_UPPER};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Params {
    pub fall_mm: f64,
    pub floor_mm: f64,
    pub after_corners: bool,
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The opening's points as (x, middle y, height), in the head frame, from corner to corner.
fn opening(fr: &Frame, full: &[P3]) -> Vec<(f64, f64, f64)> {
    let at = |a: &Anchor| fr.local((0..3).fold([0.0; 3], |s, k| add(s, scale(full[a.vertices[k] as usize], a.weights[k] as f64))));
    OPENING_UPPER
        .iter()
        .zip(OPENING_LOWER.iter())
        .map(|(u, l)| {
            let (u, l) = (at(u), at(l));
            (0.5 * (u[0] + l[0]), 0.5 * (u[1] + l[1]), u[1] - l[1])
        })
        .collect()
}

/// Linear interpolation of the points' values at x; None outside the lip's width.
fn at(pts: &[(f64, [f64; 2])], x: f64) -> Option<[f64; 2]> {
    pts.windows(2).find(|w| (w[0].0 - x) * (w[1].0 - x) <= 0.0 && w[0].0 != w[1].0).map(|w| {
        let t = (x - w[0].0) / (w[1].0 - w[0].0);
        [0, 1].map(|k| w[0].1[k] + t * (w[1].1[k] - w[0].1[k]))
    })
}

/// The base `avg` with the shared base's slit height.
pub fn restore(m: &Mesh, shared: &[P3], avg: &[P3], p: &Params) -> Vec<P3> {
    let fr = Frame::new(m.eyes);
    let (s, a) = (opening(&fr, shared), opening(&fr, avg));
    let mut on_shared: Vec<(f64, [f64; 2])> = s.iter().map(|&(x, mid, h)| (x, [mid, h])).collect();
    let mut change: Vec<(f64, [f64; 2])> = a.iter().zip(&s).map(|(&(x, mid, h), &(_, _, hs))| (x, [mid, (hs.min(p.floor_mm) - h).max(0.0)])).collect();
    on_shared.sort_by(|p, q| p.0.total_cmp(&q.0));
    change.sort_by(|p, q| p.0.total_cmp(&q.0));
    let xs: Vec<P3> = m.merged(shared).iter().map(|&q| fr.local(q)).collect();
    let mut out: Vec<P3> = m.merged(avg).iter().map(|&q| fr.local(q)).collect();
    for v in 0..out.len() {
        let (Some([mid_s, h_s]), Some([mid_a, d])) = (at(&on_shared, xs[v][0]), at(&change, out[v][0])) else { continue };
        let off = xs[v][1] - mid_s;
        let side = (off / (0.5 * h_s).max(1e-6)).clamp(-1.0, 1.0);
        let w = 1.0 - smooth((out[v][1] - mid_a).abs() / p.fall_mm);
        out[v][1] += 0.5 * d * side * w;
    }
    m.full(&out.iter().map(|&q| fr.world(q)).collect::<Vec<_>>())
}

/// The weights that make the two lips move together across the slit: for each merged vertex, its x along the lip and its signed share
/// (+ on the upper lip, - on the lower), both read on the cleaned shared base as `restore` reads them.
pub struct Link {
    x: Vec<f64>,
    side: Vec<f64>,
    anchor_x: Vec<f64>,
}

pub fn link_weights(m: &Mesh, shared: &[P3], fall_mm: f64) -> Link {
    let fr = Frame::new(m.eyes);
    let op = opening(&fr, shared);
    let mut on_shared: Vec<(f64, [f64; 2])> = op.iter().map(|&(x, mid, h)| (x, [mid, h])).collect();
    on_shared.sort_by(|p, q| p.0.total_cmp(&q.0));
    let xs: Vec<P3> = m.merged(shared).iter().map(|&q| fr.local(q)).collect();
    let side = xs
        .iter()
        .map(|q| {
            at(&on_shared, q[0]).map_or(0.0, |[mid, h]| {
                let off = q[1] - mid;
                (off / (0.5 * h).max(1e-6)).clamp(-1.0, 1.0) * (1.0 - smooth(off.abs() / fall_mm))
            })
        })
        .collect();
    Link { x: xs.iter().map(|q| q[0]).collect(), side, anchor_x: op.iter().map(|o| o.0).collect() }
}

/// A movement of the merged vertices with the slit's height held: at each of the opening's points, the movement's change of the height
/// between the two edges is taken off, half from each lip, and spread as `restore` spreads its move. The step is linear.
pub fn link(m: &Mesh, l: &Link, mv: &[P3]) -> Vec<P3> {
    let fr = Frame::new(m.eyes);
    let full = m.full(mv);
    let zero = fr.local([0.0; 3]);
    let local: Vec<P3> = full.iter().map(|&d| sub(fr.local(d), zero)).collect();
    let at_anchor = |a: &Anchor| (0..3).fold(0.0, |s, k| s + local[a.vertices[k] as usize][1] * a.weights[k] as f64);
    let mut change: Vec<(f64, [f64; 2])> =
        OPENING_UPPER.iter().zip(OPENING_LOWER.iter()).zip(&l.anchor_x).map(|((u, lo), &x)| (x, [0.0, at_anchor(u) - at_anchor(lo)])).collect();
    change.sort_by(|p, q| p.0.total_cmp(&q.0));
    let up = sub(fr.world([0.0, 1.0, 0.0]), fr.world([0.0; 3]));
    mv.iter()
        .enumerate()
        .map(|(v, &d)| match at(&change, l.x[v]) {
            Some([_, h]) if l.side[v] != 0.0 => add(d, scale(up, -0.5 * h * l.side[v])),
            _ => d,
        })
        .collect()
}

/// Where the lips pass through each other: the skin edges round the mouth that cross a triangle of that skin, as (edge, triangle,
/// crossing point), in the head frame. The mouth is every merged vertex within `radius_mm` of the middle of the opening, without the
/// mouth bag and the hidden vertices. Edges and triangles that share a vertex are not tested.
pub fn crossings(m: &Mesh, full: &[P3], radius_mm: f64) -> Vec<((usize, usize), [usize; 3], P3)> {
    let fr = Frame::new(m.eyes);
    let x: Vec<P3> = m.merged(full).iter().map(|&q| fr.local(q)).collect();
    let mid = middle(&fr, full);
    let near: Vec<bool> = (0..x.len()).map(|v| m.skin[m.first[v]] && !m.mouth_bag[m.first[v]] && !m.hidden[v] && norm(sub(x[v], mid)) < radius_mm).collect();
    let tris: Vec<[usize; 3]> = m.tris.iter().copied().filter(|t| t.iter().all(|&v| near[v])).collect();
    let mut edges: Vec<(usize, usize)> = tris.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).map(|(a, b)| (a.min(b), a.max(b))).collect();
    edges.sort_unstable();
    edges.dedup();
    let mut out = Vec::new();
    for &(a, b) in &edges {
        for t in &tris {
            if t.contains(&a) || t.contains(&b) {
                continue;
            }
            let n = cross(sub(x[t[1]], x[t[0]]), sub(x[t[2]], x[t[0]]));
            let (da, db) = (dot(n, sub(x[a], x[t[0]])), dot(n, sub(x[b], x[t[0]])));
            if da * db >= 0.0 {
                continue;
            }
            let p = add(x[a], scale(sub(x[b], x[a]), da / (da - db)));
            if (0..3).all(|k| dot(n, cross(sub(x[t[(k + 1) % 3]], x[t[k]]), sub(p, x[t[k]]))) > 0.0) {
                out.push(((a, b), *t, p));
            }
        }
    }
    out
}

/// The middle of the opening, half way between the two edges' middle points.
fn middle(fr: &Frame, full: &[P3]) -> P3 {
    let at = |a: &Anchor| fr.local((0..3).fold([0.0; 3], |s, k| add(s, scale(full[a.vertices[k] as usize], a.weights[k] as f64))));
    scale(add(at(&OPENING_UPPER[21]), at(&OPENING_LOWER[21])), 0.5)
}

#[derive(Deserialize)]
pub struct Separate {
    pub radius_mm: f64,
    pub band_mm: f64,
    pub step_mm: f64,
    pub max_mm: f64,
    pub upper_share: f64,
    pub lower_share: f64,
    pub behind_mm: [f64; 2],
    pub margin_mm: f64,
}

/// A base with its lips apart. The skin inside the slit that faces down belongs to the upper lip, and the skin that faces up to the lower
/// lip. Each such vertex within `band_mm` of a crossing, in height, and within `band_mm` of the crossings' span along the lip, moves up
/// (upper lip) or down (lower lip) by a share of `d`, which falls smoothly to nothing at `band_mm`. The share is the vertex's normal's
/// y over 0.5, held between -1 and 1, times `upper_share` or `lower_share`. Only the skin behind the front of the lips moves: the share
/// is nothing up to `behind_mm[0]` behind the furthest-forward skin there and full from `behind_mm[1]`, so the lips' visible edges stay
/// in place. `d` grows by `step_mm` until no edge crosses the skin, up to `max_mm`, and then by `margin_mm` more, so that the sliders do
/// not bring the lips back through each other. Returns the base and `d`.
pub fn separate(m: &Mesh, full: &[P3], p: &Separate) -> (Vec<P3>, f64) {
    let hits = crossings(m, full, p.radius_mm);
    if hits.is_empty() {
        return (full.to_vec(), 0.0);
    }
    let fr = Frame::new(m.eyes);
    let x: Vec<P3> = m.merged(full).iter().map(|&q| fr.local(q)).collect();
    let n = m.normals(&x);
    // the front of the lips at each vertex: the furthest-forward skin within 1 mm along the lip and band_mm in height of the crossings
    let skin: Vec<usize> = (0..x.len()).filter(|&v| m.skin[m.first[v]] && !m.mouth_bag[m.first[v]] && !m.hidden[v]).collect();
    let y_mid = hits.iter().map(|h| h.2[1]).sum::<f64>() / hits.len() as f64;
    let front = |q: P3| skin.iter().filter(|&&j| (x[j][0] - q[0]).abs() < 1.0 && (x[j][1] - y_mid).abs() < 2.0 * p.band_mm).map(|&j| x[j][2]).fold(f64::NEG_INFINITY, f64::max);
    let (x0, x1) = hits.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), h| (a.min(h.2[0]), b.max(h.2[0])));
    let y = hits.iter().map(|h| h.2[1]).sum::<f64>() / hits.len() as f64;
    let share: Vec<f64> = (0..x.len())
        .map(|v| {
            if !m.skin[m.first[v]] || m.mouth_bag[m.first[v]] || m.hidden[v] {
                return 0.0;
            }
            let along = (x0 - x[v][0]).max(x[v][0] - x1).max(0.0);
            let w = (1.0 - smooth((x[v][1] - y).abs() / p.band_mm)) * (1.0 - smooth(along / p.band_mm));
            let s = (-n[v][1] / 0.5).clamp(-1.0, 1.0) * smooth((front(x[v]) - x[v][2] - p.behind_mm[0]) / (p.behind_mm[1] - p.behind_mm[0]));
            s * w * if s > 0.0 { p.upper_share } else { p.lower_share }
        })
        .collect();
    let up = sub(fr.world([0.0, 1.0, 0.0]), fr.world([0.0; 3]));
    let mut d = 0.0;
    loop {
        d += p.step_mm;
        let moved: Vec<P3> = m.merged(full).iter().zip(&share).map(|(&q, &s)| add(q, scale(up, s * d))).collect();
        let out = m.full(&moved);
        if crossings(m, &out, p.radius_mm).is_empty() || d >= p.max_mm {
            let d = d + p.margin_mm;
            let moved: Vec<P3> = m.merged(full).iter().zip(&share).map(|(&q, &s)| add(q, scale(up, s * d))).collect();
            return (m.full(&moved), d);
        }
    }
}
