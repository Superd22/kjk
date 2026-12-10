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
//! 3b. Open, no point of the band hangs further below the upper lid's edge than `HANG` of the eye opening's tallest height. A section
//!    that would hang further turns up about its root, so that no setting draws a visor over the eye.
//! 4. Each end closes in a round cap: over the section's half size, the section shrinks round its centre as a ball's slices do, so the
//!    band reads as a capsule from above.
//! 5. Each section stands upright, in the plane through the front that is square to the guide seen from the front, like the slices of a
//!    loaf. Where the guide bends tightly seen from the front, the section shrinks so that no two sections meet: no point of a section
//!    lies further toward the bend's centre than `BEND` of the bend's radius. Where neighbouring sections would still run back or
//!    reach into each other's plane, near an end or round the wing, the one further from the end shrinks round its centre.
//! 6. Each ring of the band hangs from the lid bone like the edge where it grows, so the band closes with the lid and has no hinge of
//!    its own. The edge goes on past the lower lid and tucks in behind it, where a band would pass behind the lower lid's skin, so the
//!    band takes a little less of the bone's turn: closed, no part of it goes below the lower lid's edge.
//! 6b. As the lid closes, the band gets shorter toward its root (`Lash::shut`). Open, it is exactly as the sliders shape it. Fully
//!    closed, each section is at most `SHUT_LINE` mm tall seen from the front, a thin line along the closed lid's edge, like lashes
//!    flattened against the lower ones. Each section shrinks evenly toward its root, the middle of its inner end on the lid's edge,
//!    by the share of the turn the lid has made. So a thick band, or one tilted down, never passes through the lower lid. A section
//!    shrunk in a capped end shrinks toward its neighbour's root instead, so that the end closes onto the lid's edge too.
//! 6c. Closed, the wing draws back into the outer corner: past the corner it shortens to `WING_SHUT` of its length, and its sections
//!    shrink with it. The wing's skin hardly closes, and a wing left at its length would lie past the corner as a thin wire.
//! 6d. While the lid closes, each section must lie wholly ahead of the plane of the section before it. Where it would not, the two
//!    sections' weights move toward each other, or the two shrink further when closed. Fully closed, no root lies more than `SINK`
//!    behind the closed skin, the lower lid's included. A section whose root would lie further back comes forward.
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
use crate::lid_close::{MARGIN, Rig, Rings, height_at, lower_edge, lower_rim, upper_edge};
use crate::upper_lid::Skin;

pub mod cards;
pub mod hairs;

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
/// Open, no point of the band hangs further below the upper lid's edge than this share of the eye opening's tallest height: a band that
/// would turns up about its root instead, so that no setting draws a visor over the eye.
const HANG: f64 = 0.3;
/// Open, each point of a section stays at least this far ahead of the same point of the section before it, in mm, and a section that
/// does not shrinks to this share of its size, over at most this many passes.
const UNFOLD: f64 = 0.01;
const UNFOLD_SHRINK: f64 = 0.95;
const UNFOLD_PASSES: usize = 400;
/// Fully closed, the part of the wing past the outer corner shortens to this share of its length, eased in over this many mm.
const WING_SHUT: f64 = 0.3;
const WING_EASE: f64 = 3.0;
/// Closing, each point of a section stays at least this share of the way between the two centres ahead of the same point of the
/// section before it; a section that does not keeps this share of its closed size, over at most this many passes.
const APART: f64 = 0.3;
const APART_SHRINK: f64 = 0.85;
const APART_PASSES: usize = 200;
/// A Thickness under this builds no band, in mm.
pub const LEAST: f64 = 0.05;
/// The skin round the eye is read every `GRID` mm, from `GRID_FROM` mm past the edge's lowest and leftmost point to `GRID_TO` mm past
/// its highest and rightmost one, across and up.
const GRID: f64 = 0.5;
const GRID_FROM: [f64; 2] = [-4.0, -14.0];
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

/// The front-most depth of some skin seen from the front, on a grid of `FINE` times as many points each way as the edge's.
#[derive(Clone, Debug)]
struct Fine {
    cells: Vec<Option<f64>>,
    at: [f64; 2],
    n: [usize; 2],
}

const FINE: usize = 2;

impl Fine {
    fn new(tris: &[[V3; 3]], at: [f64; 2], grid_n: [usize; 2]) -> Fine {
        let n = grid_n.map(|k| FINE * k);
        let mut cells = vec![None; n[0] * n[1]];
        for t in tris {
            splat(&mut cells, at, n, GRID / FINE as f64, *t);
        }
        Fine { cells, at, n }
    }

    /// The front-most depth at (x, y) and the points one step round it, when the skin is there: a thin fold of skin falls between
    /// the points.
    fn front(&self, x: f64, y: f64) -> Option<f64> {
        let step = GRID / FINE as f64;
        let (i, j) = (((x - self.at[0]) / step).round() as i64, ((y - self.at[1]) / step).round() as i64);
        (j - 1..=j + 1)
            .flat_map(|j| (i - 1..=i + 1).map(move |i| (i, j)))
            .filter(|&(i, j)| i >= 0 && j >= 0 && (i as usize) < self.n[0] && (j as usize) < self.n[1])
            .filter_map(|(i, j)| self.cells[j as usize * self.n[0] + i as usize])
            .reduce(f64::max)
    }
}

/// The triangle `t` drawn onto the grid of `n` points every `step` mm from `at`, keeping the front-most depth at each point. Its
/// corners also count at their nearest points, so that a triangle smaller than the grid's step is not lost.
fn splat(grid: &mut [Option<f64>], at: [f64; 2], n: [usize; 2], step: f64, t: [V3; 3]) {
    let g = t.map(|p| [(p[0] - at[0]) / step, (p[1] - at[1]) / step, p[2]]);
    for q in &g {
        let (i, j) = (q[0].round(), q[1].round());
        if i >= 0.0 && j >= 0.0 && (i as usize) < n[0] && (j as usize) < n[1] {
            let cell = &mut grid[j as usize * n[0] + i as usize];
            *cell = Some(cell.map_or(q[2], |d| d.max(q[2])));
        }
    }
    let [a, b, c] = g;
    let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
    if den.abs() < 1e-12 {
        return;
    }
    let lo = |k: usize| g.iter().map(|q| q[k]).fold(f64::MAX, f64::min).ceil().max(0.0) as usize;
    let hi = |k: usize, m: usize| g.iter().map(|q| q[k]).fold(f64::MIN, f64::max).floor().min(m as f64 - 1.0);
    let (x1, y1) = (hi(0, n[0]), hi(1, n[1]));
    if x1 < 0.0 || y1 < 0.0 {
        return;
    }
    for j in lo(1)..=y1 as usize {
        for i in lo(0)..=x1 as usize {
            let (x, y) = (i as f64, j as f64);
            let w0 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
            let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
            let w2 = 1.0 - w0 - w1;
            if w0 < -1e-9 || w1 < -1e-9 || w2 < -1e-9 {
                continue;
            }
            let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
            let cell = &mut grid[j * n[0] + i];
            *cell = Some(cell.map_or(z, |d| d.max(z)));
        }
    }
}

/// The front of one eye's upper lid edge, read once per head shape.
#[derive(Clone, Debug)]
pub struct Edge {
    /// Every `STEP` mm from the inner corner to the outer one: the place and the lid bone's weight.
    pub points: Vec<V3>,
    weights: Vec<f64>,
    /// The front-most skin's depth round the eye, every `GRID` mm from `grid_at`, row after row up.
    skin: Vec<Option<f64>>,
    /// The front-most skin's depth, open and with the lid fully closed, on finer grids that keep the lid's sharp edge.
    open_fine: Fine,
    shut_fine: Fine,
    /// The front-most skin's depth partway through a blink, for each share of the closing turn (`Edge::with_blink`).
    blink: Vec<(f64, Fine)>,
    grid_at: [f64; 2],
    grid_n: [usize; 2],
    /// The lower lid's edge seen from the front (`lid_close::lower_edge`), and the lid bone's hinge.
    lower: Vec<V3>,
    hinge: [f64; 2],
    /// The eyeball's radii across, up and forward.
    radii: V3,
    /// The upper and lower lids' rims from the inner corner to the outer one: each head vertex, its place and its weight on the lid bone.
    upper_rim: Vec<(usize, V3, f64)>,
    lower_rim: Vec<(usize, V3, f64)>,
}

/// A point glued to the skin: on the mesh's edge between two head vertices, a share of the way from the first to the second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Glue {
    pub from: usize,
    pub to: usize,
    pub share: f64,
}

impl Edge {
    /// The edge of the eye whose rings are `r`, with `at` a head vertex's place in the eye's frame, `rig` the eye's closing rig,
    /// `skin` the skin round the eye in the eye's frame, `shut` the same skin with the lid fully closed, and `radii` the eyeball's.
    pub fn read(r: &Rings, at: &dyn Fn(usize) -> V3, rig: &Rig, skin: &[[V3; 3]], shut: &[[V3; 3]], radii: V3) -> Edge {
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
        let open_fine = Fine::new(skin, grid_at, grid_n);
        let shut_fine = Fine::new(shut, grid_at, grid_n);
        let depth = Skin::new(skin);
        let skin = (0..grid_n[1])
            .flat_map(|j| (0..grid_n[0]).map(move |i| (i, j)))
            .map(|(i, j)| depth.depth(grid_at[0] + i as f64 * GRID, grid_at[1] + j as f64 * GRID))
            .collect();
        let rim = |ids: Vec<usize>| ids.into_iter().map(|v| (v, at(v), weight.get(&v).copied().unwrap_or(0.0))).collect::<Vec<_>>();
        let upper_rim = rim(spokes.iter().map(|&s| r.at[MARGIN][s][0]).collect());
        let lower_rim = rim(lower_rim(r, at));
        Edge { points, weights, skin, open_fine, shut_fine, blink: Vec::new(), grid_at, grid_n, lower, hinge: rig.hinge, radii, upper_rim, lower_rim }
    }

    /// The edge with the skin's triangles partway through a blink, each with its share of the closing turn, so that strips can be kept
    /// in front of the skin all through the blink and not only at its end.
    pub fn with_blink(mut self, skins: &[(f64, Vec<[V3; 3]>)]) -> Edge {
        self.blink = skins.iter().map(|(share, skin)| (*share, Fine::new(skin, self.grid_at, self.grid_n))).collect();
        self
    }

    /// The front-most skin's depth at (x, y) with the lid closed by `share` of its turn, for the shares `with_blink` was given and the
    /// fully closed lid.
    pub(crate) fn blink_fronts(&self) -> impl Iterator<Item = (f64, &Fine)> {
        self.blink.iter().map(|(share, fine)| (*share, fine)).chain(std::iter::once((1.0, &self.shut_fine)))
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

    /// The front-most depth of the open skin at (x, y) and round it, on the fine grid, when the skin is there.
    /// The front-most skin's depth at (x, y) with the lid fully closed.
    pub fn shut_front_skin(&self, x: f64, y: f64) -> Option<f64> {
        self.shut_fine.front(x, y)
    }

    /// The point the lid bone turns about.
    pub fn pivot(&self) -> V3 {
        [0.0, self.hinge[0], self.hinge[1]]
    }

    fn front_skin(&self, x: f64, y: f64) -> Option<f64> {
        self.open_fine.front(x, y)
    }

    /// The edge's place and weight at `k` samples from the inner corner, `k` between two samples.
    fn at(&self, k: f64) -> (V3, f64) {
        let last = self.points.len() - 1;
        let i = (k.floor().max(0.0) as usize).min(last - 1);
        let t = (k - i as f64).clamp(0.0, 1.0);
        let mix = |a: V3, b: V3| add(scale(a, 1.0 - t), scale(b, t));
        (mix(self.points[i], self.points[i + 1]), self.weights[i] * (1.0 - t) + self.weights[i + 1] * t)
    }

    /// The heights of the upper and lower lids' edges seen from the front at `x` across, when `x` lies between the corners.
    pub fn opening(&self, x: f64) -> Option<(f64, f64)> {
        let span = [self.points[0][0], self.points.last().unwrap()[0]];
        (x > span[0].min(span[1]) && x < span[0].max(span[1])).then(|| (height_at(&self.points, x), height_at(&self.lower, x)))
    }

    /// The point a share `t` of the way along a lid's rim (`lower` for the lower lid's) from the inner corner, by length: its place, its
    /// weight on the lid bone, and the two vertices it lies between.
    pub fn rim_at(&self, lower: bool, t: f64) -> (V3, f64, Glue) {
        let rim = if lower { &self.lower_rim } else { &self.upper_rim };
        let lengths: Vec<f64> = rim.windows(2).map(|w| dot(sub(w[1].1, w[0].1), sub(w[1].1, w[0].1)).sqrt()).collect();
        let mut left = t.clamp(0.0, 1.0) * lengths.iter().sum::<f64>();
        for (k, &l) in lengths.iter().enumerate() {
            if left <= l || k == lengths.len() - 1 {
                let f = (left / l.max(1e-9)).clamp(0.0, 1.0);
                let (a, b) = (rim[k], rim[k + 1]);
                return (add(scale(a.1, 1.0 - f), scale(b.1, f)), a.2 * (1.0 - f) + b.2 * f, Glue { from: a.0, to: b.0, share: f });
            }
            left -= l;
        }
        (rim[0].1, rim[0].2, Glue { from: rim[0].0, to: rim[0].0, share: 0.0 })
    }

    /// The length of a lid's rim (`lower` for the lower lid's) from corner to corner, in mm.
    pub fn rim_length(&self, lower: bool) -> f64 {
        let rim = if lower { &self.lower_rim } else { &self.upper_rim };
        rim.windows(2).map(|w| dot(sub(w[1].1, w[0].1), sub(w[1].1, w[0].1)).sqrt()).sum()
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
    /// Whether the lash is single hairs (`hairs`): then each vertex's place on the strands is 0 or 1 across its hair and 0 at the root
    /// to 1 at the tip, and `hair_normals` gives each vertex's normal.
    pub hairs: bool,
    pub hair_normals: Vec<V3>,
    /// For hairs and strips: where each vertex's root is glued to the lid's rim. The game hangs each vertex from those two vertices'
    /// bones, so that it moves with the rim as the skin does.
    pub glue: Vec<Glue>,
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

/// Each section's root, the middle of its inner end on the lid's edge (point SECTION / 2) brought `SINK` forward, out of the skin it
/// sinks into. A section shrunk round its centre (`shrunk`: in a capped end, or so as not to fold) takes the nearest whole section's
/// root, carried to its own place on the guide, so that the end closes onto the lid's edge with the rest of the band.
fn roots(places: &[V3], sections: &[Vec<V3>], shrunk: &[bool]) -> Vec<V3> {
    let own = |i: usize| add(add(places[i], sections[i][SECTION / 2]), [0.0, 0.0, SINK]);
    (0..places.len())
        .map(|i| {
            let near = (0..places.len()).filter(|&k| !shrunk[k] && sections[k].len() == SECTION).min_by_key(|&k| k.abs_diff(i));
            near.map_or_else(|| own(i), |k| add(places[i], sub(own(k), places[k])))
        })
        .collect()
}

/// `keeps` with each wing section shrunk faster than its way is squeezed, so that squeezed neighbours never reach each other.
fn squeezed(keeps: Vec<f64>, squeeze: &[f64]) -> Vec<f64> {
    keeps.iter().zip(squeeze).map(|(k, s)| k * s.powi(3)).collect()
}

/// The moves that shrink the section `pts` to `keep` of its size round `root` (from `roots`) and then move it by `pull`. A section shrunk evenly keeps its
/// shape, so it never folds or flattens into a sliver whose faces cross.
fn shut_moves(pts: &[V3], keep: f64, root: V3, pull: V3) -> Vec<V3> {
    pts.iter().map(|&p| add(scale(sub(p, root), keep - 1.0), pull)).collect()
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
        if self.hairs {
            return self.hair_normals.clone();
        }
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

/// `weights` with sections `i` and `i + 1` moved toward each other.
fn ease(weights: &mut [f64], i: usize) {
    let mid = 0.5 * (weights[i] + weights[i + 1]);
    weights[i] += 0.5 * (mid - weights[i]);
    weights[i + 1] += 0.5 * (mid - weights[i + 1]);
}

/// The sections' weights on the lid bone, moved toward each other's where a section would not stay `AHEAD` of its open way ahead of
/// the section before it (of its way once squeezed by `squeeze` past the outer corner), at any of `TURN_STEPS` steps of the closing turn about `pivot`. `sections` are round `places`.
#[allow(clippy::too_many_arguments)]
fn untangled(places: &[V3], sections: &[Vec<V3>], shrunk: &[bool], mut weights: Vec<f64>, pivot: V3, keeps: &[f64], pulls: &[V3], squeeze: &[f64]) -> Vec<f64> {
    let n = places.len();
    let pts: Vec<Vec<V3>> = (0..n).map(|i| sections[i].iter().map(|q| add(places[i], *q)).collect()).collect();
    let roots = roots(places, sections, shrunk);
    // section i at step k of the closing turn with weight w, shortened toward its root
    let closing = |i: usize, k: usize, w: f64| -> Vec<V3> {
        let f = k as f64 / TURN_STEPS as f64;
        let shut = shut_moves(&pts[i], keeps[i], roots[i], pulls[i]);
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
                    open > 0.0 && dot(sub(now[i + 1][k][j], now[i][k][j]), d) < AHEAD * squeeze[i + 1] * open
                })
            });
            if behind {
                tangled = true;
                ease(&mut weights, i);
            }
        }
        if !tangled {
            break;
        }
    }
    weights
}

/// The weights and `keeps`: two neighbours' weights move toward each other where their centres would not stay `AHEAD` of their open
/// way apart, and `keeps` are made smaller where, at a third, two thirds or the whole of the closing turn about `pivot`, a section does not lie wholly
/// ahead of the plane of the section before it, by `APART` of the way between their centres, and that one wholly behind its plane. Shrunk sections lie closer
/// to their roots on the lid's edge, out of each other's way. Only the closing band changes.
/// The way between two neighbouring sections' planes, `a` and `b` their normals.
fn d_of(a: V3, b: V3) -> V3 {
    unit(add(a, b)).unwrap_or(a)
}

#[allow(clippy::too_many_arguments)]
fn apart(places: &[V3], sections: &[Vec<V3>], mut weights: Vec<f64>, pivot: V3, mut keeps: Vec<f64>, roots: &[V3], pulls: &[V3], squeeze: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let n = places.len();
    let closing = |i: usize, f: f64, keep: f64, weights: &[f64]| -> Vec<V3> {
        let pts: Vec<V3> = sections[i].iter().map(|q| add(places[i], *q)).collect();
        let shut = shut_moves(&pts, keep, roots[i], pulls[i]);
        pts.iter()
            .zip(&shut)
            .map(|(&p, &m)| {
                let p = add(p, scale(m, f));
                add(p, scale(sub(turn(p, pivot, CLIP_TURN_DEG * f), p), weights[i] * f))
            })
            .collect()
    };
    for _ in 0..APART_PASSES {
        let mut close = vec![false; n];
        let mut behind_root = vec![false; n];
        for k in 1..=3 {
            let f = k as f64 / 3.0;
            let now: Vec<Vec<V3>> = (0..n).map(|i| closing(i, f, keeps[i], &weights)).collect();
            // each section is flat: the next one lies wholly ahead of its plane, and it wholly behind the next one's
            let normal = |ps: &[V3]| unit(cross(sub(ps[SECTION / 4], ps[3 * SECTION / 4]), sub(ps[0], ps[SECTION / 2])));
            for i in 0..n.saturating_sub(1) {
                let (a, b) = (&now[i], &now[i + 1]);
                if a.len() != SECTION || b.len() != SECTION {
                    continue;
                }
                let (ca, cb) = (mean3(a), mean3(b));
                let way = sub(cb, ca);
                // a capped end shrunk to a point has no plane: it takes its neighbour's
                let (na, nb) = match (normal(a), normal(b)) {
                    (Some(na), Some(nb)) => (na, nb),
                    (Some(na), None) => (na, na),
                    (None, Some(nb)) => (nb, nb),
                    (None, None) => continue,
                };
                // the planes face the way the band runs open
                let open = sub(places[i + 1], places[i]);
                let (na, nb) = (if dot(na, open) < 0.0 { scale(na, -1.0) } else { na }, if dot(nb, open) < 0.0 { scale(nb, -1.0) } else { nb });
                let d = d_of(na, nb);
                let gap = dot(way, d).max(0.0);
                // the centres themselves run back: the two take too different shares of the turn
                if gap < AHEAD * squeeze[i + 1] * dot(open, d) {
                    behind_root[i] = true;
                    continue;
                }
                let ahead = b.iter().map(|p| dot(sub(*p, ca), na)).fold(f64::MAX, f64::min);
                let behind = a.iter().map(|p| dot(sub(cb, *p), nb)).fold(f64::MAX, f64::min);
                if ahead.min(behind) <= APART * gap {
                    close[i] = true;
                    close[i + 1] = true;
                }
            }
        }
        if !close.contains(&true) && !behind_root.contains(&true) {
            break;
        }
        for i in 0..n {
            if behind_root[i] {
                ease(&mut weights, i);
            }
        }
        let easing: Vec<bool> = (0..n).map(|i| behind_root[i] || (i > 0 && behind_root[i - 1])).collect();
        for i in 0..n {
            if close[i] && !easing[i] {
                keeps[i] *= APART_SHRINK;
            }
        }
    }
    (weights, keeps)
}

/// `sections` brought forward, each by its neighbours' most over `BEND_SPREAD` mm, so that no point lies more than `SINK` behind the
/// front-most skin seen from the front.
fn lift(edge: &Edge, places: &[V3], sections: &mut [Vec<V3>], outs: &[V3]) {
    let n = places.len();
    let spread = ((BEND_SPREAD / STEP).round() as usize).max(1);
    let lifted: Vec<f64> = (0..n)
        .map(|i| {
            sections[i]
                .iter()
                .filter_map(|q| {
                    let p = add(places[i], *q);
                    Some(edge.open_fine.front(p[0], p[1])? - SINK - p[2])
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
}

/// `pulls` with each section's closed move changed so that, fully closed, the roots lie on a smooth line: where the true weights fall
/// steeply, the untangling leaves a run of equal weights, and the closed band would follow the open edge's dive along that run, as a
/// kink. The closed roots are smoothed along the band over `WEIGHT_SPREAD` mm on each side, its two ends held.
fn smooth_line(weights: &[f64], roots: &[V3], pulls: Vec<V3>, pivot: V3) -> Vec<V3> {
    let n = roots.len();
    let (sin, cos) = CLIP_TURN_DEG.to_radians().sin_cos();
    let closed: Vec<V3> = (0..n)
        .map(|i| {
            let p = add(roots[i], pulls[i]);
            add(p, scale(sub(turn(p, pivot, CLIP_TURN_DEG), p), weights[i]))
        })
        .collect();
    let reach = ((WEIGHT_SPREAD / STEP).round() as usize).max(1);
    let line = smoothed(&closed, reach, 2, mean3);
    // skinning moves an offset by (1 - w) + w turn, a turn about the x axis: the open move that comes out as `d` once closed
    (0..n)
        .map(|i| {
            let d = sub(line[i], closed[i]);
            let (a, b) = (1.0 - weights[i] + weights[i] * cos, weights[i] * sin);
            let k = a * a + b * b;
            add(pulls[i], [d[0], (a * d[1] + b * d[2]) / k, (a * d[2] - b * d[1]) / k])
        })
        .collect()
}

/// `pulls` with each section's closed move brought forward where, fully closed, its root (from `roots`) would lie more than `SINK`
/// behind the closed skin: the skin there closes further than the band's weight takes it, or the lower lid stands in front of it. The moves are spread over
/// `WEIGHT_SPREAD` mm on each side so that the closed band stays smooth.
fn forward(edge: &Edge, weights: &[f64], roots: &[V3], pulls: Vec<V3>, pivot: V3) -> Vec<V3> {
    let n = roots.len();
    let (sin, cos) = CLIP_TURN_DEG.to_radians().sin_cos();
    let short: Vec<f64> = (0..n)
        .map(|i| {
            let p = add(roots[i], pulls[i]);
            let c = add(p, scale(sub(turn(p, pivot, CLIP_TURN_DEG), p), weights[i]));
            edge.shut_fine.front(c[0], c[1]).map_or(0.0, |z| (z - SINK - c[2]).max(0.0))
        })
        .collect();
    let spread = ((WEIGHT_SPREAD / STEP).round() as usize).max(1);
    let most: Vec<f64> = (0..n).map(|i| short[i.saturating_sub(spread)..=(i + spread).min(n - 1)].iter().copied().fold(0.0, f64::max)).collect();
    let short = smoothed(&most, spread, 2, |d: &[f64]| d.iter().sum::<f64>() / d.len() as f64);
    // skinning moves an offset by (1 - w) + w turn: the open move that comes out as `d` straight forward once closed
    (0..n)
        .map(|i| {
            let (a, b) = (1.0 - weights[i] + weights[i] * cos, weights[i] * sin);
            add(pulls[i], scale([0.0, b, a], short[i] / (a * a + b * b)))
        })
        .collect()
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
    // fully closed, the wing draws back into the outer corner: its skin hardly closes, and a wing left at its length would lie past the
    // corner as a thin wire. Past the corner, the way along the guide shortens to WING_SHUT of itself, eased in over WING_EASE mm.
    let corner = *edge.points.last().unwrap();
    let from = if s.wing > STEP { (0..n).find(|&i| places[i][0] >= corner[0]) } else { None };
    // each wing section also shrinks by its share, so that the squeezed sections do not cut through each other
    let mut squeeze = vec![1.0; n];
    let pulls: Vec<V3> = match from {
        None => vec![[0.0; 3]; n],
        Some(c) => {
            let mut kept = vec![0.0; n];
            for i in c + 1..n {
                let t = ((0.5 * (length[i] + length[i - 1]) - length[c]) / WING_EASE).clamp(0.0, 1.0);
                let t = t * t * (3.0 - 2.0 * t);
                squeeze[i] = 1.0 - (1.0 - WING_SHUT) * t;
                kept[i] = kept[i - 1] + (length[i] - length[i - 1]) * squeeze[i];
            }
            (0..n)
                .map(|i| {
                    if i <= c {
                        return [0.0; 3];
                    }
                    // the closed place lies `kept` along the open wing from the corner's section
                    let goal = length[c] + kept[i];
                    let k = length.partition_point(|&l| l <= goal).clamp(1, n - 1);
                    let f = ((goal - length[k - 1]) / (length[k] - length[k - 1]).max(1e-9)).clamp(0.0, 1.0);
                    sub(add(places[k - 1], scale(sub(places[k], places[k - 1]), f)), places[i])
                })
                .collect()
        }
    };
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
    let mut shrunk = vec![false; n];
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
            shrunk[i] = shrink < 1.0 - 1e-9;
            for q in &mut pts {
                *q = add(centre, scale(sub(add(*q, shift), centre), shrink));
            }
            pts
        })
        .collect();
    // open, no section hangs further than HANG of the opening below the edge: it turns up about its root, toward the brow
    let tallest = edge.points.iter().map(|p| p[1] - height_at(&edge.lower, p[0])).fold(0.0, f64::max);
    let hang = |i: usize, pts: &[V3]| pts.iter().map(|q| height_at(&edge.points, places[i][0] + q[0]) - places[i][1] - q[1]).fold(f64::MIN, f64::max);
    let lift_up = |i: usize, pts: &[V3], deg: f64| -> Vec<V3> {
        let root = pts[SECTION / 2];
        let (sin, cos) = deg.to_radians().sin_cos();
        pts.iter()
            .map(|&q| {
                let d = sub(q, root);
                let (o, u) = (dot(d, outs[i]), dot(d, ups[i]));
                let rest = sub(d, add(scale(outs[i], o), scale(ups[i], u)));
                add(root, add(rest, add(scale(outs[i], o * cos - u * sin), scale(ups[i], o * sin + u * cos))))
            })
            .collect()
    };
    let turns: Vec<f64> = (0..n)
        .map(|i| {
            if sections[i].len() != SECTION || edge.points.len() < 2 || hang(i, &sections[i]) <= HANG * tallest {
                return 0.0;
            }
            let (mut lo, mut hi) = (0.0, 90.0);
            for _ in 0..20 {
                let mid = 0.5 * (lo + hi);
                if hang(i, &lift_up(i, &sections[i], mid)) <= HANG * tallest { hi = mid } else { lo = mid }
            }
            hi
        })
        .collect();
    // a section in a capped end turns as the nearest whole section does. Near the corners the sections lean sideways with the edge, so
    // their own turn would come out far larger, up to 90 degrees, and a band curled down would then hook back in toward the face
    let turns: Vec<f64> = (0..n)
        .map(|i| {
            let near = (0..n).filter(|&k| !shrunk[k]).min_by_key(|&k| k.abs_diff(i));
            near.map_or(turns[i], |k| turns[k])
        })
        .collect();
    let spread = ((WEIGHT_SPREAD / STEP).round() as usize).max(1);
    let most: Vec<f64> = (0..n).map(|i| turns[i.saturating_sub(spread)..=(i + spread).min(n - 1)].iter().copied().fold(0.0, f64::max)).collect();
    let turns = smoothed(&most, spread, 2, |t: &[f64]| t.iter().sum::<f64>() / t.len() as f64);
    for i in 0..n {
        if turns[i] > 1e-6 && sections[i].len() == SECTION {
            sections[i] = lift_up(i, &sections[i], turns[i]);
        }
    }
    // closed, no part of a section goes below the lower lid's edge: it would pass behind the lower lid
    let pivot = [0.0, edge.hinge[0], edge.hinge[1]];
    let keeps = squeezed(shut_keeps(&sections, &guide.iter().map(|g| g.1).collect::<Vec<_>>()), &squeeze);
    let root = roots(&places, &sections, &shrunk);
    let lowest = |i: usize, w: f64| {
        let pts: Vec<V3> = sections[i].iter().map(|q| add(places[i], *q)).collect();
        let shut = shut_moves(&pts, keeps[i], root[i], pulls[i]);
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
    lift(edge, &places, &mut sections, &outs);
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
    // open, each section stays ahead of the one before it along the guide seen from the front, and out of its plane: where the guide
    // turns quickly near an end or round the wing, the section further from that end shrinks round its centre until it does, like a rounder cap
    let centre_of = |i: usize, pts: &[V3]| add(places[i], mean3(pts));
    for _ in 0..UNFOLD_PASSES {
        let mut folded = false;
        for b in 1..n.saturating_sub(1) {
            let (a, c) = (b - 1, b + 1);
            let way = sub(centre_of(c, &sections[c]), centre_of(a, &sections[a]));
            let Some(d) = unit([way[0], way[1], 0.0]) else { continue };
            let back = |sections: &[Vec<V3>], i: usize, k: usize| {
                (0..SECTION.min(sections[i].len()).min(sections[k].len()))
                    .map(|j| dot(sub(add(places[k], sections[k][j]), add(places[i], sections[i][j])), d))
                    .fold(f64::MAX, f64::min)
            };
            // each section stands in the plane square to `ahead`: the next one lies wholly ahead of it, and it wholly behind the next one
            let apart = |sections: &[Vec<V3>], i: usize, k: usize| {
                let (pi, pk) = (add(places[i], sections[i][0]), add(places[k], sections[k][0]));
                let front = sections[k].iter().map(|q| dot(sub(add(places[k], *q), pi), ahead[i])).fold(f64::MAX, f64::min);
                let behind = sections[i].iter().map(|q| dot(sub(pk, add(places[i], *q)), ahead[k])).fold(f64::MAX, f64::min);
                front.min(behind)
            };
            for (i, k) in [(a, b), (b, c)] {
                if back(&sections, i, k) < UNFOLD || apart(&sections, i, k) < 0.0 {
                    folded = true;
                    let end = if length[i].min(total - length[i]) < length[k].min(total - length[k]) { k } else { i };
                    shrunk[end] = true;
                    let m = mean3(&sections[end]);
                    for q in sections[end].iter_mut() {
                        *q = add(m, scale(sub(*q, m), UNFOLD_SHRINK));
                    }
                }
            }
        }
        if !folded {
            break;
        }
    }
    // each point of a section between the corners stands CLEAR in front of the eyeball, open and at every step of the closing turn
    let r = edge.radii;
    let mean = (r[0] + r[1] + r[2]) / 3.0;
    let span = [edge.points[0][0], edge.points.last().unwrap()[0]];
    // past the corners the eyeball lies under the skin
    let short = |p: V3| {
        if p[0] <= span[0] || p[0] >= span[1] {
            return 0.0;
        }
        ((1.0 + CLEAR / mean) - ((p[0] / r[0]).powi(2) + (p[1] / r[1]).powi(2) + (p[2] / r[2]).powi(2)).sqrt()) * mean
    };
    let keeps = squeezed(shut_keeps(&sections, &weights), &squeeze);
    let root = roots(&places, &sections, &shrunk);
    let pushes: Vec<f64> = (0..n)
        .map(|i| {
            let pts: Vec<V3> = sections[i].iter().map(|q| add(places[i], *q)).collect();
            let shut = shut_moves(&pts, keeps[i], root[i], pulls[i]);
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
    // the shrinks above may have taken points back behind the skin
    lift(edge, &places, &mut sections, &outs);
    // closed and at every step of the closing turn, each section stays ahead of the one before it: where the two take different
    // shares of the turn they would pass through each other, so their weights move toward each other until they do not
    let weights = untangled(&places, &sections, &shrunk, weights.clone(), pivot, &squeezed(shut_keeps(&sections, &weights), &squeeze), &pulls, &squeeze);

    let root = roots(&places, &sections, &shrunk);
    let keeps = squeezed(shut_keeps(&sections, &weights), &squeeze);
    // closed, no root lies more than SINK behind the closed skin; then the sections are kept apart, and their roots checked again
    let pulls = smooth_line(&weights, &root, pulls, pivot);
    let pulls = forward(edge, &weights, &root, pulls, pivot);
    let (weights, keeps) = apart(&places, &sections, weights, pivot, keeps, &root, &pulls, &squeeze);
    let pulls = forward(edge, &weights, &root, pulls, pivot);
    // the mesh: one ring per section, an end that has shrunk to nothing is one point
    let mut out = Lash { along: length.clone(), ..Lash::default() };
    let mut rings: Vec<Vec<u32>> = Vec::new();
    for (i, pts) in sections.iter().enumerate() {
        let size = pts.iter().map(|q| dot(sub(*q, pts[0]), sub(*q, pts[0]))).fold(0.0, f64::max);
        let pts: Vec<V3> = if size < 1e-12 { vec![pts[0]] } else { pts.clone() };
        let shut = shut_moves(&pts, keeps[i], sub(root[i], places[i]), pulls[i]);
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
