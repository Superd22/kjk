//! Draws the sim (`kjk sim view`) from `PresentedSnapshot` alone: a box per
//! entity over the arena floor, blended between the last two ticks. The
//! authority world is private to `sim_host`, so this module draws exactly
//! what a client that only receives snapshots could draw.
use std::collections::HashMap;
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use console::CaptureTarget;
use sim::{Kind, SimId};
use crate::sim_host::PresentedSnapshot;
/// Half the arena's side, metres (the sim bounces entities off it).
const ARENA: f32 = 20.0;
const BOX: f32 = 0.8;
pub struct SimViewPlugin;
impl Plugin for SimViewPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
#[derive(Component)]
struct SimCamera;
/// The box drawn for a sim entity.
#[derive(Component)]
struct Drawn(SimId);
#[derive(Resource)]
struct Look {
    cube: Handle<Mesh>,
    seats: Vec<Handle<StandardMaterial>>,
    wanderer: Handle<StandardMaterial>,
}
/// One box per entity in the presented snapshot: moved, added or removed.
fn draw(
    presented: Res<PresentedSnapshot>,
    look: Res<Look>,
    mut drawn: Query<(Entity, &Drawn, &mut Transform)>,
    mut commands: Commands,
) {
    todo!()
}
