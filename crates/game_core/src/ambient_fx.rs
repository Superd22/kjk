//! Jedi Academy's ambient effects that a mod places in an area
//! (`level_data::area::Effect`): smoke, steam, sparks, fire, dust. Each is
//! played again and again where it stands, every `every` seconds, as Jedi
//! Academy's `fx_runner` entity plays its effect.
//!
//! - **In play** each effect asks `combat_fx` to play it (`Bursts`), which
//!   draws its particles, plays its sounds and runs the effects it runs.
//!   An effect farther than `REACH` from the camera waits, as one that Jedi
//!   Academy's client does not see is not drawn. `combat_fx` reads the
//!   effect files when play starts (`names`).
//! - **In kjk Studio** the effects are laid out once for a loop of
//!   `PREVIEW_MS` (`preview`), played at the same pace, and the scene draws
//!   the loop again and again (`scene_fx`). Each play is also laid out one
//!   loop earlier, so the particles alive when the loop starts again are
//!   still there. The preview plays no sound.
use std::collections::{BTreeMap, BTreeSet};
use asset_ja::fx::{self, Rng, Spawned};
use bevy::prelude::*;
use level_data::area::Effect as AreaEffect;
use crate::combat_fx::{Burst, Bursts, FightDrawn};
use crate::level_data::LevelData;
use crate::scene::SceneContent;
use crate::sim_host::{PresentedSnapshot, SceneSwap};
use crate::viewer::{Effect, Effects, LoadedScene};
use crate::viewer_ja::Files;
const UNIT: f32 = asset_ja::UNIT;
/// The length of the editor's loop of the effects (milliseconds).
pub const PREVIEW_MS: f32 = 4000.0;
/// How far from the camera an effect plays (metres).
pub const REACH: f32 = 60.0;
/// How many effects one effect's runners may play in turn, in the editor's
/// preview (`combat_fx` counts its own).
const RUNNER_DEPTH: usize = 3;
/// A client frame of the editor's loop (milliseconds).
const FRAME_MS: f32 = 1000.0 / 60.0;
/// An effect behind by more than this (milliseconds), as after a load or a
/// pause, plays once now and goes on from there.
const MOST_BEHIND_MS: f32 = 2000.0;
/// The name each effect file is played by, each once, as text that lives
/// as long as the program: `combat_fx` keys its effects so.
static NAMES: std::sync::Mutex<BTreeMap<String, &'static str>> = std::sync::Mutex::new(
    BTreeMap::new(),
);
/// `name` as text that lives as long as the program (`NAMES`).
fn kept(name: &str) -> &'static str {
    todo!()
}
/// The effects `level_data` places in any area, by the names `combat_fx`
/// plays them by: it reads them when play starts.
pub fn names(level_data: Option<&LevelData>) -> Vec<&'static str> {
    todo!()
}
/// The axis an effect plays along: forward, then its two sides (game
/// space).
fn axis_of(effect: &AreaEffect) -> [Vec3; 3] {
    todo!()
}
/// The game's generator for the `play`th play of the effect at `at`.
fn seed(at: [f32; 3], play: i64) -> Rng {
    todo!()
}
/// Lays out `effects` in `scene` for kjk Studio's view: each one played every
/// `every` seconds over a loop of `PREVIEW_MS`, and once more a loop earlier,
/// so the loop goes round without a seam. The effect files and the effects
/// their runners play are read from Jedi Academy (`files`), with their
/// shaders' textures. What does not read goes to `notes`.
pub fn preview(
    files: &Files,
    effects: &[AreaEffect],
    scene: &mut LoadedScene,
    notes: &mut Vec<String>,
) {
    todo!()
}
pub struct AmbientFxPlugin;
impl Plugin for AmbientFxPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
/// When each effect of the scene plays next (the view's milliseconds), and
/// the scene it is of.
#[derive(Resource, Default)]
struct Paced {
    generation: Option<u32>,
    next: Vec<Option<f32>>,
    /// The name each effect is played by (`kept`), looked up once when
    /// the scene is taken. Each play then needs no name made and no look
    /// in `NAMES`.
    names: Vec<&'static str>,
}
/// Asks `combat_fx` to play each of the scene's ambient effects
/// (`LoadedScene::ambient_effects`) whose time has come, while the camera is
/// within `REACH` of it.
fn play(
    presented: Res<PresentedSnapshot>,
    swap: Option<Res<SceneSwap>>,
    scene: Option<Res<SceneContent>>,
    cameras: Query<&GlobalTransform, crate::lifecycle_view::SceneCamera>,
    mut paced: ResMut<Paced>,
    mut bursts: ResMut<Bursts>,
) {
    todo!()
}
