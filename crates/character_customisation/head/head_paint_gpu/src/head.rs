//! The processor's preparation of one head: the per-vertex fields the paint pass interpolates, and the head's fine detail (its wrinkle
//! lines and pore landmarks), which the layers turn into their own buffers.

use head_paint::live::Layout;
use head_paint::paint::HeadDetail;
use head_paint::pores::PoreLandmarks;
use head_paint::light_shade::{self, ShadeLandmarks};
use head_paint::shading::ShapeMaps;
use head_paint::sheen::{SheenLandmarks, sheen_weights};

/// How many 32-bit floats the vertex buffer holds per layout vertex: the layout point (2), the sky light, the bump in millimetres, the
/// three sheen weights, the point of the head in millimetres (3), the form at its two scales in millimetres (2), and KOTOR's painted
/// structure (3), the painted light and shade in L* for light skin and for dark skin (`head_paint::light_shade`, 0 on a mesh without
/// the landmarks), and the shift of where the painted face pictures are read (2, in layout units, `Follow`).
pub const VERTEX_FLOATS: usize = 19;

/// How the painted face pictures follow the shape: the head they were painted on, and how far each of its points' paint moves, both per
/// mesh vertex in metres. A vertex reads the pictures at the layout point whose paint belongs where the vertex now is, so a painted
/// feature such as the fold under an eye moves by its push and not by however far the slider moved that part of the skin.
pub struct Follow {
    pub reference: Vec<[f64; 3]>,
    pub push: Vec<[f64; 3]>,
}

/// The shift of each layout vertex's reading of the painted face pictures, in layout units: the vertex's move from `follow`'s reference
/// less the paint's push there, turned into the layout by the reference's own triangles round the vertex.
fn follow_shifts(layout: &Layout, positions: &[[f64; 3]], follow: &Follow) -> Vec<[f64; 2]> {
    let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let mut sum = vec![[0.0; 2]; layout.uv.len()];
    let mut count = vec![0.0; layout.uv.len()];
    for t in &layout.triangles {
        let [i, j, k] = t.map(|c| c as usize);
        let [p0, p1, p2] = [i, j, k].map(|c| follow.reference[layout.layout_to_mesh[c]]);
        let (e1, e2) = (sub(p1, p0), sub(p2, p0));
        let (g11, g12, g22) = (dot(e1, e1), dot(e1, e2), dot(e2, e2));
        let det = g11 * g22 - g12 * g12;
        if det.abs() < 1e-20 {
            continue;
        }
        let (u0, u1, u2) = (layout.uv[i], layout.uv[j], layout.uv[k]);
        let (f1, f2) = ([u1[0] - u0[0], u1[1] - u0[1]], [u2[0] - u0[0], u2[1] - u0[1]]);
        for c in [i, j, k] {
            let m = layout.layout_to_mesh[c];
            let w = sub(sub(positions[m], follow.reference[m]), follow.push[m]);
            let (b1, b2) = (dot(e1, w), dot(e2, w));
            let (a1, a2) = ((g22 * b1 - g12 * b2) / det, (g11 * b2 - g12 * b1) / det);
            sum[c][0] += a1 * f1[0] + a2 * f2[0];
            sum[c][1] += a1 * f1[1] + a2 * f2[1];
            count[c] += 1.0;
        }
    }
    sum.iter().zip(&count).map(|(s, &n)| if n > 0.0 { [s[0] / n, s[1] / n] } else { [0.0; 2] }).collect()
}

/// KOTOR's painted structure at each vertex of our mesh: the median, over the 14 player heads and Bastila, of how much the bake's L*, a*
/// and b* differ from that head's typical skin colour. The eyes, the brows, the lips, the nostrils and the hair are left out and fade to
/// zero. It is a test of whether this structure is what our paint lacks (written by the `form_colour` study, 2026-11-25).
const KOTOR_STRUCTURE: &[u8] = include_bytes!("kotor_structure.f32");

fn kotor_structure(m: usize) -> [f64; 3] {
    let at = |k: usize| KOTOR_STRUCTURE.get(4 * (3 * m + k)..4 * (3 * m + k) + 4).map_or(0.0, |b| f64::from(f32::from_le_bytes([b[0], b[1], b[2], b[3]])));
    [at(0), at(1), at(2)]
}

/// One head, ready to paint.
pub struct PreparedHead {
    /// The head's mesh positions in metres.
    pub positions: Vec<[f64; 3]>,
    /// The head's wrinkle lines, pore landmarks and fold anchors, as `HeadDetail::new` builds them. `None` on a mesh without
    /// the landmarks, where the fine detail layers paint nothing.
    pub detail: Option<HeadDetail>,
    /// `VERTEX_FLOATS` numbers per layout vertex. The point of the head is stored relative to `origin_mm`.
    pub vertices: Vec<f32>,
    /// The middle of the head's bounding box in millimetres, rounded to a whole millimetre. A head's points lie up to 700 mm from the
    /// mesh's origin, and the GPU interpolates them in 32-bit floats, so they are interpolated relative to this point and it is added
    /// back per pixel. That makes the interpolation error about 7 times smaller.
    pub origin_mm: [f64; 3],
    /// Which vertices the eye paint reads the lids' edges from. The painter sets it (`GpuPainter::set_eye_edge`).
    pub eye_edge: head_paint::eyes::LidEdge,
}

impl PreparedHead {
    /// Computes the per-vertex fields (the sky light, the bump, the sheen's region weights and the position), before the GPU interpolates them
    /// to pixels.
    pub fn new(layout: &Layout, positions: Vec<[f64; 3]>, follow: Option<&Follow>) -> Self {
        let maps = ShapeMaps::compute(&positions, &layout.mesh_triangles);
        let sheen = sheen_weights(&positions, &SheenLandmarks::OUR_HEAD);
        let mut low = [f64::MAX; 3];
        let mut high = [f64::MIN; 3];
        for p in &positions {
            for a in 0..3 {
                low[a] = low[a].min(1000.0 * p[a]);
                high[a] = high[a].max(1000.0 * p[a]);
            }
        }
        let origin_mm = [0, 1, 2].map(|a| (0.5 * (low[a] + high[a])).round());
        let detail = HeadDetail::new(&layout.uv, &layout.triangles, &layout.layout_to_mesh, &positions);
        let [shade, shade_dark] = detail
            .as_ref()
            .and_then(ShadeLandmarks::of)
            .map_or_else(|| [vec![0.0; positions.len()], vec![0.0; positions.len()]], |lm| light_shade::patterns(&positions, &layout.mesh_triangles, &maps, &lm));
        let shifts = follow.map_or_else(|| vec![[0.0; 2]; layout.uv.len()], |f| follow_shifts(layout, &positions, f));
        let mut vertices = Vec::with_capacity(VERTEX_FLOATS * layout.uv.len());
        for ((uv, &m), shift) in layout.uv.iter().zip(&layout.layout_to_mesh).zip(&shifts) {
            let p = positions[m];
            let fields = [uv[0], uv[1], maps.sky[m], maps.bump_mm[m], sheen[m][0], sheen[m][1], sheen[m][2], 1000.0 * p[0] - origin_mm[0], 1000.0 * p[1] - origin_mm[1], 1000.0 * p[2] - origin_mm[2], maps.form_mm[m][0], maps.form_mm[m][1], kotor_structure(m)[0], kotor_structure(m)[1], kotor_structure(m)[2], shade[m], shade_dark[m], shift[0], shift[1]];
            vertices.extend(fields.map(|v| v as f32));
        }
        PreparedHead { positions, detail, vertices, origin_mm, eye_edge: Default::default() }
    }

    /// The words of the shared `Marks` uniform of `common.wgsl`: the pore landmarks, or zeros with `present` at 0 on a mesh without them.
    pub fn marks_words(&self) -> Vec<u32> {
        marks_words(self.detail.as_ref().map(|d| &d.landmarks))
    }
}

/// The words of the `Marks` uniform for some landmarks.
pub fn marks_words(marks: Option<&PoreLandmarks>) -> Vec<u32> {
    let Some(m) = marks else { return vec![0; 44] };
    let points = [m.nose[0], m.nose[1], m.forehead, m.chin, m.mouth[0], m.mouth[1], m.eyes[0][0], m.eyes[0][1], m.eyes[1][0], m.eyes[1][1]];
    let mut words = Vec::with_capacity(44);
    for p in points {
        words.extend([p[0], p[1], p[2], 0.0].map(|v| (v as f32).to_bits()));
    }
    words.extend([1, 0, 0, 0]);
    words
}
