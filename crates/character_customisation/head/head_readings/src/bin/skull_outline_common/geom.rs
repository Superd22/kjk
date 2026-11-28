//! The geometry of makehuman_test/skull_lib.py: points sampled over a mesh, the mesh's normals, a plane cutting a mesh, rays from a centre,
//! the middle profile's landmarks, and a grid of points for nearest-point and ball queries (the cKDTree of the Python scripts).
#![allow(dead_code)]

use crate::data::V3;
use crate::npy::norm3;

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn dot(a: V3, b: V3) -> f64 {
    (a[0] * b[0] + a[1] * b[1]) + a[2] * b[2]
}

fn dist2(a: V3, b: V3) -> f64 {
    let d = sub(a, b);
    dot(d, d)
}

/// Points every `step` mm over the triangles of v, and the index of the triangle each lies on (skull_lib.sample).
pub fn sample(v: &[V3], t: &[[usize; 3]], step: f64) -> (Vec<V3>, Vec<u32>) {
    let mut pts = Vec::new();
    let mut which = Vec::new();
    for (k, tri) in t.iter().enumerate() {
        let (a, b, c) = (v[tri[0]], v[tri[1]], v[tri[2]]);
        let e = norm3(sub(b, a)).max(norm3(sub(c, b))).max(norm3(sub(a, c)));
        let n = ((e / step).ceil() as usize).max(1);
        let nf = n as f64;
        let ab = sub(b, a);
        let ac = sub(c, a);
        for w in 0..=n {
            let wf = w as f64 / nf;
            for u in 0..=(n - w) {
                let uf = u as f64 / nf;
                pts.push([0, 1, 2].map(|i| (a[i] + uf * ab[i]) + wf * ac[i]));
                which.push(k as u32);
            }
        }
    }
    (pts, which)
}

/// The unit normal of each triangle as it is wound (skull_lib.normals).
pub fn normals(v: &[V3], t: &[[usize; 3]]) -> Vec<V3> {
    t.iter()
        .map(|tri| {
            let e1 = sub(v[tri[1]], v[tri[0]]);
            let e2 = sub(v[tri[2]], v[tri[0]]);
            let n = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
            let l = norm3(n) + 1e-12;
            n.map(|c| c / l)
        })
        .collect()
}

/// A segment's two end points, each as two coordinates.
pub type Seg = [[f64; 2]; 2];

/// The segments where the plane at `value` on axis `axis` cuts the triangles, as the coordinates `out` of the cut points
/// (skull_lib.slice_segments is axis 1 with output axes 0 and 2).
pub fn slice(v: &[V3], t: &[[usize; 3]], axis: usize, value: f64, out: [usize; 2]) -> Vec<Seg> {
    let d: Vec<f64> = v.iter().map(|p| p[axis] - value).collect();
    let mut segs = Vec::new();
    for tri in t {
        let dt = [d[tri[0]], d[tri[1]], d[tri[2]]];
        let mn = dt[0].min(dt[1]).min(dt[2]);
        let mx = dt[0].max(dt[1]).max(dt[2]);
        if !(mn < 0.0 && mx > 0.0) {
            continue;
        }
        let mut p: Vec<[f64; 2]> = Vec::new();
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let (da, db) = (dt[a], dt[b]);
            if (da < 0.0) != (db < 0.0) {
                let s = da / (da - db);
                let (va, vb) = (v[tri[a]], v[tri[b]]);
                let q = [0, 1, 2].map(|i| va[i] + s * (vb[i] - va[i]));
                p.push([q[out[0]], q[out[1]]]);
            }
        }
        if p.len() == 2 {
            segs.push([p[0], p[1]]);
        }
    }
    segs
}

/// The segments of the plane at height y, in (x, z).
pub fn slice_segments(v: &[V3], t: &[[usize; 3]], y: f64) -> Vec<Seg> {
    slice(v, t, 1, y, [0, 2])
}

/// For rays from `centre` (x, z) at the angles `ang` (radians, 0 straight forward, positive toward +x), the distance to the outermost
/// segment each ray crosses, NaN where there is none (skull_lib.radial).
pub fn radial(seg: &[Seg], centre: [f64; 2], ang: &[f64]) -> Vec<f64> {
    if seg.is_empty() {
        return vec![f64::NAN; ang.len()];
    }
    ang.iter()
        .map(|&a| {
            let (d0, d1) = (a.sin(), a.cos());
            let mut best = f64::NEG_INFINITY;
            for s in seg {
                let a0 = s[0][0] - centre[0];
                let a1 = s[0][1] - centre[1];
                let e0 = s[1][0] - s[0][0];
                let e1 = s[1][1] - s[0][1];
                let den = d0 * (-e1) - d1 * (-e0);
                let r = (a0 * (-e1) - a1 * (-e0)) / den;
                let sv = (d0 * a1 - d1 * a0) / den;
                if (0.0..=1.0).contains(&sv) && r > 0.0 && r.is_finite() && r > best {
                    best = r;
                }
            }
            if best.is_finite() {
                best
            } else {
                f64::NAN
            }
        })
        .collect()
}

/// The face's front (largest z) at each height ys over the skin within `half` mm of the middle (skull_lib.front_profile).
pub fn front_profile(v: &[V3], t: &[[usize; 3]], ys: &[f64], half: f64) -> Vec<f64> {
    let mut out = vec![f64::NAN; ys.len()];
    for x0 in [0.0, -half, half] {
        let seg = slice(v, t, 0, x0, [1, 2]);
        if seg.is_empty() {
            continue;
        }
        for (i, &y) in ys.iter().enumerate() {
            if !out[i].is_nan() {
                continue;
            }
            let mut best = f64::NAN;
            for s in &seg {
                let (a, b) = (s[0], s[1]);
                if a[0].min(b[0]) <= y && a[0].max(b[0]) >= y && a[0] != b[0] {
                    let sv = (y - a[0]) / (b[0] - a[0]);
                    let z = a[1] + sv * (b[1] - a[1]);
                    if best.is_nan() || z > best {
                        best = z;
                    }
                }
            }
            out[i] = best;
        }
    }
    out
}

/// The heights of a head's middle profile that the readings use.
pub struct Landmarks {
    pub subnasale: f64,
    pub mouth: f64,
    pub menton: f64,
}

/// Heights on a head's middle profile (skull_lib.landmarks).
pub fn landmarks(v: &[V3], t: &[[usize; 3]]) -> Landmarks {
    let ys: Vec<f64> = (0..270).map(|i| -5.0 - 0.5 * i as f64).collect();
    let z = front_profile(v, t, &ys, 2.0);
    let good: Vec<bool> = z.iter().map(|x| !x.is_nan()).collect();
    let mut zs = z.clone();
    let gz: Vec<f64> = z.iter().copied().filter(|x| !x.is_nan()).collect();
    let mut padded = vec![gz[0]; 2];
    padded.extend(&gz);
    padded.extend([gz[gz.len() - 1]; 2]);
    let smooth: Vec<f64> = (0..gz.len()).map(|i| padded[i..i + 5].iter().map(|x| x * (1.0 / 5.0)).sum::<f64>()).collect();
    let mut k = 0;
    for i in 0..zs.len() {
        if good[i] {
            zs[i] = smooth[k];
            k += 1;
        }
    }
    let arg = |lo: f64, hi: f64, want_max: bool| -> usize {
        let idx: Vec<usize> = (0..ys.len()).filter(|&i| ys[i] <= lo && ys[i] >= hi && good[i]).collect();
        let mut best = idx[0];
        for &i in &idx[1..] {
            if (want_max && zs[i] > zs[best]) || (!want_max && zs[i] < zs[best]) {
                best = i;
            }
        }
        best
    };
    let tip = arg(-10.0, -50.0, true);
    let sub_ = arg(ys[tip] - 3.0, ys[tip] - 25.0, false);
    let ul = arg(ys[sub_] - 2.0, ys[sub_] - 22.0, true);
    let mo = arg(ys[ul] - 1.0, ys[ul] - 14.0, false);
    let ll = arg(ys[mo] - 1.0, ys[mo] - 15.0, true);
    let fold = arg(ys[ll] - 1.0, ys[ll] - 20.0, false);
    let pog = arg(ys[fold] - 1.0, ys[fold] - 30.0, true);
    let men = (0..ys.len()).find(|&i| ys[i] < ys[pog] && good[i] && zs[i] < zs[pog] - 12.0).unwrap_or(ys.len() - 1);
    Landmarks { subnasale: ys[sub_], mouth: ys[mo], menton: ys[men] }
}

/// Points kept in a grid of cubes, for the nearest point and for every point within a radius (scipy's cKDTree in the Python scripts).
pub struct Grid {
    pub pts: Vec<V3>,
    cell: f64,
    lo: V3,
    dim: [usize; 3],
    start: Vec<u32>,
    items: Vec<u32>,
}

impl Grid {
    pub fn new(pts: Vec<V3>, cell: f64) -> Grid {
        assert!(!pts.is_empty(), "a grid of no points");
        let mut lo = pts[0];
        let mut hi = pts[0];
        for p in &pts {
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
        let dim = [0, 1, 2].map(|i| ((hi[i] - lo[i]) / cell).floor() as usize + 1);
        let n = dim[0] * dim[1] * dim[2];
        let mut g = Grid { pts, cell, lo, dim, start: vec![0; n + 1], items: Vec::new() };
        let cells: Vec<usize> = g.pts.iter().map(|&p| g.flat(g.cell_of(p))).collect();
        for &c in &cells {
            g.start[c + 1] += 1;
        }
        for i in 0..n {
            g.start[i + 1] += g.start[i];
        }
        let mut at = g.start.clone();
        g.items = vec![0; g.pts.len()];
        for (i, &c) in cells.iter().enumerate() {
            g.items[at[c] as usize] = i as u32;
            at[c] += 1;
        }
        g
    }

    fn cell_of(&self, p: V3) -> [usize; 3] {
        [0, 1, 2].map(|i| (((p[i] - self.lo[i]) / self.cell).floor().max(0.0) as usize).min(self.dim[i] - 1))
    }

    fn flat(&self, c: [usize; 3]) -> usize {
        c[0] + self.dim[0] * (c[1] + self.dim[1] * c[2])
    }

    /// The index of the point nearest to q (the highest index among equals) and its squared distance.
    pub fn nearest(&self, q: V3) -> (usize, f64) {
        let c = self.cell_of(q);
        let (mut best, mut best_d2) = (usize::MAX, f64::INFINITY);
        let max_dim = self.dim.iter().copied().max().unwrap() as i64;
        for k in 0..=max_dim {
            let lo = [0, 1, 2].map(|i| (c[i] as i64 - k).max(0));
            let hi = [0, 1, 2].map(|i| (c[i] as i64 + k).min(self.dim[i] as i64 - 1));
            for z in lo[2]..=hi[2] {
                for y in lo[1]..=hi[1] {
                    let edge = (z - c[2] as i64).abs() == k || (y - c[1] as i64).abs() == k;
                    let step = if edge { 1 } else { (2 * k).max(1) };
                    let mut x = lo[0];
                    // inside a ring only the two end cells of the row are new
                    if !edge && k > 0 {
                        x = c[0] as i64 - k;
                    }
                    while x <= hi[0] {
                        if x >= 0 {
                            let cell = self.flat([x as usize, y as usize, z as usize]);
                            for &i in &self.items[self.start[cell] as usize..self.start[cell + 1] as usize] {
                                let d2 = dist2(self.pts[i as usize], q);
                                if d2 < best_d2 || (d2 == best_d2 && (i as usize) > best) {
                                    best_d2 = d2;
                                    best = i as usize;
                                }
                            }
                        }
                        x += step;
                    }
                }
            }
            if best != usize::MAX && best_d2 <= (k as f64 * self.cell) * (k as f64 * self.cell) {
                break;
            }
        }
        (best, best_d2)
    }

    /// Calls f with the index of every point within r of q (distance at most r).
    pub fn ball(&self, q: V3, r: f64, mut f: impl FnMut(usize)) {
        let lo = [0, 1, 2].map(|i| (((q[i] - r - self.lo[i]) / self.cell).floor().max(0.0) as usize).min(self.dim[i] - 1));
        let hi = [0, 1, 2].map(|i| (((q[i] + r - self.lo[i]) / self.cell).floor().max(0.0) as usize).min(self.dim[i] - 1));
        let r2 = r * r;
        for z in lo[2]..=hi[2] {
            for y in lo[1]..=hi[1] {
                for x in lo[0]..=hi[0] {
                    let cell = self.flat([x, y, z]);
                    for &i in &self.items[self.start[cell] as usize..self.start[cell + 1] as usize] {
                        if dist2(self.pts[i as usize], q) <= r2 {
                            f(i as usize);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lcg(s: &mut u64) -> f64 {
        *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((*s >> 11) as f64) / ((1u64 << 53) as f64)
    }

    #[test]
    fn nearest_and_ball_match_brute_force() {
        let mut s = 7u64;
        let pts: Vec<V3> = (0..3000).map(|_| [lcg(&mut s) * 100.0 - 50.0, lcg(&mut s) * 60.0, lcg(&mut s) * 90.0 - 70.0]).collect();
        let g = Grid::new(pts.clone(), 3.0);
        for _ in 0..500 {
            let q = [lcg(&mut s) * 160.0 - 80.0, lcg(&mut s) * 100.0 - 20.0, lcg(&mut s) * 150.0 - 100.0];
            let (i, d2) = g.nearest(q);
            let (bi, bd) = pts.iter().enumerate().map(|(i, p)| (i, dist2(*p, q))).fold((0, f64::INFINITY), |a, b| if b.1 < a.1 { b } else { a });
            assert_eq!((i, d2), (bi, bd));
            let mut got = Vec::new();
            g.ball(q, 12.0, |i| got.push(i));
            got.sort();
            let want: Vec<usize> = (0..pts.len()).filter(|&i| dist2(pts[i], q) <= 144.0).collect();
            assert_eq!(got, want);
        }
    }
}
