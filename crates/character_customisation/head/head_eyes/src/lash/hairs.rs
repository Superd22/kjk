//! The lash drawn as single hairs, a prototype beside the band (`lash::build`): a row of hairs along the upper lid's edge and a
//! sparser row along the lower lid's, each hair a thin ribbon crossed with a second one so that it shows from the front and from the
//! side.
//!
//! In the eye's frame (`lid`): mm, x toward the temple, y up and z forward.
//!
//! 1. The roots are spread evenly along each lid's edge from `Row::start`, each moved by up to half a gap at random.
//! 2. Each hair leaves the lid forward, turned up (upper row) or down (lower row) by `Row::lift`, and fanned toward the nose at the
//!    inner end and toward the temple at the outer end by up to `Row::splay`. It bends evenly away from the eye by `Row::curl` from
//!    root to tip.
//! 3. The hairs are shortest at the inner corner and longest two thirds of the way out. Each one's length, lift and fan vary at random.
//! 4. Neighbouring hairs gather in clumps of `CLUMP` hairs: each hair's far part is pulled toward its clump's mean by `Look::clump`.
//! 5. An upper hair hangs from the lid bone with its root's weight, so it turns with the lid. As the lid closes, it shortens toward its
//!    root by `SHUT_SHORTEN` of its length. A lower hair does not move.
//! 6. The skirt is the band's, built with the band's sliders on a new head.

use super::{Edge, Lash, Sliders, add, build, cross, dot, scale, sub, unit};
use crate::lid::V3;

/// One row of hairs.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    /// How many hairs the row has.
    pub count: usize,
    /// The longest hair's length, in mm.
    pub length: f64,
    /// How far the hairs turn away from the eye as they leave the lid, in degrees from straight forward.
    pub lift: f64,
    /// How far each hair bends away from the eye between its root and its tip, in degrees.
    pub curl: f64,
    /// How far the end hairs fan out toward the nose and the temple, in degrees.
    pub splay: f64,
    /// Where the row begins, as a share of the lid's edge from the inner corner.
    pub start: f64,
}

/// The whole lash.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub upper: Row,
    pub lower: Row,
    /// A hair's width at its root, in mm. It thins to a fifth of that at its tip.
    pub width: f64,
    /// How far each hair's tip is pulled toward its clump's, from 0 to 1.
    pub clump: f64,
}

pub const WOMAN: Look = Look {
    upper: Row { count: 120, length: 9.0, lift: 25.0, curl: 45.0, splay: 35.0, start: 0.06 },
    lower: Row { count: 45, length: 4.0, lift: 30.0, curl: 15.0, splay: 30.0, start: 0.12 },
    width: 0.16,
    clump: 0.35,
};

pub const MAN: Look = Look {
    upper: Row { count: 95, length: 7.5, lift: 30.0, curl: 30.0, splay: 30.0, start: 0.08 },
    lower: Row { count: 35, length: 3.0, lift: 30.0, curl: 10.0, splay: 25.0, start: 0.15 },
    width: 0.15,
    clump: 0.15,
};

/// The points along each hair, root and tip included.
const POINTS: usize = 7;
/// How many neighbouring hairs gather in a clump.
const CLUMP: usize = 4;
/// How far in front of the lid's edge a root sits, in mm.
const ROOT_LIFT: f64 = 0.05;
/// The share of its length an upper hair loses toward its root when the lid is fully closed.
const SHUT_SHORTEN: f64 = 0.35;

/// A number from 0 to 1 that looks random and is the same for the same `i` and `salt`.
fn hash(i: usize, salt: u64) -> f64 {
    let mut x = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 29;
    (x >> 11) as f64 / (1u64 << 53) as f64
}

/// How long a hair is at `t`, its place along the row from the inner corner (0) to the outer one (1), as a share of the longest.
fn length_at(t: f64) -> f64 {
    let rise = (t / 0.65).clamp(0.0, 1.0);
    let fall = ((t - 0.85) / 0.15).clamp(0.0, 1.0);
    (0.45 + 0.55 * rise * rise * (3.0 - 2.0 * rise)) * (1.0 - 0.25 * fall)
}

/// The hairs of one row. `line` gives a place and a weight at a share of the row's lid edge, and `away` is the way out of the eye
/// across the face (up for the upper row, down for the lower one).
fn row(row: &Row, line: &dyn Fn(f64) -> (V3, f64), away: f64, salt: u64) -> Vec<(Vec<V3>, f64, V3)> {
    let mut hairs: Vec<(Vec<V3>, f64, V3)> = Vec::new();
    for i in 0..row.count {
        let t = row.start + (1.0 - row.start) * ((i as f64 + 0.5 + (hash(i, salt) - 0.5)) / row.count as f64).clamp(0.0, 1.0);
        let (root, w) = line(t);
        let (a, _) = line((t + 0.01).min(1.0));
        let (b, _) = line((t - 0.01).max(0.0));
        let along = unit([a[0] - b[0], a[1] - b[1], 0.0]).unwrap_or([1.0, 0.0, 0.0]);
        let out = [-along[1] * away, along[0] * away, 0.0];
        let lift = (row.lift + 10.0 * (hash(i, salt + 1) - 0.5)).to_radians();
        let fan = (row.splay * (2.0 * t - 1.0) + 8.0 * (hash(i, salt + 2) - 0.5)).to_radians();
        let d = unit(add(add(scale([0.0, 0.0, 1.0], lift.cos()), scale(out, lift.sin())), scale(along, fan.tan()))).unwrap_or([0.0, 0.0, 1.0]);
        // bending away from the eye: in the plane of the hair and the way out of the eye
        let n = unit(sub(out, scale(d, dot(out, d)))).unwrap_or(out);
        let length = row.length * length_at(t) * (0.85 + 0.3 * hash(i, salt + 3));
        let curl = row.curl.to_radians();
        let step = length / (POINTS - 1) as f64;
        let mut p = add(root, [0.0, 0.0, ROOT_LIFT]);
        let mut pts = vec![p];
        for j in 1..POINTS {
            let s = (j as f64 - 0.5) / (POINTS - 1) as f64;
            let dir = add(scale(d, (curl * s).cos()), scale(n, (curl * s).sin()));
            p = add(p, scale(dir, step));
            pts.push(p);
        }
        hairs.push((pts, w, along));
    }
    hairs
}

/// Each hair's points pulled toward its clump's mean, more toward the tip.
fn clumped(hairs: &mut [(Vec<V3>, f64, V3)], amount: f64) {
    let tips: Vec<V3> = hairs.iter().map(|h| *h.0.last().unwrap()).collect();
    for start in (0..hairs.len()).step_by(CLUMP) {
        let group = start..(start + CLUMP).min(hairs.len());
        let mean = scale(tips[group.clone()].iter().fold([0.0; 3], |m, p| add(m, *p)), 1.0 / group.len() as f64);
        for k in group {
            let pull = sub(mean, tips[k]);
            for (j, q) in hairs[k].0.iter_mut().enumerate() {
                let s = j as f64 / (POINTS - 1) as f64;
                *q = add(*q, scale(pull, amount * s * s));
            }
        }
    }
}

/// One eye's lash as single hairs.
pub fn build_hairs(edge: &Edge, look: &Look) -> Lash {
    let last = (edge.points.len() - 1) as f64;
    let upper_line = |t: f64| edge.at(t * last);
    let lower = &edge.lower;
    let lower_line = |t: f64| {
        let f = t * (lower.len() - 1) as f64;
        let i = (f.floor() as usize).min(lower.len() - 2);
        let u = f - i as f64;
        let p = add(scale(lower[i], 1.0 - u), scale(lower[i + 1], u));
        let z = edge.skin_depth(p[0], p[1]).map_or(p[2], |z| z.max(p[2]));
        ([p[0], p[1], z], 0.0)
    };
    let mut upper = row(&look.upper, &upper_line, 1.0, 11);
    clumped(&mut upper, look.clump);
    let mut lower_hairs = if lower.len() >= 2 { row(&look.lower, &lower_line, -1.0, 23) } else { Vec::new() };
    clumped(&mut lower_hairs, 0.5 * look.clump);

    let mut out = Lash { hairs: true, skirt: build(edge, &Sliders::default()).skirt, ..Lash::default() };
    for (hairs, shuts) in [(&upper, true), (&lower_hairs, false)] {
        for (pts, w, along) in hairs {
            let root = pts[0];
            let base = out.positions.len() as u32;
            for (j, &p) in pts.iter().enumerate() {
                let s = j as f64 / (POINTS - 1) as f64;
                let dir = unit(sub(pts[(j + 1).min(POINTS - 1)], pts[j.saturating_sub(1)])).unwrap_or([0.0, 0.0, 1.0]);
                let across = unit(cross(dir, *along)).unwrap_or([0.0, 1.0, 0.0]);
                let half = 0.5 * look.width * (1.0 - 0.8 * s);
                let normal = unit(add([0.0, 0.0, 1.0], scale(across, 0.3))).unwrap_or([0.0, 0.0, 1.0]);
                let shut = if shuts { scale(sub(root, p), SHUT_SHORTEN) } else { [0.0; 3] };
                // two ribbons across each other: one flat along the lid, one square to it
                for (side, u) in [(*along, 0.0), (*along, 1.0), (across, 0.0), (across, 1.0)] {
                    out.positions.push(add(p, scale(side, if u == 0.0 { -half } else { half })));
                    out.roots.push(root);
                    out.on_lower.push(!shuts);
                    out.weights.push(*w);
                    out.shut.push(shut);
                    out.strands.push([u, s]);
                    out.hair_normals.push(normal);
                }
            }
            for j in 1..POINTS as u32 {
                let (a, b) = (base + 4 * (j - 1), base + 4 * j);
                for k in [0, 2] {
                    out.triangles.push([a + k, b + k, a + k + 1]);
                    out.triangles.push([a + k + 1, b + k, b + k + 1]);
                }
            }
        }
    }
    out
}
