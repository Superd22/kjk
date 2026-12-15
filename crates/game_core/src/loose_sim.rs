//! `--sim` in the viewers (`kjk view`, `kjk rig`). It runs the robe and cape
//! solver on the robe skirts and capes of the body shown, as the game does
//! (`loose_parts`), so that a person can watch it on one body
//! (https://github.com/kjk-engine/roadmap/issues/5).
//!
//! The viewers have no sim. The solver therefore steps by the time the clip
//! plays at. The floor is at the model's feet.
use std::time::Instant;
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use console::{AnimationTime, DumpFacts};
use loose::Frame;
use crate::loose_parts::{Model, Wearing};
use crate::scene::{SceneContent, SceneModel, animation_seconds};
/// The solver on one body.
#[derive(Component)]
pub(crate) struct Simulated {
    wearing: Wearing,
    last: Option<f32>,
    stats: Stats,
}
#[derive(Debug, Default, Clone, Copy)]
struct Stats {
    frames: u64,
    substeps: u64,
    resets: u64,
    seconds: f64,
}
/// The solver set up on a scene's first model, once it is spawned.
fn start(
    mut commands: Commands,
    scene: Option<Res<SceneContent>>,
    added: Query<(Entity, &SceneModel), Added<SceneModel>>,
) {
    todo!()
}
/// One step of the solver on each body, by the time the clip plays at, and
/// the new turns of its loose bones.
fn solve(
    (
        time,
        held,
        slow,
    ): (Res<Time>, Res<AnimationTime>, Option<Res<crate::loose_view::Slow>>),
    mut bodies: Query<(&mut Simulated, &SceneModel, &Transform)>,
    mut transforms: Query<&mut Transform, Without<Simulated>>,
    mut facts: ResMut<DumpFacts>,
    wind: Option<Res<crate::wind::Wind>>,
) {
    todo!()
}
pub(crate) struct LooseSimPlugin;
impl Plugin for LooseSimPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
