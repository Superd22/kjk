//! The lips in profile: a cut of the front-most skin up the face at one place across the mouth, its landmarks (the line between the
//! lips, the groove above the lip, the ridge at the upper lip's border, the fold under the lower lip and the lower lip's front) and the
//! numbers readings 146 and 147 take from them. Positions are head-frame mm.

use super::V3;
use serde_json::{Value, json};

pub const BAND: f64 = 1.0;
pub const STEP: f64 = 0.25;
/// The cut runs from LO below the line to HI above it (mm).
pub const LO: f64 = 24.0;
pub const HI: f64 = 26.0;
pub const TURN_MM: f64 = 2.0;

pub fn bins() -> usize {
    ((LO + HI) / STEP).round() as usize + 1
}

/// The front-most skin over (x, y) for y from line - LO to line + HI, over a band of BAND each side of x; NaN where there is none.
pub fn cut(v: &[V3], f: &[[u32; 3]], x: f64, line: f64) -> Vec<f64> {
    let n = bins();
    let y0 = line - LO;
    let mut z = vec![f64::NAN; n];
    for t in f {
        let q = t.map(|i| v[i as usize]);
        let (xmin, xmax) = (q.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min), q.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max));
        let (ymin, ymax) = (q.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min), q.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max));
        if xmax < x - BAND || xmin > x + BAND || ymax < y0 || ymin > line + HI || q.iter().all(|p| p[2] < 0.0) {
            continue;
        }
        let (a, b, c) = (q[0], q[1], q[2]);
        let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if den.abs() < 1e-12 {
            continue;
        }
        // sample the triangle every 0.2 mm
        let edge = [(a, b), (b, c), (c, a)].iter().map(|(p, r)| ((p[0] - r[0]).powi(2) + (p[1] - r[1]).powi(2) + (p[2] - r[2]).powi(2)).sqrt()).fold(0.0, f64::max);
        let m = (edge / 0.2).ceil().max(1.0) as usize;
        for i in 0..=m {
            for j in 0..=(m - i) {
                let (s, u) = (i as f64 / m as f64, j as f64 / m as f64);
                let w = 1.0 - s - u;
                let p = [0, 1, 2].map(|k| w * a[k] + s * b[k] + u * c[k]);
                if (p[0] - x).abs() > BAND || p[2] < 0.0 {
                    continue;
                }
                let bin = ((p[1] - y0) / STEP).round();
                if bin < 0.0 || bin as usize >= n {
                    continue;
                }
                let slot = &mut z[bin as usize];
                if slot.is_nan() || p[2] > *slot {
                    *slot = p[2];
                }
            }
        }
    }
    // small gaps between samples are filled from their neighbours
    let mut out = z.clone();
    for i in 0..n {
        if out[i].is_nan() {
            let lo = (0..i).rev().find(|&k| !z[k].is_nan());
            let hi = (i + 1..n).find(|&k| !z[k].is_nan());
            if let (Some(l), Some(h)) = (lo, hi)
                && h - l <= 4
            {
                let t = (i - l) as f64 / (h - l) as f64;
                out[i] = z[l] + t * (z[h] - z[l]);
            }
        }
    }
    out
}

pub fn y_of(i: usize, line: f64) -> f64 {
    line - LO + i as f64 * STEP
}

pub type Pt = [f64; 2];

#[derive(Clone, Copy)]
pub struct Marks {
    pub line: Pt,
    pub groove: Pt,
    pub ridge: Pt,
    pub fold: Option<Pt>,
    pub lower: Option<Pt>,
}

/// The index of the extreme of z between heights lo and hi (inclusive), measured from the chord between a and b when given.
pub fn extreme(z: &[f64], line: f64, lo: f64, hi: f64, chord: Option<(Pt, Pt)>, front: bool) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (i, &zi) in z.iter().enumerate() {
        let y = y_of(i, line);
        if y < lo || y > hi || zi.is_nan() {
            continue;
        }
        let ref_z = match chord {
            Some((a, b)) => a[1] + (y - a[0]) / (b[0] - a[0]) * (b[1] - a[1]),
            None => 0.0,
        };
        let d = if front { zi - ref_z } else { ref_z - zi };
        if best.is_none_or(|(_, bd)| d > bd) {
            best = Some((i, d));
        }
    }
    best.map(|(i, _)| i)
}

pub fn marks(z: &[f64], line_guess: f64) -> Option<Marks> {
    let pt = |i: usize| [y_of(i, line_guess), z[i]];
    let li = extreme(z, line_guess, line_guess - 2.5, line_guess + 2.5, None, false)?;
    let line = pt(li);
    let gi = extreme(z, line_guess, line[0] + 6.0, line[0] + 22.0, None, false)?;
    let groove = pt(gi);
    let ri = extreme(z, line_guess, line[0] + 0.5, groove[0] - 0.5, Some((groove, line)), true)?;
    let ridge = pt(ri);
    let fold = extreme(z, line_guess, line[0] - 22.0, line[0] - 6.0, None, false).map(pt);
    let lower = fold.and_then(|f| extreme(z, line_guess, f[0] + 0.5, line[0] - 0.5, Some((line, f)), true).map(pt));
    Some(Marks { line, groove, ridge, fold, lower })
}

pub fn z_at(z: &[f64], line: f64, y: f64) -> f64 {
    let t = (y - (line - LO)) / STEP;
    let i = t.floor();
    if i < 0.0 || i as usize + 1 >= z.len() {
        return f64::NAN;
    }
    let (a, b) = (z[i as usize], z[i as usize + 1]);
    a + (t - i) * (b - a)
}

/// The turn at the ridge: the angle between the way the profile comes down to the ridge from TURN_MM above and the way it leaves it to
/// TURN_MM below (degrees).
pub fn turn(z: &[f64], line: f64, ridge: Pt) -> f64 {
    let (za, zb) = (z_at(z, line, ridge[0] + TURN_MM), z_at(z, line, ridge[0] - TURN_MM));
    let a = [-TURN_MM, ridge[1] - za];
    let b = [-TURN_MM, zb - ridge[1]];
    let dot = a[0] * b[0] + a[1] * b[1];
    let n = (a[0] * a[0] + a[1] * a[1]).sqrt() * (b[0] * b[0] + b[1] * b[1]).sqrt();
    (dot / n).clamp(-1.0, 1.0).acos().to_degrees()
}

#[derive(Clone)]
pub struct Numbers {
    pub upper_height: f64,
    pub upper_forward: f64,
    pub turn: f64,
    pub lower_height: f64,
    pub lower_forward: f64,
    pub set_back: f64,
    pub drop: f64,
}

pub const KEYS: [&str; 7] = ["upper_height", "upper_forward", "turn", "lower_height", "lower_forward", "set_back", "drop"];

impl Numbers {
    pub fn of(z: &[f64], line_guess: f64, m: &Marks) -> Numbers {
        let (l, r) = (m.line, m.ridge);
        let (lh, lf, sb, drop) = match (m.lower, m.fold) {
            (Some(lo), Some(f)) => (l[0] - lo[0], lo[1] - l[1], r[1] - lo[1], (lo[1] - f[1]).atan2(lo[0] - f[0]).to_degrees()),
            _ => (f64::NAN, f64::NAN, f64::NAN, f64::NAN),
        };
        Numbers { upper_height: r[0] - l[0], upper_forward: r[1] - l[1], turn: turn(z, line_guess, r), lower_height: lh, lower_forward: lf, set_back: sb, drop }
    }

    pub fn get(&self, k: &str) -> f64 {
        match k {
            "upper_height" => self.upper_height,
            "upper_forward" => self.upper_forward,
            "turn" => self.turn,
            "lower_height" => self.lower_height,
            "lower_forward" => self.lower_forward,
            "set_back" => self.set_back,
            _ => self.drop,
        }
    }

    pub fn json(&self) -> Value {
        let mut o = serde_json::Map::new();
        for k in KEYS {
            o.insert(k.into(), json!(self.get(k)));
        }
        Value::Object(o)
    }
}

/// The root mean square gap between two cuts over 12 mm below the line to 14 mm above it, each cut at its own line, with the second
/// moved by (dy, dz).
pub fn gap(a: &[f64], la: f64, b: &[f64], lb: f64, dy: f64, dz: f64) -> f64 {
    let (mut ss, mut n) = (0.0, 0);
    let mut y = la - 12.0;
    while y <= la + 14.0 {
        let (za, zb) = (z_at(a, la, y), z_at(b, lb, y - dy) + dz);
        if !za.is_nan() && !zb.is_nan() {
            ss += (za - zb).powi(2);
            n += 1;
        }
        y += 0.5;
    }
    if n == 0 { f64::NAN } else { (ss / n as f64).sqrt() }
}

