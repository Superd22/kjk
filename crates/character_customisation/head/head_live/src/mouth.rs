//! The teeth and the tongue the game draws inside our head's mouth, from the face rig (`head_rig::teeth` and `head_rig::tongue`).
//! KOTOR's heads hang their upper teeth from `head_g` and their lower teeth from `f_jaw_g`, both rigid, and skin their tongue to
//! `f_tonguetip_g` and `f_jaw_g` (docs/research/2026-11-16-head-body-rig-contract.md). Ours hang from the same bones, so the jaw opens
//! the lower teeth and the talk clip lifts the tongue as it does on KOTOR's heads.

use std::collections::BTreeMap;

/// The pictures of the teeth and of the tongue. The game makes them (`picture`): they are not files in the kit's folder.
pub const TEETH_PICTURE: &str = "teeth.png";
pub const TONGUE_PICTURE: &str = "tongue.png";


/// A mesh inside the mouth, in the KOTOR head model's space, with each vertex's four bones (by their place in `Meta::bones`) and
/// their weights.
#[derive(Clone, Debug, Default)]
pub struct MouthPart {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uv: Vec<[f32; 2]>,
    pub triangles: Vec<u32>,
    pub joints: Vec<[u16; 4]>,
    pub weights: Vec<[f32; 4]>,
}

/// The teeth, upper and lower strips in one mesh, and the tongue.
#[derive(Clone, Debug, Default)]
pub struct Mouth {
    pub teeth: MouthPart,
    pub tongue: Option<MouthPart>,
}

/// What the face rig gives for the inside of the mouth, in viewer 2's frame (+Y up, +Z forward), as unshared triangle corners.
#[derive(Clone, Debug, Default)]
pub struct Rigged {
    /// Each teeth strip: the bone it hangs from, its corners and their texture coordinates.
    pub teeth: Vec<(&'static str, Vec<[f64; 3]>, Vec<[f32; 2]>)>,
    /// The tongue's corners, each one's weight on the tongue bone (the rest is on the jaw), and each one's place on the tongue's
    /// picture (`head_rig::tongue::Tongue::uv`).
    pub tongue: Option<(Vec<[f64; 3]>, Vec<f32>, Vec<[f32; 2]>)>,
}

/// The normals of a mesh of unshared triangle corners, smooth across corners at the same place, each turned to the side of `facing`
/// when there is one, and otherwise to the side its corners' order gives.
fn normals(corners: &[[f64; 3]], facing: Option<[f64; 3]>) -> Vec<[f64; 3]> {
    let key = |p: &[f64; 3]| p.map(|x| (x * 1e6).round() as i64);
    let mut sum: BTreeMap<[i64; 3], [f64; 3]> = BTreeMap::new();
    for t in corners.as_chunks::<3>().0 {
        let [a, b, c] = *t;
        let (e, f) = ([0, 1, 2].map(|k| b[k] - a[k]), [0, 1, 2].map(|k| c[k] - a[k]));
        let mut n = [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]];
        if facing.is_some_and(|facing| (0..3).map(|k| n[k] * facing[k]).sum::<f64>() < 0.0) {
            n = n.map(|x| -x);
        }
        for p in t {
            let s = sum.entry(key(p)).or_insert([0.0; 3]);
            (0..3).for_each(|k| s[k] += n[k]);
        }
    }
    corners
        .iter()
        .map(|p| {
            let s = sum[&key(p)];
            let l = (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt().max(1e-12);
            s.map(|x| x / l)
        })
        .collect()
}

/// The mouth of a rig, moved into the KOTOR head model's space by `point` and `normal`. `bone` gives a bone's place in `Meta::bones`.
/// None when a bone the mouth hangs from is missing.
pub fn mouth(
    rigged: &Rigged,
    point: impl Fn([f64; 3]) -> [f32; 3],
    normal: impl Fn([f64; 3]) -> [f32; 3],
    bone: impl Fn(&str) -> Option<u16>,
) -> Option<Mouth> {
    let mut teeth = MouthPart::default();
    for (name, corners, uv) in &rigged.teeth {
        let b = bone(name)?;
        let first = teeth.positions.len() as u32;
        teeth.positions.extend(corners.iter().map(|&p| point(p)));
        teeth.normals.extend(normals(corners, Some([0.0, 0.0, 1.0])).into_iter().map(&normal));
        teeth.uv.extend(uv);
        teeth.triangles.extend(first..first + corners.len() as u32);
        teeth.joints.extend(std::iter::repeat_n([b, 0, 0, 0], corners.len()));
        teeth.weights.extend(std::iter::repeat_n([1.0, 0.0, 0.0, 0.0], corners.len()));
    }
    if teeth.positions.is_empty() {
        return None;
    }
    let tongue = match &rigged.tongue {
        Some((corners, weight, uv)) => {
            let (tip, jaw) = (bone("f_tonguetip_g")?, bone("f_jaw_g")?);
            Some(MouthPart {
                positions: corners.iter().map(|&p| point(p)).collect(),
                normals: normals(corners, None).into_iter().map(&normal).collect(),
                uv: uv.clone(),
                triangles: (0..corners.len() as u32).collect(),
                joints: vec![[tip, jaw, 0, 0]; corners.len()],
                weights: weight.iter().map(|&w| [w, 1.0 - w, 0.0, 0.0]).collect(),
            })
        }
        None => None,
    };
    Some(Mouth { teeth, tongue })
}

/// The picture named `name` when it is the teeth's or the tongue's: its width, its height and its RGBA texels. The teeth's is
/// `head_rig::teeth::texture`. The tongue's is its plain pink: the game darkens its back with the colours of its corners.
/// A picture file of the same name in the kit's folder takes the place of either.
#[cfg(feature = "rig")]
pub fn picture(name: &str) -> Option<(u32, u32, Vec<u8>)> {
    let rgba = |rgb: Vec<u8>| rgb.chunks(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect::<Vec<u8>>();
    match name {
        TEETH_PICTURE => {
            let (w, h) = head_rig::rig::TEETH_TEXTURE;
            Some((w as u32, h as u32, rgba(head_rig::rig::teeth_texture())))
        }
        TONGUE_PICTURE => {
            let texel = head_rig::tongue::colour(0.0).map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8);
            Some((4, 4, rgba([texel; 16].into_iter().flatten().collect())))
        }
        _ => None,
    }
}

/// The colour a corner of the tongue at `along` its length, from its back (0) to its tip (1), is multiplied by: the tongue's own
/// darkening toward the back of the mouth (`head_rig::tongue`), as a share of its pink. The tip lies about 1 cm behind the lips,
/// where the darkening starts, and the back about 4.5 cm, where it is full.
#[cfg(feature = "rig")]
pub fn tongue_tint(along: f32) -> [f32; 4] {
    let t = (1.0 - f64::from(along)).clamp(0.0, 1.0);
    let dark = head_rig::tongue::SHADOW * t * t * (3.0 - 2.0 * t);
    let (shaded, own) = (head_rig::tongue::colour(dark), head_rig::tongue::colour(0.0));
    let [r, g, b] = [0, 1, 2].map(|k| (shaded[k] / own[k]) as f32);
    [r, g, b, 1.0]
}

/// The colour a corner of the teeth at `uv` on their picture is multiplied by when the teeth wear a picture file. The back teeth get
/// less light, as the generated picture paints them (`head_rig::teeth::texture`). So does the gum's side of each row, which the lips
/// shade (`uv` 1 down the picture is the gum and 0 the biting edge), and the whole lower row, which lies deeper behind its lip.
pub fn teeth_tint(uv: [f32; 2], lower: bool) -> [f32; 4] {
    let depth = 1.0 - (2.0 * uv[0] - 1.0).abs();
    let across = 0.60 + 0.40 * depth.max(0.0).powf(0.6);
    let under_lip = 1.0 - 0.20 * uv[1].clamp(0.0, 1.0);
    let row = if lower { 0.90 } else { 1.0 };
    let light = across * under_lip * row;
    [light, light, light, 1.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rigged() -> Rigged {
        let tri = vec![[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]];
        Rigged {
            teeth: vec![("head_g", tri.clone(), vec![[0.0, 1.0]; 3]), ("f_jaw_g", tri.clone(), vec![[0.0, 0.0]; 3])],
            tongue: Some((tri, vec![0.0, 0.5, 1.0], vec![[0.0, 0.0], [0.5, 0.25], [0.5, 0.0]])),
        }
    }

    fn bone(name: &str) -> Option<u16> {
        ["head_g", "f_jaw_g", "f_tonguetip_g"].iter().position(|b| *b == name).map(|b| b as u16)
    }

    #[test]
    fn each_strip_hangs_from_its_bone_and_the_tongue_from_the_jaw_and_its_tip() {
        let m = mouth(&rigged(), |p| p.map(|x| x as f32), |n| n.map(|x| x as f32), bone).expect("a mouth");
        assert_eq!(m.teeth.joints[0][0], 0);
        assert_eq!(m.teeth.joints[3][0], 1);
        let tongue = m.tongue.expect("a tongue");
        assert_eq!(tongue.joints[1], [2, 1, 0, 0]);
        assert_eq!(tongue.weights[1], [0.5, 0.5, 0.0, 0.0]);
        assert_eq!(tongue.uv[2], [0.5, 0.0]);
    }

    #[test]
    fn the_teeth_face_forward_and_the_tongue_up() {
        let m = mouth(&rigged(), |p| p.map(|x| x as f32), |n| n.map(|x| x as f32), bone).expect("a mouth");
        assert!(m.teeth.normals.iter().all(|n| n[2] > 0.99));
        let mut flat = rigged();
        flat.tongue = Some((vec![[0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]], vec![0.0; 3], vec![[0.0; 2]; 3]));
        let m = mouth(&flat, |p| p.map(|x| x as f32), |n| n.map(|x| x as f32), bone).expect("a mouth");
        assert!(m.tongue.expect("a tongue").normals.iter().all(|n| n[1] > 0.99));
    }

    #[test]
    fn a_mouth_needs_its_bones() {
        assert!(mouth(&rigged(), |p| p.map(|x| x as f32), |n| n.map(|x| x as f32), |_| None).is_none());
    }
}
