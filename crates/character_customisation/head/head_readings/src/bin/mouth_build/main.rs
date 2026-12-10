//! The mouth built as its own construction, the way the nose and the eye opening were built (brief `mouth-rebuild`, 2026-12-01).
//!
//! **Why.** Every mouth slider before this one pushed the existing skin points by fixed amounts. Our points round the lips are about
//! 2.2 mm apart in rows that do not run where KOTOR's lip edge is. A push that asks for a sharp edge between two rows ripples the
//! skin, and smoothing removes the edge with the ripples. KOTOR's upper lip in profile is a wedge: the skin slopes down and forward
//! from the nose to a sharp ridge at the lip's border, and the red lip turns back from the ridge to the line between the lips. The lower
//! lip is smaller, tucked under, and drops steeply to the fold over the chin.
//!
//! **The shape.** The lips are described as a side profile swept from corner to corner. At each place `u` across the mouth (0 in the
//! middle, 1 at the corner, each side by its own half width), the profile has these points, measured from the line between the lips:
//! the upper lip's ridge at height `h_u(u)` and forward reach `f_u(u)`, two points on the red lip between the line and the ridge, two
//! points on the skin's wedge face between the ridge and the groove under the nose, the lower lip's front at depth `h_l(u)` and reach
//! `f_l(u)`, three points on the lower lip between the line and its front, and one point on the drop from the front to the fold. Every
//! forward reach is the height of the skin in front of the chord that joins the groove row to the fold row at that place, so the
//! lips are built on the face under them and the face's own curve across the mouth stays. The default profile is the median of
//! KOTOR's 57 heads, read on KOTOR's own meshes every millimetre across the mouth (`read`).
//!
//! **The placement.** Each point of the base's skin round the mouth is placed by its own height over the line between the lips on
//! the base, against the base's own landmarks at that place across the mouth (its ridge height, groove height, lower front depth and
//! fold depth, read on the base's profile the same way as KOTOR's): a point at a share of the way from the line to the base's ridge
//! lands at that share of the profile's upper lip, a point between the ridge and the groove lands on the wedge face, and the same
//! below with the lower lip and the drop to the fold. The groove and the fold hold still. The points keep their place across the mouth
//! and their texture layout, so MakeHuman's painted lips and the lip paint still land on them, and on the base the row nearest the
//! painted upper border sits at the ridge. Past 0.75 of the half width the placement fades out, and ends at the corner.
//!
//! **The sliders.** Each slider changes one named part of the profile, and the skin is placed again. Every part enters the placement
//! linearly, so each slider is exactly one movement per unit, and the placement at any values is the sum of the slider movements. The
//! slider "Sculpted lips" is the placement of the default profile itself (0 keeps the base's soft mouth, 1 places the skin on KOTOR's
//! median profile); every head carries it at 1. The others are measured in millimetres at the middle of the mouth, and a head's value
//! is its KOTOR head's own number less the median (`values`).
//!
//! Usage:
//! - `mouth_build read <out json>`: KOTOR's profile parameters per head and their medians (env `HEADS`).
//! - `mouth_build make <read json> <out slider json>`: the slider file in the slider files' format (`vertex_count`, `sliders`).
//! - `mouth_build values <read json> <values json in> <values json out>`: each head's slider values from its KOTOR numbers, the old
//!   mouth shape sliders dropped.

#[path = "../lowlip_common/mod.rs"]
#[allow(dead_code)]
mod common;

use common::lip_cuts::{cut, marks, z_at};
use common::stats::{nanmedian, np_interp};
use common::{Frame, Opening, V3};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::PathBuf;

const VC: usize = common::VC;
/// The places across the mouth where the profile is read and stored, as shares of the half width.
const DU: f64 = 0.05;
const U_MAX: f64 = 0.95;
/// The rows' places on the profile: the red lip's rings 1 and 2 as shares of the upper lip's height, the wedge face's rings 4 and 5
/// as shares of the way from the ridge to the groove, the lower lip's rings 1 to 3 as shares of its depth, and the drop's ring 5 as the
/// share of the way from the front to the fold.
const RED: [f64; 2] = [0.4, 0.75];
const WEDGE: [f64; 2] = [1.0 / 3.0, 2.0 / 3.0];
const LOWER: [f64; 3] = [0.3, 0.6, 0.85];
const DROP: f64 = 0.5;
/// The placement fades out past the corners, from FADE_IN to FADE_OUT of the half width.
const FADE_IN: f64 = 0.88;
const FADE_OUT: f64 = 1.02;

const NAMES: [&str; 11] = [
    "Sculpted lips",
    "Upper lip height",
    "Cupid's bow",
    "Upper lip forward",
    "Ridge sharpness",
    "Lower lip height",
    "Lower lip forward",
    "Mouth line depth",
    "Mouth width",
    "Corner depth",
    "Lip taper",
];

fn us() -> Vec<f64> {
    let n = (U_MAX / DU).round() as usize;
    (0..=n).map(|i| i as f64 * DU).collect()
}

/// One column of KOTOR's profile, relative to the line between the lips and to the chord from the groove to the fold.
#[derive(Clone, Copy, Default)]
struct Col {
    h_u: f64,
    f_u: f64,
    h_l: f64,
    f_l: f64,
    w_line: f64,
    v_g: f64,
    v_f: f64,
    /// the red lip's reach at RED shares of the height, as shares of f_u
    red: [f64; 2],
    /// the wedge face's departure from the straight line between the ridge and the groove, at WEDGE shares (mm, forward positive)
    wedge: [f64; 2],
    /// the lower lip's reach at LOWER shares of its depth, as shares of f_l
    lower: [f64; 3],
    /// the drop's departure from the straight line between the front and the fold at DROP (mm)
    drop: f64,
}

const FIELDS: usize = 16;

impl Col {
    fn flat(&self) -> [f64; FIELDS] {
        [
            self.h_u, self.f_u, self.h_l, self.f_l, self.w_line, self.v_g, self.v_f, self.red[0], self.red[1], self.wedge[0], self.wedge[1], self.lower[0], self.lower[1],
            self.lower[2], self.drop, 0.0,
        ]
    }

    fn from_flat(a: &[f64; FIELDS]) -> Col {
        Col {
            h_u: a[0],
            f_u: a[1],
            h_l: a[2],
            f_l: a[3],
            w_line: a[4],
            v_g: a[5],
            v_f: a[6],
            red: [a[7], a[8]],
            wedge: [a[9], a[10]],
            lower: [a[11], a[12], a[13]],
            drop: a[14],
        }
    }
}

/// KOTOR's profile at x on one head, or None when a landmark is missing.
fn read_col(v: &[V3], f: &[[u32; 3]], x: f64, line_guess: f64, held: (f64, f64)) -> Option<Col> {
    let z = cut(v, f, x, line_guess);
    let m = marks(&z, line_guess)?;
    let lower = m.lower?;
    m.fold?;
    let (line, ridge) = (m.line, m.ridge);
    // the chord joins the profile at the heights of our base's held rows above and below the line, so the reaches read on KOTOR
    // are the reaches our placement needs over the same chord
    let groove = [line[0] + held.0, z_at(&z, line_guess, line[0] + held.0)];
    let fold = [line[0] - held.1, z_at(&z, line_guess, line[0] - held.1)];
    if !(groove[1].is_finite() && fold[1].is_finite()) {
        return None;
    }
    let chord = |y: f64| groove[1] + (y - groove[0]) / (fold[0] - groove[0]) * (fold[1] - groove[1]);
    let w = |y: f64| z_at(&z, line_guess, y) - chord(y);
    let h_u = ridge[0] - line[0];
    let h_l = line[0] - lower[0];
    let w_line = w(line[0]);
    let w_ridge = w(ridge[0]);
    let w_lower = w(lower[0]);
    let f_u = w_ridge - w_line;
    let f_l = w_lower - w_line;
    if !(h_u > 1.0 && h_l > 1.0) {
        return None;
    }
    let share = |num: f64, den: f64| if den.abs() < 0.3 { f64::NAN } else { num / den };
    let red = RED.map(|s| share(w(line[0] + s * h_u) - w_line, f_u));
    let wedge = WEDGE.map(|s| {
        let y = ridge[0] + s * (groove[0] - ridge[0]);
        w(y) - (w_ridge + s * (w(groove[0]) - w_ridge))
    });
    let lower_s = LOWER.map(|s| share(w(line[0] - s * h_l) - w_line, f_l));
    let yd = lower[0] + DROP * (fold[0] - lower[0]);
    let drop = w(yd) - (w_lower + DROP * (w(fold[0]) - w_lower));
    Some(Col { h_u, f_u, h_l, f_l, w_line, v_g: groove[0] - line[0], v_f: line[0] - fold[0], red, wedge, lower: lower_s, drop })
}

struct KLips {
    cols: [Vec<(f64, f64)>; 2],
    halves: [f64; 2],
}

impl KLips {
    fn of(v: &Value) -> Option<KLips> {
        let side = |s: usize| -> Vec<(f64, f64)> {
            v["columns"][s].as_array().map(|a| a.iter().filter_map(|c| Some((c["x"].as_f64()?, c["line"][1].as_f64()?))).collect()).unwrap_or_default()
        };
        Some(KLips { cols: [side(0), side(1)], halves: [v["halves"][0].as_f64()?, v["halves"][1].as_f64()?] })
    }

    fn line(&self, x: f64) -> f64 {
        let cols = &self.cols[if x >= 0.0 { 0 } else { 1 }];
        let ax = x.abs();
        let mut best = cols[0];
        for c in cols {
            if (c.0 - ax).abs() < (best.0 - ax).abs() {
                best = *c;
            }
        }
        best.1
    }
}

/// `read`: KOTOR's profile per head, per u, as the mean of the two sides, and the medians over the heads.
fn read(out: &PathBuf) {
    let frame = Frame::load();
    let kotor_lips = common::json_tolerant(&common::data().join("makehuman_test/mouth/mouth13/values/lips_kotor_m13.json"));
    let names: Vec<String> = match std::env::var("HEADS") {
        Ok(s) if !s.is_empty() => s.split(',').map(str::to_string).collect(),
        _ => common::heads(),
    };
    let us = us();
    let base = Base::load();
    let per: Vec<(String, Option<(Vec<Option<Col>>, [f64; 2])>)> = common::par_map(&names, |name| {
        let Some(k) = KLips::of(&kotor_lips[name.as_str()]) else { return (name.clone(), None) };
        let (kv, kf) = common::kotor_mesh(&frame, name);
        let cols: Vec<Option<Col>> = us
            .iter()
            .map(|&u| {
                let both: Vec<Col> = [1.0, -1.0]
                    .iter()
                    .enumerate()
                    .filter_map(|(s, sign)| {
                        let x = sign * u * k.halves[s];
                        read_col(&kv, &kf, x, k.line(x), base.held_heights(sign * u * base.halves[s]))
                    })
                    .collect();
                if both.is_empty() {
                    return None;
                }
                let mut a = [0.0; FIELDS];
                for c in &both {
                    let f = c.flat();
                    for i in 0..FIELDS {
                        a[i] += f[i] / both.len() as f64;
                    }
                }
                Some(Col::from_flat(&a))
            })
            .collect();
        (name.clone(), Some((cols, k.halves)))
    });
    // medians per u and field
    let mut med = vec![[0.0; FIELDS]; us.len()];
    for (ui, m) in med.iter_mut().enumerate() {
        for i in 0..FIELDS {
            let vals: Vec<f64> = per.iter().filter_map(|(_, r)| r.as_ref().and_then(|(c, _)| c[ui].map(|c| c.flat()[i]))).filter(|x| !x.is_nan()).collect();
            m[i] = nanmedian(&vals);
        }
    }
    let mut heads = serde_json::Map::new();
    for (name, r) in &per {
        let Some((cols, halves)) = r else { continue };
        heads.insert(
            name.clone(),
            json!({
                "halves": halves,
                "cols": cols.iter().map(|c| c.map(|c| json!(c.flat().to_vec()))).collect::<Vec<_>>(),
            }),
        );
    }
    let fields = ["h_u", "f_u", "h_l", "f_l", "w_line", "v_g", "v_f", "red1", "red2", "wedge1", "wedge2", "lower1", "lower2", "lower3", "drop", "spare"];
    println!("{:>5} {}", "u", fields.iter().map(|f| format!("{f:>7}")).collect::<Vec<_>>().join(" "));
    for (ui, u) in us.iter().enumerate() {
        println!("{u:>5.2} {}", med[ui].iter().map(|x| format!("{x:>7.2}")).collect::<Vec<_>>().join(" "));
    }
    let halves: Vec<f64> = per.iter().filter_map(|(_, r)| r.as_ref().map(|(_, h)| (h[0] + h[1]) / 2.0)).collect();
    println!("median half width {:.2} mm", nanmedian(&halves));
    std::fs::write(
        out,
        serde_json::to_string(&json!({ "us": us, "fields": fields, "medians": med.iter().map(|m| m.to_vec()).collect::<Vec<_>>(), "median_half": nanmedian(&halves), "heads": heads })).unwrap(),
    )
    .unwrap();
}

/// The profile's parameters a slider changes, all at the middle of the mouth unless said: millimetres added to the upper lip's height
/// (scaling its curve), the Cupid's bow's extra dip, millimetres added to the upper reach, the ridge's extra sharpness, the lower
/// height and reach, the line's extra depth, the corner's extra width, the corner's extra depth, and the taper.
#[derive(Clone, Copy, Default)]
struct Params {
    sculpt: f64,
    up_h: f64,
    bow: f64,
    up_f: f64,
    sharp: f64,
    low_h: f64,
    low_f: f64,
    line_d: f64,
    width: f64,
    corner_d: f64,
    taper: f64,
}

impl Params {
    fn from_index(i: usize, x: f64) -> Params {
        let mut p = Params::default();
        match i {
            0 => p.sculpt = x,
            1 => p.up_h = x,
            2 => p.bow = x,
            3 => p.up_f = x,
            4 => p.sharp = x,
            5 => p.low_h = x,
            6 => p.low_f = x,
            7 => p.line_d = x,
            8 => p.width = x,
            9 => p.corner_d = x,
            _ => p.taper = x,
        }
        p
    }
}

/// The default profile from `read`, and its parts as functions of u.
struct Template {
    us: Vec<f64>,
    med: Vec<[f64; FIELDS]>,
    median_half: f64,
}

impl Template {
    fn load(path: &PathBuf) -> Template {
        let j = common::json_tolerant(path);
        let us: Vec<f64> = j["us"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        let med: Vec<[f64; FIELDS]> = j["medians"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| {
                let v: Vec<f64> = m.as_array().unwrap().iter().map(|x| x.as_f64().unwrap_or(0.0)).collect();
                let mut a = [0.0; FIELDS];
                a.copy_from_slice(&v[..FIELDS]);
                a
            })
            .collect();
        Template { us, med, median_half: j["median_half"].as_f64().unwrap() }
    }

    fn field(&self, i: usize, u: f64) -> f64 {
        let fp: Vec<f64> = self.med.iter().map(|m| m[i]).collect();
        np_interp(u.abs().min(U_MAX), &self.us, &fp)
    }

    /// The middle band's value of a field: its mean over u in 0.4 to 0.6, where the Cupid's bow does not reach.
    fn mid(&self, i: usize) -> f64 {
        let v: Vec<f64> = self.us.iter().zip(&self.med).filter(|(u, _)| (0.4..=0.6).contains(*u)).map(|(_, m)| m[i]).collect();
        v.iter().sum::<f64>() / v.len() as f64
    }

    /// The Cupid's bow's dip: the middle's height less the middle band's.
    fn dip(&self) -> f64 {
        self.field(0, 0.0) - self.mid(0)
    }

    /// The profile at u with the parameters applied.
    fn col(&self, u: f64, p: &Params) -> Col {
        let au = u.abs();
        let taper = 1.0 - p.taper * ((au - 0.5) / 0.5).clamp(0.0, 1.0);
        let bow = {
            // the dip's shape: -1 at the middle, 0 from 0.35 out, a raised cosine between
            let t = (au / 0.35).min(1.0);
            -(0.5 + 0.5 * (std::f64::consts::PI * t).cos())
        };
        let mut c = Col::from_flat(&self.med[0]);
        let f = |i: usize| self.field(i, u);
        c.h_u = (f(0) * (1.0 + p.up_h / self.mid(0)) + p.bow * bow) * taper;
        c.f_u = f(1) * (1.0 + p.up_f / self.mid(1));
        c.h_l = f(2) * (1.0 + p.low_h / self.mid(2)) * taper;
        c.f_l = f(3) * (1.0 + p.low_f / self.mid(3));
        c.w_line = f(4) - p.line_d;
        c.v_g = f(5);
        c.v_f = f(6);
        c.red = [f(7), f(8)];
        c.wedge = [f(9), f(10)];
        c.lower = [f(11), f(12), f(13)];
        c.drop = f(14);
        c
    }
}

/// The shared base's mouth: each vertex's side, the opening's line, and the base's own lip landmarks at every millimetre across
/// the mouth, read on the base's profile the way KOTOR's are: the ridge's height, the groove's height, the lower front's depth and the
/// fold's depth, each the mean of the two sides so the placement is symmetrical.
struct Base {
    p: Vec<V3>,
    skin: Vec<u8>,
    bag: Vec<u8>,
    halves: [f64; 2],
    opening: Opening,
    /// at |x| every LAND_DX from 0: (ridge height, groove height, lower front depth, fold depth)
    land: Vec<[f64; 4]>,
}

const LAND_DX: f64 = 1.0;

/// A running median over 5 samples, NaN skipped.
fn smooth5(v: &[f64]) -> Vec<f64> {
    (0..v.len())
        .map(|i| {
            let (lo, hi) = (i.saturating_sub(2), (i + 2).min(v.len() - 1));
            nanmedian(&v[lo..=hi].iter().copied().filter(|x| !x.is_nan()).collect::<Vec<_>>())
        })
        .collect()
}

impl Base {
    fn load() -> Base {
        let frame = Frame::load();
        let p: Vec<V3> = head_readings::io::f64s(&common::input().join("base.bin")).as_chunks::<3>().0.iter().map(|c| frame.local(*c)).collect();
        let skin = head_readings::io::u8s(&common::input().join("skin.bin"));
        let bag = head_readings::io::u8s(&common::input().join("extra/mouth_bag.bin"));
        let tris = common::skin_triangles();
        let opening = Opening::load();
        let pts = opening.points(&p);
        let halves = [pts.iter().map(|q| q[0]).fold(f64::NEG_INFINITY, f64::max), -pts.iter().map(|q| q[0]).fold(f64::INFINITY, f64::min)];
        let n = (40.0 / LAND_DX) as usize + 1;
        let mut raw: Vec<[f64; 4]> = Vec::new();
        for i in 0..n {
            let ax = i as f64 * LAND_DX;
            let mut acc = [0.0; 4];
            let mut cnt = 0.0;
            for (hs, sign) in [1.0, -1.0].iter().enumerate() {
                let x = sign * ax;
                if ax > halves[hs] + 2.0 {
                    continue;
                }
                let lg = opening.line(&p, x.clamp(-halves[1], halves[0]));
                let z = cut(&p, &tris, x, lg);
                let Some(m) = marks(&z, lg) else { continue };
                let (Some(f), Some(l)) = (m.fold, m.lower) else { continue };
                acc[0] += m.ridge[0] - m.line[0];
                acc[1] += m.groove[0] - m.line[0];
                acc[2] += m.line[0] - l[0];
                acc[3] += m.line[0] - f[0];
                cnt += 1.0;
            }
            raw.push(if cnt > 0.0 { acc.map(|a| a / cnt) } else { [f64::NAN; 4] });
        }
        // the ridge row: the third row of points from the opening above the line (the row nearest the painted upper border), so
        // that row is snapped exactly onto the ridge; its heights along x, the two sides averaged and smoothed
        let mut nb: Vec<Vec<usize>> = vec![Vec::new(); VC];
        for t in &tris {
            for a in 0..3 {
                let (u, v) = (t[a] as usize, t[(a + 1) % 3] as usize);
                if bag[u] != 0 || bag[v] != 0 {
                    continue;
                }
                nb[u].push(v);
                nb[v].push(u);
            }
        }
        let seeds: Vec<usize> = common::anchors("OPENING_UPPER").iter().map(|row| row.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap().0).collect();
        let mut d = vec![usize::MAX; VC];
        let mut front = seeds.clone();
        for &sd in &seeds {
            d[sd] = 0;
        }
        for k in 0..3 {
            let mut next = Vec::new();
            for &v in &front {
                for &u in &nb[v] {
                    if d[u] == usize::MAX && skin[u] != 0 {
                        d[u] = k + 1;
                        next.push(u);
                    }
                }
            }
            front = next;
        }
        let mut ridge_row: Vec<(f64, f64)> = (0..VC)
            .filter(|&v| d[v] == 3 && p[v][0].abs() < 30.0)
            .map(|v| {
                let x = p[v][0];
                (x.abs(), p[v][1] - opening.line(&p, x.clamp(-halves[1], halves[0])))
            })
            .filter(|r| r.1 > 0.0)
            .collect();
        ridge_row.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (i, r) in raw.iter_mut().enumerate() {
            let ax = i as f64 * LAND_DX;
            let near: Vec<f64> = ridge_row.iter().filter(|r| (r.0 - ax).abs() <= 3.0).map(|r| r.1).collect();
            if near.len() >= 2 {
                r[0] = nanmedian(&near);
            }
        }
        let mut land = vec![[0.0; 4]; n];
        for k in 0..4 {
            let col: Vec<f64> = raw.iter().map(|r| r[k]).collect();
            let sm = smooth5(&col);
            // past the last readable column the landmarks keep their last value
            let mut last = f64::NAN;
            for i in 0..n {
                if !sm[i].is_nan() {
                    last = sm[i];
                }
                land[i][k] = if sm[i].is_nan() { last } else { sm[i] };
            }
        }
        eprintln!("base landmarks at x 0, 10, 20 mm (ridge, groove, lower front, fold): {:?} {:?} {:?}", land[0].map(|x| (x * 10.0).round() / 10.0), land[10].map(|x| (x * 10.0).round() / 10.0), land[20].map(|x| (x * 10.0).round() / 10.0));
        Base { p, skin, bag, halves, opening, land }
    }

    fn land_at(&self, x: f64, k: usize) -> f64 {
        let t = (x.abs() / LAND_DX).min((self.land.len() - 1) as f64);
        let (i, f) = (t.floor() as usize, t.fract());
        let j = (i + 1).min(self.land.len() - 1);
        self.land[i][k] * (1.0 - f) + self.land[j][k] * f
    }

    /// The heights of the held rows above (the groove) and below (the fold) the line at x.
    fn held_heights(&self, x: f64) -> (f64, f64) {
        (self.land_at(x, 1), self.land_at(x, 3))
    }

    fn line_y(&self, x: f64) -> f64 {
        self.opening.line(&self.p, x.clamp(-self.halves[1], self.halves[0]))
    }

    /// The target of vertex v under the profile with parameters p, or None when the vertex is not placed.
    fn target(&self, t: &Template, v: usize, p: &Params, chord: &dyn Fn(f64, f64) -> f64) -> Option<V3> {
        let q = self.p[v];
        if self.skin[v] == 0 || self.bag[v] != 0 || q[2] < 10.0 || q[0].abs() > 40.0 {
            return None;
        }
        let hs = if q[0] >= 0.0 { 0 } else { 1 };
        let half = self.halves[hs];
        let u = q[0] / half;
        if u.abs() >= FADE_OUT {
            return None;
        }
        let y_l = self.line_y(q[0]);
        let own = q[1] - y_l;
        let (h3b, vg, h4b, vf) = (self.land_at(q[0], 0), self.land_at(q[0], 1), self.land_at(q[0], 2), self.land_at(q[0], 3));
        if own >= vg || own <= -vf {
            return None;
        }
        let c = t.col(u, p);
        // a share of the way through a list of shares at fixed stations, 0 at the start and the last value at the end
        let along = |t: f64, stations: &[f64], vals: &[f64]| -> f64 { np_interp(t, stations, vals) };
        let (vv, ww): (f64, f64) = if own >= 0.0 {
            if own < h3b {
                let sh = own / h3b;
                let red = along(sh, &[0.0, RED[0], RED[1], 1.0], &[0.0, c.red[0], c.red[1], 1.0]);
                let sharp = p.sharp * (1.0 - ((sh - 0.75) / 0.25).abs()).clamp(0.0, 1.0);
                (sh * c.h_u, c.w_line + red * c.f_u - sharp)
            } else {
                let sh = (own - h3b) / (vg - h3b);
                let w_ridge = c.w_line + c.f_u;
                let dev = along(sh, &[0.0, WEDGE[0], WEDGE[1], 1.0], &[0.0, c.wedge[0], c.wedge[1], 0.0]);
                let sharp = p.sharp * (1.0 - ((sh - 0.33) / 0.33).abs()).clamp(0.0, 1.0);
                (c.h_u + sh * (vg - c.h_u), w_ridge * (1.0 - sh) + dev - sharp)
            }
        } else {
            let d = -own;
            if d < h4b {
                let sh = d / h4b;
                let low = along(sh, &[0.0, LOWER[0], LOWER[1], LOWER[2], 1.0], &[0.0, c.lower[0], c.lower[1], c.lower[2], 1.0]);
                (-sh * c.h_l, c.w_line + low * c.f_l)
            } else {
                let sh = (d - h4b) / (vf - h4b);
                let w_front = c.w_line + c.f_l;
                (-c.h_l - sh * (vf - c.h_l), w_front * (1.0 - sh) + c.drop * 4.0 * sh * (1.0 - sh))
            }
        };
                // the line's depth and the corner's depth act on the lips and fade toward the held rows
        let toward_held = if own >= 0.0 { 1.0 - (own / vg).clamp(0.0, 1.0) } else { 1.0 - (-own / vf).clamp(0.0, 1.0) };
        let corner = ((u.abs() - 0.6) / 0.4).clamp(0.0, 1.0).powi(2) * p.corner_d * toward_held;
        let x = q[0] * (1.0 + p.width / half * toward_held);
        let y = y_l + vv;
        Some([x, y, chord(q[0], y) + ww - corner])
    }

    fn fade(&self, v: usize) -> f64 {
        let hs = if self.p[v][0] >= 0.0 { 0 } else { 1 };
        let au = (self.p[v][0] / self.halves[hs]).abs();
        let t = ((au - FADE_IN) / (FADE_OUT - FADE_IN)).clamp(0.0, 1.0);
        1.0 - t * t * (3.0 - 2.0 * t)
    }
}

/// `make`: the slider file. "Sculpted lips" moves the base onto the default profile; each other slider is the placement's change per
/// unit of its parameter, on top of the default.
fn make(read_json: &PathBuf, out: &PathBuf) {
    let t = Template::load(read_json);
    let base = Base::load();
    let frame = Frame::load();
    // movements are stored in world metres: undo the head frame's turn and scale
    let to_world = |d: V3| -> V3 {
        let mut o = [0.0; 3];
        for (k, ax) in frame.axes.iter().enumerate() {
            for c in 0..3 {
                o[c] += d[k] / frame.scale * ax[c];
            }
        }
        o
    };
    let default = Params { sculpt: 1.0, ..Params::default() };
    // the chord's end heights per column, read once on the base's own profile every 0.5 mm
    let tris = common::skin_triangles();
    let mut chord_ends: HashMap<i64, (f64, f64, f64, f64)> = HashMap::new();
    for i in -80..=80 {
        let x = i as f64 * 0.5;
        let y_l = base.line_y(x);
        let (vg, vf) = base.held_heights(x);
        let z = cut(&base.p, &tris, x, y_l);
        chord_ends.insert(i, (y_l + vg, z_at(&z, y_l, y_l + vg), y_l - vf, z_at(&z, y_l, y_l - vf)));
    }
    let chord = |x: f64, y: f64| -> f64 {
        let i = ((x / 0.5).round() as i64).clamp(-80, 80);
        let (yt, zt, yb, zb) = chord_ends[&i];
        zt + (y - yt) / (yb - yt) * (zb - zt)
    };
    let mut sliders = Vec::new();
    let hints = [
        "The lips placed on KOTOR's median lip profile: a wedge-shaped upper lip with a sharp ridge at its border, a Cupid's bow, and a smaller lower lip tucked under it. At 0 the mouth keeps the base's soft shape. Every head carries it at 1.",
        "How tall the upper lip is from the line between the lips to its ridge, in millimetres added at the middle of the mouth. The whole border rises with it.",
        "How deep the Cupid's bow dips in the middle of the upper lip's border, in millimetres. The peaks stay where they are.",
        "How far the upper lip's ridge stands forward of the line between the lips, in millimetres added at the middle.",
        "How sharply the skin creases at the upper lip's ridge, in millimetres: the rows just above and just below the ridge are pulled back by this much.",
        "How far the lower lip's front sits below the line between the lips, in millimetres added at the middle.",
        "How far the lower lip's front stands forward of the line between the lips, in millimetres added at the middle.",
        "How deep the line between the lips sits in the face, in millimetres. Both lips move back with it, less so toward the skin round them.",
        "How far each corner of the mouth moves outward, in millimetres.",
        "How far the corners of the mouth are set back into the cheeks, in millimetres.",
        "How fast the lips thin toward the corners: at 1 both lips reach the corners at no height, at 0 they keep KOTOR's median taper.",
    ];
    let ranges = [(0.0, 1.0), (-4.0, 6.0), (-4.0, 4.0), (-4.0, 5.0), (-1.0, 2.0), (-5.0, 5.0), (-4.0, 5.0), (-3.0, 3.0), (-5.0, 6.0), (-2.0, 4.0), (-0.5, 1.0)];
    for (i, name) in NAMES.iter().enumerate() {
        let mut vertices = Vec::new();
        let mut moves = Vec::new();
        let mut largest = 0.0f64;
        for v in 0..VC {
            let fade = base.fade(v);
            let d = if i == 0 {
                base.target(&t, v, &default, &chord).map(|tg| [0, 1, 2].map(|k| tg[k] - base.p[v][k]))
            } else {
                let mut p = default;
                let e = Params::from_index(i, 1.0);
                p.up_h += e.up_h;
                p.bow += e.bow;
                p.up_f += e.up_f;
                p.sharp += e.sharp;
                p.low_h += e.low_h;
                p.low_f += e.low_f;
                p.line_d += e.line_d;
                p.width += e.width;
                p.corner_d += e.corner_d;
                p.taper += e.taper;
                match (base.target(&t, v, &p, &chord), base.target(&t, v, &default, &chord)) {
                    (Some(a), Some(b)) => Some([0, 1, 2].map(|k| a[k] - b[k])),
                    _ => None,
                }
            };
            let Some(d) = d else { continue };
            let d = d.map(|x| x * fade);
            let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if n < 1e-4 {
                continue;
            }
            largest = largest.max(n);
            let w = to_world(d);
            vertices.push(v as u32);
            moves.extend(w.iter().map(|x| *x as f32));
        }
        eprintln!("{name}: {} vertices, largest move {largest:.2} mm per unit", vertices.len());
        sliders.push(json!({
            "name": name, "kind": "shape", "zone": "mh_mouth", "unit": if i == 0 || i == 10 { "" } else { "mm" }, "low": ranges[i].0, "high": ranges[i].1,
            "vertices": vertices, "moves": moves, "hint": hints[i], "measure": "", "keys": [], "group": "mouth",
        }));
    }
    std::fs::write(out, serde_json::to_string(&json!({ "vertex_count": VC, "sliders": sliders, "fields": [] })).unwrap()).unwrap();
    println!("wrote {} sliders to {}", sliders.len(), out.display());
    println!("template at the middle band: upper height {:.2}, upper forward {:.2}, lower height {:.2}, lower forward {:.2}, line depth {:.2}, dip {:.2}, median half width {:.2}", t.mid(0), t.mid(1), t.mid(2), t.mid(3), t.mid(4), t.dip(), t.median_half);
}

/// `values`: each head's slider values from its own KOTOR numbers, less the template's.
fn values(read_json: &PathBuf, values_in: &PathBuf, out: &PathBuf) {
    let t = Template::load(read_json);
    let j = common::json_tolerant(read_json);
    let mut vals = common::json_tolerant(values_in);
    let dropped = [
        "Lower lip height", "Width", "Cupid's bow", "Lower lip volume", "Upper lip extent (down / up)", "Lower lip width", "Upper lip width", "Upper lip height", "Upper lip volume",
        "Cupid's bow width", "Lower lip extent (down / up)", "Upper lip middle (down / up)", "Lower lip middle (down / up)", "Philtrum volume", "Fold under the lower lip",
        "Lower lip fullness", "Lower lip tuck", "Lip definition", "Depth", "Height",
    ];
    let heads: Vec<String> = vals["values"].as_object().unwrap().keys().cloned().collect();
    let mut table = Vec::new();
    for h in &heads {
        let obj = vals["values"][h.as_str()].as_object_mut().unwrap();
        for d in dropped {
            obj.remove(&format!("mh_mouth:{d}"));
        }
        let mut set: HashMap<&str, f64> = HashMap::new();
        set.insert("Sculpted lips", 1.0);
        if let Some(k) = j["heads"].get(h.as_str()) {
            let cols: Vec<Option<[f64; FIELDS]>> = k["cols"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| {
                    c.as_array().map(|a| {
                        let mut f = [0.0; FIELDS];
                        for (i, x) in a.iter().enumerate() {
                            f[i] = x.as_f64().unwrap_or(f64::NAN);
                        }
                        f
                    })
                })
                .collect();
            let mid = |i: usize| -> f64 {
                let v: Vec<f64> = t.us.iter().zip(&cols).filter(|(u, c)| (0.4..=0.6).contains(*u) && c.is_some()).map(|(_, c)| c.unwrap()[i]).filter(|x| !x.is_nan()).collect();
                if v.is_empty() { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 }
            };
            let at0 = |i: usize| cols[0].map_or(f64::NAN, |c| c[i]);
            let halves = [k["halves"][0].as_f64().unwrap(), k["halves"][1].as_f64().unwrap()];
            let own = [
                ("Upper lip height", mid(0) - t.mid(0)),
                ("Cupid's bow", -((at0(0) - mid(0)) - t.dip())),
                ("Upper lip forward", mid(1) - t.mid(1)),
                ("Lower lip height", mid(2) - t.mid(2)),
                ("Lower lip forward", mid(3) - t.mid(3)),
                ("Mouth line depth", -(mid(4) - t.mid(4))),
                ("Mouth width", (halves[0] + halves[1]) / 2.0 - t.median_half),
            ];
            for (n, x) in own {
                if x.is_finite() {
                    set.insert(n, x);
                }
            }
        }
        let mut row = vec![h.clone()];
        for n in NAMES {
            if let Some(x) = set.get(n) {
                obj.insert(format!("mh_mouth:{n}"), json!(x));
                row.push(format!("{x:.2}"));
            } else {
                row.push("-".into());
            }
        }
        table.push(row);
    }
    println!("{:<20} {}", "head", NAMES.iter().map(|n| format!("{:>10}", &n[..n.len().min(10)])).collect::<Vec<_>>().join(" "));
    for r in table {
        println!("{:<20} {}", r[0], r[1..].iter().map(|x| format!("{x:>10}")).collect::<Vec<_>>().join(" "));
    }
    std::fs::write(out, serde_json::to_string(&vals).unwrap()).unwrap();
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(String::as_str) {
        Some("read") if a.len() == 2 => read(&PathBuf::from(&a[1])),
        Some("make") if a.len() == 3 => make(&PathBuf::from(&a[1]), &PathBuf::from(&a[2])),
        Some("values") if a.len() == 4 => values(&PathBuf::from(&a[1]), &PathBuf::from(&a[2]), &PathBuf::from(&a[3])),
        _ => {
            eprintln!("usage: mouth_build read <out json> | make <read json> <out slider json> | values <read json> <values in> <values out>");
            std::process::exit(2);
        }
    }
}
