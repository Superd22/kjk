//! The upper lid piece: one rigid piece per eye, shaped like KOTOR's and fitted to the head's own eye opening, that KOTOR's lid bone
//! turns for the blink.
//!
//! Everything is in one eye's frame, in mm: the origin at the eyeball's centre, x toward the temple, y up and z forward. The other eye
//! is the mirror case, which the caller makes by flipping x.
//!
//! How the piece is made.
//! 1. The opening is read the way a person sees it: the skin and the eyeball are drawn from the front, and the white is where the
//!    eyeball shows. Its upper and lower edges, column by column, are the opening's upper and lower arches (`Opening`).
//! 2. Cut from the temple's side, KOTOR's lid piece is a wedge. Its top surface runs forward from under the brow, its front face drops
//!    down to the lashes, the lashes stick forward to their tip, and the underside runs from the lash tip back into the eyeball. The
//!    piece is that cross-section, swept along the upper arch from the inner corner to the outer one. The cross-section has five points,
//!    each placed from the arch's point in that column (z forward, y up): the top surface `DEEP` mm behind the arch, the top front
//!    corner, the lash root at the foot of the front face, the lash tip, and the underside `DEEP` mm behind the arch. The back face that
//!    closes the section is hidden in the eyeball and under the brow.
//! 3. Each point's place is a slider, given at three places along the lid: the inner part, the middle and the outer part (a fifth, a
//!    half and four fifths of the way from the inner corner to the outer one). Between them the value follows the parabola through all
//!    three. Past them it carries on along the nearest pair's line, and past the corners it is held.
//! 4. The section is placed round a line (`Line`): the opening's upper edge across the eye, which near each corner turns into the
//!    straight line carrying on from the edge's middle. The edge dives back into the corners, and KOTOR's lid does not: seen from above,
//!    its lash edge is one arc that runs on past the corners. Past each corner the piece runs on along that line for the sliders Lid
//!    reach, inner and Lid reach, outer. Over the last mm of each end (Lid end, inner and Lid end, outer), which may begin before the
//!    corner, the section narrows to almost nothing toward the middle of its back, inside the face: from above, the piece thins toward
//!    each end, and each end is one cut slanting back into the face.
//! 5. The piece turns about the line along x through the pivot, which the sliders Lid hinge height and Lid hinge depth place round the
//!    eyeball's centre. The body clips turn it by `CLIP_TURN_DEG`.

/// A point or a vector, in the eye's frame (mm).
pub type V3 = [f64; 3];

/// The turn of KOTOR's lid bone from rest to closed in the body clips, in degrees.
pub const CLIP_TURN_DEG: f64 = 34.0;
/// How far behind the arch the top surface and the underside are placed, in mm.
pub const DEEP: f64 = 9.0;
/// The depth map's pixel and its reach round the eye's centre, in mm.
const PX: f64 = 0.1;
const HALF_X: f64 = 20.0;
const HALF_Y: f64 = 16.0;
/// The white must reach within this distance of the eye's centre to count, in mm.
const WHITE_NEAR: f64 = 14.0;
/// The piece's columns across the eye, and its columns over each reach past a corner.
pub const COLUMNS: usize = 48;
/// The columns' spacing over each reach past a corner, at most, in mm.
const END_STEP: f64 = 0.5;
/// The places along the opening the sliders are given at, from the inner corner (0) to the outer one (1).
pub const PLACES: [f64; 3] = [0.2, 0.5, 0.8];
/// How small the section is at the very end of each reach, as a share of its full size.
const END_SIZE: f64 = 0.03;

/// The sliders of one eye's piece, each in mm. The ones in threes are given at the inner part, the middle and the outer part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    /// How far the lash tip stands in front of the opening's upper edge.
    pub lash_reach: [f64; 3],
    /// How far the lash tip lies above the opening's upper edge (below when negative).
    pub lash_height: [f64; 3],
    /// How far the lash tip lies in front of the lash root, and how far the root lies above the tip.
    pub lash_length: [f64; 3],
    pub lash_thickness: f64,
    /// How far the top front corner rises above the lash root: the front face's height.
    pub front_height: [f64; 3],
    /// How far the top front corner lies behind the lash root.
    pub front_lean: [f64; 3],
    /// How high the top surface is `DEEP` mm behind the opening's upper edge, above that edge.
    pub top: [f64; 3],
    /// How high the underside is `DEEP` mm behind the opening's upper edge, above that edge (below when negative).
    pub under: [f64; 3],
    /// How far the piece's hinge lies above and in front of the eyeball's centre.
    pub hinge_height: f64,
    pub hinge_depth: f64,
    /// How far the piece runs past the inner and the outer corner of the opening.
    pub reach: f64,
    pub reach_outer: f64,
    /// Over how many mm at each end, inner and outer, the piece narrows back into the face.
    pub end_cut: f64,
    pub end_cut_outer: f64,
}

impl Default for Shape {
    fn default() -> Shape {
        Shape {
            lash_reach: [3.0, 3.0, 3.5],
            lash_height: [1.0, 1.0, 1.0],
            lash_length: [0.0, 0.0, 0.0],
            lash_thickness: 0.0,
            front_height: [4.0, 4.5, 4.0],
            front_lean: [5.5, 5.5, 5.5],
            top: [8.5, 9.0, 8.0],
            under: [-3.0, -3.0, -3.5],
            hinge_height: 0.0,
            hinge_depth: 1.5,
            reach: 1.0,
            reach_outer: 1.0,
            end_cut: 3.0,
            end_cut_outer: 3.0,
        }
    }
}

/// The number of sliders.
pub const COUNT: usize = 28;

/// Each slider's name, its plain description and its range, in the order of `Shape::values`.
pub const SLIDERS: [(&str, &str, f64, f64); COUNT] = [
    ("Lash reach, inner", "How far the lashes stand in front of the eye near the inner corner, in mm.", -2.0, 16.0),
    ("Lash reach, middle", "How far the lashes stand in front of the eye in the middle, in mm.", -2.0, 16.0),
    ("Lash reach, outer", "How far the lashes stand in front of the eye near the outer corner, in mm.", -2.0, 16.0),
    ("Lash height, inner", "How far the lash tip sits above the eye's upper edge near the inner corner, in mm.", -6.0, 10.0),
    ("Lash height, middle", "How far the lash tip sits above the eye's upper edge in the middle, in mm.", -6.0, 10.0),
    ("Lash height, outer", "How far the lash tip sits above the eye's upper edge near the outer corner, in mm.", -6.0, 10.0),
    ("Lash length, inner", "How far the lashes stick out of the front of the upper lid near the inner corner, in mm.", 0.0, 14.0),
    ("Lash length, middle", "How far the lashes stick out of the front of the upper lid in the middle, in mm.", 0.0, 14.0),
    ("Lash length, outer", "How far the lashes stick out of the front of the upper lid near the outer corner, in mm.", 0.0, 14.0),
    ("Lid front height, inner", "How tall the front of the upper lid is above the lashes near the inner corner, in mm.", 0.0, 14.0),
    ("Lid front height, middle", "How tall the front of the upper lid is above the lashes in the middle, in mm.", 0.0, 14.0),
    ("Lid front height, outer", "How tall the front of the upper lid is above the lashes near the outer corner, in mm.", 0.0, 14.0),
    ("Lid front slope, inner", "How far the top of the lid's front lies behind its foot near the inner corner, in mm.", -6.0, 14.0),
    ("Lid front slope, middle", "How far the top of the lid's front lies behind its foot in the middle, in mm.", -6.0, 14.0),
    ("Lid front slope, outer", "How far the top of the lid's front lies behind its foot near the outer corner, in mm.", -6.0, 14.0),
    ("Lid top, inner", "How high the top of the lid runs under the brow near the inner corner, in mm.", -4.0, 18.0),
    ("Lid top, middle", "How high the top of the lid runs under the brow in the middle, in mm.", -4.0, 18.0),
    ("Lid top, outer", "How high the top of the lid runs under the brow near the outer corner, in mm.", -4.0, 18.0),
    ("Lid underside, inner", "How high the lid's underside runs into the eye near the inner corner, in mm.", -10.0, 6.0),
    ("Lid underside, middle", "How high the lid's underside runs into the eye in the middle, in mm.", -10.0, 6.0),
    ("Lid underside, outer", "How high the lid's underside runs into the eye near the outer corner, in mm.", -10.0, 6.0),
    ("Lash thickness", "How thick the lashes are where they leave the lid, in mm.", 0.0, 4.0),
    ("Lid hinge height", "How far above the eyeball's centre the lid turns when it blinks, in mm.", -8.0, 8.0),
    ("Lid hinge depth", "How far in front of the eyeball's centre the lid turns when it blinks, in mm.", -8.0, 8.0),
    ("Lid reach, inner", "How far the upper lid runs past the inner corner of the eye, in mm.", 0.0, 10.0),
    ("Lid reach, outer", "How far the upper lid and its lashes run past the outer corner of the eye, in mm.", 0.0, 12.0),
    ("Lid end, inner", "Over how many mm the upper lid's inner end narrows back into the face, from its tip, in mm.", 0.5, 16.0),
    ("Lid end, outer", "Over how many mm the upper lid's outer end narrows back into the face, from its tip, in mm.", 0.5, 18.0),
];

impl Shape {
    pub fn values(&self) -> [f64; COUNT] {
        let mut v = [0.0; COUNT];
        for (k, a) in [self.lash_reach, self.lash_height, self.lash_length, self.front_height, self.front_lean, self.top, self.under].iter().enumerate() {
            v[3 * k..3 * k + 3].copy_from_slice(a);
        }
        v[21] = self.lash_thickness;
        v[22] = self.hinge_height;
        v[23] = self.hinge_depth;
        v[24] = self.reach;
        v[25] = self.reach_outer;
        v[26] = self.end_cut;
        v[27] = self.end_cut_outer;
        v
    }

    pub fn from_values(v: &[f64]) -> Shape {
        let d = Shape::default().values();
        let at = |k: usize| v.get(k).copied().filter(|x| x.is_finite()).unwrap_or(d[k]).clamp(SLIDERS[k].2, SLIDERS[k].3);
        let three = |k: usize| [at(3 * k), at(3 * k + 1), at(3 * k + 2)];
        Shape {
            lash_reach: three(0),
            lash_height: three(1),
            lash_length: three(2),
            front_height: three(3),
            front_lean: three(4),
            top: three(5),
            under: three(6),
            lash_thickness: at(21),
            hinge_height: at(22),
            hinge_depth: at(23),
            reach: at(24),
            reach_outer: at(25),
            end_cut: at(26),
            end_cut_outer: at(27),
        }
    }
}

/// The value at `t` along the opening of a slider given at the three `PLACES`: the parabola through them between the outer two, and
/// the nearest pair's line past them.
pub fn along(v: [f64; 3], t: f64) -> f64 {
    let [a, b, c] = PLACES;
    if t < a {
        return v[0] + (t - a) * (v[1] - v[0]) / (b - a);
    }
    if t > c {
        return v[2] + (t - c) * (v[2] - v[1]) / (c - b);
    }
    v[0] * (t - b) * (t - c) / ((a - b) * (a - c)) + v[1] * (t - a) * (t - c) / ((b - a) * (b - c)) + v[2] * (t - a) * (t - b) / ((c - a) * (c - b))
}

/// The points of the cross-section.
pub const POINTS: usize = 5;

/// The cross-section at `t` along the opening, round the arch's point (z forward, y up): the top surface's back point, the top front
/// corner, the lash root, the lash tip and the underside's back point.
pub fn section(s: &Shape, t: f64) -> [[f64; 2]; POINTS] {
    let l = [along(s.lash_reach, t), along(s.lash_height, t)];
    let r = [l[0] - along(s.lash_length, t).max(0.0), l[1] + s.lash_thickness];
    let f = [r[0] - along(s.front_lean, t), r[1] + along(s.front_height, t).max(0.0)];
    [[-DEEP, along(s.top, t).max(f[1])], f, r, l, [-DEEP, along(s.under, t).min(l[1])]]
}

/// The eye opening seen from the front: the white's upper and lower edges, one point per 0.1 mm column from the inner corner to the
/// outer one, each on the eyeball (its depth is the eyeball's there).
#[derive(Clone, Debug, Default)]
pub struct Opening {
    pub upper: Vec<V3>,
    pub lower: Vec<V3>,
}

/// One eye's piece at rest, in the eye's frame (mm).
#[derive(Clone, Debug, Default)]
pub struct Lid {
    pub positions: Vec<V3>,
    pub triangles: Vec<[u32; 3]>,
    /// The pivot, on the blink axis (the frame's x through it), and the turn about +x, in degrees, that closes the piece.
    pub pivot: V3,
    pub closed_turn: f64,
}

impl Lid {
    /// The piece turned by `deg` degrees about the blink axis (positive closes it).
    pub fn turned(&self, deg: f64) -> Vec<V3> {
        self.positions.iter().map(|&p| turn(p, self.pivot, deg)).collect()
    }
}

/// A turn of `p` about the line along x through `pivot`, by `deg` degrees, the front going down for a positive turn.
pub fn turn(p: V3, pivot: V3, deg: f64) -> V3 {
    let (s, c) = deg.to_radians().sin_cos();
    let (y, z) = (p[1] - pivot[1], p[2] - pivot[2]);
    [p[0], pivot[1] + c * y - s * z, pivot[2] + s * y + c * z]
}

/// Piecewise linear interpolation over increasing `xs`, held at the ends.
fn interp(xs: &[f64], ys: &[f64], x: f64) -> f64 {
    if xs.is_empty() {
        return 0.0;
    }
    if x <= xs[0] {
        return ys[0];
    }
    let i = xs.partition_point(|&v| v < x);
    if i >= xs.len() {
        return ys[ys.len() - 1];
    }
    let t = if xs[i] > xs[i - 1] { (x - xs[i - 1]) / (xs[i] - xs[i - 1]) } else { 1.0 };
    ys[i - 1] + t * (ys[i] - ys[i - 1])
}

/// Reads the opening from the skin's and the eyeball's triangles (the eye's frame, mm), or None when no white shows.
pub fn opening(skin: &[[V3; 3]], ball: &[[V3; 3]]) -> Option<Opening> {
    let nx = (2.0 * HALF_X / PX) as usize;
    let ny = (2.0 * HALF_Y / PX) as usize;
    let mut z = vec![f64::NEG_INFINITY; nx * ny];
    let mut is_ball = vec![false; nx * ny];
    let mut draw = |t: &[V3; 3], b: bool| {
        let col = |x: f64| (x + HALF_X) / PX - 0.5;
        let row = |y: f64| (HALF_Y - y) / PX - 0.5;
        let x0 = t.iter().map(|p| col(p[0])).fold(f64::MAX, f64::min).ceil().max(0.0);
        let x1 = t.iter().map(|p| col(p[0])).fold(f64::MIN, f64::max).floor().min(nx as f64 - 1.0);
        let y0 = t.iter().map(|p| row(p[1])).fold(f64::MAX, f64::min).ceil().max(0.0);
        let y1 = t.iter().map(|p| row(p[1])).fold(f64::MIN, f64::max).floor().min(ny as f64 - 1.0);
        if x0 > x1 || y0 > y1 {
            return;
        }
        let [a, bb, c] = *t;
        let den = (bb[1] - c[1]) * (a[0] - c[0]) + (c[0] - bb[0]) * (a[1] - c[1]);
        if den.abs() < 1e-12 {
            return;
        }
        for j in y0 as usize..=y1 as usize {
            for i in x0 as usize..=x1 as usize {
                let x = -HALF_X + (i as f64 + 0.5) * PX;
                let y = HALF_Y - (j as f64 + 0.5) * PX;
                let w0 = ((bb[1] - c[1]) * (x - c[0]) + (c[0] - bb[0]) * (y - c[1])) / den;
                let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
                let w2 = 1.0 - w0 - w1;
                if w0 >= -1e-9 && w1 >= -1e-9 && w2 >= -1e-9 {
                    let d = w0 * a[2] + w1 * bb[2] + w2 * c[2];
                    let k = j * nx + i;
                    if d > z[k] {
                        z[k] = d;
                        is_ball[k] = b;
                    }
                }
            }
        }
    };
    for t in skin {
        draw(t, false);
    }
    for t in ball {
        draw(t, true);
    }
    // the largest patch of white near the eye's centre
    let mut seen = vec![false; nx * ny];
    let mut best: Vec<usize> = Vec::new();
    for s in 0..nx * ny {
        if !is_ball[s] || seen[s] {
            continue;
        }
        let (x, y) = (-HALF_X + ((s % nx) as f64 + 0.5) * PX, HALF_Y - ((s / nx) as f64 + 0.5) * PX);
        if x.hypot(y) > WHITE_NEAR {
            continue;
        }
        let mut stack = vec![s];
        seen[s] = true;
        let mut patch = Vec::new();
        while let Some(k) = stack.pop() {
            patch.push(k);
            let (i, j) = ((k % nx) as i64, (k / nx) as i64);
            for (di, dj) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let (ii, jj) = (i + di, j + dj);
                if ii < 0 || jj < 0 || ii >= nx as i64 || jj >= ny as i64 {
                    continue;
                }
                let q = jj as usize * nx + ii as usize;
                if is_ball[q] && !seen[q] {
                    seen[q] = true;
                    stack.push(q);
                }
            }
        }
        if patch.len() > best.len() {
            best = patch;
        }
    }
    if best.len() < 20 {
        return None;
    }
    let mut top = vec![usize::MAX; nx];
    let mut bottom = vec![0usize; nx];
    for &k in &best {
        let (i, j) = (k % nx, k / nx);
        top[i] = top[i].min(j);
        bottom[i] = bottom[i].max(j);
    }
    let mut out = Opening::default();
    for i in 0..nx {
        if top[i] == usize::MAX {
            continue;
        }
        let x = -HALF_X + (i as f64 + 0.5) * PX;
        let at = |j: usize| [x, HALF_Y - (j as f64 + 0.5) * PX, z[j * nx + i]];
        out.upper.push(at(top[i]));
        out.lower.push(at(bottom[i]));
    }
    Some(out)
}

/// The line the section is placed round, along x: the opening's upper edge across the eye, and past each end of the edge's middle the
/// straight line that carries on from it. The edge itself dives back into each corner, where KOTOR's piece does not follow it: KOTOR's
/// lash edge runs on in a nearly straight line past the corners, and its end is a cut back into the face.
#[derive(Clone, Debug)]
pub struct Line {
    xs: Vec<f64>,
    zs: Vec<f64>,
    ys: Vec<f64>,
    /// The straight lines past the inner and the outer part: depth and height, each as a + b x.
    inner: [[f64; 2]; 2],
    outer: [[f64; 2]; 2],
    pub x_in: f64,
    pub x_out: f64,
}

/// Where along the opening the straight lines are fitted to the edge, and where the edge has fully turned into them, from the inner
/// corner (0) to the outer one (1).
const LINE_FIT_IN: [f64; 2] = [0.15, 0.3];
const LINE_FIT_OUT: [f64; 2] = [0.7, 0.85];
const LINE_TURN: [f64; 2] = [0.2, 0.05];
const LINE_TURN_OUT: [f64; 2] = [0.8, 0.95];

impl Line {
    pub fn new(op: &Opening) -> Line {
        let xs: Vec<f64> = op.upper.iter().map(|p| p[0]).collect();
        let ys: Vec<f64> = op.upper.iter().map(|p| p[1]).collect();
        let zs: Vec<f64> = op.upper.iter().map(|p| p[2]).collect();
        let (x_in, x_out) = (xs[0], xs[xs.len() - 1]);
        // the least squares line through the edge between two places along it
        let fit = |vs: &[f64], range: [f64; 2]| -> [f64; 2] {
            let (mut n, mut sx, mut sv, mut sxx, mut sxv) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for (x, v) in xs.iter().zip(vs) {
                let t = (x - x_in) / (x_out - x_in);
                if t >= range[0] && t <= range[1] {
                    n += 1.0;
                    sx += x;
                    sv += v;
                    sxx += x * x;
                    sxv += x * v;
                }
            }
            let den = n * sxx - sx * sx;
            if n < 2.0 || den.abs() < 1e-12 {
                return [vs.iter().sum::<f64>() / vs.len().max(1) as f64, 0.0];
            }
            let b = (n * sxv - sx * sv) / den;
            [(sv - b * sx) / n, b]
        };
        Line { inner: [fit(&zs, LINE_FIT_IN), fit(&ys, LINE_FIT_IN)], outer: [fit(&zs, LINE_FIT_OUT), fit(&ys, LINE_FIT_OUT)], xs, zs, ys, x_in, x_out }
    }

    /// The line's depth and height at `x`.
    pub fn at(&self, x: f64) -> [f64; 2] {
        let t = (x - self.x_in) / (self.x_out - self.x_in);
        let smooth = |u: f64| {
            let u = u.clamp(0.0, 1.0);
            u * u * (3.0 - 2.0 * u)
        };
        let (w, l) = if t < 0.5 {
            (smooth((LINE_TURN[0] - t) / (LINE_TURN[0] - LINE_TURN[1])), self.inner)
        } else {
            (smooth((t - LINE_TURN_OUT[0]) / (LINE_TURN_OUT[1] - LINE_TURN_OUT[0])), self.outer)
        };
        let edge = [interp(&self.xs, &self.zs, x), interp(&self.xs, &self.ys, x)];
        let straight = [l[0][0] + l[0][1] * x, l[1][0] + l[1][1] * x];
        [edge[0] + w * (straight[0] - edge[0]), edge[1] + w * (straight[1] - edge[1])]
    }
}

/// Builds one eye's piece from its opening (the eye's frame, mm). Each face of the section is its own strip, so the piece's edges stay
/// sharp, and each end is closed by its own cap.
pub fn build(op: &Opening, s: &Shape) -> Lid {
    let line = Line::new(op);
    let (x_in, x_out) = (line.x_in, line.x_out);
    // the columns: over the inner reach, across the opening, then over the outer reach, with the size of the section in each. Each end
    // narrows over its last `end_cut` mm, which may start before the corner, so that the piece thins toward its end.
    let size = |x: f64| {
        let narrow = |past: f64, reach: f64, cut: f64| 1.0 - (1.0 - END_SIZE) * ((past - (reach - cut)) / cut.max(1e-6)).clamp(0.0, 1.0);
        narrow(x_in - x, s.reach, s.end_cut).min(narrow(x - x_out, s.reach_outer, s.end_cut_outer))
    };
    let mut xs_cols: Vec<f64> = Vec::new();
    let n_in = (s.reach / END_STEP).ceil() as usize;
    for k in (1..=n_in).rev() {
        xs_cols.push(x_in - s.reach * k as f64 / n_in as f64);
    }
    for k in 0..=COLUMNS {
        xs_cols.push(x_in + (x_out - x_in) * k as f64 / COLUMNS as f64);
    }
    let n_out = (s.reach_outer / END_STEP).ceil() as usize;
    for k in 1..=n_out {
        xs_cols.push(x_out + s.reach_outer * k as f64 / n_out as f64);
    }
    let cols: Vec<(f64, f64)> = xs_cols.iter().map(|&x| (x, size(x))).collect();
    let loops: Vec<[V3; POINTS]> = cols
        .iter()
        .map(|&(x, size)| {
            let t = ((x - x_in) / (x_out - x_in)).clamp(0.0, 1.0);
            let a = line.at(x);
            let sec = section(s, t);
            // at the ends the section narrows toward the middle of its back, inside the face
            let back = [-DEEP, 0.5 * (sec[0][1] + sec[4][1])];
            sec.map(|p| [x, a[1] + back[1] + size * (p[1] - back[1]), a[0] + back[0] + size * (p[0] - back[0])])
        })
        .collect();
    let mut lid = Lid { pivot: [0.0, s.hinge_height, s.hinge_depth], closed_turn: CLIP_TURN_DEG, ..Lid::default() };
    // the faces: top, front, the lashes' top, underside and back, each a strip from one loop to the next, facing out
    for f in 0..POINTS {
        let base = lid.positions.len() as u32;
        for l in &loops {
            lid.positions.push(l[f]);
            lid.positions.push(l[(f + 1) % POINTS]);
        }
        for j in 0..loops.len() as u32 - 1 {
            let (a, b, c, d) = (base + 2 * j, base + 2 * j + 1, base + 2 * j + 2, base + 2 * j + 3);
            lid.triangles.push([a, b, c]);
            lid.triangles.push([b, d, c]);
        }
    }
    for (l, flip) in [(&loops[0], true), (&loops[loops.len() - 1], false)] {
        let base = lid.positions.len() as u32;
        lid.positions.extend_from_slice(l);
        for k in 1..POINTS as u32 - 1 {
            let t = [base, base + k, base + k + 1];
            lid.triangles.push(if flip { [t[0], t[2], t[1]] } else { t });
        }
    }
    lid
}


/// A piece built the way KOTOR's are: a few corners joined by flat faces. Three stations along the lid (inner, peak and outer) each
/// carry the five points of the section (`POINTS`), and a tip closes each end. Each point is placed round the line (`Line`) at its own
/// x, so the piece follows the head's own opening.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wedge {
    /// Each station's place along the opening, from the inner corner (0) to the outer one (1).
    pub places: [f64; 3],
    /// Each station's five points: how far across from the station's place (toward the temple), how far in front of the line and how
    /// far above it, in mm.
    pub points: [[[f64; 3]; POINTS]; 3],
    /// Each tip: how far past its corner (outward), in front of the line and above it there, in mm.
    pub tips: [[f64; 3]; 2],
    /// How far the body of the piece runs on to each tip with its lash, from 0 (only the lash runs on to the tip, and the body ends in
    /// a flat face) to 1 (the whole end narrows to the tip).
    pub end_body: [f64; 2],
    /// How much of the end station's section the body keeps where it reaches each tip, round the lash edge there: 0 narrows it to a
    /// point, and 1 keeps it whole, so that the end is cut square.
    pub end_width: [f64; 2],
    pub hinge_height: f64,
    pub hinge_depth: f64,
}

fn add3(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub3(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale3(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

/// Builds a piece from its stations and tips (the eye's frame, mm): each face of the section is a strip of flat quads from one station
/// to the next, and each end runs on to its tip as `end_body` says.
pub fn build_wedge(op: &Opening, w: &Wedge) -> Lid {
    let line = Line::new(op);
    let (x_in, x_out) = (line.x_in, line.x_out);
    let place = |x: f64, d: [f64; 2]| -> V3 {
        let a = line.at(x);
        [x, a[1] + d[1], a[0] + d[0]]
    };
    let stations: Vec<[V3; POINTS]> = (0..3)
        .map(|k| {
            let xs = x_in + w.places[k] * (x_out - x_in);
            w.points[k].map(|p| place(xs + p[0], [p[1], p[2]]))
        })
        .collect();
    let tip = |k: usize| {
        let x = if k == 0 { x_in - w.tips[0][0] } else { x_out + w.tips[1][0] };
        place(x, [w.tips[k][1], w.tips[k][2]])
    };
    let mut lid = Lid { pivot: [0.0, w.hinge_height, w.hinge_depth], closed_turn: CLIP_TURN_DEG, ..Lid::default() };
    let mut tri = |lid: &mut Lid, a: V3, b: V3, c: V3| {
        let n = lid.positions.len() as u32;
        lid.positions.extend_from_slice(&[a, b, c]);
        lid.triangles.push([n, n + 1, n + 2]);
    };
    for f in 0..POINTS {
        let g = (f + 1) % POINTS;
        for k in 0..2 {
            let (a, b) = (stations[k], stations[k + 1]);
            tri(&mut lid, a[f], a[g], b[f]);
            tri(&mut lid, a[g], b[g], b[f]);
        }
    }
    // each end: a ring where the lash tip has reached the tip and the body has gone `end_body` of the way to it, keeping `end_width`
    // of its section round the lash edge, joined to the end station by flat faces and closed flat
    for e in 0..2 {
        let st = if e == 0 { stations[0] } else { stations[2] };
        let t = tip(e);
        let mut ring = st.map(|p| add3(p, scale3(sub3(add3(t, scale3(sub3(p, st[3]), w.end_width[e])), p), w.end_body[e])));
        ring[3] = t;
        for f in 0..POINTS {
            let g = (f + 1) % POINTS;
            let (a, b) = if e == 0 { (ring, st) } else { (st, ring) };
            tri(&mut lid, a[f], a[g], b[f]);
            tri(&mut lid, a[g], b[g], b[f]);
        }
        for k in 0..POINTS - 2 {
            let (a, b) = (ring[(4 + k + 1) % POINTS], ring[(4 + k + 2) % POINTS]);
            if e == 0 {
                tri(&mut lid, ring[4], a, b);
            } else {
                tri(&mut lid, ring[4], b, a);
            }
        }
    }
    lid
}

/// A piece described round the eyeball: each corner of the wedge as how far across it lies from its station (toward the temple, mm),
/// how far up and back over the eyeball it lies from the line (degrees, round the eyeball's centre, seen from the temple), and how far
/// it stands out from the line's distance to the eyeball's centre (mm). The tips the same, past their corners. At zero, every corner
/// lies on the line and the piece is nothing; `Shell::zero` is the thin lid our eye alone gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shell {
    pub places: [f64; 3],
    pub points: [[[f64; 3]; POINTS]; 3],
    pub tips: [[f64; 3]; 2],
    pub end_body: [f64; 2],
    pub hinge_height: f64,
    pub hinge_depth: f64,
}

/// How thick the zero lid is over the eyeball, and how far up and back over it its top and its underside run, in mm and degrees.
pub const ZERO_THICK: f64 = 0.8;
pub const ZERO_TOP: f64 = 12.0;
pub const ZERO_BACK: f64 = 50.0;

impl Shell {
    /// The lid our eye alone gives: a shell `ZERO_THICK` mm thick lying on the eyeball, from the opening's upper edge up and back
    /// under the brow, with no lash, ending at the corners.
    pub fn zero() -> Shell {
        let station = [[0.0, ZERO_BACK, ZERO_THICK], [0.0, ZERO_TOP, ZERO_THICK], [0.0, 0.0, ZERO_THICK], [0.0, 0.0, ZERO_THICK], [0.0, ZERO_BACK, 0.0]];
        Shell { places: [0.1, 0.5, 0.9], points: [station; 3], tips: [[0.0, 0.0, ZERO_THICK]; 2], end_body: [1.0, 1.0], hinge_height: 0.0, hinge_depth: 1.5 }
    }

    /// The same piece as a wedge round the opening's line.
    pub fn wedge(&self, op: &Opening) -> Wedge {
        let line = Line::new(op);
        let (x_in, x_out) = (line.x_in, line.x_out);
        // a corner round the eyeball's centre (the frame's origin) at x, made relative to the line there
        let corner = |x: f64, c: [f64; 3]| -> [f64; 2] {
            let a = line.at(x);
            let (r, ang) = (a[0].hypot(a[1]), a[1].atan2(a[0]));
            let (rr, aa) = (r + c[2], ang + c[1].to_radians());
            [rr * aa.cos() - a[0], rr * aa.sin() - a[1]]
        };
        let mut w = Wedge { places: self.places, points: [[[0.0; 3]; POINTS]; 3], tips: [[0.0; 3]; 2], end_body: self.end_body, end_width: [0.0; 2], hinge_height: self.hinge_height, hinge_depth: self.hinge_depth };
        for k in 0..3 {
            let xs = x_in + self.places[k] * (x_out - x_in);
            for p in 0..POINTS {
                let c = self.points[k][p];
                let d = corner(xs + c[0], c);
                w.points[k][p] = [c[0], d[0], d[1]];
            }
        }
        for e in 0..2 {
            let c = self.tips[e];
            let x = if e == 0 { x_in - c[0] } else { x_out + c[0] };
            let d = corner(x, c);
            w.tips[e] = [c[0], d[0], d[1]];
        }
        w
    }
}

/// A lid in two parts, each from sliders: the body, swept along the line from one corner to the other, and the lash fin along its
/// front edge. Every value is in mm round the line (forward, up), and the ones in threes are given at the inner part, the peak and the
/// outer part of the opening (`places`), joined by the parabola through them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lids {
    /// Where along the opening the inner part, the peak and the outer part lie, from the inner corner (0) to the outer one (1).
    pub places: [f64; 3],
    /// How far the lash root stands in front of the line, and above it.
    pub root_forward: [f64; 3],
    pub root_height: [f64; 3],
    /// How high the top of the lid's front stands above the line.
    pub top_height: [f64; 3],
    /// How far below the line the body's underside runs into the eye, `DEEP` mm back.
    pub under_drop: f64,
    /// How far the lash edge stands in front of the lash root, and above it.
    pub lash_forward: [f64; 3],
    pub lash_height: [f64; 3],
    /// How far the lid runs on past the inner and the outer corner, to a tip where it ends.
    pub reach: [f64; 2],
    /// Where each tip lies: how far in front of the line and above it there. Past each corner the whole section closes in on its tip.
    pub tips: [[f64; 2]; 2],
    /// Over how many mm before each end of the fin the body narrows into the lash root (0: the body stops flat at the corner).
    pub body_end: [f64; 2],
    pub hinge_height: f64,
    pub hinge_depth: f64,
}

/// The value at `t` along the opening of a value given at three places: the parabola through them, held past the corners.
fn through(places: [f64; 3], v: [f64; 3], t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    let [a, b, c] = places;
    v[0] * (t - b) * (t - c) / ((a - b) * (a - c)) + v[1] * (t - a) * (t - c) / ((b - a) * (b - c)) + v[2] * (t - a) * (t - b) / ((c - a) * (c - b))
}

/// Builds a lid from its sliders (the eye's frame, mm), as `build` does: the section (top back, top front, lash root, lash edge, under
/// back) swept along the line, each face its own strip, each end closed by a cap.
pub fn build_lids(op: &Opening, s: &Lids) -> Lid {
    let line = Line::new(op);
    let (x_in, x_out) = (line.x_in, line.x_out);
    let mut xs: Vec<f64> = Vec::new();
    let n_in = (s.reach[0] / END_STEP).ceil() as usize;
    for k in (1..=n_in).rev() {
        xs.push(x_in - s.reach[0] * k as f64 / n_in as f64);
    }
    for k in 0..=COLUMNS {
        xs.push(x_in + (x_out - x_in) * k as f64 / COLUMNS as f64);
    }
    let n_out = (s.reach[1] / END_STEP).ceil() as usize;
    for k in 1..=n_out {
        xs.push(x_out + s.reach[1] * k as f64 / n_out as f64);
    }
    let loops: Vec<[V3; POINTS]> = xs
        .iter()
        .map(|&x| {
            let t = (x - x_in) / (x_out - x_in);
            let p = |v: [f64; 3]| through(s.places, v, t);
            // past a corner: how far along the reach toward the tip (0 at the corner, 1 at the tip)
            let e = if x < x_in { 0 } else { 1 };
            let past = if x < x_in { x_in - x } else if x > x_out { x - x_out } else { 0.0 };
            let u = if past > 0.0 { (past / s.reach[e].max(1e-6)).clamp(0.0, 1.0) } else { 0.0 };
            // the body is whole inside the opening and narrows into the lash root over `body_end` mm past the corner
            let body = if past <= 0.0 { 1.0 } else if s.body_end[e] <= 0.0 { 0.0 } else { (1.0 - past / s.body_end[e]).clamp(0.0, 1.0) };
            let root = [p(s.root_forward), p(s.root_height)];
            let edge = [root[0] + p(s.lash_forward), root[1] + p(s.lash_height)];
            let top_front = [0.0, p(s.top_height)];
            let top_back = [-DEEP, p(s.top_height) + 2.2];
            let under_back = [-DEEP, -s.under_drop];
            let shrink = |q: [f64; 2]| [root[0] + body * (q[0] - root[0]), root[1] + body * (q[1] - root[1])];
            let tip = s.tips[e];
            let to_tip = |q: [f64; 2]| [q[0] + u * (tip[0] - q[0]), q[1] + u * (tip[1] - q[1])];
            let sec = [shrink(top_back), shrink(top_front), root, edge, shrink(under_back)].map(to_tip);
            let a = line.at(x);
            sec.map(|q| [x, a[1] + q[1], a[0] + q[0]])
        })
        .collect();
    let mut lid = Lid { pivot: [0.0, s.hinge_height, s.hinge_depth], closed_turn: CLIP_TURN_DEG, ..Lid::default() };
    for f in 0..POINTS {
        let base = lid.positions.len() as u32;
        for l in &loops {
            lid.positions.push(l[f]);
            lid.positions.push(l[(f + 1) % POINTS]);
        }
        for j in 0..loops.len() as u32 - 1 {
            let (a, b, c, d) = (base + 2 * j, base + 2 * j + 1, base + 2 * j + 2, base + 2 * j + 3);
            lid.triangles.push([a, b, c]);
            lid.triangles.push([b, d, c]);
        }
    }
    for (l, flip) in [(&loops[0], true), (&loops[loops.len() - 1], false)] {
        let base = lid.positions.len() as u32;
        lid.positions.extend_from_slice(l);
        for k in 1..POINTS as u32 - 1 {
            let t = [base, base + k, base + k + 1];
            lid.triangles.push(if flip { [t[0], t[2], t[1]] } else { t });
        }
    }
    lid
}

/// The upper lid made from named sliders, the way KOTOR's are made: a body round the opening's line and a lash fin along its front,
/// given at three stations (the inner part, the peak and the outer part), each end run on past its corner to a tip. Every value is in
/// mm round the line (`Line`: in front of it and above it), except the places along the opening and how each end closes.
///
/// The body at each station is four corners: the top of its front, the lash root at the foot of the front, and two back corners `DEEP`
/// mm behind the line, the top surface's under the brow and the underside's in the eye. The lash fin is the lash edge in front of the
/// root: from above, the edge is one line through the inner tip, the three stations and the outer tip. In KOTOR the outer station is
/// skewed: its lash edge and back corners lie further toward the temple than its root, so the skews are their own sliders.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Upper {
    pub places: [f64; 3],
    pub root_forward: [f64; 3],
    pub root_height: [f64; 3],
    pub top_forward: [f64; 3],
    pub top_height: [f64; 3],
    pub brow_height: f64,
    pub under_height: [f64; 3],
    pub lash_forward: [f64; 3],
    pub lash_height: [f64; 3],
    /// Toward the temple from the station's lash root: the inner station's underside, the outer station's top, underside and lash edge.
    pub inner_under_skew: f64,
    pub outer_top_skew: f64,
    pub outer_under_skew: f64,
    pub outer_lash_skew: f64,
    /// The outer station's back corners: how far behind the line its top and its underside run, and how high its top runs there.
    pub outer_top_depth: f64,
    pub outer_brow_height: f64,
    pub outer_under_depth: f64,
    pub reach: [f64; 2],
    pub tip_forward: [f64; 2],
    pub tip_height: [f64; 2],
    pub end_body: [f64; 2],
    pub end_width: [f64; 2],
    pub hinge_height: f64,
    pub hinge_depth: f64,
}

/// The number of the upper lid's sliders. The hinge's two come last.
pub const UPPER_COUNT: usize = 44;

/// Each of the upper lid's sliders: its name, its plain description and its range, in the order of `Upper::values`.
pub const UPPER_SLIDERS: [(&str, &str, f64, f64); UPPER_COUNT] = [
    ("Lid inner part place", "Where the inner part of the upper lid lies along the eye, from the inner corner (0) to the outer one (1).", 0.0, 0.4),
    ("Lid peak place", "Where the peak of the upper lid lies along the eye, from the inner corner (0) to the outer one (1).", 0.3, 0.8),
    ("Lid outer part place", "Where the outer part of the upper lid lies along the eye, from the inner corner (0) to the outer one (1).", 0.6, 1.0),
    ("Lash root forward, inner", "How far the foot of the lashes stands in front of the eye's upper edge at the inner part, in mm.", -4.0, 14.0),
    ("Lash root forward, peak", "How far the foot of the lashes stands in front of the eye's upper edge at the peak, in mm.", -4.0, 14.0),
    ("Lash root forward, outer", "How far the foot of the lashes stands in front of the eye's upper edge at the outer part, in mm.", -4.0, 14.0),
    ("Lash root height, inner", "How far the foot of the lashes sits above the eye's upper edge at the inner part, in mm.", -6.0, 6.0),
    ("Lash root height, peak", "How far the foot of the lashes sits above the eye's upper edge at the peak, in mm.", -6.0, 6.0),
    ("Lash root height, outer", "How far the foot of the lashes sits above the eye's upper edge at the outer part, in mm.", -6.0, 6.0),
    ("Lid top forward, inner", "How far the top of the lid's front stands in front of the eye's upper edge at the inner part, in mm.", -6.0, 14.0),
    ("Lid top forward, peak", "How far the top of the lid's front stands in front of the eye's upper edge at the peak, in mm.", -6.0, 14.0),
    ("Lid top forward, outer", "How far the top of the lid's front stands in front of the eye's upper edge at the outer part, in mm.", -6.0, 14.0),
    ("Lid top height, inner", "How far the top of the lid's front sits above the eye's upper edge at the inner part, in mm.", -4.0, 14.0),
    ("Lid top height, peak", "How far the top of the lid's front sits above the eye's upper edge at the peak, in mm.", -4.0, 14.0),
    ("Lid top height, outer", "How far the top of the lid's front sits above the eye's upper edge at the outer part, in mm.", -4.0, 14.0),
    ("Lid brow height", "How high the top of the lid runs under the brow, 9 mm behind the eye's upper edge, in mm.", -4.0, 18.0),
    ("Lid underside, inner", "How high the lid's underside runs into the eye, 9 mm behind its upper edge, at the inner part, in mm.", -10.0, 6.0),
    ("Lid underside, peak", "How high the lid's underside runs into the eye, 9 mm behind its upper edge, at the peak, in mm.", -10.0, 6.0),
    ("Lid underside, outer", "How high the lid's underside runs into the eye, 9 mm behind its upper edge, at the outer part, in mm.", -10.0, 6.0),
    ("Lash length, inner", "How far the lash edge stands in front of the foot of the lashes at the inner part, in mm.", 0.0, 16.0),
    ("Lash length, peak", "How far the lash edge stands in front of the foot of the lashes at the peak, in mm.", 0.0, 16.0),
    ("Lash length, outer", "How far the lash edge stands in front of the foot of the lashes at the outer part, in mm.", 0.0, 16.0),
    ("Lash lift, inner", "How far the lash edge sits above the foot of the lashes at the inner part (below when negative), in mm.", -6.0, 6.0),
    ("Lash lift, peak", "How far the lash edge sits above the foot of the lashes at the peak (below when negative), in mm.", -6.0, 6.0),
    ("Lash lift, outer", "How far the lash edge sits above the foot of the lashes at the outer part (below when negative), in mm.", -6.0, 6.0),
    ("Lid underside sweep, inner", "How far the lid's underside at the inner part runs toward the nose, in mm.", -12.0, 4.0),
    ("Lid top sweep, outer", "How far the top of the lid at the outer part runs toward the temple, in mm.", -4.0, 10.0),
    ("Lid underside sweep, outer", "How far the lid's underside at the outer part runs toward the temple, in mm.", -4.0, 10.0),
    ("Lash sweep, outer", "How far the lash edge at the outer part runs toward the temple from the foot of the lashes, in mm.", -4.0, 10.0),
    ("Lid top depth, outer", "How far behind the eye's upper edge the top of the lid runs under the brow at the outer part, in mm.", 0.0, 12.0),
    ("Lid brow height, outer", "How high the top of the lid runs under the brow at the outer part, in mm.", -4.0, 18.0),
    ("Lid underside depth, outer", "How far behind the eye's upper edge the lid's underside runs into the eye at the outer part, in mm.", 0.0, 12.0),
    ("Lid reach, inner", "How far the upper lid runs past the inner corner of the eye to its tip, in mm.", 0.0, 14.0),
    ("Lid reach, outer", "How far the upper lid runs past the outer corner of the eye to its tip, in mm.", 0.0, 14.0),
    ("Lid tip forward, inner", "How far the inner tip stands in front of the line of the eye's upper edge, in mm.", -16.0, 10.0),
    ("Lid tip forward, outer", "How far the outer tip stands in front of the line of the eye's upper edge, in mm.", -16.0, 10.0),
    ("Lid tip height, inner", "How far the inner tip sits above the line of the eye's upper edge, in mm.", -6.0, 6.0),
    ("Lid tip height, outer", "How far the outer tip sits above the line of the eye's upper edge, in mm.", -6.0, 6.0),
    ("Lid end, inner", "How the inner end closes, from 0 (only the lashes run on to the tip, and the lid ends flat) to 1 (the whole end narrows to the tip).", 0.0, 1.0),
    ("Lid end, outer", "How the outer end closes, from 0 (only the lashes run on to the tip, and the lid ends flat) to 1 (the whole end narrows to the tip).", 0.0, 1.0),
    ("Lid end width, inner", "How wide the inner end stays where it reaches its tip, from 0 (it narrows to a point) to 1 (it keeps its full width and is cut square).", 0.0, 1.0),
    ("Lid end width, outer", "How wide the outer end stays where it reaches its tip, from 0 (it narrows to a point) to 1 (it keeps its full width and is cut square).", 0.0, 1.0),
    ("Lid hinge height", "How far above the eyeball's centre the lid turns when it blinks, in mm.", -8.0, 8.0),
    ("Lid hinge depth", "How far in front of the eyeball's centre the lid turns when it blinks, in mm.", -8.0, 10.0),
];

impl Upper {
    pub fn values(&self) -> [f64; UPPER_COUNT] {
        let mut v = [0.0; UPPER_COUNT];
        for (k, a) in [self.places, self.root_forward, self.root_height, self.top_forward, self.top_height].iter().enumerate() {
            v[3 * k..3 * k + 3].copy_from_slice(a);
        }
        v[15] = self.brow_height;
        for (k, a) in [self.under_height, self.lash_forward, self.lash_height].iter().enumerate() {
            v[16 + 3 * k..19 + 3 * k].copy_from_slice(a);
        }
        v[25..32].copy_from_slice(&[
            self.inner_under_skew,
            self.outer_top_skew,
            self.outer_under_skew,
            self.outer_lash_skew,
            self.outer_top_depth,
            self.outer_brow_height,
            self.outer_under_depth,
        ]);
        for (k, a) in [self.reach, self.tip_forward, self.tip_height, self.end_body].iter().enumerate() {
            v[32 + 2 * k..34 + 2 * k].copy_from_slice(a);
        }
        v[40..42].copy_from_slice(&self.end_width);
        v[42] = self.hinge_height;
        v[43] = self.hinge_depth;
        v
    }

    /// The lid from slider values, each held in its range. A list of 42 values is from before the end widths, which it leaves at 0.
    pub fn from_values(v: &[f64]) -> Upper {
        let mut v = v.to_vec();
        if v.len() == 42 {
            v.splice(40..40, [0.0, 0.0]);
        }
        let at = |k: usize| v.get(k).copied().filter(|x| x.is_finite()).unwrap_or(0.0).clamp(UPPER_SLIDERS[k].2, UPPER_SLIDERS[k].3);
        let three = |k: usize| [at(k), at(k + 1), at(k + 2)];
        let two = |k: usize| [at(k), at(k + 1)];
        Upper {
            places: three(0),
            root_forward: three(3),
            root_height: three(6),
            top_forward: three(9),
            top_height: three(12),
            brow_height: at(15),
            under_height: three(16),
            lash_forward: three(19),
            lash_height: three(22),
            inner_under_skew: at(25),
            outer_top_skew: at(26),
            outer_under_skew: at(27),
            outer_lash_skew: at(28),
            outer_top_depth: at(29),
            outer_brow_height: at(30),
            outer_under_depth: at(31),
            reach: two(32),
            tip_forward: two(34),
            tip_height: two(36),
            end_body: two(38),
            end_width: two(40),
            hinge_height: at(42),
            hinge_depth: at(43),
        }
    }

    /// The lid's corners as a wedge round the line. The top of the front never sits below the lash root, nor stands in front of it, so
    /// that the front never folds over.
    pub fn wedge(&self) -> Wedge {
        let mut points = [[[0.0; 3]; POINTS]; 3];
        for k in 0..3 {
            let root = [self.root_forward[k], self.root_height[k]];
            let top = [self.top_forward[k].min(root[0]), self.top_height[k].max(root[1])];
            let skew = |inner: f64, outer: f64| if k == 0 { inner } else if k == 2 { outer } else { 0.0 };
            let outer = k == 2;
            let brow = if outer { self.outer_brow_height } else { self.brow_height };
            points[k] = [
                [skew(0.0, self.outer_top_skew), if outer { -self.outer_top_depth } else { -DEEP }, brow.max(top[1])],
                [0.0, top[0], top[1]],
                [0.0, root[0], root[1]],
                [skew(0.0, self.outer_lash_skew), root[0] + self.lash_forward[k], root[1] + self.lash_height[k]],
                [
                    skew(self.inner_under_skew, self.outer_under_skew),
                    if outer { -self.outer_under_depth } else { -DEEP },
                    self.under_height[k].min(root[1] + self.lash_height[k]),
                ],
            ];
        }
        Wedge {
            places: self.places,
            points,
            tips: [0, 1].map(|e| [self.reach[e], self.tip_forward[e], self.tip_height[e]]),
            end_body: self.end_body,
            end_width: self.end_width,
            hinge_height: self.hinge_height,
            hinge_depth: self.hinge_depth,
        }
    }
}

/// Builds the upper lid from its sliders (the eye's frame, mm).
pub fn build_upper(op: &Opening, u: &Upper) -> Lid {
    build_wedge(op, &u.wedge())
}

/// The frame the lids are fitted in: the origin halfway between the base head's eyeball centres, x toward the one at +x, y up and z
/// forward, scaled so that the two centres lie 63 mm apart. The fit and the browser build both place the lids in it.
#[derive(Clone, Copy, Debug)]
pub struct HeadFrame {
    pub origin: V3,
    pub rows: [V3; 3],
    pub scale: f64,
}

impl HeadFrame {
    /// The frame from the base head's two eyeball centres (metres), the one at +x first.
    pub fn from_eyes(e0: V3, e1: V3) -> HeadFrame {
        let origin = scale3(add3(e0, e1), 0.5);
        let x = sub3(e0, e1);
        let apart = norm3(x);
        let x = scale3(x, 1.0 / apart);
        let y = [-x[1] * x[0], 1.0 - x[1] * x[1], -x[1] * x[2]];
        let y = scale3(y, 1.0 / norm3(y));
        let mut z = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        if z[2] < 0.0 {
            z = scale3(z, -1.0);
        }
        HeadFrame { origin, rows: [x, y, z], scale: 63.0 / apart }
    }

    pub fn local(&self, p: V3) -> V3 {
        let d = sub3(p, self.origin);
        self.rows.map(|r| (r[0] * d[0] + r[1] * d[1] + r[2] * d[2]) * self.scale)
    }

    pub fn world(&self, l: V3) -> V3 {
        (0..3).fold(self.origin, |s, k| add3(s, scale3(self.rows[k], l[k] / self.scale)))
    }
}

fn norm3(a: V3) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

/// Every this many rings and columns of the eyeball's grid are drawn when the opening is read.
pub const BALL_STEP: usize = 3;
/// The skin triangles with every corner within this distance of the eyeball's centre are drawn when the opening is read, in mm.
pub const SKIN_REACH: f64 = 34.0;

/// The eyeball's triangles from its points on the grid of `ball` (rings, then columns), every `BALL_STEP` rings and columns.
pub fn ball_triangles(pts: &[V3]) -> Vec<[V3; 3]> {
    let (rings, cols) = (crate::ball::rings(), crate::ball::COLUMNS);
    let mut tris = Vec::new();
    let mut i = 0;
    while i + BALL_STEP < rings {
        for j in (0..cols).step_by(BALL_STEP) {
            let jn = (j + BALL_STEP) % cols;
            let (a, b, c, d) = (pts[i * cols + j], pts[i * cols + jn], pts[(i + BALL_STEP) * cols + j], pts[(i + BALL_STEP) * cols + jn]);
            tris.push([a, c, b]);
            tris.push([b, c, d]);
        }
        i += BALL_STEP;
    }
    tris
}

/// One eye's lid placed on a head, in the head's own coordinates (metres): its triangles facing out, the pivot and the unit axis of
/// the blink, and the turn about that axis, right-handed and in degrees, that closes it.
#[derive(Clone, Debug, Default)]
pub struct Placed {
    pub positions: Vec<V3>,
    pub triangles: Vec<[u32; 3]>,
    pub pivot: V3,
    pub axis: V3,
    pub closed_turn: f64,
}

/// The upper lid of the eye whose eyeball is `ball` on a head (`raw`, metres, with its `tris`), built from the sliders `u` on the
/// opening the head's own skin and eyeball give, as the lid fit builds it. None when no white shows.
pub fn upper_on_head(raw: &[V3], tris: &[[u32; 3]], fr: &HeadFrame, ball: &crate::ellipsoid::Ellipsoid, u: &Upper) -> Option<Placed> {
    let c = fr.local(ball.centre);
    let mx = if c[0] > 0.0 { 1.0 } else { -1.0 };
    let to_eye = |l: V3| [(l[0] - c[0]) * mx, l[1] - c[1], l[2] - c[2]];
    let back = |q: V3| fr.world([q[0] * mx + c[0], q[1] + c[1], q[2] + c[2]]);
    let local: Vec<V3> = raw.iter().map(|&p| fr.local(p)).collect();
    let skin: Vec<[V3; 3]> = tris
        .iter()
        .map(|t| t.map(|i| local[i as usize]))
        .filter(|t| t.iter().all(|p| norm3(sub3(*p, c)) < SKIN_REACH))
        .map(|t| t.map(to_eye))
        .collect();
    let pts: Vec<V3> = ball.points().iter().map(|&p| to_eye(fr.local(p))).collect();
    let op = opening(&skin, &ball_triangles(&pts))?;
    let lid = build_upper(&op, u);
    let positions: Vec<V3> = lid.positions.iter().map(|&p| back(p)).collect();
    let triangles = lid.triangles.iter().map(|t| if mx > 0.0 { *t } else { [t[0], t[2], t[1]] }).collect();
    let pivot = back(lid.pivot);
    let axis = sub3(back(add3(lid.pivot, [1.0, 0.0, 0.0])), pivot);
    let mut axis = scale3(axis, 1.0 / norm3(axis));
    // the axis turned so that a right-handed turn by the closing angle closes the lid, as it does in the eye's frame
    let front = lid.positions.iter().copied().fold([0.0, 0.0, f64::MIN], |a, p| if p[2] > a[2] { p } else { a });
    let want = back(turn(front, lid.pivot, lid.closed_turn));
    let about = |axis: V3, deg: f64| {
        let (s, co) = deg.to_radians().sin_cos();
        let v = sub3(back(front), pivot);
        let d = axis[0] * v[0] + axis[1] * v[1] + axis[2] * v[2];
        let cr = [axis[1] * v[2] - axis[2] * v[1], axis[2] * v[0] - axis[0] * v[2], axis[0] * v[1] - axis[1] * v[0]];
        add3(pivot, add3(add3(scale3(v, co), scale3(cr, s)), scale3(axis, d * (1.0 - co))))
    };
    if norm3(sub3(about(axis, lid.closed_turn), want)) > norm3(sub3(about(scale3(axis, -1.0), lid.closed_turn), want)) {
        axis = scale3(axis, -1.0);
    }
    Some(Placed { positions, triangles, pivot, axis, closed_turn: lid.closed_turn })
}
