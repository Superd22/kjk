//! The force powers' effects on a rig timeline's player, laid out once for
//! the whole clip as JA's client would show them each client frame
//! (`viewer::Effects`):
//!
//! - lightning: the power's effect file played from the left hand along
//!   the torso's aim every client frame, its random numbers seeded by the
//!   frame;
//! - grip: two puffs at the left hand every client frame, added twice as
//!   JA's client adds them, the first tinted by a slow red pulse;
//! - push and pull: the refraction model's distortion, following the hand
//!   for its first 200 ms;
//! - while a thrown saber flies, a pulsing yellow glow on the right hand.
//!
//! The counts go to the notes.
use std::collections::BTreeMap;
use asset_ja::angles::Angles;
use asset_ja::fx::{self, Rng, Spawned};
use bevy::math::Vec3;
use crate::rig_timeline::{Power, PowerKind};
use crate::viewer::{Effect, EffectBlend, Effects};
use crate::viewer_ja::Files;
const FRAME_MS: f32 = 1000.0 / 60.0;
const UNIT: f32 = asset_ja::UNIT;
/// What the effects follow, in the timeline's milliseconds and game-space
/// metres.
pub struct Player<'a> {
    pub left_hand: &'a dyn Fn(f32) -> Vec3,
    pub right_hand: &'a dyn Fn(f32) -> Vec3,
    /// The timeline's angle samples (ms, pose).
    pub angles: &'a [(f32, asset_ja::angles::Pose)],
    /// When thrown sabers fly: (from, to) ms.
    pub flights: &'a [(f32, f32)],
}
/// The effects of `powers` on `player`, the timeline starting at
/// `start_ms` of the clip, which repeats every `period_ms`.
pub fn effects(
    files: &Files,
    powers: &[Power],
    player: &Player,
    (start_ms, period_ms): (f32, f32),
    notes: &mut Vec<String>,
) -> Effects {
    todo!()
}
/// The torso's aim (pitch, yaw) at `ms`: the last sample by then.
fn torso_aim(angles: &[(f32, asset_ja::angles::Pose)], ms: f32) -> Angles {
    todo!()
}
/// Quake's axis for (pitch, yaw, 0) (`sim::math::angle_vectors`), turned
/// into game space (yaw 0 is KOTOR's +Y, Quake's +Y the player's left):
/// forward, left, up.
fn axis_of(angles: Angles) -> [Vec3; 3] {
    todo!()
}
/// How the effect shaders' first stages blend, from the JA shader files.
pub fn blends(
    files: &Files,
    effects: &Effects,
    notes: &mut Vec<String>,
) -> BTreeMap<String, EffectBlend> {
    todo!()
}
