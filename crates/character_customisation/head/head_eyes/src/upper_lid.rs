//! The upper lid generated from nine sliders: one rigid piece per eye that grows out of the head's own upper eye opening and that
//! KOTOR's lid bone turns for the blink.
//!
//! Everything is in one eye's frame, in mm: the origin at the eyeball's centre, x toward the temple, y up and z forward.
//!
//! The piece is made of sections across the eye. The body of each section lies in its own plane, upright and facing the temple, like
//! the slices of a loaf, so two bodies never meet. The lashes of each section leave the foot of its body straight away from one
//! upright axis behind the eyeball, like the ribs of a fan, so they spread toward the temple at the outer end and never meet either.
//! Inside its plane a body is one closed outline without crossings, whatever the sliders say. `r150_upper_lid stress` checks that no
//! slider setting makes the piece fold or cross itself.
//!
//! 1. The guide (`Eye`) is the line the piece grows from: the front of the skin's own upper lid margin, just above the opening's
//!    upper edge, carried on in a straight line past the outer corner, and never under the skin there.
//! 2. The body fills the space between the eyeball and the skin's own lid. Up under the brow it is a thin shell on the eyeball. At
//!    the guide it comes out flush with the skin's lid margin, and above the guide it stays just under the skin. Lid arch swells
//!    its front out of the skin into an awning, over the height Lid height above the lashes' foot. Lid drop lowers its rim over the
//!    eye.
//! 3. The lash ridge sticks out of the foot of the body's front. Its length is one smooth curve along the lid through the three Lash
//!    length sliders, and Lash tilt points it up or down.
//! 4. Each end closes onto the guide. Lash wing sets how far the outer end runs past the corner, and Wing point how sharp it is.
//!    Past the outer corner only the lash ridge runs on.
//! 5. The hinge is computed, not set: it is the one place from which the 34 degree turn of KOTOR's clips brings the middle of the
//!    rim down onto the opening's lower edge. Every outer point is then pushed out until it clears the eyeball over the whole turn.
//!
//! The number of sections and of points per section follows the sliders: a longer wing adds sections, a larger arch adds points
//! round it, and a lid without lashes has no lash faces.

use crate::lid::{CLIP_TURN_DEG, Line, Opening, turn};

pub type V3 = [f64; 3];

pub const COUNT: usize = 9;

/// Each slider's name, its plain description, its range and its value on a new head.
pub const SLIDERS: [(&str, &str, f64, f64, f64); COUNT] = [
    ("Lid drop", "How far the lid hangs down over the eye when the eye is open, in mm.", 0.0, 4.0, 0.8),
    ("Lid arch", "How far the front of the lid swells out from the eye above the lashes, in mm.", 0.0, 8.0, 1.5),
    ("Lid height", "How far up the lid the swelling reaches above the lashes, in mm.", 2.0, 10.0, 5.0),
    ("Lash length, inner", "How far the lashes stick out near the inner corner of the eye, in mm.", 0.0, 10.0, 1.0),
    ("Lash length, middle", "How far the lashes stick out in the middle of the eye, in mm.", 0.0, 10.0, 2.5),
    ("Lash length, outer", "How far the lashes stick out near the outer corner of the eye, in mm.", 0.0, 10.0, 3.0),
    ("Lash tilt", "How much the lashes point up (above 0) or down (below 0), in degrees.", -35.0, 35.0, -10.0),
    ("Lash wing", "How far the lid and its lashes run on past the outer corner of the eye, in mm.", 0.0, 12.0, 3.0),
    ("Wing point", "How the outer end of the lid closes, from 0 (round and blunt) to 1 (a sharp point).", 0.0, 1.0, 0.5),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sliders {
    pub drop: f64,
    pub arch: f64,
    pub height: f64,
    /// At the inner part, the middle and the outer part of the opening (`LASH_AT`).
    pub lash: [f64; 3],
    pub tilt: f64,
    pub wing: f64,
    pub point: f64,
}

impl Default for Sliders {
    fn default() -> Sliders {
        Sliders::from_values(&SLIDERS.map(|s| s.4))
    }
}

impl Sliders {
    pub fn values(&self) -> [f64; COUNT] {
        [self.drop, self.arch, self.height, self.lash[0], self.lash[1], self.lash[2], self.tilt, self.wing, self.point]
    }

    /// The sliders from their values, each held in its range. A missing or broken value takes the slider's value on a new head.
    pub fn from_values(v: &[f64]) -> Sliders {
        let at = |k: usize| v.get(k).copied().filter(|x| x.is_finite()).unwrap_or(SLIDERS[k].4).clamp(SLIDERS[k].2, SLIDERS[k].3);
        Sliders { drop: at(0), arch: at(1), height: at(2), lash: [at(3), at(4), at(5)], tilt: at(6), wing: at(7), point: at(8) }
    }
}

/// Where along the opening the three lash lengths are given, from the inner corner (0) to the outer one (1).
pub const LASH_AT: [f64; 3] = [0.15, 0.5, 0.85];
/// How far the piece runs past the inner corner, in mm.
const INNER_REACH: f64 = 1.5;
/// How far inside each corner the end begins to close, in mm.
const END_INSIDE: f64 = 2.5;
/// The longest Lash wing, in mm.
const MAX_WING: f64 = SLIDERS[7].3;
/// How far the body stands in front of the eyeball where it lies on it, and in front of the skin's lid margin at the lashes' foot,
/// in mm.
const SHELL: f64 = 0.35;
/// How thick the lash ridge is where it leaves the body, in mm.
const RIDGE: f64 = 0.8;
/// How far inside the eyeball the hidden back of the piece lies, in mm.
const INSIDE: f64 = 2.0;
/// How far up the eyeball the body runs above its rim, in degrees: the clips' turn and a margin, so that the closed piece still
/// reaches under the skin above the eye.
const SPAN_DEG: f64 = CLIP_TURN_DEG + 12.0;
/// The highest a section reaches round the eyeball, in degrees above the horizon.
const TOP_DEG: f64 = 84.0;
/// How far above the opening's upper edge the front of the skin's own lid margin is looked for, in mm.
const MARGIN_ABOVE: [f64; 4] = [0.3, 0.6, 0.9, 1.2];
/// The furthest the skin's lid margin may stand in front of the eyeball, in mm.
const MAX_STAND: f64 = 9.0;
/// The skin above the opening is read every `SKIN_STEP` mm, across the eye and up to `SKIN_ROWS` steps above the opening's edge.
const SKIN_STEP: f64 = 0.5;
const SKIN_ROWS: usize = 21;
/// How far under the skin the body lies where Lid arch does not bring it out, in mm, and over how many mm above the opening's edge
/// it sinks there.
const HIDE: f64 = 0.4;
const HIDE_OVER: f64 = 1.0;
/// Over how many mm round each corner the part of the body that lies on the eyeball ends.
const COVER_END: f64 = 3.0;
/// The smallest section of the eyeball the body is built round, as a share of its section through the centre.
const LEAST_SECTION: f64 = 0.6;
/// The guide's sample spacing and the sections' spacing across the eye, in mm.
const GUIDE_STEP: f64 = 0.25;
const SECTION_STEP: f64 = 1.0;
/// Where along the opening the guide's slope is read to carry it on past each corner, and the steepest it may run back, in mm per mm.
const CARRY_IN: [f64; 2] = [0.05, 0.3];
const CARRY_OUT: [f64; 2] = [0.7, 0.95];
const CARRY_STEEPEST: f64 = 1.2;
/// Past the outer corner the guide stands at least this far in front of the skin, in mm.
const SKIN_OFF: f64 = 0.2;
/// The lashes leave the guide straight away from an upright axis this far behind the eyeball's centre, in mm, so they spread like the
/// ribs of a fan.
const FAN_BEHIND: f64 = 12.0;
/// The least the guide turns round that axis per mm across the eye, in radians: no two ribs of the fan may meet.
const MIN_TURN: f64 = 0.004;
/// How far from the eyeball's centre the hinge may lie, up or down and forward or back, in mm.
const HINGE_UP: f64 = 5.0;
const HINGE_DEEP: [f64; 2] = [-7.0, 4.0];
/// The steps of the turn at which the outer points are checked against the eyeball.
const TURN_STEPS: usize = 6;

/// What the piece is built on: one eye of a head, read once per head shape.
#[derive(Clone, Debug)]
pub struct Eye {
    /// The guide, every `GUIDE_STEP` mm across the eye from `x0`.
    guide: Vec<V3>,
    x0: f64,
    pub x_in: f64,
    pub x_out: f64,
    /// The eyeball's radii across, up and forward.
    pub radii: [f64; 3],
    /// How far the guide stands in front of the eyeball at the inner and the outer corner, in mm: past each corner it counts as no
    /// further.
    corner_stand: [f64; 2],
    /// How far the skin stands in front of the eyeball above the opening, in mm: `SKIN_ROWS` values per `SKIN_STEP` mm across the eye from
    /// `x_in`, each `SKIN_STEP` mm higher above the opening's edge than the one before.
    skin: Vec<f64>,
    /// The height of the opening's upper edge at each sample of `skin` across the eye.
    edge: Vec<f64>,
    /// The opening's upper and lower edge where the opening is tallest.
    pub mid_upper: V3,
    pub mid_lower: V3,
}

/// The skin's triangles sorted into 1 mm columns across the eye, to find the skin's depth at a place quickly.
pub(crate) struct Skin<'a> {
    tris: &'a [[V3; 3]],
    columns: Vec<Vec<u32>>,
    x0: f64,
}

impl<'a> Skin<'a> {
    pub(crate) fn new(tris: &'a [[V3; 3]]) -> Skin<'a> {
        let x0 = tris.iter().flatten().map(|p| p[0]).fold(f64::MAX, f64::min).floor();
        let x1 = tris.iter().flatten().map(|p| p[0]).fold(f64::MIN, f64::max);
        let mut columns = vec![Vec::new(); if tris.is_empty() { 0 } else { (x1 - x0) as usize + 1 }];
        for (i, t) in tris.iter().enumerate() {
            let a = (t.iter().map(|p| p[0]).fold(f64::MAX, f64::min) - x0) as usize;
            let b = (t.iter().map(|p| p[0]).fold(f64::MIN, f64::max) - x0) as usize;
            for c in &mut columns[a..=b] {
                c.push(i as u32);
            }
        }
        Skin { tris, columns, x0 }
    }

    /// The depth of the front-most skin at (x, y), seen from the front.
    pub(crate) fn depth(&self, x: f64, y: f64) -> Option<f64> {
        let column = self.columns.get((x - self.x0).max(-1.0) as usize).filter(|_| x >= self.x0)?;
        let mut best: Option<f64> = None;
        for &i in column {
            let [a, b, c] = self.tris[i as usize];
            if x < a[0].min(b[0]).min(c[0]) || x > a[0].max(b[0]).max(c[0]) || y < a[1].min(b[1]).min(c[1]) || y > a[1].max(b[1]).max(c[1]) {
                continue;
            }
            let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
            if den.abs() < 1e-12 {
                continue;
            }
            let w0 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
            let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
            let w2 = 1.0 - w0 - w1;
            if w0 >= -1e-9 && w1 >= -1e-9 && w2 >= -1e-9 {
                let d = w0 * a[2] + w1 * b[2] + w2 * c[2];
                best = Some(best.map_or(d, |z| z.max(d)));
            }
        }
        best
    }
}

fn smooth(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// The slope of the least squares line through (x, v) pairs.
fn slope(pairs: &[[f64; 2]]) -> f64 {
    let n = pairs.len() as f64;
    let (sx, sv) = (pairs.iter().map(|p| p[0]).sum::<f64>(), pairs.iter().map(|p| p[1]).sum::<f64>());
    let (sxx, sxv) = (pairs.iter().map(|p| p[0] * p[0]).sum::<f64>(), pairs.iter().map(|p| p[0] * p[1]).sum::<f64>());
    let den = n * sxx - sx * sx;
    if pairs.len() < 2 || den.abs() < 1e-12 { 0.0 } else { (n * sxv - sx * sv) / den }
}

impl Eye {
    /// Reads the eye from its opening, the skin round it and the eyeball's radii. None when the opening is too small to carry a lid.
    pub fn read(op: &Opening, skin: &[[V3; 3]], radii: [f64; 3]) -> Option<Eye> {
        if op.upper.len() < 40 || radii.iter().any(|r| !r.is_finite() || *r < 1.0) {
            return None;
        }
        let skin = Skin::new(skin);
        let line = Line::new(op);
        let (x_in, x_out) = (line.x_in, line.x_out);
        let x0 = x_in - INNER_REACH;
        let n = ((x_out + MAX_WING - x0) / GUIDE_STEP).ceil() as usize + 1;
        let xs: Vec<f64> = (0..n).map(|i| x0 + i as f64 * GUIDE_STEP).collect();
        let on_line: Vec<[f64; 2]> = xs.iter().map(|&x| line.at(x)).collect();
        let inside: Vec<usize> = (0..n).filter(|&i| xs[i] >= x_in && xs[i] <= x_out).collect();
        let (first, last) = (*inside.first()?, *inside.last()?);
        // across the eye, the front of the skin's lid margin just above the opening's edge
        let front: Vec<f64> = inside.iter().map(|&i| MARGIN_ABOVE.iter().filter_map(|d| skin.depth(xs[i], on_line[i][1] + d)).fold(on_line[i][0], f64::max)).collect();
        let reach = (1.0 / GUIDE_STEP) as usize;
        let mean = |v: &[f64], i: usize| {
            let (a, b) = (i.saturating_sub(reach), (i + reach).min(v.len() - 1));
            v[a..=b].iter().sum::<f64>() / (b - a + 1) as f64
        };
        let front: Vec<f64> = (0..front.len()).map(|i| mean(&front, i)).collect();
        let carry = |range: [f64; 2]| {
            let pairs: Vec<[f64; 2]> = inside.iter().zip(&front).map(|(&i, z)| [xs[i], *z]).filter(|p| (range[0]..=range[1]).contains(&((p[0] - x_in) / (x_out - x_in)))).collect();
            slope(&pairs)
        };
        let (carry_in, carry_out) = (carry(CARRY_IN).clamp(-0.3, CARRY_STEEPEST), carry(CARRY_OUT).clamp(-CARRY_STEEPEST, 0.3));
        let mut depth: Vec<f64> = (0..n)
            .map(|i| {
                if i < first {
                    front[0] + carry_in * (xs[i] - xs[first])
                } else if i > last {
                    let straight = front[front.len() - 1] + carry_out * (xs[i] - xs[last]);
                    skin.depth(xs[i], on_line[i][1]).map_or(straight, |z| straight.max(z + SKIN_OFF))
                } else {
                    front[i - first]
                }
            })
            .collect();
        let raw = depth.clone();
        for i in last + 1..n {
            depth[i] = mean(&raw[last..], i - last);
        }
        let mut guide: Vec<V3> = (0..n).map(|i| [xs[i], on_line[i][1], depth[i]]).collect();
        // each sample turns on round the fan's axis from the one before it, starting from the middle of the opening
        let mid = (((x_in + x_out) / 2.0 - x0) / GUIDE_STEP).round() as usize;
        let angle = |p: &V3| p[0].atan2(p[2] + FAN_BEHIND);
        let place = |p: &mut V3, a: f64| {
            let a = a.clamp(-3.0, 3.0);
            if a.sin().abs() > 1e-6 {
                p[2] = p[0] * a.cos() / a.sin() - FAN_BEHIND;
            }
        };
        for i in mid + 1..n {
            let least = angle(&guide[i - 1]) + MIN_TURN * GUIDE_STEP;
            if angle(&guide[i]) < least {
                place(&mut guide[i], least);
            }
        }
        for i in (0..mid).rev() {
            let most = angle(&guide[i + 1]) - MIN_TURN * GUIDE_STEP;
            if angle(&guide[i]) > most {
                place(&mut guide[i], most);
            }
        }
        let cols = op.upper.len();
        let tallest = (cols * 3 / 10..cols * 7 / 10).max_by(|&a, &b| (op.upper[a][1] - op.lower[a][1]).total_cmp(&(op.upper[b][1] - op.lower[b][1])))?;
        let mut eye = Eye { guide, x0, x_in, x_out, radii, corner_stand: [MAX_STAND; 2], skin: Vec::new(), edge: Vec::new(), mid_upper: op.upper[tallest], mid_lower: op.lower[tallest] };
        eye.corner_stand = [eye.off(eye.guide_at(x_in)).clamp(0.0, MAX_STAND), eye.off(eye.guide_at(x_out)).clamp(0.0, MAX_STAND)];
        let across = ((x_out - x_in) / SKIN_STEP).floor() as usize + 1;
        let mut off = vec![0.0; across * SKIN_ROWS];
        for i in 0..across {
            let x = x_in + i as f64 * SKIN_STEP;
            let y = line.at(x)[1];
            eye.edge.push(y);
            let mut last = 0.0;
            for k in 0..SKIN_ROWS {
                if let Some(z) = skin.depth(x, y + k as f64 * SKIN_STEP) {
                    last = eye.off([x, y + k as f64 * SKIN_STEP, z]).max(0.0);
                }
                off[i * SKIN_ROWS + k] = last;
            }
        }
        let wide = (1.0 / SKIN_STEP) as usize;
        eye.skin = (0..across * SKIN_ROWS)
            .map(|n| {
                let (i, k) = (n / SKIN_ROWS, n % SKIN_ROWS);
                let (a, b) = (i.saturating_sub(wide), (i + wide).min(across - 1));
                (a..=b).map(|j| off[j * SKIN_ROWS + k]).sum::<f64>() / (b - a + 1) as f64
            })
            .collect();
        Some(eye)
    }

    /// The guide's samples, every `GUIDE_STEP` mm across the eye.
    pub fn guide(&self) -> &[V3] {
        &self.guide
    }

    fn guide_at(&self, x: f64) -> V3 {
        let f = ((x - self.x0) / GUIDE_STEP).clamp(0.0, (self.guide.len() - 1) as f64);
        let i = (f.floor() as usize).min(self.guide.len() - 2);
        let t = f - i as f64;
        let (a, b) = (self.guide[i], self.guide[i + 1]);
        [0, 1, 2].map(|k| a[k] + t * (b[k] - a[k]))
    }

    /// How far `p` stands in front of the eyeball, in mm.
    fn off(&self, p: V3) -> f64 {
        p[2] - self.ball_depth(p[0], p[1], 1.0)
    }

    /// How far the guide counts as standing in front of the eyeball at `x`, in mm: no further past a corner than at that corner.
    fn stand(&self, x: f64) -> f64 {
        let most = if x < self.x_in { self.corner_stand[0] } else if x > self.x_out { self.corner_stand[1] } else { MAX_STAND };
        self.off(self.guide_at(x)).clamp(0.0, most)
    }

    /// How far the skin stands in front of the eyeball at `x` and the height `y`, less what hides the body under it. None past the
    /// corners.
    fn skin_off(&self, x: f64, y: f64) -> Option<f64> {
        let across = self.edge.len();
        if x < self.x_in || x > self.x_out || across < 2 {
            return None;
        }
        let f = ((x - self.x_in) / SKIN_STEP).clamp(0.0, (across - 1) as f64);
        let i = (f.floor() as usize).min(across - 2);
        let tf = f - i as f64;
        let above = y - ((1.0 - tf) * self.edge[i] + tf * self.edge[i + 1]);
        let g = (above / SKIN_STEP).clamp(0.0, (SKIN_ROWS - 1) as f64);
        let k = (g.floor() as usize).min(SKIN_ROWS - 2);
        let tg = g - k as f64;
        let at = |i: usize, k: usize| self.skin[i * SKIN_ROWS + k];
        let off = (1.0 - tf) * ((1.0 - tg) * at(i, k) + tg * at(i, k + 1)) + tf * ((1.0 - tg) * at(i + 1, k) + tg * at(i + 1, k + 1));
        // within `HIDE_OVER` mm of the lid margin's front the body comes up flush with the skin
        Some(off - HIDE * smooth((above - MARGIN_ABOVE[0]) / HIDE_OVER))
    }

    /// The half depth and the half height of the eyeball's section at `x`. Toward and past the eyeball's sides, where its section
    /// shrinks to nothing, the section of `LEAST_SECTION` of its size stands in.
    fn section(&self, x: f64) -> [f64; 2] {
        let [rx, ry, rz] = self.radii;
        let size = (1.0 - (x / rx) * (x / rx)).max(LEAST_SECTION * LEAST_SECTION).sqrt();
        [size * rz, size * ry]
    }

    /// The depth of the front of the eyeball's section at `x`, made `fit` times larger, at the height `y`.
    fn ball_depth(&self, x: f64, y: f64, fit: f64) -> f64 {
        let [deep, high] = self.section(x);
        let u = (y / (fit * high)).clamp(-1.0, 1.0);
        fit * deep * (1.0 - u * u).sqrt()
    }

    /// The eyeball's radius in the section at `x`, `rise` radians above straight ahead, from the section's centre.
    fn ball(&self, x: f64, rise: f64) -> f64 {
        let [deep, high] = self.section(x);
        1.0 / ((rise.cos() / deep).powi(2) + (rise.sin() / high).powi(2)).sqrt()
    }

    /// How many eyeball radii `p` lies from the centre: 1 on the eyeball's surface.
    pub fn radii_out(&self, p: V3) -> f64 {
        ((p[0] / self.radii[0]).powi(2) + (p[1] / self.radii[1]).powi(2) + (p[2] / self.radii[2]).powi(2)).sqrt()
    }
}

/// The lash length at `t` along the opening: a smooth curve through the three lengths that never overshoots them, held past them.
fn lash_at(lash: [f64; 3], t: f64) -> f64 {
    let [a, b, c] = LASH_AT;
    if t <= a {
        return lash[0];
    }
    if t >= c {
        return lash[2];
    }
    let (d0, d1) = ((lash[1] - lash[0]) / (b - a), (lash[2] - lash[1]) / (c - b));
    let m1 = if d0 * d1 <= 0.0 { 0.0 } else { 2.0 * d0 * d1 / (d0 + d1) };
    let hermite = |x0: f64, x1: f64, y0: f64, y1: f64, m0: f64, m1: f64| {
        let h = x1 - x0;
        let u = (t - x0) / h;
        let (u2, u3) = (u * u, u * u * u);
        (2.0 * u3 - 3.0 * u2 + 1.0) * y0 + (u3 - 2.0 * u2 + u) * h * m0 + (-2.0 * u3 + 3.0 * u2) * y1 + (u3 - u2) * h * m1
    };
    if t < b { hermite(a, b, lash[0], lash[1], 0.0, m1) } else { hermite(b, c, lash[1], lash[2], m1, 0.0) }
}

/// Which part of the piece a vertex belongs to.
pub const PART_BODY: u8 = 0;
pub const PART_LASH: u8 = 1;
pub const PART_UNDER: u8 = 2;
pub const PART_BACK: u8 = 3;

/// One eye's piece at rest, in the eye's frame (mm).
#[derive(Clone, Debug, Default)]
pub struct Built {
    pub positions: Vec<V3>,
    pub triangles: Vec<[u32; 3]>,
    /// Each vertex's part (`PART_BODY` and the others). Vertices are not shared between parts, so their edges stay sharp.
    pub parts: Vec<u8>,
    /// The hinge: a point on the blink axis, which runs along x, and the turn about +x, in degrees, that closes the piece.
    pub pivot: V3,
    pub closed_turn: f64,
}

impl Built {
    pub fn lid(&self) -> crate::lid::Lid {
        crate::lid::Lid { positions: self.positions.clone(), triangles: self.triangles.clone(), pivot: self.pivot, closed_turn: self.closed_turn }
    }
}

/// How much of the piece is left at `x`, from 0 at either end to 1 across the eye.
fn fullness(eye: &Eye, s: &Sliders, x: f64) -> f64 {
    let end = |past: f64, length: f64, power: f64| {
        let u = (past / length).clamp(0.0, 1.0);
        (1.0 - (1.0 - u) * (1.0 - u)).powf(power)
    };
    let inner = end(x - (eye.x_in - INNER_REACH), INNER_REACH + END_INSIDE, 0.5);
    let outer = end(eye.x_out + s.wing - x, s.wing + END_INSIDE, 0.5 + s.point);
    inner.min(outer)
}

/// The sections' places across the eye, closer together toward each end.
fn section_places(eye: &Eye, s: &Sliders) -> Vec<f64> {
    let (tip_in, tip_out) = (eye.x_in - INNER_REACH, eye.x_out + s.wing);
    let (len_in, len_out) = (INNER_REACH + END_INSIDE, s.wing + END_INSIDE);
    let end = |len: f64| -> Vec<f64> {
        let n = ((len / 0.6).ceil() as usize).clamp(5, 24);
        (0..n).map(|j| len * (j as f64 / n as f64).powf(1.7)).collect()
    };
    let mut xs: Vec<f64> = end(len_in).iter().map(|d| tip_in + d).collect();
    let (a, b) = (tip_in + len_in, tip_out - len_out);
    let n = (((b - a) / SECTION_STEP).ceil() as usize).max(1);
    xs.extend((0..=n).map(|j| a + (b - a) * j as f64 / n as f64));
    xs.extend(end(len_out).iter().rev().map(|d| tip_out - d));
    xs
}

/// The hinge for a rim that sits at `rim` when open and must land on `land` when closed (each as depth and height).
fn hinge(rim: [f64; 2], land: [f64; 2]) -> [f64; 2] {
    let (sn, cs) = CLIP_TURN_DEG.to_radians().sin_cos();
    // land - p = R (rim - p), with R the closing turn of (height, depth): height' = cs h - sn d, depth' = sn h + cs d
    let (h, d) = (rim[1], rim[0]);
    let rhs = [land[1] - (cs * h - sn * d), land[0] - (sn * h + cs * d)];
    let (a, b) = (1.0 - cs, sn);
    let det = a * a + b * b;
    let ph = (a * rhs[0] - b * rhs[1]) / det;
    let pd = (b * rhs[0] + a * rhs[1]) / det;
    [pd.clamp(HINGE_DEEP[0], HINGE_DEEP[1]), ph.clamp(-HINGE_UP, HINGE_UP)]
}

/// Builds one eye's piece from its sliders.
pub fn build(eye: &Eye, s: &Sliders) -> Built {
    let xs = section_places(eye, s);
    let arch_points = (((s.arch + 2.0).hypot(s.height) * 1.2 / 0.7).ceil() as usize).clamp(4, 18);
    let shell_points = 6;
    let has_lash = s.lash.iter().any(|l| *l > 0.0);
    let (tilt_sin, tilt_cos) = s.tilt.to_radians().sin_cos();

    struct Section {
        fit: f64,
        full: f64,
        /// How long the lashes are here.
        length: f64,
        /// The outer surface from the top down to the lashes' foot, then the lash edge, the bottom of the body's front under the
        /// lashes, the rim inside the eye and the top's back.
        outer: Vec<V3>,
        edge: V3,
        chin: V3,
        under: V3,
        back: V3,
        /// The rim where it lies on the eyeball.
        rim: V3,
    }

    let section = |x: f64, full: f64| -> Section {
        let g = eye.guide_at(x);
        let stand = eye.stand(x);
        // the eyeball of this section, made larger or smaller so that the guide stands `stand` mm in front of it
        let fit = (g[2] - stand).hypot(g[1]) / eye.ball(x, g[1].atan2(g[2] - stand));
        let [_, high] = eye.section(x);
        let highest = fit * high * TOP_DEG.to_radians().sin();
        // a point at the height `y`, `depth` times `full` mm behind the surface that runs through the guide along the eyeball
        let at = |y: f64, depth: f64| [x, y, eye.ball_depth(x, y, fit) + stand - full * depth];
        // the body lies on the eyeball and swells out between the corners only: past them only the lash ridge runs on
        let cover = full.min(smooth((x - eye.x_in + INNER_REACH) / COVER_END)).min(smooth((eye.x_out + COVER_END - x) / COVER_END));
        let rim_y = (g[1] - full * s.drop).min(highest - 3.0 * full);
        let foot_y = rim_y + full * RIDGE;
        let arch_y = (foot_y + full * s.height).min(highest - 0.2 * full);
        let rise_of = |y: f64| y.atan2(eye.ball_depth(x, y, fit));
        let top = (rise_of(foot_y) + cover * SPAN_DEG.to_radians()).min(TOP_DEG.to_radians()).max(rise_of(arch_y));
        let mut outer = Vec::with_capacity(shell_points + arch_points + 1);
        for j in 0..shell_points {
            let r = top + (rise_of(arch_y) - top) * j as f64 / shell_points as f64;
            outer.push(at(fit * eye.ball(x, r) * r.sin(), stand - SHELL));
        }
        for j in 0..=arch_points {
            let u = 1.0 - j as f64 / arch_points as f64;
            let swell = (1.0 - u * u) * (1.0 - u * u);
            let y = foot_y + (arch_y - foot_y) * u;
            // the body's front: at the guide's depth at the lashes' foot, and above it as far back as the skin's own lid lies
            let own = if j == arch_points { stand } else { eye.skin_off(x, y).map_or(stand, |off| off.clamp(0.0, stand)) };
            let front = g[2] + full * (SHELL + s.arch * cover - (stand - own));
            let shell = at(y, stand - SHELL);
            outer.push([x, y, shell[2] + swell * (front - shell[2]).max(0.0)]);
        }
        let foot_at = outer[outer.len() - 1];
        let length = full * lash_at(s.lash, (x - eye.x_in) / (eye.x_out - eye.x_in));
        let top_y = fit * eye.ball(x, top) * top.sin();
        Section { fit, full, length, outer, edge: foot_at, chin: [x, rim_y, foot_at[2]], under: at(rim_y, stand + INSIDE), back: at(top_y, stand + INSIDE), rim: at(rim_y, stand - SHELL) }
    };
    let mut sections: Vec<Section> = xs.iter().map(|&x| section(x, fullness(eye, s, x))).collect();

    let mid = section(eye.mid_upper[0], 1.0);
    let rim = [mid.rim[0], mid.rim[1], mid.rim[2].min(mid.chin[2])];
    let grow = 1.0 + SHELL / eye.mid_lower[1].hypot(eye.mid_lower[2]).max(1.0);
    let pivot2 = hinge([rim[2], rim[1]], [eye.mid_lower[2] * grow, eye.mid_lower[1] * grow]);
    let pivot = [0.0, pivot2[1], pivot2[0]];

    let mean_radius = (eye.radii[0] + eye.radii[1] + eye.radii[2]) / 3.0;
    // a point moved forward until it clears the eyeball at every step of the closing turn
    let clear = |p: &mut V3, need: f64| {
        for _ in 0..8 {
            let least = (1..=TURN_STEPS).map(|k| eye.radii_out(turn(*p, pivot, CLIP_TURN_DEG * k as f64 / TURN_STEPS as f64))).fold(f64::MAX, f64::min);
            if least >= need {
                break;
            }
            p[2] += (need - least) * mean_radius * 1.3 + 0.01;
        }
    };
    let need = |sec: &Section| sec.fit.min(1.0) + 0.3 * sec.full * SHELL / mean_radius;
    for sec in &mut sections {
        let need = need(sec);
        if sec.full > 0.0 {
            sec.outer.iter_mut().for_each(|p| clear(p, need));
        }
    }
    let foot = |sec: &Section| sec.outer[sec.outer.len() - 1];
    // the body's front drops straight down from the lashes' foot, the rim lies behind it, and the lashes leave the foot straight away
    // from the fan's axis
    for sec in &mut sections {
        let f = foot(sec);
        sec.chin[2] = f[2];
        sec.under[2] = sec.under[2].min(f[2] - sec.full * INSIDE);
        let fan = f[0].atan2(f[2] + FAN_BEHIND);
        sec.edge = [f[0] + sec.length * tilt_cos * fan.sin(), f[1] + sec.length * tilt_sin, f[2] + sec.length * tilt_cos * fan.cos()];
        if sec.full > 0.0 {
            let need = need(sec);
            clear(&mut sec.edge, need);
        }
    }

    let mut out = Built { pivot, closed_turn: CLIP_TURN_DEG, ..Built::default() };
    // `other_way` splits each face along its other diagonal. The lashes' top and their underside are both split from the lash edge
    // of the same section, or the two faces of a thin, twisted ridge could cut through each other.
    let strip = |out: &mut Built, part: u8, other_way: bool, line: &dyn Fn(&Section) -> Vec<V3>| {
        let base = out.positions.len() as u32;
        let per = line(&sections[0]).len() as u32;
        for sec in &sections {
            for q in line(sec) {
                out.positions.push(q);
                out.parts.push(part);
            }
        }
        for i in 0..sections.len() as u32 - 1 {
            for j in 0..per - 1 {
                let (a, b, c, d) = (base + i * per + j, base + i * per + j + 1, base + (i + 1) * per + j, base + (i + 1) * per + j + 1);
                if other_way {
                    out.triangles.push([a, b, d]);
                    out.triangles.push([a, d, c]);
                } else {
                    out.triangles.push([a, b, c]);
                    out.triangles.push([b, d, c]);
                }
            }
        }
    };
    strip(&mut out, PART_BODY, false, &|sec| sec.outer.clone());
    if has_lash {
        strip(&mut out, PART_LASH, false, &|sec| vec![sec.outer[sec.outer.len() - 1], sec.edge]);
        strip(&mut out, PART_LASH, true, &|sec| vec![sec.edge, sec.chin]);
    } else {
        strip(&mut out, PART_LASH, false, &|sec| vec![sec.outer[sec.outer.len() - 1], sec.chin]);
    }
    strip(&mut out, PART_UNDER, false, &|sec| vec![sec.chin, sec.under]);
    strip(&mut out, PART_BACK, false, &|sec| vec![sec.under, sec.back, sec.outer[0]]);

    let p = &out.positions;
    let area2 = |t: &[u32; 3]| {
        let [a, b, c] = t.map(|i| p[i as usize]);
        let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
        (u[1] * v[2] - u[2] * v[1]).hypot(u[2] * v[0] - u[0] * v[2]).hypot(u[0] * v[1] - u[1] * v[0])
    };
    let kept: Vec<[u32; 3]> = out.triangles.iter().copied().filter(|t| area2(t) > 1e-9).collect();
    let volume: f64 = kept
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| p[i as usize]);
            a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])
        })
        .sum();
    out.triangles = if volume < 0.0 { kept.iter().map(|t| [t[0], t[2], t[1]]).collect() } else { kept };
    out
}
