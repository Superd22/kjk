//! The painted light and shade of the paint from scratch (2026-11-30): the stylized light and shade that KOTOR's artists painted into the
//! player heads' textures, computed from our head's own shape so that it works on any head the sliders make.
//!
//! KOTOR's player heads are lighter on the ridge of the nose, the cheekbones, the brow ridge and the chin. They are darker under the brows
//! and in the eye sockets, along the jaw line and under the jaw, at the sides of the nose and at the corners of the mouth. The pattern here
//! is a sum of terms, one per part. Some come from the shape alone: the light of a sky that the head's own surface blocks (`ShapeMaps::sky`),
//! how far a point stands out of the surface around it, and how far the skin faces down. The others are soft places set from the head's
//! landmarks, so the shape sliders carry them along. Each term's gain is a change of L* and was measured on the 14 KOTOR player heads'
//! textures carried into our layout (the tool `shade_measure` of `head_live`), not chosen by eye.

use crate::folds::FaceFrame;
use crate::paint::HeadDetail;
use crate::shading::{SKY_REFERENCE, ShapeMaps};

/// The landmarks the pattern is placed from, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadeLandmarks {
    pub frame: FaceFrame,
    pub eye_inner: [[f64; 3]; 2],
    pub eye_outer: [[f64; 3]; 2],
    pub lower_lid: [[f64; 3]; 2],
    pub nose_root: [f64; 3],
    pub nose_tip: [f64; 3],
    pub nose_wing: [[f64; 3]; 2],
    pub mouth_corner: [[f64; 3]; 2],
    pub chin: [f64; 3],
    /// The inner end, the highest point and the outer end of each brow.
    pub brows: [[[f64; 3]; 3]; 2],
}

impl ShadeLandmarks {
    /// The landmarks of a head, or `None` on a mesh that does not hold them.
    pub fn of(detail: &HeadDetail) -> Option<Self> {
        let l = detail.folds.as_ref()?.landmarks;
        let brows = detail.brows.as_ref()?;
        Some(ShadeLandmarks {
            frame: l.frame,
            eye_inner: l.eye_inner,
            eye_outer: l.eye_outer,
            lower_lid: l.lower_lid,
            nose_root: detail.landmarks.nose[0],
            nose_tip: detail.landmarks.nose[1],
            nose_wing: l.nose_wing,
            mouth_corner: l.mouth_corner,
            chin: l.chin_middle,
            brows: brows.anchors,
        })
    }
}

/// How many terms the pattern has.
pub const TERMS: usize = 16;

/// The terms' names, in the order of `terms`.
pub const NAMES: [&str; TERMS] = [
    "sky light",
    "high points (20 mm)",
    "hollows (20 mm)",
    "small form (7 mm)",
    "skin facing down",
    "nose ridge",
    "cheekbones",
    "brow ridge",
    "chin",
    "under the brows",
    "under the eyes",
    "jaw line and under the jaw",
    "sides of the nose",
    "mouth corners",
    "facing the front",
    "forehead",
];

/// Where the landmark terms sit and how far they reach, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Places {
    /// The cheekbone's middle: below the lower lid and out from it.
    pub cheekbone_down: f64,
    pub cheekbone_out: f64,
    pub cheekbone_reach: f64,
    /// The brow ridge: the line of the brow moved up, and its reach.
    pub brow_ridge_up: f64,
    pub brow_ridge_reach: f64,
    /// The shade under the brows: the line between the eye's corners moved up, and its reach.
    pub under_brow_up: f64,
    pub under_brow_reach: f64,
    /// The shade under the eyes: the line between the eye's corners moved down, and its reach.
    pub under_eye_down: f64,
    pub under_eye_reach: f64,
    pub chin_reach: f64,
    pub nose_ridge_reach: f64,
    pub nose_side_reach: f64,
    pub mouth_corner_reach: f64,
    /// How far above the chin's landmark the shade under the jaw starts.
    pub jaw_top: f64,
}

impl Places {
    /// How many numbers a `Places` holds.
    pub const COUNT: usize = 14;

    pub fn field(&mut self, k: usize) -> &mut f64 {
        match k {
            0 => &mut self.cheekbone_down,
            1 => &mut self.cheekbone_out,
            2 => &mut self.cheekbone_reach,
            3 => &mut self.brow_ridge_up,
            4 => &mut self.brow_ridge_reach,
            5 => &mut self.under_brow_up,
            6 => &mut self.under_brow_reach,
            7 => &mut self.under_eye_down,
            8 => &mut self.under_eye_reach,
            9 => &mut self.chin_reach,
            10 => &mut self.nose_ridge_reach,
            11 => &mut self.nose_side_reach,
            12 => &mut self.mouth_corner_reach,
            _ => &mut self.jaw_top,
        }
    }

    /// The places measured on 2026-11-30 by `shade_measure`'s search, which moved each place and reach in steps of 2 mm and kept a move
    /// when the fit to the 14 KOTOR player heads explained more. No reach was allowed under 4 mm, so the terms stay broad. The cheekbone
    /// stays within 30 mm below the lid's landmark and the mouth corners' reach within 10 mm, because past those the search paired a light
    /// near the mouth with a shade that cancelled it.
    pub const MEASURED: Places = Places {
        cheekbone_down: 42.0,
        cheekbone_out: 8.0,
        cheekbone_reach: 8.0,
        brow_ridge_up: 4.0,
        brow_ridge_reach: 6.0,
        under_brow_up: 3.0,
        under_brow_reach: 8.0,
        under_eye_down: 4.0,
        under_eye_reach: 17.0,
        chin_reach: 9.0,
        nose_ridge_reach: 6.0,
        nose_side_reach: 6.0,
        mouth_corner_reach: 10.0,
        jaw_top: 35.0,
    };
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: [f64; 3], b: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn length(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}
fn mid(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|k| 0.5 * (a[k] + b[k]))
}
fn gauss(d: f64, sigma: f64) -> f64 {
    (-d * d / (2.0 * sigma * sigma)).exp()
}
fn smooth_step(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn to_segment(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let ab = sub(b, a);
    let l2 = dot(ab, ab);
    let t = if l2 > 0.0 { (dot(sub(p, a), ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
    length(sub(p, add(a, ab, t)))
}

/// Each vertex's outward normal, from the areas of the triangles round it. The normals are turned to face out of the face, toward the
/// face's forward direction at the nose's tip.
pub fn vertex_normals(positions: &[[f64; 3]], triangles: &[[u32; 3]], lm: &ShadeLandmarks) -> Vec<[f64; 3]> {
    let mut n = vec![[0.0; 3]; positions.len()];
    for t in triangles {
        let [a, b, c] = t.map(|i| positions[i as usize]);
        let f = cross(sub(b, a), sub(c, a));
        for &i in t {
            n[i as usize] = add(n[i as usize], f, 1.0);
        }
    }
    let tip = (0..positions.len())
        .min_by(|&i, &j| length(sub(positions[i].map(|x| 1000.0 * x), lm.nose_tip)).total_cmp(&length(sub(positions[j].map(|x| 1000.0 * x), lm.nose_tip))))
        .unwrap_or(0);
    let flip = if dot(n[tip], lm.frame.forward) < 0.0 { -1.0 } else { 1.0 };
    n.iter().map(|v| {
        let l = length(*v).max(1e-12);
        v.map(|x| flip * x / l)
    }).collect()
}

/// The terms at every vertex of a head whose mesh positions, in metres, are `positions`.
pub fn terms(positions: &[[f64; 3]], normals: &[[f64; 3]], maps: &ShapeMaps, lm: &ShadeLandmarks, at: &Places) -> Vec<[f64; TERMS]> {
    let f = lm.frame;
    let mouth = mid(lm.mouth_corner[0], lm.mouth_corner[1]);
    let chin_y = dot(sub(lm.chin, mouth), f.up);
    let cheekbones = [0, 1].map(|s| add(add(lm.lower_lid[s], f.up, -at.cheekbone_down), f.out(s), at.cheekbone_out));
    positions.iter().zip(normals).enumerate().map(|(i, (p, n))| {
        let p = p.map(|x| 1000.0 * x);
        let facing = smooth_step(-0.2, 0.3, dot(*n, f.forward));
        let mut t = [0.0; TERMS];
        t[0] = maps.sky[i] - SKY_REFERENCE;
        t[1] = maps.bump_mm[i].max(0.0);
        t[2] = maps.bump_mm[i].min(0.0);
        t[3] = maps.form_mm[i][1];
        t[4] = (-dot(*n, f.up)).max(0.0);
        t[5] = facing * gauss(to_segment(p, lm.nose_root, lm.nose_tip), at.nose_ridge_reach);
        for (s, cheekbone) in cheekbones.iter().enumerate() {
            let brow = lm.brows[s].map(|b| add(b, f.up, at.brow_ridge_up));
            let ridge = to_segment(p, brow[0], brow[1]).min(to_segment(p, brow[1], brow[2]));
            // The socket under the brow: the middle half of the line between the eye's corners, moved up, so the shade stays a rounded
            // socket over each eye and does not join the other eye's into a band across the face.
            let (inner, outer) = (add(lm.eye_inner[s], f.up, at.under_brow_up), add(lm.eye_outer[s], f.up, at.under_brow_up));
            let line_up = [add(inner, sub(outer, inner), 0.25), add(inner, sub(outer, inner), 0.75)];
            let line_down = [add(lm.eye_inner[s], f.up, -at.under_eye_down), add(lm.eye_outer[s], f.up, -at.under_eye_down)];
            t[6] = t[6].max(gauss(length(sub(p, *cheekbone)), at.cheekbone_reach));
            t[7] = t[7].max(facing * gauss(ridge, at.brow_ridge_reach));
            t[9] = t[9].max(gauss(to_segment(p, line_up[0], line_up[1]), at.under_brow_reach));
            t[10] = t[10].max(gauss(to_segment(p, line_down[0], line_down[1]), at.under_eye_reach));
            t[12] = t[12].max(gauss(to_segment(p, lm.nose_wing[s], add(lm.nose_wing[s], sub(lm.nose_root, lm.nose_wing[s]), 0.6)), at.nose_side_reach));
            t[13] = t[13].max(gauss(length(sub(p, add(lm.mouth_corner[s], f.out(s), 2.0))), at.mouth_corner_reach));
        }
        t[14] = dot(*n, f.forward).max(0.0);
        t[8] = facing * gauss(length(sub(p, lm.chin)), at.chin_reach);
        // The jaw: skin below the mouth that turns under the jaw, from `jaw_top` above the chin's landmark down past it.
        let r = sub(p, mouth);
        let below = 1.0 - smooth_step(chin_y + at.jaw_top - 10.0, chin_y + at.jaw_top, dot(r, f.up));
        t[11] = below * smooth_step(-0.1, -0.6, dot(*n, f.up)) * smooth_step(-90.0, -60.0, dot(r, f.forward));
        t[15] = facing * gauss(length(sub(p, add(mid(mid(lm.eye_inner[0], lm.eye_outer[0]), mid(lm.eye_inner[1], lm.eye_outer[1])), f.up, 30.0))), 18.0);
        t
    }).collect()
}

/// How many terms the painter's light adds (`light_terms`).
pub const LIGHT_TERMS: usize = 4;

/// The light terms' names, in the order of `light_terms`.
pub const LIGHT_NAMES: [&str; LIGHT_TERMS] = ["key light 30 degrees up", "key light 60 degrees up", "small form (3 mm)", "facing sideways"];

/// How many terms the whole pattern has: the terms of `terms`, then those of `light_terms`.
pub const ALL_TERMS: usize = TERMS + LIGHT_TERMS;

/// The mean of `f` over a light's disc of 25 degrees' radius round the direction `up` degrees above the face's forward direction, from
/// 16 directions on a sunflower spiral.
fn over_disc(frame: &FaceFrame, up: f64, f: impl Fn([f64; 3]) -> f64) -> f64 {
    const SAMPLES: usize = 16;
    let u = up.to_radians();
    let centre = add(frame.forward.map(|x| x * u.cos()), frame.up, u.sin());
    let above = add(frame.up.map(|x| x * u.cos()), frame.forward, -u.sin());
    let radius = 25f64.to_radians().tan();
    (0..SAMPLES)
        .map(|k| {
            let r = ((k as f64 + 0.5) / SAMPLES as f64).sqrt() * radius;
            let a = k as f64 * 2.399_963;
            let l = add(add(centre, frame.across, r * a.cos()), above, r * a.sin());
            f(l.map(|x| x / length(l)))
        })
        .sum::<f64>()
        / SAMPLES as f64
}

/// The painter's light at every vertex: a soft key light from the front and above at two heights, how far the skin stands out of the skin
/// round it at 3 mm, and how far it faces sideways. The light is matte. The key light's sheen seen from the front, at roughnesses of
/// 0.25, 0.4 and 0.6, explained 0.2% more of KOTOR's painted light and made the nose's ridge look glossy, so it is left out.
pub fn light_terms(normals: &[[f64; 3]], maps: &ShapeMaps, frame: &FaceFrame) -> Vec<[f64; LIGHT_TERMS]> {
    normals
        .iter()
        .enumerate()
        .map(|(i, &n)| {
            let key = |up: f64| over_disc(frame, up, |l| dot(n, l).max(0.0));
            [key(30.0), key(60.0), maps.form_mm[i][0], dot(n, frame.across).abs()]
        })
        .collect()
}

/// Every term of the pattern at every vertex, `terms` then `light_terms`.
pub fn all_terms(positions: &[[f64; 3]], normals: &[[f64; 3]], maps: &ShapeMaps, lm: &ShadeLandmarks, at: &Places) -> Vec<[f64; ALL_TERMS]> {
    terms(positions, normals, maps, lm, at)
        .iter()
        .zip(light_terms(normals, maps, &lm.frame))
        .map(|(t, l)| std::array::from_fn(|k| if k < TERMS { t[k] } else { l[k - TERMS] }))
        .collect()
}

/// The gains of every term of `all_terms`, in L* per unit of the term, at the layer's strength of 1, for light skin and for dark skin.
/// They were fitted on 2026-12-05 by `light_fit` (POOL), each KOTOR player head weighing the same: the light skin's on the 12 light
/// heads, carried onto the head fitted to pmha04, and the dark skin's on pmba01 and pfhb04, carried onto the head fitted to pmba01. One
/// set for all 14 heads explained less than nothing of pmba01, because KOTOR painted its dark heads another way: darker at the sides of
/// the face and under it, with a narrow light down the nose's ridge and over the middle of the forehead. A least-squares fit is flatter
/// than what it fits, so each set is scaled until the fit's spread of L* over the face is the median of its heads' spread in KOTOR.
pub const GAINS_LIGHT_SKIN: [f64; ALL_TERMS] = [
    -29.595, 3.84, 0.528, -2.106, 4.472, 5.665, 30.977, -14.85, 3.979, -49.457, 30.921, -23.782, 1.931, 7.024, -25.554, 39.934, 37.742, 6.966, 4.263,
    7.932,
];
pub const GAINS_DARK_SKIN: [f64; ALL_TERMS] = [
    5.225, 1.131, 0.052, -1.269, -25.826, 15.286, 28.91, -15.859, -8.278, -19.787, 14.411, -17.697, -2.982, 2.312, 12.002, 18.104, -27.75, 10.899, 5.241,
    -36.042,
];

/// The painted light and shade at every vertex, in L*, at the layer's strength of 1: the light skin's pattern, then the dark skin's. The
/// paint blends them by how light the skin is. The pattern was measured on the face only, so it fades out past the face: over 55 mm above
/// the forehead, over 35 mm behind the cheeks and over 30 mm under the jaw. The fades are wide, so the face blends into the base tone of
/// the scalp and the neck without a step. The pattern's mean over the face is 0, so the face keeps the base tone on average. The base
/// tones were fitted to KOTOR's heads as a whole, and KOTOR's cheeks are among the lightest skin of its faces, 12 to 15 L* above the
/// face's mean.
pub fn patterns(positions: &[[f64; 3]], triangles: &[[u32; 3]], maps: &ShapeMaps, lm: &ShadeLandmarks) -> [Vec<f64>; 2] {
    let normals = vertex_normals(positions, triangles, lm);
    let all = all_terms(positions, &normals, maps, lm, &Places::MEASURED);
    let raw = |gains: &[f64; ALL_TERMS]| -> Vec<f64> { all.iter().map(|t| t.iter().zip(gains).map(|(x, g)| x * g).sum()).collect() };
    let f = lm.frame;
    let eyes = [0, 1, 2].map(|k| 0.25 * (lm.eye_inner[0][k] + lm.eye_outer[0][k] + lm.eye_inner[1][k] + lm.eye_outer[1][k]));
    let places: Vec<[f64; 3]> = positions
        .iter()
        .map(|p| {
            let r = sub(p.map(|x| 1000.0 * x), eyes);
            [dot(r, f.across), dot(r, f.up), dot(r, f.forward)]
        })
        .collect();
    let face: Vec<f64> = places
        .iter()
        .map(|&[x, y, z]| {
            (1.0 - smooth_step(40.0, 95.0, y)) * smooth_step(-130.0, -100.0, y) * smooth_step(-80.0, -45.0, z) * (1.0 - smooth_step(68.0, 95.0, x.abs()))
        })
        .collect();
    // The face where the pattern was measured, as `light_fit` and `shade_measure` take it.
    let measured: Vec<bool> = places.iter().map(|&[x, y, z]| y < 40.0 && y > -100.0 && z > -45.0 && x.abs() < 68.0).collect();
    let cheeks = cheek_modelling_gain().map(|gain| cheek_modelling(positions, &normals, lm).into_iter().map(|v| gain * v).collect::<Vec<f64>>());
    [GAINS_LIGHT_SKIN, GAINS_DARK_SKIN].map(|gains| {
        let mut raw = raw(&gains);
        if let Some(c) = &cheeks {
            for (r, c) in raw.iter_mut().zip(c) {
                *r += c;
            }
        }
        let on_face: Vec<f64> = raw.iter().zip(&measured).filter(|(_, m)| **m).map(|(v, _)| *v).collect();
        let zero = on_face.iter().sum::<f64>() / on_face.len().max(1) as f64;
        raw.iter().zip(&face).map(|(v, w)| w * (v - zero)).collect()
    })
}

/// The cheek modelling's gain in L* while `KJK_HEAD_CHEEK` is set, as a test of issue 66 ("Skin style").
fn cheek_modelling_gain() -> Option<f64> {
    crate::settings::var("KJK_HEAD_CHEEK")?.trim().parse().ok()
}

/// The light a painter puts on each cheek's planes, before its gain: how far the cheek's normal, averaged over a Gaussian of 10 mm, faces
/// a key light 30 degrees above the front, less its mean over the cheek. The cheek above the cheekbone faces up into the light and comes
/// out lighter. The cheek below it turns down and away and comes out darker. KOTOR's heads each paint this, each in a slightly different
/// place, so the pooled gains of `GAINS_LIGHT_SKIN` and `GAINS_DARK_SKIN` average it away (`light_fit`, 2026-12-05). It fades out over a
/// Gaussian of 16 mm round the cheekbone, 20 mm below the lower lid and 12 mm out from it. Placed 4 mm out, it lit the skin under the
/// lower lid as a pale band.
pub fn cheek_modelling(positions: &[[f64; 3]], normals: &[[f64; 3]], lm: &ShadeLandmarks) -> Vec<f64> {
    let f = lm.frame;
    let mm: Vec<[f64; 3]> = positions.iter().map(|p| p.map(|x| 1000.0 * x)).collect();
    let centres = [0, 1].map(|s| add(add(lm.lower_lid[s], f.up, -20.0), f.out(s), 12.0));
    let u = 30f64.to_radians();
    let key = add(f.forward.map(|x| x * u.cos()), f.up, u.sin());
    let side_of = |p: [f64; 3]| if length(sub(p, centres[0])) < length(sub(p, centres[1])) { 0 } else { 1 };
    let near: Vec<usize> = (0..mm.len()).filter(|&i| centres.iter().any(|c| length(sub(mm[i], *c)) < 60.0) && normals[i][0].is_finite()).collect();
    // The normals are averaged within 30 mm. The vertices are sorted along the face's across direction, so each vertex reads only the
    // run of them that lies within 30 mm across from it, and each vertex's side is found once.
    let side: Vec<usize> = mm.iter().map(|&p| side_of(p)).collect();
    let mut sorted: Vec<(f64, usize)> = near.iter().map(|&j| (dot(mm[j], f.across), j)).collect();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut facing = vec![0.0; mm.len()];
    let mut weight = vec![0.0; mm.len()];
    for &i in &near {
        let w = (-0.5 * (length(sub(mm[i], centres[side[i]])) / 16.0).powi(2)).exp();
        if w < 1e-3 {
            continue;
        }
        let x = dot(mm[i], f.across);
        let first = sorted.partition_point(|&(a, _)| a < x - 30.0);
        let mut n = [0.0; 3];
        for &(a, j) in &sorted[first..] {
            if a > x + 30.0 {
                break;
            }
            let d = sub(mm[j], mm[i]);
            let d2 = dot(d, d);
            if d2 < 900.0 && side[j] == side[i] {
                n = add(n, normals[j], (-0.5 * d2 / 100.0).exp());
            }
        }
        facing[i] = dot(n, key) / length(n).max(1e-12);
        weight[i] = w;
    }
    let mean = [0, 1].map(|which| {
        let (s, w) = near.iter().filter(|&&i| side[i] == which).fold((0.0, 0.0), |(s, w), &i| (s + weight[i] * facing[i], w + weight[i]));
        s / w.max(1e-12)
    });
    (0..mm.len()).map(|i| if weight[i] > 0.0 { weight[i] * (facing[i] - mean[side[i]]) } else { 0.0 }).collect()
}
