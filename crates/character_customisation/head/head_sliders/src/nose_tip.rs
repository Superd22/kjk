//! The tip of the nose seen from the front, and the slider Tip fullness (2026-11-23, the brief `nose-tip-build`, note
//! `docs/research/head-notes/kjk-nose-lower-2026-11-22.md`).
//!
//! KOTOR's narrow tips widen steadily from their front point back into the wings, like a cone. Ours were a ball with steep sides that
//! stops widening, and the wings then started with a step, which reads from the front as a notch on each side of the tip. Tip
//! fullness pushes the skin beside the tip straight forward, so the tip widens back into the wings and the step fills in.
//!
//! The outline is read in the head's frame (mm) on a depth map of the skin seen from the front, built from level cuts.

use crate::V3;
use crate::measure::{Frame, STEP, Surface};

/// The depths behind the tip's front point at which the outline is read (mm).
pub const DEPTHS: [f64; 4] = [2.0, 3.0, 4.0, 5.0];
/// The number of rays of each outline, evenly spaced round the tip's centre.
pub const RAYS: usize = 48;
/// The outline is cut this far above the front point, to leave out the bridge (mm).
const CAP: f64 = 5.0;
/// The depth map's reach round the kit's tip mark (mm).
const REACH_X: f64 = 15.0;
const REACH_DOWN: f64 = 12.0;
/// The front point is placed among the skin within this depth of the front-most skin (mm).
const FRONT_BAND: f64 = 0.5;

/// The skin's front-most depth over (x, y), every `STEP` mm.
struct Depth {
    x0: f64,
    y0: f64,
    cols: usize,
    rows: usize,
    z: Vec<f64>,
}

impl Depth {
    fn new(surface: &Surface, tip: V3) -> Self {
        let (x0, y0) = (tip[0] - REACH_X, tip[1] - REACH_DOWN);
        let cols = (2.0 * REACH_X / STEP).round() as usize + 1;
        let rows = ((REACH_DOWN + CAP + 4.0) / STEP).round() as usize + 1;
        let mut z = Vec::with_capacity(rows * cols);
        for r in 0..rows {
            z.extend(surface.front(1, y0 + r as f64 * STEP, 0, x0, cols));
        }
        Self { x0, y0, cols, rows, z }
    }

    fn cell(&self, r: usize, c: usize) -> f64 {
        self.z[r * self.cols + c]
    }

    /// The depth at (x, y), interpolated between the four cells round it; NaN off the map or where a cell has no skin.
    fn at(&self, x: f64, y: f64) -> f64 {
        let (c, r) = ((x - self.x0) / STEP, (y - self.y0) / STEP);
        if c < 0.0 || r < 0.0 || c >= (self.cols - 1) as f64 || r >= (self.rows - 1) as f64 {
            return f64::NAN;
        }
        let (c0, r0) = (c.floor() as usize, r.floor() as usize);
        let (fc, fr) = (c - c0 as f64, r - r0 as f64);
        let a = self.cell(r0, c0) * (1.0 - fc) + self.cell(r0, c0 + 1) * fc;
        let b = self.cell(r0 + 1, c0) * (1.0 - fc) + self.cell(r0 + 1, c0 + 1) * fc;
        a * (1.0 - fr) + b * fr
    }
}

/// How lopsided the tip is from the front: the depth map is mirrored about the vertical line within 3 mm of the front-most cell that
/// matches it best, and the 95th percentile of the depth difference is read within 11 mm to each side and 5 mm above and below the
/// front-most cell, on skin within 6 mm of the front (mm). It is `asym2.py`'s reading, on the mesh rather than on viewer 2's rays.
pub fn asymmetry(surface: &Surface, tip: V3) -> f64 {
    let d = Depth::new(surface, tip);
    let (mut best, mut at) = (f64::NEG_INFINITY, (0, 0));
    for r in 0..d.rows {
        for c in 0..d.cols {
            let z = d.cell(r, c);
            let (x, y) = (d.x0 + c as f64 * STEP, d.y0 + r as f64 * STEP);
            if !z.is_nan() && (x - tip[0]).abs() < 4.0 && (y - tip[1]).abs() < 4.0 && z > best {
                best = z;
                at = (r, c);
            }
        }
    }
    let (tx, ty) = (d.x0 + at.1 as f64 * STEP, d.y0 + at.0 as f64 * STEP);
    let mut pick = None;
    for k in -30..=30 {
        let m = tx + 0.1 * k as f64;
        let mut diffs = Vec::new();
        for r in 0..d.rows {
            let y = d.y0 + r as f64 * STEP;
            if (y - ty).abs() > 5.0 {
                continue;
            }
            for c in 0..d.cols {
                let x = d.x0 + c as f64 * STEP;
                let z = d.cell(r, c);
                if (x - tx).abs() > 11.0 || z.is_nan() || z < best - 6.0 {
                    continue;
                }
                let w = d.at(2.0 * m - x, y);
                if !w.is_nan() {
                    diffs.push((z - w).abs());
                }
            }
        }
        if diffs.len() < 50 {
            continue;
        }
        diffs.sort_by(f64::total_cmp);
        let med = diffs[diffs.len() / 2];
        if pick.as_ref().is_none_or(|(b, _): &(f64, Vec<f64>)| med < *b) {
            pick = Some((med, diffs));
        }
    }
    pick.map_or(f64::NAN, |(_, v)| v[((v.len() - 1) as f64 * 0.95).round() as usize])
}

/// The tip seen from the front: its front point, its centre and, at each of `DEPTHS`, how far the skin within that depth of the front
/// reaches from the centre along each of `RAYS` rays (mm). Ray k points at angle 2πk/RAYS from +x toward +y (up).
#[derive(Clone, Debug, serde::Serialize)]
pub struct Outline {
    pub front: V3,
    pub centre: [f64; 2],
    pub radii: Vec<Vec<f64>>,
}

/// The tip's outline from the front, placed from the front-most skin within 4 mm of `tip` (the nose measure's tip mark): the front point
/// lies at the front-most depth, at the weighted centroid of the skin within `FRONT_BAND` of it. The centre lies
/// at the front point's height, halfway between where the skin falls 1.5 mm behind the front to each side, because KOTOR's noses sit up
/// to 1 mm off the frame's midline. Each ray stops where the skin first falls `depth` behind the front, found between two samples
/// 1/16 mm apart, or at `CAP` above the front point.
pub fn outline(surface: &Surface, tip: V3) -> Option<Outline> {
    let d = Depth::new(surface, tip);
    let mut best: Option<(usize, usize, f64)> = None;
    for r in 0..d.rows {
        for c in 0..d.cols {
            let (x, y, z) = (d.x0 + c as f64 * STEP, d.y0 + r as f64 * STEP, d.cell(r, c));
            if z.is_nan() || (x - tip[0]).abs() > 4.0 || (y - tip[1]).abs() > 4.0 {
                continue;
            }
            if best.is_none_or(|b| z > b.2) {
                best = Some((r, c, z));
            }
        }
    }
    let (_, _, z0) = best?;
    // the front point: the centroid of the skin within FRONT_BAND of the front-most cell, weighted by how far it lies inside the
    // band, so that it moves smoothly when a broad, blunt tip changes shape
    let (mut sw, mut sx, mut sy) = (0.0, 0.0, 0.0);
    for r in 0..d.rows {
        for c in 0..d.cols {
            let (x, y, z) = (d.x0 + c as f64 * STEP, d.y0 + r as f64 * STEP, d.cell(r, c));
            if z.is_nan() || (x - tip[0]).abs() > 4.0 || (y - tip[1]).abs() > 4.0 || z < z0 - FRONT_BAND {
                continue;
            }
            let w = z - (z0 - FRONT_BAND);
            sw += w;
            sx += w * x;
            sy += w * y;
        }
    }
    let (px, py, pz) = (sx / sw, sy / sw, z0);
    let fine = STEP / 4.0;
    // where the skin first falls `depth` behind the front going from (x, y) along (dx, dy), up to `limit` mm
    let reach = |x: f64, y: f64, dx: f64, dy: f64, depth: f64, limit: f64| -> f64 {
        let level = pz - depth;
        let mut prev = d.at(x, y) - level;
        let mut t = 0.0;
        while t < limit {
            let tn = t + fine;
            let (qx, qy) = (x + dx * tn, y + dy * tn);
            if qy > py + CAP {
                return t + fine * ((py + CAP - (y + dy * t)) / (dy * fine)).clamp(0.0, 1.0);
            }
            let now = d.at(qx, qy) - level;
            if now.is_nan() || now < 0.0 {
                let f = if now.is_nan() || prev.is_nan() || prev <= 0.0 { 0.0 } else { prev / (prev - now) };
                return t + fine * f;
            }
            prev = now;
            t = tn;
        }
        limit
    };
    let left = reach(px, py, -1.0, 0.0, 1.5, REACH_X);
    let right = reach(px, py, 1.0, 0.0, 1.5, REACH_X);
    let cx = px + 0.5 * (right - left);
    let radii = DEPTHS
        .iter()
        .map(|&depth| {
            (0..RAYS)
                .map(|k| {
                    let a = std::f64::consts::TAU * k as f64 / RAYS as f64;
                    reach(cx, py, a.cos(), a.sin(), depth, REACH_X)
                })
                .collect()
        })
        .collect();
    Some(Outline { front: [px, py, pz], centre: [cx, py], radii })
}

/// The outline mirrored left to right: ray k takes ray RAYS/2 - k.
pub fn mirrored(radii: &[f64]) -> Vec<f64> {
    (0..RAYS).map(|k| radii[(RAYS / 2 + RAYS - k) % RAYS]).collect()
}

/// The mean gap between two outlines over every ray of every depth (mm).
pub fn gap(a: &Outline, b: &Outline) -> f64 {
    let (mut s, mut n) = (0.0, 0);
    for (ra, rb) in a.radii.iter().zip(&b.radii) {
        for (x, y) in ra.iter().zip(rb) {
            s += (x - y).abs();
            n += 1;
        }
    }
    s / n as f64
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The movement of Tip fullness at 1, read on the base head (`tip` is the base head's nose tip mark, in the head's frame): the skin
/// beside the tip moves straight forward, out of the face, by up to 1 mm. Behind the front it grows from nothing at 2 mm to its full
/// push from 5.5 mm, and fades out from 9 to 14 mm, so the front point stays and the tip widens most where KOTOR's narrow tips are
/// wider than ours, 4 to 5 mm behind the front. Across, it grows from nothing at 0.5 mm from the midline to full from 3 mm, and fades out from 5 to 10 mm,
/// so the midline and the wings' outer sides stay. Up and down, it is full from 4 mm below the front point to 2 mm above, and fades
/// out over 5 mm below and 6 mm above. Skin that faces down or sideways, such as the underside of the tip, moves less, by its
/// normal's share of the forward direction: nothing when the normal points 45% or less forward and full at 95%. `FULLNESS` holds these bounds.
pub fn fullness_movement(base: &[V3], tris: &[[u32; 3]], tip: V3) -> Vec<V3> {
    fullness_movement_with(base, tris, tip, &FULLNESS)
}

/// The bounds of Tip fullness's push (mm, and the normal's forward share): behind the front it rises from `behind[0]` to `behind[1]`
/// and fades from `behind[2]` to `behind[3]`; across likewise with `across`; it is full from `down[0]` below the front point to `up[0]`
/// above, fading over `down[1]` and `up[1]`; and it grows with the normal's forward share from `normal[0]` to `normal[1]`.
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub behind: [f64; 4],
    pub across: [f64; 4],
    pub down: [f64; 2],
    pub up: [f64; 2],
    pub normal: [f64; 2],
}

/// The first version reached 8 to 13 mm across and moved skin facing 15% forward or more. Its low end turned 31 triangles on 8 heads
/// in the crease above the wing, so since 2026-11-23 (nose-fold) it fades out from 5 to 10 mm across and moves only skin facing 45%
/// forward or more, full at 95%.
pub const FULLNESS: Bounds = Bounds { behind: [2.0, 5.5, 9.0, 14.0], across: [0.5, 3.0, 5.0, 10.0], down: [4.0, 5.0], up: [2.0, 6.0], normal: [0.45, 0.95] };

pub fn fullness_movement_with(base: &[V3], tris: &[[u32; 3]], tip: V3, b: &Bounds) -> Vec<V3> {
    let frame = Frame::head();
    let normals = crate::checks::vertex_normals(base, tris);
    let forward = frame.axes[2];
    base.iter()
        .zip(&normals)
        .map(|(&p, n)| {
            let q = frame.local(p);
            let behind = tip[2] - q[2];
            let ramp = |x: f64, e: &[f64; 4]| smooth((x - e[0]) / (e[1] - e[0])) * (1.0 - smooth((x - e[2]) / (e[3] - e[2])));
            let wb = ramp(behind, &b.behind);
            let wx = ramp(q[0].abs(), &b.across);
            let dy = q[1] - tip[1];
            let wy = smooth((dy + b.down[0] + b.down[1]) / b.down[1]) * (1.0 - smooth((dy - b.up[0]) / b.up[1]));
            let nz = crate::dot(*n, forward);
            let wn = smooth((nz - b.normal[0]) / (b.normal[1] - b.normal[0]));
            let w = wb * wx * wy * wn;
            forward.map(|c| c * w / frame.scale)
        })
        .collect()
}

/// The bounds of Upper wing width's push (mm, and the normal's share of the sideways direction), as `Bounds` gives Tip fullness's.
#[derive(Clone, Copy, Debug)]
pub struct WingBounds {
    /// Above the widest row of the wings: nothing at `rise[0]`, full from `rise[1]`.
    pub rise: [f64; 2],
    /// Above the tip's height: full to `top[0]`, nothing from `top[1]`.
    pub top: [f64; 2],
    /// From the midline: nothing within `inner[0]`, full from `inner[1]`.
    pub inner: [f64; 2],
    /// Beyond the wings' widest half width: full to `outer[0]`, nothing from `outer[1]`.
    pub outer: [f64; 2],
    /// Behind the tip's front: nothing within `behind[0]`, full from `behind[1]`.
    pub behind: [f64; 2],
    pub normal: [f64; 2],
}

/// A first version had no bound behind the front. It moved the lower nose 5 mm behind the front, where Tip width is read from
/// below, so a solve held to live could not use it on Kenobi. Since then it starts 5.5 mm behind the front. Its ends turned triangles
/// where its push faded into the cheek and below the wings, 18 at -4 and 16 at +3, so since round 6 it fades in over 3.5 mm above the
/// widest row instead of 2, and across from 2 mm inside the wings' widest half width to 6 mm beyond it instead of from 1 to 5 mm
/// beyond, and its range ends at +2.5, where nothing turns.
pub const UPPER_WING: WingBounds =
    WingBounds { rise: [0.0, 3.5], top: [2.0, 6.0], inner: [3.0, 6.0], outer: [-2.0, 6.0], behind: [5.5, 7.5], normal: [0.2, 0.7] };

/// The movement of Upper wing width at 1, read on the base head (`tip` and `wing_y` are the base head's nose tip mark and the height
/// of its wings' widest row, and `wing_half` half their width there, all in the head's frame): the skin of the upper part of each
/// wing moves straight out to the side, away from the midline, by up to 1 mm. Up and down it is full from 3.5 mm above the widest row
/// to 2 mm above the tip's height and fades out 6 mm above it, so the widest row and the wing's lower edge stay. Across it is nothing
/// within 3 mm of the midline, so the tip's front stays, and it fades out from 2 mm inside to 6 mm beyond the wings' widest half width, so the
/// cheek stays. Behind the tip's front it is nothing within 5.5 mm and full from 7.5 mm, so the lower nose where Tip width is read from
/// below stays. Skin that faces forward moves less, by its normal's share of the sideways direction, so the push does not slide skin
/// along the surface: nothing at 20% or less and full at 70%.
pub fn upper_wing_movement(base: &[V3], tris: &[[u32; 3]], tip: V3, wing_y: f64, wing_half: f64, b: &WingBounds) -> Vec<V3> {
    let frame = Frame::head();
    let normals = crate::checks::vertex_normals(base, tris);
    let across = frame.axes[0];
    base.iter()
        .zip(&normals)
        .map(|(&p, n)| {
            let q = frame.local(p);
            let up_from_row = q[1] - wing_y;
            let above_tip = q[1] - tip[1];
            let wy = smooth((up_from_row - b.rise[0]) / (b.rise[1] - b.rise[0])) * (1.0 - smooth((above_tip - b.top[0]) / (b.top[1] - b.top[0])));
            let x = q[0].abs();
            let wx = smooth((x - b.inner[0]) / (b.inner[1] - b.inner[0])) * (1.0 - smooth((x - wing_half - b.outer[0]) / (b.outer[1] - b.outer[0])));
            let wb = smooth((tip[2] - q[2] - b.behind[0]) / (b.behind[1] - b.behind[0]));
            let side = q[0].signum();
            let nx = crate::dot(*n, across) * side;
            let wn = smooth((nx - b.normal[0]) / (b.normal[1] - b.normal[0]));
            let w = wy * wx * wb * wn * side;
            across.map(|c| c * w / frame.scale)
        })
        .collect()
}

/// The wing's corner controls work in the level cut at the tip's height (`nose_slices`' wings slice). A point's place in that cut is
/// its angle about a vertical line on the midline `CORNER_DEPTH` mm behind the base head's tip: 0 degrees straight ahead, 90 straight
/// to the side. KOTOR's corner, where the tip's front turns into the wing's side, sits a median of 7.9 mm out and 3.3 mm behind the
/// front on its 45 game heads, which is 36 degrees, and ours a median of 4.9 mm out and 1.5 mm behind, which is 21 degrees.
pub const CORNER_DEPTH: f64 = 14.0;

/// A push across the cut: each `(centre, half width, amount)` is a tent in the angle, rounded over `round` degrees at its peak and
/// its feet, and the tents add up. Up and down it is full from `down[0]` below the tip's height to `up[0]` above it, and fades out
/// over `down[1]` and `up[1]`. Skin moves by its normal's share of the push's direction: nothing at `normal[0]` or less, full at
/// `normal[1]`, so the push does not slide skin along the surface.
#[derive(Clone, Debug)]
pub struct CornerPush {
    pub tents: &'static [(f64, f64, f64)],
    pub round: f64,
    pub down: [f64; 2],
    pub up: [f64; 2],
    pub normal: [f64; 2],
}

impl CornerPush {
    /// The push at angle `a` (degrees), before the height and the normal are taken into account (mm).
    pub fn at(&self, a: f64) -> f64 {
        // a tent rounded by averaging it over `round` degrees, so its peak and feet do not fold the skin
        let n = 9;
        let tent = |x: f64| self.tents.iter().map(|&(c, h, k)| k * (1.0 - (x - c).abs() / h).max(0.0)).sum::<f64>();
        (0..n).map(|i| tent(a + self.round * (i as f64 / (n - 1) as f64 - 0.5))).sum::<f64>() / n as f64
    }
}

// The base head's mesh is coarse at the tip. Each row of the cut has four vertices on each side beyond the midline: the front's edge
// at 21 to 26 degrees, KOTOR's corner at 37 to 43, the wing's side at 54 to 62 and the cheek's edge at 74 to 86. The controls'
// tents are centred on those columns, since a push between two columns only moves both a little.

/// Tip corner: the column at KOTOR's corner, 41 degrees, pushed out and the columns on each side of it drawn in by half as much, so
/// the corner sharpens while the nose's size in the cut barely changes. At 1 the corner moves out 0.5 mm.
pub const TIP_CORNER: CornerPush =
    CornerPush { tents: &[(41.0, 12.0, 0.5), (23.0, 12.0, -0.25), (59.0, 12.0, -0.25)], round: 3.0, down: [1.5, 3.0], up: [1.5, 4.0], normal: [0.3, 0.7] };

/// Tip corner place: the front's edge, 23 degrees out, drawn in and the two columns beyond it pushed out by half as much, so the
/// turn moves out from where ours sits to where KOTOR's does. At 1 the front's edge moves in 0.5 mm. A first version pushed only the
/// column at 41 degrees out, which made it nearly the same push as Tip corner, and the solve played the two against each other.
pub const CORNER_PLACE: CornerPush =
    CornerPush { tents: &[(23.0, 12.0, -0.5), (41.0, 12.0, 0.25), (59.0, 12.0, 0.25)], round: 3.0, down: [1.5, 3.0], up: [1.5, 4.0], normal: [0.3, 0.7] };

/// Wing shoulder: the wing's side, 59 degrees out, drawn in, with nothing from 71 degrees out, so the wing steps out to the cheek in a
/// concave shoulder. At 1 the side moves in 0.5 mm.
pub const WING_SHOULDER: CornerPush =
    CornerPush { tents: &[(59.0, 12.0, -0.5)], round: 3.0, down: [1.5, 3.0], up: [1.5, 4.0], normal: [0.3, 0.7] };

/// How strongly each corner control's push is smoothed over the mesh before it is added (the implicit smoothing's strength). The build
/// smooths ordinary sliders at 3.0, which would round the corner off.
/// Unsmoothed, Tip corner turned triangles on 32 heads at +4 and Tip corner place on 15 heads at -4; at 1.0 they turn 1 to 3 at each
/// end, and the solve held to live reaches 0.42 mm on the wings instead of 0.38.
pub const CORNER_SMOOTHING: f64 = 1.0;

/// The movement of a corner control at 1, read on the base head (`tip` is its nose tip mark in the head's frame).
pub fn corner_movement(base: &[V3], tris: &[[u32; 3]], tip: V3, b: &CornerPush) -> Vec<V3> {
    let frame = Frame::head();
    let normals = crate::checks::vertex_normals(base, tris);
    base.iter()
        .zip(&normals)
        .map(|(&p, n)| {
            let q = frame.local(p);
            let (x, z) = (q[0], q[2] - (tip[2] - CORNER_DEPTH));
            if z <= 0.0 {
                return [0.0; 3];
            }
            let a = x.abs().atan2(z).to_degrees();
            let push = b.at(a);
            if push == 0.0 {
                return [0.0; 3];
            }
            let dy = q[1] - tip[1];
            let wy = smooth((dy + b.down[0] + b.down[1]) / b.down[1]) * (1.0 - smooth((dy - b.up[0]) / b.up[1]));
            let r = a.to_radians();
            // the push's direction, straight out from the vertical line in the cut, in the head's frame
            let out = [x.signum() * r.sin(), 0.0, r.cos()];
            let dir: V3 = std::array::from_fn(|c| out[0] * frame.axes[0][c] + out[2] * frame.axes[2][c]);
            let wn = smooth((crate::dot(*n, dir) - b.normal[0]) / (b.normal[1] - b.normal[0]));
            let w = push * wy * wn;
            dir.map(|c| c * w / frame.scale)
        })
        .collect()
}

#[cfg(not(target_arch = "wasm32"))]
pub mod tools {
    use super::*;
    use crate::mesh::input::Input;
    use crate::nose_base::{self, Base, OUTLINE_STEP};
    use crate::nose_profile;
    use std::path::Path;

    /// `sliders nosetip <command> <data> ...`; returns false for an unknown command.
    pub fn run(command: &str, args: &[String], data: &Path, input: &Input) -> bool {
        match command {
            "make" => make(args, data, input),
            "checks" => checks(args, data, input),
            "solve" => solve_all(args, data, input),
            "ends" => ends(args, data, input),
            "page" => page(args, data, input),
            "sweep" => sweep(args, data, input),
            "grade" => grade(args, data, input),
            "passtest" => passtest(args, data, input),
            "corners" => corners(args, data, input),
            "wingpower" => wing_power(args, data, input),
            "wingmake" => wing_make(args, data, input),
            "wingholds" => wing_holds(args, data, input),
            "wingdof" => wing_dof(args, data, input),
            "cornermake" => corner_make(args, data, input),
            _ => return false,
        }
        true
    }

    fn var(k: &str) -> String {
        std::env::var(k).unwrap_or_else(|_| panic!("{k} is not set"))
    }

    fn env_or(k: &str, d: f64) -> f64 {
        std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
    }

    fn read_f32(path: &str) -> Vec<f32> {
        let b = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
    }

    fn built(flat: &[f32], i: usize, vc: usize) -> Vec<V3> {
        flat[i * vc * 3..(i + 1) * vc * 3].chunks_exact(3).map(|c| [c[0] as f64, c[1] as f64, c[2] as f64]).collect()
    }

    fn kit_surface(v: &[V3], f: &[[u32; 3]]) -> Surface {
        let nose = crate::feature::by_key("nose").unwrap();
        Surface::within(v, f, &Frame::head(), &nose.window())
    }

    /// The tip's outline and the hollow beside the tip of a head given as positions.
    pub fn read_tip(v: &[V3], f: &[[u32; 3]]) -> Option<(Outline, f64)> {
        let s = kit_surface(v, f);
        let tip = crate::measure::measure(&s).ok()?.marks.tip;
        let o = outline(&s, tip)?;
        Some((o, crate::nose::tip_hollow(&s, tip)))
    }

    fn base_tip(input: &Input) -> V3 {
        let mesh = input.head_mesh();
        let s = kit_surface(&mesh.base, &mesh.triangles);
        crate::measure::measure(&s).expect("the base head's nose").marks.tip
    }

    /// `sliders nosetip make <data> <live set.json> <out.json>`: the live nose set with Tip fullness added (`NT_LOW`, `NT_HIGH`).
    fn make(args: &[String], _data: &Path, input: &Input) {
        let mesh = input.head_mesh();
        let tip = base_tip(input);
        eprintln!("base head's tip mark {tip:.2?}");
        let mut set: crate::set::SliderSet = serde_json::from_str(&std::fs::read_to_string(&args[4]).unwrap()).unwrap();
        assert!(set.sliders.iter().all(|s| s.name != "Tip fullness"), "the live set already has Tip fullness");
        // NT_BOUNDS: 14 numbers in place of FULLNESS (behind 4, across 4, down 2, up 2, normal 2), for trying other bounds
        let bounds = std::env::var("NT_BOUNDS").ok().map_or(FULLNESS, |t| {
            let v: Vec<f64> = t.split(',').map(|x| x.parse().unwrap()).collect();
            assert_eq!(v.len(), 14, "NT_BOUNDS needs 14 numbers");
            Bounds { behind: [v[0], v[1], v[2], v[3]], across: [v[4], v[5], v[6], v[7]], down: [v[8], v[9]], up: [v[10], v[11]], normal: [v[12], v[13]] }
        });
        eprintln!("Tip fullness bounds {bounds:?}");
        let mut s = crate::set::Slider::from_movement("Tip fullness", "proportion", "mm", &fullness_movement_with(&mesh.base, &mesh.triangles, tip, &bounds));
        s.group = "tip".into();
        s.low = env_or("NT_LOW", -3.0);
        s.high = env_or("NT_HIGH", 4.0);
        s.hint = "Seen from the front, how full the sides of the tip are between its front point and the wings. A higher value brings \
                  the skin beside the tip forward, so the tip widens steadily back into the wings. A lower value sinks it back, so the tip \
                  stands out from the wings as a ball. The tip's front point and the wings' outer sides do not move."
            .into();
        set.sliders.push(s);
        std::fs::write(&args[5], serde_json::to_string(&set).unwrap()).unwrap();
        eprintln!("wrote {} with {} sliders", args[5], set.sliders.len());
    }

    fn median(mut v: Vec<f64>) -> f64 {
        v.sort_by(f64::total_cmp);
        if v.is_empty() { f64::NAN } else { v[v.len() / 2] }
    }

    /// `sliders nosetip checks <data> <out.json>`: the outline on KOTOR's 57 meshes, with check 1 (a head's left side against its own
    /// right, against two heads) and check 3 (how often a head's mirrored outline is nearest its own), on the game's heads (not mods).
    fn checks(args: &[String], _data: &Path, input: &Input) {
        let world = crate::heads::World::load(input, crate::feature::by_key("nose").unwrap());
        let read = crate::heads::parallel(world.heads.len(), crate::heads::threads(), |i| {
            let h = &world.heads[i];
            read_tip(&h.kotor_v, &h.kotor_f).map(|r| (h.name.clone(), r))
        });
        let got: Vec<(String, (Outline, f64))> = read.into_iter().flatten().collect();
        let game: Vec<&(String, (Outline, f64))> = got.iter().filter(|g| !g.0.starts_with("mod_")).collect();
        let mean_abs = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f64>() / a.len() as f64;
        let mut lines = Vec::new();
        for (k, depth) in DEPTHS.iter().enumerate() {
            let wobble = median(game.iter().map(|g| mean_abs(&g.1.0.radii[k], &mirrored(&g.1.0.radii[k]))).collect());
            let mut between = Vec::new();
            for (a, ga) in game.iter().enumerate() {
                for gb in &game[a + 1..] {
                    between.push(mean_abs(&ga.1.0.radii[k], &gb.1.0.radii[k]));
                }
            }
            let between = median(between);
            lines.push(format!("depth {depth} mm: KOTOR's left against right {wobble:.2} mm, between heads {between:.2} mm, ratio {:.1}", between / wobble));
        }
        let all = |a: &Outline, b: &Outline| a.radii.iter().zip(&b.radii).map(|(x, y)| mean_abs(x, &mirrored(y))).sum::<f64>();
        let own = game
            .iter()
            .filter(|g| {
                let mine = all(&g.1.0, &g.1.0);
                game.iter().all(|o| o.0 == g.0 || all(&g.1.0, &o.1.0) >= mine)
            })
            .count();
        lines.push(format!("check 3: the mirrored outline is nearest its own on {own} of {} game heads", game.len()));
        for l in &lines {
            eprintln!("{l}");
        }
        let doc = serde_json::json!({"lines": lines, "heads": got.iter().map(|g| (g.0.clone(), serde_json::json!({"outline": g.1.0, "hollow": g.1.1}))).collect::<serde_json::Map<_, _>>()});
        std::fs::write(&args[4], serde_json::to_string(&doc).unwrap()).unwrap();
    }

    // ---------- the solve, after `nose_base`'s ----------

    const MARK_LOWER: f64 = 1.0;
    const MARK_WING_LINE: f64 = 1.55;
    const MARK_BELOW: f64 = 1.13;
    const MARK_ABOVE: f64 = 1.17;
    const MARK_WING_LOW: f64 = 1.07;
    const MARK_CREASE: f64 = 2.0;
    const MARK_PROFILE: f64 = 0.15;
    const PRIOR: f64 = 0.01;
    /// The tip outline's mark (mm of mean gap over one depth's rays), a little over twice KOTOR's own left-right wobble.
    const MARK_OUTLINE: f64 = 0.35;
    /// The groups of sliders the solve moves unless `NT_FREE` names them: the lower nose. The root and the bridge keep their live values.
    const LOWER_GROUPS: [&str; 3] = ["tip", "wings", "base"];
    /// The hollow guard's mark (mm): a hollow this much deeper than its allowance costs as much as one row at its mark.
    const MARK_HOLLOW: f64 = 0.05;

    fn fixed_gaps(kotor: &[[f64; 2]], ours: &[[f64; 2]], mark: f64, missing: f64, out: &mut Vec<f64>) {
        let pts: Vec<&[f64; 2]> = kotor.iter().filter(|k| !k[1].is_nan()).collect();
        let w = 1.0 / (mark * (pts.len().max(1) as f64).sqrt());
        for k in pts {
            let o = ours.iter().find(|o| (o[0] - k[0]).abs() < 0.01 * OUTLINE_STEP).map(|o| o[1]).unwrap_or(f64::NAN);
            out.push(if o.is_nan() { missing } else { (o - k[1]) * w });
        }
    }

    fn base_rows(k: &Base, o: &Base, out: &mut Vec<f64>) {
        fixed_gaps(&k.lower, &o.lower, MARK_LOWER, 2.0, out);
        fixed_gaps(&k.below, &o.below, MARK_BELOW, 2.0, out);
        fixed_gaps(&k.above, &o.above, MARK_ABOVE, 2.0, out);
        fixed_gaps(&k.wing, &o.wing, MARK_WING_LINE, 2.0, out);
        let num = |a: f64, b: f64, m: f64| if a.is_nan() || b.is_nan() { 0.0 } else { (a - b) / m };
        out.push(num(o.wing_low, k.wing_low, MARK_WING_LOW));
        out.push(num(o.crease_top, k.crease_top, MARK_CREASE));
    }

    /// The pass mark of the fine side profile's scores in decision 72's tolerance (mm), `nose_profile`'s own.
    const PROFILE_MARK: f64 = 0.4;
    /// How strongly the solve pushes back a measure that reads worse than live's (decision 72), per mark of excess.
    const HINGE: f64 = 20.0;

    /// The measures decision 72 holds a head to, with their pass marks, in the order of `measure_values`: the gap to KOTOR of the
    /// kit's proportions and outlines, the fine side profile's scores, the base's lines from below and the side, and the tip's
    /// outline from the front.
    fn measure_names(f: &dyn crate::feature::Feature, marks: &crate::feature::Scale) -> Vec<(String, f64)> {
        let mut out: Vec<(String, f64)> = f.proportions().iter().zip(&marks.proportions).map(|(p, &k)| (p.key.to_string(), k)).collect();
        out.extend(f.outlines().iter().zip(&marks.outlines).map(|(o, &k)| (format!("outline {}", o.key), k)));
        for n in ["profile bridge", "profile whole", "profile swing"] {
            out.push((n.into(), PROFILE_MARK));
        }
        for (n, k) in [("base lower", MARK_LOWER), ("base below", MARK_BELOW), ("base above", MARK_ABOVE), ("base wing", MARK_WING_LINE), ("base wing low", MARK_WING_LOW), ("base crease top", MARK_CREASE)] {
            out.push((n.into(), k));
        }
        out.push(("tip outline".into(), MARK_OUTLINE));
        out
    }

    fn line_gap(a: &[[f64; 2]], b: &[[f64; 2]]) -> f64 {
        let g: Vec<f64> = a.iter().filter(|k| !k[1].is_nan()).filter_map(|k| b.iter().find(|o| (o[0] - k[0]).abs() < 0.01 * OUTLINE_STEP).map(|o| (o[1] - k[1]).abs())).filter(|x| !x.is_nan()).collect();
        if g.is_empty() { f64::NAN } else { g.iter().sum::<f64>() / g.len() as f64 }
    }

    /// Each measure of `measure_names` for our head against the target's KOTOR head (mm or the proportion's unit); NaN where either
    /// side cannot be read.
    fn measure_values(f: &dyn crate::feature::Feature, marks: &crate::feature::Scale, t: &Target, kit: Option<&crate::feature::Measured>, fine: Option<&nose_profile::Fine>, base: Option<&Base>, tip: Option<&Outline>) -> Vec<f64> {
        let mut out: Vec<f64> = (0..f.proportions().len()).map(|i| kit.map_or(f64::NAN, |k| (k.proportions[i] - t.kit.proportions[i]).abs())).collect();
        for (o, def) in f.outlines().iter().enumerate() {
            out.push(match kit {
                Some(k) if !t.kit.outlines[o].is_empty() && !k.outlines[o].is_empty() => {
                    let g = crate::feature::outline_gaps(def, &t.kit.outlines[o], &k.outlines[o], marks.references[o]);
                    (g.iter().map(|x| x * x).sum::<f64>() / def.points as f64).sqrt()
                }
                _ => f64::NAN,
            });
        }
        match fine {
            Some(x) => {
                let (g, b) = nose_profile::gaps(t.fine, x);
                let sc = nose_profile::scores(&g, &b);
                out.extend([sc[0], sc[1], sc[3]]);
            }
            None => out.extend([f64::NAN; 3]),
        }
        match base {
            Some(o) => {
                let k = t.base;
                out.extend([line_gap(&k.lower, &o.lower), line_gap(&k.below, &o.below), line_gap(&k.above, &o.above), line_gap(&k.wing, &o.wing), (o.wing_low - k.wing_low).abs(), (o.crease_top - k.crease_top).abs()]);
            }
            None => out.extend([f64::NAN; 6]),
        }
        out.push(tip.map_or(f64::NAN, |o| gap(t.tip, o)));
        out
    }

    /// `measure_values` of a whole head.
    fn measured_on(f: &dyn crate::feature::Feature, marks: &crate::feature::Scale, t: &Target, full: &[V3], tris: &[[u32; 3]], frame: &Frame, window: &crate::measure::Window) -> Vec<f64> {
        let kit = f.measure(&Surface::within(full, tris, frame, window)).ok();
        let fine = nose_profile::read(&nose_base::surface(full, tris)).ok();
        let base = nose_base::read(full, tris).ok();
        let tip = read_tip(full, tris);
        measure_values(f, marks, t, kit.as_ref(), fine.as_ref(), base.as_ref(), tip.as_ref().map(|x| &x.0))
    }

    /// The tip's rows: the outline's gap on every ray of every depth, and the hollow beyond `allow`.
    fn tip_rows(k: &Outline, o: &Outline, hollow: f64, allow: f64, out: &mut Vec<f64>) {
        let w = 1.0 / (MARK_OUTLINE * (RAYS as f64).sqrt());
        for (rk, ro) in k.radii.iter().zip(&o.radii) {
            out.extend(rk.iter().zip(ro).map(|(a, b)| (b - a) * w));
        }
        out.push((hollow - allow).max(0.0) / MARK_HOLLOW);
    }

    /// The head viewer 2 shows: viewer 2's head with the nose at 0, plus the nose sliders' smoothed movement.
    struct Shown {
        base: Vec<V3>,
        zero: Vec<V3>,
        triangles: Vec<[u32; 3]>,
    }

    /// With the pass on, `sh.base` and `sh.zero` must be built without it, and it runs once here on the whole head, as viewer 2 runs it.
    fn shown(ev: &crate::solve::Evaluator, sh: &Shown, v: &[f64]) -> Vec<V3> {
        let mut full = sh.base.clone();
        for ((&i, p), z) in ev.vertices.iter().zip(crate::nose_sym::held(|| ev.positions(v))).zip(&sh.zero) {
            for c in 0..3 {
                full[i as usize][c] += p[c] - z[c];
            }
        }
        // viewer 2 runs the symmetry pass on the whole built head, after every feature
        if crate::nose_sym::on() {
            crate::nose_sym::apply(&mut full, &sh.triangles);
        }
        full
    }

    struct Target<'a> {
        kit: &'a crate::feature::Measured,
        fine: &'a nose_profile::Fine,
        base: &'a Base,
        tip: &'a Outline,
        allow: f64,
        /// With `LIVE_DUMP`: live's value of each measure of `measure_names` and their marks, which the solve keeps from reading worse.
        live: Option<(&'a [f64], &'a [(String, f64)])>,
        /// For the wing power test: KOTOR's wings slice, and whether the wing rows are the only rows.
        wings: Option<(&'a crate::nose_slices::Slice, bool)>,
    }

    /// The wings slice's rows: on each side, 40 points along our outline and 40 along KOTOR's, each one's distance to the other
    /// outline, scaled so that the rows cost as much as one row at `WING_MARK` when the mean distance is `WING_MARK`.
    const WING_MARK: f64 = 0.19;
    const WING_POINTS: usize = 40;

    fn wing_rows(k: &crate::nose_slices::Slice, full: &[V3], tris: &[[u32; 3]], frame: &Frame, out: &mut Vec<f64>) {
        use crate::nose_slices::{level_index, read_levels, resampled, to_line};
        let nose = crate::feature::by_key("nose").unwrap();
        let ours = read_levels(&Surface::within(full, tris, frame, &nose.window())).and_then(|l| l[level_index("wings")].clone());
        let w = 1.0 / (WING_MARK * ((4 * WING_POINTS) as f64).sqrt());
        let rows_of = |kh: Vec<[f64; 2]>, oh: Vec<[f64; 2]>, out: &mut Vec<f64>| {
            let (kh, oh) = (resampled(&kh, WING_POINTS), resampled(&oh, WING_POINTS));
            if oh.len() < 2 || kh.len() < 2 {
                out.extend(std::iter::repeat_n(5.0 * w, 2 * WING_POINTS));
                return;
            }
            out.extend(oh.iter().map(|p| to_line(*p, &kh) * w));
            out.extend(kh.iter().map(|p| to_line(*p, &oh) * w));
        };
        for side in 0..2 {
            rows_of(k.half(side), ours.as_ref().map(|o| o.half(side)).unwrap_or_default(), out);
        }
        // WP_SHAPE: the same rows again with our outline scaled to KOTOR's size, as `nose_slices::shape_only` scores it
        if std::env::var("WP_SHAPE").is_ok() {
            let depth = crate::nose_slices::levels()[level_index("wings")].depth;
            let scaled = ours.as_ref().map(|o| crate::nose_slices::shape_only(k, o, depth).scale);
            for side in 0..2 {
                let (kh, oh) = match (scaled, &ours) {
                    (Some(sc), Some(o)) => {
                        let d = depth.min(depth * sc) + 1e-9;
                        (
                            k.half(side).into_iter().filter(|p| p[1] >= -d).collect(),
                            o.half(side).into_iter().map(|p| [p[0] * sc, p[1] * sc]).filter(|p| p[1] >= -d).collect(),
                        )
                    }
                    _ => (k.half(side), Vec::new()),
                };
                rows_of(kh, oh, out);
            }
        }
    }

    fn rows(ev: &crate::solve::Evaluator, sh: &Shown, tris: &[[u32; 3]], t: &Target, marks: &crate::feature::Scale, v: &[f64], spread: &[f64]) -> Option<Vec<f64>> {
        let full = shown(ev, sh, v);
        if let Some((k, true)) = t.wings {
            let mut r = Vec::new();
            wing_rows(k, &full, tris, &ev.frame, &mut r);
            r.extend(v.iter().zip(spread).map(|(x, s)| PRIOR.sqrt() * x / s));
            return Some(r);
        }
        let s = nose_base::surface(&full, tris);
        let kit = ev.feature.measure(&Surface::within(&full, tris, &ev.frame, &ev.feature.window())).ok()?;
        let fine = nose_profile::read(&s).ok()?;
        let b = nose_base::read(&full, tris).ok()?;
        let (o, hollow) = read_tip(&full, tris)?;
        let mut r = crate::solve::gaps(ev.feature, &kit, t.kit, marks);
        let (g, _) = nose_profile::gaps(t.fine, &fine);
        let k = 1.0 / (MARK_PROFILE * (g.len() as f64).sqrt());
        r.extend(g.iter().map(|x| x * k));
        base_rows(t.base, &b, &mut r);
        tip_rows(t.tip, &o, hollow, t.allow, &mut r);
        if let Some((k, false)) = t.wings {
            wing_rows(k, &full, tris, &ev.frame, &mut r);
        }
        if let Some((live, names)) = t.live {
            let now = measure_values(ev.feature, marks, t, Some(&kit), Some(&fine), Some(&b), Some(&o));
            for ((x, l), (_, mark)) in now.iter().zip(live).zip(names) {
                if !l.is_nan() {
                    r.push(if x.is_nan() { HINGE } else { HINGE * (x - l - 0.01 * mark).max(0.0) / mark });
                }
            }
        }
        r.extend(v.iter().zip(spread).map(|(x, s)| PRIOR.sqrt() * x / s));
        Some(r)
    }

    struct Fit {
        values: Vec<f64>,
        cost: f64,
    }

    #[allow(clippy::too_many_arguments)]
    fn descend(ev: &crate::solve::Evaluator, sh: &Shown, tris: &[[u32; 3]], t: &Target, marks: &crate::feature::Scale, spread: &[f64], start: &[f64], bounds: &[[f64; 2]], free: &[bool]) -> Fit {
        let k = start.len();
        let mut v: Vec<f64> = start.iter().zip(bounds).map(|(x, b)| x.clamp(b[0], b[1])).collect();
        let cost = |r: &[f64]| r.iter().map(|x| x * x).sum::<f64>();
        let Some(mut r) = rows(ev, sh, tris, t, marks, &v, spread) else { return Fit { values: v, cost: f64::INFINITY } };
        let mut c = cost(&r);
        let mut mu = 1e-2;
        for _ in 0..30 {
            let m = r.len();
            let mut jac = vec![vec![0.0; k]; m];
            for j in (0..k).filter(|&j| free[j]) {
                let h = 0.05 * spread[j];
                let h = if v[j] + h > bounds[j][1] { -h } else { h };
                let mut w = v.clone();
                w[j] += h;
                if let Some(rj) = rows(ev, sh, tris, t, marks, &w, spread) {
                    for i in 0..m.min(rj.len()) {
                        jac[i][j] = (rj[i] - r[i]) / h;
                    }
                }
            }
            let mut jtj = nalgebra::DMatrix::<f64>::zeros(k, k);
            let mut jtr = nalgebra::DVector::<f64>::zeros(k);
            for i in 0..m {
                for a in 0..k {
                    jtr[a] += jac[i][a] * r[i];
                    for b in 0..k {
                        jtj[(a, b)] += jac[i][a] * jac[i][b];
                    }
                }
            }
            let mut improved = false;
            for _ in 0..8 {
                let mut a = jtj.clone();
                for d in 0..k {
                    a[(d, d)] += mu * (jtj[(d, d)] + 1e-9) + if free[d] { 0.0 } else { 1e9 };
                }
                let Some(step) = a.cholesky().map(|ch| ch.solve(&(-&jtr))) else {
                    mu *= 10.0;
                    continue;
                };
                let w: Vec<f64> = v.iter().zip(step.iter()).zip(bounds).map(|((x, s), b)| (x + s).clamp(b[0], b[1])).collect();
                if let Some(rw) = rows(ev, sh, tris, t, marks, &w, spread) {
                    let cw = cost(&rw);
                    if cw < c {
                        improved = c - cw > 1e-6 * c.max(1e-9);
                        v = w;
                        r = rw;
                        c = cw;
                        mu = (mu * 0.3).max(1e-6);
                        break;
                    }
                }
                mu *= 10.0;
            }
            if !improved {
                break;
            }
        }
        Fit { values: v, cost: c }
    }

    /// `sliders nosetip solve <data> <out.json>` with `SLIDERS_SET` (the nose set with Tip fullness), `LIVE_SET` (viewer 2's nose set),
    /// `NOSE_VALUES` (viewer 2's values, as `dump.mjs` writes them, nose first), `NB_VIEWER` (viewer 2's heads with the nose at 0, built
    /// without the symmetry pass, which `shown` runs on the whole head when `NOSE_SYM=1`), optionally `LIVE_DUMP` (viewer 2's live heads,
    /// which then hold every measure to decision 72) and
    /// optionally `NT_HEADS=a,b` and `NT_FREE=a,b` (the sliders that may move, by name; by default those of `LOWER_GROUPS`). Each head is solved from its
    /// live values against the kit's nose rows, the fine side profile, the base's rows and the tip's outline from the front, with the
    /// hollow beside the tip held as a guard: it costs only where it is deeper than the base head's or the live head's, whichever is
    /// deeper. Tip fullness is tried from 0 and from both halves of its range. The head then keeps the largest share of its move (1,
    /// 0.75, 0.5, 0.25) that has no more folded triangles near the nose than live, fewer than three of the kit's rows worse than live by
    /// more than half their mark, a side profile no worse (bridge gap +0.05 mm, swing +0.25 mm), a base cost no more than 5% over
    /// live's, a hollow no deeper than its allowance plus 0.05 mm, and a tip outline gap at least 0.05 mm smaller than live's.
    fn solve_all(args: &[String], data: &Path, input: &Input) {
        use crate::heads::World;
        use crate::set::{SMOOTHING, SliderSet};
        let world = World::load(input, crate::feature::by_key("nose").unwrap());
        let f = world.feature;
        let set: SliderSet = serde_json::from_str(&std::fs::read_to_string(var("SLIDERS_SET")).unwrap()).unwrap();
        let live_set: SliderSet = serde_json::from_str(&std::fs::read_to_string(var("LIVE_SET")).unwrap()).unwrap();
        let m = crate::checks::Marks::read(&data.join(f.files().marks));
        let spread: Vec<f64> = set
            .sliders
            .iter()
            .map(|s| if s.measure.is_empty() { 0.25 * (s.high - s.low) } else { m.spread_p[crate::feature::proportion_index(f, &s.measure)] })
            .collect();
        let bounds: Vec<[f64; 2]> = set.sliders.iter().map(|s| [s.low, s.high]).collect();
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(var("NOSE_VALUES")).unwrap()).unwrap();
        let nose_count = v["sliders"][0]["count"].as_u64().expect("the dump's slider counts") as usize;
        assert_eq!(v["sliders"][0]["key"], "nose", "the dump's first feature is not the nose");
        assert_eq!(nose_count, live_set.sliders.len(), "the dump's nose has {nose_count} sliders and LIVE_SET has {}", live_set.sliders.len());
        let only: Option<Vec<String>> = std::env::var("NT_HEADS").ok().map(|s| s.split(',').map(String::from).collect());
        let viewer = read_f32(&var("NB_VIEWER"));
        let free_names: Option<Vec<String>> = std::env::var("NT_FREE").ok().map(|s| s.split(',').map(String::from).collect());
        let free: Vec<bool> = set.sliders.iter().map(|s| free_names.as_ref().map_or(LOWER_GROUPS.contains(&s.group.as_str()), |n| n.contains(&s.name))).collect();
        let jf = set.sliders.iter().position(|s| s.name == "Tip fullness");
        let smoothed = crate::solve::Smoothed::new(&set, &world.smoother);
        let window = f.window();
        let np = f.proportions().len();
        let vc = world.mesh.base.len();
        assert_eq!(viewer.len(), world.heads.len() * vc * 3, "NB_VIEWER does not hold 57 heads of {vc} vertices");
        let tris = world.mesh.triangles.clone();
        let base_hollow = read_tip(&set.build(&world.smoother, &world.mesh.base, &vec![0.0; set.sliders.len()]), &tris).expect("the base head's tip").1;
        let live_dump = std::env::var("LIVE_DUMP").ok().map(|p| read_f32(&p));
        if let Some(d) = &live_dump {
            assert_eq!(d.len(), world.heads.len() * vc * 3, "LIVE_DUMP does not hold 57 heads of {vc} vertices");
        }
        let names = measure_names(f, &m.marks);
        eprintln!("base head's hollow {base_hollow:.3} mm");
        let t0 = std::time::Instant::now();
        let out = crate::heads::parallel(world.heads.len(), crate::heads::threads(), |i| {
            let h = &world.heads[i];
            if only.as_ref().is_some_and(|o| !o.contains(&h.name)) {
                return None;
            }
            let kv = &h.kotor_v;
            let kfine = nose_profile::read(&nose_base::surface(kv, &h.kotor_f)).ok()?;
            let kbase = nose_base::read(kv, &h.kotor_f).ok()?;
            let (ktip, khollow) = read_tip(kv, &h.kotor_f)?;
            let live_vals: Vec<f64> = v["values"][&h.name].as_array().unwrap()[..nose_count].iter().map(|x| x.as_f64().unwrap()).collect();
            let start: Vec<f64> = set.sliders.iter().map(|s| live_set.sliders.iter().position(|l| l.name == s.name).map_or(0.0, |j| live_vals[j])).collect();
            let ev = crate::solve::Evaluator::with(f, &set, &smoothed, &world.smoother, &h.start, &tris, h.frame);
            let sh = Shown { base: built(&viewer, i, vc), zero: crate::nose_sym::held(|| ev.positions(&vec![0.0; set.sliders.len()])), triangles: tris.to_vec() };
            // with LIVE_DUMP, live is viewer 2's own live head, which the result is held to measure by measure (decision 72)
            let real_live = live_dump.as_ref().map(|d| built(d, i, vc));
            let live_full = real_live.clone().unwrap_or_else(|| shown(&ev, &sh, &start));
            let (ltip, lhollow) = read_tip(&live_full, &tris)?;
            let allow = base_hollow.max(lhollow.min(khollow.max(base_hollow)));
            // NT_SHOWN_CHECK: how far the solve's head at live's values lies from viewer 2's (a dump at those values), within the nose's window
            if let Ok(p) = std::env::var("NT_SHOWN_CHECK") {
                let ours = shown(&ev, &sh, &start);
                let theirs = built(&read_f32(&p), i, vc);
                let mut d: Vec<(f64, usize)> = (0..vc).filter(|&q| window.contains(h.frame.local(theirs[q]))).map(|q| (crate::length(crate::sub(ours[q], theirs[q])) * 1000.0, q)).collect();
                d.sort_by(|a, b| a.0.total_cmp(&b.0));
                let worst = d[d.len() - 1];
                let at = Frame::head().local(theirs[worst.1]);
                let in_pass = d.iter().filter(|x| { let q = Frame::head().local(theirs[x.1]); q[1] < -15.0 && q[1] > -61.0 && q[0].abs() < 27.0 }).map(|x| x.0).fold(0.0, f64::max);
                eprintln!("{:22} shown against viewer 2: median {:.4} mm, 95% {:.4} mm, largest {:.4} mm at ({:.1}, {:.1}, {:.1}), largest in the pass's reach {:.4} mm", h.name, d[d.len() / 2].0, d[d.len() * 95 / 100].0, worst.0, at[0], at[1], at[2], in_pass);
                return None;
            }
            let t0 = Target { kit: &h.kotor, fine: &kfine, base: &kbase, tip: &ktip, allow, live: None, wings: None };
            let live_m: Option<Vec<f64>> = real_live.as_ref().map(|lf| measured_on(f, &m.marks, &t0, lf, &tris, &ev.frame, &window));
            let target = Target { live: live_m.as_deref().map(|l| (l, names.as_slice())), ..t0 };
            let mut starts = vec![start.clone()];
            if let Some(j) = jf.filter(|&j| free[j]) {
                for x in [0.5 * set.sliders[j].high, 0.5 * set.sliders[j].low] {
                    let mut a = start.clone();
                    a[j] = x;
                    starts.push(a);
                }
            }
            let fit = starts
                .iter()
                .map(|s| descend(&ev, &sh, &tris, &target, &m.marks, &spread, s, &bounds, &free))
                .min_by(|a, b| a.cost.total_cmp(&b.cost))
                .unwrap();
            let before = world.smoother.smooth(&h.start, SMOOTHING);
            let near: Vec<u32> = (0..before.len() as u32).filter(|&q| window.contains(h.frame.local(before[q as usize]))).collect();
            let checker = crate::check::Checker::new(&world.mesh, &before, &near);
            let grade = |vals: &[f64]| {
                let full = shown(&ev, &sh, vals);
                let kit = f.measure(&Surface::within(&full, &tris, &ev.frame, &window)).ok();
                let fine = nose_profile::read(&nose_base::surface(&full, &tris)).ok().map(|x| {
                    let (g, b) = nose_profile::gaps(&kfine, &x);
                    nose_profile::scores(&g, &b)
                });
                let bcost = nose_base::read(&full, &tris).ok().map(|b| {
                    let mut br = Vec::new();
                    base_rows(&kbase, &b, &mut br);
                    br.iter().map(|x| x * x).sum::<f64>()
                });
                let tip = read_tip(&full, &tris).map(|(o, hl)| (gap(&ktip, &o), hl));
                let folds = checker.faults(&set.build(&world.smoother, &h.start, vals)).total();
                (kit, fine, bcost, tip, folds)
            };
            let row_gaps = |meas: &crate::feature::Measured| -> Vec<f64> {
                (0..np).map(|k| ((meas.proportions[k] - h.kotor.proportions[k]) / m.marks.proportions[k]).abs()).map(|x| if x.is_nan() { 0.0 } else { x }).collect()
            };
            let (lk, lfine, lcost, ltipg, mut lfolds) = grade(&start);
            let mut chosen = None;
            let mut tried = Vec::new();
            let mut violations = Vec::new();
            if let (Some(lm), Some(lf)) = (&live_m, &real_live) {
                // decision 72: no measure worse than live's by more than 2% of its mark, no more folded triangles than viewer 2's live head,
                // and a hollow no deeper than its allowance plus 0.05 mm. Share 0 keeps live's values, which with the pass is still a change.
                lfolds = checker.faults(lf).total();
                let mut best: Option<(f64, f64, Vec<f64>, Vec<serde_json::Value>)> = None;
                for share in [1.0, 0.75, 0.5, 0.25, 0.0] {
                    let vals: Vec<f64> = start.iter().zip(&fit.values).map(|(a, b)| a + share * (b - a)).collect();
                    let full = shown(&ev, &sh, &vals);
                    let now = measured_on(f, &m.marks, &target, &full, &tris, &ev.frame, &window);
                    let worse: Vec<serde_json::Value> = now
                        .iter()
                        .zip(lm)
                        .zip(&names)
                        .filter(|((x, l), (_, mark))| !l.is_nan() && (x.is_nan() || **x > **l + 0.02 * mark))
                        .map(|((x, l), (n, mark))| serde_json::json!({"measure": n, "live": l, "now": x, "worse": x - l, "share_of_mark": (x - l) / mark}))
                        .collect();
                    let nfolds = checker.faults(&full).total();
                    let hollow = read_tip(&full, &tris).map_or(f64::NAN, |t| t.1);
                    let hollow_ok = hollow <= allow.max(lhollow) + 0.05;
                    let excess: f64 = worse.iter().map(|w| w["share_of_mark"].as_f64().unwrap_or(1.0)).sum::<f64>() + nfolds.saturating_sub(lfolds) as f64 + if hollow_ok { 0.0 } else { 1.0 };
                    let pass = worse.is_empty() && nfolds <= lfolds && hollow_ok;
                    tried.push(serde_json::json!({"share": share, "folds": nfolds, "worse": worse, "hollow": hollow, "pass": pass}));
                    if pass {
                        chosen = Some((share, vals));
                        break;
                    }
                    if best.as_ref().is_none_or(|b| excess < b.0) {
                        best = Some((excess, share, vals, worse));
                    }
                }
                if chosen.is_none() {
                    let (_, share, vals, worse) = best.unwrap();
                    violations = worse;
                    chosen = Some((share, vals));
                }
            }
            for share in if live_m.is_some() { vec![] } else { vec![1.0, 0.75, 0.5, 0.25] } {
                let vals: Vec<f64> = start.iter().zip(&fit.values).map(|(a, b)| a + share * (b - a)).collect();
                let (nk, nfine, ncost, ntip, nfolds) = grade(&vals);
                let worse: Vec<usize> = match (&nk, &lk) {
                    (Some(a), Some(b)) => row_gaps(a).iter().zip(row_gaps(b)).enumerate().filter(|(_, (x, y))| **x > *y + 0.5).map(|(k, _)| k).collect(),
                    _ => (0..np).collect(),
                };
                let profile_ok = matches!((nfine, lfine), (Some(n), Some(l)) if n[0] <= l[0] + 0.05 && n[3] <= l[3] + 0.25);
                let base_ok = matches!((ncost, lcost), (Some(n), Some(l)) if n <= 1.05 * l + 1e-9);
                let tip_ok = matches!((ntip, ltipg), (Some(n), Some(l)) if n.0 <= l.0 - 0.05 && n.1 <= allow.max(l.1) + 0.05);
                let pass = nfolds <= lfolds && worse.len() < 3 && profile_ok && base_ok && tip_ok;
                tried.push(serde_json::json!({"share": share, "folds": nfolds, "worse_rows": worse, "profile": nfine, "base_cost": ncost, "tip": ntip, "pass": pass}));
                if pass {
                    chosen = Some((share, vals));
                    break;
                }
            }
            let (share, values) = chosen.unwrap_or((0.0, start.clone()));
            let (_, ffine, fcost, ftip, ffolds) = grade(&values);
            eprintln!(
                "{:22} share {share:4.2}  tip gap {:5.2} -> {:5.2}  hollow {:5.2} -> {:5.2}  fullness {:5.2}  tip width {:5.2} -> {:5.2}  folds {lfolds} -> {ffolds}",
                h.name,
                ltipg.map_or(f64::NAN, |t| t.0),
                ftip.map_or(f64::NAN, |t| t.0),
                ltipg.map_or(f64::NAN, |t| t.1),
                ftip.map_or(f64::NAN, |t| t.1),
                jf.map_or(f64::NAN, |j| values[j]),
                set.sliders.iter().position(|s| s.name == "Tip width").map_or(f64::NAN, |j| start[j]),
                set.sliders.iter().position(|s| s.name == "Tip width").map_or(f64::NAN, |j| values[j]),
            );
            let _ = ltip;
            Some((h.name.clone(), serde_json::json!({
                "share": share, "values": values, "solved": fit.values, "live": start, "cost": fit.cost,
                "live_tip": ltipg, "tip": ftip, "kotor_hollow": khollow, "allow": allow, "live_base_cost": lcost, "base_cost": fcost,
                "live_profile": lfine, "profile": ffine, "live_folds": lfolds, "folds": ffolds, "tried": tried, "violations": violations,
            })))
        });
        let heads: serde_json::Map<String, serde_json::Value> = out.into_iter().flatten().collect();
        let doc = serde_json::json!({"sliders": set.sliders.iter().map(|s| s.name.clone()).collect::<Vec<_>>(), "base_hollow": base_hollow, "heads": heads});
        std::fs::write(&args[4], serde_json::to_string_pretty(&doc).unwrap()).unwrap();
        eprintln!("solved in {:.1?}; wrote {}", t0.elapsed(), args[4]);
    }

    /// `sliders nosetip wingmake <data> <live set.json> <out.json>`: the live nose set with Upper wing width added (`NT_LOW`, `NT_HIGH`).
    fn wing_make(args: &[String], _data: &Path, input: &Input) {
        let mesh = input.head_mesh();
        let sm = crate::set::smoother(&mesh.base, &mesh.triangles, &mesh.keep);
        let s0 = kit_surface(&sm.smooth(&mesh.base, crate::set::SMOOTHING), &mesh.triangles);
        let nose = crate::measure::measure(&s0).expect("the base head's nose");
        let tip = nose.marks.tip;
        let wing_y = nose.marks.wings[0][1];
        let wing_half = 0.5 * (nose.marks.wings[1][0] - nose.marks.wings[0][0]).abs();
        eprintln!("base head's tip {tip:.2?}, widest wing row at {wing_y:.2} mm, half width {wing_half:.2} mm");
        let mut set: crate::set::SliderSet = serde_json::from_str(&std::fs::read_to_string(&args[4]).unwrap()).unwrap();
        assert!(set.sliders.iter().all(|s| s.name != "Upper wing width"), "the set already has Upper wing width");
        let movement = upper_wing_movement(&mesh.base, &mesh.triangles, tip, wing_y, wing_half, &UPPER_WING);
        let moved = movement.iter().filter(|m| m.iter().any(|c| c.abs() > 1e-6)).count();
        eprintln!("Upper wing width moves {moved} vertices of the base head");
        let mut s = crate::set::Slider::from_movement("Upper wing width", "proportion", "mm", &movement);
        s.group = "wings".into();
        s.low = env_or("NT_LOW", -4.0);
        s.high = env_or("NT_HIGH", 2.5);
        s.hint = "How wide the top of the wings is, near the height of the tip. A lower value draws the upper part of each wing in \
                  toward the tip, a higher value pushes it out. The tip's front and the wings' lower edge do not move."
            .into();
        set.sliders.push(s);
        std::fs::write(&args[5], serde_json::to_string(&set).unwrap()).unwrap();
        eprintln!("wrote {} with {} sliders", args[5], set.sliders.len());
    }

    /// `sliders nosetip cornermake <data> <set.json> <out.json>`: the set with Tip corner, Tip corner place and Wing shoulder added,
    /// each of kind "after" so that the build's smoothing does not round the corner off. `NT_CORNERS` names which to add, by default
    /// all three.
    fn corner_make(args: &[String], _data: &Path, input: &Input) {
        let mesh = input.head_mesh();
        // the movement is added after the smoothing, so it is read on the smoothed base head
        let sm = crate::set::smoother(&mesh.base, &mesh.triangles, &mesh.keep);
        let smoothed = sm.smooth(&mesh.base, crate::set::SMOOTHING);
        let tip = crate::measure::measure(&kit_surface(&smoothed, &mesh.triangles)).expect("the base head's nose").marks.tip;
        let mut set: crate::set::SliderSet = serde_json::from_str(&std::fs::read_to_string(&args[4]).unwrap()).unwrap();
        // Wing shoulder is left out by default: on the 10 KOTOR heads with a shoulder it took the shape gap's median only from 0.470 to
        // 0.468 mm, and no solved head grew a shoulder (round 6 of `kjk-nose-slices-2026-11-23.md`)
        let which = std::env::var("NT_CORNERS").unwrap_or_else(|_| "Tip corner,Tip corner place".into());
        for (name, push, low, high, hint) in [
            (
                "Tip corner",
                &TIP_CORNER,
                -4.0,
                4.0,
                "How sharply the front of the tip turns into the sides of the wings, seen from below. A higher value gives a crisp \
                 corner where the tip meets each wing, a lower value a soft, rounded turn. The nose's size, the widest part of the \
                 wings and their lower edge do not move.",
            ),
            (
                "Tip corner place",
                &CORNER_PLACE,
                -4.0,
                4.0,
                "How far out from the middle of the nose the corner between the tip and each wing sits, seen from below. A higher value \
                 moves the corner out and makes the front of the tip broader and flatter, a lower value moves it in toward the tip. The \
                 widest part of the wings and their lower edge do not move.",
            ),
            (
                "Wing shoulder",
                &WING_SHOULDER,
                -4.0,
                4.0,
                "Whether each wing steps out to the cheek or runs smoothly into it, seen from below. A higher value draws in the side of \
                 the wing so that it meets the cheek in a step, a lower value fills the side out so that it runs smoothly into the \
                 cheek. The tip and the wing's outer edge at the cheek do not move.",
            ),
        ] {
            if !which.split(',').any(|w| w == name) {
                continue;
            }
            assert!(set.sliders.iter().all(|s| s.name != name), "the set already has {name}");
            let mut movement = corner_movement(&smoothed, &mesh.triangles, tip, push);
            // the push smoothed lightly over the mesh, so that neighbouring vertices share it and the thin triangles between the
            // tip's columns do not turn over at the range's ends (NT_CORNER_SMOOTH, the implicit smoothing's strength, 0 for none)
            let strength = env_or("NT_CORNER_SMOOTH", CORNER_SMOOTHING);
            if strength > 0.0 {
                movement = sm.smooth(&movement, head_shape::smooth::Method::Implicit { strength });
            }
            let moved = movement.iter().filter(|m| m.iter().any(|c| c.abs() > 1e-6)).count();
            let largest = movement.iter().map(|m| crate::dot(*m, *m).sqrt()).fold(0.0, f64::max);
            eprintln!("{name} moves {moved} vertices of the base head, the largest by {:.3} mm at 1", largest * Frame::head().scale);
            if std::env::var("NT_CORNER_LIST").is_ok() {
                let frame = Frame::head();
                let normals = crate::checks::vertex_normals(&smoothed, &mesh.triangles);
                for (i, (p, n)) in smoothed.iter().zip(&normals).enumerate() {
                    let q = frame.local(*p);
                    let (x, z) = (q[0], q[2] - (tip[2] - CORNER_DEPTH));
                    let dy = q[1] - tip[1];
                    if x >= 0.0 && z > 0.0 && dy.abs() < 6.0 && z > 0.0 {
                        let a = x.atan2(z).to_degrees();
                        let r = a.to_radians();
                        let dir: V3 = std::array::from_fn(|c| r.sin() * frame.axes[0][c] + r.cos() * frame.axes[2][c]);
                        let m = crate::dot(movement[i], movement[i]).sqrt() * frame.scale;
                        eprintln!("  v{i:5} x {x:6.2} dy {dy:6.2} behind {:6.2} angle {a:5.1} n.dir {:5.2} moves {m:.3}", tip[2] - q[2], crate::dot(*n, dir));
                    }
                }
            }
            let mut s = crate::set::Slider::from_movement(name, "after", "mm", &movement);
            s.group = if name == "Wing shoulder" { "wings" } else { "tip" }.into();
            s.low = low;
            s.high = high;
            s.hint = hint.into();
            set.sliders.push(s);
        }
        std::fs::write(&args[5], serde_json::to_string(&set).unwrap()).unwrap();
        eprintln!("wrote {} with {} sliders", args[5], set.sliders.len());
    }

    /// `sliders nosetip wingholds <data> <out.json>` with `SLIDERS_SET` (a set with Upper wing width), `LIVE_SET`, `NOSE_VALUES`,
    /// `NB_VIEWER` and `WH_VALUES` (a `wingpower` output): for every head, viewer 2's head at live's values with Upper wing width at 0,
    /// at the value `WH_VALUES` solved for it (with every other slider at that solve's values), and at -2 and +2 with every other
    /// slider at live's. For each it reads the kit's widest wing row (its height and width), the width at live's widest row, Wing flare,
    /// the wing's lower edge (`nose_base`), and the tip's front point.
    fn wing_holds(args: &[String], data: &Path, input: &Input) {
        use crate::heads::World;
        use crate::set::SliderSet;
        let world = World::load(input, crate::feature::by_key("nose").unwrap());
        let f = world.feature;
        let set: SliderSet = serde_json::from_str(&std::fs::read_to_string(var("SLIDERS_SET")).unwrap()).unwrap();
        let live_set: SliderSet = serde_json::from_str(&std::fs::read_to_string(var("LIVE_SET")).unwrap()).unwrap();
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(var("NOSE_VALUES")).unwrap()).unwrap();
        let solved: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(var("WH_VALUES")).unwrap()).unwrap();
        let nose_count = v["sliders"][0]["count"].as_u64().unwrap() as usize;
        assert_eq!(nose_count, live_set.sliders.len(), "the dump's nose has {nose_count} sliders and LIVE_SET has {}", live_set.sliders.len());
        // WH_SLIDER: the slider whose holds are read, Upper wing width unless it names another; WH_AT: the values it is read at
        let which = std::env::var("WH_SLIDER").unwrap_or_else(|_| "Upper wing width".into());
        let j = set.sliders.iter().position(|s| s.name == which).unwrap_or_else(|| panic!("no slider {which} in SLIDERS_SET"));
        let at_values: Vec<f64> = std::env::var("WH_AT").unwrap_or_else(|_| "-2,2".into()).split(',').map(|x| x.parse().expect("WH_AT holds numbers")).collect();
        let viewer = read_f32(&var("NB_VIEWER"));
        let smoothed = crate::solve::Smoothed::new(&set, &world.smoother);
        let vc = world.mesh.base.len();
        let tris = world.mesh.triangles.clone();
        let window = f.window();
        let flare_k = crate::feature::proportion_index(f, "flare");
        let width_k = crate::feature::proportion_index(f, "width_wings");
        let tip_width_k = crate::feature::proportion_index(f, "width_tip");
        let out = crate::heads::parallel(world.heads.len(), crate::heads::threads(), |i| {
            let h = &world.heads[i];
            let live_vals: Vec<f64> = v["values"][&h.name].as_array().unwrap()[..nose_count].iter().map(|x| x.as_f64().unwrap()).collect();
            let start: Vec<f64> = set.sliders.iter().map(|s| live_set.sliders.iter().position(|l| l.name == s.name).map_or(0.0, |k| live_vals[k])).collect();
            let ev = crate::solve::Evaluator::with(f, &set, &smoothed, &world.smoother, &h.start, &tris, h.frame);
            let sh = Shown { base: built(&viewer, i, vc), zero: crate::nose_sym::held(|| ev.positions(&vec![0.0; set.sliders.len()])), triangles: tris.to_vec() };
            let read = |vals: &[f64], old_row: Option<f64>| -> serde_json::Value {
                let full = shown(&ev, &sh, vals);
                let s = Surface::within(&full, &tris, &ev.frame, &window);
                let Ok(n) = crate::measure::measure(&s) else { return serde_json::Value::Null };
                let kit = f.measure(&s).ok();
                let b = nose_base::read(&full, &tris).ok();
                let wings = crate::nose_slices::read_levels(&s).and_then(|l| l[crate::nose_slices::level_index("wings")].clone());
                serde_json::json!({
                    "wings_outline": wings.as_ref().map(|w| w.outline()), "tip_width": kit.as_ref().map(|k| k.proportions[tip_width_k]),
                    "row_y": n.marks.wings[0][1], "row_width": kit.as_ref().map(|k| k.proportions[width_k]),
                    "width_at_old_row": old_row.and_then(|y| crate::measure::wing_width_at(&s, y)),
                    "flare": kit.as_ref().map(|k| k.proportions[flare_k]), "wing_low": b.as_ref().map(|b| b.wing_low), "tip": n.marks.tip,
                })
            };
            let live = read(&start, None);
            let old = live["row_y"].as_f64();
            let live = read(&start, old);
            let live_full = shown(&ev, &sh, &start);
            // how far the skin of the wings' sides at live's widest row really moves across: the largest sideways move of a vertex
            // within 1 mm of that height and more than 5 mm from the midline (mm)
            let push_at_old_row = |vals: &[f64]| -> Option<f64> {
                let y = old?;
                let full = shown(&ev, &sh, vals);
                live_full
                    .iter()
                    .zip(&full)
                    .map(|(a, b)| (ev.frame.local(*a), ev.frame.local(*b)))
                    .filter(|(a, _)| (a[1] - y).abs() <= 1.0 && a[0].abs() > 5.0)
                    .map(|(a, b)| (b[0] - a[0]).abs())
                    .fold(None, |m: Option<f64>, d| Some(m.map_or(d, |m| m.max(d))))
            };
            let mut at = serde_json::Map::new();
            for &x in &at_values {
                let mut w = start.clone();
                w[j] = x;
                let mut r = read(&w, old);
                r["push_at_old_row"] = push_at_old_row(&w).into();
                at.insert(format!("{x}"), r);
            }
            let sv = solved["heads"][&h.name]["values"].as_array().map(|a| a.iter().map(|x| x.as_f64().unwrap()).collect::<Vec<f64>>());
            let solved_read = sv.as_ref().filter(|s| s.len() == set.sliders.len()).map(|s| {
                let mut r = read(s, old);
                r["push_at_old_row"] = push_at_old_row(s).into();
                (s[j], r)
            });
            (h.name.clone(), serde_json::json!({"live": live, "at": at, "solved_value": solved_read.as_ref().map(|s| s.0), "solved": solved_read.map(|s| s.1)}))
        });
        let doc = serde_json::json!({"heads": out.into_iter().collect::<serde_json::Map<_, _>>()});
        std::fs::write(&args[4], serde_json::to_string_pretty(&doc).unwrap()).unwrap();
        eprintln!("wrote {}", args[4]);
    }

    /// `sliders nosetip wingdof <data> <out.json>` with `SLIDERS_SET`, `LIVE_SET`, `NOSE_VALUES`, `NB_VIEWER` and `NT_HEADS`: for each
    /// head, the wings slice's outline of viewer 2's head at live's values, of KOTOR's head, and with each nose slider in turn moved by a
    /// fifth of its range (down when that would pass its high end), for counting what the sliders can change in that outline.
    fn wing_dof(args: &[String], _data: &Path, input: &Input) {
        use crate::heads::World;
        use crate::nose_slices::{level_index, read_levels};
        use crate::set::SliderSet;
        let world = World::load(input, crate::feature::by_key("nose").unwrap());
        let f = world.feature;
        let set: SliderSet = serde_json::from_str(&std::fs::read_to_string(var("SLIDERS_SET")).unwrap()).unwrap();
        let live_set: SliderSet = serde_json::from_str(&std::fs::read_to_string(var("LIVE_SET")).unwrap()).unwrap();
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(var("NOSE_VALUES")).unwrap()).unwrap();
        let nose_count = v["sliders"][0]["count"].as_u64().unwrap() as usize;
        assert_eq!(nose_count, live_set.sliders.len(), "the dump's nose has {nose_count} sliders and LIVE_SET has {}", live_set.sliders.len());
        let only: Vec<String> = var("NT_HEADS").split(',').map(String::from).collect();
        let viewer = read_f32(&var("NB_VIEWER"));
        let smoothed = crate::solve::Smoothed::new(&set, &world.smoother);
        let vc = world.mesh.base.len();
        let tris = world.mesh.triangles.clone();
        let window = f.window();
        let wi = level_index("wings");
        let out = crate::heads::parallel(world.heads.len(), crate::heads::threads(), |i| {
            let h = &world.heads[i];
            if !only.contains(&h.name) {
                return None;
            }
            let live_vals: Vec<f64> = v["values"][&h.name].as_array().unwrap()[..nose_count].iter().map(|x| x.as_f64().unwrap()).collect();
            let start: Vec<f64> = set.sliders.iter().map(|s| live_set.sliders.iter().position(|l| l.name == s.name).map_or(0.0, |k| live_vals[k])).collect();
            let ev = crate::solve::Evaluator::with(f, &set, &smoothed, &world.smoother, &h.start, &tris, h.frame);
            let sh = Shown { base: built(&viewer, i, vc), zero: crate::nose_sym::held(|| ev.positions(&vec![0.0; set.sliders.len()])), triangles: tris.to_vec() };
            let outline = |vals: &[f64]| {
                let full = shown(&ev, &sh, vals);
                read_levels(&Surface::within(&full, &tris, &ev.frame, &window)).and_then(|l| l[wi].as_ref().map(|s| s.outline()))
            };
            let moved: Vec<serde_json::Value> = set
                .sliders
                .iter()
                .enumerate()
                .map(|(j, s)| {
                    let step = 0.2 * (s.high - s.low);
                    let mut w = start.clone();
                    w[j] = if w[j] + step <= s.high { w[j] + step } else { w[j] - step };
                    serde_json::json!({"slider": s.name, "by": w[j] - start[j], "outline": outline(&w)})
                })
                .collect();
            let k = read_levels(&Surface::within(&h.kotor_v, &h.kotor_f, &h.frame, &window)).and_then(|l| l[wi].as_ref().map(|s| s.outline()));
            Some((h.name.clone(), serde_json::json!({"live": outline(&start), "kotor": k, "moved": moved})))
        });
        let doc = serde_json::json!({"heads": out.into_iter().flatten().collect::<serde_json::Map<_, _>>()});
        std::fs::write(&args[4], serde_json::to_string(&doc).unwrap()).unwrap();
        eprintln!("wrote {}", args[4]);
    }

    /// `sliders nosetip wingpower <data> <out.json>`: whether the nose sliders can reach KOTOR's wings slice (`nose_slices`, the tip's
    /// height read 14 mm deep). Takes `SLIDERS_SET`, `NOSE_VALUES`, `NB_VIEWER` and `LIVE_DUMP` as `solve` does (`LIVE_DUMP` is the
    /// live head as shown, with the pass when `NOSE_SYM=1`), `NT_HEADS`, `NT_FREE`, and `WP_MODE`: `wings` searches on the wing rows
    /// alone, `all` on every row of `solve` plus the wing rows, held to live measure by measure, and `free` on the same rows with no
    /// hold. Each head keeps the largest share of
    /// its move (1, 0.75, 0.5, 0.25, 0) whose head turns no more triangles near the nose than live's. Reported per head: the values,
    /// the wing gap, the folds, every measure of `measure_names` worse than live by more than 2% of its mark, and every slice's gap.
    fn wing_power(args: &[String], data: &Path, input: &Input) {
        use crate::heads::World;
        use crate::nose_slices::{level_index, levels, read_levels, shape_gap};
        use crate::set::{SMOOTHING, SliderSet};
        let world = World::load(input, crate::feature::by_key("nose").unwrap());
        let f = world.feature;
        let set: SliderSet = serde_json::from_str(&std::fs::read_to_string(var("SLIDERS_SET")).unwrap()).unwrap();
        let m = crate::checks::Marks::read(&data.join(f.files().marks));
        let spread: Vec<f64> = set
            .sliders
            .iter()
            .map(|s| if s.measure.is_empty() { 0.25 * (s.high - s.low) } else { m.spread_p[crate::feature::proportion_index(f, &s.measure)] })
            .collect();
        let bounds: Vec<[f64; 2]> = set.sliders.iter().map(|s| [s.low, s.high]).collect();
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(var("NOSE_VALUES")).unwrap()).unwrap();
        let nose_count = v["sliders"][0]["count"].as_u64().expect("the dump's slider counts") as usize;
        assert_eq!(v["sliders"][0]["key"], "nose", "the dump's first feature is not the nose");
        // the dump holds viewer 2's nose set (`LIVE_SET`, by default `SLIDERS_SET`); sliders it lacks start at 0
        let live_set: SliderSet = serde_json::from_str(&std::fs::read_to_string(std::env::var("LIVE_SET").unwrap_or_else(|_| var("SLIDERS_SET"))).unwrap()).unwrap();
        assert_eq!(nose_count, live_set.sliders.len(), "the dump's nose has {nose_count} sliders and LIVE_SET has {}", live_set.sliders.len());
        // `free`: every row and the wing rows, with no hold to live, to show the trade the sliders make
        let (wings_only, hold) = match std::env::var("WP_MODE").as_deref() {
            Ok("wings") => (true, false),
            Ok("all") => (false, true),
            Ok("free") => (false, false),
            other => panic!("WP_MODE must be wings, all or free, not {other:?}"),
        };
        let only: Option<Vec<String>> = std::env::var("NT_HEADS").ok().map(|s| s.split(',').map(String::from).collect());
        let free_names: Option<Vec<String>> = std::env::var("NT_FREE").ok().map(|s| s.split(',').map(String::from).collect());
        let free: Vec<bool> = set.sliders.iter().map(|s| free_names.as_ref().map_or(LOWER_GROUPS.contains(&s.group.as_str()), |n| n.contains(&s.name))).collect();
        let viewer = read_f32(&var("NB_VIEWER"));
        let live_dump = read_f32(&var("LIVE_DUMP"));
        let smoothed = crate::solve::Smoothed::new(&set, &world.smoother);
        let window = f.window();
        let vc = world.mesh.base.len();
        assert_eq!(viewer.len(), world.heads.len() * vc * 3, "NB_VIEWER does not hold 57 heads of {vc} vertices");
        assert_eq!(live_dump.len(), world.heads.len() * vc * 3, "LIVE_DUMP does not hold 57 heads of {vc} vertices");
        let tris = world.mesh.triangles.clone();
        let names = measure_names(f, &m.marks);
        let wi = level_index("wings");
        let t0 = std::time::Instant::now();
        let out = crate::heads::parallel(world.heads.len(), crate::heads::threads(), |i| {
            let h = &world.heads[i];
            if only.as_ref().is_some_and(|o| !o.contains(&h.name)) {
                return None;
            }
            let kv = &h.kotor_v;
            let kfine = nose_profile::read(&nose_base::surface(kv, &h.kotor_f)).ok()?;
            let kbase = nose_base::read(kv, &h.kotor_f).ok()?;
            let (ktip, _) = read_tip(kv, &h.kotor_f)?;
            let kslices = read_levels(&Surface::within(kv, &h.kotor_f, &h.frame, &window))?;
            let kwing = kslices[wi].clone()?;
            let live_vals: Vec<f64> = v["values"][&h.name].as_array().unwrap()[..nose_count].iter().map(|x| x.as_f64().unwrap()).collect();
            let start: Vec<f64> = set.sliders.iter().map(|s| live_set.sliders.iter().position(|l| l.name == s.name).map_or(0.0, |j| live_vals[j])).collect();
            let ev = crate::solve::Evaluator::with(f, &set, &smoothed, &world.smoother, &h.start, &tris, h.frame);
            let sh = Shown { base: built(&viewer, i, vc), zero: crate::nose_sym::held(|| ev.positions(&vec![0.0; set.sliders.len()])), triangles: tris.to_vec() };
            let live_full = built(&live_dump, i, vc);
            let t0 = Target { kit: &h.kotor, fine: &kfine, base: &kbase, tip: &ktip, allow: f64::INFINITY, live: None, wings: Some((&kwing, wings_only)) };
            let live_m = measured_on(f, &m.marks, &t0, &live_full, &tris, &ev.frame, &window);
            let target = Target { live: if hold { Some((&live_m, names.as_slice())) } else { None }, ..t0 };
            let fit = descend(&ev, &sh, &tris, &target, &m.marks, &spread, &start, &bounds, &free);
            let before = world.smoother.smooth(&h.start, SMOOTHING);
            let near: Vec<u32> = (0..before.len() as u32).filter(|&q| window.contains(h.frame.local(before[q as usize]))).collect();
            let checker = crate::check::Checker::new(&world.mesh, &before, &near);
            // the guard compares the search's own head at live's values with its moved heads, since a rebuild of viewer 2's head
            // differs from the dump by hundredths of a millimetre, which turns a few triangles either way
            let dump_folds = checker.faults(&live_full).total();
            let lfolds = checker.faults(&shown(&ev, &sh, &start)).total();
            let slice_gaps = |full: &[V3]| -> Vec<f64> {
                let ours = read_levels(&Surface::within(full, &tris, &ev.frame, &window));
                (0..levels().len())
                    .map(|l| match (&kslices[l], ours.as_ref().and_then(|o| o[l].as_ref())) {
                        (Some(k), Some(o)) => shape_gap(o, k),
                        _ => f64::NAN,
                    })
                    .collect()
            };
            // each slice's shape-only gap and scale (`nose_slices::shape_only`)
            let slice_shapes = |full: &[V3]| -> Vec<Option<crate::nose_slices::ShapeOnly>> {
                let ours = read_levels(&Surface::within(full, &tris, &ev.frame, &window));
                (0..levels().len())
                    .map(|l| match (&kslices[l], ours.as_ref().and_then(|o| o[l].as_ref())) {
                        (Some(k), Some(o)) => Some(crate::nose_slices::shape_only(k, o, levels()[l].depth)),
                        _ => None,
                    })
                    .collect()
            };
            let live_slices = slice_gaps(&live_full);
            let mut tried = Vec::new();
            let mut kept = None;
            for share in [1.0, 0.75, 0.5, 0.25, 0.0] {
                let vals: Vec<f64> = start.iter().zip(&fit.values).map(|(a, b)| a + share * (b - a)).collect();
                let full = shown(&ev, &sh, &vals);
                let folds = checker.faults(&full).total();
                let sl = slice_gaps(&full);
                tried.push(serde_json::json!({"share": share, "folds": folds, "wing_gap": sl[wi]}));
                if folds <= lfolds && kept.is_none() {
                    kept = Some((share, vals, full, sl));
                }
            }
            let Some((share, vals, full, sl)) = kept else {
                eprintln!("{:22} no share of the move, not even 0, keeps the folds at live's {lfolds}; the shown head at live's values differs from viewer 2's", h.name);
                return Some((h.name.clone(), serde_json::json!({"error": "no share passes the fold guard", "tried": tried})));
            };
            let wing_outline = |full: &[V3]| read_levels(&Surface::within(full, &tris, &ev.frame, &window)).and_then(|l| l[wi].as_ref().map(|s| s.outline()));
            let outlines = serde_json::json!({"kotor": kwing.outline(), "live": wing_outline(&live_full), "kept": wing_outline(&full), "solved": wing_outline(&shown(&ev, &sh, &fit.values))});
            let now = measured_on(f, &m.marks, &t0, &full, &tris, &ev.frame, &window);
            let worse: Vec<serde_json::Value> = now
                .iter()
                .zip(&live_m)
                .zip(&names)
                .filter(|((x, l), (_, mark))| !l.is_nan() && (x.is_nan() || **x > **l + 0.02 * mark))
                .map(|((x, l), (n, mark))| serde_json::json!({"measure": n, "live": l, "now": x, "mark": mark, "share_of_mark": (x - l) / mark}))
                .collect();
            let better: Vec<serde_json::Value> = now
                .iter()
                .zip(&live_m)
                .zip(&names)
                .filter(|((x, l), (_, mark))| !l.is_nan() && !x.is_nan() && **x < **l - 0.02 * mark)
                .map(|((x, l), (n, mark))| serde_json::json!({"measure": n, "live": l, "now": x, "mark": mark, "share_of_mark": (x - l) / mark}))
                .collect();
            let moved: serde_json::Map<String, serde_json::Value> = set
                .sliders
                .iter()
                .enumerate()
                .filter(|(j, _)| (vals[*j] - start[*j]).abs() > 1e-6)
                .map(|(j, s)| (s.name.clone(), serde_json::json!([start[j], vals[j], s.low, s.high])))
                .collect();
            eprintln!(
                "{:22} wings {:.2} -> {:.2} (full move {:.2}), share {share:.2}, folds {lfolds} -> {}, {} measures worse than live",
                h.name,
                live_slices[wi],
                sl[wi],
                tried[0]["wing_gap"].as_f64().unwrap_or(f64::NAN),
                checker.faults(&full).total(),
                worse.len()
            );
            Some((h.name.clone(), serde_json::json!({
                "share": share, "dump_folds": dump_folds, "live_values": start, "values": vals, "solved": fit.values, "moved": moved, "live_folds": lfolds,
                "tried": tried, "worse": worse, "better": better, "live_slices": live_slices, "slices": sl, "outlines": outlines,
                "live_shapes": slice_shapes(&live_full), "shapes": slice_shapes(&full),
            })))
        });
        let heads: serde_json::Map<String, serde_json::Value> = out.into_iter().flatten().collect();
        let doc = serde_json::json!({
            "mode": std::env::var("WP_MODE").unwrap(), "shape_rows": std::env::var("WP_SHAPE").is_ok(), "pass": crate::nose_sym::on(), "sliders": set.sliders.iter().map(|s| s.name.clone()).collect::<Vec<_>>(),
            "free": set.sliders.iter().zip(&free).filter(|(_, f)| **f).map(|(s, _)| s.name.clone()).collect::<Vec<_>>(),
            "levels": levels().iter().map(|l| l.key).collect::<Vec<_>>(), "heads": heads,
        });
        std::fs::write(&args[4], serde_json::to_string_pretty(&doc).unwrap()).unwrap();
        eprintln!("searched in {:.1?}; wrote {}", t0.elapsed(), args[4]);
    }

    /// `sliders nosetip ends <data>` with `SLIDERS_SET` and `NT_SOLVE` (a solve's output): the folded triangles near the nose on all 57
    /// heads with Tip fullness at its low end, at the head's solved value and at its high end, as viewer 2's fold check counts them on
    /// the build, and the hollow beside the tip at each.
    fn ends(_args: &[String], _data: &Path, input: &Input) {
        use crate::heads::World;
        use crate::set::{SMOOTHING, SliderSet};
        let world = World::load(input, crate::feature::by_key("nose").unwrap());
        let set: SliderSet = serde_json::from_str(&std::fs::read_to_string(var("SLIDERS_SET")).unwrap()).unwrap();
        let solved: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(var("NT_SOLVE")).unwrap()).unwrap();
        // NT_ENDS_SLIDER: the slider whose ends are counted, Tip fullness unless it names another
        let which = std::env::var("NT_ENDS_SLIDER").unwrap_or_else(|_| "Tip fullness".into());
        let j = set.sliders.iter().position(|s| s.name == which).unwrap_or_else(|| panic!("no slider {which} in SLIDERS_SET"));
        let sl = &set.sliders[j];
        let window = world.feature.window();
        let rows = crate::heads::parallel(world.heads.len(), crate::heads::threads(), |i| {
            let h = &world.heads[i];
            let before = world.smoother.smooth(&h.start, SMOOTHING);
            let near: Vec<u32> = (0..before.len() as u32).filter(|&q| window.contains(h.frame.local(before[q as usize]))).collect();
            let c = crate::check::Checker::new(&world.mesh, &before, &near);
            let mut vals: Vec<f64> = solved["heads"][&h.name]["values"].as_array().map(|a| a.iter().map(|x| x.as_f64().unwrap()).collect()).unwrap_or_default();
            if vals.len() != set.sliders.len() {
                return None;
            }
            let mut zero = vals.clone();
            zero[j] = 0.0;
            let f0 = c.faults(&set.build(&world.smoother, &h.start, &zero)).total();
            // NT_WHERE: where the faults lie at the low end (or the high end, with NT_WHERE=high) and at 0, in mm in the head's frame,
            // relative to the base head's tip mark
            if let Ok(end) = std::env::var("NT_WHERE") {
                let tip = base_tip(input);
                let at = |v: &[f64]| c.faults(&set.build(&world.smoother, &h.start, v)).at.iter().map(|&p| {
                    let q = h.frame.local(p);
                    format!("({:.1},{:.1},{:.1})", q[0] - tip[0], q[1] - tip[1], q[2] - tip[2])
                }).collect::<Vec<_>>().join(" ");
                let mut low = vals.clone();
                low[j] = if end == "high" { sl.high } else { sl.low };
                eprintln!("{} at 0: {}\n{} at the {end} end: {}", h.name, at(&zero), h.name, at(&low));
                // the same faults in the viewer's model frame (metres), for drawing on pictures
                let raw: Vec<String> = c.faults(&set.build(&world.smoother, &h.start, &low)).at.iter().map(|p| format!("[{:.6},{:.6},{:.6}]", p[0], p[1], p[2])).collect();
                eprintln!("{} model frame at the {end} end: [{}]", h.name, raw.join(","));
            }
            // NT_NEAR: the five triangles nearest to turning, at the solved values or at the end NT_WHERE names, as the cosine between
            // their normal now and the start's
            if std::env::var("NT_NEAR").is_ok() {
                let tip = base_tip(input);
                let mut at_end = vals.clone();
                if let Ok(e) = std::env::var("NT_WHERE") {
                    at_end[j] = if e == "high" { sl.high } else { sl.low };
                }
                let near = c.turns(&set.build(&world.smoother, &h.start, &at_end));
                let txt: Vec<String> = near
                    .iter()
                    .take(5)
                    .map(|(d, p)| {
                        let q = h.frame.local(*p);
                        format!("{d:.2} at ({:.1},{:.1},{:.1})", q[0] - tip[0], q[1] - tip[1], q[2] - tip[2])
                    })
                    .collect();
                eprintln!("{} nearest to turning: {}", h.name, txt.join(", "));
            }
            let at = [sl.low, vals[j], sl.high].map(|x| {
                vals[j] = x;
                let b = set.build(&world.smoother, &h.start, &vals);
                (c.faults(&b).total(), read_tip(&b, &world.mesh.triangles).map_or(f64::NAN, |t| t.1))
            });
            Some((h.name.clone(), f0, at))
        });
        let rows: Vec<_> = rows.into_iter().flatten().collect();
        for (k, tag) in ["low end", "solved value", "high end"].iter().enumerate() {
            let added: Vec<(&String, usize)> = rows.iter().filter(|r| r.2[k].0 > r.1).map(|r| (&r.0, r.2[k].0 - r.1)).collect();
            eprintln!(
                "{which} at its {tag}: {} of {} heads gain turned triangles over {which} at 0 ({} triangles){}",
                added.len(),
                rows.len(),
                added.iter().map(|a| a.1).sum::<usize>(),
                if added.is_empty() { String::new() } else { format!(": {}", added.iter().map(|a| format!("{} +{}", a.0, a.1)).collect::<Vec<_>>().join(", ")) }
            );
        }
        for r in &rows {
            println!("{:22} folds at 0 {:3}  low {:3} value {:3} high {:3}  hollow low {:5.2} value {:5.2} high {:5.2}", r.0, r.1, r.2[0].0, r.2[1].0, r.2[2].0, r.2[0].1, r.2[1].1, r.2[2].1);
        }
    }

    /// `sliders nosetip corners <data> <out.json>` with `SLIDERS_SET` and `NT_SOLVE`: on all 57 heads at their solved values, each
    /// slider of the lower nose (the groups of `LOWER_GROUPS`) at both ends of its range, and each pair of them at its four corners,
    /// with the triangles near the nose that turn or fold over the head at its solved values, as `ends` counts them.
    fn corners(args: &[String], _data: &Path, input: &Input) {
        use crate::heads::World;
        use crate::set::{SMOOTHING, SliderSet};
        let world = World::load(input, crate::feature::by_key("nose").unwrap());
        let set: SliderSet = serde_json::from_str(&std::fs::read_to_string(var("SLIDERS_SET")).unwrap()).unwrap();
        let solved: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(var("NT_SOLVE")).unwrap()).unwrap();
        let lower: Vec<usize> = (0..set.sliders.len()).filter(|&j| LOWER_GROUPS.contains(&set.sliders[j].group.as_str())).collect();
        let mut settings: Vec<Vec<(usize, f64)>> = Vec::new();
        for &j in &lower {
            for x in [set.sliders[j].low, set.sliders[j].high] {
                settings.push(vec![(j, x)]);
            }
        }
        for (a, &j) in lower.iter().enumerate() {
            for &k in &lower[a + 1..] {
                for x in [set.sliders[j].low, set.sliders[j].high] {
                    for y in [set.sliders[k].low, set.sliders[k].high] {
                        settings.push(vec![(j, x), (k, y)]);
                    }
                }
            }
        }
        let window = world.feature.window();
        let rows = crate::heads::parallel(world.heads.len(), crate::heads::threads(), |i| {
            let h = &world.heads[i];
            let vals: Vec<f64> = solved["heads"][&h.name]["values"].as_array()?.iter().map(|x| x.as_f64().unwrap()).collect();
            assert_eq!(vals.len(), set.sliders.len(), "{}: the solve's values do not match SLIDERS_SET", h.name);
            let before = world.smoother.smooth(&h.start, SMOOTHING);
            let near: Vec<u32> = (0..before.len() as u32).filter(|&q| window.contains(h.frame.local(before[q as usize]))).collect();
            let c = crate::check::Checker::new(&world.mesh, &before, &near);
            let at_values = c.faults(&set.build(&world.smoother, &h.start, &vals)).total();
            let gains: Vec<usize> = settings
                .iter()
                .map(|st| {
                    let mut v = vals.clone();
                    for &(j, x) in st {
                        v[j] = x;
                    }
                    c.faults(&set.build(&world.smoother, &h.start, &v)).total().saturating_sub(at_values)
                })
                .collect();
            Some((h.name.clone(), gains))
        });
        let rows: Vec<(String, Vec<usize>)> = rows.into_iter().flatten().collect();
        let label = |st: &Vec<(usize, f64)>| st.iter().map(|&(j, x)| format!("{} {}", set.sliders[j].name, if x == set.sliders[j].low { "low" } else { "high" })).collect::<Vec<_>>().join(" + ");
        let mut out = Vec::new();
        for (k, st) in settings.iter().enumerate() {
            let hit: Vec<(&String, usize)> = rows.iter().filter(|r| r.1[k] > 0).map(|r| (&r.0, r.1[k])).collect();
            if !hit.is_empty() {
                eprintln!("{}: {} heads, {} triangles: {}", label(st), hit.len(), hit.iter().map(|h| h.1).sum::<usize>(), hit.iter().map(|h| format!("{} +{}", h.0, h.1)).collect::<Vec<_>>().join(", "));
            }
            out.push(serde_json::json!({"setting": label(st), "heads": hit.iter().map(|h| (h.0.clone(), serde_json::json!(h.1))).collect::<serde_json::Map<String, serde_json::Value>>()}));
        }
        let clean = settings.len() - out.iter().filter(|o| !o["heads"].as_object().unwrap().is_empty()).count();
        eprintln!("{clean} of {} settings turn no triangle on any head", settings.len());
        std::fs::write(&args[4], serde_json::to_string_pretty(&out).unwrap()).unwrap();
    }

    /// `sliders nosetip sweep <data> <head> ...` with `SLIDERS_SET`, `LIVE_SET`, `NOSE_VALUES` and `NB_VIEWER`, as for the solve: the
    /// tip's half-width to each side (the mean of the rays within 30 degrees of level), its reach down, the outline gap to KOTOR and the
    /// hollow, at each depth, with Tip fullness stepped over its range from the head's live values, and KOTOR's own.
    fn sweep(args: &[String], _data: &Path, input: &Input) {
        use crate::set::SliderSet;
        let world = crate::heads::World::load(input, crate::feature::by_key("nose").unwrap());
        let set: SliderSet = serde_json::from_str(&std::fs::read_to_string(var("SLIDERS_SET")).unwrap()).unwrap();
        let live_set: SliderSet = serde_json::from_str(&std::fs::read_to_string(var("LIVE_SET")).unwrap()).unwrap();
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(var("NOSE_VALUES")).unwrap()).unwrap();
        let viewer = read_f32(&var("NB_VIEWER"));
        let smoothed = crate::solve::Smoothed::new(&set, &world.smoother);
        let j = set.sliders.iter().position(|s| s.name == "Tip fullness").unwrap();
        let vc = world.mesh.base.len();
        let tris = &world.mesh.triangles;
        let side = |o: &Outline| -> Vec<[f64; 2]> {
            o.radii
                .iter()
                .map(|r| {
                    let pick = |lo: f64, hi: f64| {
                        let ks: Vec<usize> = (0..RAYS).filter(|&k| { let a = 360.0 * k as f64 / RAYS as f64; a >= lo && a <= hi }).collect();
                        ks.iter().map(|&k| r[k]).sum::<f64>() / ks.len() as f64
                    };
                    [0.5 * (pick(0.0, 30.0) + pick(330.0, 360.0) + pick(150.0, 210.0)), pick(240.0, 300.0)]
                })
                .collect()
        };
        let fmt = |o: &Outline| side(o).iter().map(|s| format!("{:5.2}/{:5.2}", s[0], s[1])).collect::<Vec<_>>().join("  ");
        for name in &args[4..] {
            let (i, h) = world.heads.iter().enumerate().find(|(_, h)| &h.name == name).expect("the head");
            let nose_count = live_set.sliders.len();
            let live_vals: Vec<f64> = v["values"][name].as_array().unwrap()[..nose_count].iter().map(|x| x.as_f64().unwrap()).collect();
            let mut start: Vec<f64> = set.sliders.iter().map(|s| live_set.sliders.iter().position(|l| l.name == s.name).map_or(0.0, |k| live_vals[k])).collect();
            // NT_SOLVE: start from a solve's values instead of live's
            if let Ok(p) = std::env::var("NT_SOLVE") {
                let sv: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
                if let Some(a) = sv["heads"][name]["values"].as_array() {
                    start = a.iter().map(|x| x.as_f64().unwrap()).collect();
                }
            }
            let ev = crate::solve::Evaluator::with(world.feature, &set, &smoothed, &world.smoother, &h.start, tris, h.frame);
            let sh = Shown { base: built(&viewer, i, vc), zero: crate::nose_sym::held(|| ev.positions(&vec![0.0; set.sliders.len()])), triangles: tris.to_vec() };
            let (k, kh) = read_tip(&h.kotor_v, &h.kotor_f).expect("KOTOR's tip");
            println!("{name}: half-width / reach down at {DEPTHS:?} mm behind the front");
            println!("  KOTOR        {}  hollow {kh:5.2}", fmt(&k));
            let (lo, hi) = (set.sliders[j].low, set.sliders[j].high);
            for step in 0..=7 {
                let x = lo + (hi - lo) * step as f64 / 7.0;
                let mut vals = start.clone();
                vals[j] = x;
                let (o, hl) = read_tip(&shown(&ev, &sh, &vals), tris).expect("our tip");
                println!("  fullness {x:5.2} {}  hollow {hl:5.2}  gap {:4.2}", fmt(&o), gap(&k, &o));
            }
        }
    }

    /// `sliders nosetip passtest <data> <heads.bin> <out.bin>`: the symmetry pass run on each head of a dump built without it, as
    /// viewer 2 runs it on the whole head, for trying the pass's settings without rebuilding the browser module.
    fn passtest(args: &[String], _data: &Path, input: &Input) {
        let mesh = input.head_mesh();
        let vc = mesh.base.len();
        let flat = read_f32(&args[4]);
        let n = flat.len() / (vc * 3);
        let out = crate::heads::parallel(n, crate::heads::threads(), |i| {
            let mut p = built(&flat, i, vc);
            crate::nose_sym::apply(&mut p, &mesh.triangles);
            Some(p)
        });
        let bytes: Vec<u8> = out.into_iter().flatten().flatten().flat_map(|q| q.map(|c| (c as f32).to_le_bytes())).flatten().collect();
        std::fs::write(&args[5], bytes).unwrap();
        eprintln!("wrote {} heads to {}", n, args[5]);
    }

    /// `sliders nosetip grade <data> <heads.bin> <out.json>`: every nose measure of each of the 57 heads of a dump that `dump.mjs` wrote
    /// (viewer 2's own build), next to KOTOR's: the kit's proportions and outlines, the fine side profile's scores, the base's lines
    /// from below and the side, the tip's outline gap, the hollow beside the tip, the tip's lopsidedness and the folded triangles near
    /// the nose. Compare two of these files to see which heads a change makes worse.
    fn grade(args: &[String], data: &Path, input: &Input) {
        let world = crate::heads::World::load(input, crate::feature::by_key("nose").unwrap());
        let f = world.feature;
        let m = crate::checks::Marks::read(&data.join(f.files().marks));
        let flat = read_f32(&args[4]);
        let vc = world.mesh.base.len();
        assert_eq!(flat.len(), world.heads.len() * vc * 3, "{} does not hold 57 heads of {vc} vertices", args[4]);
        let tris = world.mesh.triangles.clone();
        let window = f.window();
        let against = std::env::var("GRADE_AGAINST").ok().map(|p| read_f32(&p));
        let mean_abs = |a: &[[f64; 2]], b: &[[f64; 2]]| {
            let g: Vec<f64> = a.iter().filter(|k| !k[1].is_nan()).filter_map(|k| b.iter().find(|o| (o[0] - k[0]).abs() < 0.01 * OUTLINE_STEP).map(|o| (o[1] - k[1]).abs())).filter(|x| !x.is_nan()).collect();
            if g.is_empty() { f64::NAN } else { g.iter().sum::<f64>() / g.len() as f64 }
        };
        let out = crate::heads::parallel(world.heads.len(), crate::heads::threads(), |i| {
            let h = &world.heads[i];
            let full = built(&flat, i, vc);
            let kit = f.measure(&Surface::within(&full, &tris, &h.frame, &window)).ok();
            let outl: Vec<f64> = kit.as_ref().map_or(vec![f64::NAN; f.outlines().len()], |k| {
                f.outlines()
                    .iter()
                    .enumerate()
                    .map(|(o, def)| {
                        if h.kotor.outlines[o].is_empty() || k.outlines[o].is_empty() {
                            return f64::NAN;
                        }
                        let g = crate::feature::outline_gaps(def, &h.kotor.outlines[o], &k.outlines[o], m.marks.references[o]);
                        (g.iter().map(|x| x * x).sum::<f64>() / def.points as f64).sqrt()
                    })
                    .collect()
            });
            let kfine = nose_profile::read(&nose_base::surface(&h.kotor_v, &h.kotor_f)).ok();
            let fine = nose_profile::read(&nose_base::surface(&full, &tris)).ok();
            let profile = match (&kfine, &fine) {
                (Some(k), Some(o)) => {
                    let (g, b) = nose_profile::gaps(k, o);
                    Some(nose_profile::scores(&g, &b))
                }
                _ => None,
            };
            let base = match (nose_base::read(&h.kotor_v, &h.kotor_f).ok(), nose_base::read(&full, &tris).ok()) {
                (Some(k), Some(o)) => serde_json::json!({
                    "lower": mean_abs(&k.lower, &o.lower), "below": mean_abs(&k.below, &o.below), "above": mean_abs(&k.above, &o.above),
                    "wing": mean_abs(&k.wing, &o.wing), "wing_low": (o.wing_low - k.wing_low).abs(), "crease_top": (o.crease_top - k.crease_top).abs(),
                }),
                _ => serde_json::Value::Null,
            };
            let ktip = read_tip(&h.kotor_v, &h.kotor_f);
            let tip = read_tip(&full, &tris);
            let s = kit_surface(&full, &tris);
            let lopsided = crate::measure::measure(&s).ok().map(|me| asymmetry(&s, me.marks.tip));
            let ks = kit_surface(&h.kotor_v, &h.kotor_f);
            let klopsided = crate::measure::measure(&ks).ok().map(|me| asymmetry(&ks, me.marks.tip));
            let depth_gaps = match (&ktip, &tip) {
                (Some(k), Some(o)) => Some(k.0.radii.iter().zip(&o.0.radii).map(|(a, b)| a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f64>() / a.len() as f64).collect::<Vec<_>>()),
                _ => None,
            };
            let before = world.smoother.smooth(&h.start, crate::set::SMOOTHING);
            let near: Vec<u32> = (0..before.len() as u32).filter(|&q| window.contains(h.frame.local(before[q as usize]))).collect();
            let checker = crate::check::Checker::new(&world.mesh, &before, &near);
            let folds = checker.faults(&full).total();
            // GRADE_AGAINST: the triangles that are faults in this dump and not in that one, where they lie in the head's frame (mm)
            let new_faults: Vec<String> = against.as_ref().map_or(Vec::new(), |o| {
                let (a, b) = (checker.marks(&full), checker.marks(&built(o, i, vc)));
                (0..tris.len()).filter(|&k| a[k] && !b[k]).map(|k| {
                    let c = tris[k].iter().fold([0.0; 3], |s, &q| crate::add(s, crate::scale(full[q as usize], 1.0 / 3.0)));
                    let q = Frame::head().local(c);
                    format!("{k}:({:.1},{:.1},{:.1})", q[0], q[1], q[2])
                }).collect()
            });
            Some((h.name.clone(), serde_json::json!({
                "proportions": kit.as_ref().map(|k| k.proportions.clone()), "kotor_proportions": h.kotor.proportions, "outlines": outl,
                "profile": profile, "base": base, "tip_gap": match (&ktip, &tip) { (Some(k), Some(o)) => Some(gap(&k.0, &o.0)), _ => None },
                "tip_depth_gaps": depth_gaps, "hollow": tip.as_ref().map(|t| t.1), "kotor_hollow": ktip.as_ref().map(|t| t.1),
                "lopsided": lopsided, "kotor_lopsided": klopsided, "folds": folds, "new_faults": new_faults,
            })))
        });
        let heads: serde_json::Map<String, serde_json::Value> = out.into_iter().flatten().collect();
        let doc = serde_json::json!({
            "proportions": f.proportions().iter().map(|p| p.key).collect::<Vec<_>>(), "outlines": f.outlines().iter().map(|o| o.key).collect::<Vec<_>>(),
            "marks": m.marks, "heads": heads,
        });
        std::fs::write(&args[5], serde_json::to_string(&doc).unwrap()).unwrap();
        eprintln!("graded {} heads into {}", doc["heads"].as_object().unwrap().len(), args[5]);
    }

    /// `sliders nosetip page <data> <live page.json> <solve.json> <out page.json>`: the live page with each head's values taken from
    /// the solve, under a count equal to the solve's slider count.
    fn page(args: &[String], _data: &Path, _input: &Input) {
        let mut page: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[4]).unwrap()).unwrap();
        let solve: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[5]).unwrap()).unwrap();
        let names = solve["sliders"].as_array().unwrap().clone();
        let count = names.len().to_string();
        let old = page["counts"].as_array().unwrap().last().unwrap().as_u64().map(|c| c.to_string()).unwrap();
        page["counts"] = serde_json::json!([names.len()]);
        page["sliders"] = serde_json::Value::Array(names.iter().map(|n| serde_json::json!({"name": n})).collect());
        // NT_PAGE_NOTE: what the solve was, added to the page's note; by default the Tip fullness solve this command was written for
        let what = std::env::var("NT_PAGE_NOTE").unwrap_or_else(|_| {
            "With Tip fullness added (2026-11-23, nose-tip-build): every head's nose solved again against the tip's outline from the front, with the hollow beside the tip held as a guard.".into()
        });
        page["note"] = serde_json::json!(format!("{} {what}", page["note"].as_str().unwrap_or("")));
        let mut kept = 0;
        for h in page["heads"].as_array_mut().unwrap() {
            let name = h["name"].as_str().unwrap().to_string();
            let full = &mut h["solved"]["full"]["counts"];
            let live = full[&old].clone();
            let mut entry = live.clone();
            match solve["heads"][&name]["values"].as_array() {
                Some(v) => entry["values"] = serde_json::Value::Array(v.clone()),
                None => {
                    let mut v = live["values"].as_array().unwrap().clone();
                    v.resize(names.len(), serde_json::json!(0.0));
                    entry["values"] = serde_json::Value::Array(v);
                    kept += 1;
                }
            }
            *full = serde_json::json!({ count.clone(): entry });
        }
        std::fs::write(&args[6], serde_json::to_string(&page).unwrap()).unwrap();
        eprintln!("wrote {}; {kept} heads had no solve and keep their live values with Tip fullness at 0", args[6]);
    }
}
