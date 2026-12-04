//! The faces each head is checked in: the eyes open or closed, and a few of KOTOR's mouth shapes and expressions.
//!
//! The eyes close as kjk closes them: each skin vertex on a lid bone turns by its share of the bone's `CLIP_TURN_DEG` about the hinge
//! the kit finds on the shape (`head_live::skin_lids`), and the lash band first shortens by `Band::at`. A clip plays as viewer 2 and
//! kjk play it on the head's own rig: its turn keys replace the bones' rest turns, its position keys are added to their places after
//! scaling by the rig's key scale, and each vertex follows its four bones (`head_rig::calibrate::pose`). The clips keep the lids at
//! rest, so the eyes stay as the pose's `closed` sets them.

use crate::geometry::{V3, add, dot, norm, scale, sub};
use head_live::skin_lids::{CLIP_TURN_DEG, SkinLids};
use head_live::{Built, Kit};
use head_rig::bones::{Bone, relocate};
use head_rig::calibrate::data::Common;
use head_rig::calibrate::pose::{M4, Pose as Keys, apply, clip_pose, skin_matrices};
use std::collections::BTreeMap;

/// The KOTOR head model's units are metres. The check measures in mm.
pub const MM: f64 = 1000.0;

/// One face a head is checked in.
#[derive(Clone)]
pub struct Pose {
    pub name: String,
    pub closed: bool,
    pub keys: Option<Keys>,
}

/// A head in one pose, in mm in the KOTOR head model's space: the skin, the eyeballs and the lash bands.
#[derive(Clone)]
pub struct Posed {
    pub skin: Vec<V3>,
    pub eyes: Vec<V3>,
    pub lash: Vec<V3>,
}

/// The expression clips the check takes one frame of: the frame where the face moves furthest from rest.
const EXPRESSIONS: [&str; 3] = ["tlklaugh", "tlksad", "tlkforce"];
/// How many of the talk clip's 15 lip sync shapes the check takes.
const MOUTH_SHAPES: usize = 3;

fn turn(p: V3, pivot: V3, axis: V3, deg: f64) -> V3 {
    let (s, c) = deg.to_radians().sin_cos();
    let v = sub(p, pivot);
    let k = axis;
    let kxv = [k[1] * v[2] - k[2] * v[1], k[2] * v[0] - k[0] * v[2], k[0] * v[1] - k[1] * v[0]];
    add(pivot, add(add(scale(v, c), scale(kxv, s)), scale(k, dot(k, v) * (1.0 - c))))
}

/// The posing of one kit's heads.
pub struct Poser<'a> {
    kit: &'a Kit,
    bones: Vec<Bone>,
    lid_bones: [Option<u16>; 2],
    eye_bones: [usize; 2],
}

impl<'a> Poser<'a> {
    pub fn new(kit: &'a Kit) -> Poser<'a> {
        let bone = |name: &str| kit.meta.bones.iter().position(|b| b == name);
        let bones = (kit.rig_base.as_chunks::<7>().0.iter().enumerate())
            .map(|(i, b)| Bone {
                name: kit.meta.bones[i].clone(),
                parent: usize::try_from(kit.meta.bone_parents[i]).ok(),
                local: [b[0], b[1], b[2]].map(f64::from),
                rot: [b[3], b[4], b[5], b[6]].map(f64::from),
            })
            .collect();
        Poser {
            kit,
            bones,
            lid_bones: [bone("eyellid").map(|b| b as u16), bone("eyerlid").map(|b| b as u16)],
            eye_bones: [bone("eyela").expect("the bone eyela"), bone("eyera").expect("the bone eyera")],
        }
    }

    /// The clips' bones must be the kit's, in the same order.
    pub fn keys(&self, common: &Common, clip: &str, t: f64) -> Keys {
        assert_eq!(common.bone_names, self.kit.meta.bones, "the clips' bones are not the kit's");
        clip_pose(common, &common.clips[clip], t)
    }

    /// The faces to check: the eyes open and closed at rest, the talk clip's `MOUTH_SHAPES` lip sync shapes that differ most, and the
    /// frame of each of `EXPRESSIONS` that moves the face furthest, all with the eyes open. They are chosen on `built`.
    pub fn poses(&self, common: &Common, built: &Built) -> Vec<Pose> {
        let rest = self.pose(built, &Pose { name: String::new(), closed: false, keys: None });
        let faced = |keys: Keys| self.pose(built, &Pose { name: String::new(), closed: false, keys: Some(keys) }).skin;
        let apart = |a: &[V3], b: &[V3]| a.iter().zip(b).map(|(p, q)| norm(sub(*p, *q))).sum::<f64>() / a.len() as f64;
        let mut out = vec![
            Pose { name: "eyes open".into(), closed: false, keys: None },
            Pose { name: "eyes closed".into(), closed: true, keys: None },
        ];
        let shapes: Vec<(usize, Keys, Vec<V3>)> = (1..16).map(|s| (s, self.keys(common, "talk", s as f64 / 30.0))).map(|(s, k)| (s, k.clone(), faced(k))).collect();
        let mut chosen: Vec<usize> = Vec::new();
        for _ in 0..MOUTH_SHAPES {
            // the shape furthest from rest and from the shapes chosen already
            let pick = (0..shapes.len())
                .filter(|i| !chosen.contains(i))
                .max_by(|&a, &b| {
                    let far = |i: usize| chosen.iter().map(|&c| apart(&shapes[i].2, &shapes[c].2)).fold(apart(&shapes[i].2, &rest.skin), f64::min);
                    far(a).total_cmp(&far(b))
                })
                .expect("a lip sync shape");
            chosen.push(pick);
        }
        for i in chosen {
            out.push(Pose { name: format!("lip sync shape {}", shapes[i].0), closed: false, keys: Some(shapes[i].1.clone()) });
        }
        for clip in EXPRESSIONS {
            let length = common.clips[clip].length;
            let frames = (length * 30.0) as usize;
            let (t, keys) = (0..=frames)
                .map(|f| f as f64 / 30.0)
                .map(|t| (t, self.keys(common, clip, t)))
                .max_by(|a, b| apart(&faced(a.1.clone()), &rest.skin).total_cmp(&apart(&faced(b.1.clone()), &rest.skin)))
                .expect("a frame");
            out.push(Pose { name: format!("{clip} at {t:.2} s"), closed: false, keys: Some(keys) });
        }
        out
    }

    /// The share of eye `e`'s lid bone in a vertex's weights.
    fn lid_share(&self, joints: &[u16; 4], weights: &[f32; 4], e: usize) -> f64 {
        (0..4).filter(|&k| Some(joints[k]) == self.lid_bones[e]).map(|k| f64::from(weights[k])).sum()
    }

    fn close(&self, lids: &SkinLids, p: V3, joints: &[u16; 4], weights: &[f32; 4], deg: f64) -> V3 {
        let mut p = p;
        for e in 0..2 {
            let w = self.lid_share(joints, weights, e);
            if w > 0.0 {
                let pivot = lids.pivots[e].map(f64::from);
                let shut = turn(p, pivot, lids.axes[e], deg);
                p = add(p, scale(sub(shut, p), w));
            }
        }
        p
    }

    /// Each bone's move from rest to the clip's keys, in viewer 2's frame, on the bones the head's rig placed.
    fn matrices(&self, built: &Built, keys: &Keys) -> Option<Vec<M4>> {
        let places = built.bones.as_ref()?;
        let at: BTreeMap<String, V3> = self.kit.meta.bones.iter().zip(places).map(|(n, p)| (n.clone(), self.kit.from_kotor(*p))).collect();
        let bones = relocate(&self.bones, &at);
        let s = f64::from(built.key_scale);
        Some(skin_matrices(&bones, [s, s, s], keys))
    }

    fn moved(&self, mats: &[M4], p: V3, joints: &[u16; 4], weights: &[f32; 4]) -> V3 {
        let (mut out, mut total) = ([0.0; 3], 0.0);
        for k in 0..4 {
            let w = f64::from(weights[k]);
            if w > 0.0 {
                out = add(out, scale(mats.get(usize::from(joints[k])).map_or(p, |m| apply(m, p)), w));
                total += w;
            }
        }
        if total > 0.0 { scale(out, 1.0 / total) } else { p }
    }

    /// Points of the KOTOR head model's space on their bones, moved by `mats` (viewer 2's frame), back in mm.
    fn skinned(&self, pts: &[V3], joints: &[[u16; 4]], weights: &[[f32; 4]], mats: Option<&[M4]>) -> Vec<V3> {
        pts.iter()
            .enumerate()
            .map(|(i, &p)| {
                let p = match mats {
                    Some(m) => {
                        let q = self.moved(m, self.kit.from_kotor(p.map(|x| x as f32)), &joints[i], &weights[i]);
                        self.kit.point(q).map(f64::from)
                    }
                    None => p,
                };
                scale(p, MM)
            })
            .collect()
    }

    pub fn pose(&self, built: &Built, pose: &Pose) -> Posed {
        self.pose_turned(built, pose, CLIP_TURN_DEG)
    }

    /// The head in `pose`, its lids closed by a turn of `deg` degrees when the pose closes them.
    pub fn pose_turned(&self, built: &Built, pose: &Pose, deg: f64) -> Posed {
        let lids = if pose.closed { self.kit.skin_lids(&built.world) } else { None };
        let mats = pose.keys.as_ref().and_then(|k| self.matrices(built, k));
        let mut skin: Vec<V3> = built.skin.iter().map(|p| p.map(f64::from)).collect();
        if let Some(lids) = &lids {
            for (i, p) in skin.iter_mut().enumerate() {
                *p = self.close(lids, *p, &built.joints[i], &built.weights[i], deg);
            }
        }
        let skin = self.skinned(&skin, &built.joints, &built.weights, mats.as_deref());
        let eye_joints: Vec<[u16; 4]> = (0..built.eyes.len()).map(|i| [self.eye_bones[usize::from(i >= self.kit.first_eye)] as u16, 0, 0, 0]).collect();
        let eyes = self.skinned(&built.eyes.iter().map(|p| p.map(f64::from)).collect::<Vec<_>>(), &eye_joints, &vec![[1.0, 0.0, 0.0, 0.0]; eye_joints.len()], mats.as_deref());
        let lash = built.lash.as_ref().map_or(Vec::new(), |(band, joints, weights)| {
            let mut pts: Vec<V3> = if pose.closed { band.at([1.0, 1.0]) } else { band.positions.clone() }.iter().map(|p| p.map(f64::from)).collect();
            if let Some(lids) = &lids {
                for (i, p) in pts.iter_mut().enumerate() {
                    *p = self.close(lids, *p, &joints[i], &weights[i], deg);
                }
            }
            self.skinned(&pts, joints, weights, mats.as_deref())
        });
        Posed { skin, eyes, lash }
    }
}
