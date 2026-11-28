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
    pub close: Close,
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
    let mut l: Vec<P3> = x.iter().map(|&q| fr.local(q)).collect();
    let moved = close(m, &mut l, &corners(&fr, &m.full(&x)), &p.close);
    for v in 0..x.len() {
        if moved[v] {
            x[v] = fr.world(l[v]);
        }
    }
    m.full(&x)
}

#[derive(Deserialize)]
pub struct Close {
    pub reach_mm: [f64; 2],
    pub facing: f64,
    pub search_mm: f64,
    pub spread_mm: f64,
    pub blur_mm: f64,
    pub fall_mm: f64,
    pub share: f64,
    pub rounds: usize,
    pub fill: Fill,
}

/// The share of the slit's gap that closes at a distance `d` from the nearer corner.
fn closing(d: f64, c: &Close) -> f64 {
    let t = ((d - c.reach_mm[0]) / (c.reach_mm[1] - c.reach_mm[0])).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// The first triangle of `t` straight down (`dir` -1) or up (`dir` 1) from `o`, within `max`: its distance and its index.
fn ray_y(x: &[P3], t: &[[usize; 3]], o: P3, dir: f64, max: f64, skip: usize) -> Option<(f64, usize)> {
    let mut best: Option<(f64, usize)> = None;
    for (i, tri) in t.iter().enumerate() {
        if tri.contains(&skip) {
            continue;
        }
        let (a, b, c) = (x[tri[0]], x[tri[1]], x[tri[2]]);
        let den = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2]);
        if den.abs() < 1e-12 {
            continue;
        }
        let w0 = ((b[2] - c[2]) * (o[0] - c[0]) + (c[0] - b[0]) * (o[2] - c[2])) / den;
        let w1 = ((c[2] - a[2]) * (o[0] - c[0]) + (a[0] - c[0]) * (o[2] - c[2])) / den;
        let w2 = 1.0 - w0 - w1;
        if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
            continue;
        }
        let d = (w0 * a[1] + w1 * b[1] + w2 * c[1] - o[1]) * dir;
        if d > 0.0 && d < max && best.is_none_or(|b| d < b.0) {
            best = Some((d, i));
        }
    }
    best
}

/// Closes the slit between the lips near each corner, on merged head-frame positions. Returns which vertices it moved.
///
/// Near a corner, the slit is found by rays. Every vertex within `spread_mm` of the corner whose normal faces up or down by more than
/// `facing` looks straight along its normal's side, down from the upper lip or up from the lower lip. When the first skin it meets
/// within `search_mm` faces back toward it, the ray has crossed the slit: its length is the slit's height there, and its middle a point
/// of the slit's middle line. Along the lip, the height and the middle line are then averaged from these rays with a Gaussian weight of
/// `blur_mm`, measured as the distance along x from the corner, where the height is 0. Each vertex between the corner and `spread_mm`
/// then moves toward the middle line by `share` of half the height: down if it lies above the line, up if below. The move is scaled by
/// a weight that is 1 within `reach_mm[0]` of the corner and falls smoothly to 0 at `reach_mm[1]`, and by one that falls smoothly from
/// 1 on the middle line to 0 at `fall_mm` above or below it. Past the corner, where the two lips join, nothing moves.
pub fn close(m: &Mesh, x: &mut [P3], corners: &[P3; 2], c: &Close) -> Vec<bool> {
    let mut moved = vec![false; x.len()];
    for _ in 0..c.rounds {
        for (v, s) in pinch(m, x, corners, c).into_iter().enumerate() {
            if s != 0.0 {
                x[v][1] += s;
                moved[v] = true;
            }
        }
    }
    for _ in 0..c.fill.rounds {
        for (v, s) in fill(m, x, corners, &c.fill).into_iter().enumerate() {
            if s != 0.0 {
                x[v][2] += s;
                moved[v] = true;
            }
        }
    }
    moved
}

#[derive(Deserialize)]
pub struct Fill {
    pub reach_mm: [f64; 2],
    pub hole_mm: f64,
    pub px_mm: f64,
    pub behind_mm: f64,
    pub share: f64,
    pub rounds: usize,
}

/// Running maximum (`up`) or minimum over `r` pixels to each side, along rows and then columns.
fn square(z: &[f64], n: usize, r: usize, up: bool) -> Vec<f64> {
    let pick = |a: f64, b: f64| if up { a.max(b) } else { a.min(b) };
    let mut a = vec![0.0; z.len()];
    for y in 0..n {
        for x in 0..n {
            a[y * n + x] = (x.saturating_sub(r)..=(x + r).min(n - 1)).map(|i| z[y * n + i]).reduce(pick).unwrap();
        }
    }
    let mut b = vec![0.0; z.len()];
    for y in 0..n {
        for x in 0..n {
            b[y * n + x] = (y.saturating_sub(r)..=(y + r).min(n - 1)).map(|i| a[i * n + x]).reduce(pick).unwrap();
        }
    }
    b
}

/// One round of the filling of the crease at each corner: each vertex's move forward.
///
/// The skin round a corner is drawn from the front as a depth map with pixels of `px_mm`, and the map is closed with a square of
/// half-width `hole_mm` (each pixel takes the largest depth within the square, then the smallest of those). A crease narrower than the
/// square fills up. Each vertex up to `behind_mm` behind the front skin at its pixel moves forward by `share` of the depth the closing adds there,
/// times a weight that is 1 within `reach_mm[0]` of the corner and falls smoothly to 0 at `reach_mm[1]`.
fn fill(m: &Mesh, x: &[P3], corners: &[P3; 2], f: &Fill) -> Vec<f64> {
    let mut step = vec![0.0; x.len()];
    for k in corners {
        let half = f.reach_mm[1] + 2.0 * f.hole_mm + 1.0;
        let n = (2.0 * half / f.px_mm) as usize;
        let nf = n as f64;
        let q: Vec<P3> = x.iter().map(|v| [(v[0] - k[0] + half) / f.px_mm, (half - (v[1] - k[1])) / f.px_mm, v[2]]).collect();
        let mut zb = vec![f64::NEG_INFINITY; n * n];
        for t in &m.tris {
            let (a, b, cc) = (q[t[0]], q[t[1]], q[t[2]]);
            let (xmin, xmax) = (a[0].min(b[0]).min(cc[0]), a[0].max(b[0]).max(cc[0]));
            let (ymin, ymax) = (a[1].min(b[1]).min(cc[1]), a[1].max(b[1]).max(cc[1]));
            if xmax < 0.0 || ymax < 0.0 || xmin >= nf || ymin >= nf || a[2].max(b[2]).max(cc[2]) < k[2] - 15.0 {
                continue;
            }
            let den = (b[1] - cc[1]) * (a[0] - cc[0]) + (cc[0] - b[0]) * (a[1] - cc[1]);
            if den.abs() < 1e-12 {
                continue;
            }
            for y in ymin.floor().max(0.0) as usize..=(ymax.ceil().min(nf - 1.0) as usize) {
                let yy = y as f64 + 0.5;
                for xx in xmin.floor().max(0.0) as usize..=(xmax.ceil().min(nf - 1.0) as usize) {
                    let xf = xx as f64 + 0.5;
                    let w0 = ((b[1] - cc[1]) * (xf - cc[0]) + (cc[0] - b[0]) * (yy - cc[1])) / den;
                    let w1 = ((cc[1] - a[1]) * (xf - cc[0]) + (a[0] - cc[0]) * (yy - cc[1])) / den;
                    let w2 = 1.0 - w0 - w1;
                    if w0 >= -1e-9 && w1 >= -1e-9 && w2 >= -1e-9 {
                        let z = w0 * a[2] + w1 * b[2] + w2 * cc[2];
                        let s = &mut zb[y * n + xx];
                        if z > *s {
                            *s = z;
                        }
                    }
                }
            }
        }
        let floor = zb.iter().copied().filter(|z| z.is_finite()).fold(f64::INFINITY, f64::min);
        let z: Vec<f64> = zb.iter().map(|&z| if z.is_finite() { z } else { floor }).collect();
        let r = (f.hole_mm / f.px_mm).round() as usize;
        let closed = square(&square(&z, n, r, true), n, r, false);
        for v in 0..x.len() {
            let (px, py) = (q[v][0], q[v][1]);
            if px < 0.0 || py < 0.0 || px >= nf || py >= nf {
                continue;
            }
            let i = py as usize * n + px as usize;
            if z[i] - x[v][2] > f.behind_mm {
                continue;
            }
            let t = ((norm(sub(x[v], *k)) - f.reach_mm[0]) / (f.reach_mm[1] - f.reach_mm[0])).clamp(0.0, 1.0);
            step[v] = f.share * (1.0 - t * t * (3.0 - 2.0 * t)) * (closed[i] - z[i]).max(0.0);
        }
    }
    step
}

/// One round of the closing: each vertex's move up (positive) or down.
fn pinch(m: &Mesh, x: &[P3], corners: &[P3; 2], c: &Close) -> Vec<f64> {
    let n = m.normals(x);
    let all: Vec<[usize; 3]> = m.tris.clone();
    let tn: Vec<f64> = all
        .iter()
        .map(|t| {
            let f = cross(sub(x[t[1]], x[t[0]]), sub(x[t[2]], x[t[0]]));
            f[1] / norm(f).max(1e-30)
        })
        .collect();
    let mut step = vec![0.0; x.len()];
    for k in corners {
        let inward = -k[0].signum();
        let along = |q: P3| (q[0] - k[0]) * inward;
        let region: Vec<bool> = (0..x.len()).map(|v| norm(sub(x[v], *k)) < c.spread_mm && along(x[v]) > 0.0).collect();
        let tris: Vec<usize> = (0..all.len()).filter(|&i| all[i].iter().all(|&v| norm(sub(x[v], *k)) < c.spread_mm + c.search_mm)).collect();
        let mut rays = vec![(0.0, f64::NAN, 0.0)];
        for v in 0..x.len() {
            if !region[v] || n[v][1].abs() < c.facing || n[v][2] < 0.0 {
                continue;
            }
            let dir = n[v][1].signum();
            let sub_tris: Vec<[usize; 3]> = tris.iter().map(|&i| all[i]).collect();
            if let Some((g, i)) = ray_y(x, &sub_tris, x[v], dir, c.search_mm, v) {
                if tn[tris[i]] * dir < -c.facing {
                    rays.push((along(x[v]), x[v][1] + 0.5 * g * dir, g));
                }
            }
        }
        if std::env::var("DBG").is_ok() {
            let mut r = rays.clone();
            r.sort_by(|a, b| a.0.total_cmp(&b.0));
            eprintln!("corner {:?}: {:?}", k.map(|q| (q * 100.0).round() / 100.0), r.iter().map(|&(u, y, g)| ((u * 100.0).round() / 100.0, (y * 100.0).round() / 100.0, (g * 100.0).round() / 100.0)).collect::<Vec<_>>());
        }
        let at = |u: f64| {
            let (mut sw, mut sy, mut sg) = (0.0, 0.0, 0.0);
            let mut sm = 0.0;
            for &(r, y, g) in &rays {
                let w = (-0.5 * ((u - r) / c.blur_mm).powi(2)).exp();
                if y.is_nan() {
                    sw += 4.0 * w;
                } else {
                    sw += w;
                    sm += w;
                    sy += w * y;
                    sg += w * g;
                }
            }
            (sy / sm, sg / sw)
        };
        for v in 0..x.len() {
            if !region[v] {
                continue;
            }
            let u = along(x[v]);
            let (mid, h) = at(u);
            if !mid.is_finite() {
                continue;
            }
            let off = x[v][1] - mid;
            let t = (1.0 - off.abs() / c.fall_mm).clamp(0.0, 1.0);
            let fade = t * t * (3.0 - 2.0 * t);
            step[v] = -off.signum() * 0.5 * c.share * h * closing(u, c) * fade;
        }
    }
    step
}
