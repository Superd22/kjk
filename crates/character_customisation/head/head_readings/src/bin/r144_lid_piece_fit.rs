//! Reading 144, how the upper lid piece fits the opening. Since the lid piece is off in viewer 2, the reading draws it only with
//! `PIECE=1`; without it, the band, the flap and the hole read the skin and the eyeball alone. Viewer 2 draws a 3D upper lid piece (`head_eyes::piece`) over each opening,
//! and leaves out the skin faces it hides. When the piece does not fit the opening, a painted close-up shows a dark band between the
//! white and the skin, a black slit beside the white, or a flap of piece out past the opening.
//!
//! The reading draws each eye as viewer 2 draws it: the skin without the faces the piece hides, the lower lids' lining drawn back by
//! `LINING_BIAS` (`head_readings::lining`), the piece with its lash strip (the viewer's settings), and the eyeball (the pushed eyeball of
//! `head_eyes::ball` when the build has a folder of pushes). Each eye is a depth map with pixels of PX (0.05 mm), seen from the front and
//! from 35 degrees to the side of its temple, turned about the eyeball's centre. The visible white is the largest patch of pixels where the eyeball is
//! the front-most surface.
//!
//! A pixel is dark when its front-most surface is the lash strip, a part of the piece whose shade is under DARK_SHADE (the piece's
//! underside and the shadow under its edge), the back of a skin triangle (a hole into the head), or nothing at all. The band is every dark
//! pixel joined to the white through dark pixels, within REACH (3 mm) of the white. The band's thickness is its area over the white's
//! width, in mm, taken apart above and below the white's centre. A flap is piece or lash that is the front-most surface past either
//! end of the white, further than FLAP (1.5 mm) from it and within REACH, in mm². The piece above the white is the upper lid itself and
//! does not count. A hole is the back of skin or nothing within REACH of the white, in mm².
//!
//! An eye's values are its largest over the views. A head's values are its larger eye's.
//!
//! The pocket is how far up the eyeball the opening's upper edge runs behind the lid's rim (`pockets`). Where it is deep, the rim's
//! underside shows at three quarters, and the paint's lash line and liner, painted next to the edge, show on it as a dark band above the
//! white. The band is paint, so the depth maps above cannot see it; the pocket is its cause in the shape.
//!
//! A head is flagged when its pocket is deeper than MARK_POCKET (5.5 mm), its hole is larger than MARK_HOLE (3 mm²), or the skin near
//! the edge below the white (`edge_low`, where the paint draws the lower lash line) is thicker than MARK_EDGE_LOW (1.5 mm). That skin
//! shows as a black slit under the iris (Female A6 on t9y reads 2.01 mm). On e2q5s the pocket reaches 5.06 mm, the hole 1.68 mm² and
//! that skin 1.28 mm. The lower pocket is printed and flags only with MARK_POCKET_LOW (on e2q5s it reaches 6.61 mm, and Female A6's slit
//! is not a lower pocket). The band, flap, upper near-edge and wedge values are printed with `ALL=1` but do not flag.
//!
//! Usage: `r144_lid_piece_fit <label=set dir[:push dir]> ...`. A set dir holds `<head>.bin` and `values.json`, whose `start` names the
//! bases (the piece is rigged on their `base.bin`, as in the viewer), or env `SEXBASE` names the bases dir. Env `OUT` (json of the values and the flagged heads), the marks,
//! `HEADS` (a comma list), `PNG` (a folder: each eye's map in each view, white grey, skin light, piece blue, the band red where it is piece or lash and pink where it is a hole, flap yellow).

#[path = "mouth_a_common/mod.rs"]
#[allow(dead_code)]
mod common;

use common::*;
use head_eyes::ball;
use head_eyes::piece::{EyeEdge, LidRig, Settings, build};
use head_readings::io;
use std::path::{Path, PathBuf};

const PX: f64 = 0.05;
/// The sign of a piece triangle's winding, seen from the camera, when its front faces the camera.
const BACK_SIGN: f64 = 1.0;
const HALF: f64 = 20.0;
const NEAR: f64 = 28.0;
const VIEWS: [f64; 3] = [0.0, 35.0, -35.0];
const VIEW_NAMES: [&str; 3] = ["front", "three", "three"];

const NONE: u8 = 0;
const SKIN: u8 = 1;
const SKIN_BACK: u8 = 2;
const PIECE: u8 = 3;
const PIECE_DARK: u8 = 4;
const LASH: u8 = 5;
const UNDER: u8 = 6;
/// Skin within RINGS rings of the opening's edge, where the paint draws the lash line and the liner.
const NEAR_EDGE: u8 = 7;
/// The back of the piece: a piece that has folded over, which shows as a pale torn flap at the outer corner.
const PIECE_BACK: u8 = 8;

fn env_f64(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn len(a: P3) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

fn turn(q: P3, c: P3, yaw: f64) -> P3 {
    let (s, co) = yaw.to_radians().sin_cos();
    let d = sub(q, c);
    [co * d[0] + s * d[2], d[1], -s * d[0] + co * d[2]]
}

fn edges() -> (Vec<EyeEdge>, Vec<[u32; 3]>) {
    let lids = io::json(&data().join("lids/lid_edges.json"));
    let u = |v: &serde_json::Value| v.as_u64().unwrap() as u32;
    let edges = ["L", "R"]
        .iter()
        .map(|k| {
            let e = &lids["eyes"][*k];
            EyeEdge {
                edge: e["edge"].as_array().unwrap().iter().map(u).collect(),
                upper: e["lid"].as_array().unwrap().iter().map(|v| v.as_str() == Some("upper")).collect(),
                inner_corner: u(&e["inner_corner"]),
                outer_corner: u(&e["outer_corner"]),
                centre: e["eyeball_centre_vertices"].as_array().unwrap().iter().map(u).collect(),
                temple_plus_x: e["temple_is_plus_x"].as_bool().unwrap(),
            }
        })
        .collect();
    let tris = io::u32s(&data().join("sliders/web/triangles.bin")).as_chunks::<3>().0.to_vec();
    (edges, tris)
}

/// Each vertex's ring from the openings' edges (0 on an edge or its copies), counted over the triangles; u8::MAX past 20.
fn rings(tris: &[[u32; 3]]) -> Vec<u8> {
    let lids = io::json(&data().join("lids/lid_edges.json"));
    let group: Vec<usize> = io::u32s(&data().join("sliders/input/group.bin")).iter().map(|&g| g as usize).collect();
    let n = group.len();
    let mut ring = vec![u8::MAX; n];
    let mut on = vec![false; n];
    for k in ["L", "R"] {
        let e = &lids["eyes"][k];
        for v in e["edge"].as_array().unwrap() {
            on[group[v.as_u64().unwrap() as usize]] = true;
        }
        for pair in e["edge_copies"].as_array().unwrap() {
            for v in pair.as_array().unwrap() {
                on[group[v.as_u64().unwrap() as usize]] = true;
            }
        }
    }
    for v in 0..n {
        if on[group[v]] {
            ring[v] = 0;
        }
    }
    for r in 0..20u8 {
        let mut next = ring.clone();
        for t in tris {
            if t.iter().any(|&v| ring[v as usize] == r) {
                for &v in t {
                    if next[v as usize] == u8::MAX {
                        next[v as usize] = r + 1;
                    }
                }
            }
        }
        // copies of a vertex share its ring
        let mut by_group = vec![u8::MAX; n];
        for v in 0..n {
            by_group[group[v]] = by_group[group[v]].min(next[v]);
        }
        for v in 0..n {
            next[v] = by_group[group[v]];
        }
        ring = next;
    }
    ring
}

struct Map {
    n: usize,
    z: Vec<f64>,
    cls: Vec<u8>,
    ball: Vec<f64>,
}

impl Map {
    fn new() -> Map {
        let n = (2.0 * HALF / PX) as usize;
        Map { n, z: vec![f64::NEG_INFINITY; n * n], cls: vec![NONE; n * n], ball: vec![f64::NEG_INFINITY; n * n] }
    }

    /// Draws a triangle. `cls` gives the class at a pixel from its barycentric weights; None draws the eyeball.
    fn tri(&mut self, a: P3, b: P3, c: P3, cls: Option<&dyn Fn([f64; 3]) -> u8>) {
        let n = self.n;
        let (x0, x1) = (a[0].min(b[0]).min(c[0]), a[0].max(b[0]).max(c[0]));
        let (y0, y1) = (a[1].min(b[1]).min(c[1]), a[1].max(b[1]).max(c[1]));
        if x1 < -HALF || x0 > HALF || y1 < -HALF || y0 > HALF {
            return;
        }
        let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if den.abs() < 1e-14 {
            return;
        }
        let i0 = ((x0 + HALF) / PX).floor().max(0.0) as usize;
        let i1 = (((x1 + HALF) / PX).ceil() as usize).min(n - 1);
        let j0 = ((y0 + HALF) / PX).floor().max(0.0) as usize;
        let j1 = (((y1 + HALF) / PX).ceil() as usize).min(n - 1);
        for j in j0..=j1 {
            let y = -HALF + (j as f64 + 0.5) * PX;
            for i in i0..=i1 {
                let x = -HALF + (i as f64 + 0.5) * PX;
                let w0 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
                let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
                let w2 = 1.0 - w0 - w1;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                let s = j * n + i;
                match cls {
                    None => self.ball[s] = self.ball[s].max(z),
                    Some(f) => {
                        if z > self.z[s] {
                            self.z[s] = z;
                            self.cls[s] = f([w0, w1, w2]);
                        }
                    }
                }
            }
        }
    }
}

/// One eye in one view: the band's thickness above and below the white (mm), the flap and the hole (mm²).
#[derive(Clone, Copy, Default)]
struct Read {
    /// the skin next to the edge (`NEAR_EDGE`) seen within REACH of the white, above and below its centre, over the white's width, in mm
    edge_up: f64,
    edge_low: f64,
    /// the piece's underside seen within REACH of the white, in mm²
    under: f64,
    /// how much thicker the visible piece is over the inner and the outer quarter of the white's width (its thickest stretch, averaged
    /// over PEAK_MM) than over the middle half (the median column), in mm
    inner: f64,
    outer: f64,
    /// the band's thickest stretch above the white, averaged over PEAK_MM of its length
    peak: f64,
    up: f64,
    low: f64,
    flap: f64,
    hole: f64,
    /// the part of the hole below the white's centre and on the outer half of its width, in mm²
    hole_lo: f64,
    /// the back of the piece seen within REACH of the white, in mm²
    piece_back: f64,
}

/// Chamfer distance (in pixels, roughly) from each pixel to the nearest pixel of `seed`.
fn distance(n: usize, seed: &[bool]) -> Vec<f64> {
    let mut d: Vec<f64> = seed.iter().map(|&s| if s { 0.0 } else { 1e9 }).collect();
    let r2 = std::f64::consts::SQRT_2;
    for j in 0..n {
        for i in 0..n {
            let s = j * n + i;
            let mut v = d[s];
            if i > 0 { v = v.min(d[s - 1] + 1.0); }
            if j > 0 {
                v = v.min(d[s - n] + 1.0);
                if i > 0 { v = v.min(d[s - n - 1] + r2); }
                if i + 1 < n { v = v.min(d[s - n + 1] + r2); }
            }
            d[s] = v;
        }
    }
    for j in (0..n).rev() {
        for i in (0..n).rev() {
            let s = j * n + i;
            let mut v = d[s];
            if i + 1 < n { v = v.min(d[s + 1] + 1.0); }
            if j + 1 < n {
                v = v.min(d[s + n] + 1.0);
                if i + 1 < n { v = v.min(d[s + n + 1] + r2); }
                if i > 0 { v = v.min(d[s + n - 1] + r2); }
            }
            d[s] = v;
        }
    }
    d
}

/// The pocket of each eye, in mm: how far up the eyeball the opening's upper edge runs behind the lid's rim. Along each upper path of the
/// piece's rig (skin vertices out from an edge vertex), the rim is the vertex with the lowest angle about the left to right axis through
/// the eyeball's centre, over the path's first POCKET_RINGS rings. The pocket is the angle from the rim up to the edge vertex times the
/// rim's distance from the axis. An eye's value is the largest over the middle 70% of its upper paths. The lower pocket is the same
/// down the eyeball behind the lower lid's rim (the rim is the path's highest vertex), over the middle 70% of the lower paths.
fn pockets(rig: &LidRig, fr: &Frame, q_m: &[P3]) -> ([f64; 2], [f64; 2]) {
    let rings = env_f64("POCKET_RINGS", 8.0) as usize;
    let q: Vec<P3> = q_m.iter().map(|x| fr.local(*x)).collect();
    let (mut out, mut low) = ([0.0; 2], [0.0; 2]);
    for (e, eye) in rig.eyes.iter().enumerate() {
        let k = eye.centre.len() as f64;
        let c = eye.centre.iter().fold([0.0; 3], |s, &v| { let x = q[v as usize]; [s[0] + x[0] / k, s[1] + x[1] / k, s[2] + x[2] / k] });
        let n = eye.upper.len();
        let (a, b) = ((n as f64 * 0.15) as usize, (n as f64 * 0.85) as usize);
        for path in &eye.upper[a..b.max(a + 1).min(n)] {
            let cyl = |v: u32| { let d = sub(q[v as usize], c); (d[1].atan2(d[2]), d[1].hypot(d[2])) };
            let (b0, _) = cyl(path[0]);
            let (bm, rm) = path.iter().take(rings + 1).map(|&v| cyl(v)).min_by(|x, y| x.0.total_cmp(&y.0)).unwrap();
            out[e] = f64::max(out[e], (b0 - bm) * rm);
        }
        let cyl = |v: u32| { let d = sub(q[v as usize], c); (d[1].atan2(d[2]), d[1].hypot(d[2])) };
        let n = eye.lower.len();
        let (a, b) = ((n as f64 * 0.15) as usize, (n as f64 * 0.85) as usize);
        for path in &eye.lower[a..b.max(a + 1).min(n)] {
            let (b0, _) = cyl(path[0]);
            let (bm, rm) = path.iter().take(rings + 1).map(|&v| cyl(v)).max_by(|x, y| x.0.total_cmp(&y.0)).unwrap();
            low[e] = f64::max(low[e], (bm - b0) * rm);
        }
    }
    (out, low)
}

#[allow(clippy::too_many_arguments)]
fn read_head(ed: &[EyeEdge], tris: &[[u32; 3]], ring: &[u8], rig: &LidRig, fr: &Frame, p: &[P3], balls: &[Vec<P3>; 2], png: Option<(&Path, &str)>, marks: (f64, f64)) -> [[Read; 3]; 2] {
    let (reach, flap_mm) = marks;
    // the lid piece is off unless PIECE=1, as in viewer 2 since 2026-11-30 (David's decision); then no skin face is hidden either
    let pieces = if std::env::var("PIECE").is_ok_and(|v| v == "1") { build(rig, p, &Settings::default()) } else { Vec::new() };
    let mut hidden = vec![false; tris.len()];
    for pc in pieces.iter().filter(|_| std::env::var("NOHIDE").is_err()) {
        for &f in &pc.hidden_faces {
            hidden[f as usize] = true;
        }
    }
    let bias = head_readings::lining::bias(p);
    let q: Vec<P3> = p.iter().map(|x| fr.local(*x)).collect();
    let dark_shade = env_f64("DARK_SHADE", 0.5) as f32;
    let near_rings = env_f64("RINGS", 3.0) as u8;
    let mut out = [[Read::default(); 3]; 2];
    for (e, eye) in ed.iter().enumerate() {
        let k = eye.centre.len() as f64;
        let c = eye.centre.iter().fold([0.0; 3], |s, &v| { let x = q[v as usize]; [s[0] + x[0] / k, s[1] + x[1] / k, s[2] + x[2] / k] });
        let cm = eye.centre.iter().fold([0.0; 3], |s, &v| { let x = p[v as usize]; [s[0] + x[0] / k, s[1] + x[1] / k, s[2] + x[2] / k] });
        let _ = cm;
        let ball_pts: Vec<P3> = balls[e]
        .iter()
        .map(|x| fr.local(*x))
        .collect();
        let ball_tris = ball::triangles();
        // the three-quarter view sees the eye from its temple's side, where the outer corner comes nearer the camera; from the other
        // side the nose stands in front of the eye
        let (ic, oc) = (q[eye.inner_corner as usize], q[eye.outer_corner as usize]);
        for (vi, &yaw) in VIEWS.iter().enumerate() {
            if yaw != 0.0 && turn(oc, c, yaw)[2] < turn(ic, c, yaw)[2] {
                continue;
            }
            let mut m = Map::new();
            let t = |x: P3| turn(x, c, yaw);
            for tr in &ball_tris {
                m.tri(t(ball_pts[tr[0] as usize]), t(ball_pts[tr[1] as usize]), t(ball_pts[tr[2] as usize]), None);
            }
            for (ti, tr) in tris.iter().enumerate() {
                if hidden[ti] {
                    continue;
                }
                let mut v = tr.map(|i| t(q[i as usize]));
                if v.iter().any(|x| len(*x) > NEAR) {
                    continue;
                }
                if let Some(b) = &bias {
                    for (j, &i) in tr.iter().enumerate() {
                        v[j][2] -= b[i as usize];
                    }
                }
                let (u, w) = (sub(v[1], v[0]), sub(v[2], v[0]));
                let nz = u[0] * w[1] - u[1] * w[0];
                let near = tr.iter().all(|&i| ring[i as usize] <= near_rings);
                let cl = if nz < 0.0 { SKIN_BACK } else if near { NEAR_EDGE } else { SKIN };
                m.tri(v[0], v[1], v[2], Some(&|_| cl));
            }
            for pc in &pieces {
                let pos: Vec<P3> = pc.positions.iter().map(|a| t(fr.local([a[0] as f64, a[1] as f64, a[2] as f64]))).collect();
                for tr in &pc.triangles {
                    let sh = tr.map(|i| pc.shade[i as usize]);
                    let under = tr.iter().all(|&i| pc.part[i as usize] >= 2);
                    let (a, b, cc) = (pos[tr[0] as usize], pos[tr[1] as usize], pos[tr[2] as usize]);
                    let (u, w) = (sub(b, a), sub(cc, a));
                    let back = (u[0] * w[1] - u[1] * w[0]) * BACK_SIGN < 0.0;
                    m.tri(a, b, cc, Some(&|w: [f64; 3]| {
                        let s = w[0] as f32 * sh[0] + w[1] as f32 * sh[1] + w[2] as f32 * sh[2];
                        if under { UNDER } else if back { PIECE_BACK } else if s < dark_shade { PIECE_DARK } else { PIECE }
                    }));
                }
                let lp: Vec<P3> = pc.lash_positions.iter().map(|a| t(fr.local([a[0] as f64, a[1] as f64, a[2] as f64]))).collect();
                for tr in &pc.lash_triangles {
                    m.tri(lp[tr[0] as usize], lp[tr[1] as usize], lp[tr[2] as usize], Some(&|_| LASH));
                }
            }
            let n = m.n;
            let white: Vec<bool> = (0..n * n).map(|i| m.ball[i].is_finite() && m.ball[i] > m.z[i]).collect();
            // the largest patch of white
            let mut label = vec![0u32; n * n];
            let (mut best, mut best_size, mut next) = (0u32, 0usize, 0u32);
            for s in 0..n * n {
                if !white[s] || label[s] != 0 {
                    continue;
                }
                next += 1;
                let (mut stack, mut size) = (vec![s], 0usize);
                label[s] = next;
                while let Some(v) = stack.pop() {
                    size += 1;
                    let (i, j) = (v % n, v / n);
                    for (di, dj) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
                        let (a, b) = (i as i64 + di, j as i64 + dj);
                        if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                            continue;
                        }
                        let w = b as usize * n + a as usize;
                        if white[w] && label[w] == 0 {
                            label[w] = next;
                            stack.push(w);
                        }
                    }
                }
                if size > best_size {
                    (best, best_size) = (next, size);
                }
            }
            if best_size == 0 {
                continue;
            }
            let wpatch: Vec<bool> = label.iter().map(|&l| l == best).collect();
            let dist = distance(n, &wpatch);
            let (mut cy, mut xmin, mut xmax) = (0.0, usize::MAX, 0usize);
            for s in 0..n * n {
                if wpatch[s] {
                    cy += (s / n) as f64;
                    xmin = xmin.min(s % n);
                    xmax = xmax.max(s % n);
                }
            }
            cy /= best_size as f64;
            let width = (xmax - xmin + 1) as f64 * PX;
            let rpx = reach / PX;
            let dark = |s: usize| !white[s] && matches!(m.cls[s], NONE | SKIN_BACK | PIECE_DARK | LASH | UNDER) && dist[s] <= rpx;
            // the band: dark pixels joined to the white through dark pixels
            let mut band = vec![false; n * n];
            let mut stack: Vec<usize> = Vec::new();
            for s in 0..n * n {
                if dark(s) && dist[s] <= 1.5 {
                    band[s] = true;
                    stack.push(s);
                }
            }
            while let Some(v) = stack.pop() {
                let (i, j) = (v % n, v / n);
                for (di, dj) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
                    let (a, b) = (i as i64 + di, j as i64 + dj);
                    if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                        continue;
                    }
                    let w = b as usize * n + a as usize;
                    if !band[w] && dark(w) {
                        band[w] = true;
                        stack.push(w);
                    }
                }
            }
            let (mut up, mut low, mut flap, mut hole, mut under, mut eup, mut elow) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
            let a = PX * PX;
            for s in 0..n * n {
                if band[s] {
                    if (s / n) as f64 > cy { up += 1 } else { low += 1 }
                }
                if !white[s] && matches!(m.cls[s], PIECE | PIECE_DARK | LASH | UNDER) && dist[s] * PX > flap_mm && dist[s] <= rpx && (s % n < xmin || s % n > xmax) {
                    flap += 1;
                }
                if !white[s] && matches!(m.cls[s], NONE | SKIN_BACK) && dist[s] <= rpx {
                    hole += 1;
                }
                if m.cls[s] == UNDER && dist[s] <= rpx {
                    under += 1;
                }
                if m.cls[s] == NEAR_EDGE && dist[s] <= rpx {
                    if (s / n) as f64 > cy { eup += 1 } else { elow += 1 }
                }
            }
            // per column, the band's thickness above the white; its largest mean over PEAK_MM of columns
            let mut col = vec![0usize; n];
            for s in 0..n * n {
                if band[s] && (s / n) as f64 > cy {
                    col[s % n] += 1;
                }
            }
            let win = (env_f64("PEAK_MM", 2.0) / PX) as usize;
            let mut peak = 0.0f64;
            for i in xmin..=xmax.saturating_sub(win) {
                let sum: usize = col[i..i + win].iter().sum();
                peak = peak.max(sum as f64 * PX / win as f64);
            }
            // per column, the visible piece and lash within REACH of the white; their thickest stretch over each end quarter
            let mut pcol = vec![0usize; n];
            for s in 0..n * n {
                if !white[s] && matches!(m.cls[s], PIECE | PIECE_DARK | LASH | UNDER) && dist[s] <= rpx {
                    pcol[s % n] += 1;
                }
            }
            let quarter = (xmax - xmin) / 4;
            let stretch = |a: usize, b: usize| -> f64 {
                let mut best = 0.0f64;
                let mut i = a;
                while i + win <= b + 1 {
                    best = best.max(pcol[i..i + win].iter().sum::<usize>() as f64 * PX / win as f64);
                    i += 1;
                }
                best
            };
            let (left, right) = (stretch(xmin, xmin + quarter), stretch(xmax - quarter, xmax));
            let inner_left = turn(ic, c, yaw)[0] < turn(oc, c, yaw)[0];
            // the piece's thickness over the middle half of the white, the median of its columns
            let mut mids: Vec<f64> = (xmin + quarter..=xmax - quarter).map(|i| pcol[i] as f64 * PX).collect();
            mids.sort_by(f64::total_cmp);
            let mid = mids.get(mids.len() / 2).copied().unwrap_or(0.0);
            let (inner, outer) = if inner_left { (left - mid, right - mid) } else { (right - mid, left - mid) };
            let piece_back = (0..n * n).filter(|&s| !white[s] && m.cls[s] == PIECE_BACK && dist[s] <= rpx).count();
            let xmid = (xmin + xmax) / 2;
            let hole_lo = (0..n * n)
                .filter(|&s| !white[s] && matches!(m.cls[s], NONE | SKIN_BACK) && dist[s] <= rpx && ((s / n) as f64) < cy && ((s % n > xmid) == inner_left))
                .count();
            out[e][vi] = Read { edge_up: eup as f64 * PX * PX / width, edge_low: elow as f64 * PX * PX / width, under: under as f64 * PX * PX, inner, outer, peak, up: up as f64 * a / width, low: low as f64 * a / width, flap: flap as f64 * a, hole: hole as f64 * a, hole_lo: hole_lo as f64 * a, piece_back: piece_back as f64 * a };
            if let Some((dir, h)) = png {
                let mut img = image::RgbImage::new(n as u32, n as u32);
                for s in 0..n * n {
                    let (i, j) = (s % n, s / n);
                    let col = if band[s] && matches!(m.cls[s], NONE | SKIN_BACK) {
                        [255, 0, 200]
                    } else if band[s] {
                        [220, 30, 30]
                    } else if white[s] {
                        if wpatch[s] { [200, 200, 200] } else { [120, 160, 120] }
                    } else if matches!(m.cls[s], PIECE | PIECE_DARK | LASH | UNDER) && dist[s] * PX > flap_mm && dist[s] <= rpx && (s % n < xmin || s % n > xmax) {
                        [240, 220, 0]
                    } else {
                        match m.cls[s] {
                            SKIN => [225, 180, 150],
                            SKIN_BACK => [120, 0, 120],
                            PIECE => [90, 140, 230],
                            PIECE_DARK => [30, 50, 140],
                            PIECE_BACK => [255, 140, 0],
                            UNDER => [0, 200, 200],
                            NEAR_EDGE => [150, 90, 40],
                            LASH => [20, 20, 20],
                            _ => [0, 0, 0],
                        }
                    };
                    img.put_pixel(i as u32, (n - 1 - j) as u32, image::Rgb(col));
                }
                let crop = image::imageops::crop_imm(&img, (n / 2 - 360) as u32, (n / 2 - 250) as u32, 720, 500).to_image();
                crop.save(dir.join(format!("{h}_{}_{}.png", ["L", "R"][e], VIEW_NAMES[vi]))).unwrap();
            }
        }
    }
    out
}

fn main() {
    let mark_pocket = env_f64("MARK_POCKET", 5.5);
    let mark_hole = env_f64("MARK_HOLE", 3.0);
    let mark_pocket_low = env_f64("MARK_POCKET_LOW", f64::INFINITY);
    let mark_edge_low = env_f64("MARK_EDGE_LOW", 1.5);
    let reach = env_f64("REACH", 3.0);
    let flap = env_f64("FLAP", 1.5);
    let only: Option<Vec<String>> = std::env::var("HEADS").ok().map(|s| s.split(',').map(String::from).collect());
    let png = std::env::var("PNG").ok().map(PathBuf::from);
    let fr = Frame::load();
    let (ed, tris) = edges();
    let ring = rings(&tris);
    let mut all = serde_json::Map::new();
    let mut flagged_all = serde_json::Map::new();
    for arg in std::env::args().skip(1) {
        let (lab, spec) = labelled(&arg);
        let spec = spec.to_string_lossy().to_string();
        let (d, lifts) = match spec.split_once(':') {
            Some((d, l)) => (PathBuf::from(d), Some(PathBuf::from(l))),
            None => (PathBuf::from(&spec), None),
        };
        // the bases: env SEXBASE (a bases dir), else the set's values.json `start` next to it
        let bases = match std::env::var("SEXBASE") {
            Ok(b) => PathBuf::from(b),
            Err(_) => d.parent().unwrap().join(io::json(&d.join("values.json"))["start"].as_str().expect("values.json start")),
        };
        let base: Vec<P3> = io::f64s(&bases.join("base.bin")).as_chunks::<3>().0.to_vec();
        let rig = LidRig::new(&tris, &base, &ed);
        let names: Vec<String> = heads().into_iter().filter(|h| d.join(format!("{h}.bin")).exists() && only.as_ref().is_none_or(|o| o.contains(h))).collect();
        let results: Vec<(String, ([[Read; 3]; 2], ([f64; 2], [f64; 2])))> = std::thread::scope(|sc| {
            let chunks: Vec<Vec<String>> = {
                let w = std::thread::available_parallelism().map(|x| x.get()).unwrap_or(4).min(10);
                (0..w).map(|i| names.iter().skip(i).step_by(w).cloned().collect()).collect()
            };
            let hs: Vec<_> = chunks
                .into_iter()
                .map(|ch| {
                    let (ed, tris, ring, rig, fr, lifts, png, lab) = (&ed, &tris, &ring, &rig, &fr, &lifts, &png, &lab);
                    let d = &d;
                    sc.spawn(move || {
                        ch.into_iter()
                            .map(|h| {
                                let p: Vec<P3> = io::f32s(&d.join(format!("{h}.bin"))).as_chunks::<3>().0.iter().map(|c| [c[0] as f64, c[1] as f64, c[2] as f64]).collect();
                                let balls = head_readings::eyeballs::points(&p, &h, lifts.as_deref());
                                let tag = format!("{lab}_{h}");
                                let r = read_head(ed, tris, ring, rig, fr, &p, &balls, png.as_deref().map(|x| (x, tag.as_str())), (reach, flap));
                                let pk = pockets(rig, fr, &p);
                                (h, (r, pk))
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        let mut per = serde_json::Map::new();
        let mut flags = Vec::new();
        let (mut ups, mut lows, mut flaps, mut holes) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for h in heads() {
            let Some((_, (r, (pk2, pl2)))) = results.iter().find(|x| x.0 == h) else { continue };
            let pocket = pk2[0].max(pk2[1]);
            let pocket_low = pl2[0].max(pl2[1]);
            let worst = |f: &dyn Fn(&Read) -> f64| r.iter().flat_map(|e| e.iter().map(f)).fold(0.0f64, f64::max);
            let (eu, el) = (worst(&|x| x.edge_up), worst(&|x| x.edge_low));
            let (pin, pout, pun) = (worst(&|x| x.inner), worst(&|x| x.outer), worst(&|x| x.under));
            let (pk, up, low, fl, ho) = (worst(&|x| x.peak), worst(&|x| x.up), worst(&|x| x.low), worst(&|x| x.flap), worst(&|x| x.hole));
            let hlo = worst(&|x| x.hole_lo);
            let pb = worst(&|x| x.piece_back);
            let mut why = Vec::new();
            if pocket > mark_pocket { why.push(format!("pocket {pocket:.1} mm")); }
            if pocket_low > mark_pocket_low { why.push(format!("lower pocket {pocket_low:.1} mm")); }
            if el > mark_edge_low { why.push(format!("lash line below the white {el:.2} mm")); }
            if ho > mark_hole { why.push(format!("hole {ho:.2} mm²")); }
            if !why.is_empty() {
                flags.push(format!("{h} ({})", why.join(", ")));
            }
            ups.push(up);
            lows.push(low);
            flaps.push(fl);
            holes.push(ho);
            per.insert(h.clone(), serde_json::json!({ "pocket": pocket, "pocket_low": pocket_low, "edge_up": eu, "edge_low": el, "under": pun, "inner": pin, "outer": pout, "peak": pk, "up": up, "low": low, "flap": fl, "hole": ho, "hole_lo": hlo, "piece_back": pb }));
        }
        println!(
            "{lab}: on a typical head the dark band is {:.2} mm above the white and {:.2} mm below, the flap {:.2} mm² and the hole {:.2} mm²; {} heads flagged: {}",
            median(&ups),
            median(&lows),
            median(&flaps),
            median(&holes),
            flags.len(),
            flags.join("; ")
        );
        if std::env::var("ALL").is_ok() {
            for (h, v) in &per {
                println!("  {h} pocket {:.2} low {:.2} edge_up {:.2} edge_low {:.2} under {:.2} inner {:.2} outer {:.2} peak {:.2} up {:.2} low {:.2} flap {:.2} hole {:.2}", v["pocket"].as_f64().unwrap(), v["pocket_low"].as_f64().unwrap(), v["edge_up"].as_f64().unwrap(), v["edge_low"].as_f64().unwrap(), v["under"].as_f64().unwrap(), v["inner"].as_f64().unwrap(), v["outer"].as_f64().unwrap(), v["peak"].as_f64().unwrap(), v["up"].as_f64().unwrap(), v["low"].as_f64().unwrap(), v["flap"].as_f64().unwrap(), v["hole"].as_f64().unwrap());
            }
        }
        flagged_all.insert(lab.clone(), serde_json::json!(flags));
        all.insert(lab, serde_json::Value::Object(per));
    }
    if let Ok(path) = std::env::var("OUT") {
        let j = serde_json::json!({ "values": all, "flagged": flagged_all });
        std::fs::write(path, serde_json::to_string(&j).unwrap()).unwrap();
    }
}
