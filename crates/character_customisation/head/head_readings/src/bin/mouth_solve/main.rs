//! The mouth's solve: each head's mouth sliders solved again against KOTOR's own mouth, every other slider held at the set's values.
//!
//! The set's own solve matches our skin to KOTOR's surface point to plane and pins only the eyes, so nothing holds our lips to KOTOR's.
//! On a head whose lips are tall, such as Female C2, our line between the lips can slide up KOTOR's lip front and still lie on its
//! surface (reading 145). This solve adds point targets for the lips, read from the scorecard's file of KOTOR's lips:
//! - the line between the lips (the middle of the lip paint's two opening curves) at KOTOR's line, column by column;
//! - the lip paint's upper and lower borders at KOTOR's painted borders, so the 3D lip and its paint draw the same curve (with `TRACED`,
//!   KOTOR's painted lips traced by eye, as reading 148 reads them, which also give the corners);
//! - the two ends of the opening at KOTOR's mouth corners, which sets the mouth's width.
//! The skin from the base of KOTOR's nose to the fold over its chin is matched point to plane, as in the set's solve, so the lips take
//! KOTOR's shape in depth (the lower lip's reach and roll, the upper lip's height).
//!
//! A head's change from the shared base may crumple the skin round the lips (reading 133): the part of the change along the skin's
//! normal that differs from its neighbours' mean change. Its mean square over the lips and the skin round them counts `CRUMPLE_W`.
//!
//! Each round finds the closest points again and solves the free sliders by least squares, held in their ranges and pulled toward 0 by
//! `RIDGE` (mm² per unit squared). The surface counts its mean squared gap, the targets `LM_W` times theirs.
//!
//! Usage: `mouth_solve <served folder> <set> <out set dir>`, env `FREE` (comma list of slider id prefixes to solve, `mh_mouth:` by
//! default), `TRACED`, `HEADS`, `LM_W` (1.0), `RIDGE` (0.05), `ITER` (8), `BASES` (the out set's bases, the set's own by default). It writes the out
//! set's `values.json`, each head's `<head>.bin` and `report.json`, and prints each head's numbers before and after.

#[path = "../lowlip_common/mod.rs"]
#[allow(dead_code)]
mod common;

use common::{Frame, V3};
use head_readings::viewer2::{Kit, raw, served, slider_words};
use nalgebra::{DMatrix, DVector};
use serde_json::{Value, json};
use std::path::PathBuf;

const VC: usize = common::VC;
/// How far a KOTOR point may be from our vertex to count as its match, in mm, and the least cosine between the two normals.
const MATCH_MM: f64 = 5.0;
const FACING: f64 = 0.5;
/// The spacing of the points sampled on KOTOR's triangles, in mm.
const SAMPLE_MM: f64 = 0.6;

fn env(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(default)
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn unit(a: V3) -> V3 {
    let n = dot(a, a).sqrt().max(1e-12);
    [a[0] / n, a[1] / n, a[2] / n]
}

/// A normal turned to face out of the head: away from a point 40 mm behind the face at the same height.
fn outward(n: V3, p: V3) -> V3 {
    if dot(n, sub(p, [0.0, p[1], -40.0])) < 0.0 { [-n[0], -n[1], -n[2]] } else { n }
}

/// A curve of 43 anchors as weighted vertices.
type Curve = Vec<Vec<(usize, f64)>>;

fn curve(name: &str) -> Curve {
    common::anchors(name).into_iter().map(|row| row.into_iter().enumerate().filter(|(_, w)| *w != 0.0).collect()).collect()
}

fn mean_curve(a: &Curve, b: &Curve) -> Curve {
    a.iter().zip(b).map(|(u, l)| u.iter().map(|&(v, w)| (v, 0.5 * w)).chain(l.iter().map(|&(v, w)| (v, 0.5 * w))).collect()).collect()
}

fn at(c: &[(usize, f64)], p: &[V3]) -> V3 {
    let mut o = [0.0; 3];
    for &(v, w) in c {
        for k in 0..3 {
            o[k] += w * p[v][k];
        }
    }
    o
}

/// KOTOR's lips of one head: per side (0 for x >= 0), its columns (x, line, upper border, lower border) and its half width.
struct KLips {
    cols: [Vec<(f64, Option<f64>, Option<f64>, Option<f64>)>; 2],
    halves: [f64; 2],
    nose: f64,
    fold: f64,
    /// KOTOR's painted borders traced by eye (upper, lower), as (x, height) from corner to corner, when `TRACED` has the head. They
    /// replace the file's borders and its corners.
    traced: Option<[Vec<[f64; 2]>; 2]>,
}

impl KLips {
    fn of(v: &Value) -> Option<KLips> {
        let side = |s: usize| -> Vec<(f64, Option<f64>, Option<f64>, Option<f64>)> {
            v["columns"][s]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|c| (c["x"].as_f64().unwrap_or(f64::NAN), c["line"][1].as_f64(), c["border_up"].as_f64(), c["border_down"].as_f64()))
                        .collect()
                })
                .unwrap_or_default()
        };
        Some(KLips {
            cols: [side(0), side(1)],
            halves: [v["halves"][0].as_f64()?, v["halves"][1].as_f64()?],
            nose: v["nose"][1].as_f64()?,
            fold: v["fold"][1].as_f64()?,
            traced: None,
        })
    }

    /// The traced outline of `t` replaces the borders and sets the half widths from its corners.
    fn with_traced(mut self, t: &Value) -> KLips {
        let curve = |key: &str| -> Vec<[f64; 2]> { t[key].as_array().into_iter().flatten().filter_map(|p| Some([p[0].as_f64()?, p[1].as_f64()?])).collect() };
        let (up, lo) = (curve("upper"), curve("lower"));
        if up.len() > 4 && lo.len() > 4 {
            self.halves = [up.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max), -up.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min)];
            self.traced = Some([up, lo]);
        }
        self
    }

    /// The value of column field `f` at `x`, interpolated between the two nearest columns that have it.
    fn get(&self, x: f64, f: usize) -> Option<f64> {
        if f > 0
            && let Some(t) = &self.traced
        {
            let c = &t[f - 1];
            return c.windows(2).find(|w| w[0][0] <= x && x <= w[1][0]).map(|w| {
                let s = if w[1][0] > w[0][0] { (x - w[0][0]) / (w[1][0] - w[0][0]) } else { 0.0 };
                w[0][1] + s * (w[1][1] - w[0][1])
            });
        }
        let cols = &self.cols[if x >= 0.0 { 0 } else { 1 }];
        let ax = x.abs();
        let val = |c: &(f64, Option<f64>, Option<f64>, Option<f64>)| match f {
            0 => c.1,
            1 => c.2,
            _ => c.3,
        };
        let mut lo: Option<(f64, f64)> = None;
        let mut hi: Option<(f64, f64)> = None;
        for c in cols {
            let Some(y) = val(c) else { continue };
            if c.0 <= ax && lo.is_none_or(|l| c.0 > l.0) {
                lo = Some((c.0, y));
            }
            if c.0 >= ax && hi.is_none_or(|h| c.0 < h.0) {
                hi = Some((c.0, y));
            }
        }
        match (lo, hi) {
            (Some(l), Some(h)) if h.0 - l.0 > 1e-9 => Some(l.1 + (h.1 - l.1) * (ax - l.0) / (h.0 - l.0)),
            (Some(l), Some(_)) => Some(l.1),
            _ => None,
        }
    }
}

/// Points sampled over KOTOR's triangles in a box, with their outward normals.
fn kotor_points(v: &[V3], f: &[[u32; 3]], lo: V3, hi: V3) -> Vec<(V3, V3)> {
    let mut out = Vec::new();
    for t in f {
        let p = t.map(|i| v[i as usize]);
        let inside = |q: V3| (0..3).all(|k| q[k] >= lo[k] && q[k] <= hi[k]);
        if !p.iter().any(|q| inside(*q)) {
            continue;
        }
        let n = unit(cross(sub(p[1], p[0]), sub(p[2], p[0])));
        let edge = [sub(p[1], p[0]), sub(p[2], p[1]), sub(p[0], p[2])].iter().map(|e| dot(*e, *e).sqrt()).fold(0.0, f64::max);
        let m = (edge / SAMPLE_MM).ceil().max(1.0) as usize;
        for i in 0..=m {
            for j in 0..=(m - i) {
                let (a, b) = (i as f64 / m as f64, j as f64 / m as f64);
                let c = 1.0 - a - b;
                let q = [0, 1, 2].map(|k| c * p[0][k] + a * p[1][k] + b * p[2][k]);
                if inside(q) {
                    out.push((q, outward(n, q)));
                }
            }
        }
    }
    out
}

fn vertex_normals(p: &[V3], tris: &[[u32; 3]]) -> Vec<V3> {
    let mut n = vec![[0.0; 3]; p.len()];
    for t in tris {
        let [a, b, c] = t.map(|i| p[i as usize]);
        let f = cross(sub(b, a), sub(c, a));
        for &i in t {
            for k in 0..3 {
                n[i as usize][k] += f[k];
            }
        }
    }
    n.iter().zip(p).map(|(m, q)| outward(unit(*m), *q)).collect()
}

/// One head's numbers: the line's height off KOTOR's in the middle, the borders' mean miss, each corner's miss in width (positive: our
/// mouth wider), and the root mean square of the matched gap.
fn numbers(p: &[V3], k: &KLips, line: &Curve, upper: &Curve, lower: &Curve, gap: f64) -> Value {
    let pts = |c: &Curve| c.iter().map(|a| at(a, p)).collect::<Vec<V3>>();
    let (l, u, d) = (pts(line), pts(upper), pts(lower));
    let middle = |c: &[V3]| {
        let mut best = c[0];
        for q in c {
            if q[0].abs() < best[0].abs() {
                best = *q;
            }
        }
        best
    };
    let miss = |c: &[V3], f: usize| {
        let m: Vec<f64> = c.iter().filter_map(|q| k.get(q[0], f).map(|y| q[1] - y)).collect();
        if m.is_empty() { f64::NAN } else { m.iter().sum::<f64>() / m.len() as f64 }
    };
    let (a, b) = (l[0], l[l.len() - 1]);
    let (left, right) = if a[0] >= b[0] { (a, b) } else { (b, a) };
    json!({
        "line_high_by": middle(&l)[1] - k.get(0.0, 0).unwrap_or(f64::NAN),
        "upper_border_high_by": miss(&u, 1),
        "lower_border_high_by": miss(&d, 2),
        "corner_wider_by": [left[0] - k.halves[0], -right[0] - k.halves[1]],
        "gap_rms": gap,
    })
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.len() < 3 {
        eprintln!("usage: mouth_solve <served folder> <set> <out set dir>");
        std::process::exit(2);
    }
    let (root, set, out) = (PathBuf::from(&a[0]), a[1].as_str(), PathBuf::from(&a[2]));
    let free: Vec<String> = std::env::var("FREE").unwrap_or("mh_mouth:".into()).split(',').map(str::to_string).collect();
    let (lm_w, ridge, iters, borders, crumple_w) =
        (env("LM_W", 1.0), env("RIDGE", 0.05), env("ITER", 8.0) as usize, env("BORDERS", 1.0), env("CRUMPLE_W", 0.0));
    let corners = env("CORNERS", 1.0);
    let skip_mm = env("CORNER_SKIP_MM", 0.0);
    let kit = Kit::load(&root, Some(set));
    let js = std::fs::read_to_string(served(&root, "sliders.js")).expect("sliders.js");
    let words = slider_words(&root, &js, &kit.bases).expect("slider words");
    let cols: Vec<usize> = (0..kit.sliders.len()).filter(|&k| free.iter().any(|f| kit.sliders[k].id.starts_with(f.as_str()))).collect();
    eprintln!("{} free sliders: {}", cols.len(), cols.iter().map(|&k| kit.sliders[k].id.as_str()).collect::<Vec<_>>().join(", "));
    let frame = Frame::load();
    let kotor_lips = common::json_tolerant(&common::data().join("makehuman_test/mouth/mouth13/values/lips_kotor_m13.json"));
    let traced = std::env::var("TRACED").ok().map(|p| common::json_tolerant(std::path::Path::new(&p)));
    let (ou, ol) = (curve("OPENING_UPPER"), curve("OPENING_LOWER"));
    let line = mean_curve(&ou, &ol);
    let (upper, lower) = (curve("UPPER"), curve("LOWER"));
    let skin = head_readings::io::u8s(&common::input().join("skin.bin"));
    let tris: Vec<[u32; 3]> = common::skin_triangles();
    let mut nb: Vec<Vec<usize>> = vec![Vec::new(); VC];
    for t in &tris {
        for a in 0..3 {
            let (u, v) = (t[a] as usize, t[(a + 1) % 3] as usize);
            if !nb[u].contains(&v) {
                nb[u].push(v);
            }
            if !nb[v].contains(&u) {
                nb[v].push(u);
            }
        }
    }
    let shared: Vec<V3> = head_readings::io::f64s(&common::input().join("base.bin")).as_chunks::<3>().0.iter().map(|c| frame.local(*c)).collect();
    // a free slider's vertices; only they can move, so only they are matched
    let mut moved = vec![false; VC];
    for &k in &cols {
        for &(j, _) in kit.sliders[k].up.iter().chain(kit.sliders[k].dn.iter().flatten()) {
            moved[j / 3] = true;
        }
    }
    let names: Vec<String> = match std::env::var("HEADS") {
        Ok(s) if !s.is_empty() => s.split(',').map(str::to_string).collect(),
        _ => kit.names(),
    };
    // a movement in the head frame: the frame's turn and scale, no origin
    let local_move = |m: &[(usize, f64)]| -> Vec<(usize, V3)> {
        let mut by: std::collections::BTreeMap<usize, V3> = std::collections::BTreeMap::new();
        for &(j, x) in m {
            by.entry(j / 3).or_insert([0.0; 3])[j % 3] += x;
        }
        by.into_iter().map(|(v, d)| (v, frame.axes.map(|ax| dot(d, ax) * frame.scale))).collect()
    };
    let ups: Vec<Vec<(usize, V3)>> = cols.iter().map(|&k| local_move(&kit.sliders[k].up)).collect();
    let dns: Vec<Option<Vec<(usize, V3)>>> = cols.iter().map(|&k| kit.sliders[k].dn.as_ref().map(|d| local_move(d))).collect();

    let results = common::par_map(&names, |name| {
        let Some(mut k) = KLips::of(&kotor_lips[name.as_str()]) else {
            return (name.clone(), None, json!({ "skipped": "no KOTOR lips" }));
        };
        if let Some(t) = traced.as_ref().and_then(|t| t.get(name.as_str())) {
            k = k.with_traced(t);
        } else if traced.is_some() {
            return (name.clone(), None, json!({ "skipped": "no traced KOTOR lips" }));
        }
        let start = match kit.values["sex"][name.as_str()].as_str() {
            Some("m") => &kit.starts[0],
            _ => &kit.starts[1],
        };
        let mut vals = kit.solved(name);
        let before = vals.clone();
        let (kv, kf) = common::kotor_mesh(&frame, name);
        let half = k.halves[0].max(k.halves[1]);
        let lo = [-(half + 15.0), k.fold - 8.0, -60.0];
        let hi = [half + 15.0, k.nose + 3.0, 200.0];
        let kp = kotor_points(&kv, &kf, lo, hi);
        let build = |vals: &[f64]| -> Vec<V3> {
            raw(start, &kit.sliders, vals).as_chunks::<3>().0.iter().map(|c| frame.local(*c)).collect()
        };
        let gap_rms = |p: &[V3]| -> (f64, Vec<(usize, V3, f64)>) {
            let n = vertex_normals(p, &tris);
            let mut rows = Vec::new();
            let mut ss = 0.0;
            let ends = [at(&line[0], p), at(&line[line.len() - 1], p)];
            for v in 0..VC {
                if !moved[v] || skin[v] == 0 || (0..3).any(|c| p[v][c] < lo[c] || p[v][c] > hi[c]) {
                    continue;
                }
                if ends.iter().any(|e| dot(sub(p[v], *e), sub(p[v], *e)) < skip_mm * skip_mm) {
                    continue;
                }
                let mut best: Option<(f64, usize)> = None;
                for (i, (q, _)) in kp.iter().enumerate() {
                    let d = sub(p[v], *q);
                    let dd = dot(d, d);
                    if dd < MATCH_MM * MATCH_MM && best.is_none_or(|b| dd < b.0) {
                        best = Some((dd, i));
                    }
                }
                let Some((_, i)) = best else { continue };
                let (q, kn) = kp[i];
                if dot(kn, n[v]) < FACING {
                    continue;
                }
                let r = dot(kn, sub(p[v], q));
                ss += r * r;
                rows.push((v, kn, r));
            }
            ((ss / rows.len().max(1) as f64).sqrt(), rows)
        };
        let p0 = build(&vals);
        let (g0, _) = gap_rms(&p0);
        let first = numbers(&p0, &k, &line, &upper, &lower, g0);
        for _ in 0..iters {
            let p = build(&vals);
            let (_, rows) = gap_rms(&p);
            let n = cols.len();
            // each free slider's change per unit on the side its value now sits on: a slider with its own -1 movement moves by minus
            // that movement per unit below 0
            let mv: Vec<std::collections::HashMap<usize, V3>> = (0..n)
                .map(|i| match (&dns[i], vals[cols[i]] < 0.0) {
                    (Some(dn), true) => dn.iter().map(|(v, d)| (*v, d.map(|x| -x))).collect(),
                    _ => ups[i].iter().cloned().collect(),
                })
                .collect();
            let mut ata = DMatrix::<f64>::zeros(n, n);
            let mut atb = DVector::<f64>::zeros(n);
            let mut add = |row: &[f64], r: f64, w: f64| {
                for i in 0..n {
                    atb[i] -= w * row[i] * r;
                    for j in 0..n {
                        ata[(i, j)] += w * row[i] * row[j];
                    }
                }
            };
            let ws = 1.0 / rows.len().max(1) as f64;
            for (v, kn, r) in &rows {
                let row: Vec<f64> = (0..n).map(|i| mv[i].get(v).map_or(0.0, |d| dot(*d, *kn))).collect();
                add(&row, *r, ws);
            }
            // the lips' targets, each a height (or a width for the corners) and its row
            let mut targets: Vec<(Vec<f64>, f64)> = Vec::new();
            let lift = |c: &[(usize, f64)], axis: usize| -> Vec<f64> {
                (0..n).map(|i| c.iter().map(|&(v, w)| w * mv[i].get(&v).map_or(0.0, |d| d[axis])).sum()).collect()
            };
            for (cv, f, w) in [(&line, 0usize, 1.0), (&upper, 1, borders), (&lower, 2, borders)] {
                if w == 0.0 {
                    continue;
                }
                for c in cv.iter() {
                    let q = at(c, &p);
                    if let Some(y) = k.get(q[0], f) {
                        targets.push((lift(c, 1).iter().map(|x| w.sqrt() * x).collect(), w.sqrt() * (q[1] - y)));
                    }
                }
            }
            for end in if corners > 0.0 { vec![0, line.len() - 1] } else { Vec::new() } {
                let q = at(&line[end], &p);
                let (s, sign) = if q[0] >= 0.0 { (0, 1.0) } else { (1, -1.0) };
                let row: Vec<f64> = lift(&line[end], 0).iter().map(|x| sign * x).collect();
                targets.push((row.iter().map(|x| corners.sqrt() * x).collect(), corners.sqrt() * (sign * q[0] - k.halves[s])));
            }
            let wl = lm_w / targets.len().max(1) as f64;
            for (row, r) in &targets {
                add(row, *r, wl);
            }
            // the crumple of the change from the shared base over the lips and the skin within 5 mm of KOTOR's painted borders
            if crumple_w > 0.0 {
                let top = k.get(0.0, 1).unwrap_or(k.nose) + 5.0;
                let bottom = k.get(0.0, 2).unwrap_or(k.fold) - 5.0;
                let nrm = vertex_normals(&p, &tris);
                let mut zone: Vec<(Vec<f64>, f64)> = Vec::new();
                for v in 0..VC {
                    if !moved[v] || skin[v] == 0 || nb[v].is_empty() || nrm[v][2] < 0.3 || p[v][1] > top || p[v][1] < bottom || p[v][0].abs() > half + 5.0 {
                        continue;
                    }
                    let inv = 1.0 / nb[v].len() as f64;
                    let mut c0 = dot(nrm[v], sub(p[v], shared[v]));
                    for &u in &nb[v] {
                        c0 -= inv * dot(nrm[v], sub(p[u], shared[u]));
                    }
                    let row: Vec<f64> = (0..n)
                        .map(|i| {
                            let own = mv[i].get(&v).map_or(0.0, |d| dot(nrm[v], *d));
                            own - nb[v].iter().map(|u| inv * mv[i].get(u).map_or(0.0, |d| dot(nrm[v], *d))).sum::<f64>()
                        })
                        .collect();
                    zone.push((row, c0));
                }
                let wc = crumple_w / zone.len().max(1) as f64;
                for (row, c0) in &zone {
                    add(row, *c0, wc);
                }
            }
            // ridge toward 0, held in each range by fixing the sliders that leave it and solving again
            let mut fixed = vec![false; n];
            let mut d = DVector::<f64>::zeros(n);
            for _ in 0..n {
                let mut m = ata.clone();
                let mut b = atb.clone();
                for i in 0..n {
                    m[(i, i)] += ridge;
                    b[i] -= ridge * vals[cols[i]];
                    if fixed[i] {
                        for j in 0..n {
                            m[(i, j)] = 0.0;
                            m[(j, i)] = 0.0;
                        }
                        m[(i, i)] = 1.0;
                        b[i] = d[i];
                    }
                }
                d = m.lu().solve(&b).expect("solve");
                let mut again = false;
                for i in 0..n {
                    let w = &words[cols[i]];
                    let x = vals[cols[i]] + d[i];
                    if !fixed[i] && (x < w.low || x > w.high) {
                        fixed[i] = true;
                        d[i] = x.clamp(w.low, w.high) - vals[cols[i]];
                        again = true;
                    }
                }
                if !again {
                    break;
                }
            }
            for i in 0..n {
                vals[cols[i]] += d[i];
            }
        }
        let p1 = build(&vals);
        let (g1, _) = gap_rms(&p1);
        let last = numbers(&p1, &k, &line, &upper, &lower, g1);
        let moves: serde_json::Map<String, Value> =
            cols.iter().map(|&c| (kit.sliders[c].id.clone(), json!([before[c], vals[c]]))).collect();
        (name.clone(), Some(vals), json!({ "before": first, "after": last, "values": moves }))
    });

    std::fs::create_dir_all(&out).unwrap();
    let mut values = kit.values.clone();
    if let Ok(b) = std::env::var("BASES") {
        values["start"] = json!(b);
    }
    let mut report = serde_json::Map::new();
    println!("{:<22} {:>14} {:>14} {:>14} {:>18} {:>11}", "head", "line high", "upper border", "lower border", "corners wider", "gap rms");
    let f = |v: &Value, k: &str| v[k].as_f64().unwrap_or(f64::NAN);
    for (name, vals, rep) in results {
        if let Some(vals) = vals {
            let obj = values["values"][name.as_str()].as_object_mut().expect("values");
            for &c in &cols {
                obj.insert(kit.sliders[c].id.clone(), json!(vals[c]));
            }
            let (b, e) = (&rep["before"], &rep["after"]);
            let w = |v: &Value, i: usize| v["corner_wider_by"][i].as_f64().unwrap_or(f64::NAN);
            println!(
                "{name:<22} {:>6.1} > {:>5.1} {:>6.1} > {:>5.1} {:>6.1} > {:>5.1} {:>4.1},{:>4.1} > {:>4.1},{:>4.1} {:>4.2} > {:>4.2}",
                f(b, "line_high_by"), f(e, "line_high_by"), f(b, "upper_border_high_by"), f(e, "upper_border_high_by"),
                f(b, "lower_border_high_by"), f(e, "lower_border_high_by"), w(b, 0), w(b, 1), w(e, 0), w(e, 1), f(b, "gap_rms"), f(e, "gap_rms")
            );
        } else {
            println!("{name:<22} skipped");
        }
        report.insert(name, rep);
    }
    std::fs::write(out.join("values.json"), serde_json::to_string(&values).unwrap()).unwrap();
    std::fs::write(out.join("report.json"), serde_json::to_string_pretty(&Value::Object(report)).unwrap()).unwrap();
    // the heads as the solve wrote them, for load_check and the readings
    let bases = values["start"].as_str().unwrap_or(&kit.bases).to_string();
    let starts = [
        head_readings::viewer2::f32s(&std::fs::read(served(&root, &format!("/sets/{bases}/start_m.bin"))).unwrap()),
        head_readings::viewer2::f32s(&std::fs::read(served(&root, &format!("/sets/{bases}/start_f.bin"))).unwrap()),
    ];
    let sliders = head_readings::viewer2::sliders(&root, &js, &bases, VC).expect("sliders");
    let at: std::collections::HashMap<&str, usize> = sliders.iter().enumerate().map(|(k, s)| (s.id.as_str(), k)).collect();
    for name in kit.names() {
        let mut v = vec![0.0; sliders.len()];
        for (key, x) in values["values"][name.as_str()].as_object().unwrap() {
            v[at[key.as_str()]] = x.as_f64().unwrap();
        }
        let s = if values["sex"][name.as_str()].as_str() == Some("m") { &starts[0] } else { &starts[1] };
        let bytes: Vec<u8> = raw(s, &sliders, &v).iter().flat_map(|x| (*x as f32).to_le_bytes()).collect();
        std::fs::write(out.join(format!("{name}.bin")), bytes).unwrap();
    }
    for extra in ["gaze.json"] {
        let from = served(&root, &format!("/sets/{set}/{extra}"));
        if from.exists() {
            std::fs::copy(from, out.join(extra)).unwrap();
        }
    }
}
