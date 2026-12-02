//! The stylized lash: one band per eye that grows out of the front edge of the head's own upper lid (`lid_close`), generated from
//! nine sliders.
//!
//! Everything is in the eye's frame (`lid`): mm, the origin at the eyeball's centre, x toward the temple, y up and z forward.
//!
//! 1. The edge (`Edge`) is read once per head shape: the front of the upper lid's edge (ring `MARGIN`) from the inner corner to the
//!    outer one, every `STEP` mm, with the weight the lid bone has there, and the depth of the front-most skin round the eye.
//! 2. The guide is the part of the edge from Inner start toward the outer corner. With a wing, it leaves the edge up to `WING_LEAVES`
//!    mm before the corner, turns up evenly by Wing lift as seen from the front, and ends Wing length past the corner across
//!    the face. A short wing turns up less than Wing lift, so that it never bends tighter than `WING_TIGHTEST` mm. Its depth eases
//!    from the edge's onto the skin's.
//! 3. A cross-section is carried along the guide: a rounded slab, Protrusion long and Thickness tall. Ends shortens it toward the
//!    band's two ends, Inner taper and Outer taper make it thinner toward each end on its own, and Curl bends it evenly from its root to its front edge. At Tilt 0 it points straight out of the face, and Tilt turns it up. Its root lies on the lid's edge. No point of it
//!    lies more than `SINK` mm behind the front-most skin: where the skin comes forward above the edge, the section comes forward
//!    with it.
//! 4. Each end closes in a round cap: over the section's half size, the section shrinks round its centre as a ball's slices do, so the
//!    band reads as a capsule from above.
//! 5. Each section stands upright, in the plane through the front that is square to the guide seen from the front, like the slices of a
//!    loaf. Where the guide bends tightly seen from the front, the section shrinks so that no two sections meet: no point of a section
//!    lies further toward the bend's centre than `BEND` of the bend's radius.
//! 6. Each ring of the band hangs from the lid bone like the edge where it grows, so the band closes with the lid and has no hinge of
//!    its own. The edge goes on past the lower lid and tucks in behind it, where a band would pass behind the lower lid's skin, so the
//!    band takes a little less of the bone's turn: closed, no part of it goes below the lower lid's edge.
//! 6b. As the lid closes, the band gets shorter toward its root (`Lash::shut`). Open, it is exactly as the sliders shape it. Fully
//!    closed, each section is at most `SHUT_LINE` mm tall seen from the front, a thin line along the closed lid's edge, like lashes
//!    flattened against the lower ones. Each section shrinks evenly toward its root, the middle of its inner end on the lid's edge,
//!    by the share of the turn the lid has made. So a thick band, or one tilted down, never passes through the lower lid.
//! 7. Between the corners, a section that would come within `CLEAR` mm of the eyeball, open or at any step of the closing turn, is
//!    pushed out of the lid until it clears it.
//!
//! 8. Each vertex carries its place on the strands (`Lash::strands`): how far along the band it lies and how far from the root toward
//!    the free edge, for the renderer's strand detail and fringe.
//! 9. The skirt (`Skirt`) is a strip that lies on the lid's skin just above the band's root, `SKIRT` mm tall, for the renderer's soft
//!    dark blend where the band meets the skin. It hangs from the lid bone like the edge.
//!
//! The number of sections follows the guide's length, one every `STEP` mm. A Thickness under `LEAST` builds no band.

use crate::lid::{V3, turn};
use crate::lid::CLIP_TURN_DEG;
use crate::lid_close::{MARGIN, Rig, Rings, height_at, lower_edge, upper_edge};
use crate::upper_lid::Skin;

pub const COUNT: usize = 10;

/// Each slider's name, its plain description, its range and its value on a new head.
pub const SLIDERS: [(&str, &str, f64, f64, f64); COUNT] = [
    ("Thickness", "How tall the lash band is, in mm. At 0 there is no lash.", 0.0, 6.0, 1.0),
    ("Protrusion", "How far the middle of the lash band sticks out from the lid's edge, in mm.", 0.2, 12.0, 1.5),
    ("Ends", "How far the two ends of the lash band stick out, as a share of its middle: 1 is even, like a capsule seen from above, and 0 comes to a point at each end, like a wedge.", 0.0, 1.0, 1.0),
    ("Tilt", "Which way the lash band points, from straight out of the face (0 degrees) to turned up (70 degrees).", -20.0, 70.0, 20.0),
    ("Curl", "How much the lash band bends between the lid and its front edge, in degrees: above 0 the front edge curls up, below 0 it curls down.", -45.0, 90.0, 0.0),
    ("Inner taper", "How much the lash band thins toward its inner end: at 0 it keeps its whole thickness, at 1 it ends at a fifth of it.", 0.0, 1.0, 0.5),
    ("Outer taper", "How much the lash band thins toward its outer end: at 0 it keeps its whole thickness, at 1 it ends at a fifth of it.", 0.0, 1.0, 0.0),
    ("Wing length", "How far the lash band runs on past the outer corner of the eye, in mm.", 0.0, 10.0, 2.0),
    ("Wing lift", "How much the part past the outer corner turns up, in degrees.", 0.0, 100.0, 15.0),
    ("Inner start", "How far from the inner corner the lash band begins, as a share of the lid's edge.", 0.0, 0.5, 0.1),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sliders {
    pub thickness: f64,
    pub protrusion: f64,
    pub ends: f64,
    pub tilt: f64,
    pub curl: f64,
    pub inner_taper: f64,
    pub outer_taper: f64,
    pub wing: f64,
    pub lift: f64,
    pub start: f64,
}

impl Default for Sliders {
    fn default() -> Sliders {
        Sliders::from_values(&SLIDERS.map(|s| s.4))
    }
}

impl Sliders {
    pub fn values(&self) -> [f64; COUNT] {
        [self.thickness, self.protrusion, self.ends, self.tilt, self.curl, self.inner_taper, self.outer_taper, self.wing, self.lift, self.start]
    }

    /// The sliders from their values, each held in its range. A missing or broken value takes the slider's value on a new head.
    pub fn from_values(v: &[f64]) -> Sliders {
        let at = |k: usize| v.get(k).copied().filter(|x| x.is_finite()).unwrap_or(SLIDERS[k].4).clamp(SLIDERS[k].2, SLIDERS[k].3);
        Sliders { thickness: at(0), protrusion: at(1), ends: at(2), tilt: at(3), curl: at(4), inner_taper: at(5), outer_taper: at(6), wing: at(7), lift: at(8), start: at(9) }
    }
}

/// A curled slab's inner side keeps at least this share of the bend's radius, so that it never folds over itself.
const CURL_ROOM: f64 = 0.8;
/// The spacing of the edge's samples and of the band's sections, in mm.
const STEP: f64 = 0.25;
/// How many points each section has.
const SECTION: usize = 24;
/// The section's outline is |x|^POWER + |y|^POWER = 1: a slab with round corners.
const POWER: f64 = 4.0;
/// How deep the section's root sinks into the skin at most, in mm, and at most what share of the section's own depth.
const SINK: f64 = 0.3;
const SINK_SHARE: f64 = 0.25;
/// The furthest a section's point may lie toward the centre of the guide's bend, as a share of the bend's radius.
const BEND: f64 = 0.6;
/// Over how many mm along the guide the bend is read, and over how many mm the sections' shrinking for it is spread.
const BEND_OVER: f64 = 0.5;
const BEND_SPREAD: f64 = 1.0;
/// Over how many mm the edge, the way up the lid and the guide are smoothed.
const SMOOTH: f64 = 1.0;
/// How far in front of the eyeball the band stands between the corners, in mm, checked at this many steps of the closing turn.
const CLEAR: f64 = 0.2;
const TURN_STEPS: usize = 6;
/// Closed, each point of a section stays at least this share of its open way ahead of the same point of the section before it, and
/// the weights are moved toward each other over at most this many passes.
const AHEAD: f64 = 0.15;
const UNTANGLE_PASSES: usize = 400;
/// Over how many mm on each side the band's weights on the lid bone are spread: the edge's weights fall to nothing within a few mm
/// of each corner, which would twist a thick band.
const WEIGHT_SPREAD: f64 = 3.0;
/// The wing leaves the edge this far before the outer corner at most, in mm, and never further than the wing is long: the edge dives
/// into the corner, and a wing carried on from there hooks.
const WING_LEAVES: f64 = 3.0;
/// How far in front of the skin the wing's guide runs, in mm, and over how many mm of the wing its depth eases from the edge's onto
/// the skin's.
const WING_ABOVE: f64 = 0.2;
const WING_SETTLE: f64 = 2.0;
/// The wing's tightest bend radius seen from the front, in mm.
const WING_TIGHTEST: f64 = 2.0;
/// The least the wing goes across the face per mm of its length, so that a wing that sets off steeply still ends.
const WING_LEAST_ACROSS: f64 = 0.3;
/// A section is at least this tall, in mm: a sheet much thinner than it is deep folds through itself as it closes.
const THINNEST_MM: f64 = 0.3;
/// A section is at least this share of its height deep: a fin much taller than it is deep folds through itself as it closes.
const DEEPEST_SHARE: f64 = 0.2;
/// At Inner taper or Outer taper 1, that end is this share of the Thickness.
const THINNEST: f64 = 0.2;
/// The skirt's height above the band's root on the lid's skin, and how far it sits in front of the skin, in mm.
const SKIRT: f64 = 1.2;
const SKIRT_LIFT: f64 = 0.04;
const SKIRT_ROWS: usize = 4;
/// Fully closed, a section is at most this tall seen from the front, in mm.
const SHUT_LINE: f64 = 0.3;
/// A Thickness under this builds no band, in mm.
pub const LEAST: f64 = 0.05;
/// The skin round the eye is read every `GRID` mm, from `GRID_FROM` mm past the edge's lowest and leftmost point to `GRID_TO` mm past
/// its highest and rightmost one, across and up.
const GRID: f64 = 0.5;
const GRID_FROM: [f64; 2] = [-4.0, -8.0];
const GRID_TO: [f64; 2] = [14.0, 14.0];

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn unit(a: V3) -> Option<V3> {
    let n = dot(a, a).sqrt();
    (n > 1e-9).then(|| scale(a, 1.0 / n))
}

/// `v` smoothed `passes` times over `reach` samples on each side, with its two ends held.
fn smoothed<T: Copy>(v: &[T], reach: usize, passes: usize, mix: impl Fn(&[T]) -> T) -> Vec<T> {
    let mut out = v.to_vec();
    if v.len() < 3 || reach == 0 {
        return out;
    }
    for _ in 0..passes {
        let before = out.clone();
        for i in 1..v.len() - 1 {
            // the window shrinks near the ends so that it stays centred on the sample
            let r = reach.min(i).min(v.len() - 1 - i);
            out[i] = mix(&before[i - r..=i + r]);
        }
    }
    out
}

fn mean3(w: &[V3]) -> V3 {
    scale(w.iter().fold([0.0; 3], |a, b| add(a, *b)), 1.0 / w.len() as f64)
}

/// The front of one eye's upper lid edge, read once per head shape.
#[derive(Clone, Debug)]
pub struct Edge {
    /// Every `STEP` mm from the inner corner to the outer one: the place and the lid bone's weight.
    pub points: Vec<V3>,
    weights: Vec<f64>,
    /// The front-most skin's depth round the eye, every `GRID` mm from `grid_at`, row after row up.
    skin: Vec<Option<f64>>,
    grid_at: [f64; 2],
    grid_n: [usize; 2],
    /// The lower lid's edge seen from the front (`lid_close::lower_edge`), and the lid bone's hinge.
    lower: Vec<V3>,
    hinge: [f64; 2],
    /// The eyeball's radii across, up and forward.
    radii: V3,
}

impl Edge {
    /// The edge of the eye whose rings are `r`, with `at` a head vertex's place in the eye's frame, `rig` the eye's closing rig and
    /// `skin` the skin round the eye in the eye's frame and `radii` the eyeball's.
    pub fn read(r: &Rings, at: &dyn Fn(usize) -> V3, rig: &Rig, skin: &[[V3; 3]], radii: V3) -> Edge {
        let spokes = upper_edge(r, at);
        let weight: std::collections::HashMap<usize, f64> = rig.weights.iter().copied().collect();
        let feet: Vec<V3> = spokes.iter().map(|&s| at(r.at[MARGIN][s][0])).collect();
        let ws: Vec<f64> = spokes.iter().map(|&s| weight.get(&r.at[MARGIN][s][0]).copied().unwrap_or(0.0)).collect();
        // every STEP mm along the line through the feet
        let mut length = vec![0.0];
        for k in 1..feet.len() {
            length.push(length[k - 1] + dot(sub(feet[k], feet[k - 1]), sub(feet[k], feet[k - 1])).sqrt());
        }
        let total = *length.last().unwrap();
        let count = (total / STEP).round().max(2.0) as usize;
        let (mut points, mut weights) = (Vec::new(), Vec::new());
        for i in 0..=count {
            let l = total * i as f64 / count as f64;
            let k = length.partition_point(|&x| x <= l).clamp(1, feet.len() - 1);
            let t = ((l - length[k - 1]) / (length[k] - length[k - 1]).max(1e-9)).clamp(0.0, 1.0);
            points.push(add(feet[k - 1], scale(sub(feet[k], feet[k - 1]), t)));
            weights.push(ws[k - 1] * (1.0 - t) + ws[k] * t);
        }
        let reach = (SMOOTH / STEP).round() as usize;
        let points = smoothed(&points, reach, 3, mean3);
        let lower = lower_edge(r, at);
        let pivot = [0.0, rig.hinge[0], rig.hinge[1]];
        let weights: Vec<f64> = points
            .iter()
            .zip(&weights)
            .map(|(p, &w)| {
                let down = turn(*p, pivot, CLIP_TURN_DEG)[1] - p[1];
                if down > -1e-6 { w } else { ((height_at(&lower, p[0]) - p[1]) / down).clamp(0.0, w) }
            })
            .collect();
        let spread = (WEIGHT_SPREAD / STEP).round() as usize;
        let weights = smoothed(&weights, spread, 4, |w: &[f64]| w.iter().sum::<f64>() / w.len() as f64);
        let low = points.iter().fold([f64::MAX; 2], |m, p| [m[0].min(p[0]), m[1].min(p[1])]);
        let high = points.iter().fold([f64::MIN; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]);
        let grid_at = [low[0] + GRID_FROM[0], low[1] + GRID_FROM[1]];
        let grid_n = [((high[0] - low[0] + GRID_TO[0] - GRID_FROM[0]) / GRID) as usize + 1, ((high[1] - low[1] + GRID_TO[1] - GRID_FROM[1]) / GRID) as usize + 1];
        let depth = Skin::new(skin);
        let skin = (0..grid_n[1])
            .flat_map(|j| (0..grid_n[0]).map(move |i| (i, j)))
            .map(|(i, j)| depth.depth(grid_at[0] + i as f64 * GRID, grid_at[1] + j as f64 * GRID))
            .collect();
        Edge { points, weights, skin, grid_at, grid_n, lower, hinge: rig.hinge, radii }
    }

    /// The front-most skin's depth at (x, y), when the skin is there.
    fn skin_depth(&self, x: f64, y: f64) -> Option<f64> {
        let fx = (x - self.grid_at[0]) / GRID;
        let fy = (y - self.grid_at[1]) / GRID;
        if fx < 0.0 || fy < 0.0 || fx >= (self.grid_n[0] - 1) as f64 || fy >= (self.grid_n[1] - 1) as f64 {
            return None;
        }
        let (i, j) = (fx as usize, fy as usize);
        let (u, v) = (fx - i as f64, fy - j as f64);
        let at = |i: usize, j: usize| self.skin[j * self.grid_n[0] + i];
        Some(
            at(i, j)? * (1.0 - u) * (1.0 - v) + at(i + 1, j)? * u * (1.0 - v) + at(i, j + 1)? * (1.0 - u) * v + at(i + 1, j + 1)? * u * v,
        )
    }

    /// The edge's place and weight at `k` samples from the inner corner, `k` between two samples.
    fn at(&self, k: f64) -> (V3, f64) {
        let last = self.points.len() - 1;
        let i = (k.floor().max(0.0) as usize).min(last - 1);
        let t = (k - i as f64).clamp(0.0, 1.0);
        let mix = |a: V3, b: V3| add(scale(a, 1.0 - t), scale(b, t));
        (mix(self.points[i], self.points[i + 1]), self.weights[i] * (1.0 - t) + self.weights[i + 1] * t)
    }

    /// The edge's length from corner to corner, in mm.
    pub fn length(&self) -> f64 {
        self.points.windows(2).map(|w| dot(sub(w[1], w[0]), sub(w[1], w[0])).sqrt()).sum()
    }
}

/// One eye's band, in the eye's frame.
#[derive(Clone, Debug, Default)]
pub struct Lash {
    pub positions: Vec<V3>,
    pub triangles: Vec<[u32; 3]>,
    /// Each vertex's weight on the lid bone.
    pub weights: Vec<f64>,
    /// Each vertex's move toward its section's root when the lid is fully closed, added in share of the turn before the turn.
    pub shut: Vec<V3>,
    /// How far along the guide each section lies from the band's inner end, in mm, and its vertices: a closed end has one.
    pub along: Vec<f64>,
    pub rings: Vec<std::ops::Range<usize>>,
    /// Each vertex's place on the strands: mm along the band from its inner end, and 0 at the root to 1 at the free edge.
    pub strands: Vec<[f64; 2]>,
    pub skirt: Skirt,
}

/// The strip on the lid's skin above the band's root.
#[derive(Clone, Debug, Default)]
pub struct Skirt {
    pub positions: Vec<V3>,
    pub triangles: Vec<[u32; 3]>,
    pub weights: Vec<f64>,
    /// 1 at the band's root, 0 at the strip's top edge, and 0 at the band's two ends.
    pub fade: Vec<f64>,
}

/// `positions` with the lid bone turned by `deg` degrees about the hinge `hinge` (`lid_close::Rig::hinge`: the height and the depth
/// from the eyeball's centre), each vertex going its weight of the way, as skinning does.
fn turned(positions: &[V3], weights: &[f64], hinge: [f64; 2], deg: f64) -> Vec<V3> {
    let pivot = [0.0, hinge[0], hinge[1]];
    positions.iter().zip(weights).map(|(&p, &w)| add(p, scale(sub(turn(p, pivot, deg), p), w))).collect()
}

/// The share of its size that each section keeps when the lid is fully closed, so that it is at most `SHUT_LINE` tall seen from the
/// front once its weight of the closing turn has turned it: then the least within `WEIGHT_SPREAD` mm, spread evenly over that reach.
/// Neighbouring sections shrunk by different shares would cut through each other where the band's size changes quickly, at its
/// capped ends.
fn shut_keeps(sections: &[Vec<V3>], weights: &[f64]) -> Vec<f64> {
    let n = sections.len();
    let (s, c) = CLIP_TURN_DEG.to_radians().sin_cos();
    let own: Vec<f64> = (0..n)
        .map(|i| {
            // skinning moves an offset q by (1 - w) q + w turn(q): its height is a q.y - b q.z
            let (a, b) = (1.0 - weights[i] + weights[i] * c, weights[i] * s);
            let (low, high) = sections[i].iter().map(|q| a * q[1] - b * q[2]).fold((f64::MAX, f64::MIN), |m, h| (m.0.min(h), m.1.max(h)));
            if high - low <= SHUT_LINE { 1.0 } else { SHUT_LINE / (high - low) }
        })
        .collect();
    let reach = ((WEIGHT_SPREAD / STEP).round() as usize).max(1);
    let least: Vec<f64> = (0..n).map(|i| own[i.saturating_sub(reach)..=(i + reach).min(n - 1)].iter().copied().fold(1.0, f64::min)).collect();
    smoothed(&least, reach, 2, |k: &[f64]| k.iter().sum::<f64>() / k.len() as f64)
}

/// The moves that shrink the section `pts` to `keep` of its size round its root (point SECTION / 2, the middle of its inner end on the
/// lid's edge) brought `SINK` forward, out of the skin it sinks into. A section shrunk evenly keeps its shape, so it never folds or flattens into a sliver whose faces cross.
fn shut_moves(pts: &[V3], keep: f64) -> Vec<V3> {
    let root = if pts.len() == SECTION { add(pts[SECTION / 2], [0.0, 0.0, SINK]) } else { pts[0] };
    pts.iter().map(|&p| scale(sub(p, root), keep - 1.0)).collect()
}

/// The share of the closing turn that `deg` is.
fn shut_share(deg: f64) -> f64 {
    (deg / CLIP_TURN_DEG).clamp(0.0, 1.0)
}

impl Lash {
    /// The band with the lid bone turned by `deg` degrees about `hinge`, as `turned` does, shortened toward its root by that share of
    /// the closing turn.
    pub fn turned(&self, hinge: [f64; 2], deg: f64) -> Vec<V3> {
        let f = shut_share(deg);
        let moved: Vec<V3> = self.positions.iter().zip(&self.shut).map(|(&p, &m)| add(p, scale(m, f))).collect();
        turned(&moved, &self.weights, hinge, deg)
    }

    /// The normal of each vertex of the band at `positions`, pointing out of the band.
    pub fn normals(&self, positions: &[V3]) -> Vec<V3> {
        let mut n = vec![[0.0; 3]; positions.len()];
        for t in &self.triangles {
            let [a, b, c] = t.map(|i| positions[i as usize]);
            let f = cross(sub(b, a), sub(c, a));
            for &i in t {
                n[i as usize] = add(n[i as usize], f);
            }
        }
        let middle = scale(positions.iter().fold([0.0; 3], |m, p| add(m, *p)), 1.0 / positions.len().max(1) as f64);
        let mut outward = 0.0;
        for r in &self.rings {
            let centre = scale(positions[r.clone()].iter().fold([0.0; 3], |m, p| add(m, *p)), 1.0 / r.len() as f64);
            let centre = if r.len() == 1 { middle } else { centre };
            outward += r.clone().map(|i| dot(n[i], sub(positions[i], centre))).sum::<f64>();
        }
        let sign = if outward < 0.0 { -1.0 } else { 1.0 };
        n.iter().map(|&v| unit(scale(v, sign)).unwrap_or([0.0, 0.0, 1.0])).collect()
    }
}

impl Skirt {
    /// The strip with the lid bone turned by `deg` degrees about `hinge`, as `turned` does.
    pub fn turned(&self, hinge: [f64; 2], deg: f64) -> Vec<V3> {
        turned(&self.positions, &self.weights, hinge, deg)
    }
}

/// The sections' weights on the lid bone, moved toward each other's where a section would not stay `AHEAD` of its open way ahead of
/// the section before it, at any of `TURN_STEPS` steps of the closing turn about `pivot`. `sections` are round `places`.
fn untangled(places: &[V3], sections: &[Vec<V3>], mut weights: Vec<f64>, pivot: V3, keeps: &[f64]) -> Vec<f64> {
    let n = places.len();
    let pts: Vec<Vec<V3>> = (0..n).map(|i| sections[i].iter().map(|q| add(places[i], *q)).collect()).collect();
    // section i at step k of the closing turn with weight w, shortened toward its root
    let closing = |i: usize, k: usize, w: f64| -> Vec<V3> {
        let f = k as f64 / TURN_STEPS as f64;
        let shut = shut_moves(&pts[i], keeps[i]);
        pts[i].iter().zip(&shut).map(|(&p, &m)| { let p = add(p, scale(m, f)); add(p, scale(sub(turn(p, pivot, CLIP_TURN_DEG * f), p), w)) }).collect()
    };
    // the way along the guide seen from the front, square to the sections
    let centre = |ps: &[V3]| { let c = mean3(ps); [c[0], c[1], 0.0] };
    for _ in 0..UNTANGLE_PASSES {
        let mut tangled = false;
        let now: Vec<Vec<Vec<V3>>> = (0..n).map(|i| (1..=TURN_STEPS).map(|k| closing(i, k, weights[i])).collect()).collect();
        for i in 0..n.saturating_sub(1) {
            let Some(d) = unit(sub(centre(&pts[i + 1]), centre(&pts[i]))) else { continue };
            let behind = (0..TURN_STEPS).any(|k| {
                (0..pts[i].len().min(pts[i + 1].len())).any(|j| {
                    let open = dot(sub(pts[i + 1][j], pts[i][j]), d);
                    open > 0.0 && dot(sub(now[i + 1][k][j], now[i][k][j]), d) < AHEAD * open
                })
            });
            if behind {
                tangled = true;
                let mid = 0.5 * (weights[i] + weights[i + 1]);
                weights[i] += 0.5 * (mid - weights[i]);
                weights[i + 1] += 0.5 * (mid - weights[i + 1]);
            }
        }
        if !tangled {
            break;
        }
    }
    weights
}

/// The band of the eye whose edge is `edge`, shaped by `s`.
pub fn build(edge: &Edge, s: &Sliders) -> Lash {
    if s.thickness < LEAST {
        return Lash::default();
    }
    // the guide: the edge from Inner start to the outer corner, then the wing
    let corner_at = (edge.points.len() - 1) as f64;
    let last = if s.wing > STEP { corner_at - s.wing.min(WING_LEAVES) / STEP } else { corner_at };
    let first = (s.start * corner_at).min(last - 1.0);
    let main = (last - first).ceil().max(1.0) as usize;
    let mut guide: Vec<(V3, f64, f64)> = (0..=main)
        .map(|i| {
            let k = first + (last - first) * i as f64 / main as f64;
            let (p, w) = edge.at(k);
            (p, w, i as f64 / main as f64)
        })
        .collect();
    if s.wing > STEP {
        // seen from the front: the wing sets off along the edge and turns up, toward the brow
        let back = 1.0 / STEP;
        let (from, _) = edge.at(last);
        let before = edge.at((last - back).max(0.0)).0;
        let ahead = unit([from[0] - before[0], from[1] - before[1], 0.0]).unwrap_or([1.0, 0.0, 0.0]);
        let up = [-ahead[1], ahead[0], 0.0];
        let reach_past = edge.points.last().unwrap()[0] + s.wing;
        // across the face, a wing of length L turning evenly up by `lift` goes L times this
        let wing_length = |lift: f64| {
            let across = if lift < 1e-6 { ahead[0] } else { ahead[0] * lift.sin() / lift + up[0] * (1.0 - lift.cos()) / lift };
            ((reach_past - from[0]) / across.max(WING_LEAST_ACROSS)).max(STEP)
        };
        // a short wing turns up less, so that it never bends tighter than WING_TIGHTEST
        let mut lift = s.lift.to_radians();
        if wing_length(lift) < WING_TIGHTEST * lift {
            let (mut lo, mut hi) = (0.0, lift);
            for _ in 0..30 {
                let mid = 0.5 * (lo + hi);
                if wing_length(mid) >= WING_TIGHTEST * mid { lo = mid } else { hi = mid }
            }
            lift = lo;
        }
        let length = wing_length(lift);
        let count = (length / STEP).ceil() as usize;
        let (mut p, mut depth) = (from, from[2]);
        for j in 1..=count {
            let turned = lift * (j as f64 - 0.5) / count as f64;
            p = add(p, scale(add(scale(ahead, turned.cos()), scale(up, turned.sin())), length / count as f64));
            // the depth eases from the edge's onto the skin's over WING_SETTLE mm
            if let Some(z) = edge.skin_depth(p[0], p[1]) {
                depth = z + WING_ABOVE;
            }
            let t = (j as f64 * length / count as f64 / WING_SETTLE).min(1.0);
            let t = t * t * (3.0 - 2.0 * t);
            p[2] = from[2] * (1.0 - t) + depth * t;
            // the weights go on falling as the edge's do toward the corner, one sample per section
            guide.push((p, edge.at((last + j as f64).min(corner_at)).1, 1.0));
        }
    }
    let reach = (SMOOTH / STEP).round() as usize;
    let places = smoothed(&guide.iter().map(|g| g.0).collect::<Vec<_>>(), reach, 2, mean3);
    let n = places.len();
    // each section stands upright in the plane through the front and square to the guide seen from the front, like the slices of a
    // loaf: the guide's depth never turns one slice into the next
    let along_at = |i: usize| {
        let d = sub(places[(i + 1).min(n - 1)], places[i.saturating_sub(1)]);
        unit([d[0], d[1], 0.0]).unwrap_or([1.0, 0.0, 0.0])
    };
    let ahead: Vec<V3> = (0..n).map(along_at).collect();
    let outs: Vec<V3> = vec![[0.0, 0.0, 1.0]; n];
    let ups: Vec<V3> = (0..n).map(|i| [-ahead[i][1], ahead[i][0], 0.0]).collect();
    let mut length = vec![0.0];
    for i in 1..n {
        length.push(length[i - 1] + dot(sub(places[i], places[i - 1]), sub(places[i], places[i - 1])).sqrt());
    }
    let total = length[n - 1];
    // the outline of a section, round its centre, for half sizes of 1
    let outline: Vec<[f64; 2]> = (0..SECTION)
        .map(|j| {
            let a = std::f64::consts::TAU * j as f64 / SECTION as f64;
            let f = |c: f64| c.signum() * c.abs().powf(2.0 / POWER);
            [f(a.cos()), f(a.sin())]
        })
        .collect();
    let (inner, outer) = (1.0 - (1.0 - THINNEST) * s.inner_taper, 1.0 - (1.0 - THINNEST) * s.outer_taper);
    let taper = |t: f64| inner * 2.0 * (t - 0.5) * (t - 1.0) - 4.0 * t * (t - 1.0) + outer * 2.0 * t * (t - 0.5);
    let (tilt_cos, tilt_sin) = (s.tilt.to_radians().cos(), s.tilt.to_radians().sin());
    let mut sections: Vec<Vec<V3>> = (0..n)
        .map(|i| {
            let t = guide[i].2;
            let tall = (0.5 * s.thickness * taper(t)).max(0.5 * THINNEST_MM);
            let half = [(0.5 * s.protrusion * (s.ends + (1.0 - s.ends) * (1.0 - (2.0 * t - 1.0).powi(2)))).max(DEEPEST_SHARE * tall), tall];
            let a = add(scale(outs[i], tilt_cos), scale(ups[i], tilt_sin));
            let b = add(scale(outs[i], -tilt_sin), scale(ups[i], tilt_cos));
            // the slab's middle line bends evenly by Curl from its root to its front edge; its inner side keeps CURL_ROOM of its radius
            let deep = 2.0 * half[0];
            let most = if half[1] > 1e-9 { CURL_ROOM / half[1] } else { f64::MAX };
            let bend = (s.curl.to_radians() / deep.max(1e-9)).clamp(-most, most);
            let on = |o: &[f64; 2]| -> V3 {
                let (along, across) = (half[0] * (1.0 + o[0]), half[1] * o[1]);
                let turned = bend * along;
                let (mid_a, mid_b) = if bend.abs() < 1e-9 { (along, 0.0) } else { (turned.sin() / bend, (1.0 - turned.cos()) / bend) };
                add(scale(a, mid_a - across * turned.sin()), scale(b, mid_b + across * turned.cos()))
            };
            let mut pts: Vec<V3> = outline.iter().map(on).collect();
            let centre = scale(pts.iter().fold([0.0; 3], |m, q| add(m, *q)), 1.0 / pts.len() as f64);
            // the root sinks at most SINK into the skin
            let depths: Vec<f64> = pts.iter().map(|q| dot(*q, outs[i])).collect();
            let (low, high) = depths.iter().fold((f64::MAX, f64::MIN), |m, &d| (m.0.min(d), m.1.max(d)));
            let shift = scale(outs[i], -SINK.min(SINK_SHARE * (high - low)) - low);
            let centre = add(centre, shift);
            // a round cap at each end
            let cap = half[0].max(half[1]).min(0.5 * total).max(1e-9);
            let end = length[i].min(total - length[i]).min(cap);
            let shrink = (1.0 - (1.0 - end / cap).powi(2)).max(0.0).sqrt();
            for q in &mut pts {
                *q = add(centre, scale(sub(add(*q, shift), centre), shrink));
            }
            pts
        })
        .collect();
    // closed, no part of a section goes below the lower lid's edge: it would pass behind the lower lid
    let pivot = [0.0, edge.hinge[0], edge.hinge[1]];
    let keeps = shut_keeps(&sections, &guide.iter().map(|g| g.1).collect::<Vec<_>>());
    let lowest = |i: usize, w: f64| {
        let pts: Vec<V3> = sections[i].iter().map(|q| add(places[i], *q)).collect();
        let shut = shut_moves(&pts, keeps[i]);
        pts.iter()
            .zip(&shut)
            .map(|(&p, &m)| { let p = add(p, m); p[1] + w * (turn(p, pivot, CLIP_TURN_DEG)[1] - p[1]) - height_at(&edge.lower, p[0]) })
            .fold(f64::MAX, f64::min)
    };
    let held: Vec<f64> = (0..n)
        .map(|i| {
            let w = guide[i].1;
            if lowest(i, w) >= 0.0 || lowest(i, 0.0) < 0.0 {
                return w;
            }
            let (mut lo, mut hi) = (0.0, w);
            for _ in 0..20 {
                let mid = 0.5 * (lo + hi);
                if lowest(i, mid) >= 0.0 { lo = mid } else { hi = mid }
            }
            lo
        })
        .collect();
    let weights = smoothed(&held, ((WEIGHT_SPREAD / STEP).round() as usize).max(1), 4, |w: &[f64]| w.iter().sum::<f64>() / w.len() as f64);
    // no point of a section lies more than SINK behind the front-most skin: where the skin comes forward above the edge, or in front of
    // the wing, the section comes forward with it
    let spread = ((BEND_SPREAD / STEP).round() as usize).max(1);
    let lifted: Vec<f64> = (0..n)
        .map(|i| {
            sections[i]
                .iter()
                .filter_map(|q| {
                    let p = add(places[i], *q);
                    Some(edge.skin_depth(p[0], p[1])? - SINK - p[2])
                })
                .fold(0.0, f64::max)
        })
        .collect();
    let most: Vec<f64> = (0..n).map(|i| lifted[i.saturating_sub(spread)..=(i + spread).min(n - 1)].iter().copied().fold(0.0, f64::max)).collect();
    for i in 0..n {
        let w = &most[i.saturating_sub(spread)..=(i + spread).min(n - 1)];
        let by = w.iter().sum::<f64>() / w.len() as f64;
        for q in sections[i].iter_mut() {
            *q = add(*q, scale(outs[i], by));
        }
    }
    // between the corners, each section stands CLEAR in front of the eyeball, open and at every step of the closing turn
    let r = edge.radii;
    let mean = (r[0] + r[1] + r[2]) / 3.0;
    let span = [edge.points[0][0], edge.points.last().unwrap()[0]];
    let short = |p: V3| ((1.0 + CLEAR / mean) - ((p[0] / r[0]).powi(2) + (p[1] / r[1]).powi(2) + (p[2] / r[2]).powi(2)).sqrt()) * mean;
    let keeps = shut_keeps(&sections, &weights);
    let pushes: Vec<f64> = (0..n)
        .map(|i| {
            if places[i][0] <= span[0] || places[i][0] >= span[1] {
                return 0.0;
            }
            let pts: Vec<V3> = sections[i].iter().map(|q| add(places[i], *q)).collect();
            let shut = shut_moves(&pts, keeps[i]);
            let mut push = 0.0;
            for _ in 0..6 {
                let most = (0..=TURN_STEPS)
                    .flat_map(|k| {
                        let f = k as f64 / TURN_STEPS as f64;
                        sections[i].iter().zip(&shut).map(move |(q, m)| (f, add(*q, scale(*m, f))))
                    })
                    .map(|(f, q)| {
                        let p = add(places[i], add(q, scale(outs[i], push)));
                        short(add(p, scale(sub(turn(p, pivot, CLIP_TURN_DEG), p), weights[i] * f)))
                    })
                    .fold(0.0, f64::max);
                if most <= 1e-4 {
                    break;
                }
                push += most;
            }
            push
        })
        .collect();
    let most: Vec<f64> = (0..n).map(|i| pushes[i.saturating_sub(spread)..=(i + spread).min(n - 1)].iter().copied().fold(0.0, f64::max)).collect();
    let pushes: Vec<f64> = (0..n)
        .map(|i| {
            let w = &most[i.saturating_sub(spread)..=(i + spread).min(n - 1)];
            w.iter().sum::<f64>() / w.len() as f64
        })
        .collect();
    for i in 0..n {
        for q in sections[i].iter_mut() {
            *q = add(*q, scale(outs[i], pushes[i]));
        }
    }
    // where the guide bends, the sections shrink toward it
    let over = ((BEND_OVER / STEP).round() as usize).max(1);
    let fits: Vec<f64> = (0..n)
        .map(|i| {
            let (i0, i1) = (i.saturating_sub(over), (i + over).min(n - 1));
            if i1 <= i0 || length[i1] - length[i0] < 1e-6 {
                return 1.0;
            }
            let flat = |a: V3, b: V3| (a[0] - b[0]).hypot(a[1] - b[1]);
            let run: f64 = (i0..i1).map(|k| flat(places[k + 1], places[k])).sum();
            if run < 1e-6 {
                return 1.0;
            }
            let bend = scale(sub(ahead[i1], ahead[i0]), 1.0 / run);
            let most = sections[i].iter().map(|q| dot(*q, bend)).fold(0.0, f64::max);
            if most > BEND { BEND / most } else { 1.0 }
        })
        .collect();
    let spread = ((BEND_SPREAD / STEP).round() as usize).max(1);
    let least: Vec<f64> = (0..n).map(|i| fits[i.saturating_sub(spread)..=(i + spread).min(n - 1)].iter().copied().fold(1.0, f64::min)).collect();
    let fits: Vec<f64> = (0..n)
        .map(|i| {
            let w = &least[i.saturating_sub(spread)..=(i + spread).min(n - 1)];
            w.iter().sum::<f64>() / w.len() as f64
        })
        .collect();
    for (pts, f) in sections.iter_mut().zip(&fits) {
        for q in pts.iter_mut() {
            *q = scale(*q, *f);
        }
    }
    // closed and at every step of the closing turn, each section stays ahead of the one before it: where the two take different
    // shares of the turn they would pass through each other, so their weights move toward each other until they do not
    let weights = untangled(&places, &sections, weights.clone(), pivot, &shut_keeps(&sections, &weights));
    let keeps = shut_keeps(&sections, &weights);
    // the mesh: one ring per section, an end that has shrunk to nothing is one point
    let mut out = Lash { along: length.clone(), ..Lash::default() };
    let mut rings: Vec<Vec<u32>> = Vec::new();
    for (i, pts) in sections.iter().enumerate() {
        let size = pts.iter().map(|q| dot(sub(*q, pts[0]), sub(*q, pts[0]))).fold(0.0, f64::max);
        let pts: Vec<V3> = if size < 1e-12 { vec![pts[0]] } else { pts.clone() };
        let shut = shut_moves(&pts, keeps[i]);
        let mut ring = Vec::new();
        out.rings.push(out.positions.len()..out.positions.len() + pts.len());
        for (j, q) in pts.iter().enumerate() {
            ring.push(out.positions.len() as u32);
            out.positions.push(add(places[i], *q));
            out.weights.push(weights[i]);
            out.shut.push(shut[j]);
            out.strands.push([length[i], if pts.len() == 1 { 0.5 } else { 0.5 * (1.0 + outline[j][0]) }]);
        }
        rings.push(ring);
    }
    // the skirt: from the root of each section up the lid's skin, in the front plane, just in front of the skin
    for i in 0..n {
        let root = add(places[i], sections[i][SECTION / 2]);
        let end = (length[i].min(total - length[i]) / SKIRT).min(1.0);
        for k in 0..SKIRT_ROWS {
            let f = k as f64 / (SKIRT_ROWS - 1) as f64;
            let p = add(root, scale(ups[i], SKIRT * f));
            let z = edge.skin_depth(p[0], p[1]).map_or(p[2], |d| d + SKIRT_LIFT);
            out.skirt.positions.push([p[0], p[1], if k == 0 { root[2].max(z) } else { z }]);
            out.skirt.weights.push(guide[i].1);
            out.skirt.fade.push((1.0 - f) * end);
        }
    }
    for i in 1..n {
        for k in 1..SKIRT_ROWS {
            let at = |i: usize, k: usize| (i * SKIRT_ROWS + k) as u32;
            out.skirt.triangles.push([at(i - 1, k - 1), at(i, k - 1), at(i - 1, k)]);
            out.skirt.triangles.push([at(i - 1, k), at(i, k - 1), at(i, k)]);
        }
    }
    for w in rings.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        let at = |r: &Vec<u32>, j: usize| r[if r.len() == 1 { 0 } else { j % SECTION }];
        for j in 0..SECTION {
            for t in [[at(a, j), at(b, j), at(a, j + 1)], [at(a, j + 1), at(b, j), at(b, j + 1)]] {
                if t[0] != t[1] && t[1] != t[2] && t[0] != t[2] {
                    out.triangles.push(t);
                }
            }
        }
    }
    out
}
