//! The seats' remote droids drawn (`docs/superpowers/specs/2026-10-29-remote-droid-design.md`):
//!
//! - **Its model**: TSL's remote (Bao-Dur's, `p_remote.utc`), the model of
//!   the `appearance.2da` row labelled `Droid_SensorBall` in TSL's data (K2
//!   is required), found by label, not by number. It hovers where the sim
//!   has it, bobbing a little, turned to its seat's view (yaw and pitch);
//!   the own seat's where the view shows it (`play_view::OwnRemote`, its
//!   predictions), so it and the camera move together. Not drawn while it
//!   waits out a hold (`Remote::hidden`).
//! - **Its kit**: a press is seen as a button's ready time moving on
//!   (`Remote::ready_ms`), drawn with KOTOR's own: the shock bolt as the
//!   ion blaster's bolt (its tracer and shot sound, `blaster_view`) from
//!   the droid to where it stopped (`Remote::bolt_to`), with the blaster's
//!   sparks there; the Sonic Blast as the sonic grenade's blast
//!   (`VFX_FNF_GRENADE_SONIC`, `script_fx`) at the droid; the stim dart as
//!   `gui_inject`, its patient showing the medpac's heal (the sim's visual
//!   event).
//!
//! Its camera is `play_view`'s (`cast::remote_in`); its buttons are the HUD's
//! (`hud`).
use std::collections::BTreeMap;
use std::sync::Arc;
use bevy::prelude::*;
use bevy::tasks::AsyncComputeTaskPool;
use sim::Seat;
use sim::remote::{KIT_BOLT, KIT_DART, KIT_SONIC, Remote};
use crate::blaster_view::{BlasterShots, Tracer};
use crate::fx_model::{Spawned, Spawning};
use crate::heat_haze::HeatHazeMaterial;
use crate::play_view::OwnRemote;
use crate::scene::{ModelAssets, SceneContent, SceneRoot, Spawner};
use crate::script_fx::{HookVisual, HookVisuals, Loaded, Place, Read};
use crate::sim_host::{OwnSeat, PresentedSnapshot, SceneSwap, view_ms};
use crate::sound::{Cue, Cues};
use crate::weapon_sounds::WeaponSounds;
const UNIT: f32 = collision::UNIT;
/// The droid's box, middle to side (metres): the model's lowest point sits
/// this far under the droid's place.
const HALF_SIZE_M: f32 = rules::remote::flight::HALF_SIZE_M;
/// TSL's remote's `appearance.2da` label.
pub const APPEARANCE: &str = "Droid_SensorBall";
/// How far it bobs (metres) and how often (bobs a second).
const BOB_M: f32 = 0.05;
const BOBS: f32 = 0.6;
/// The ion blaster's `baseitems.2da` row: the shock bolt is its bolt.
const ION_BLASTER: u16 = 15;
/// `visualeffects.2da`'s sonic grenade blast (`VFX_FNF_GRENADE_SONIC`),
/// and the blaster's sparks where a bolt stops (`VFX_COM_SPARKS_BLASTER`).
const SONIC_BLAST: u16 = 3007;
const SPARKS: u16 = 4033;
/// The stim dart's sound (a KOTOR resref, read with `power_fx`'s).
const DART_SOUND: &str = "k1/gui_inject";
pub struct RemoteViewPlugin;
impl Plugin for RemoteViewPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
/// The droids drawn, their model, and each seat's kit as last seen.
#[derive(Resource, Default)]
pub struct RemoteView {
    generation: u32,
    model: Option<Loaded<Read>>,
    live: BTreeMap<Seat, Spawned>,
    ready: BTreeMap<Seat, [u64; 3]>,
}
/// TSL's remote and its textures, from TSL's own data.
fn read_remote() -> Read {
    todo!()
}
/// Where `remote` is drawn (metres), `since_ms` past its snapshot: ahead
/// along its way.
fn drawn_at(remote: &Remote, since_ms: f32) -> Vec3 {
    todo!()
}
/// `remote`'s place (metres) bobbing at `ms`.
fn bobbed(remote: &Remote, ms: f32) -> Vec3 {
    todo!()
}
/// Where the kit's presses go: their sounds, the bolt's tracer, the
/// effects at a place; and the blasters' table.
type Kit<'w> = (
    ResMut<'w, Cues>,
    ResMut<'w, BlasterShots>,
    Option<ResMut<'w, HookVisuals>>,
    Option<Res<'w, WeaponSounds>>,
);
#[allow(clippy::too_many_arguments)]
fn draw(
    mut view: ResMut<RemoteView>,
    presented: Res<PresentedSnapshot>,
    swap: Res<SceneSwap>,
    scene: Res<SceneContent>,
    roots: Query<Entity, With<SceneRoot>>,
    (mut assets, mut hazes): (ModelAssets, ResMut<Assets<HeatHazeMaterial>>),
    mut transforms: Query<&mut Transform>,
    mut visibility: Query<&mut Visibility>,
    seen: Query<&InheritedVisibility>,
    (own_seat, own_remote): (Option<Res<OwnSeat>>, Res<OwnRemote>),
    (mut cues, mut shots, mut hooks, kotor): Kit,
    (mut facts, dump_due): (ResMut<console::DumpFacts>, Res<console::DumpDue>),
    mut commands: Commands,
) {
    todo!()
}
