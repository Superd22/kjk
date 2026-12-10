//! The face rig of the head, computed from its shape as viewer 2's live rig computes it (`head_rig::rig`): the regressor places the face
//! bones on the head, the weights rule gives the face's skin weights, the lip line is opened, and the teeth and the tongue are built.
//! Each new shape gets a new rig, so the brows, the mouth and the jaw move where this head has them when KOTOR's clips play.
//!
//! The rig reads the animation calibration's three files, which the kit holds, and each bone's place before the regressor moves it.

use crate::{Kit, Rigged};
use head_rig::rig::{Lips, RigKit};
use head_rig::weights::{Model, ModelFile};
use std::path::Path;

type V3 = [f64; 3];

/// The calibration's files in the kit's folder: the weights rule, the regressor and the lips.
pub const WEIGHTS: &str = "rig_weights_model.json";
pub const REGRESSOR: &str = "rig_regressor.json";
pub const LIPS: &str = "rig_lips.json";

/// The rig's kit and the head's bones before the regressor places them.
pub struct FaceRig {
    kit: std::sync::Arc<RigKit>,
    base: Vec<(V3, [f64; 4])>,
}

fn json<T: serde::de::DeserializeOwned>(folder: &Path, file: &str) -> Result<T, String> {
    let path = folder.join(file);
    serde_json::from_slice(&std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?).map_err(|e| format!("{}: {e}", path.display()))
}

/// Each bone's place and turn in `kit` before the regressor moves it.
fn bases(kit: &Kit) -> Vec<(V3, [f64; 4])> {
    (kit.rig_base.as_chunks::<7>().0.iter())
        .map(|b| ([b[0], b[1], b[2]].map(f64::from), [b[3], b[4], b[5], b[6]].map(f64::from)))
        .collect()
}

impl FaceRig {
    /// The rig of the kit in `folder`.
    pub fn read(folder: &Path, kit: &Kit) -> Result<FaceRig, String> {
        let model: ModelFile = json(folder, WEIGHTS)?;
        let regressor = json(folder, REGRESSOR)?;
        let lips: Lips = json(folder, LIPS)?;
        let parents = kit.meta.bone_parents.iter().map(|&p| usize::try_from(p).ok()).collect();
        let rig = RigKit::new(kit.meta.bones.clone(), parents, regressor, Some(Model::from_file(model)), Some(lips));
        Ok(FaceRig { kit: rig.into(), base: bases(kit) })
    }

    /// The rig of `kit`, a kit with this rig's bones, such as a starting head's (`Kit::starting`): it shares this rig's calibration
    /// and takes `kit`'s bones' places.
    pub fn for_kit(&self, kit: &Kit) -> FaceRig {
        FaceRig { kit: self.kit.clone(), base: bases(kit) }
    }

    /// The rig of the head whose drawn mesh's vertices, before their midpoints, are at `positions` in viewer 2's frame. None when the
    /// regressor cannot place the bones.
    pub fn rig(&self, positions: &[V3]) -> Option<Rigged> {
        let rig = self.kit.rig(positions, &self.base).ok()?;
        // The bones are in KOTOR's axes, the head's are not: the turn of axes is its own inverse.
        let places = head_rig::bones::rest_world(&rig.bones).iter().map(|(_, at)| [-at[0], at[2], at[1]]).collect();
        let skin = rig.skin.map_or(Vec::new(), |skin| {
            (skin.vertices.iter().enumerate())
                .map(|(i, &v)| {
                    let index: [u8; 4] = skin.index[4 * i..4 * i + 4].try_into().expect("4 bones");
                    let weight: [f32; 4] = skin.weight[4 * i..4 * i + 4].try_into().expect("4 weights");
                    (usize::from(v), index, weight)
                })
                .collect()
        });
        let lift = rig.lift.map_or(Vec::new(), |lift| lift.vertices.iter().zip(&lift.up).map(|(&v, &d)| (usize::from(v), f64::from(d))).collect());
        let f64s = |v: &[f32]| v.as_chunks::<3>().0.iter().map(|p| p.map(f64::from)).collect::<Vec<V3>>();
        let mouth = crate::mouth::Rigged {
            teeth: (rig.teeth.iter()).map(|t| (t.bone, f64s(&t.positions), t.uv.as_chunks::<2>().0.to_vec())).collect(),
            tongue: rig.tongue.map(|t| (f64s(&t.positions), t.weight, t.uv.as_chunks::<2>().0.to_vec())),
        };
        Some(Rigged { places, key_scale: rig.key_scale, skin, lift, mouth })
    }
}
