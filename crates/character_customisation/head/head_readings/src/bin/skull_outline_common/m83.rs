//! The readings of makehuman_test/skull2_measure.py (reading 83): the skull's silhouette seen from the front, from the side, from behind and
//! from above, its proportions, and the curvature of each silhouette. The report (reading 83's second step) uses the same views.
#![allow(dead_code)]

use crate::data::V3;
use crate::geom::sample;
use crate::json::J;

pub const STEP: f64 = 2.0;
pub const EAR_BAND: (f64, f64) = (-50.0, 25.0);
pub const PROPS: [&str; 8] = ["top", "width 20", "width 40", "width 60", "width 80", "neck share", "top share", "skull width behind"];

pub struct View {
    pub name: &'static str,
    axes: (usize, usize),
    centre: (f64, f64),
    pub first: f64,
    pub count: usize,
    /// The unit vectors the angle is measured from (up) and toward (side).
    up: (f64, f64),
    side: (f64, f64),
    pub parts: &'static [(&'static str, f64, f64)],
    keep: fn(V3) -> bool,
    /// Whether the angles are read as they are (the side view) or as their absolute value (the others) when the parts are cut.
    pub signed: bool,
}

pub const VIEWS: [View; 4] = [
    View {
        name: "front",
        axes: (0, 1),
        centre: (0.0, 20.0),
        first: -116.0,
        count: 117,
        up: (0.0, 1.0),
        side: (1.0, 0.0),
        parts: &[("top", 0.0, 30.0), ("upper side", 30.0, 70.0), ("side", 70.0, 117.0)],
        keep: |p| p[1] > -60.0,
        signed: false,
    },
    View {
        name: "side",
        axes: (2, 1),
        centre: (-70.0, 20.0),
        first: -40.0,
        count: 96,
        up: (0.0, 1.0),
        side: (-1.0, 0.0),
        parts: &[("forehead and top", -40.0, 20.0), ("crown", 20.0, 80.0), ("back", 80.0, 125.0), ("nape", 125.0, 151.0)],
        keep: |p| p[1] > -110.0,
        signed: true,
    },
    View {
        name: "behind",
        axes: (0, 1),
        centre: (0.0, 0.0),
        first: -170.0,
        count: 171,
        up: (0.0, 1.0),
        side: (1.0, 0.0),
        parts: &[("top", 0.0, 40.0), ("upper side", 40.0, 80.0), ("side", 80.0, 120.0), ("neck", 120.0, 171.0)],
        keep: |p| p[2] < -125.0 && p[1] > -110.0,
        signed: false,
    },
    View {
        name: "above",
        axes: (0, 2),
        centre: (0.0, -70.0),
        first: -180.0,
        count: 180,
        up: (0.0, 1.0),
        side: (1.0, 0.0),
        parts: &[("front", 0.0, 40.0), ("sides", 40.0, 130.0), ("back", 130.0, 181.0)],
        keep: |p| p[1] > 25.0,
        signed: false,
    },
];

impl View {
    pub fn angle(&self, i: usize) -> f64 {
        self.first + STEP * i as f64
    }
}

/// A silhouette's radius per angle (NaN where there is none) and whether each outermost point lies on a filled skull.
fn silhouette(p: &[V3], fl: &[bool], v: &View) -> (Vec<f64>, Vec<bool>) {
    let pi = std::f64::consts::PI;
    let mut best_r = vec![-1.0f64; v.count];
    let mut best: Vec<Option<(f64, f64, bool)>> = vec![None; v.count];
    for (k, pt) in p.iter().enumerate() {
        if !(v.keep)(*pt) {
            continue;
        }
        let q = [pt[v.axes.0], pt[v.axes.1]];
        let d = [q[0] - v.centre.0, q[1] - v.centre.1];
        let a = d[0].mul_add(v.side.0, d[1] * v.side.1).atan2(d[0].mul_add(v.up.0, d[1] * v.up.1)) * (180.0 / pi);
        let r = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let mut cands: Vec<usize> = Vec::new();
        for shift in [0.0, 360.0, -360.0] {
            let base = ((a + shift - v.first) / STEP).floor() as i64;
            for i in base - 1..=base + 2 {
                if i >= 0 && (i as usize) < v.count {
                    cands.push(i as usize);
                }
            }
        }
        cands.sort_unstable();
        cands.dedup();
        for i in cands {
            let a0 = v.angle(i);
            let diff = (a - a0 + 180.0).rem_euclid(360.0) - 180.0;
            if diff.abs() <= STEP / 2.0 && r > best_r[i] {
                best_r[i] = r;
                best[i] = Some((q[0], q[1], fl[k]));
            }
        }
    }
    let mut out = vec![f64::NAN; v.count];
    let mut ofl = vec![false; v.count];
    for i in 0..v.count {
        if let Some((qx, qy, f)) = best[i] {
            out[i] = best_r[i];
            ofl[i] = f;
            if v.name == "front" && EAR_BAND.0 < qy && qy < EAR_BAND.1 && qx.abs() > 45.0 {
                out[i] = f64::NAN;
            }
        }
    }
    (out, ofl)
}

/// The polar curve's curvature per angle (1/mm), with the radius smoothed over 10 degrees.
fn curvature(r: &[f64], v: &View) -> Vec<f64> {
    let n = r.len();
    let th: Vec<f64> = (0..n).map(|i| v.angle(i).to_radians()).collect();
    let good: Vec<bool> = r.iter().map(|x| x.is_finite()).collect();
    if good.iter().filter(|g| **g).count() < 10 {
        return vec![f64::NAN; n];
    }
    let xp: Vec<f64> = (0..n).filter(|&i| good[i]).map(|i| th[i]).collect();
    let fp: Vec<f64> = (0..n).filter(|&i| good[i]).map(|i| r[i]).collect();
    let mut rr = r.to_vec();
    for i in 0..n {
        if !good[i] {
            rr[i] = interp(th[i], &xp, &fp);
        }
    }
    let mut padded = vec![rr[0]; 2];
    padded.extend(&rr);
    padded.extend([rr[n - 1]; 2]);
    let k = 1.0 / 5.0;
    let rs: Vec<f64> = (0..n).map(|i| (0..5).map(|j| padded[i + j] * k).sum::<f64>()).collect();
    let h = STEP.to_radians();
    let r1 = gradient(&rs, h);
    let r2 = gradient(&r1, h);
    (0..n)
        .map(|i| {
            if !good[i] {
                f64::NAN
            } else {
                (rs[i].powi(2) + 2.0 * r1[i].powi(2) - rs[i] * r2[i]) / (rs[i].powi(2) + r1[i].powi(2)).powf(1.5)
            }
        })
        .collect()
}

/// `np.interp(x, xp, fp)` for increasing xp.
fn interp(x: f64, xp: &[f64], fp: &[f64]) -> f64 {
    let n = xp.len();
    if x < xp[0] {
        return fp[0];
    }
    if x > xp[n - 1] {
        return fp[n - 1];
    }
    let j = xp.partition_point(|&v| v <= x).saturating_sub(1).min(n - 1);
    if x == xp[j] || j == n - 1 {
        return fp[j];
    }
    let slope = (fp[j + 1] - fp[j]) / (xp[j + 1] - xp[j]);
    slope * (x - xp[j]) + fp[j]
}

/// `np.gradient(f, h)`: central differences inside, one-sided at the two ends.
fn gradient(f: &[f64], h: f64) -> Vec<f64> {
    let n = f.len();
    let mut g = vec![0.0; n];
    g[0] = (f[1] - f[0]) / h;
    g[n - 1] = (f[n - 1] - f[n - 2]) / h;
    for i in 1..n - 1 {
        g[i] = (f[i + 1] - f[i - 1]) / (2.0 * h);
    }
    g
}

fn proportions(p: &[V3]) -> Vec<(&'static str, f64)> {
    let mut top = f64::NEG_INFINITY;
    for q in p {
        if q[0].abs() < 20.0 {
            top = top.max(q[1]);
        }
    }
    let mut out = vec![("top", top)];
    for (name, y) in [("width 20", 20.0), ("width 40", 40.0), ("width 60", 60.0), ("width 80", 80.0)] {
        let mut w = f64::NEG_INFINITY;
        let mut any = false;
        for q in p {
            if (q[1] - y).abs() < 1.5 {
                w = w.max(q[0].abs());
                any = true;
            }
        }
        out.push((name, if any { w * 2.0 } else { f64::NAN }));
    }
    out
}

/// From behind (skin more than 125 mm behind the eyes): the skull's largest width 10 to 65 mm over the eyes, the neck's least width 35 to 80 mm
/// under them, and the width 80 mm over them, the last two as shares of the first.
fn behind_props(p: &[V3]) -> Vec<(&'static str, f64)> {
    let q: Vec<V3> = p.iter().copied().filter(|q| q[2] < -125.0 && q[1] > -110.0).collect();
    let width = |y: f64| -> f64 {
        let (mut lmin, mut rmax) = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut have_l, mut have_r) = (false, false);
        for s in &q {
            if (s[1] - y).abs() < 4.0 {
                if s[0] < 0.0 {
                    lmin = lmin.min(s[0]);
                    have_l = true;
                } else if s[0] > 0.0 {
                    rmax = rmax.max(s[0]);
                    have_r = true;
                }
            }
        }
        if have_l && have_r {
            rmax - lmin
        } else {
            f64::NAN
        }
    };
    let nanmax = |v: Vec<f64>| v.into_iter().filter(|x| !x.is_nan()).fold(f64::NAN, |a, b| if a.is_nan() || b > a { b } else { a });
    let nanmin = |v: Vec<f64>| v.into_iter().filter(|x| !x.is_nan()).fold(f64::NAN, |a, b| if a.is_nan() || b < a { b } else { a });
    let sk = nanmax((10..70).step_by(5).map(|y| width(y as f64)).collect());
    let neck = nanmin((-80..-35).step_by(5).map(|y| width(y as f64)).collect());
    vec![("neck share", neck / sk), ("top share", width(80.0) / sk), ("skull width behind", sk)]
}

/// Every reading of one head (skull2_measure.read). `filled` marks the vertices that a bald reference filled.
pub fn read(v: &[V3], t: &[[usize; 3]], filled: Option<&[bool]>) -> J {
    let (p, which) = sample(v, t, 1.0);
    let fl: Vec<bool> = match filled {
        Some(f) => which.iter().map(|&w| t[w as usize].iter().any(|&i| f[i])).collect(),
        None => vec![false; p.len()],
    };
    let mut props = proportions(&p);
    props.extend(behind_props(&p));
    let mut out = vec![("props", J::obj(props.into_iter().map(|(k, x)| (k, J::Num(x))).collect()))];
    for view in &VIEWS {
        let (r, f) = silhouette(&p, &fl, view);
        let c = curvature(&r, view);
        out.push((view.name, J::obj(vec![("r", J::Floats(r)), ("filled", J::Bools(f)), ("curv", J::Floats(c))])));
    }
    J::obj(out)
}
