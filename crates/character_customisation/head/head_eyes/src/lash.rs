//! The stylized lash: one band per eye that grows out of the front edge of the head's own upper lid (`lid_close`), generated from
//! seven sliders.
//!
//! Everything is in the eye's frame (`lid`): mm, the origin at the eyeball's centre, x toward the temple, y up and z forward.
//!
//! 1. The edge (`Edge`) is read once per head shape: the front of the upper lid's edge (ring `MARGIN`) from the inner corner to the
//!    outer one, every `STEP` mm, with the skin up the lid from there and the weight the lid bone has there.
//! 2. The guide is the part of the edge from Inner start toward the outer corner. With a wing, it leaves the edge up to `WING_LEAVES`
//!    mm before the corner, turns up evenly by Wing lift as seen from the front, and ends Wing length past the corner across
//!    the face. Its depth eases from the edge's onto the skin's.
//! 3. A cross-section is carried along the guide: a rounded slab, Protrusion long and Thickness tall, which Taper makes thinner toward
//!    one end. At Tilt 0 it points straight out of the face, and Tilt turns it up. Its root lies on the lid's edge. Where the lid's
//!    skin comes forward above the edge, the section comes forward with it, so it lies on the skin and sinks at most `SINK` mm under
//!    it.
//! 4. Each end closes in a round cap: over the section's half size, the section shrinks round its centre as a ball's slices do, so the
//!    band reads as a capsule from above.
//! 5. Where the guide bends tightly, the section shrinks so that no two sections meet: no point of a section lies further toward the
//!    bend's centre than `BEND` of the bend's radius.
//! 6. Each ring of the band hangs from the lid bone like the edge where it grows, so the band closes with the lid and has no hinge of
//!    its own. The edge goes on past the lower lid and tucks in behind it, where a band would pass behind the lower lid's skin, so the
//!    band takes a little less of the bone's turn: closed, no part of it goes below the lower lid's edge.
//! 7. Between the corners, a section that would come within `CLEAR` mm of the eyeball, open or at any step of the closing turn, is
//!    pushed out of the lid until it clears it.
//!
//! The number of sections follows the guide's length, one every `STEP` mm. A Thickness under `LEAST` builds no band.

use crate::lid::{V3, turn};
use crate::lid::CLIP_TURN_DEG;
use crate::lid_close::{MARGIN, Rig, Rings, height_at, lower_edge, upper_edge};
use crate::upper_lid::Skin;

pub const COUNT: usize = 7;

/// Each slider's name, its plain description, its range and its value on a new head.
pub const SLIDERS: [(&str, &str, f64, f64, f64); COUNT] = [
    ("Thickness", "How tall the lash band is, in mm. At 0 there is no lash.", 0.0, 3.0, 1.0),
    ("Protrusion", "How far the lash band sticks out from the lid's edge, in mm.", 0.2, 5.0, 1.5),
    ("Tilt", "Which way the lash band points, from straight out of the face (0 degrees) to curled up (70 degrees).", -20.0, 70.0, 20.0),
    ("Taper", "Which end of the lash band is thinner: the inner end above 0, the outer end below 0.", -1.0, 1.0, 0.5),
    ("Wing length", "How far the lash band runs on past the outer corner of the eye, in mm.", 0.0, 10.0, 2.0),
    ("Wing lift", "How much the part past the outer corner turns up, in degrees.", 0.0, 60.0, 15.0),
    ("Inner start", "How far from the inner corner the lash band begins, as a share of the lid's edge.", 0.0, 0.5, 0.1),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sliders {
    pub thickness: f64,
    pub protrusion: f64,
    pub tilt: f64,
    pub taper: f64,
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
        [self.thickness, self.protrusion, self.tilt, self.taper, self.wing, self.lift, self.start]
    }

    /// The sliders from their values, each held in its range. A missing or broken value takes the slider's value on a new head.
    pub fn from_values(v: &[f64]) -> Sliders {
        let at = |k: usize| v.get(k).copied().filter(|x| x.is_finite()).unwrap_or(SLIDERS[k].4).clamp(SLIDERS[k].2, SLIDERS[k].3);
        Sliders { thickness: at(0), protrusion: at(1), tilt: at(2), taper: at(3), wing: at(4), lift: at(5), start: at(6) }
    }
}

/// How many rings of the skin, from the lid's front edge up, the edge keeps to lay the band on the skin.
const CLIMB: usize = 5;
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
/// Over how many mm on each side the band's weights on the lid bone are spread: the edge's weights fall to nothing within a few mm
/// of each corner, which would twist a thick band.
const WEIGHT_SPREAD: f64 = 1.5;
/// The wing leaves the edge this far before the outer corner at most, in mm, and never further than the wing is long: the edge dives
/// into the corner, and a wing carried on from there hooks.
const WING_LEAVES: f64 = 3.0;
/// How far in front of the skin the wing's guide runs, in mm, and over how many mm of the wing its depth eases from the edge's onto
/// the skin's.
const WING_ABOVE: f64 = 0.2;
const WING_SETTLE: f64 = 2.0;
/// The least the wing goes across the face per mm of its length, so that a wing that sets off steeply still ends.
const WING_LEAST_ACROSS: f64 = 0.3;
/// At Taper 1 or -1, the thinner end is this share of the Thickness.
const THINNEST: f64 = 0.2;
/// A Thickness under this builds no band, in mm.
pub const LEAST: f64 = 0.05;
/// The skin past the outer corner is read every `GRID` mm, from `GRID_FROM` to `GRID_TO` mm round the corner, across and up.
const GRID: f64 = 0.5;
const GRID_FROM: [f64; 2] = [-2.0, -6.0];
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
    /// Every `STEP` mm from the inner corner to the outer one: the place, the skin up the lid from there (rings `MARGIN` on) and the
    /// lid bone's weight.
    pub points: Vec<V3>,
    climb: Vec<[V3; CLIMB]>,
    weights: Vec<f64>,
    /// The front-most skin's depth past the outer corner, every `GRID` mm from `grid_at`, row after row up.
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
        let climbs: Vec<[V3; CLIMB]> = spokes.iter().map(|&s| std::array::from_fn(|k| at(r.at[MARGIN + k][s][0]))).collect();
        let ws: Vec<f64> = spokes.iter().map(|&s| weight.get(&r.at[MARGIN][s][0]).copied().unwrap_or(0.0)).collect();
        // every STEP mm along the line through the feet
        let mut length = vec![0.0];
        for k in 1..feet.len() {
            length.push(length[k - 1] + dot(sub(feet[k], feet[k - 1]), sub(feet[k], feet[k - 1])).sqrt());
        }
        let total = *length.last().unwrap();
        let count = (total / STEP).round().max(2.0) as usize;
        let (mut points, mut climb, mut weights) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..=count {
            let l = total * i as f64 / count as f64;
            let k = length.partition_point(|&x| x <= l).clamp(1, feet.len() - 1);
            let t = ((l - length[k - 1]) / (length[k] - length[k - 1]).max(1e-9)).clamp(0.0, 1.0);
            points.push(add(feet[k - 1], scale(sub(feet[k], feet[k - 1]), t)));
            climb.push(std::array::from_fn(|c| add(scale(climbs[k - 1][c], 1.0 - t), scale(climbs[k][c], t))));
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
        let climb = smoothed(&climb, reach, 3, |w: &[[V3; CLIMB]]| std::array::from_fn(|c| mean3(&w.iter().map(|x| x[c]).collect::<Vec<_>>())));
        let corner = *points.last().unwrap();
        let grid_at = [corner[0] + GRID_FROM[0], corner[1] + GRID_FROM[1]];
        let grid_n = [((GRID_TO[0] - GRID_FROM[0]) / GRID) as usize + 1, ((GRID_TO[1] - GRID_FROM[1]) / GRID) as usize + 1];
        let depth = Skin::new(skin);
        let skin = (0..grid_n[1])
            .flat_map(|j| (0..grid_n[0]).map(move |i| (i, j)))
            .map(|(i, j)| depth.depth(grid_at[0] + i as f64 * GRID, grid_at[1] + j as f64 * GRID))
            .collect();
        Edge { points, climb, weights, skin, grid_at, grid_n, lower, hinge: rig.hinge, radii }
    }

    /// The front-most skin's depth at (x, y) past the outer corner, when the skin is there.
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

    /// The edge's place, the skin up the lid and the weight at `k` samples from the inner corner, `k` between two samples.
    fn at(&self, k: f64) -> (V3, [V3; CLIMB], f64) {
        let last = self.points.len() - 1;
        let i = (k.floor().max(0.0) as usize).min(last - 1);
        let t = (k - i as f64).clamp(0.0, 1.0);
        let mix = |a: V3, b: V3| add(scale(a, 1.0 - t), scale(b, t));
        (mix(self.points[i], self.points[i + 1]), std::array::from_fn(|c| mix(self.climb[i][c], self.climb[i + 1][c])), self.weights[i] * (1.0 - t) + self.weights[i + 1] * t)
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
    /// How far along the guide each section lies from the band's inner end, in mm, and its vertices: a closed end has one.
    pub along: Vec<f64>,
    pub rings: Vec<std::ops::Range<usize>>,
}

impl Lash {
    /// The band with the lid bone turned by `deg` degrees about the hinge `hinge` (`lid_close::Rig::hinge`: the height and the depth
    /// from the eyeball's centre), each vertex going its weight of the way, as skinning does.
    pub fn turned(&self, hinge: [f64; 2], deg: f64) -> Vec<V3> {
        let pivot = [0.0, hinge[0], hinge[1]];
        self.positions.iter().zip(&self.weights).map(|(&p, &w)| add(p, scale(sub(turn(p, pivot, deg), p), w))).collect()
    }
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
    let mut guide: Vec<(V3, Option<[V3; CLIMB]>, f64, f64)> = (0..=main)
        .map(|i| {
            let k = first + (last - first) * i as f64 / main as f64;
            let (p, c, w) = edge.at(k);
            (p, Some(c), w, i as f64 / main as f64)
        })
        .collect();
    if s.wing > STEP {
        // seen from the front: the wing sets off along the edge and turns up, toward the brow
        let back = 1.0 / STEP;
        let (from, _, _) = edge.at(last);
        let before = edge.at((last - back).max(0.0)).0;
        let ahead = unit([from[0] - before[0], from[1] - before[1], 0.0]).unwrap_or([1.0, 0.0, 0.0]);
        let up = [-ahead[1], ahead[0], 0.0];
        let reach_past = edge.points.last().unwrap()[0] + s.wing;
        // across the face, a wing of length L turning evenly up by Wing lift goes L times this
        let lift = s.lift.to_radians();
        let across = if lift < 1e-6 { ahead[0] } else { ahead[0] * lift.sin() / lift + up[0] * (1.0 - lift.cos()) / lift };
        let length = ((reach_past - from[0]) / across.max(WING_LEAST_ACROSS)).max(STEP);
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
            guide.push((p, None, edge.at((last + j as f64).min(corner_at)).2, 1.0));
        }
    }
    let reach = (SMOOTH / STEP).round() as usize;
    let places = smoothed(&guide.iter().map(|g| g.0).collect::<Vec<_>>(), reach, 2, mean3);
    let n = places.len();
    // each section's frame: along the guide, out of the face (the front, square to the guide) and up
    let along_at = |i: usize| unit(sub(places[(i + 1).min(n - 1)], places[i.saturating_sub(1)])).unwrap_or([1.0, 0.0, 0.0]);
    let ahead: Vec<V3> = (0..n).map(along_at).collect();
    let outs: Vec<V3> = (0..n).map(|i| unit(sub([0.0, 0.0, 1.0], scale(ahead[i], ahead[i][2]))).unwrap_or([0.0, 0.0, 1.0])).collect();
    let ups: Vec<V3> = (0..n).map(|i| cross(outs[i], ahead[i])).collect();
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
    let (inner, outer) = (1.0 - (1.0 - THINNEST) * s.taper.max(0.0), 1.0 - (1.0 - THINNEST) * (-s.taper).max(0.0));
    let taper = |t: f64| inner * 2.0 * (t - 0.5) * (t - 1.0) - 4.0 * t * (t - 1.0) + outer * 2.0 * t * (t - 0.5);
    let (tilt_cos, tilt_sin) = (s.tilt.to_radians().cos(), s.tilt.to_radians().sin());
    let mut sections: Vec<Vec<V3>> = (0..n)
        .map(|i| {
            let half = [0.5 * s.protrusion, 0.5 * s.thickness * taper(guide[i].3)];
            let a = add(scale(outs[i], tilt_cos), scale(ups[i], tilt_sin));
            let b = add(scale(outs[i], -tilt_sin), scale(ups[i], tilt_cos));
            let centre = scale(a, half[0]);
            let mut pts: Vec<V3> = outline.iter().map(|o| add(centre, add(scale(a, half[0] * o[0]), scale(b, half[1] * o[1])))).collect();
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
    let lowest = |i: usize, w: f64| {
        sections[i].iter().map(|q| { let p = add(places[i], *q); p[1] + w * (turn(p, pivot, CLIP_TURN_DEG)[1] - p[1]) - height_at(&edge.lower, p[0]) }).fold(f64::MAX, f64::min)
    };
    let held: Vec<f64> = (0..n)
        .map(|i| {
            let w = guide[i].2;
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
    // each section lies on the skin above the edge, never more than SINK under it: where the lid's skin comes forward above its edge,
    // the section comes forward with it
    let spread = ((BEND_SPREAD / STEP).round() as usize).max(1);
    let lifted: Vec<f64> = (0..n)
        .map(|i| {
            let Some(climb) = guide[i].1 else { return 0.0 };
            let profile: Vec<[f64; 2]> = climb.iter().map(|c| [dot(sub(*c, places[i]), ups[i]), dot(sub(*c, places[i]), outs[i])]).collect();
            let skin_at = |h: f64| -> Option<f64> {
                let mut best: Option<f64> = None;
                for w in profile.windows(2) {
                    let (a, b) = (w[0], w[1]);
                    let (lo, hi) = (a[0].min(b[0]), a[0].max(b[0]));
                    if h >= lo && h <= hi && hi - lo > 1e-9 {
                        let d = a[1] + (b[1] - a[1]) * (h - a[0]) / (b[0] - a[0]);
                        best = Some(best.map_or(d, |x: f64| x.max(d)));
                    }
                }
                let top = profile.iter().copied().fold([f64::MIN, 0.0], |m, p| if p[0] > m[0] { p } else { m });
                best.or((h > top[0]).then_some(top[1]))
            };
            sections[i].iter().filter_map(|q| Some(skin_at(dot(*q, ups[i]))? - SINK - dot(*q, outs[i]))).fold(0.0, f64::max)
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
    let pushes: Vec<f64> = (0..n)
        .map(|i| {
            if places[i][0] <= span[0] || places[i][0] >= span[1] {
                return 0.0;
            }
            let mut push = 0.0;
            for _ in 0..6 {
                let most = (0..=TURN_STEPS)
                    .flat_map(|k| {
                        let by = weights[i] * CLIP_TURN_DEG * k as f64 / TURN_STEPS as f64;
                        sections[i].iter().map(move |q| (by, *q))
                    })
                    .map(|(by, q)| {
                        let p = add(places[i], add(q, scale(outs[i], push)));
                        short(add(p, scale(sub(turn(p, pivot, CLIP_TURN_DEG), p), by / CLIP_TURN_DEG)))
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
            let bend = scale(sub(ahead[i1], ahead[i0]), 1.0 / (length[i1] - length[i0]));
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
    // the mesh: one ring per section, an end that has shrunk to nothing is one point
    let mut out = Lash { along: length.clone(), ..Lash::default() };
    let mut rings: Vec<Vec<u32>> = Vec::new();
    for (i, pts) in sections.iter().enumerate() {
        let size = pts.iter().map(|q| dot(sub(*q, pts[0]), sub(*q, pts[0]))).fold(0.0, f64::max);
        let pts: Vec<V3> = if size < 1e-12 { vec![pts[0]] } else { pts.clone() };
        let mut ring = Vec::new();
        out.rings.push(out.positions.len()..out.positions.len() + pts.len());
        for q in &pts {
            ring.push(out.positions.len() as u32);
            out.positions.push(add(places[i], *q));
            out.weights.push(weights[i]);
        }
        rings.push(ring);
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
