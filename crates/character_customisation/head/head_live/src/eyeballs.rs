//! The eyeballs' mesh, from the ellipsoids fitted to the eye openings (`head_eyes::ellipsoid`): every `STEP`th ring of the front and
//! every `STEP`th column of `head_eyes::ball`'s grid, the back's rings all kept. Each point reads the eyeball's paint by its place seen
//! from the front round its eye's 8 eyeball-centre vertices, as viewer 2's `eyeballMesh` lays it out.

use head_eyes::ball;
use head_eyes::ellipsoid::{Ellipsoid, SECTORS};

type V3 = [f64; 3];

/// The eyeballs keep every this many rings of the front and columns of `head_eyes::ball`'s grid.
pub const STEP: usize = 4;

/// How many numbers an ellipsoid is written as (`numbers`): its centre, its three axes, its three radii and its cap's reach.
pub const NUMBERS: usize = 15 + SECTORS;

/// Both eyeballs, "L" then "R", in the head's frame.
pub struct Eyeballs {
    pub points: Vec<V3>,
    pub normals: Vec<V3>,
    /// Two texture coordinates per point.
    pub uv: Vec<f32>,
    pub triangles: Vec<u32>,
    /// How many points are the first eye's.
    pub first: usize,
}

/// The eyeballs on the ellipsoids `ellipsoids` of the head whose vertices are at `world`, each eye's paint laid round its
/// eyeball-centre vertices `centres`.
pub fn eyeballs(ellipsoids: &[Ellipsoid; 2], world: &[V3], centres: &[Vec<usize>; 2]) -> Eyeballs {
    let rings: Vec<usize> = (0..ball::FRONT_RINGS).step_by(STEP).chain(ball::FRONT_RINGS..ball::rings()).collect();
    let columns: Vec<usize> = (0..ball::COLUMNS).step_by(STEP).collect();
    let (mut points, mut normals, mut uv, mut triangles) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (e, ellipsoid) in ellipsoids.iter().enumerate() {
        let ring = &centres[e];
        let c = ring.iter().fold([0.0; 3], |s, &v| [0, 1, 2].map(|k| s[k] + world[v][k] / ring.len() as f64));
        let r = 0.0123 * (ring.iter().map(|&v| (0..3).map(|k| (world[v][k] - c[k]).powi(2)).sum::<f64>()).sum::<f64>() / ring.len() as f64).sqrt() / 0.006907;
        let first = points.len() as u32;
        for &i in &rings {
            for &j in &columns {
                let u = ball::direction(i, j);
                let p = ellipsoid.at(u);
                let (mut x, mut y) = ((p[0] - c[0]) / r, (p[1] - c[1]) / r);
                let q = x.hypot(y);
                if q > 0.999 {
                    (x, y) = (x * 0.999 / q, y * 0.999 / q);
                }
                points.push(p);
                normals.push(ellipsoid.normal(u));
                uv.extend([(x / 4.0 + 0.25 + 0.5 * e as f64) as f32, (y / 2.0 + 0.5) as f32]);
            }
        }
        let cols = columns.len() as u32;
        for a in 0..rings.len() as u32 - 1 {
            for b in 0..cols {
                let (i0, i1) = (first + a * cols + b, first + a * cols + (b + 1) % cols);
                triangles.extend([i0, i0 + cols, i1 + cols]);
                triangles.extend([i0, i1 + cols, i1]);
            }
        }
    }
    let first = points.len() / 2;
    Eyeballs { points, normals, uv, triangles, first }
}

/// The ellipsoid as `NUMBERS` numbers.
pub fn numbers(ellipsoid: &Ellipsoid) -> Vec<f64> {
    (ellipsoid.centre.iter().chain(ellipsoid.axes.iter().flatten()).chain(&ellipsoid.radii).chain(&ellipsoid.cap)).copied().collect()
}

/// The ellipsoid that `numbers` writes, when there are `NUMBERS` of them.
pub fn ellipsoid(numbers: &[f64]) -> Option<Ellipsoid> {
    (numbers.len() == NUMBERS).then_some(())?;
    let three = |at: usize| [numbers[at], numbers[at + 1], numbers[at + 2]];
    Some(Ellipsoid { centre: three(0), axes: [three(3), three(6), three(9)], radii: three(12), cap: numbers[15..].try_into().ok()? })
}
