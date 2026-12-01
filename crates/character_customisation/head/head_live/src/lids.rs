//! The upper lid pieces (`head_eyes::lid`) of the head built from the kit: each fitted to its eye's opening on the new shape, shaped by
//! the lid sliders, and hung from KOTOR's lid bones (`eyellid` for the eye "L", `eyerlid` for "R") placed at the pieces' pivots, so the
//! body clips' turn of those bones closes them.
//!
//! The pieces are built in the head frame the readings use (`Kit::lid_frame`: the base head's eyes 63 mm apart), each eye in its own
//! frame round its eyeball's centre, and then moved into the KOTOR head model's space.

use crate::Kit;
use head_eyes::lid::{Shape, build, opening};

type V3 = [f64; 3];

/// How far from an eye's centre the skin is read for its opening, in mm of the head frame.
const NEAR: f64 = 34.0;

/// Both eyes' pieces, in the KOTOR head model's space.
pub struct Lids {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub triangles: Vec<u32>,
    /// How many of the vertices are the first eye's ("L").
    pub first: usize,
    /// Each piece's pivot, where its lid bone goes.
    pub pivots: [[f32; 3]; 2],
}

/// The head frame: mm, x across toward the head's left eye, y up, z forward.
pub(crate) struct Frame {
    origin: V3,
    rows: [V3; 3],
    scale: f64,
}

impl Frame {
    /// The frame from the kit's 13 numbers (`Kit::lid_frame`): the origin, the three axes and the scale.
    pub(crate) fn of(f: &[f64]) -> Frame {
        Frame { origin: [f[0], f[1], f[2]], rows: [[f[3], f[4], f[5]], [f[6], f[7], f[8]], [f[9], f[10], f[11]]], scale: f[12] }
    }
    pub(crate) fn local(&self, p: V3) -> V3 {
        let d = [p[0] - self.origin[0], p[1] - self.origin[1], p[2] - self.origin[2]];
        self.rows.map(|r| (r[0] * d[0] + r[1] * d[1] + r[2] * d[2]) * self.scale)
    }
    /// How many of the frame's mm one of viewer 2's units is.
    pub(crate) fn scale(&self) -> f64 {
        self.scale
    }
    pub(crate) fn world(&self, l: V3) -> V3 {
        [0, 1, 2].map(|k| self.origin[k] + (0..3).map(|a| self.rows[a][k] * l[a] / self.scale).sum::<f64>())
    }
}

impl Kit {
    /// The lid sliders' values among `values`, or None when the kit has no lids.
    pub fn lid_shape(&self, values: &[f32]) -> Option<Shape> {
        let first = self.meta.lids?;
        let v: Vec<f64> = (0..head_eyes::lid::SLIDERS.len()).map(|k| values.get(first + k).map_or(f64::NAN, |x| f64::from(*x))).collect();
        Some(Shape::from_values(&v.iter().map(|x| if x.is_nan() { 0.0 } else { *x }).collect::<Vec<_>>()))
    }

    /// A point of the KOTOR head model's space back in viewer 2's frame.
    pub(crate) fn from_kotor(&self, p: [f32; 3]) -> V3 {
        let m = &self.to_kotor;
        let a = [0, 1, 2].map(|r| [0, 1, 2].map(|c| f64::from(m[4 * r + c])));
        let b = [0, 1, 2].map(|r| f64::from(p[r]) - f64::from(m[4 * r + 3]));
        let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1]) - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
            + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
        let col = |k: usize| -> f64 {
            let mut c = a;
            for r in 0..3 {
                c[r][k] = b[r];
            }
            c[0][0] * (c[1][1] * c[2][2] - c[1][2] * c[2][1]) - c[0][1] * (c[1][0] * c[2][2] - c[1][2] * c[2][0])
                + c[0][2] * (c[1][0] * c[2][1] - c[1][1] * c[2][0])
        };
        [col(0) / det, col(1) / det, col(2) / det]
    }

    /// Both eyes' pieces on the head whose vertices are `world` (viewer 2's frame) and whose eyeballs are `eyes` (the KOTOR head model's
    /// space, as `Built::eyes`), shaped by the lid sliders among `values`. None when the kit has no lids or an eye shows no white.
    pub fn lids(&self, world: &[V3], eyes: &[[f32; 3]], values: &[f32]) -> Option<Lids> {
        let shape = self.lid_shape(values)?;
        if self.lid_frame.len() != 13 || self.eyeball_centres.len() != 6 {
            return None;
        }
        let frame = Frame::of(&self.lid_frame);
        let local: Vec<V3> = world.iter().map(|&p| frame.local(p)).collect();
        let mut out = Lids { positions: Vec::new(), normals: Vec::new(), triangles: Vec::new(), first: 0, pivots: [[0.0; 3]; 2] };
        for e in 0..2 {
            // the eyeball's centre moves and scales with the eye's centre vertices, as the eyeballs do
            let ((was, r0), (now, r1)) = (self.own_eyes[e], self.eye(world, e));
            let s = (r1 / r0.max(1e-9)) as f32;
            let own = [0, 1, 2].map(|k| self.eyeball_centres[3 * e + k]);
            let centre = frame.local(self.from_kotor([0, 1, 2].map(|k| now[k] + (own[k] - was[k]) * s)));
            let mx = if centre[0] >= 0.0 { 1.0 } else { -1.0 };
            let to = |p: V3| [(p[0] - centre[0]) * mx, p[1] - centre[1], p[2] - centre[2]];
            let back = |q: V3| self.point(frame.world([q[0] * mx + centre[0], q[1] + centre[1], q[2] + centre[2]]));
            let near = |p: &V3| (0..3).map(|k| (p[k] - centre[k]).powi(2)).sum::<f64>() < NEAR * NEAR;
            let skin: Vec<[V3; 3]> = (self.head_triangles.as_chunks::<3>().0.iter())
                .map(|t| t.map(|i| local[i as usize]))
                .filter(|t| t.iter().all(near))
                .map(|t| t.map(to))
                .collect();
            let range = if e == 0 { 0..self.first_eye } else { self.first_eye..eyes.len() };
            let ball_points: Vec<V3> = eyes[range.clone()].iter().map(|&p| to(frame.local(self.from_kotor(p)))).collect();
            let ball: Vec<[V3; 3]> = (self.eye_triangles.as_chunks::<3>().0.iter())
                .filter(|t| range.contains(&(t[0] as usize)))
                .map(|t| t.map(|i| ball_points[i as usize - range.start]))
                .collect();
            let op = opening(&skin, &ball)?;
            let lid = build(&op, &shape);
            let base = out.positions.len() as u32;
            out.positions.extend(lid.positions.iter().map(|&q| back(q)));
            // the mirrored eye's triangles turn the other way round
            out.triangles.extend(lid.triangles.iter().flat_map(|t| if mx > 0.0 { [t[0], t[1], t[2]] } else { [t[0], t[2], t[1]] }.map(|i| base + i)));
            out.pivots[e] = back(lid.pivot);
            if e == 0 {
                out.first = out.positions.len();
            }
        }
        // the normals: the sum of the faces round each vertex
        let mut sum = vec![[0.0f32; 3]; out.positions.len()];
        for t in out.triangles.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| out.positions[i as usize]);
            let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            for &i in t {
                for k in 0..3 {
                    sum[i as usize][k] += n[k];
                }
            }
        }
        out.normals = sum
            .iter()
            .map(|s| {
                let l = (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt().max(1e-12);
                s.map(|x| x / l)
            })
            .collect();
        Some(out)
    }
}
