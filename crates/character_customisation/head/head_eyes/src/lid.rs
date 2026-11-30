//! The upper lid piece: one rigid piece per eye, fitted to the head's own eye opening, that KOTOR's lid bone turns for the blink.
//!
//! Everything is in one eye's frame, in mm: the origin at the eyeball's centre, x toward the temple, y up and z forward. The other eye
//! is the mirror case, which the caller makes by flipping x.
//!
//! How the piece is made.
//! 1. The opening is read the way a person sees it: the skin and the eyeball are drawn from the front, and the white is where the
//!    eyeball shows. Its upper and lower edges, column by column, are the opening's upper and lower arches (`Opening`).
//! 2. The piece turns about the blink axis, the line along x through the pivot. The pivot lies on the eye's middle line, behind the
//!    eyeball's centre by as much as it takes for the body clips' turn (`CLIP_TURN_DEG`) to bring the piece's edge down past the lower
//!    arch. Seen about that axis, every point has a distance from the axis (rho) and an angle up from forward (beta).
//! 3. The shell is built column by column across the eye. Each point of its inner face lies just clear of the eyeball over every angle
//!    the blink sweeps that point through, so the turn never cuts the eyeball. Its outer face lies `SHELL` mm further out. Its edge hangs below the upper arch by the slider Lid cover, and it runs up under the skin far
//!    enough that it still reaches above the opening when closed. Where the skin above the opening leaves room, the outer face stays
//!    `SKIN_CLEAR` behind it and the piece is hidden. Where it does not, the outer face lies `SKIN_CLEAR` in front of the skin, and the
//!    piece is the upper lid a person sees, as KOTOR's lid piece is: our skin's own lid is under it. Closed, the piece comes down off
//!    that skin, which then shows above it.
//! 4. The lash ridge is the procedural part. Along the edge, a wedge sticks out of the shell: its length, its droop, its thickness, how
//!    blunt its ends are seen from above, and how its length leans toward the outer corner are sliders (`Shape`).
//!
//! The piece is drawn as one closed surface: a cross-section loop per column, swept across the eye, with each end closed by a fan.

/// A point or a vector, in the eye's frame (mm).
pub type V3 = [f64; 3];

/// The turn of KOTOR's lid bone from rest to closed in the body clips, in degrees.
pub const CLIP_TURN_DEG: f64 = 34.0;
/// The depth map's pixel and its reach round the eye's centre, in mm.
const PX: f64 = 0.1;
const HALF_X: f64 = 20.0;
const HALF_Y: f64 = 16.0;
/// The white must reach within this distance of the eye's centre to count, in mm.
const WHITE_NEAR: f64 = 14.0;
/// The piece's columns across the eye.
pub const COLUMNS: usize = 48;
/// The points on each side of a column's cross-section: the outer face, and the inner face.
const FACE_STEPS: usize = 8;
/// The gap between the shell's inner face and the eyeball, and the shell's thickness, in mm.
const GAP: f64 = 0.2;
pub const SHELL: f64 = 0.5;
/// How far past the lower arch the closed edge goes, in mm.
const OVERLAP: f64 = 0.4;
/// How far behind or in front of the skin the shell's outer face stays above the opening, in mm, and the least thickness of the shell
/// for it to count as behind.
const SKIN_CLEAR: f64 = 0.15;
const MIN_SHELL: f64 = 0.05;
/// How far above the skin's edge the shell runs past what the blink needs, in degrees.
const TOP_MARGIN_DEG: f64 = 8.0;
/// The share of the piece's width at each end over which the lid cover fades to nothing, so the corners follow the arch.
const COVER_FADE: f64 = 0.3;
/// The share of the piece's width at each end over which the corners' lift fades out.
const CORNER_FADE: f64 = 0.35;
/// The furthest the pivot may lie behind the eyeball's centre, in mm.
const MAX_PIVOT_BACK: f64 = 14.0;

/// The sliders of one eye's piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    /// Lid cover: how far the lid's edge comes down over the eye at rest, below the skin's edge, in mm in the middle of the eye.
    pub cover: f64,
    /// Lash length: how far the lash ridge sticks out of the lid's edge, in mm in the middle of the eye.
    pub lash_length: f64,
    /// Lash droop: how far the lash ridge points down from straight out, in degrees.
    pub lash_droop: f64,
    /// Lash ridge height: how far up the lid the lash ridge starts, in mm along the lid. The ridge's top face runs from there down to the
    /// lash tip, so a tall ridge makes the whole lid stand out, as on KOTOR's women.
    pub lash_thickness: f64,
    /// Lash ends: how blunt the ends of the lash ridge are seen from above, 0 pointed and 1 square.
    pub lash_ends: f64,
    /// Lash toward the outer corner: -1 puts the longest lashes at the inner corner, 0 in the middle and 1 at the outer corner.
    pub lash_outer: f64,
    /// Lid reach: how far the piece runs past each corner of the opening, in mm.
    pub reach: f64,
    /// Lid corners lift: how far the lid's edge stays above the opening's edge at each corner, in mm, fading out toward the middle.
    pub corner_lift: f64,
}

impl Default for Shape {
    fn default() -> Shape {
        Shape { cover: 0.5, lash_length: 0.6, lash_droop: 20.0, lash_thickness: 0.4, lash_ends: 0.5, lash_outer: 0.0, reach: 1.0, corner_lift: 0.0 }
    }
}

/// Each slider's name, its plain description and its range, in the order of `Shape::values`.
pub const SLIDERS: [(&str, &str, f64, f64); 8] = [
    ("Lid cover", "How far the upper lid comes down over the eye, in mm.", -0.5, 4.0),
    ("Lash length", "How far the thick lashes stick out of the upper lid, in mm.", 0.0, 14.0),
    ("Lash droop", "How far the lashes point down from straight out, in degrees.", -45.0, 70.0),
    ("Lash ridge height", "How far up the lid the thick ridge that carries the lashes starts, in mm.", 0.0, 8.0),
    ("Lash ends", "How blunt the ends of the lashes are seen from above: 0 pointed, 1 square.", 0.0, 1.0),
    ("Lashes toward the outer corner", "Where the longest lashes are: -1 at the inner corner, 1 at the outer corner.", -1.0, 1.0),
    ("Lid reach", "How far the upper lid runs past each corner of the eye, in mm.", 0.0, 4.0),
    ("Lid corners lift", "How far the upper lid's edge stays above each corner of the eye, in mm.", 0.0, 4.0),
];

impl Shape {
    pub fn values(&self) -> [f64; 8] {
        [self.cover, self.lash_length, self.lash_droop, self.lash_thickness, self.lash_ends, self.lash_outer, self.reach, self.corner_lift]
    }

    pub fn from_values(v: &[f64]) -> Shape {
        let at = |k: usize| v.get(k).copied().unwrap_or(Shape::default().values()[k]).clamp(SLIDERS[k].2, SLIDERS[k].3);
        Shape {
            cover: at(0),
            lash_length: at(1),
            lash_droop: at(2),
            lash_thickness: at(3),
            lash_ends: at(4),
            lash_outer: at(5),
            reach: at(6),
            corner_lift: at(7),
        }
    }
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
    /// Which part each vertex belongs to: 0 the shell's outer face, 1 the lash ridge's tip, 2 the shell's inner face.
    pub part: Vec<u8>,
    /// The pivot, on the blink axis (the frame's x through it), and the turn about +x, in degrees, that closes the piece.
    pub pivot: V3,
    pub closed_turn: f64,
    /// The turn the piece would need to close with the pivot at the eyeball's centre, in degrees.
    pub turn_at_centre: f64,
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

fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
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

/// A point's distance from the blink axis and its angle up from forward, about `pivot`.
fn polar(p: V3, pivot: V3) -> (f64, f64) {
    let (y, z) = (p[1] - pivot[1], p[2] - pivot[2]);
    (y.hypot(z), y.atan2(z))
}

/// The eyeball's profile about the blink axis is kept per degree, from `PROFILE_FROM` degrees up from forward.
const PROFILE_FROM: f64 = -110.0;
const PROFILE_BINS: usize = 260;

/// One column's plan, before the lash.
struct Column {
    x: f64,
    edge: f64,
    top: f64,
    /// The eyeball's furthest distance from the blink axis in each degree of angle, in this column's slice (0 where it has none).
    ball: Vec<f64>,
}

impl Column {
    /// Where the shell's inner face lies at angle `b`: clear of the eyeball over every angle the blink sweeps that point through.
    fn rho_in(&self, b: f64) -> f64 {
        let bin = |a: f64| ((a.to_degrees() - PROFILE_FROM).floor().max(0.0) as usize).min(PROFILE_BINS - 1);
        let (lo, hi) = (bin(b - CLIP_TURN_DEG.to_radians() - 0.02), bin(b + 0.02));
        self.ball[lo..=hi].iter().copied().fold(0.0, f64::max) + GAP
    }
}

/// The columns' places across the eye, the eyeball's profile per column and the turn the piece needs, for one pivot.
fn columns(op: &Opening, ball: &[V3], s: &Shape, pivot: V3) -> (Vec<Column>, f64) {
    let xs: Vec<f64> = op.upper.iter().map(|p| p[0]).collect();
    let (x_in, x_out) = (xs[0], xs[xs.len() - 1]);
    let (a, b) = (x_in - s.reach, x_out + s.reach);
    let up: Vec<f64> = op.upper.iter().map(|&p| polar(p, pivot).1).collect();
    let low: Vec<f64> = op.lower.iter().map(|&p| polar(p, pivot).1).collect();
    let up_rho: Vec<f64> = op.upper.iter().map(|&p| polar(p, pivot).0).collect();
    let mut cols = Vec::with_capacity(COLUMNS + 1);
    let mut need: f64 = 0.0;
    for j in 0..=COLUMNS {
        let t = j as f64 / COLUMNS as f64;
        let x = a + (b - a) * t;
        let fade = smoothstep(0.0, COVER_FADE, t) * smoothstep(0.0, COVER_FADE, 1.0 - t);
        let rho_u = interp(&xs, &up_rho, x).max(1.0);
        let beta_u = interp(&xs, &up, x);
        let corner = 1.0 - smoothstep(0.0, CORNER_FADE, t.min(1.0 - t));
        let edge = beta_u - s.cover * fade / rho_u + s.corner_lift * corner / rho_u;
        // the piece's edge must come down past the lower arch, in the opening's middle
        if x > x_in && x < x_out && t > 0.15 && t < 0.85 {
            need = need.max(edge - interp(&xs, &low, x) + OVERLAP / rho_u);
        }
        cols.push(Column { x, edge, top: beta_u + CLIP_TURN_DEG.to_radians() + TOP_MARGIN_DEG.to_radians(), ball: vec![0.0; PROFILE_BINS] });
    }
    for &p in ball {
        let (rho, beta) = polar(p, pivot);
        let bin = (beta.to_degrees() - PROFILE_FROM).floor();
        if bin < 0.0 || bin >= PROFILE_BINS as f64 {
            continue;
        }
        let jf = (p[0] - a) / (b - a) * COLUMNS as f64;
        // each point counts in the columns within 0.6 mm of it
        let reach = 0.6 / ((b - a) / COLUMNS as f64);
        let (j0, j1) = ((jf - reach).ceil().max(0.0) as usize, (jf + reach).floor().min(COLUMNS as f64));
        if j1 < 0.0 {
            continue;
        }
        for j in j0..=j1 as usize {
            let v = &mut cols[j].ball[bin as usize];
            *v = v.max(rho);
        }
    }
    // a column past the eyeball takes its neighbour's profile
    let known: Vec<usize> = (0..cols.len()).filter(|&j| cols[j].ball.iter().any(|&r| r > 0.0)).collect();
    if let (Some(&f), Some(&l)) = (known.first(), known.last()) {
        for j in 0..f {
            cols[j].ball = cols[f].ball.clone();
        }
        for j in l + 1..cols.len() {
            cols[j].ball = cols[l].ball.clone();
        }
    }
    (cols, need.max(0.0).to_degrees())
}

/// The distance from the blink axis, along the ray at angle `beta` in the plane at `x`, of the first skin triangle beyond `from`.
fn skin_rho(skin: &[[V3; 3]], x: f64, beta: f64, pivot: V3, from: f64) -> f64 {
    let o = [x, pivot[1], pivot[2]];
    let d = [0.0, beta.sin(), beta.cos()];
    let mut best = f64::INFINITY;
    for t in skin {
        let e1 = [t[1][0] - t[0][0], t[1][1] - t[0][1], t[1][2] - t[0][2]];
        let e2 = [t[2][0] - t[0][0], t[2][1] - t[0][1], t[2][2] - t[0][2]];
        let p = [d[1] * e2[2] - d[2] * e2[1], d[2] * e2[0] - d[0] * e2[2], d[0] * e2[1] - d[1] * e2[0]];
        let det = e1[0] * p[0] + e1[1] * p[1] + e1[2] * p[2];
        if det.abs() < 1e-12 {
            continue;
        }
        let tv = [o[0] - t[0][0], o[1] - t[0][1], o[2] - t[0][2]];
        let u = (tv[0] * p[0] + tv[1] * p[1] + tv[2] * p[2]) / det;
        if !(0.0..=1.0).contains(&u) {
            continue;
        }
        let q = [tv[1] * e1[2] - tv[2] * e1[1], tv[2] * e1[0] - tv[0] * e1[2], tv[0] * e1[1] - tv[1] * e1[0]];
        let v = (d[0] * q[0] + d[1] * q[1] + d[2] * q[2]) / det;
        if v < 0.0 || u + v > 1.0 {
            continue;
        }
        let r = (e2[0] * q[0] + e2[1] * q[1] + e2[2] * q[2]) / det;
        if r > from && r < best {
            best = r;
        }
    }
    best
}

/// Builds one eye's piece from its opening, its eyeball's surface points and the skin round it (the eye's frame, mm).
pub fn build(op: &Opening, ball: &[V3], skin: &[[V3; 3]], s: &Shape) -> Lid {
    let at = |back: f64| columns(op, ball, s, [0.0, 0.0, -back]);
    let (_, at_centre) = at(0.0);
    // the pivot moves back until the clips' turn closes the piece
    let back = if at_centre <= CLIP_TURN_DEG {
        0.0
    } else {
        let (mut lo, mut hi) = (0.0, MAX_PIVOT_BACK);
        for _ in 0..20 {
            let m = 0.5 * (lo + hi);
            if at(m).1 > CLIP_TURN_DEG { lo = m } else { hi = m }
        }
        hi
    };
    let pivot = [0.0, 0.0, -back];
    let (cols, _) = at(back);
    let n = cols.len();
    let xs: Vec<f64> = op.upper.iter().map(|p| p[0]).collect();
    let up: Vec<f64> = op.upper.iter().map(|&p| polar(p, pivot).1).collect();
    // the lash ridge's length along the eye: blunt or pointed ends, leaning toward one corner
    let ends = 1.0 + 7.0 * s.lash_ends;
    let lash = |t: f64| -> f64 {
        let u = (2.0 * t - 1.0).abs();
        let shape = (1.0 - u.powf(ends)).max(0.0).powf(1.0 / ends);
        shape * (1.0 + s.lash_outer * (t - 0.5) * 1.6).max(0.0)
    };
    let mut lid = Lid { pivot, closed_turn: CLIP_TURN_DEG, turn_at_centre: at_centre, ..Lid::default() };
    for (j, c) in cols.iter().enumerate() {
        let t = j as f64 / (n - 1) as f64;
        let ro = c.rho_in(c.edge) + SHELL;
        let w = lash(t);
        let len = s.lash_length * w;
        let thick = (s.lash_thickness * w.sqrt()).min(0.8 * ro * (c.top - c.edge));
        let pt = |rho: f64, beta: f64| -> V3 { [c.x, pivot[1] + rho * beta.sin(), pivot[2] + rho * beta.cos()] };
        // the skin above the opening, by angle, in this column's plane
        let arch = interp(&xs, &up, c.x);
        let near: Vec<[V3; 3]> = skin
            .iter()
            .filter(|t| t.iter().map(|p| p[0]).fold(f64::MAX, f64::min) <= c.x && t.iter().map(|p| p[0]).fold(f64::MIN, f64::max) >= c.x)
            .copied()
            .collect();
        // the skin's distance at an angle, past the eyeball's own surface there (the lid's lining lies just on the eyeball)
        let skin_at = |b: f64| -> f64 {
            let bin = ((b.to_degrees() - PROFILE_FROM).floor().max(0.0) as usize).min(PROFILE_BINS - 1);
            skin_rho(&near, c.x, b, pivot, c.ball[bin] + 0.1)
        };
        let top = c.top;
        // the outer face from the top down to the lash ridge's root
        let root = c.edge + thick / ro;
        for k in 0..=FACE_STEPS {
            let b = top + (root - top) * k as f64 / FACE_STEPS as f64;
            let ri = c.rho_in(b);
            // behind the skin where the skin leaves room, else in front of it: there the piece is the lid a person sees
            let sk = if b > arch { skin_at(b) } else { f64::INFINITY };
            let rho = if sk - SKIN_CLEAR >= ri + MIN_SHELL { (ri + SHELL).min(sk - SKIN_CLEAR) } else { (ri + SHELL).max(sk + SKIN_CLEAR) };
            lid.positions.push(pt(rho, b));
            lid.part.push(0);
        }
        // the lash ridge's tip: out from the edge, turned down by the droop
        let e = pt(ro, c.edge);
        let radial = [0.0, c.edge.sin(), c.edge.cos()];
        let down = [0.0, -c.edge.cos(), c.edge.sin()];
        let d = s.lash_droop.to_radians();
        let tip = [e[0], e[1] + len * (d.cos() * radial[1] + d.sin() * down[1]), e[2] + len * (d.cos() * radial[2] + d.sin() * down[2])];
        lid.positions.push(tip);
        lid.part.push(1);
        // the edge's inner corner, then the inner face up to the top
        for k in 0..=FACE_STEPS {
            let b = c.edge + (top - c.edge) * k as f64 / FACE_STEPS as f64;
            lid.positions.push(pt(c.rho_in(b), b));
            lid.part.push(2);
        }
    }
    // the sweep: each column's loop to the next
    let per = 2 * FACE_STEPS + 3;
    for j in 0..n - 1 {
        for k in 0..per {
            let (a, b) = ((j * per + k) as u32, (j * per + (k + 1) % per) as u32);
            let (c2, d2) = (a + per as u32, b + per as u32);
            lid.triangles.push([a, c2, b]);
            lid.triangles.push([b, c2, d2]);
        }
    }
    // the ends, closed by fans from each end loop's middle
    for (j, flip) in [(0usize, true), (n - 1, false)] {
        let m = lid.positions.len() as u32;
        let loop_: Vec<V3> = (0..per).map(|k| lid.positions[j * per + k]).collect();
        let mid = loop_.iter().fold([0.0; 3], |a, p| [a[0] + p[0], a[1] + p[1], a[2] + p[2]]).map(|v| v / per as f64);
        lid.positions.push(mid);
        lid.part.push(0);
        for k in 0..per {
            let (a, b) = ((j * per + k) as u32, (j * per + (k + 1) % per) as u32);
            lid.triangles.push(if flip { [m, b, a] } else { [m, a, b] });
        }
    }
    lid
}
