//! The slider "Lip definition", taken from KOTOR's own lips. KOTOR's mouths are sculpted with a crisp ridge along the upper lip's
//! border, a wedge-shaped upper lip in profile, corners set back into a small pocket and a lower lip tucked under the upper one. Ours
//! are soft round rolls. The slider moves our skin forward or back by the median difference between KOTOR's mouths and ours, read on
//! all heads in the mouth's own frame.
//!
//! The mouth's frame: `u` runs across the mouth, 0 in the middle and 1 at each corner (each side by its own half width), and `s` is the
//! height above the line between the lips at that place, counted in lip heights: 1 at the upper lip's painted border and -1 at the lower
//! lip's, so every head's borders line up and the median keeps their crisp edge. KOTOR's borders are its painted ones, ours the lip
//! paint's border curves, so the slider puts our 3D lip edge where our paint border is. KOTOR's line and corners come from the scorecard's file of KOTOR's lips,
//! ours from the lip paint's opening curves. On each head, both meshes are read as front depth maps (the front-most skin at each `u` and
//! `s`, in the head frame), and the difference is taken less its median over a ring round the mouth, so a head that stands further
//! forward as a whole adds nothing. The slider's move at 1 is the median of those differences over the heads, faded to 0 from the
//! window's inner edge to its outer edge, along the head frame's forward axis, on the shared base's front-facing skin.
//!
//! Usage: `lip_definition <served folder> <set> <out json>`, env `HEADS`, `ABSOLUTE` (no offset per head), `BLUR_U`, `BLUR_S` and
//! `MOVE_ROUNDS`. It writes one slider in the slider files' format, and
//! `<out json>.png`-free numbers: the map's largest moves are printed.

#[path = "../lowlip_common/mod.rs"]
#[allow(dead_code)]
mod common;

use common::{Frame, V3};
use head_readings::viewer2::Kit;
use serde_json::{Value, json};
use std::path::PathBuf;

const VC: usize = common::VC;
/// The map's cells: `u` every 0.02 from -U to U, `s` every 0.025 lip heights from S_LO to S_HI.
const U: f64 = 1.6;
const DU: f64 = 0.02;
const S_LO: f64 = -2.4;
const S_HI: f64 = 2.4;
const DS: f64 = 0.025;
/// The window: full inside |u| < 1.15 and |s| < 1.5 lip heights, nothing past |u| = 1.5 and |s| = 2.2.
const WIN_U: [f64; 2] = [1.15, 1.5];
const WIN_S_LO: [f64; 2] = [-1.5, -2.2];
const WIN_S_HI: [f64; 2] = [1.5, 2.2];
/// The band round the line between the lips that is not read, in lip heights each side.
const SLIT_MM: f64 = 0.12;
/// The least lip height used to scale `s`, in mm, since both borders meet the line at the corners.
const MIN_LIP_MM: f64 = 3.0;
/// The running mean along x that takes the zigzag out of our curves, in mm.
const CURVE_MM: f64 = 4.0;
/// The map's blur, in cells of u and of s, and the rounds of averaging each vertex's move with its neighbours'.
const BLUR: [usize; 2] = [4, 3];
const MOVE_ROUNDS: usize = 3;

fn env_usize(name: &str, default: usize) -> usize {
    std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(default)
}

fn nu() -> usize {
    (2.0 * U / DU).round() as usize + 1
}

fn ns() -> usize {
    ((S_HI - S_LO) / DS).round() as usize + 1
}

/// The front-most z of the triangles over the point (x, y), or NaN.
fn depth(v: &[V3], f: &[[u32; 3]], x: f64, y: f64) -> f64 {
    let mut best = f64::NAN;
    for t in f {
        let [a, b, c] = t.map(|i| v[i as usize]);
        let d = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if d.abs() < 1e-12 {
            continue;
        }
        let l1 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / d;
        let l2 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / d;
        let l3 = 1.0 - l1 - l2;
        if l1 < -1e-9 || l2 < -1e-9 || l3 < -1e-9 {
            continue;
        }
        let z = l1 * a[2] + l2 * b[2] + l3 * c[2];
        if best.is_nan() || z > best {
            best = z;
        }
    }
    best
}

/// A mouth: its line's height at x (interpolated, held flat past the ends) and its half widths (x >= 0 first).
struct Mouth {
    line: Vec<(f64, f64)>,
    up: Vec<(f64, f64)>,
    low: Vec<(f64, f64)>,
    halves: [f64; 2],
}

fn interp(l: &[(f64, f64)], x: f64) -> f64 {
    if x <= l[0].0 {
        return l[0].1;
    }
    for w in l.windows(2) {
        if x <= w[1].0 {
            let t = (x - w[0].0) / (w[1].0 - w[0].0).max(1e-9);
            return w[0].1 + t * (w[1].1 - w[0].1);
        }
    }
    l[l.len() - 1].1
}

fn sorted(mut l: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    l.sort_by(|a, b| a.0.total_cmp(&b.0));
    l.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-9);
    l
}

/// A curve of heights against x smoothed by a running mean over CURVE_MM, so a border drawn through the mesh's triangles loses its
/// zigzag.
fn smooth_curve(l: &[(f64, f64)]) -> Vec<(f64, f64)> {
    l.iter()
        .map(|&(x, _)| {
            let near: Vec<f64> = l.iter().filter(|q| (q.0 - x).abs() <= CURVE_MM / 2.0).map(|q| q.1).collect();
            (x, near.iter().sum::<f64>() / near.len() as f64)
        })
        .collect()
}

impl Mouth {
    /// The height in the head frame at x of the point `s` lip heights above the line.
    fn y_of(&self, x: f64, s: f64) -> f64 {
        let h = if s >= 0.0 { interp(&self.up, x) } else { interp(&self.low, x) };
        self.height(x) + s * h.max(MIN_LIP_MM)
    }

    /// The lip heights above the line of the point (x, y).
    fn s_of(&self, x: f64, y: f64) -> f64 {
        let d = y - self.height(x);
        let h = if d >= 0.0 { interp(&self.up, x) } else { interp(&self.low, x) };
        d / h.max(MIN_LIP_MM)
    }

    fn height(&self, x: f64) -> f64 {
        let l = &self.line;
        if x <= l[0].0 {
            return l[0].1;
        }
        for w in l.windows(2) {
            if x <= w[1].0 {
                let t = (x - w[0].0) / (w[1].0 - w[0].0).max(1e-9);
                return w[0].1 + t * (w[1].1 - w[0].1);
            }
        }
        l[l.len() - 1].1
    }

    fn x_of(&self, u: f64) -> f64 {
        if u >= 0.0 { u * self.halves[0] } else { u * self.halves[1] }
    }
}

fn kotor_mouth(v: &Value) -> Option<Mouth> {
    let (mut line, mut up, mut low) = (Vec::new(), Vec::new(), Vec::new());
    for (side, sign) in [(0usize, 1.0), (1, -1.0)] {
        for c in v["columns"][side].as_array()? {
            let (Some(x), Some(y)) = (c["x"].as_f64(), c["line"][1].as_f64()) else { continue };
            line.push((sign * x, y));
            if let Some(b) = c["border_up"].as_f64() {
                up.push((sign * x, b - y));
            }
            if let Some(b) = c["border_down"].as_f64() {
                low.push((sign * x, y - b));
            }
        }
    }
    if up.len() < 4 || low.len() < 4 {
        return None;
    }
    Some(Mouth { line: sorted(line), up: sorted(up), low: sorted(low), halves: [v["halves"][0].as_f64()?, v["halves"][1].as_f64()?] })
}

fn curve_points(name: &str, p: &[V3]) -> Vec<V3> {
    common::anchors(name)
        .iter()
        .map(|row| {
            let mut o = [0.0; 3];
            for (v, w) in row.iter().enumerate() {
                if *w != 0.0 {
                    for k in 0..3 {
                        o[k] += w * p[v][k];
                    }
                }
            }
            o
        })
        .collect()
}

fn our_mouth(opening: &common::Opening, p: &[V3]) -> Mouth {
    let line = sorted(opening.points(p).iter().map(|q| (q[0], q[1])).collect());
    let (lo, hi) = (line[0].0, line[line.len() - 1].0);
    let m = Mouth { line: line.clone(), up: vec![(0.0, 1.0)], low: vec![(0.0, 1.0)], halves: [hi, -lo] };
    let up = smooth_curve(&sorted(curve_points("UPPER", p).iter().map(|q| (q[0], q[1] - m.height(q[0]))).collect()));
    let low = smooth_curve(&sorted(curve_points("LOWER", p).iter().map(|q| (q[0], m.height(q[0]) - q[1])).collect()));
    Mouth { line: smooth_curve(&line), up, low, halves: [hi, -lo] }
}

fn map(v: &[V3], f: &[[u32; 3]], m: &Mouth) -> Vec<f64> {
    // only the triangles near the mouth, to keep the search short
    let x0 = m.x_of(-U) - 2.0;
    let x1 = m.x_of(U) + 2.0;
    let ymid = m.height(0.0);
    let near: Vec<[u32; 3]> = f
        .iter()
        .filter(|t| t.iter().any(|&i| {
            let q = v[i as usize];
            q[0] > x0 && q[0] < x1 && q[1] > ymid - 40.0 && q[1] < ymid + 40.0
        }))
        .cloned()
        .collect();
    let mut out = vec![f64::NAN; nu() * ns()];
    for i in 0..nu() {
        let u = -U + i as f64 * DU;
        let x = m.x_of(u);
        for j in 0..ns() {
            out[i * ns() + j] = depth(v, &near, x, m.y_of(x, S_LO + j as f64 * DS));
        }
    }
    out
}

fn ramp(x: f64, full: f64, none: f64) -> f64 {
    let t = ((x - none) / (full - none)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn window(u: f64, s: f64) -> f64 {
    let wu = ramp(u.abs(), WIN_U[0], WIN_U[1]);
    let ws = if s < 0.0 { ramp(-s, -WIN_S_LO[0], -WIN_S_LO[1]) } else { ramp(s, WIN_S_HI[0], WIN_S_HI[1]) };
    wu * ws
}

fn median(mut x: Vec<f64>) -> f64 {
    x.retain(|v| v.is_finite());
    if x.is_empty() {
        return f64::NAN;
    }
    x.sort_by(f64::total_cmp);
    let n = x.len();
    if n % 2 == 1 { x[n / 2] } else { 0.5 * (x[n / 2 - 1] + x[n / 2]) }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.len() < 3 {
        eprintln!("usage: lip_definition <served folder> <set> <out json>");
        std::process::exit(2);
    }
    let (root, set, out) = (PathBuf::from(&a[0]), a[1].as_str(), PathBuf::from(&a[2]));
    let kit = Kit::load(&root, Some(set));
    let frame = Frame::load();
    let opening = common::Opening::load();
    let kotor = common::json_tolerant(&common::data().join("makehuman_test/mouth/mouth13/values/lips_kotor_m13.json"));
    let tris = common::skin_triangles();
    let names: Vec<String> = match std::env::var("HEADS") {
        Ok(s) if !s.is_empty() => s.split(',').map(str::to_string).collect(),
        _ => kit.names(),
    };
    let diffs: Vec<Option<Vec<f64>>> = common::par_map(&names, |name| {
        let km = kotor_mouth(&kotor[name.as_str()])?;
        let (kv, kf) = common::kotor_mesh(&frame, name);
        let ours: Vec<V3> = kit.raw(name).as_chunks::<3>().0.iter().map(|c| frame.local(*c)).collect();
        let om = our_mouth(&opening, &ours);
        let (dk, d_o) = (map(&kv, &kf, &km), map(&ours, &tris, &om));
        let mut d: Vec<f64> = dk.iter().zip(&d_o).map(|(k, o)| k - o).collect();
        // the ring round the mouth, where the window is 0, sets the head's own offset
        let mut ring = Vec::new();
        for i in 0..nu() {
            for j in 0..ns() {
                let (u, s) = (-U + i as f64 * DU, S_LO + j as f64 * DS);
                if window(u, s) == 0.0 && u.abs() < U - 0.05 {
                    ring.push(d[i * ns() + j]);
                }
            }
        }
        let off = if std::env::var("ABSOLUTE").is_ok() { 0.0 } else { median(ring) };
        if !off.is_finite() {
            return None;
        }
        for x in &mut d {
            *x -= off;
        }
        Some(d)
    });
    let used: Vec<&Vec<f64>> = diffs.iter().flatten().collect();
    eprintln!("{} of {} heads read", used.len(), names.len());
    let mut dmap: Vec<f64> = (0..nu() * ns())
        .map(|c| {
            let (i, j) = (c / ns(), c % ns());
            let w = window(-U + i as f64 * DU, S_LO + j as f64 * DS);
            if w == 0.0 { 0.0 } else { w * median(used.iter().map(|d| d[c]).collect()) }
        })
        .collect();
    // at the slit one mesh or the other shows the mouth's inside, so the band within SLIT_MM of the line is filled from its two edges
    let (jlo, jhi) = (((-SLIT_MM - S_LO) / DS).floor() as usize, ((SLIT_MM - S_LO) / DS).ceil() as usize);
    for i in 0..nu() {
        let (a, b) = (dmap[i * ns() + jlo], dmap[i * ns() + jhi]);
        for j in jlo + 1..jhi {
            let t = (j - jlo) as f64 / (jhi - jlo) as f64;
            dmap[i * ns() + j] = (1.0 - t) * a + t * b;
        }
    }
    for x in &mut dmap {
        if !x.is_finite() {
            *x = 0.0;
        }
    }
    // a box blur along u, then along s, so the median's noise from head to head does not crumple the skin
    let blur = [env_usize("BLUR_U", BLUR[0]), env_usize("BLUR_S", BLUR[1])];
    for (axis, r) in blur.iter().enumerate() {
        let old = dmap.clone();
        for i in 0..nu() {
            for j in 0..ns() {
                let (mut sum, mut n) = (0.0, 0.0);
                for k in -(*r as i64)..=(*r as i64) {
                    let (ii, jj) = if axis == 0 { (i as i64 + k, j as i64) } else { (i as i64, j as i64 + k) };
                    if ii >= 0 && jj >= 0 && (ii as usize) < nu() && (jj as usize) < ns() {
                        sum += old[ii as usize * ns() + jj as usize];
                        n += 1.0;
                    }
                }
                dmap[i * ns() + j] = sum / n;
            }
        }
    }
    // print the middle column and the column at u = 0.8, top to bottom
    for (label, u) in [("middle", 0.0), ("u 0.8", 0.8), ("u 1.0", 1.0)] {
        let i = ((u + U) / DU).round() as usize;
        let col: Vec<String> = (0..ns()).rev().step_by(8).map(|j| format!("{:+.1}", dmap[i * ns() + j])).collect();
        eprintln!("{label} (s from {S_HI} down to {S_LO} every 0.2 lip heights): {}", col.join(" "));
    }
    // the move on the shared base: each sex's base reads its own mouth, and the slider takes the mean of the two moves
    let sample = |u: f64, s: f64| -> f64 {
        let fi = ((u + U) / DU).clamp(0.0, (nu() - 1) as f64);
        let fj = ((s - S_LO) / DS).clamp(0.0, (ns() - 1) as f64);
        let (i0, j0) = (fi.floor() as usize, fj.floor() as usize);
        let (i1, j1) = ((i0 + 1).min(nu() - 1), (j0 + 1).min(ns() - 1));
        let (ti, tj) = (fi - i0 as f64, fj - j0 as f64);
        let g = |i: usize, j: usize| dmap[i * ns() + j];
        (1.0 - ti) * ((1.0 - tj) * g(i0, j0) + tj * g(i0, j1)) + ti * ((1.0 - tj) * g(i1, j0) + tj * g(i1, j1))
    };
    let mut moves = vec![[0.0f64; 3]; VC];
    for start in &kit.starts {
        let p: Vec<V3> = start.as_chunks::<3>().0.iter().map(|c| frame.local([c[0] as f64, c[1] as f64, c[2] as f64])).collect();
        let m = our_mouth(&opening, &p);
        for v in 0..VC {
            let q = p[v];
            let u = if q[0] >= 0.0 { q[0] / m.halves[0] } else { q[0] / m.halves[1] };
            let s = m.s_of(q[0], q[1]);
            if u.abs() >= U || s <= S_LO || s >= S_HI {
                continue;
            }
            // only the front-most skin moves, not the inside of the lips or the mouth behind them
            let front = depth(&p, &tris, q[0], q[1]);
            if !front.is_finite() || q[2] < front - 1.5 {
                continue;
            }
            let dz = sample(u, s) / frame.scale / 2.0;
            for k in 0..3 {
                moves[v][k] += frame.axes[2][k] * dz;
            }
        }
    }
    let mut nb: Vec<Vec<usize>> = vec![Vec::new(); VC];
    for t in &tris {
        for a in 0..3 {
            let (u, v) = (t[a] as usize, t[(a + 1) % 3] as usize);
            if !nb[u].contains(&v) {
                nb[u].push(v);
                nb[v].push(u);
            }
        }
    }
    let moving: Vec<bool> = moves.iter().map(|m| m.iter().any(|x| x.abs() > 1e-9)).collect();
    for _ in 0..env_usize("MOVE_ROUNDS", MOVE_ROUNDS) {
        let old = moves.clone();
        for v in 0..VC {
            if !moving[v] || nb[v].is_empty() {
                continue;
            }
            for k in 0..3 {
                let mean = nb[v].iter().map(|&u| old[u][k]).sum::<f64>() / nb[v].len() as f64;
                moves[v][k] = 0.5 * old[v][k] + 0.5 * mean;
            }
        }
    }
    let (mut verts, mut mv) = (Vec::new(), Vec::new());
    for (v, m) in moves.iter().enumerate() {
        if m.iter().any(|x| x.abs() > 1e-7) {
            verts.push(v);
            mv.extend(m.iter().map(|x| (x * 1e7).round() / 1e7));
        }
    }
    let biggest = moves.iter().map(|m| (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt() * 1000.0).fold(0.0, f64::max);
    eprintln!("{} vertices move, the largest by {biggest:.2} mm", verts.len());
    let slider = json!({
        "kind": "shape",
        "zone": "mh_mouth",
        "group": "mouth",
        "name": "Lip definition",
        "unit": "",
        "low": -0.5,
        "high": 1.5,
        "hint": "How sharply the lips are sculpted, as KOTOR's are: a crisp ridge along the upper lip's border, a wedge-shaped upper lip seen from the side, corners set back into a small pocket and a lower lip tucked under the upper one. At 1 the lips take the median shape of KOTOR's heads, and at 0 they keep their soft round shape.",
        "vertices": verts,
        "moves": mv,
    });
    std::fs::write(&out, serde_json::to_string(&slider).unwrap()).unwrap();
}
