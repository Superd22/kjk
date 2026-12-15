//! A module's rooms and placeables as their own data moves them
//! (`viewer::OwnFx`), and what their clips and MDLs key beyond places and
//! turns (`model_fx`): their meshes' alpha and self-illumination, and their
//! emitters' particles (Tatooine's blowing sand, Manaan's birds, the Star
//! Forge's captive Jedi held in their stasis fields, fire pits, steam
//! vents). The particles are drawn under the model's root, in its space,
//! so the room's culling (or a destroyed placeable's hiding) hides them
//! with it; a hidden model's go on being born and dying, but are not drawn.
//!
//! - A room's `animloop…` clips loop together from the scene's start, as
//!   reone's area plays every clip so named (looping, one over the other;
//!   Manaan's swoop track flies its birds by two of them). The
//!   `scriptloopNN` clip a script starts on it (`PlayRoomAnimation`, the
//!   snapshot's `AreaSound::rooms`, each room its own) loops from when it began, over them, in
//!   every module: Peragus's sparks and ship smoke, the Ravager's flames,
//!   the turret's skybox.
//! - A placeable plays the clip its look picks (`sim::look`, its
//!   `ObjectState::state`), as KOTOR's executable plays them (its
//!   `animations.2da` placeable rows): its look's own loop (`default`,
//!   `open`, `close`, `dead`, `on`, `off`, `animloopNN`); a look changed in
//!   play (a script's `PlayAnimation`, the captives drained, a container
//!   opened and closed, a placeable broken by blows) its way there once
//!   first (`way`: `off2on`, `on2off`, `close2open`, `open2close`, `die`),
//!   from the snapshot it changed in; a blow while it is closed (its
//!   `ObjectState::damage` grown) its `damage` once. A look its model has no
//!   loop for is not taken up; where the scene is built, `default` stands
//!   in. Its clips are found through its model's supermodel chain, as the
//!   executable finds them: a "Sitting" placeable (a creature's model, in
//!   `AnimationState` 3) loops its chain's `dead`, the seated pose.
//! - A creature's body (`Plays::Body`) is posed by the cast; the clips the
//!   cast plays on it (`BodyClips`) key its emitters and pass their
//!   `detonate` events from where the frame before left them: the welding
//!   droid's sparks under its `weld`, a war droid's under its `cdie` and
//!   `cdead`.
//!
//! The view's look only. Loops keep the animations' clock (`anim` holds
//! it, the particles with it). A placeable's loop and its changes keep
//! the sim's clock, from when the view first sees the placeable. The
//! particles' randomness is the view's own. A model's ground is not known
//! to its particles, so none bounce [verify].
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use asset_odyssey::anim::AnimationIr;
use bevy::camera::primitives::{Aabb, Frustum};
use bevy::camera::visibility::{NoAutoAabb, NoFrustumCulling};
use bevy::prelude::*;
use bevy::render::camera::MipBias;
use bevy::tasks::ComputeTaskPool;
use console::{AnimationTime, DumpDue, DumpFacts};
use sim::module::ObjectKind;
use sim::{Kind, look};
use crate::heat_haze::HeatHazeMaterial;
use crate::lifecycle_view::SceneCamera;
use crate::material::OdysseyMaterial;
use crate::model_fx::{self, Lit, Spray};
#[cfg(feature = "probes")]
use crate::probe_kit::{Checks, check, not_installed};
use crate::scene::{
    Animator, ModelAssets, SceneContent, SceneModel, Spawner, animation_seconds,
    game_to_bevy, unbound,
};
use crate::sim_host::PresentedSnapshot;
use crate::viewer::Plays;
/// The most a frame steps the particles: a long frame (a module loading)
/// does not throw them all at once.
const STEP_MAX: f32 = 0.25;
/// How far (metres) past its particles' box an emitter is still drawn.
const CULL_MARGIN: f32 = 0.25;
pub struct OwnFxPlugin;
/// Where the rooms and placeables are posed by their clips: after the play
/// view, before the minigame's view.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Posed;
/// Where their particles are drawn: after the minigame's camera is placed,
/// before the transforms are propagated.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Drawn;
/// The clips each creature body plays this frame and how far into each
/// (seconds), by its model's index: written by the cast for the bodies it
/// poses, read for their emitters (`Plays::Body`).
#[derive(Resource, Default)]
pub struct BodyClips(pub BTreeMap<usize, Vec<(Arc<AnimationIr>, f32)>>);
/// Scene model indices posed by a staged cutscene's stunt clips this frame
/// (`play_view::stage_stunts`), so `own_fx::pose` does not overwrite their
/// nodes with their default placeable clips.
#[derive(Resource, Default)]
pub struct StagedModels(pub BTreeSet<usize>);
impl Plugin for OwnFxPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
/// An emitter keyed this frame, to be stepped and laid out: its model's
/// effects, its node's place and the camera's axes there, whether a clip
/// detonated it, where its model stands (none for a body, whose particles
/// are always drawn) and whether the model is shown; then whether the
/// camera sees its particles and the mesh they make.
struct Stepping<'a> {
    spray: &'a mut Spray,
    own: &'a crate::viewer::OwnFx,
    space: Mat4,
    facing: (Vec3, Vec3),
    view: Option<model_fx::QuadView>,
    detonated: bool,
    placed_at: Option<bevy::math::Affine3A>,
    shown: bool,
    seen: bool,
    bounds: Option<(Vec3, Vec3)>,
    laid: Option<model_fx::Laid>,
}
impl Stepping<'_> {
    /// `dt` seconds on; laid out unless out of `frustum`: particles out of
    /// the camera's view are neither laid out nor sent to the GPU, go on
    /// living, and are drawn again once the view takes them in.
    fn step(&mut self, dt: f32, frustum: Option<&Frustum>) {
        todo!()
    }
}
/// The scene's models that move of themselves, which of its `own_fx` were
/// bound, the next emitter's seed, the clock they were last shown at
/// and how far it went since the frame before. The sim's clock (`sim_ms`)
/// is kept too, for the clips that play on it: a pause stops them, and
/// their `detonate` events with them.
#[derive(Resource)]
struct Movers {
    movers: Vec<Mover>,
    bound: BTreeSet<usize>,
    seed: u32,
    seconds: Option<f32>,
    dt: f32,
    sim_ms: Option<f64>,
}
impl Default for Movers {
    fn default() -> Movers {
        todo!()
    }
}
/// A room, placeable or creature's body spawned: which of the scene's
/// `own_fx`, its root and node entities, its clips bound to its nodes (by
/// lowercase name, those that move any), the clips playing this frame, a
/// body's clips' moments the frame before, its animated meshes once found,
/// its emitters, and a placeable's look.
struct Mover {
    fx: usize,
    root: Entity,
    nodes: Vec<Entity>,
    animators: BTreeMap<String, Animator>,
    /// Each clip playing this frame, with its moment, how long ago it began,
    /// and how far the clock it plays on went since the frame before. A
    /// loop that has come round began longer ago than its moment.
    moments: Vec<(Arc<AnimationIr>, f32, f32, f32)>,
    names: Vec<String>,
    was: Vec<(Arc<AnimationIr>, f32)>,
    spaces: Vec<Mat4>,
    /// Its model's light nodes' names, lowercase (a body's lights).
    light_nodes: Vec<String>,
    lit: Option<Vec<Lit>>,
    sprays: Vec<Spray>,
    look: Option<Look>,
    last_pose_hash: Option<u64>,
}
/// What a placeable shows as the sim has it: whether a snapshot was seen
/// yet, its look, the loop it holds and the clip on its way there, since
/// when (sim ms; `None` where no sim runs), and the hit points it had lost
/// and when it last lost some.
#[derive(Debug, Default)]
struct Look {
    seen: bool,
    state: u8,
    held: Option<Arc<AnimationIr>>,
    way: Option<Arc<AnimationIr>>,
    since: Option<f64>,
    damage: u16,
    hit: Option<f64>,
}
/// The clip a placeable plays from look `from` on its way to `to`, as the
/// executable picks it: to open always `close2open`, to closed only from
/// open, back to its default the way it came, none to a loop.
fn way(from: u8, to: u8) -> Option<&'static str> {
    todo!()
}
/// Every clip a placeable's looks play: each look's loop, the ways between
/// them, and a blow's `damage`.
pub(crate) fn look_clips() -> impl Iterator<Item = String> {
    let looks: Vec<u8> = [
        look::DEFAULT,
        look::OPEN,
        look::CLOSED,
        look::DEAD,
        look::ON,
        look::OFF,
    ]
        .into_iter()
        .chain((0..10).map(|n| look::ANIMLOOP + n))
        .collect();
    let ways: BTreeSet<&str> = (looks.iter())
        .flat_map(|&from| looks.iter().filter_map(move |&to| way(from, to)))
        .chain(["damage"])
        .collect();
    (looks.into_iter().map(look::clip_name)).chain(ways.into_iter().map(String::from))
}
impl Look {
    /// The look it is placed with where no sim runs (`kjk module`). Its
    /// loop keeps the animations' clock.
    fn place(&mut self, state: u8, clips: &BTreeMap<String, Arc<AnimationIr>>) {
        todo!()
    }
    /// What the snapshot of `at` (sim ms) says of it: its look and the hit
    /// points it lost. The first snapshot places it. Its loop starts at its
    /// first key from that snapshot, with no way there. This holds after a
    /// load too. A later look its model has no loop for is not taken up. A
    /// change plays its way there first.
    fn see(
        &mut self,
        (state, damage): (u8, u16),
        clips: &BTreeMap<String, Arc<AnimationIr>>,
        at: f64,
    ) -> bool {
        todo!()
    }
    /// The clip it plays, as `Mover::moments` holds it. `now` is the sim's
    /// time in ms and `sim_dt` its step. `seconds` is the animations' clock
    /// and `dt` its step. It plays its way to its look once. While it is
    /// closed, it plays a blow's `damage` once, as the executable does. Then
    /// it plays its look's loop. The loop starts at its first key once the way there has
    /// played, as the executable starts every new animation; Korriban's last
    /// Star Map times its closing to the end of its reveal (issue 1167). A
    /// look placed where no sim runs keeps the animations' clock.
    fn playing(
        &self,
        clips: &BTreeMap<String, Arc<AnimationIr>>,
        (now, sim_dt): (f64, f32),
        (seconds, dt): (f32, f32),
    ) -> Option<(Arc<AnimationIr>, f32, f32, f32)> {
        todo!()
    }
    /// A blow's `damage` clip at its end, once the placeable has taken a
    /// blow: what its emitters are keyed by before the clip it plays now. A
    /// blow's `damage` turns a footlocker's sparks up and back down by its
    /// end. A blow that breaks the footlocker open cuts the clip short, and
    /// its sparks stayed at the rate they had then, falling for good.
    fn after_damage(
        &self,
        clips: &BTreeMap<String, Arc<AnimationIr>>,
    ) -> Option<(Arc<AnimationIr>, f32)> {
        todo!()
    }
}
/// Binds each model's clips and spawns its emitters' sprays once its
/// model is spawned: a new scene's from its start, a placeable made in
/// play (`made`, which adds to the scene's `own_fx` unnoticed) as it
/// comes; one whose model left the scene is dropped.
fn bind(
    scene: Res<SceneContent>,
    models: Query<(Entity, &SceneModel)>,
    mut movers: ResMut<Movers>,
    mut assets: ModelAssets,
    mut hazes: ResMut<Assets<HeatHazeMaterial>>,
    mut commands: Commands,
) {
    todo!()
}
/// Each placeable's look as the presented snapshot has it; as placed
/// where no sim runs (`kjk module`).
fn look(
    scene: Res<SceneContent>,
    presented: Option<Res<PresentedSnapshot>>,
    mut movers: ResMut<Movers>,
    mut pose_epoch: Option<ResMut<crate::shadows::PlaceablePoseEpoch>>,
) {
    todo!()
}
/// The materials `pose` keys, their slots and what scrolls and flips.
type PoseMaterials<'w> = (
    ResMut<'w, Assets<OdysseyMaterial>>,
    Option<ResMut<'w, crate::material::Animated>>,
    Option<ResMut<'w, crate::scene::AnimatedMaterials>>,
);
/// Poses each model by the clips it plays this frame and keys its meshes'
/// alpha and self-illumination.
#[allow(clippy::too_many_arguments)]
fn pose(
    (time, held): (Res<Time>, Res<AnimationTime>),
    scene: Res<SceneContent>,
    (
        presented,
        bodies,
        staged,
    ): (Option<Res<PresentedSnapshot>>, Res<BodyClips>, Res<StagedModels>),
    mut movers: ResMut<Movers>,
    mut transforms: Query<&mut Transform>,
    (
        children,
        mut mesh_materials,
    ): (Query<&Children>, Query<&mut MeshMaterial3d<OdysseyMaterial>>),
    (mut materials, mut animated, mut moving): PoseMaterials,
    mut pose_epoch: Option<ResMut<crate::shadows::PlaceablePoseEpoch>>,
) {
    todo!()
}
type DrawVisuals<'w> = (
    Option<Res<'w, crate::rolloff::LightingMode>>,
    Option<Res<'w, crate::visual_settings::VisualSettings>>,
    ResMut<'w, DumpFacts>,
    Res<'w, DumpDue>,
);
/// Keys each model's emitters by the clips it plays, steps their particles
/// and draws a shown model's, facing the camera as placed.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn draw(
    (scene, room_light): (Res<SceneContent>, crate::particle_light::ParticleLight),
    mut movers: ResMut<Movers>,
    (transforms, globals): (Query<&Transform>, Query<&GlobalTransform>),
    cameras: Query<
        (Entity, &Projection, Option<&Camera>, Option<&MipBias>),
        SceneCamera,
    >,
    mut visibility: Query<
        (
            &mut Visibility,
            Option<&mut crate::legacy_blend::DynamicLegacyBounds>,
            Option<&mut Aabb>,
            Has<NoFrustumCulling>,
            Has<NoAutoAabb>,
        ),
    >,
    mut commands: Commands,
    (
        mut stores,
        mut body_lights,
    ): (model_fx::SprayStores, ResMut<crate::scene::BodyLights>),
    (lighting, visual, mut facts, dump_due): DrawVisuals<'_>,
) {
    todo!()
}
/// The room that plays a script's clip, and its number: Peragus's
/// `103pert`, whose `scriptloop01` keys its three puffs' birth rate (none
/// at rest).
#[cfg(feature = "probes")]
const SCRIPTED_ROOM: (&str, &str, u8) = ("103per", "103pert", 1);
/// A script's room clip played in a module's scene, and when a placeable's
/// loop starts.
#[cfg(feature = "probes")]
pub fn probes() -> Checks {
    todo!()
}
/// A placeable's loop starts at its first key when its look changes in
/// play, once the way there has played, and not at the animations' clock
/// (issue 1167). A placeable whose look was already set when the scene was
/// built, after a load too, starts its loop at its first key when the view
/// first sees it. Only a placeable placed where no sim runs keeps the
/// animations' clock. The clips are made up: a 10 s `off2on`, a 3 s `on`
/// and a 40 s `animloop06`, read with the animations' clock at 123 s.
#[cfg(feature = "probes")]
fn loop_start_probe() -> Result<String, String> {
    todo!()
}
/// TSL's `103per` with its rooms and placeables spawned and the sim saying
/// a script plays `scriptloop01` on `103pert` from 0 ms: stepped 2 s at
/// 0.1 s (the sim's clock with it), the room plays the clip and its puffs
/// have particles.
#[cfg(feature = "probes")]
fn script_room_clip_probe() -> Result<String, String> {
    todo!()
}
/// Light `light` of a body, room, or placeable (its node `node`, lowercase,
/// in `fx`'s model) where `at` (game space, the node's transform) puts it, its
/// colour, radius and multiplier as the last of the clips playing (`playing`,
/// by lowercase name and moment) to key each leaves it, else at rest: the
/// welding droid's `auroralight01` flickering under `weld` or a room's
/// flickering `animloop` lights.
fn body_light(
    (fx, node): (&model_fx::ModelFx, &str),
    light: &asset_odyssey::model::LightIr,
    playing: &[(&str, f32)],
    at: Mat4,
    lit_rooms: bool,
) -> crate::material::GpuLight {
    todo!()
}
