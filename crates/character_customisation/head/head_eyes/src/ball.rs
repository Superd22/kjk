//! The eyeball as viewer 2 draws it, and the push that makes it meet the lids.
//!
//! A plain eyeball is a sphere round the mean of its 8 eyeball-centre vertices, with the radius that `piece::eyeball_radius` reads
//! from them. On our heads the lids stand off that sphere: the lower lid's margin and the corners float up to a few mm in front of the
//! white, and a shadowed ledge shows between them. The push moves the front of the eyeball forward to meet them, while the skin stays
//! where it is.
//!
//! On the front of the eyeball every point moves straight forward, along the head's +z. Viewer 2 maps the eye's paint onto the eyeball
//! by each point's place seen from the front, so a forward move leaves the paint where it was seen from the front: the iris keeps its
//! place, its size and its shape. Toward the eyeball's outline seen from the front, the way a point moves turns to straight out from
//! the centre (`way`), so that the eyeball also fills an opening whose corner reaches past its outline. Under the lids, each point moves
//! until it lies `Push::clear` behind the lid on its way. In the opening, the push is the smoothest surface that meets those values at
//! the lid's margin.
//!
//! The eyeball is a grid of rings round the eye's forward axis (+z of the head's frame), from the front pole backward: `FRONT_RINGS`
//! rings `RING_DEG` apart, then `BACK` rings to the back pole, each with `COLUMNS` points round it. Only the front rings move. A head's
//! file holds, for the left eye and then the right eye, the push of every point of the front rings, ring after ring, `COLUMNS` values
//! each, as little-endian i16 values in units of `PUSH_UNIT` of the radius. A negative push moves the point back: under the skin, a
//! point of the eyeball that would show through the skin gives way (`Push::dent`), so the eyeball keeps its size everywhere else. The
//! files written before the pushes were signed held only pushes under 32,768, which read the same.

use crate::piece::V3;

/// The angle between two front rings, in degrees.
pub const RING_DEG: f64 = 0.75;
/// The number of front rings, from the front pole (ring 0) to `(FRONT_RINGS - 1) * RING_DEG` degrees from it.
pub const FRONT_RINGS: usize = 147;
/// The rings behind the front rings, as degrees from the front pole. The last one is the back pole.
pub const BACK: [f64; 7] = [120.0, 130.0, 140.0, 150.0, 160.0, 170.0, 180.0];
/// The points round each ring.
pub const COLUMNS: usize = 240;
/// The unit of a stored push, as a share of the radius.
pub const PUSH_UNIT: f64 = 1e-4;
/// The number of stored pushes per eye.
pub const PER_EYE: usize = FRONT_RINGS * COLUMNS;
/// Between these angles from the front pole, in degrees, the way a point moves turns from straight forward to straight out from the
/// centre (`way`).
pub const TURN: [f64; 2] = [72.0, 86.0];
/// How much finer the grid is on which the lids are read.
const FINE: usize = 3;

/// The angle of ring `i` from the front pole, in degrees.
pub fn ring_deg(i: usize) -> f64 {
    if i < FRONT_RINGS { i as f64 * RING_DEG } else { BACK[i - FRONT_RINGS] }
}

/// The number of rings.
pub fn rings() -> usize {
    FRONT_RINGS + BACK.len()
}

/// The unit direction of ring `i`, column `j`.
pub fn direction(i: usize, j: usize) -> V3 {
    let (st, ct) = ring_deg(i).to_radians().sin_cos();
    let (sp, cp) = (j as f64 * 360.0 / COLUMNS as f64).to_radians().sin_cos();
    [st * cp, st * sp, ct]
}

/// The unit vector along which the point of ring `i` with unit direction `u` moves: straight forward on the front of the eyeball, where
/// the paint is, and straight out from the centre toward its outline seen from the front, so that the eyeball can also fill an opening
/// that reaches past its outline.
pub fn way(i: usize, u: V3) -> V3 {
    let w = smoothstep(TURN[0], TURN[1], ring_deg(i));
    let v = [w * u[0], w * u[1], (1.0 - w) + w * u[2]];
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

/// The triangles of the grid, facing out.
pub fn triangles() -> Vec<[u32; 3]> {
    let mut t = Vec::with_capacity(2 * (rings() - 1) * COLUMNS);
    for i in 0..rings() - 1 {
        for j in 0..COLUMNS {
            let k = (j + 1) % COLUMNS;
            let (a, b, c, d) = (i * COLUMNS + j, (i + 1) * COLUMNS + j, i * COLUMNS + k, (i + 1) * COLUMNS + k);
            t.push([a as u32, b as u32, d as u32]);
            t.push([a as u32, d as u32, c as u32]);
        }
    }
    t
}

/// The eyeball's points round `centre` at `radius`, each moved along its `way` by its push (`push` holds one eye's `PER_EYE` stored values,
/// or is empty for a plain sphere).
pub fn points(centre: V3, radius: f64, push: &[i16]) -> Vec<V3> {
    let mut p = Vec::with_capacity(rings() * COLUMNS);
    for i in 0..rings() {
        for j in 0..COLUMNS {
            let u = direction(i, j);
            let f = if i < FRONT_RINGS && !push.is_empty() { push[i * COLUMNS + j] as f64 * PUSH_UNIT } else { 0.0 };
            let w = way(i, u);
            p.push([0, 1, 2].map(|a| centre[a] + radius * (u[a] + f * w[a])));
        }
    }
    p
}

/// A head's stored pushes, both eyes (left first), from a file's bytes.
pub fn read(bytes: &[u8]) -> [Vec<i16>; 2] {
    assert_eq!(bytes.len(), 4 * PER_EYE, "an eyeball push file holds {} bytes, not {}", 4 * PER_EYE, bytes.len());
    let all: Vec<i16> = bytes.as_chunks::<2>().0.iter().map(|c| i16::from_le_bytes(*c)).collect();
    [all[..PER_EYE].to_vec(), all[PER_EYE..].to_vec()]
}

/// A head's pushes as a file's bytes.
pub fn write(push: &[Vec<i16>; 2]) -> Vec<u8> {
    push.iter().flatten().flat_map(|v| v.to_le_bytes()).collect()
}

/// How the push is made. Lengths are in mm, on an eyeball of `piece::EYEBALL_RADIUS`; they scale with the eyeball's radius.
#[derive(Clone, Copy, Debug)]
pub struct Push {
    /// How far behind the lid in front of it a point stays.
    pub clear: f64,
    /// A lid surface counts only if it lies within this distance in front of the point. Farther, the point is in the opening.
    pub reach: f64,
    /// A lid surface up to this far behind a point holds the point where it is: the lids' lining lies on the eyeball there.
    pub behind: f64,
    /// Under the lids, a point moves fully up to the first distance from the opening, measured along the sphere, and not at all from
    /// the second.
    pub under: [f64; 2],
    /// Toward the last front ring the push falls to nothing: full up to the first angle from the front pole, in degrees, none from the
    /// second.
    pub rim: [f64; 2],
    /// Rounds of relaxation of the push in the opening, each one moving every point toward the mean of its neighbours.
    pub rounds: usize,
    /// Rounds of the last smoothing of the whole front half, each one taking every point half way to the mean of its neighbours.
    pub smooth: usize,
    /// The views, as turns about the vertical line through the eyeball's centre in degrees, from which no point may show in front of
    /// the outer skin outside the opening (reading 138's views).
    pub views: [f64; 3],
    /// How far outside the opening's edge, seen from a side view, the skin still counts as the opening's own.
    pub edge: f64,
    /// Seen from a view, how far round a point the skin is checked, in mm.
    pub spread: f64,
    /// How many rings of grid neighbours round a point of the plain eyeball that already shows through the skin also stay still.
    pub stuck_rings: usize,
    /// How far back a point of the plain eyeball that shows in front of outer skin, seen from one of `Push::views` as reading 138 looks,
    /// may move, until it lies behind that skin (a dent), in mm. A point behind the lids' lining stays in front of the lining, which
    /// hides it. With 0 the eyeball never moves back, as before the pushes were signed.
    pub dent: f64,
    /// Whether the dent is on (with `dent` as its depth).
    pub dent_views: bool,
    /// The eyeball as a cap, as KOTOR's is: outside the opening's edge, seen round the centre, a point moves back by this many mm per mm
    /// it lies outside the edge (along the sphere), up to `dent`. With 0 there is no cap.
    pub cap: f64,
    /// Whether a point that lies outside outer skin along its own line from the centre moves back behind that skin, by up to `dent`,
    /// even inside the opening's edge. The opening's edge lies under the lids, so where the skin beside the outer corner or under the
    /// lower lid lies inside the eyeball, the points there count as inside the opening and would otherwise show through the skin.
    pub bury: bool,
    /// The count of points that show through the skin (`shows`, which the eyeball fit reads) leaves out the points within this many
    /// degrees, round the centre, of the opening's outer corner: there the skin beside the corner may lie inside the eyeball, and the
    /// eyeball gives way there alone (`dent`, `cap`) instead of shrinking as a whole. 0 for none.
    pub corner_free: f64,
    /// The count of points that show through the skin also leaves out the points under the outer half of the lower lid, below the
    /// opening's lower arch seen from the front: the skin under the lower lid follows KOTOR's skin, which lies inside KOTOR's eyeball,
    /// so the eyeball gives way there alone (`dent`) instead of shrinking as a whole and leaving the lid's lining bare.
    pub lower_free: bool,
    /// With `lower_free`, the whole lower lid instead of its outer half.
    pub lower_whole: bool,
}

impl Default for Push {
    fn default() -> Self {
        Push { clear: 0.1, reach: 8.0, behind: 1.0, under: [2.0, 5.0], rim: [100.0, 109.0], rounds: 1500, smooth: 20, views: [0.0, 35.0, -35.0], edge: 0.3, spread: 0.5, stuck_rings: 4, dent: 0.0, dent_views: false, cap: 0.0, bury: false, corner_free: 0.0, lower_free: false, lower_whole: false }
    }
}

fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What the push did to one eye, in mm.
#[derive(Clone, Copy, Debug, Default)]
pub struct PushInfo {
    /// The largest push.
    pub most: f64,
    /// The deepest dent, as a negative push.
    pub least: f64,
    /// The largest push in the opening, where the eyeball shows from the front.
    pub most_open: f64,
    /// The mean push in the opening.
    pub mean_open: f64,
}

/// A float that sorts, for the heap of `fit`. The values are never NaN.
#[derive(Clone, Copy, PartialEq)]
struct Ord(f64);
impl Eq for Ord {}
impl PartialOrd for Ord {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl std::cmp::Ord for Ord {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&o.0)
    }
}

/// The lid in front of each point of the front half of a grid of `n_i` rings `ring` degrees apart and `n_j` columns, as a distance along +z in mm of the
/// 12.3 mm eyeball (negative when the lid lies behind the point), or infinity where no lid lies within `Push::behind` behind and
/// `Push::reach` in front. Each triangle, in units of the radius round the centre, is laid on the grid seen from the front.
fn ahead_on(centre: V3, radius: f64, lids: &[[V3; 3]], s: &Push, ring: f64, n_i: usize, n_j: usize) -> Vec<f64> {
    let r12 = crate::piece::EYEBALL_RADIUS;
    let at = |i: usize, j: usize| -> V3 {
        let (st, ct) = (i as f64 * ring).to_radians().sin_cos();
        let (sp, cp) = (j as f64 * 360.0 / n_j as f64).to_radians().sin_cos();
        [st * cp, st * sp, ct]
    };
    let mut ahead = vec![f64::INFINITY; n_i * n_j];
    for t in lids {
        let [a, b, c] = t.map(|p| [0, 1, 2].map(|k| (p[k] - centre[k]) / radius));
        let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if den.abs() < 1e-14 || [a, b, c].iter().all(|p| p[2] < -0.2) {
            continue;
        }
        let (x0, x1) = (a[0].min(b[0]).min(c[0]), a[0].max(b[0]).max(c[0]));
        let (y0, y1) = (a[1].min(b[1]).min(c[1]), a[1].max(b[1]).max(c[1]));
        // the rings whose places seen from the front can fall in the triangle's box, and the columns
        let near = [if x0 <= 0.0 && x1 >= 0.0 { 0.0 } else { x0.abs().min(x1.abs()) }, if y0 <= 0.0 && y1 >= 0.0 { 0.0 } else { y0.abs().min(y1.abs()) }];
        let far = [x0.abs().max(x1.abs()), y0.abs().max(y1.abs())];
        let (rho0, rho1) = (near[0].hypot(near[1]), far[0].hypot(far[1]).min(1.0));
        if rho0 > 1.0 {
            continue;
        }
        let i0 = ((rho0.asin().to_degrees() / ring).floor() as usize).saturating_sub(1);
        let i1 = ((rho1.asin().to_degrees() / ring).ceil() as usize + 1).min(n_i - 1);
        let cols: Vec<usize> = if near == [0.0, 0.0] {
            (0..n_j).collect()
        } else {
            let mut ps = [[x0, y0], [x0, y1], [x1, y0], [x1, y1]].map(|q| q[1].atan2(q[0]).to_degrees().rem_euclid(360.0));
            ps.sort_by(f64::total_cmp);
            // the arc the box covers is the circle less the widest gap between its corners' angles
            let mut best = (360.0 - ps[3] + ps[0], 3usize);
            for k in 0..3 {
                if ps[k + 1] - ps[k] > best.0 {
                    best = (ps[k + 1] - ps[k], k);
                }
            }
            let step = 360.0 / n_j as f64;
            let start = ps[(best.1 + 1) % 4] - 2.0;
            let span = 360.0 - best.0 + 4.0;
            (0..=(span / step).ceil() as usize).map(|m| (((start + m as f64 * step) / step).floor() as i64).rem_euclid(n_j as i64) as usize).collect()
        };
        for i in i0..=i1 {
            for &j in &cols {
                let k = i * n_j + j;
                let u = at(i, j);
                let w0 = ((b[1] - c[1]) * (u[0] - c[0]) + (c[0] - b[0]) * (u[1] - c[1])) / den;
                let w1 = ((c[1] - a[1]) * (u[0] - c[0]) + (a[0] - c[0]) * (u[1] - c[1])) / den;
                let w2 = 1.0 - w0 - w1;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let d = (w0 * a[2] + w1 * b[2] + w2 * c[2] - u[2]) * r12;
                if d > -s.behind && d < s.reach && d < ahead[k] {
                    ahead[k] = d;
                }
            }
        }
    }
    ahead
}

/// The lid straight out from the centre at each point of rings `i0` and on of a grid of `n_i` rings `ring` degrees apart and `n_j`
/// columns, as a distance from the sphere in mm of the 12.3 mm eyeball, or infinity where no lid lies within `Push::behind` inside and
/// `Push::reach` outside. Each triangle, in units of the radius round the centre, is laid on the grid by the directions of its corners.
#[allow(clippy::too_many_arguments)]
fn out_on(centre: V3, radius: f64, lids: &[[V3; 3]], s: &Push, ring: f64, n_i: usize, n_j: usize, i0: usize) -> Vec<f64> {
    let r12 = crate::piece::EYEBALL_RADIUS;
    let at = |i: usize, j: usize| -> V3 {
        let (st, ct) = (i as f64 * ring).to_radians().sin_cos();
        let (sp, cp) = (j as f64 * 360.0 / n_j as f64).to_radians().sin_cos();
        [st * cp, st * sp, ct]
    };
    let (lo, hi) = (1.0 - s.behind / r12, 1.0 + s.reach / r12);
    let mut out = vec![f64::INFINITY; n_i * n_j];
    for t in lids {
        let q = t.map(|p| [0, 1, 2].map(|k| (p[k] - centre[k]) / radius));
        let l = q.map(|p| (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt());
        if l.iter().all(|&x| x > hi) || l.iter().all(|&x| x < lo) {
            continue;
        }
        let th: Vec<f64> = (0..3).map(|k| (q[k][2] / l[k]).clamp(-1.0, 1.0).acos().to_degrees()).collect();
        let ph: Vec<f64> = (0..3).map(|k| q[k][1].atan2(q[k][0]).to_degrees().rem_euclid(360.0)).collect();
        let (t0, t1) = (th.iter().copied().fold(f64::INFINITY, f64::min) - 1.0, th.iter().copied().fold(f64::NEG_INFINITY, f64::max) + 1.0);
        let a0 = ((t0.max(0.0) / ring).floor() as usize).max(i0);
        let a1 = ((t1 / ring).ceil() as usize).min(n_i - 1);
        if a0 > a1 {
            continue;
        }
        let mut ps = ph.clone();
        ps.sort_by(f64::total_cmp);
        let gaps = [ps[1] - ps[0], ps[2] - ps[1], 360.0 - ps[2] + ps[0]];
        let (w, k) = gaps.iter().enumerate().fold((0.0, 0), |m, (k, g)| if *g > m.0 { (*g, k) } else { m });
        let step = 360.0 / n_j as f64;
        let cols: Vec<usize> = if w < 180.0 || t0 < 2.0 {
            (0..n_j).collect()
        } else {
            let start = ps[(k + 1) % 3] - 2.0;
            (0..=((360.0 - w + 4.0) / step).ceil() as usize).map(|m| (((start + m as f64 * step) / step).floor() as i64).rem_euclid(n_j as i64) as usize).collect()
        };
        let (e1, e2) = ([0, 1, 2].map(|a| q[1][a] - q[0][a]), [0, 1, 2].map(|a| q[2][a] - q[0][a]));
        for i in a0..=a1 {
            for &j in &cols {
                let u = at(i, j);
                // the line from the centre along u meets the triangle (Moller and Trumbore)
                let pv = [u[1] * e2[2] - u[2] * e2[1], u[2] * e2[0] - u[0] * e2[2], u[0] * e2[1] - u[1] * e2[0]];
                let det = e1[0] * pv[0] + e1[1] * pv[1] + e1[2] * pv[2];
                if det.abs() < 1e-14 {
                    continue;
                }
                let tv = [-q[0][0], -q[0][1], -q[0][2]];
                let b1 = (tv[0] * pv[0] + tv[1] * pv[1] + tv[2] * pv[2]) / det;
                if !(0.0..=1.0).contains(&b1) {
                    continue;
                }
                let qv = [tv[1] * e1[2] - tv[2] * e1[1], tv[2] * e1[0] - tv[0] * e1[2], tv[0] * e1[1] - tv[1] * e1[0]];
                let b2 = (u[0] * qv[0] + u[1] * qv[1] + u[2] * qv[2]) / det;
                if b2 < 0.0 || b1 + b2 > 1.0 {
                    continue;
                }
                let d = (e2[0] * qv[0] + e2[1] * qv[1] + e2[2] * qv[2]) / det;
                let o = &mut out[i * n_j + j];
                if d > lo && d < hi && (d - 1.0) * r12 < *o {
                    *o = (d - 1.0) * r12;
                }
            }
        }
    }
    out
}

/// One eye and what is drawn round it, in metres in the head's frame.
pub struct Eye<'a> {
    /// The plain eyeball.
    pub centre: V3,
    pub radius: f64,
    /// The triangles of everything drawn round the eye: the skin, without the faces the upper lid piece hides, and the piece.
    pub lids: &'a [[V3; 3]],
    /// For each of `lids`, whether it is outer skin: skin with no hidden vertex and no vertex on the opening's edge or its copies, as
    /// reading 138 counts it.
    pub outer: &'a [bool],
    /// The opening's edge, round the opening in order.
    pub opening: &'a [V3],
    /// The axes of the frame the views turn in, as rows: reading 138's head frame, which is turned slightly from the mesh's axes.
    pub axes: [V3; 3],
}

fn turn(q: V3, yaw: f64) -> V3 {
    let (s, c) = yaw.to_radians().sin_cos();
    [c * q[0] + s * q[2], q[1], -s * q[0] + c * q[2]]
}

/// How far each point of the front rings may move along its `way` before it shows in front of outer skin seen from one of
/// `Push::views`, outside the opening's edge grown by `Push::edge`, as reading 138 looks. In mm of the 12.3 mm eyeball. A point of the
/// plain eyeball that already shows through the skin does not move, nor do the points round it (`Push::stuck_rings`).
fn side_caps(e: &Eye, s: &Push) -> Vec<f64> {
    side_look(e, s, true).0
}

/// How many points of the plain eyeball's front rings show more than `Push::clear` in front of the outer skin outside the opening,
/// seen from one of `Push::views`, as reading 138 looks. Every `step`th ring and column is read.
pub fn shows(e: &Eye, s: &Push, step: usize) -> usize {
    side_look_step(e, s, false, step).1
}

fn side_look(e: &Eye, s: &Push, march: bool) -> (Vec<f64>, usize) {
    side_look_step(e, s, march, 1)
}

fn side_look_step(e: &Eye, s: &Push, march: bool, step: usize) -> (Vec<f64>, usize) {
    let mut shown = 0;
    // the outer corner's direction from the centre, in the grid's frame: the opening's point furthest out toward the temple
    let corner_dir: V3 = {
        let out = e.centre[0].signum();
        let p = e.opening.iter().max_by(|a, b| (out * (a[0] - e.centre[0])).total_cmp(&(out * (b[0] - e.centre[0])))).copied().unwrap_or(e.centre);
        let d = [0, 1, 2].map(|k| p[k] - e.centre[k]);
        let g = e.axes.map(|a| a[0] * d[0] + a[1] * d[1] + a[2] * d[2]);
        let l = (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt().max(1e-12);
        g.map(|x| x / l)
    };
    // the opening's lower arch on its outer half, seen from the front in the grid's frame, as (x toward the temple, y) of unit directions
    let lower_arch: Vec<[f64; 2]> = {
        let out = if corner_dir[0] < 0.0 { -1.0 } else { 1.0 };
        let g: Vec<V3> = e
            .opening
            .iter()
            .map(|p| {
                let d = [0, 1, 2].map(|k| p[k] - e.centre[k]);
                let g = e.axes.map(|a| a[0] * d[0] + a[1] * d[1] + a[2] * d[2]);
                let l = (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt().max(1e-12);
                [out * g[0] / l, g[1] / l, g[2] / l]
            })
            .collect();
        let mid_y = g.iter().map(|q| q[1]).sum::<f64>() / g.len().max(1) as f64;
        let mut low: Vec<[f64; 2]> = g.iter().filter(|q| q[1] < mid_y).map(|q| [q[0], q[1]]).collect();
        low.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mid_x = if s.lower_whole { f64::NEG_INFINITY } else { 0.5 * (low.first().map_or(0.0, |q| q[0]) + low.last().map_or(0.0, |q| q[0])) };
        low.into_iter().filter(|q| q[0] >= mid_x).collect()
    };
    let out_sign = if corner_dir[0] < 0.0 { -1.0 } else { 1.0 };
    let below_lower = |u: V3| -> bool {
        let x = out_sign * u[0];
        if lower_arch.len() < 2 || x < lower_arch[0][0] || u[2] <= 0.0 {
            return false;
        }
        let x = x.min(lower_arch[lower_arch.len() - 1][0]);
        lower_arch.windows(2).any(|w| w[0][0] <= x && x <= w[1][0] && u[1] < w[0][1] + (x - w[0][0]) / (w[1][0] - w[0][0]).max(1e-12) * (w[1][1] - w[0][1]))
    };
    // reading 138 counts a point only under the skin: the line from the eyeball's centre through it meets outer skin more than
    // `Push::clear` further out
    let near: Vec<[V3; 3]> = e
        .lids
        .iter()
        .zip(e.outer)
        .filter(|(t, o)| **o && t.iter().any(|q| (0..3).map(|k| (q[k] - e.centre[k]).powi(2)).sum::<f64>().sqrt() < 0.03))
        .map(|(t, _)| *t)
        .collect();
    let under = |u: V3| -> bool {
        let d = [0, 1, 2].map(|k| u[0] * e.axes[0][k] + u[1] * e.axes[1][k] + u[2] * e.axes[2][k]);
        let o = e.centre;
        near.iter().any(|t| {
            let (e1, e2) = ([0, 1, 2].map(|k| t[1][k] - t[0][k]), [0, 1, 2].map(|k| t[2][k] - t[0][k]));
            let p = [d[1] * e2[2] - d[2] * e2[1], d[2] * e2[0] - d[0] * e2[2], d[0] * e2[1] - d[1] * e2[0]];
            let det = e1[0] * p[0] + e1[1] * p[1] + e1[2] * p[2];
            if det.abs() < 1e-15 {
                return false;
            }
            let sv = [0, 1, 2].map(|k| o[k] - t[0][k]);
            let uu = (sv[0] * p[0] + sv[1] * p[1] + sv[2] * p[2]) / det;
            if !(0.0..=1.0).contains(&uu) {
                return false;
            }
            let q = [sv[1] * e1[2] - sv[2] * e1[1], sv[2] * e1[0] - sv[0] * e1[2], sv[0] * e1[1] - sv[1] * e1[0]];
            let vv = (d[0] * q[0] + d[1] * q[1] + d[2] * q[2]) / det;
            if vv < 0.0 || uu + vv > 1.0 {
                return false;
            }
            let k = (e2[0] * q[0] + e2[1] * q[1] + e2[2] * q[2]) / det;
            k > e.radius + s.clear / 1000.0
        })
    };
    const PX: f64 = 0.05;
    const NEAR: f64 = 22.0;
    let r = e.radius * 1000.0;
    let half = r + 12.0;
    let n = (2.0 * half / PX) as usize;
    let mm = r / crate::piece::EYEBALL_RADIUS;
    let axes = |v: V3| e.axes.map(|a| a[0] * v[0] + a[1] * v[1] + a[2] * v[2]);
    let rel = |p: V3| axes([0, 1, 2].map(|k| (p[k] - e.centre[k]) * 1000.0));
    let mut caps = vec![f64::INFINITY; PER_EYE];
    let mut stuck = vec![false; PER_EYE];
    let mut back = vec![0.0f64; PER_EYE];
    for &yaw in &s.views {
        let mut zs = vec![f64::NEG_INFINITY; n * n];
        let mut ok = vec![false; n * n];
        for (t, &outer) in e.lids.iter().zip(e.outer) {
            let [a, b, c] = t.map(|p| turn(rel(p), yaw));
            let faces = outer && (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) > 0.0 && [a, b, c].iter().all(|q| (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt() < NEAR.max(r + 6.0));
            let (x0, x1) = (a[0].min(b[0]).min(c[0]), a[0].max(b[0]).max(c[0]));
            let (y0, y1) = (a[1].min(b[1]).min(c[1]), a[1].max(b[1]).max(c[1]));
            if x1 < -half || x0 > half || y1 < -half || y0 > half {
                continue;
            }
            let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
            if den.abs() < 1e-12 {
                continue;
            }
            let i0 = ((x0 + half) / PX).floor().max(0.0) as usize;
            let i1 = (((x1 + half) / PX).ceil() as usize).min(n - 1);
            let j0 = ((y0 + half) / PX).floor().max(0.0) as usize;
            let j1 = (((y1 + half) / PX).ceil() as usize).min(n - 1);
            for j in j0..=j1 {
                let y = -half + (j as f64 + 0.5) * PX;
                for i in i0..=i1 {
                    let x = -half + (i as f64 + 0.5) * PX;
                    let w0 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
                    let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
                    let w2 = 1.0 - w0 - w1;
                    if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                        let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                        if z > zs[j * n + i] {
                            zs[j * n + i] = z;
                            ok[j * n + i] = faces;
                        }
                    }
                }
            }
        }
        let poly: Vec<[f64; 2]> = e.opening.iter().map(|p| { let q = turn(rel(*p), yaw); [q[0], q[1]] }).collect();
        let inside = |x: f64, y: f64| -> bool {
            let mut odd = false;
            for i in 0..poly.len() {
                let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                if (a[1] > y) != (b[1] > y) && x < a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                    odd = !odd;
                }
            }
            odd || (0..poly.len()).any(|i| {
                let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let t = (((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
                (x - a[0] - t * dx).hypot(y - a[1] - t * dy) < s.edge
            })
        };
        // A point is free where it lies inside the opening, or behind the outer skin seen there. The flat pieces of eyeball between
        // the points also cover pixels next to them, so each pixel holds the nearest outer skin within `s.spread` of it.
        let reach = (s.spread / PX).ceil() as usize;
        let mut low: Vec<f64> = (0..n * n).map(|k| if ok[k] { zs[k] } else { f64::INFINITY }).collect();
        for pass in 0..2 {
            let prev = low.clone();
            for j in 0..n {
                for i in 0..n {
                    let (a, b) = if pass == 0 { (i.saturating_sub(reach), (i + reach).min(n - 1)) } else { (j.saturating_sub(reach), (j + reach).min(n - 1)) };
                    let mut m = f64::INFINITY;
                    for t in a..=b {
                        m = m.min(if pass == 0 { prev[j * n + t] } else { prev[t * n + i] });
                    }
                    low[j * n + i] = m;
                }
            }
        }
        let free = |q: V3| -> bool {
            let (i, j) = (((q[0] + half) / PX).floor(), ((q[1] + half) / PX).floor());
            if i < 0.0 || j < 0.0 || i >= n as f64 || j >= n as f64 {
                return true;
            }
            q[2] <= low[j as usize * n + i as usize] - s.clear || inside(q[0], q[1])
        };
        for (k, cap) in caps.iter_mut().enumerate() {
            let (i, j) = (k / COLUMNS, k % COLUMNS);
            if !march {
                if s.corner_free > 0.0 {
                    let u = direction(i, j);
                    if u[0] * corner_dir[0] + u[1] * corner_dir[1] + u[2] * corner_dir[2] > s.corner_free.to_radians().cos() {
                        continue;
                    }
                }
                if s.lower_free && below_lower(direction(i, j)) {
                    continue;
                }
                let q = turn(axes(direction(i, j)).map(|x| x * r), yaw);
                if i % step == 0 && j % step == 0 && !free([q[0], q[1], q[2] - 2.0 * s.clear]) && under(direction(i, j)) {
                    shown += 1;
                    if std::env::var("SHOW_DUMP").is_ok() {
                        let u = direction(i, j);
                        eprintln!("shows yaw {yaw} ring {i} col {j} x {:.2} y {:.2} z {:.2}", u[0] * corner_dir[0].signum(), u[1], u[2]);
                    }
                }
                continue;
            }
            let u = direction(i, j);
            let (w, ua) = (axes(way(i, u)), axes(u));
            // a point of the plain eyeball that already shows through the skin does not move
            let mut f = 0.0;
            if !free(turn(ua.map(|x| x * r), yaw)) {
                stuck[k] = true;
                // with a dent seen from the views, it moves back until it lies behind the skin seen from this view
                if s.dent_views {
                    while f > -s.dent * mm {
                        f -= PX;
                        if free(turn([0, 1, 2].map(|a| r * ua[a] + f * w[a]), yaw)) {
                            break;
                        }
                    }
                    back[k] = back[k].min(f / mm);
                }
            } else {
                while f < s.reach * mm {
                    let g = f + PX;
                    if !free(turn([0, 1, 2].map(|a| r * ua[a] + g * w[a]), yaw)) {
                        break;
                    }
                    f = g;
                }
            }
            *cap = cap.min(f / mm);
        }
    }
    // nor do the points round it, or the flat pieces between them would carry the eyeball further through the skin
    for _ in 0..s.stuck_rings {
        let prev = stuck.clone();
        for (k, st) in stuck.iter_mut().enumerate() {
            let (i, j) = (k / COLUMNS, k % COLUMNS);
            let nb = [(i, (j + 1) % COLUMNS), (i, (j + COLUMNS - 1) % COLUMNS), (i.saturating_sub(1), j), ((i + 1).min(FRONT_RINGS - 1), j)];
            *st |= nb.iter().any(|&(a, b)| prev[a * COLUMNS + b]);
        }
    }
    for ((cap, &st), &b) in caps.iter_mut().zip(&stuck).zip(&back) {
        if st {
            *cap = b.min(0.0);
        }
    }
    (caps, shown)
}

/// The distance along unit `d` from `o` at which the ray meets the triangle, if it does.
fn ray(o: V3, d: V3, t: &[V3; 3]) -> Option<f64> {
    let (e1, e2) = ([0, 1, 2].map(|k| t[1][k] - t[0][k]), [0, 1, 2].map(|k| t[2][k] - t[0][k]));
    let p = [d[1] * e2[2] - d[2] * e2[1], d[2] * e2[0] - d[0] * e2[2], d[0] * e2[1] - d[1] * e2[0]];
    let det = e1[0] * p[0] + e1[1] * p[1] + e1[2] * p[2];
    if det.abs() < 1e-15 {
        return None;
    }
    let sv = [0, 1, 2].map(|k| o[k] - t[0][k]);
    let u = (sv[0] * p[0] + sv[1] * p[1] + sv[2] * p[2]) / det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = [sv[1] * e1[2] - sv[2] * e1[1], sv[2] * e1[0] - sv[0] * e1[2], sv[0] * e1[1] - sv[1] * e1[0]];
    let v = (d[0] * q[0] + d[1] * q[1] + d[2] * q[2]) / det;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    Some((e2[0] * q[0] + e2[1] * q[1] + e2[2] * q[2]) / det)
}

/// One eye's pushes: the eyeball pushed to meet the lids. Returns the stored values (`PER_EYE`) and what the push did.
pub fn fit(eye: &Eye, s: &Push) -> (Vec<i16>, PushInfo) {
    let (centre, radius, lids) = (eye.centre, eye.radius, eye.lids);
    let r12 = crate::piece::EYEBALL_RADIUS;
    // the push is worked out in mm of the 12.3 mm eyeball; the report gives this eyeball's mm
    let mm = radius * 1000.0 / r12;
    let (n_i, n_j) = (FRONT_RINGS, COLUMNS);
    let cell = |i: usize, j: usize| i * n_j + j;
    // The lid in front of each point, read on a grid `FINE` times finer. A point counts as under a lid when the lid lies in front of
    // it. Its room is held under the lowest lid over its own patch of eyeball, the finer points round it, because between two points
    // of the grid the eyeball is flat and a lid's edge can cut into that flat piece. A point of the opening next to a lid is held
    // the same way.
    let (fi, fj) = (FINE * (n_i - 1) + 1, FINE * n_j);
    let fring = RING_DEG / FINE as f64;
    let front = ahead_on(centre, radius, lids, s, fring, fi, fj);
    let side = out_on(centre, radius, lids, s, fring, fi, fj, (TURN[0] / fring).floor() as usize);
    // the lid along each point's way: in front of it on the front, straight out toward the outline, and the nearer of the two between
    let fine: Vec<f64> = (0..fi * fj)
        .map(|k| {
            let th = (k / fj) as f64 * fring;
            if th <= TURN[0] { front[k] } else if th >= TURN[1] { side[k] } else { front[k].min(side[k]) }
        })
        .collect();
    let mut ahead = vec![f64::INFINITY; PER_EYE];
    let mut patch = vec![f64::INFINITY; PER_EYE];
    for i in 0..n_i {
        for j in 0..n_j {
            let (ci, cj) = (FINE * i, FINE * j);
            ahead[cell(i, j)] = fine[ci * fj + cj];
            let half = (FINE / 2) as i64;
            for di in -half..=half {
                let ii = ci as i64 + di;
                if ii < 0 || ii >= fi as i64 {
                    continue;
                }
                for dj in -half..=half {
                    let jj = (cj as i64 + dj).rem_euclid(fj as i64) as usize;
                    patch[cell(i, j)] = patch[cell(i, j)].min(fine[ii as usize * fj + jj]);
                }
            }
        }
    }
    let covered: Vec<bool> = ahead.iter().map(|a| a.is_finite()).collect();
    let room: Vec<f64> = (0..PER_EYE).map(|k| if covered[k] { (patch[k] - s.clear).max(0.0) } else { 0.0 }).collect();
    // neighbours on the grid and the distance to each, in mm on the 12.3 mm eyeball
    let neighbours = |c: usize| -> [(usize, f64); 4] {
        let (i, j) = (c / n_j, c % n_j);
        let ring = (ring_deg(i).to_radians().sin() * (360.0 / n_j as f64).to_radians() * r12).max(1e-6);
        let step = RING_DEG.to_radians() * r12;
        [
            (cell(i, (j + 1) % n_j), ring),
            (cell(i, (j + n_j - 1) % n_j), ring),
            (if i + 1 < n_i { cell(i + 1, j) } else { c }, step),
            (if i > 0 { cell(i - 1, j) } else { cell(0, (j + n_j / 2) % n_j) }, step),
        ]
    };
    // the opening: the points of the front half with no lid in front that join the front pole
    let mut open = vec![false; PER_EYE];
    let mut stack: Vec<usize> = (0..n_j).map(|j| cell(0, j)).filter(|&c| !covered[c]).collect();
    for &c in &stack {
        open[c] = true;
    }
    while let Some(c) = stack.pop() {
        for (v, _) in neighbours(c) {
            if !covered[v] && !open[v] {
                open[v] = true;
                stack.push(v);
            }
        }
    }
    // the most each point may move: under a lid its room; in the opening, under any lid over its patch; and never so far that it
    // shows in front of the outer skin seen from reading 138's views
    let side = side_caps(eye, s);
    let mut lim: Vec<f64> = (0..PER_EYE)
        .map(|c| (if covered[c] { room[c] } else if patch[c].is_finite() { (patch[c] - s.clear).max(0.0) } else { f64::INFINITY }).min(side[c]))
        .collect();
    // The dent: where outer skin crosses the line from the centre inside the eyeball, the point moves back along its way until it lies
    // `clear` behind the innermost such skin. Lining and the opening's margin are not outer skin, so the eyeball keeps its size under
    // the margin and in the opening.
    // the opening's edge round the centre, as polar angle times direction (radians) in the grid's own frame, and how far outside it
    // each point lies (0 inside)
    let outside: Vec<f64> = {
        let flat = |d: V3| -> [f64; 2] {
            let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            let th = (d[2] / l).clamp(-1.0, 1.0).acos();
            let ph = d[1].atan2(d[0]);
            [th * ph.cos(), th * ph.sin()]
        };
        let poly: Vec<[f64; 2]> = eye.opening.iter().map(|p| flat([p[0] - centre[0], p[1] - centre[1], p[2] - centre[2]])).collect();
        (0..PER_EYE)
            .map(|c| {
                let q = flat(direction(c / n_j, c % n_j));
                let mut odd = false;
                let mut near = f64::INFINITY;
                for k in 0..poly.len() {
                    let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                    if (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                        odd = !odd;
                    }
                    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                    let t = (((q[0] - a[0]) * dx + (q[1] - a[1]) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
                    near = near.min((q[0] - a[0] - t * dx).hypot(q[1] - a[1] - t * dy));
                }
                if odd { 0.0 } else { near * r12 }
            })
            .collect()
    };
    if s.cap > 0.0 {
        for c in 0..PER_EYE {
            if outside[c] > 0.0 {
                lim[c] = lim[c].min(-(s.cap * outside[c]).min(s.dent));
            }
        }
    }
    // under the lids: the distance from the opening, along the sphere
    let mut from_open = vec![f64::INFINITY; PER_EYE];
    let mut heap = std::collections::BinaryHeap::new();
    for c in (0..PER_EYE).filter(|&c| open[c]) {
        from_open[c] = 0.0;
        heap.push((std::cmp::Reverse(Ord(0.0)), c));
    }
    while let Some((std::cmp::Reverse(Ord(d)), c)) = heap.pop() {
        if d > from_open[c] {
            continue;
        }
        for (v, w) in neighbours(c) {
            if covered[v] && d + w < from_open[v] {
                from_open[v] = d + w;
                heap.push((std::cmp::Reverse(Ord(d + w)), v));
            }
        }
    }
    // a point inside the opening's edge that shows from the front never moves back, so a dent never cuts into the white or the iris
    // seen from the front
    if s.dent_views {
        for c in 0..PER_EYE {
            if open[c] && outside[c] == 0.0 {
                lim[c] = lim[c].max(0.0);
            }
        }
    }
    if s.bury {
        let outer: Vec<[V3; 3]> = lids
            .iter()
            .zip(eye.outer)
            .filter(|(t, o)| **o && t.iter().any(|q| (0..3).map(|k| (q[k] - centre[k]).powi(2)).sum::<f64>().sqrt() < 1.5 * radius))
            .map(|(t, _)| *t)
            .collect();
        for (c, l) in lim.iter_mut().enumerate() {
            let u = direction(c / n_j, c % n_j);
            // the nearest outer skin along the line from the centre, past a third of the radius, as a share of the radius
            let Some(k) = outer.iter().filter_map(|t| ray(centre, u, t)).map(|k| k / radius).filter(|&k| k > 0.33).min_by(f64::total_cmp) else { continue };
            let want = k - s.clear / r12;
            if want >= 1.0 {
                continue;
            }
            // the push a along `way` that brings the point to `want` from the centre: |u + a w| = want
            let w = way(c / n_j, u);
            let uw = u[0] * w[0] + u[1] * w[1] + u[2] * w[2];
            let a = -uw - (uw * uw - 1.0 + want * want).max(0.0).sqrt();
            *l = l.min((a * r12).max(-s.dent));
        }
    }
    let rim: Vec<f64> = (0..PER_EYE).map(|c| 1.0 - smoothstep(s.rim[0], s.rim[1], ring_deg(c / n_j))).collect();
    // Under the lids the push is fixed. In the opening it starts from the mean push at the lid's margin and relaxes toward the mean
    // of its neighbours (Gauss-Seidel, over-relaxed), which gives the smoothest surface that meets the margin.
    // a point that must move back (a dent) does so fully
    let mut h: Vec<f64> = (0..PER_EYE)
        .map(|c| if lim[c] < 0.0 { lim[c] } else if covered[c] { lim[c] * (1.0 - smoothstep(s.under[0], s.under[1], from_open[c])) * rim[c] } else { 0.0 })
        .collect();
    let edge: Vec<usize> = (0..PER_EYE).filter(|&c| covered[c] && neighbours(c).iter().any(|(n, _)| open[*n])).collect();
    let start = if edge.is_empty() { 0.0 } else { edge.iter().map(|&c| h[c]).sum::<f64>() / edge.len() as f64 };
    let free: Vec<usize> = (0..PER_EYE).filter(|&c| open[c]).collect();
    for &c in &free {
        h[c] = start;
    }
    let weights: Vec<[(usize, f64); 4]> = free.iter().map(|&c| neighbours(c).map(|(n, w)| (n, 1.0 / (w * w)))).collect();
    for _ in 0..s.rounds {
        for (k, &c) in free.iter().enumerate() {
            let (mut sum, mut ws) = (0.0, 0.0);
            for &(n, w) in &weights[k] {
                sum += w * h[n];
                ws += w;
            }
            h[c] += 1.9 * (sum / ws - h[c]);
        }
    }
    for &c in &free {
        h[c] = if lim[c] < 0.0 { lim[c] } else { h[c].max(0.0).min(lim[c]) * rim[c] };
    }
    // a last light smoothing of the front half, never above the lids
    let front: Vec<usize> = (0..PER_EYE).filter(|&c| open[c] || covered[c]).collect();
    // under the skin, away from the opening's margin, the smoothing may carry a dent's move back to the points round it
    let lowest: Vec<f64> = (0..PER_EYE).map(|c| if lim[c] < 0.0 || (covered[c] && from_open[c] >= s.under[0]) { f64::NEG_INFINITY } else { 0.0 }).collect();
    for _ in 0..s.smooth {
        let prev = h.clone();
        for &c in &front {
            let (mut sum, mut ws) = (0.0, 0.0);
            for (n, w) in neighbours(c) {
                let k = 1.0 / (w * w);
                sum += k * prev[n];
                ws += k;
            }
            h[c] = (0.5 * prev[c] + 0.5 * sum / ws).min(lim[c]).max(lowest[c]);
        }
    }
    let open_h: Vec<f64> = free.iter().map(|&c| h[c]).collect();
    let info = PushInfo {
        most: h.iter().copied().fold(0.0, f64::max) * mm,
        least: h.iter().copied().fold(0.0, f64::min) * mm,
        most_open: open_h.iter().copied().fold(0.0, f64::max) * mm,
        mean_open: open_h.iter().sum::<f64>() / open_h.len().max(1) as f64 * mm,
    };
    let stored = h.iter().map(|&x| ((x / r12) / PUSH_UNIT).round().clamp(i16::MIN as f64, i16::MAX as f64) as i16).collect();
    (stored, info)
}
