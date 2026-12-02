//! The lash bands (`head_eyes::lash`) of the head built from the kit: one per eye, grown from the front edge of the skin's own upper
//! lid (`skin_lids`) and shaped by the lash sliders, as viewer 2 builds them. Each hangs from its eye's lid bone as the lid's edge does,
//! and as the lid closes it gets shorter toward its root: `Band::shut` holds each vertex's move at full close, which kjk adds in share
//! of the lid bone's turn (`Band::at`).
//!
//! The bands are built in each eye's own frame (`skin_lids::EyeFrame`) and moved into the KOTOR head model's space.

use crate::Kit;
use crate::lids::Frame;
use head_eyes::lash::{Edge, Sliders, build};
use head_eyes::lid::CLIP_TURN_DEG;
use head_eyes::lid_close::{MARGIN, Rings, hooded, rig, turned};

type V3 = [f64; 3];

/// How far from an eye's centre the skin is read for its band, in mm of the head frame, as viewer 2 reads it.
const NEAR: f64 = 40.0;

/// Both eyes' bands, in the KOTOR head model's space.
#[derive(Debug, Clone, Default)]
pub struct Band {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// Each vertex's place on the strands: its share of the band's length from its inner end, and 0 at the root to 1 at the free edge.
    pub uv: Vec<[f32; 2]>,
    pub triangles: Vec<u32>,
    /// Each vertex's weight on its eye's lid bone.
    pub lid_weights: Vec<f32>,
    /// Each vertex's move toward its section's root when the lid is fully closed.
    pub shut: Vec<[f32; 3]>,
    /// Each vertex's nearest vertex of the head on the upper lid's edge, whose other bones it takes.
    pub skin_at: Vec<usize>,
    /// How many of the vertices are the first eye's ("L"), whose bone is `eyellid`.
    pub first: usize,
}

impl Band {
    /// The vertices with the first eye's lid closed by `shares[0]` of its turn and the other's by `shares[1]`, before the bones turn
    /// them.
    pub fn at(&self, shares: [f32; 2]) -> Vec<[f32; 3]> {
        (self.positions.iter().zip(&self.shut).enumerate())
            .map(|(i, (p, m))| {
                let f = shares[usize::from(i >= self.first)].clamp(0.0, 1.0);
                [0, 1, 2].map(|k| p[k] + m[k] * f)
            })
            .collect()
    }
}

impl Kit {
    /// The lash sliders' values among `values`, or None when the kit has no lash.
    pub fn lash_sliders(&self, values: &[f32]) -> Option<Sliders> {
        let first = self.meta.lash?;
        let v: Vec<f64> = (0..head_eyes::lash::COUNT).map(|k| values.get(first + k).map_or(f64::NAN, |x| f64::from(*x))).collect();
        Some(Sliders::from_values(&v))
    }

    /// Both eyes' bands on the head whose vertices are `world` (viewer 2's frame), shaped by the lash sliders among `values`. None when
    /// the kit has no lash or no eyeballs, or when the lash is too thin to build.
    pub fn band(&self, world: &[V3], values: &[f32]) -> Option<Band> {
        let sliders = self.lash_sliders(values)?;
        if self.lid_frame.len() != 13 || self.eyeball_centres.len() != 6 || self.eyeball_radii.len() != 6 {
            return None;
        }
        let frame = Frame::of(&self.lid_frame);
        let rings = Rings::both();
        let mut out = Band::default();
        for e in 0..2 {
            let eye = self.eye_frame(world, &frame, e);
            let r = &rings[usize::from(eye.mx < 0.0)];
            if r.at.iter().flatten().flatten().any(|&i| i >= world.len()) {
                return None;
            }
            let pts = hooded(r, &world.iter().map(|&p| eye.to(&frame, p)).collect::<Vec<_>>(), eye.radii);
            let lid = rig(r, &|i| pts[i], eye.radii);
            let shut = turned(&pts, &lid, CLIP_TURN_DEG);
            let near = |p: &V3| p[0] * p[0] + p[1] * p[1] + p[2] * p[2] < NEAR * NEAR;
            let tris = self.head_triangles.as_chunks::<3>().0;
            let open_skin: Vec<[V3; 3]> = tris.iter().map(|t| t.map(|i| pts[i as usize])).filter(|t| t.iter().all(near)).collect();
            let shut_skin: Vec<[V3; 3]> =
                tris.iter().filter(|t| t.iter().all(|&i| near(&pts[i as usize]))).map(|t| t.map(|i| shut[i as usize])).collect();
            let edge = Edge::read(r, &|i| pts[i], &lid, &open_skin, &shut_skin, eye.radii);
            let band = build(&edge, &sliders);
            if band.positions.is_empty() {
                continue;
            }
            let back = |q: V3| self.point(eye.back(&frame, q));
            let towards = |q: V3, d: V3| {
                let (a, b) = (back(q), back([q[0] + d[0], q[1] + d[1], q[2] + d[2]]));
                [0, 1, 2].map(|k| b[k] - a[k])
            };
            let edge_vertices: Vec<usize> = (0..r.upper.len()).filter(|&s| r.upper[s]).map(|s| r.at[MARGIN][s][0]).collect();
            let base = out.positions.len() as u32;
            let length = band.along.last().copied().unwrap_or(0.0).max(1e-9);
            let normals = band.normals(&band.positions);
            for (k, q) in band.positions.iter().enumerate() {
                out.positions.push(back(*q));
                out.shut.push(towards(*q, band.shut[k]));
                let n = towards(*q, normals[k]);
                let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-12);
                out.normals.push(n.map(|x| x / l));
                out.lid_weights.push(band.weights[k] as f32);
                out.uv.push([(band.strands[k][0] / length) as f32, band.strands[k][1] as f32]);
                let gap = |v: usize| (pts[v][0] - q[0]).powi(2) + (pts[v][1] - q[1]).powi(2);
                out.skin_at.push(edge_vertices.iter().copied().min_by(|&a, &b| gap(a).total_cmp(&gap(b))).unwrap_or(0));
            }
            // the mirrored eye's triangles turn the other way round
            out.triangles.extend(band.triangles.iter().flat_map(|t| if eye.mx > 0.0 { *t } else { [t[0], t[2], t[1]] }.map(|i| base + i)));
            if e == 0 {
                out.first = out.positions.len();
            }
        }
        (!out.positions.is_empty()).then_some(out)
    }
}
