//! The middle profile of a face and the landmarks read on it, as `face_place.py` did.

use crate::base::*;

const BAND: f64 = 2.5;

/// The middle profile as the front-most skin at each height, every 0.5 mm from -140 to 10, over a band BAND mm each side of the middle, read
/// on points sampled over the triangles about 0.3 mm apart. Heights are y and depths z; a height with no skin has NaN.
pub fn profile(v: &[V3], f: &[[usize; 3]]) -> (Vec<f64>, Vec<f64>) {
    let (top, bottom, zmin) = (10.0, -140.0, 0.0);
    let n = ((top - bottom) / 0.5_f64).ceil() as usize;
    let ys: Vec<f64> = (0..n).map(|i| bottom + i as f64 * 0.5).collect();
    let mut z = vec![f64::NAN; n];
    for t in f {
        let (a, b, c) = (v[t[0]], v[t[1]], v[t[2]]);
        let minx = a[0].abs().min(b[0].abs()).min(c[0].abs());
        let maxz = a[2].max(b[2]).max(c[2]);
        if !(minx < BAND + 10.0 && maxz > zmin) {
            continue;
        }
        let area = norm(cross(sub(b, a), sub(c, a)));
        let k = ((area / 2.0).sqrt() / 0.3).ceil() as i64 + 1;
        for ui in 0..=k {
            for wi in 0..=(k - ui) {
                let (u, w) = (ui as f64 / k as f64, wi as f64 / k as f64);
                let p = [0, 1, 2].map(|d| a[d] + u * (b[d] - a[d]) + w * (c[d] - a[d]));
                if p[0].abs() < BAND && p[2] > zmin {
                    let i = ((p[1] - ys[0]) / 0.5).round_ties_even();
                    if i >= 0.0 && (i as usize) < n {
                        let i = i as usize;
                        z[i] = if z[i].is_nan() { p[2] } else { z[i].max(p[2]) };
                    }
                }
            }
        }
    }
    (ys, z)
}

type P2 = [f64; 2];

struct Prof<'a> {
    ys: &'a [f64],
    z: &'a [f64],
}

impl Prof<'_> {
    fn valid(&self, i: usize) -> bool {
        !self.z[i].is_nan()
    }

    /// The point chosen by `f` over the heights lo to hi (`f` gives the index of the best value). A crest on either end of the window is no
    /// crest and reads None unless `edge`.
    fn pick(&self, lo: f64, hi: f64, argmax: bool, edge: bool) -> Option<P2> {
        let idx: Vec<usize> = (0..self.ys.len())
            .filter(|&i| self.ys[i] >= lo && self.ys[i] <= hi && self.valid(i))
            .collect();
        if idx.is_empty() {
            return None;
        }
        let mut k = 0;
        for j in 1..idx.len() {
            let better = if argmax {
                self.z[idx[j]] > self.z[idx[k]]
            } else {
                self.z[idx[j]] < self.z[idx[k]]
            };
            if better {
                k = j;
            }
        }
        if !edge && (k == 0 || k == idx.len() - 1) {
            return None;
        }
        Some([self.ys[idx[k]], self.z[idx[k]]])
    }

    /// The point deepest behind the chord from a to b (between them in height).
    fn deepest(&self, a: P2, b: P2) -> Option<P2> {
        let (lo, hi) = (a[0].min(b[0]), a[0].max(b[0]));
        let mut best: Option<(usize, f64)> = None;
        for i in (0..self.ys.len()).filter(|&i| self.ys[i] > lo && self.ys[i] < hi && self.valid(i))
        {
            let t = (self.ys[i] - a[0]) / (b[0] - a[0]);
            let depth = a[1] + t * (b[1] - a[1]) - self.z[i];
            if best.is_none_or(|(_, d)| depth > d) {
                best = Some((i, depth));
            }
        }
        best.map(|(i, _)| [self.ys[i], self.z[i]])
    }

    /// The point furthest in front of the chord from a to b (between them in height).
    fn front(&self, a: P2, b: P2) -> P2 {
        let mut best: Option<(usize, f64)> = None;
        for i in
            (0..self.ys.len()).filter(|&i| self.ys[i] > b[0] && self.ys[i] < a[0] && self.valid(i))
        {
            let t = (self.ys[i] - a[0]) / (b[0] - a[0]);
            let d = self.z[i] - (a[1] + t * (b[1] - a[1]));
            if best.is_none_or(|(_, x)| d > x) {
                best = Some((i, d));
            }
        }
        let (i, _) = best.expect("front: no skin between the two points");
        [self.ys[i], self.z[i]]
    }
}

/// The heights read on a middle profile: the nose tip, the line between the lips and the chin's bottom, each None where it is unread. The
/// other landmarks of `face_place.py` are found on the way, since the chin's bottom depends on the lower lip.
pub struct Landmarks {
    pub nose_tip: Option<P2>,
    pub lip_line: Option<P2>,
    pub chin_bottom: Option<P2>,
}

pub fn landmarks(ys: &[f64], z: &[f64], line_y: f64) -> Landmarks {
    let p = Prof { ys, z };
    let tip = p.pick(-60.0, -20.0, true, true).expect("nose tip");
    let line = p
        .pick(line_y - 2.5, line_y + 2.5, false, true)
        .expect("line between the lips");
    let base = p.deepest(tip, line).expect("nose base");
    let _upper_lip = p.front(base, line);
    let ll = p.pick(line[0] - 16.0, line[0] - 0.5, true, false);
    let mut out = Landmarks {
        nose_tip: Some(tip),
        lip_line: Some(line),
        chin_bottom: None,
    };
    if let Some(ll) = ll {
        let mut cb: Option<P2> = None;
        for i in 0..ys.len() {
            if ys[i] < ll[0] && p.valid(i) && z[i] > ll[1] - 30.0 && cb.is_none_or(|c| ys[i] < c[0])
            {
                cb = Some([ys[i], z[i]]);
            }
        }
        out.chin_bottom = Some(cb.expect("chin bottom"));
    }
    out
}
