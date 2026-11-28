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
//! round it without a kink.
//!
//! The faired corners still end in a small dark pocket with a white tip. Within about 2 mm of each corner, the upper lip's underside
//! hangs 0.5 to 0.7 mm above the lower lip's top face, and the slit runs 1 to 2 mm deep before it meets a small wall or opens into the
//! mouth bag. Seen at three quarters from the far side, the camera looks along the slit: the gap is in shadow, and the lower lip's top
//! face and the wall catch the light. The closing step (`close`) then shuts the slit near each corner in two parts, a pinch and a fill.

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

/// Fairs the free merged vertices: `rounds` steps, each moving every free vertex `step` of the way down its bending (the mean of its
/// neighbours' Laplacians less its own). Every other vertex keeps its place.
fn fair(m: &Mesh, x: &mut [P3], free: &[bool], rounds: usize, step: f64) {
    let ring: Vec<usize> = (0..x.len()).filter(|&v| free[v] || m.nb[v].iter().any(|&j| free[j])).collect();
    let mean = |v: usize, a: &[P3]| {
        let k = m.nb[v].len() as f64;
        m.nb[v].iter().fold([0.0; 3], |s, &j| add(s, a[j])).map(|c| c / k)
    };
    for _ in 0..rounds {
        let mut l = vec![[0.0; 3]; x.len()];
        for &v in &ring {
            l[v] = sub(mean(v, x), x[v]);
        }
        for v in 0..x.len() {
            if free[v] {
                x[v] = sub(x[v], scale(sub(mean(v, &l), l[v]), step));
            }
        }
    }
}

/// The full mesh with its mouth corners cleaned.
pub fn clean(m: &Mesh, full: &[P3], p: &Params) -> Vec<P3> {
    let fr = Frame::new(m.eyes);
    let free = freed(m, &fr, full, p);
    let mut x = m.merged(full);
    fair(m, &mut x, &free, p.rounds, p.step);
    let mut l: Vec<P3> = x.iter().map(|&q| fr.local(q)).collect();
    let moved = close(m, &mut l, &corners(&fr, &m.full(&x)), &p.close);
    for v in 0..x.len() {
        if moved[v] {
            x[v] = fr.world(l[v]);
        }
    }
    m.full(&x)
}

/// The closing of the slit near the corners, after the fairing.
///
/// First the pinch (`pinch`) brings the two lips together. Then the fill moves the skin of the crease that is left toward the camera,
/// in `rounds` rounds. In each round, the skin round each corner is drawn as a depth map from each view in `views` (the yaw in degrees;
/// 0 is the front), with pixels of `px_mm`. The map is closed with a square of half-width `hole_mm`: each pixel takes the largest depth
/// within the square, then the smallest of those, so a crease narrower than the square fills up. Every skin vertex up to `behind_mm`
/// behind the skin seen at its pixel takes a move toward that view's camera, by the depth that the closing adds there. The moves of the
/// views are averaged, and scaled by a weight that is 1 within `reach_mm[0]` of the corner and falls smoothly to 0 at `reach_mm[1]`.
/// The moves are then spread over the mesh: `spread` times, each vertex near the corner takes the mean of its own move and its
/// neighbours'. Without this spreading, the moves follow single pixels and leave kinks that fold the skin or open new holes. Each vertex
/// then moves by `share` of its spread move, times a share for its side of the slit. Above the slit's middle (measured as for the
/// pinch, before it), the side share is 1. Below it, it is `lower_share`, and it changes smoothly between the two from `side_mm` below
/// the middle to `side_mm` above it. A lower lip that moved as far as the upper lip came forward past the upper lip's rim, and its top
/// face, which faces up, showed as a thin bright ledge at the corner.
#[derive(Deserialize)]
pub struct Close {
    pub reach_mm: [f64; 2],
    pub views: Vec<f64>,
    pub hole_mm: f64,
    pub px_mm: f64,
    pub behind_mm: f64,
    pub spread: usize,
    pub share: f64,
    pub rounds: usize,
    pub lower_share: f64,
    pub side_mm: f64,
    pub pinch: Pinch,
}

/// The pinch of the slit near each corner.
///
/// The slit is measured across: every skin vertex within `reach_mm[1]` of the corner along the lip whose normal faces down by more
/// than `facing` (minus the y of the unit normal) is matched to the nearest skin vertex below it, within `match_mm` in x and in z, that
/// does not face down as much. A match less than `max_gap_mm` apart gives the slit's height and middle at that point. Along the lip, the
/// height and the middle are averaged from the matches with a Gaussian weight of `blur_mm`. Every skin vertex from `past_mm` beyond
/// the corner to `reach_mm[1]` in from it then moves straight up or down toward the middle, by `share` of half the height, but never
/// past the middle. The move is scaled by a weight that is 1 within `reach_mm[0]` of the corner along the lip and falls smoothly to 0
/// at `reach_mm[1]`, and by one that falls smoothly from 1 on the middle to 0 at `fall_mm` above or below it.
///
/// Both weights change slowly near the slit, so the lips' faces move almost rigidly and keep their direction. The skin inside the slit
/// is almost level, and a move that tilted it would turn it away from the camera. A vertex that moved past the middle would fold the
/// skin the same way. Distances along the lip are measured along x, from the corner toward the middle of the mouth.
#[derive(Deserialize)]
pub struct Pinch {
    pub share: f64,
    pub reach_mm: [f64; 2],
    pub past_mm: f64,
    pub facing: f64,
    pub match_mm: f64,
    pub max_gap_mm: f64,
    pub blur_mm: f64,
    pub fall_mm: f64,
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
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

/// How far each vertex should move toward the camera of a view at `yaw` degrees to fill the crease at corner `k`: the depth that the
/// closing of the depth map adds at its pixel, for the vertices up to `behind_mm` behind the skin the camera sees there.
fn deficit(m: &Mesh, x: &[P3], k: P3, yaw: f64, c: &Close) -> Vec<f64> {
    let (sn, cs) = yaw.to_radians().sin_cos();
    let half = c.reach_mm[1] + 2.0 * c.hole_mm + 1.0;
    let n = (2.0 * half / c.px_mm) as usize;
    let nf = n as f64;
    let q: Vec<P3> = x
        .iter()
        .map(|v| {
            let (dx, dz) = (v[0] - k[0], v[2] - k[2]);
            [(dx * cs - dz * sn + half) / c.px_mm, (half - (v[1] - k[1])) / c.px_mm, dx * sn + dz * cs]
        })
        .collect();
    let mut zb = vec![f64::NEG_INFINITY; n * n];
    for t in &m.tris {
        let (a, b, cc) = (q[t[0]], q[t[1]], q[t[2]]);
        let (xmin, xmax) = (a[0].min(b[0]).min(cc[0]), a[0].max(b[0]).max(cc[0]));
        let (ymin, ymax) = (a[1].min(b[1]).min(cc[1]), a[1].max(b[1]).max(cc[1]));
        if xmax < 0.0 || ymax < 0.0 || xmin >= nf || ymin >= nf || a[2].max(b[2]).max(cc[2]) < -15.0 {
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
    let r = (c.hole_mm / c.px_mm).round() as usize;
    let closed = square(&square(&z, n, r, true), n, r, false);
    (0..x.len())
        .map(|v| {
            let (px, py) = (q[v][0], q[v][1]);
            if px < 0.0 || py < 0.0 || px >= nf || py >= nf {
                return 0.0;
            }
            let i = py as usize * n + px as usize;
            if z[i] - q[v][2] > c.behind_mm {
                return 0.0;
            }
            (closed[i] - z[i]).max(0.0)
        })
        .collect()
}

/// The slit near corner `k`, measured across it: for each upper-lip vertex that faces down by more than `facing`, the nearest skin
/// vertex below it within `match_mm` in x and z that does not face down as much. Each pair gives its distance along x from the corner
/// toward the middle of the mouth, the height of its middle, and its height.
fn slit(m: &Mesh, x: &[P3], n: &[P3], k: P3, p: &Pinch) -> Vec<(f64, f64, f64)> {
    let along = |q: P3| (q[0] - k[0]) * -k[0].signum();
    let mut out = Vec::new();
    for u in 0..x.len() {
        if !m.skin[m.first[u]] || n[u][1] > -p.facing || along(x[u]) < -p.past_mm || along(x[u]) > p.reach_mm[1] + p.blur_mm || (x[u][1] - k[1]).abs() > 3.0 {
            continue;
        }
        let below = (0..x.len())
            .filter(|&l| m.skin[m.first[l]] && n[l][1] > -p.facing && x[l][1] < x[u][1] && x[u][1] - x[l][1] < p.max_gap_mm)
            .filter(|&l| (x[l][0] - x[u][0]).abs() < p.match_mm && (x[l][2] - x[u][2]).abs() < p.match_mm)
            .min_by(|&a, &b| (x[u][1] - x[a][1]).total_cmp(&(x[u][1] - x[b][1])));
        if let Some(l) = below {
            out.push((along(scale(add(x[u], x[l]), 0.5)), 0.5 * (x[u][1] + x[l][1]), x[u][1] - x[l][1]));
        }
    }
    out
}

/// The slit's middle and height at `u` along the lip, averaged from the matches across it with a Gaussian weight of `blur` mm.
fn along_slit(pairs: &[(f64, f64, f64)], u: f64, blur: f64) -> (f64, f64) {
    let (mut sw, mut sy, mut sh) = (0.0, 0.0, 0.0);
    for &(r, y, h) in pairs {
        let w = (-0.5 * ((u - r) / blur).powi(2)).exp();
        sw += w;
        sy += w * y;
        sh += w * h;
    }
    (sy / sw, sh / sw)
}

/// The pinch: each vertex's move up (positive) or down, applied. Returns which vertices it moved.
fn pinch(m: &Mesh, x: &mut [P3], corners: &[P3; 2], p: &Pinch) -> Vec<bool> {
    let n = m.normals(x);
    let mut step = vec![0.0; x.len()];
    for &k in corners {
        let pairs = slit(m, x, &n, k, p);
        if pairs.is_empty() {
            continue;
        }
        let at = |u: f64| along_slit(&pairs, u, p.blur_mm);
        for v in 0..x.len() {
            let u = (x[v][0] - k[0]) * -k[0].signum();
            if !m.skin[m.first[v]] || u < -p.past_mm || u > p.reach_mm[1] || x[v][2] < k[2] - 6.0 {
                continue;
            }
            let (mid, h) = at(u.max(0.0));
            let off = x[v][1] - mid;
            let w = (1.0 - smooth((u - p.reach_mm[0]) / (p.reach_mm[1] - p.reach_mm[0]))) * (1.0 - smooth(off.abs() / p.fall_mm));
            step[v] -= off.signum() * (0.5 * p.share * h * w).min(off.abs());
        }
    }
    let mut moved = vec![false; x.len()];
    for v in 0..x.len() {
        if step[v] != 0.0 {
            x[v][1] += step[v];
            moved[v] = true;
        }
    }
    moved
}

/// The closing of the slit at each corner of the mouth, on merged head-frame positions: the pinch, then the fill. Returns which vertices
/// it moved.
pub fn close(m: &Mesh, x: &mut [P3], corners: &[P3; 2], c: &Close) -> Vec<bool> {
    let n = m.normals(x);
    let slits: Vec<Vec<(f64, f64, f64)>> = corners.iter().map(|&k| slit(m, x, &n, k, &c.pinch)).collect();
    let side: Vec<f64> = (0..x.len())
        .map(|v| {
            corners.iter().zip(&slits).filter(|(_, s)| !s.is_empty()).fold(1.0, |w: f64, (k, s)| {
                let u = (x[v][0] - k[0]) * -k[0].signum();
                let (mid, _) = along_slit(s, u.max(0.0), c.pinch.blur_mm);
                w.min(c.lower_share + (1.0 - c.lower_share) * smooth((x[v][1] - mid + c.side_mm) / (2.0 * c.side_mm)))
            })
        })
        .collect();
    let mut moved = pinch(m, x, corners, &c.pinch);
    for _ in 0..c.rounds {
        let mut step = vec![[0.0; 3]; x.len()];
        for &k in corners {
            let fade: Vec<f64> = x.iter().map(|v| 1.0 - smooth((norm(sub(*v, k)) - c.reach_mm[0]) / (c.reach_mm[1] - c.reach_mm[0]))).collect();
            let mut sum = vec![[0.0; 3]; x.len()];
            for &yaw in &c.views {
                let (sn, cs) = yaw.to_radians().sin_cos();
                let d = deficit(m, x, k, yaw, c);
                for v in 0..x.len() {
                    sum[v] = add(sum[v], scale([sn, 0.0, cs], d[v] * fade[v] / c.views.len() as f64));
                }
            }
            for _ in 0..c.spread {
                sum = (0..x.len()).map(|v| if fade[v] > 0.0 { scale(m.nb[v].iter().fold(sum[v], |s, &j| add(s, sum[j])), 1.0 / (m.nb[v].len() + 1) as f64) } else { [0.0; 3] }).collect();
            }
            for v in 0..x.len() {
                step[v] = add(step[v], scale(sum[v], c.share));
            }
        }
        for v in 0..x.len() {
            if step[v] != [0.0; 3] && m.skin[m.first[v]] {
                x[v] = add(x[v], scale(step[v], side[v]));
                moved[v] = true;
            }
        }
    }
    moved
}
