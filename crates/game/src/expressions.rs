//! Our facial expressions (`head_live::expressions`) on a head model that has our face bones: the designer's head, the portrait's
//! and, later, any head in play.
//!
//! An expression plays on top of the face that another clip holds (the body's pose in the portrait), so the bones it leaves alone
//! keep that clip's face. A pose's moves and turns are in the head model's axes. A bone's clip key is the face's own key plus its move
//! in its parent's rest axes, which the clip adds to the bone's place scaled by the head's key scale, and the face's own turn with the
//! pose's turn applied in the model's axes.

use asset_odyssey::anim::{AnimationIr, NodeTrack};
use asset_odyssey::model::ModelIr;
use bevy::prelude::*;
use head_live::expressions::{BonePose, Expressions};

use crate::scene::to_mat4;

/// Expression `id` at `strength` (0 to 1) held on `head` on top of `face`, a clip held still (its first keys count), as a clip of a
/// single key. None when the expression is unknown or moves none of the head's bones.
pub(crate) fn held(head: &ModelIr, face: Option<&AnimationIr>, id: u8, strength: f32) -> Option<AnimationIr> {
    let pose = Expressions::shipped().pose(id, strength);
    let mut out = face.cloned().unwrap_or_else(|| AnimationIr {
        name: format!("expression{id}"),
        length: 1.0,
        transition: 0.0,
        root: None,
        tracks: Vec::new(),
        settings: Vec::new(),
        events: Vec::new(),
    });
    let mut moved = false;
    for bone in &pose {
        let Some(node) = head.nodes.iter().find(|node| node.name.eq_ignore_ascii_case(&bone.0)) else {
            continue;
        };
        let at = match out.tracks.iter().position(|track| track.node.eq_ignore_ascii_case(&node.name)) {
            Some(at) => at,
            None => {
                out.tracks.push(NodeTrack { node: node.name.clone(), positions: Vec::new(), orientations: Vec::new() });
                out.tracks.len() - 1
            }
        };
        let track = &mut out.tracks[at];
        let place = track.positions.first().map_or(Vec3::ZERO, |key| Vec3::from_array(key.1));
        let turn = track.orientations.first().map_or(node.rotation, |key| key.1);
        let (place, turn) = moved_by(head, node, (place, Quat::from_array(turn).normalize()), bone);
        track.positions = vec![(0.0, place.to_array())];
        track.orientations = vec![(0.0, turn.to_array())];
        moved = true;
    }
    moved.then_some(out)
}

/// A bone's key `(place, turn)` with the pose's move and turn of the bone added.
fn moved_by(head: &ModelIr, node: &asset_odyssey::model::NodeIr, (place, turn): (Vec3, Quat), (_, offset, by): &BonePose) -> (Vec3, Quat) {
    let parent = (node.parent.and_then(|parent| head.nodes.get(parent)))
        .map_or(Quat::IDENTITY, |parent| to_mat4(&parent.world).to_scale_rotation_translation().1);
    let place = place + parent.inverse() * Vec3::from_array(*offset);
    let turn = (parent.inverse() * Quat::from_array(*by).normalize() * parent * turn).normalize();
    (place, turn)
}
