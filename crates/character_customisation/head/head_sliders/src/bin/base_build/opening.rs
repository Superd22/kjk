//! The eye opening's own sliders, which replace MakeHuman's lid-shaping eye sliders (Push, Corner, Height, Eye fold, Bags and
//! Epicanthus).
//!
//! The opening is built in the eye's own frame: round the eyeball's centre, each vertex of the opening's edge is a direction given by two
//! angles, round the eyeball toward the temple (seen from above) and up. The sliders move those angles, as `eye_controls_check` fits
//! them to KOTOR's 57 painted outlines (within 0.08 mm on average):
//! - "Inner corner height" and "Outer corner height" move a corner up, and the lids with it, less and less toward the other corner.
//! - "Outer corner depth" moves the outer corner back round the eyeball, and the lids with it, less and less toward the inner corner.
//! - "Eye width" moves both corners away from each other round the eyeball, half the value each, or straight sideways seen from the
//!   front with `width_sideways`.
//! - "Upper lid height" and "Lower lid height", each at the inner, middle and outer part, move that part of the lid up. Each is 1 at a
//!   quarter, a half or three quarters of the way from the inner corner, as a smooth curve that is 0 at both corners.
//! - "Inner corner roundness" and "Outer corner roundness" open both lids away from each other near the corner, as the square root of
//!   the distance from it, so a pointed corner becomes a round end.
//!
//! Each slider's value is in mm: at 1 the point it names moves 1 mm round the eyeball (the roundness: 1 mm at its widest). Every slider is
//! a fixed push of the skin. On the mean of the two sex bases, the edge's push is the change of each edge vertex's place for the change of
//! its angles, at its own distance from the eyeball's centre. The rest of the lid follows it smoothly: the skin within `reach_mm` of the
//! edge, measured along the skin, takes the push that bends least, but the skin within `carry_mm` of the edge moves with its nearest edge
//! vertex as one piece, so the lid's thickness moves with its edge (the squared umbrella Laplacian of the push), with the edge's push
//! given, the eyeball still, and nothing beyond the reach. The first row of still skin also counts in the bending, so the push fades out
//! without a kink.
//!
//! "Under-eye fullness" pushes the skin under the lower lid forward, along each vertex's normal: nothing within `fullness.mm[0]` of the
//! lid's edge (along the skin), fully at `fullness.mm[1]`, and nothing again at `fullness.mm[2]`. It never moves the lid's edge, so it
//! cannot make a ridge under the lid.

use crate::mesh::*;
use serde::Deserialize;
use serde_json::{json, Value};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Deserialize)]
pub struct Params {
    /// How far the push spreads from the edge, along the skin, in head-frame mm: above the eye (nearest the upper lid) and below it.
    pub reach_mm: [f64; 2],
    /// Each slider's range, by name, in mm.
    pub ranges: std::collections::BTreeMap<String, [f64; 2]>,
    /// The skin within this distance of the edge, along the skin, moves with its nearest edge vertex as one piece (the lid's thickness),
    /// in head-frame mm. The push fades out beyond it.
    #[serde(default)]
    pub carry_mm: f64,
    /// The same distance for the upper lid, when it differs from `carry_mm`. The corner sliders move the upper edge round the eyeball,
    /// and a short carry leaves the lid's rim behind, so the edge runs up the eyeball behind the rim (reading 144's pocket).
    #[serde(default)]
    pub carry_upper_mm: Option<f64>,
    /// The solve's hold on the sliders.
    pub ridge: f64,
    pub fullness: Fullness,
    #[serde(default)]
    pub smooth: Option<Smooth>,
    /// "Upper lid depth" and "Lower lid depth", or none: each moves its lid straight out from the eyeball's centre, 1 mm per unit, fully
    /// within the first distance of the edge (along the skin, head-frame mm) and fading smoothly to nothing at the second. A skin vertex
    /// belongs to the lid of its nearest edge vertex. The push falls smoothly to nothing at both corners, over `depth_corner` of the lid.
    #[serde(default)]
    pub depth: Option<[f64; 2]>,
    /// The share of the lid, from each corner, over which the lid depths fade in (0.25 when not given).
    #[serde(default)]
    pub depth_corner: Option<f64>,
    /// When true, "Eye width" moves both corners straight away from each other seen from the front, along the head's left to right axis,
    /// instead of round the eyeball. Round the eyeball, the outer corner moves mostly backward (0.14 mm sideways and 0.45 mm back per mm
    /// on the left eye of the bases v9w5), so the opening hardly widens seen from the front. With the eyeball computed from the opening
    /// (head_eyes' ellipsoid), nothing holds the corner on a sphere.
    #[serde(default)]
    pub width_sideways: bool,
    /// The sliders, by name, whose edge pushes slide along the skin: each edge vertex's push loses its part along the skin's normal
    /// there, the mean normal of the skin from `tangent_mm[0]` to `tangent_mm[1]` out from that vertex (along the skin, head-frame mm).
    /// Round the eyeball, a corner moved far back digs into the skin beside it, and that skin folds over the corner.
    #[serde(default)]
    pub tangent: Vec<String>,
    #[serde(default = "tangent_mm")]
    pub tangent_mm: [f64; 2],
    /// Groups of sliders whose push spreads differently from the others. A corner moved further than the push's reach squeezes the
    /// skin between them into a fold, so a slider that moves a corner far needs a longer reach. A lid edge moved far up leaves the
    /// lid's thickness behind unless more of it is carried, and its inner face then shows over the white.
    #[serde(default)]
    pub groups: Vec<Group>,
    /// When given, each lid height slider's curve is a smooth bump of this width (a share of the lid) round its point, times the sine
    /// of the share, instead of the spline that is 0 at the next point. A spline at a range's end lifts a quarter of the lid into a peak.
    #[serde(default)]
    pub lid_bump: Option<f64>,
}

/// Sliders, by name, with their own reach and carry (`Params`' fields of the same names, which the group's missing ones take).
#[derive(Deserialize)]
pub struct Group {
    pub sliders: Vec<String>,
    #[serde(default)]
    pub reach_mm: Option<[f64; 2]>,
    #[serde(default)]
    pub carry_mm: Option<f64>,
    #[serde(default)]
    pub carry_upper_mm: Option<f64>,
}

fn tangent_mm() -> [f64; 2] {
    [1.5, 5.0]
}

#[derive(Deserialize)]
pub struct Fullness {
    pub mm: [f64; 3],
}

/// "Upper lid smoothness": at +1 the skin above the upper lid moves to the skin smoothed `rounds` times (each round moves every vertex
/// half way to the mean of its neighbours), fully from `mm[0]` to `mm[1]` from the lid's front edge along the skin and fading out by
/// `mm[2]`.
/// It takes out MakeHuman's fold over the upper lid, which KOTOR's lids do not have. It leaves the lid's margin, from the edge on the
/// eyeball to the lids' front edge, where it is.
#[derive(Deserialize)]
pub struct Smooth {
    pub rounds: usize,
    pub mm: [f64; 3],
}

/// The names of the sliders, in the panel's order.
pub const NAMES: [&str; 16] = [
    "Eye width",
    "Outer corner depth",
    "Outer corner height",
    "Inner corner height",
    "Upper lid height (inner)",
    "Upper lid height (middle)",
    "Upper lid height (outer)",
    "Lower lid height (inner)",
    "Lower lid height (middle)",
    "Lower lid height (outer)",
    "Inner corner roundness",
    "Outer corner roundness",
    "Under-eye fullness",
    "Upper lid smoothness",
    "Upper lid depth",
    "Lower lid depth",
];


/// What each slider does, in the panel's words, by its place in `NAMES`. `{f0}` and `{f2}` are the under-eye fullness's distances.
const HINTS: [&str; 16] = [
    "Moves both corners away from each other round the eyeball, each by half the value. In mm.",
    "Moves the outer corner back round the eyeball, and the lids with it, less and less toward the inner corner. In mm.",
    "Moves the outer corner up, and the lids with it, less and less toward the inner corner. In mm.",
    "Moves the inner corner up, and the lids with it, less and less toward the outer corner. In mm.",
    "Moves the inner part of the upper lid's edge up. In mm.",
    "Moves the middle of the upper lid's edge up. In mm.",
    "Moves the outer part of the upper lid's edge up. In mm.",
    "Moves the inner part of the lower lid's edge up. In mm.",
    "Moves the middle of the lower lid's edge up. In mm.",
    "Moves the outer part of the lower lid's edge up. In mm.",
    "Opens both lids near the inner corner, so that a pointed corner becomes round. In mm at its widest.",
    "Opens both lids near the outer corner, so that a pointed corner becomes round. In mm at its widest.",
    "Pushes the skin under the lower lid forward, from {f0} mm to {f2} mm under the lid's edge. The lid's edge does not move. In mm.",
    "At +1, smooths away the fold over the upper lid. Below 0, the fold grows.",
    "Moves the upper lid straight out from the eyeball, less and less toward the corners. In mm.",
    "Moves the lower lid straight out from the eyeball, less and less toward the corners. In mm.",
];

/// The height of a lid's curve at share t from the inner corner, with heights h at a quarter, a half and three quarters, and 0 at both
/// corners (a cubic spline with Catmull-Rom slopes, as `eye_controls_check` fits it).
pub fn lid(h: &[f64; 3], t: f64) -> f64 {
    let y = [0.0, h[0], h[1], h[2], 0.0];
    let s = (t * 4.0).clamp(0.0, 4.0 - 1e-12);
    let i = s.floor() as usize;
    let f = s - i as f64;
    let m = |k: usize| -> f64 {
        if k == 0 {
            y[1] - y[0]
        } else if k == 4 {
            y[4] - y[3]
        } else {
            0.5 * (y[k + 1] - y[k - 1])
        }
    };
    let (f2, f3) = (f * f, f * f * f);
    (2.0 * f3 - 3.0 * f2 + 1.0) * y[i] + (f3 - 2.0 * f2 + f) * m(i) + (-2.0 * f3 + 3.0 * f2) * y[i + 1] + (f3 - f2) * m(i + 1)
}

/// How far a corner's roundness opens a lid at share t from that corner, before scaling: as the square root of t, fading to nothing at
/// a quarter.
pub fn round(t: f64) -> f64 {
    if t >= 0.25 {
        0.0
    } else {
        let u = 1.0 - t / 0.25;
        t.sqrt() * u * u
    }
}

/// `round` at its widest (t = 0.025): the roundness's value is in mm there.
fn round_peak() -> f64 {
    (0..=2500).map(|k| round(k as f64 * 1e-4)).fold(0.0, f64::max)
}

#[derive(PartialEq)]
struct Item(f64, usize);
impl Eq for Item {}
impl PartialOrd for Item {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Item {
    fn cmp(&self, o: &Self) -> Ordering {
        o.0.total_cmp(&self.0).then(o.1.cmp(&self.1))
    }
}

/// The distance along the skin from the nearest of `from` (merged vertices), along the mesh's edges, and which of `from` it is.
fn along(m: &Mesh, q: &[P3], from: &[usize]) -> (Vec<f64>, Vec<usize>) {
    let mut d = vec![f64::INFINITY; q.len()];
    let mut src = vec![usize::MAX; q.len()];
    let mut heap = BinaryHeap::new();
    for &s in from {
        d[s] = 0.0;
        src[s] = s;
        heap.push(Item(0.0, s));
    }
    while let Some(Item(dv, v)) = heap.pop() {
        if dv > d[v] {
            continue;
        }
        for &w in &m.nb[v] {
            let nd = dv + norm(sub(q[v], q[w]));
            if nd < d[w] {
                d[w] = nd;
                src[w] = src[v];
                heap.push(Item(nd, w));
            }
        }
    }
    (d, src)
}

fn usizes(v: &Value) -> Vec<usize> {
    v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect()
}

/// A slider's push (`vertices`, with three numbers each in `moves`) with the upper lid's lining, the two rings of skin between the edge
/// on the eyeball and the lid's front edge (`head_eyes::lid_close::Rings`), pushed as the front edge is, spoke by spoke. The lining then stays
/// tucked behind the front edge whatever the sliders do. Pushed apart from it, the lining sticks out past the front edge into the
/// opening, and the lid looks crumpled on itself.
fn lining_with_edge(rings: &head_eyes::lid_close::Rings, vertices: &[usize], moves: &[f64]) -> (Vec<usize>, Vec<f64>) {
    use head_eyes::lid_close::MARGIN;
    let mut push: std::collections::BTreeMap<usize, [f64; 3]> =
        vertices.iter().zip(moves.as_chunks::<3>().0).map(|(&v, m)| (v, *m)).collect();
    for s in (0..rings.upper.len()).filter(|&s| rings.upper[s]) {
        let front = push.get(&rings.at[MARGIN][s][0]).copied();
        for k in 1..MARGIN {
            for &v in &rings.at[k][s] {
                match front {
                    Some(m) => push.insert(v, m),
                    None => push.remove(&v),
                };
            }
        }
    }
    (push.keys().copied().collect(), push.values().flatten().copied().collect())
}

/// The slider file of the opening's sliders, one set per eye, made on the mean of the two sex bases (full mesh, metres).
pub fn sliders(m: &Mesh, fr: &Frame, lids: &Value, mb: &[P3], fb: &[P3], p: &Params) -> Value {
    let mean: Vec<P3> = mb.iter().zip(fb).map(|(a, b)| scale(add(*a, *b), 0.5)).collect();
    let q: Vec<P3> = m.merged(&mean).iter().map(|x| fr.local(*x)).collect();
    let n0 = q.len();
    let normals = m.normals(&q);
    let peak = round_peak();
    let mut out = Vec::new();
    for (key, side) in [("L", "left"), ("R", "right")] {
        let ed = &lids["eyes"][key];
        let ring: Vec<usize> = usizes(&ed["eyeball_centre_vertices"]).into_iter().map(|v| m.group[v]).collect();
        let c = scale(ring.iter().fold([0.0; 3], |s, &g| add(s, q[g])), 1.0 / ring.len() as f64);
        let mx = if ed["temple_is_plus_x"].as_bool().unwrap() { 1.0 } else { -1.0 };
        let mirror = |d: P3| [d[0] * mx, d[1], d[2]];
        let ang = |g: usize| {
            let d = mirror(sub(q[g], c));
            [d[0].atan2(d[2]), d[1].atan2(d[0].hypot(d[2])), norm(d)]
        };
        let edge: Vec<usize> = usizes(&ed["edge"]).into_iter().map(|v| m.group[v]).collect();
        let upper: Vec<bool> = ed["lid"].as_array().unwrap().iter().map(|l| l.as_str() == Some("upper")).collect();
        let (gi, go) = (m.group[ed["inner_corner"].as_u64().unwrap() as usize], m.group[ed["outer_corner"].as_u64().unwrap() as usize]);
        let (ai, ao) = (ang(gi), ang(go));
        let r = edge.iter().map(|&g| ang(g)[2]).sum::<f64>() / edge.len() as f64;
        // each slider's push of each edge vertex, in head-frame mm per unit
        let mut push = vec![vec![[0.0; 3]; edge.len()]; 12];
        let mut share_t = vec![0.0; edge.len()];
        for (e, &g) in edge.iter().enumerate() {
            let [th, ph, rv] = ang(g);
            let t = ((th - ai[0]) / (ao[0] - ai[0])).clamp(0.0, 1.0);
            share_t[e] = t;
            let sign = if g == gi || g == go { 0.0 } else if upper[e] { 1.0 } else { -1.0 };
            let basis = |k: usize| match p.lid_bump {
                // a smooth bump at a quarter, a half or three quarters of the way, 0 at both corners
                Some(w) => {
                    let c = 0.25 * (k + 1) as f64;
                    let b = |x: f64| (std::f64::consts::PI * x).sin() * (-((x - c) / w).powi(2)).exp();
                    b(t) / b(c)
                }
                None => {
                    let mut h = [0.0; 3];
                    h[k] = 1.0;
                    lid(&h, t)
                }
            };
            // (round, up) per unit of each slider, in radians: 1 mm round the eyeball is 1 / r
            let mut da = [[0.0; 2]; 12];
            da[0] = [(t - 0.5) / r, 0.0];
            da[1] = [t / r, 0.0];
            da[2] = [0.0, t / r];
            da[3] = [0.0, (1.0 - t) / r];
            for k in 0..3 {
                if g != gi && g != go {
                    da[if upper[e] { 4 + k } else { 7 + k }] = [0.0, basis(k) / r];
                }
            }
            da[10] = [0.0, sign * round(t) / peak / r];
            da[11] = [0.0, sign * round(1.0 - t) / peak / r];
            let d_th = [th.cos() * ph.cos(), 0.0, -th.sin() * ph.cos()];
            let d_ph = [-th.sin() * ph.sin(), ph.cos(), -th.cos() * ph.sin()];
            for k in 0..12 {
                push[k][e] = mirror(scale(add(scale(d_th, da[k][0]), scale(d_ph, da[k][1])), rv));
            }
            if p.width_sideways {
                push[0][e] = mirror([t - 0.5, 0.0, 0.0]);
            }
        }
        // the lid: the skin within reach of the edge along the skin, but the eyeball
        let (dist, src) = along(m, &q, &edge);
        if !p.tangent.is_empty() {
            let mut nsum = vec![[0.0; 3]; edge.len()];
            for g in 0..n0 {
                if dist[g] > p.tangent_mm[0] && dist[g] < p.tangent_mm[1] && !ring.contains(&g) {
                    if let Some(e) = edge.iter().position(|&x| x == src[g]) {
                        nsum[e] = add(nsum[e], normals[g]);
                    }
                }
            }
            for (k, name) in NAMES.iter().enumerate().take(12) {
                if !p.tangent.iter().any(|t| t == name) {
                    continue;
                }
                for e in 0..edge.len() {
                    let nv = if norm(nsum[e]) > 1e-9 { scale(nsum[e], 1.0 / norm(nsum[e])) } else { normals[edge[e]] };
                    let pm = push[k][e];
                    push[k][e] = sub(pm, scale(nv, dot(pm, nv)));
                }
            }
        }
        let is_upper = |g: usize| edge.iter().position(|&x| x == g).map_or(false, |e| upper[e]);
        // the lid's push for a reach (above the eye, below it): the edge's and the carried skin's push (`known`), the free skin's column
        // (`col`) and the free skin's push per slider and axis
        let fill = |reach: [f64; 2], carry: f64, carry_upper: f64| {
        let mut known: Vec<Option<usize>> = vec![None; n0];
        let mut free = Vec::new();
        let mut col = vec![usize::MAX; n0];
        for g in 0..n0 {
            if let Some(e) = edge.iter().position(|&x| x == g) {
                known[g] = Some(e);
            } else if !ring.contains(&g) && dist[g] < if is_upper(src[g]) { carry_upper } else { carry } {
                known[g] = edge.iter().position(|&x| x == src[g]);
            } else if !ring.contains(&g) && dist[g] < reach[if is_upper(src[g]) { 0 } else { 1 }] {
                col[g] = free.len();
                free.push(g);
            }
        }
        let n = free.len();
        let rows: Vec<usize> = (0..n0).filter(|&g| col[g] != usize::MAX || ((known[g].is_none()) && m.nb[g].iter().any(|&j| col[j] != usize::MAX))).collect();
        let mut a = nalgebra::DMatrix::<f64>::zeros(n, n);
        let mut b = nalgebra::DMatrix::<f64>::zeros(n, 36);
        for &i in &rows {
            let w = 1.0 / m.nb[i].len() as f64;
            let mut row: Vec<(usize, f64)> = Vec::new();
            // the known part of the row, per slider and axis
            let mut cst = [[0.0; 3]; 12];
            let mut take = |j: usize, x: f64, row: &mut Vec<(usize, f64)>| {
                if col[j] != usize::MAX {
                    row.push((col[j], x));
                } else if let Some(e) = known[j] {
                    for k in 0..12 {
                        cst[k] = add(cst[k], scale(push[k][e], x));
                    }
                }
            };
            take(i, 1.0, &mut row);
            for &j in &m.nb[i] {
                take(j, -w, &mut row);
            }
            for &(r1, x) in &row {
                for &(r2, y) in &row {
                    a[(r1, r2)] += x * y;
                }
                for k in 0..12 {
                    for ax in 0..3 {
                        b[(r1, 3 * k + ax)] -= x * cst[k][ax];
                    }
                }
            }
        }
        let d = a.cholesky().expect("the lid's system").solve(&b);
        (known, col, d)
        };
        let carry_upper = p.carry_upper_mm.unwrap_or(p.carry_mm);
        let near = fill(p.reach_mm, p.carry_mm, carry_upper);
        let grouped: Vec<_> = p
            .groups
            .iter()
            .map(|gr| {
                let carry = gr.carry_mm.unwrap_or(p.carry_mm);
                fill(gr.reach_mm.unwrap_or(p.reach_mm), carry, gr.carry_upper_mm.or(gr.carry_mm.map(|_| carry)).unwrap_or(carry_upper))
            })
            .collect();
        let to_world = |v: P3| -> P3 {
            let o = fr.world([0.0; 3]);
            sub(fr.world(v), o)
        };
        let mut sl = Vec::new();
        for k in 0..12 {
            let (known, col, d) = p.groups.iter().position(|gr| gr.sliders.iter().any(|c| c == NAMES[k])).map_or(&near, |i| &grouped[i]);
            let mut vertices = Vec::new();
            let mut moves = Vec::new();
            for v in 0..m.group.len() {
                let g = m.group[v];
                let mv = if let Some(e) = known[g] {
                    push[k][e]
                } else if col[g] != usize::MAX {
                    [d[(col[g], 3 * k)], d[(col[g], 3 * k + 1)], d[(col[g], 3 * k + 2)]]
                } else {
                    continue;
                };
                if norm(mv) > 1e-9 {
                    vertices.push(v);
                    moves.extend(to_world(mv));
                }
            }
            sl.push((NAMES[k], vertices, moves));
        }
        // under-eye fullness: forward along the normal, by the distance along the skin from the lower lid's edge
        let lower: Vec<usize> = edge.iter().zip(&upper).filter(|(_, u)| !**u).map(|(g, _)| *g).collect();
        let (dl, _) = along(m, &q, &lower);
        let [f0, f1, f2] = p.fullness.mm;
        let low_y = lower.iter().map(|&g| q[g][1]).fold(f64::MAX, f64::min);
        let (x0, x1) = lower.iter().fold((f64::MAX, f64::MIN), |(a, b), &g| (a.min(q[g][0]), b.max(q[g][0])));
        let mut vertices = Vec::new();
        let mut moves = Vec::new();
        for v in 0..m.group.len() {
            let g = m.group[v];
            let x = q[g];
            if dl[g] <= f0 || dl[g] >= f2 || x[1] > low_y || x[2] < c[2] || ring.contains(&g) || edge.contains(&g) || !m.skin[v] {
                continue;
            }
            let rise = ((dl[g] - f0) / (f1 - f0)).clamp(0.0, 1.0);
            let fall = ((f2 - dl[g]) / (f2 - f1)).clamp(0.0, 1.0);
            // and fading past the opening's ends
            let past = ((x0 - x[0]).max(x[0] - x1).max(0.0) / 4.0).min(1.0);
            let s = |u: f64| u * u * (3.0 - 2.0 * u);
            let w = s(rise) * s(fall) * (1.0 - s(past));
            if w > 1e-6 {
                vertices.push(v);
                let nv = if normals[g][2] < 0.0 { scale(normals[g], -1.0) } else { normals[g] };
                moves.extend(to_world(scale(nv, w)));
            }
        }
        sl.push((NAMES[12], vertices, moves));
        let rings = &head_eyes::lid_close::Rings::both()[usize::from(key == "R")];
        if let Some(sm) = &p.smooth {
            // the lid's margin, from the edge on the eyeball to the front edge, is the opening's outline and stays as it is
            let margin: Vec<usize> = (0..=head_eyes::lid_close::MARGIN).flat_map(|k| rings.at[k].iter().flatten().copied()).collect();
            let upper_edge: Vec<usize> = edge.iter().zip(&upper).filter(|(_, u)| **u).map(|(g, _)| *g).collect();
            // measured from the upper lid's front edge, so that the smoothing starts from nothing where the margin stops
            let front: Vec<usize> = (0..rings.upper.len()).filter(|&s| rings.upper[s]).map(|s| m.group[rings.at[head_eyes::lid_close::MARGIN][s][0]]).collect();
            let (du, _) = along(m, &q, &front);
            let top_y = upper_edge.iter().map(|&g| q[g][1]).fold(f64::MAX, f64::min);
            let mut sq = q.clone();
            for _ in 0..sm.rounds {
                let prev = sq.clone();
                for (i, x) in sq.iter_mut().enumerate() {
                    let nb = &m.nb[i];
                    let mean = scale(nb.iter().fold([0.0; 3], |a, &j| add(a, prev[j])), 1.0 / nb.len() as f64);
                    *x = scale(add(prev[i], mean), 0.5);
                }
            }
            let [a0, a1, a2] = sm.mm;
            let mut vertices = Vec::new();
            let mut moves = Vec::new();
            for v in 0..m.group.len() {
                let g = m.group[v];
                if du[g] >= a2 || q[g][1] < top_y || q[g][2] < c[2] || ring.contains(&g) || edge.contains(&g) || margin.contains(&v) || !m.skin[v] {
                    continue;
                }
                let st = |u: f64| u * u * (3.0 - 2.0 * u);
                let w = st(((du[g] - a0) / (a1 - a0).max(1e-9)).clamp(0.0, 1.0).max(if a0 <= 0.0 { 1.0 } else { 0.0 })) * st(((a2 - du[g]) / (a2 - a1)).clamp(0.0, 1.0));
                if w > 1e-6 {
                    vertices.push(v);
                    moves.extend(to_world(scale(sub(sq[g], q[g]), w)));
                }
            }
            sl.push((NAMES[13], vertices, moves));
        }
        if let Some([d0, d1]) = p.depth {
            for (name, want_upper) in [(NAMES[14], true), (NAMES[15], false)] {
                let mut vertices = Vec::new();
                let mut moves = Vec::new();
                for v in 0..m.group.len() {
                    let g = m.group[v];
                    if dist[g] >= d1 || ring.contains(&g) || src[g] == usize::MAX {
                        continue;
                    }
                    let e = edge.iter().position(|&x| x == src[g]).unwrap();
                    // nothing at the corners, where straight out from the eyeball points along the face, fully from `depth_corner` of the way
                    let k = (share_t[e].min(1.0 - share_t[e]) / p.depth_corner.unwrap_or(0.25)).clamp(0.0, 1.0);
                    let share = if is_upper(src[g]) == want_upper && src[g] != gi && src[g] != go { k * k * (3.0 - 2.0 * k) } else { 0.0 };
                    let u = ((d1 - dist[g]) / (d1 - d0)).clamp(0.0, 1.0);
                    let w = share * u * u * (3.0 - 2.0 * u);
                    if w > 1e-6 {
                        vertices.push(v);
                        moves.extend(to_world(scale(sub(q[g], c), w / norm(sub(q[g], c)))));
                    }
                }
                sl.push((name, vertices, moves));
            }
        }
        let sl: Vec<(&str, Vec<usize>, Vec<f64>)> = sl.into_iter().map(|(name, vertices, moves)| {
            let (vertices, moves) = lining_with_edge(rings, &vertices, &moves);
            (name, vertices, moves)
        }).collect();
        for (name, vertices, moves) in sl {
            let [lo, hi] = p.ranges.get(name).copied().unwrap_or([-3.0, 3.0]);
            let hint = HINTS[NAMES.iter().position(|n| *n == name).unwrap()].replace("{f0}", &p.fullness.mm[0].to_string()).replace("{f2}", &p.fullness.mm[2].to_string());
            let hint = if p.width_sideways && name == "Eye width" { "Moves both corners away from each other, seen from the front, each by half the value. In mm.".to_string() } else { hint };
            out.push(json!({
                "name": format!("{name} ({side})"), "kind": "shape", "zone": "eyes", "unit": "mm", "low": lo, "high": hi, "ridge": p.ridge,
                "hint": hint, "keys": [], "vertices": vertices, "moves": moves,
            }));
        }
    }
    json!({ "vertex_count": m.group.len(), "fields": {}, "sliders": out })
}
