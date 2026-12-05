//! The lid piece in the browser, with the same code as the native tool.

use crate::piece::{EyeEdge, EyePiece, LidRig, Settings, V3};
use wasm_bindgen::prelude::*;

/// Makes both eyes' lid pieces for any head of the default mesh.
#[wasm_bindgen]
pub struct LidMaker {
    triangles: Vec<[u32; 3]>,
    base: Vec<V3>,
    edges: Vec<EyeEdge>,
    rig: Option<LidRig>,
    last: Vec<EyePiece>,
    /// The slider Upper lid cover, in mm, used by every later `build`.
    lower: f64,
    /// Per eye, the opening's curve (upper and lower arches, metres) that later builds put the piece on, when set.
    curves: Vec<Option<(Vec<V3>, Vec<V3>)>>,
}

fn points(flat: &[f32]) -> Vec<V3> {
    flat.chunks_exact(3).map(|c| [c[0] as f64, c[1] as f64, c[2] as f64]).collect()
}

#[wasm_bindgen]
impl LidMaker {
    /// `triangles` holds three indices per triangle and `base` the base head's positions (metres, three numbers per vertex).
    #[wasm_bindgen(constructor)]
    pub fn new(triangles: &[u32], base: &[f32]) -> LidMaker {
        LidMaker {
            triangles: triangles.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(),
            base: points(base),
            edges: Vec::new(),
            rig: None,
            last: Vec::new(),
            lower: 0.0,
            curves: Vec::new(),
        }
    }

    /// Adds one eye from `lid_edges.json`: the edge's vertices in order, 1 for each upper one, the corners, the centre's
    /// vertices and whether the temple is toward +x.
    pub fn add_eye(&mut self, edge: &[u32], upper: &[u8], inner_corner: u32, outer_corner: u32, centre: &[u32], temple_plus_x: bool) {
        self.edges.push(EyeEdge {
            edge: edge.to_vec(),
            upper: upper.iter().map(|&u| u != 0).collect(),
            inner_corner,
            outer_corner,
            centre: centre.to_vec(),
            temple_plus_x,
        });
        self.rig = None;
    }

    /// Builds both pieces on a head (positions in metres). Angles are in degrees and lengths in mm.
    #[allow(clippy::too_many_arguments)]
    pub fn build(&mut self, head: &[f32], open: f64, lash_length: f64, lash_thickness: f64, lash_tilt: f64, match_clip: bool, pivot_back: f64) {
        if self.rig.is_none() {
            self.rig = Some(LidRig::new(&self.triangles, &self.base, &self.edges));
        }
        let s = Settings { open, lash_length, lash_thickness, lash_tilt, match_clip, pivot_back, lower: self.lower, ..Settings::default() };
        let (rig, head) = (self.rig.as_ref().unwrap(), points(head));
        self.last = rig
            .eyes
            .iter()
            .enumerate()
            .map(|(e, eye)| match self.curves.get(e).and_then(|c| c.as_ref()) {
                Some((u, l)) => crate::piece::build_eye_on_curve(eye, &rig.triangles, &head, &s, u, l),
                None => crate::piece::build_eye(eye, &rig.triangles, &head, &s),
            })
            .collect();
    }

    /// Puts eye `eye`'s piece on an opening drawn as a curve on the eyeball, for every later `build`: `upper` and `lower` are its arches
    /// from the inner tip to the outer one (metres, three numbers per point). Empty arrays take the curve away again.
    pub fn set_curve(&mut self, eye: usize, upper: &[f32], lower: &[f32]) {
        if self.curves.len() <= eye {
            self.curves.resize(eye + 1, None);
        }
        self.curves[eye] = (!upper.is_empty() && !lower.is_empty()).then(|| (points(upper), points(lower)));
    }

    /// Sets how far the open piece's edge is lowered over the eyeball in the middle of the lid, in mm (the slider Upper lid cover), for
    /// every later `build`. It is 0 until set.
    pub fn set_lower(&mut self, mm: f64) {
        self.lower = mm;
    }

    pub fn positions(&self, eye: usize) -> Vec<f32> {
        self.last[eye].positions.iter().flatten().copied().collect()
    }
    pub fn triangles(&self, eye: usize) -> Vec<u32> {
        self.last[eye].triangles.iter().flatten().copied().collect()
    }
    pub fn colour_from(&self, eye: usize) -> Vec<u32> {
        self.last[eye].colour_from.iter().flatten().copied().collect()
    }
    pub fn colour_weights(&self, eye: usize) -> Vec<f32> {
        self.last[eye].colour_weights.iter().flatten().copied().collect()
    }
    pub fn shade(&self, eye: usize) -> Vec<f32> {
        self.last[eye].shade.clone()
    }
    pub fn part(&self, eye: usize) -> Vec<u8> {
        self.last[eye].part.clone()
    }
    pub fn column(&self, eye: usize) -> Vec<u16> {
        self.last[eye].column.clone()
    }
    pub fn lash_positions(&self, eye: usize) -> Vec<f32> {
        self.last[eye].lash_positions.iter().flatten().copied().collect()
    }
    pub fn lash_triangles(&self, eye: usize) -> Vec<u32> {
        self.last[eye].lash_triangles.iter().flatten().copied().collect()
    }
    pub fn hidden_faces(&self, eye: usize) -> Vec<u32> {
        self.last[eye].hidden_faces.clone()
    }
    /// One eye's caruncle on a head (positions in metres), three numbers per vertex in metres. `width` adds to the length of its pink
    /// part along the lids' edges from the inner corner, in mm, as the slider Caruncle width gives it.
    pub fn caruncle_positions(&self, head: &[f32], eye: usize, width: f64) -> Vec<f32> {
        crate::caruncle::positions(&points(head), &self.edges[eye], width).iter().flat_map(|p| p.map(|x| x as f32)).collect()
    }
    /// The caruncle's triangles, the same for every head and both eyes.
    pub fn caruncle_triangles(&self) -> Vec<u32> {
        crate::caruncle::triangles().iter().flatten().copied().collect()
    }
    /// One eye's caruncle colour at each vertex, three numbers from 0 to 1 per vertex: a tint that multiplies the eyeball's colour
    /// under it. `width` is the same as for `caruncle_positions`.
    pub fn caruncle_colours(&self, head: &[f32], eye: usize, width: f64) -> Vec<f32> {
        crate::caruncle::colours(&points(head), &self.edges[eye], width)
    }
    /// One eye's caruncle normal at each vertex, three numbers per vertex. `width` is the same as for `caruncle_positions`.
    pub fn caruncle_normals(&self, head: &[f32], eye: usize, width: f64) -> Vec<f32> {
        crate::caruncle::normals(&points(head), &self.edges[eye], width)
    }
    /// The pivot (metres, head frame), the axis, the closing angle and other numbers, as JSON.
    pub fn info(&self, eye: usize) -> String {
        crate::piece::info_json(&self.last[eye])
    }
}

/// Fits both eyeballs to a head's opening (`ellipsoid`), for any head of the default mesh.
#[wasm_bindgen]
pub struct EyeballFitter {
    triangles: Vec<[u32; 3]>,
    seen: Vec<bool>,
    eyes: Vec<(Vec<u32>, Vec<u32>)>,
}

#[wasm_bindgen]
impl EyeballFitter {
    /// `triangles` holds three indices per triangle and `hidden` 1 for each vertex of the hidden insides (the lids' lining).
    #[wasm_bindgen(constructor)]
    pub fn new(triangles: &[u32], hidden: &[u8]) -> EyeballFitter {
        let triangles: Vec<[u32; 3]> = triangles.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
        let seen = crate::ellipsoid::seen(&triangles, hidden);
        EyeballFitter { triangles, seen, eyes: Vec::new() }
    }

    /// Adds one eye from `lid_edges.json`: its edge loop and its eyeball-centre vertices.
    pub fn add_eye(&mut self, edge: &[u32], eyeball_centre_vertices: &[u32]) {
        self.eyes.push((edge.to_vec(), eyeball_centre_vertices.to_vec()));
    }

    /// Each eye's ellipsoid on a head (positions in metres), as 15 + `ellipsoid::SECTORS` numbers per eye: the centre, the across, up
    /// and forward axes, the three radii, in metres, and the cap's reach in each sector. An eye whose opening shows no hole gives NaN.
    pub fn fit(&self, head: &[f32]) -> Vec<f64> {
        let head = points(head);
        let mut out = Vec::new();
        for (edge, ring) in &self.eyes {
            match crate::ellipsoid::fit(&head, &self.triangles, &self.seen, edge, ring, &crate::ellipsoid::Fit::default()) {
                Some((e, _)) => {
                    out.extend(e.centre);
                    e.axes.iter().for_each(|a| out.extend(a));
                    out.extend(e.radii);
                    out.extend(e.cap);
                }
                None => out.extend([f64::NAN; 15 + crate::ellipsoid::SECTORS]),
            }
        }
        out
    }
}

/// Both eyes' upper lids built from their sliders on any head of the default mesh, as the lid fit builds them (`lid::upper_on_head`).
#[wasm_bindgen]
pub struct UpperLids {
    triangles: Vec<[u32; 3]>,
    frame: crate::lid::HeadFrame,
    built: Vec<Option<crate::lid::Placed>>,
}

#[wasm_bindgen]
impl UpperLids {
    /// `triangles` holds three indices per triangle and `eyes` the base head's two eyeball centres (metres), the one at +x first.
    #[wasm_bindgen(constructor)]
    pub fn new(triangles: &[u32], eyes: &[f64]) -> UpperLids {
        UpperLids {
            triangles: triangles.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(),
            frame: crate::lid::HeadFrame::from_eyes([eyes[0], eyes[1], eyes[2]], [eyes[3], eyes[4], eyes[5]]),
            built: Vec::new(),
        }
    }

    /// Builds both lids on a head (positions in metres). `ellipsoids` holds each eye's eyeball as `EyeballFitter::fit` gives it, 15 +
    /// `ellipsoid::SECTORS` numbers per eye, and `values` the sliders in the order of `lid::UPPER_SLIDERS`, used for both eyes.
    pub fn build(&mut self, head: &[f32], ellipsoids: &[f64], values: &[f64]) {
        let head = points(head);
        let u = crate::lid::Upper::from_values(values);
        let per = 15 + crate::ellipsoid::SECTORS;
        self.built = ellipsoids
            .chunks_exact(per)
            .map(|f| {
                let v = |k: usize| [f[k], f[k + 1], f[k + 2]];
                let mut cap = [0.0; crate::ellipsoid::SECTORS];
                cap.copy_from_slice(&f[15..per]);
                let ball = crate::ellipsoid::Ellipsoid { centre: v(0), axes: [v(3), v(6), v(9)], radii: v(12), cap };
                crate::lid::upper_on_head(&head, &self.triangles, &self.frame, &ball, &u)
            })
            .collect();
    }

    /// Whether the last build made the lid of eye `eye` (no white shows otherwise).
    pub fn has(&self, eye: usize) -> bool {
        matches!(self.built.get(eye), Some(Some(_)))
    }
    pub fn positions(&self, eye: usize) -> Vec<f32> {
        self.placed(eye).positions.iter().flat_map(|p| p.map(|x| x as f32)).collect()
    }
    pub fn triangles(&self, eye: usize) -> Vec<u32> {
        self.placed(eye).triangles.iter().flatten().copied().collect()
    }
    pub fn pivot(&self, eye: usize) -> Vec<f64> {
        self.placed(eye).pivot.to_vec()
    }
    pub fn axis(&self, eye: usize) -> Vec<f64> {
        self.placed(eye).axis.to_vec()
    }
    pub fn closed_deg(&self, eye: usize) -> f64 {
        self.placed(eye).closed_turn
    }

    fn placed(&self, eye: usize) -> &crate::lid::Placed {
        static NONE: std::sync::OnceLock<crate::lid::Placed> = std::sync::OnceLock::new();
        self.built.get(eye).and_then(|b| b.as_ref()).unwrap_or_else(|| NONE.get_or_init(crate::lid::Placed::default))
    }
}

/// The upper lid's sliders as JSON: a list of `{name, hint, low, high}` in the order `UpperLids::build` takes them.
#[wasm_bindgen]
pub fn upper_sliders_json() -> String {
    let rows: Vec<String> = crate::lid::UPPER_SLIDERS
        .iter()
        .map(|(n, h, lo, hi)| format!("{{\"name\":{n:?},\"hint\":{h:?},\"low\":{lo},\"high\":{hi}}}"))
        .collect();
    format!("[{}]", rows.join(","))
}

/// The lash band (`lash`) on the head's own upper lid, and that lid closed by the lid bone (`lid_close`), for any head of the default
/// mesh. Each eye is read in its own frame round its eyeball's centre, in the head frame the readings use (mm, x toward the head's left
/// eye, y up, z forward), as the live head does.
#[wasm_bindgen]
pub struct LashMaker {
    triangles: Vec<[u32; 3]>,
    rings: [crate::lid_close::Rings; 2],
    /// The head frame: its origin, its three rows and its scale (mm per metre).
    origin: V3,
    rows: [V3; 3],
    scale: f64,
}

/// The bands of a head for the renderer. Per triangle corner, `band` holds the place (metres), the normal, the mm along the band and
/// the share from the root to the free edge. `skirt` holds the place and the share of the blend's darkness, 1 at the band's root.
#[wasm_bindgen]
#[derive(Default)]
pub struct LashMesh {
    band: Vec<f32>,
    skirt: Vec<f32>,
}

#[wasm_bindgen]
impl LashMesh {
    pub fn band(&self) -> Vec<f32> {
        self.band.clone()
    }

    pub fn skirt(&self) -> Vec<f32> {
        self.skirt.clone()
    }
}

/// One eye of a head, ready for the band: the map into the eye's frame, its rig and its edge.
struct LashEye {
    centre: V3,
    mx: f64,
    pts: Vec<V3>,
    rig: crate::lid_close::Rig,
    edge: crate::lash::Edge,
    /// The vertices that `lid_close::hood` moved, already moved in `pts`.
    hood: Vec<(usize, V3)>,
}

#[wasm_bindgen]
impl LashMaker {
    /// `triangles` holds three indices per triangle of the default mesh, and `frame` the head frame's 13 numbers: its origin, its three
    /// rows and its scale.
    #[wasm_bindgen(constructor)]
    pub fn new(triangles: &[u32], frame: &[f64]) -> LashMaker {
        LashMaker {
            triangles: triangles.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(),
            rings: crate::lid_close::Rings::both(),
            origin: [frame[0], frame[1], frame[2]],
            rows: [[frame[3], frame[4], frame[5]], [frame[6], frame[7], frame[8]], [frame[9], frame[10], frame[11]]],
            scale: frame[12],
        }
    }

    fn local(&self, p: V3) -> V3 {
        let d = [p[0] - self.origin[0], p[1] - self.origin[1], p[2] - self.origin[2]];
        self.rows.map(|r| (r[0] * d[0] + r[1] * d[1] + r[2] * d[2]) * self.scale)
    }

    fn world(&self, l: V3) -> [f32; 3] {
        [0, 1, 2].map(|k| (self.origin[k] + (0..3).map(|a| self.rows[a][k] * l[a] / self.scale).sum::<f64>()) as f32)
    }

    /// Both eyes of the head `head` (metres), whose eyeballs `balls` are per eye its centre and its three radii (metres).
    fn eyes(&self, head: &[f32], balls: &[f64]) -> Vec<LashEye> {
        let world = points(head);
        (0..2)
            .filter_map(|e| {
                let b = balls.get(6 * e..6 * e + 6)?;
                let centre = self.local([b[0], b[1], b[2]]);
                let mx = if centre[0] >= 0.0 { 1.0 } else { -1.0 };
                let radii = [b[3] * self.scale, b[4] * self.scale, b[5] * self.scale];
                let pts: Vec<V3> = world
                    .iter()
                    .map(|&p| {
                        let l = self.local(p);
                        [(l[0] - centre[0]) * mx, l[1] - centre[1], l[2] - centre[2]]
                    })
                    .collect();
                let r = &self.rings[usize::from(mx < 0.0)];
                if r.at.iter().flatten().flatten().any(|&i| i >= pts.len()) {
                    return None;
                }
                let hood = crate::lid_close::hood(r, &|i| pts[i], radii);
                let mut pts = pts;
                for &(i, q) in &hood {
                    pts[i] = q;
                }
                let rig = crate::lid_close::rig(r, &|i| pts[i], radii);
                let near = |p: &V3| p[0] * p[0] + p[1] * p[1] + p[2] * p[2] < 40.0 * 40.0;
                let skin: Vec<[V3; 3]> =
                    self.triangles.iter().map(|t| t.map(|i| pts[i as usize])).filter(|t| t.iter().all(near)).collect();
                let closed = crate::lid_close::turned(&pts, &rig, crate::lid::CLIP_TURN_DEG);
                let shut: Vec<[V3; 3]> =
                    self.triangles.iter().filter(|t| t.iter().all(|&i| near(&pts[i as usize]))).map(|t| t.map(|i| closed[i as usize])).collect();
                let edge = crate::lash::Edge::read(r, &|i| pts[i], &rig, &skin, &shut, radii);
                Some(LashEye { centre, mx, pts, rig, edge, hood })
            })
            .collect()
    }

    fn back(&self, eye: &LashEye, p: V3) -> [f32; 3] {
        self.world([p[0] * eye.mx + eye.centre[0], p[1] + eye.centre[1], p[2] + eye.centre[2]])
    }

    /// Both bands on the head, shaped by the lash sliders `values` (`lash::SLIDERS`, in order) and closed by `closed` of the lid's turn:
    /// three corners per triangle, metres.
    pub fn band(&self, head: &[f32], balls: &[f64], values: &[f64], closed: f64) -> Vec<f32> {
        let s = crate::lash::Sliders::from_values(values);
        let mut out = Vec::new();
        for eye in self.eyes(head, balls) {
            let l = crate::lash::build(&eye.edge, &s);
            let ps = l.turned(eye.rig.hinge, crate::lid::CLIP_TURN_DEG * closed);
            for t in &l.triangles {
                for &i in t {
                    out.extend(self.back(&eye, ps[i as usize]));
                }
            }
        }
        out
    }

    /// Both bands as `band` makes them, with what the renderer draws their strands and their blend into the skin from (`LashMesh`).
    pub fn band_mapped(&self, head: &[f32], balls: &[f64], values: &[f64], closed: f64) -> LashMesh {
        let s = crate::lash::Sliders::from_values(values);
        let mut out = LashMesh::default();
        for eye in self.eyes(head, balls) {
            let l = crate::lash::build(&eye.edge, &s);
            let deg = crate::lid::CLIP_TURN_DEG * closed;
            let ps = l.turned(eye.rig.hinge, deg);
            let ns = l.normals(&ps);
            for t in &l.triangles {
                // each triangle is wound so that its front faces the way its normals point, as the renderer lights a front face
                let corner = |i: u32| (self.back(&eye, ps[i as usize]), self.direction(&eye, ns[i as usize]), l.strands[i as usize]);
                let [a, b, c] = t.map(corner);
                let d = |p: [f32; 3], q: [f32; 3]| [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
                let (e, f) = (d(a.0, b.0), d(a.0, c.0));
                let face = [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]];
                let facing: f32 = (0..3).map(|k| face[k] * (a.1[k] + b.1[k] + c.1[k])).sum();
                for (p, n, st) in if facing < 0.0 { [a, c, b] } else { [a, b, c] } {
                    out.band.extend(p);
                    out.band.extend(n);
                    out.band.extend(st.map(|v| v as f32));
                }
            }
            let ks = l.skirt.turned(eye.rig.hinge, deg);
            for t in &l.skirt.triangles {
                for &i in t {
                    out.skirt.extend(self.back(&eye, ks[i as usize]));
                    out.skirt.push(l.skirt.fade[i as usize] as f32);
                }
            }
        }
        out
    }

    fn direction(&self, eye: &LashEye, d: V3) -> [f32; 3] {
        let l = [d[0] * eye.mx, d[1], d[2]];
        [0, 1, 2].map(|k| (0..3).map(|a| self.rows[a][k] * l[a]).sum::<f64>() as f32)
    }

    /// The head with both upper lids' skin closed by `closed` of the lid's turn, metres, with hooded lids brought back over the lower
    /// lids (`lid_close::hood`) open and closed.
    pub fn skin(&self, head: &[f32], balls: &[f64], closed: f64) -> Vec<f32> {
        let mut out = head.to_vec();
        for eye in self.eyes(head, balls) {
            let shut = crate::lid_close::turned(&eye.pts, &eye.rig, crate::lid::CLIP_TURN_DEG * closed);
            for &i in eye.hood.iter().map(|(i, _)| i).chain(eye.rig.weights.iter().map(|(i, _)| i)) {
                out[3 * i..3 * i + 3].copy_from_slice(&self.back(&eye, shut[i]));
            }
        }
        out
    }
}

/// The lash sliders as JSON: per slider its name, its words, its range and its value on a new head.
#[wasm_bindgen]
pub fn lash_sliders_json() -> String {
    let list: Vec<String> = crate::lash::SLIDERS
        .iter()
        .map(|(name, words, lo, hi, new)| format!("{{\"name\":{name:?},\"words\":{words:?},\"min\":{lo},\"max\":{hi},\"value\":{new}}}"))
        .collect();
    format!("[{}]", list.join(","))
}
