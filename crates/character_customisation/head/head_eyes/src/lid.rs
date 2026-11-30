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
//!    three. Past them it carries on along the nearest pair's line, and past the corners it is held, while the section shrinks toward
//!    its lash tip over the sliders Lid reach, inner and Lid reach, outer, so that long lashes run on past a corner as KOTOR's do.
//! 4. The piece turns about the line along x through the pivot, which the sliders Lid hinge height and Lid hinge depth place round the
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
const END_COLUMNS: usize = 6;
/// The places along the opening the sliders are given at, from the inner corner (0) to the outer one (1).
pub const PLACES: [f64; 3] = [0.2, 0.5, 0.8];
/// How small the section is at the very end of each reach, as a share of its size at the corner.
const END_SIZE: f64 = 0.15;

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
        }
    }
}

/// The number of sliders.
pub const COUNT: usize = 26;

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
    ("Lid reach, inner", "How far the upper lid runs past the inner corner of the eye, in mm.", 0.0, 4.0),
    ("Lid reach, outer", "How far the upper lid and its lashes run past the outer corner of the eye, in mm.", 0.0, 10.0),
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

/// Builds one eye's piece from its opening (the eye's frame, mm). Each face of the section is its own strip, so the piece's edges stay
/// sharp, and each end is closed by its own cap.
pub fn build(op: &Opening, s: &Shape) -> Lid {
    let xs: Vec<f64> = op.upper.iter().map(|p| p[0]).collect();
    let ys: Vec<f64> = op.upper.iter().map(|p| p[1]).collect();
    let zs: Vec<f64> = op.upper.iter().map(|p| p[2]).collect();
    let (x_in, x_out) = (xs[0], xs[xs.len() - 1]);
    // the columns: over the inner reach, across the opening, then over the outer reach
    let mut cols: Vec<(f64, f64)> = Vec::new();
    for k in 0..END_COLUMNS {
        let u = k as f64 / END_COLUMNS as f64;
        cols.push((x_in - s.reach * (1.0 - u), END_SIZE + (1.0 - END_SIZE) * u));
    }
    for k in 0..=COLUMNS {
        cols.push((x_in + (x_out - x_in) * k as f64 / COLUMNS as f64, 1.0));
    }
    for k in 1..=END_COLUMNS {
        let u = k as f64 / END_COLUMNS as f64;
        cols.push((x_out + s.reach_outer * u, 1.0 - (1.0 - END_SIZE) * u));
    }
    let loops: Vec<[V3; POINTS]> = cols
        .iter()
        .map(|&(x, size)| {
            let t = ((x - x_in) / (x_out - x_in)).clamp(0.0, 1.0);
            let a = [interp(&xs, &zs, x), interp(&xs, &ys, x)];
            let sec = section(s, t);
            // past the corners the section shrinks toward its lash tip
            let tip = sec[3];
            sec.map(|p| [x, a[1] + tip[1] + size * (p[1] - tip[1]), a[0] + tip[0] + size * (p[0] - tip[0])])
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
