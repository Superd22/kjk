//! The render pipelines a scene draws with, compiled while it comes up
//! (behind the loading screen, or in a run's first frames) rather than when
//! each is first drawn. Bevy compiles a pipeline the first frame something
//! that needs it is in view, and on macOS it does so on the render thread
//! (its asynchronous path is off there): tens of milliseconds each on a
//! cold shader cache, a hitch when a saber, an effect or a room first shows
//! mid-play.
//!
//! A mesh's pipeline follows from its material (its specialization key),
//! its vertex layout and the view. So when a scene is spawned, stand-ins
//! are drawn only for the exact `(MaterialSpec, MeshLayout)` pairs the scene's
//! meshes actually use (plus any shells/motion-proxy twins), scaled to nothing
//! so they cover no pixel. Pairs already warmed in this process for the
//! active camera pipeline key (`WarmedSet`) are skipped cleanly in 0 ms.
//!
//! The full-screen passes (the tonemapping, the reflections, the
//! volumetrics, the ambient occlusion, the ray-traced lighting and the
//! others) look up their pipelines through `Compiled::render` and
//! `Compiled::compute`. A pass that finds its pipeline still compiling skips
//! its work for that frame, and it is counted. While any pass is counted,
//! the loading screen keeps the scene hidden (`Compiled::passes_ready`), so
//! a new area never first shows without its tonemapping or its lighting.
//!
//! Exact `(MaterialSpec, MeshLayout)` pairs seen in scenes or spawned
//! mid-play (`learn`) are remembered in the store (`warmup/pairs`), and a
//! run whose session loads behind its loading screen (`kjk play`) draws
//! those first while it loads (`prewarm`), through a camera carrying the
//! same features as the scene's: the scene's own warm-up then finds them
//! already compiled. An area change during play does the same while the
//! next module is planned (`prewarm_install`).
use std::sync::atomic::{AtomicU8, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;
use bevy::asset::RenderAssetUsages;
use bevy::camera::RenderTarget;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::ecs::system::SystemParam;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::mesh::{
    Indices, MeshVertexAttribute, MeshVertexAttributeId, PrimitiveTopology,
    VertexAttributeValues, VertexFormat,
};
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use bevy::render::render_resource::{
    CachedComputePipelineId, CachedPipelineState, CachedRenderPipelineId,
    ComputePipeline, PipelineCache, PipelineDescriptor, RenderPipeline,
};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::shader::ShaderCacheError;
use crate::glow_shell::GlowMaterial;
use crate::grass::{GrassMaterial, GrassParams};
use crate::heat_haze::HeatHazeMaterial;
use crate::material::{OdysseyMaterial, Surface, WarmupSpec};
use crate::rain_fall::RainMaterial;
use crate::rain_runoff::RunoffMaterial;
use crate::scene_fx::RefractionMaterial;
use crate::ui_material::{UiMaterial, UiParams};
pub struct WarmupPlugin;
impl Plugin for WarmupPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
/// A layer only the stand-ins are on, besides the scene's own. While the
/// loading screen waits for a new area's warm-up, the scene's cameras see
/// this layer alone, so they draw the stand-ins and nothing of the area
/// (`lifecycle_view::hold_scene`).
pub(crate) const LAYER: usize = 12;
/// The log's message for a pipeline compiled after a warm-up, which the
/// bench looks for.
pub const LATE_PIPELINE: &str = "a pipeline compiled after the warm-up";
/// `Counts::stage`, after 0 (no warm-up yet): one under way, one done.
const WARMING: u8 = 1;
const WARM: u8 = 2;
/// What the render world has compiled, shared with the main world.
#[derive(Resource, Clone, Default)]
pub(crate) struct Compiled(Arc<Counts>);
#[derive(Default)]
struct Counts {
    /// Render frames seen.
    frames: AtomicU64,
    /// Pipelines compiled so far.
    ready: AtomicUsize,
    /// Pipelines still queued or compiling (not `Ok` and not stuck).
    waiting: AtomicUsize,
    /// Render frames in a row that compiled nothing and left nothing
    /// waiting.
    quiet: AtomicU64,
    stage: AtomicU8,
    /// Pipelines compiled after a warm-up finished.
    late: AtomicU64,
    /// How many times in this render frame a pass found a pipeline it draws
    /// with still compiling.
    asked: AtomicUsize,
    /// Render frames in a row in which no pass found its pipeline still
    /// compiling.
    passes_ready: AtomicU64,
    /// The pipelines (by their place in the cache) that a pass found had
    /// failed to compile, so that each is logged once.
    failed: Mutex<Vec<usize>>,
    /// The pipelines (by their place in the cache) that `watch` declared stuck,
    /// so `Compiled::ask` stops counting them as pending.
    stuck: Mutex<std::collections::HashSet<usize>>,
}
impl Compiled {
    /// Whether every pipeline the passes draw with is compiled or has
    /// failed: in the last two render frames no pass found one still
    /// compiling. On macOS a pipeline is compiled the frame it is asked
    /// for, so this is true at once there.
    pub(crate) fn passes_ready(&self) -> bool {
        todo!()
    }
    /// A render world in which no pass waits for its pipeline, for probes.
    #[cfg(feature = "probes")]
    pub(crate) fn passes_compiled() -> Compiled {
        todo!()
    }
    /// A render pipeline a pass draws with this frame, once it is compiled.
    /// While it compiles the pass skips its work and the scene waits for
    /// it (`passes_ready`).
    pub(crate) fn render<'a>(
        &self,
        cache: &'a PipelineCache,
        id: CachedRenderPipelineId,
    ) -> Option<&'a RenderPipeline> {
        todo!()
    }
    /// A compute pipeline a pass dispatches this frame, as `render`.
    pub(crate) fn compute<'a>(
        &self,
        cache: &'a PipelineCache,
        id: CachedComputePipelineId,
    ) -> Option<&'a ComputePipeline> {
        todo!()
    }
    /// Counts the pipeline at `n` in the cache when it is still compiling,
    /// or waiting for its shader, which Bevy loads and tries again. A
    /// pipeline that failed counts as finished, so it never holds the
    /// loading screen up. It is logged once.
    fn ask(&self, cache: &PipelineCache, n: usize, state: &CachedPipelineState) {
        todo!()
    }
    /// How many render frames the render world has drawn.
    pub(crate) fn frames(&self) -> u64 {
        todo!()
    }
    /// How many pipelines are currently queued or compiling.
    pub(crate) fn waiting(&self) -> usize {
        todo!()
    }
    /// Whether the render world has compiled every pipeline it was given:
    /// the last two render frames compiled nothing and left nothing
    /// waiting.
    pub(crate) fn quiet(&self) -> bool {
        todo!()
    }
    /// Whether the render world compiled nothing and left nothing waiting on
    /// the latest render frame.
    pub(crate) fn quiet_now(&self) -> bool {
        todo!()
    }
}
/// Active module name used to key persisted `(MaterialSpec, MeshLayout)` pairs.
#[derive(Resource, Default, Clone)]
pub(crate) struct WarmupModule(pub Option<String>);
/// The module whose pairs a scene's meshes are remembered under. A play
/// scene is named after its bodies and its module ("play pmbal in
/// end_m01aa", `play::compose`), but the loading screen's pre-warm knows only
/// the module (`kjk play --stage end_m01aa`). Both must use the same key, or
/// the pre-warm never finds what the scenes remembered.
pub(crate) fn module_of(scene: &str) -> String {
    todo!()
}
/// Pairs already warmed in this process for the current camera pipeline key.
#[derive(Resource, Default)]
pub(crate) struct WarmedSet {
    camera_key: Option<crate::scene::CameraPipelineKey>,
    lines: HashSet<String>,
    scene_warmed: bool,
}
/// The stand-ins being drawn, and the render frame and compiled count when
/// they were spawned.
#[derive(Resource)]
pub(crate) struct Warmup {
    stand_ins: Vec<Entity>,
    started: Instant,
    frame: u64,
    ready: usize,
    /// The phase it is for the launch's times, and whether it is the
    /// scene's own (the pre-warm's is not).
    phase: &'static str,
    scene: bool,
    camera_key: crate::scene::CameraPipelineKey,
    lines: Vec<String>,
    /// The module whose remembered pairs a pre-warm draws. The main menu
    /// pre-warms the last-played module, which may not be the one the
    /// player then loads.
    module: Option<String>,
}
impl Warmup {
    fn begin(
        compiled: &Compiled,
        stand_ins: Vec<Entity>,
        phase: &'static str,
        scene: bool,
        camera_key: crate::scene::CameraPipelineKey,
        lines: Vec<String>,
    ) -> Warmup {
        todo!()
    }
}
/// A mesh entity's mesh, skin and layers.
type MeshData = (
    &'static Mesh3d,
    Option<&'static SkinnedMesh>,
    Option<&'static RenderLayers>,
);
/// A mesh and its skin, standing for every mesh of its vertex layout.
type Sample = (Handle<Mesh>, Option<SkinnedMesh>);
/// The assets the stand-ins' materials go into.
#[derive(SystemParam)]
pub(crate) struct WarmMaterials<'w> {
    odyssey: ResMut<'w, Assets<OdysseyMaterial>>,
    refraction: ResMut<'w, Assets<RefractionMaterial>>,
    grass: ResMut<'w, Assets<GrassMaterial>>,
    glow: ResMut<'w, Assets<GlowMaterial>>,
    capsule: ResMut<'w, Assets<crate::saber_capsule::CapsuleMaterial>>,
    heat_haze: Option<ResMut<'w, Assets<HeatHazeMaterial>>>,
    rain: Option<ResMut<'w, Assets<RainMaterial>>>,
    runoff: Option<ResMut<'w, Assets<RunoffMaterial>>>,
    /// None in a run without the game's screens (`kjk view`, `kjk module`).
    ui: Option<ResMut<'w, Assets<UiMaterial>>>,
}
fn canonical_surface(surface: Surface) -> Surface {
    todo!()
}
/// How many flags an `odyssey` pair line has between its surface and its
/// shape. Each flag is written as 0 or 1.
const ODYSSEY_FLAGS: usize = 21;
/// A `WarmupSpec`'s flags, in the order an `odyssey` pair line writes them.
fn odyssey_flags(spec: WarmupSpec) -> [bool; ODYSSEY_FLAGS] {
    todo!()
}
/// The `WarmupSpec` of a surface with the flags `odyssey_flags` lists.
fn odyssey_spec(surface: Surface, flags: [bool; ODYSSEY_FLAGS]) -> WarmupSpec {
    todo!()
}
fn format_odyssey_pair(spec: WarmupSpec, shape: &str) -> String {
    todo!()
}
fn parse_bool_flag(word: &str) -> Option<bool> {
    todo!()
}
#[derive(Component)]
pub(crate) struct StandIn;
fn spawn_one_stand_in<M: Material>(
    commands: &mut Commands,
    (mesh, skin): &Sample,
    material: Handle<M>,
) -> Entity {
    todo!()
}
fn spawn_pair_stand_ins(
    commands: &mut Commands,
    pairs: &[String],
    include_ui: bool,
    meshes: &mut Assets<Mesh>,
    bindposes: &mut Assets<SkinnedMeshInverseBindposes>,
    materials: &mut WarmMaterials,
) -> Vec<Entity> {
    todo!()
}
type OdysseyEntity<'w, 's, F> = Query<
    'w,
    's,
    (
        &'static Mesh3d,
        &'static MeshMaterial3d<OdysseyMaterial>,
        Option<&'static SkinnedMesh>,
        Option<&'static RenderLayers>,
    ),
    F,
>;
type GlowEntity<'w, 's, F> = Query<
    'w,
    's,
    (
        &'static Mesh3d,
        &'static MeshMaterial3d<GlowMaterial>,
        Option<&'static SkinnedMesh>,
        Option<&'static RenderLayers>,
    ),
    F,
>;
/// The falling rain's and the runoff's meshes (its sheets' too), which a weather
/// area spawns before its warm-up (`atmosphere::spawn_atmosphere`,
/// `rain_runoff::spawn_runoff`).
type RainEntity<'w, 's> = Query<
    'w,
    's,
    (MeshData, Option<&'static MeshMaterial3d<RunoffMaterial>>),
    (
        Or<(With<MeshMaterial3d<RainMaterial>>, With<MeshMaterial3d<RunoffMaterial>>)>,
        Without<StandIn>,
    ),
>;
/// The pair lines of the rain's materials (`RainEntity`): `rain`, `runoff`
/// or `sheet` (`RunoffMaterial::sheet`), then the mesh's shape.
fn rain_pairs(
    read: (&Assets<Mesh>, &Shapes),
    runoff_assets: Option<&Assets<RunoffMaterial>>,
    rainy: &RainEntity,
) -> Vec<String> {
    todo!()
}
fn collect_pairs<'a>(
    read: (&Assets<Mesh>, &Shapes),
    odyssey_assets: &Assets<OdysseyMaterial>,
    glow_assets: &Assets<GlowMaterial>,
    odyssey: impl Iterator<
        Item = (
            &'a Mesh3d,
            &'a MeshMaterial3d<OdysseyMaterial>,
            Option<&'a SkinnedMesh>,
            Option<&'a RenderLayers>,
        ),
    >,
    glow: impl Iterator<
        Item = (
            &'a Mesh3d,
            &'a MeshMaterial3d<GlowMaterial>,
            Option<&'a SkinnedMesh>,
            Option<&'a RenderLayers>,
        ),
    >,
    refracting: impl Iterator<
        Item = (&'a Mesh3d, Option<&'a SkinnedMesh>, Option<&'a RenderLayers>),
    >,
    grassy: impl Iterator<
        Item = (&'a Mesh3d, Option<&'a SkinnedMesh>, Option<&'a RenderLayers>),
    >,
) -> Vec<String> {
    todo!()
}
/// Spawns stand-ins only for the exact `(MaterialSpec, MeshLayout)` pairs the
/// spawned scene uses (or skips in 0 ms when already warm in `WarmedSet`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn start(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    mut materials: WarmMaterials,
    odyssey: OdysseyEntity<Without<StandIn>>,
    glow: GlowEntity<Without<StandIn>>,
    refracting: Query<
        MeshData,
        (With<MeshMaterial3d<RefractionMaterial>>, Without<StandIn>),
    >,
    grassy: Query<MeshData, (With<MeshMaterial3d<GrassMaterial>>, Without<StandIn>)>,
    rainy: RainEntity,
    previous: Option<ResMut<Warmup>>,
    mut queue: Option<ResMut<PrewarmQueue>>,
    compiled: Option<Res<Compiled>>,
    shapes: Option<Res<Shapes>>,
    features: crate::scene::SceneCameraFeatures,
    warmed: Res<WarmedSet>,
    module: Option<Res<WarmupModule>>,
) {
    todo!()
}
/// Takes the pairs that `pairs` does not use out of a running pre-warm's
/// queue, and out of the pairs it will count as warm. The pre-warm was for
/// another module, and without this the loading screen would also wait for
/// that module's pairs.
fn drop_unused_pairs(
    pairs: &[String],
    prewarm: &mut Warmup,
    queue: Option<&mut PrewarmQueue>,
) {
    todo!()
}
/// The stand-ins go once the render world has drawn them and gone quiet.
/// With `KJK_LOAD_PACE_OPT` on (the default), that is 2 frames after they
/// were spawned, once a frame compiled nothing and left nothing waiting.
/// With it off, it is 4 frames after, once 2 such frames have passed. A
/// material or shader that is not ready yet holds its pipeline back a frame
/// or more, and the render world counts that pipeline as waiting.
fn finish(
    mut commands: Commands,
    warmup: Res<Warmup>,
    compiled: Res<Compiled>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut warmed: ResMut<WarmedSet>,
    queue: Option<Res<PrewarmQueue>>,
    disk_cache: Option<Res<crate::pipeline_disk_cache::SharedPipelineCache>>,
) {
    todo!()
}
/// Seconds with nothing compiled after which a pipeline still compiling
/// counts as stuck. Cold driver caches with checked shaders can pause >10 s
/// before completing a large batch of mesh/post-process pipelines.
const STUCK_COMPILING: f32 = 30.0;
/// The same for a pipeline waiting for its shader to load, which Bevy
/// tries again every frame for ever when the shader never loads.
const STUCK_UNLOADED: f32 = 2.0;
/// Since when nothing was compiled while pipelines waited (none: some were
/// compiled, or none waited), and the pipelines found stuck (by their
/// place in the cache), which no longer count as waiting.
#[derive(Default)]
struct Stall {
    since: Option<Instant>,
    stuck: HashSet<usize>,
}
/// Counts what the pipeline cache has compiled, for the main world, and
/// logs a pipeline compiled after a warm-up. It also notes whether any pass
/// found its pipeline still compiling this frame (`Compiled::passes_ready`).
/// A frame is quiet when nothing was compiled and nothing waits but stuck
/// pipelines: those still compiling after `STUCK_COMPILING` seconds with
/// nothing compiled, or waiting for a shader after `STUCK_UNLOADED` seconds.
/// A stuck pipeline is logged once and no longer counts until it compiles, so
/// a picture waiting on it (`lifecycle_view::PictureWait`) is not held up for
/// the whole of its longest wait.
fn watch(
    cache: Res<PipelineCache>,
    compiled: Res<Compiled>,
    windows: Query<
        &bevy::render::view::ExtractedWindow,
        With<bevy::window::PrimaryWindow>,
    >,
    mut ready: Local<Vec<bool>>,
    mut stall: Local<Stall>,
) {
    todo!()
}
/// A pipeline's label, for the log.
fn label(pipeline: &bevy::render::render_resource::CachedPipeline) -> String {
    todo!()
}
/// What a pipeline was specialized for, for the log. It names the shaders
/// and their definitions. For a render pipeline it also names the vertex
/// layouts, the topology, the culled face, the sample count, the depth
/// format and test, and each target's format and blend.
fn key(pipeline: &bevy::render::render_resource::CachedPipeline) -> String {
    todo!()
}
/// The pipelines compiled after a warm-up so far, in the dumps' facts.
fn facts(compiled: Res<Compiled>, mut facts: ResMut<console::DumpFacts>) {
    todo!()
}
/// The vertex attributes a remembered layout can name: those the scene's
/// meshes are made of.
const ATTRIBUTES: [(&str, MeshVertexAttribute); 11] = [
    ("position", Mesh::ATTRIBUTE_POSITION),
    ("normal", Mesh::ATTRIBUTE_NORMAL),
    ("uv0", Mesh::ATTRIBUTE_UV_0),
    ("uv1", Mesh::ATTRIBUTE_UV_1),
    ("colour", Mesh::ATTRIBUTE_COLOR),
    ("joints", Mesh::ATTRIBUTE_JOINT_INDEX),
    ("weights", Mesh::ATTRIBUTE_JOINT_WEIGHT),
    ("sway", crate::grass::SWAY),
    ("base", crate::grass::BASE),
    ("ground", crate::grass::GROUND),
    ("dangly", crate::dangly::SLOT),
];
const TOPOLOGIES: [(&str, PrimitiveTopology); 5] = [
    ("triangles", PrimitiveTopology::TriangleList),
    ("strip", PrimitiveTopology::TriangleStrip),
    ("lines", PrimitiveTopology::LineList),
    ("line-strip", PrimitiveTopology::LineStrip),
    ("points", PrimitiveTopology::PointList),
];
const PAIRS: &str = "warmup/pairs";
fn pairs_key(module: &str) -> store::Key {
    todo!()
}
/// Core dismemberment pipelines warmed on every scene so the first planar cut
/// never hits a late pipeline compile or 1-frame prepass/opaque black flash.
const DISMEMBER_PAIRS: [&str; 9] = [
    "odyssey opaque 0 0 0 0 0 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 triangles skinned position,normal,uv0,colour,weights,joints",
    "odyssey opaque 0 0 0 0 0 1 0 0 0 0 0 0 1 0 0 0 0 1 0 0 0 triangles skinned position,normal,uv0,colour,weights,joints",
    "odyssey opaque 0 0 0 0 0 1 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 triangles rigid position,normal,uv0,colour",
    "odyssey opaque 0 0 0 0 0 1 0 0 0 0 0 0 1 0 0 0 0 1 0 0 0 triangles rigid position,normal,uv0,colour",
    "odyssey opaque 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 1 0 0 0 triangles skinned position,normal,uv0,uv1,colour,weights,joints",
    "odyssey opaque_alpha 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 1 0 0 0 triangles skinned position,normal,uv0,uv1,colour,weights,joints",
    "odyssey opaque 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 triangles rigid position,normal,uv0,uv1,colour",
    "odyssey opaque 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 1 0 0 0 triangles rigid position,normal,uv0,uv1,colour",
    "odyssey additive 0 0 0 0 0 0 0 1 0 0 0 0 1 1 0 0 0 0 0 0 0 triangles rigid position,normal,uv0,colour",
];
/// Small core set used on a completely cold store before any area pairs have
/// been learned.
const CORE_PAIRS: [&str; 19] = [
    "odyssey opaque 1 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 1 0 0 0 triangles rigid position,normal,uv0,uv1,colour",
    "odyssey opaque 1 0 0 0 0 0 0 0 0 0 1 0 1 0 1 0 0 1 0 0 0 triangles rigid position,normal,uv0,uv1,colour",
    "odyssey opaque 1 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 1 0 0 0 triangles skinned position,normal,uv0,uv1,colour,weights,joints",
    "odyssey opaque 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 1 0 0 0 triangles skinned position,normal,uv0,uv1,colour,weights,joints",
    "odyssey opaque 1 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 1 0 0 0 triangles rigid position,normal,uv0,uv1,colour,dangly",
    "odyssey opaque 0 0 0 0 0 1 0 0 0 0 0 0 1 0 0 0 0 1 0 0 0 triangles skinned position,normal,uv0,colour,weights,joints",
    "odyssey opaque 0 0 0 0 0 1 0 0 0 0 0 0 1 0 0 0 0 1 0 0 0 triangles rigid position,normal,uv0,colour",
    "odyssey opaque_alpha 1 0 0 1 0 0 0 0 0 0 0 1 1 0 0 0 0 1 0 0 0 triangles rigid position,normal,uv0,uv1,colour",
    "odyssey opaque_alpha 1 0 0 1 1 0 0 0 0 0 0 1 1 0 0 0 0 1 0 0 0 triangles rigid position,normal,uv0,uv1,colour",
    "odyssey opaque_alpha 1 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 1 0 0 0 triangles skinned position,normal,uv0,uv1,colour,weights,joints",
    "odyssey opaque_alpha 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 1 0 0 0 triangles skinned position,normal,uv0,uv1,colour,weights,joints",
    "odyssey cutout 1 0 0 1 0 0 0 0 0 0 0 1 1 0 0 0 0 1 0 0 0 triangles rigid position,normal,uv0,uv1,colour",
    "odyssey blend 0 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 triangles rigid position,normal,uv0,uv1,colour",
    "odyssey blend 1 0 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 0 triangles rigid position,normal,uv0,uv1,colour",
    "odyssey blend 0 1 0 0 0 0 0 0 0 0 0 0 1 1 0 0 0 0 0 0 0 triangles rigid position,normal,uv0,colour",
    "odyssey additive 0 1 0 0 0 0 0 0 0 0 0 0 1 1 0 0 0 0 0 0 0 triangles rigid position,normal,uv0,colour",
    "odyssey additive 0 0 0 0 0 0 0 1 0 0 0 0 1 1 0 0 0 0 0 0 0 triangles rigid position,normal,uv0,colour",
    "odyssey add_one 0 1 1 0 0 0 0 0 0 0 0 0 1 1 0 0 0 0 0 0 0 triangles rigid position,normal,uv0,uv1,colour",
    "odyssey modulate 0 1 1 0 0 0 0 0 0 0 0 0 1 1 0 0 0 0 0 0 0 triangles rigid position,normal,uv0,uv1,colour",
];
/// A triangle with the screens' vertex layout (`ui_view::run_mesh`).
fn screens_mesh() -> Mesh {
    todo!()
}
/// A mesh's vertex layout: its attributes, their formats and its topology
/// (what a mesh brings to its pipeline).
type Shape = (Vec<(MeshVertexAttributeId, VertexFormat)>, PrimitiveTopology);
fn shape(data: &Mesh) -> Option<Shape> {
    todo!()
}
/// Each mesh's layout, noted when the mesh is added or changed, while its
/// data can still be read. A mesh made for the render world only
/// (`RenderAssetUsages::RENDER_WORLD`) has no data in the main world once
/// it is drawn, so a warm-up after that could not tell its layout.
#[derive(Resource, Default)]
pub(crate) struct Shapes(HashMap<AssetId<Mesh>, Shape>);
/// Notes the layout of each mesh added or changed this frame, and forgets
/// the meshes that are gone. It runs after the asset events are sent and
/// before the frame's meshes go to the render world.
fn note_shapes(
    mut events: MessageReader<AssetEvent<Mesh>>,
    meshes: Res<Assets<Mesh>>,
    mut shapes: ResMut<Shapes>,
) {
    todo!()
}
/// A mesh's layout, read from its data. A mesh whose data has gone to the
/// render world falls back to the layout noted in `Shapes`.
fn shape_of(
    meshes: &Assets<Mesh>,
    shapes: &Shapes,
    mesh: &Handle<Mesh>,
) -> Option<Shape> {
    todo!()
}
fn shape_line(
    (meshes, shapes): (&Assets<Mesh>, &Shapes),
    mesh: &Handle<Mesh>,
    skin: Option<&SkinnedMesh>,
) -> Option<String> {
    todo!()
}
fn remembered_pairs(store: &store::Store, module: &str) -> Vec<String> {
    todo!()
}
/// Adds `new` to the exact pairs remembered for `module` in the store.
fn remember_pairs(module: &str, new: &[String]) {
    todo!()
}
/// Spawns stand-ins for any dynamic scene entities added while a scene warm-up
/// is still in progress so their pipelines compile behind the loading screen.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn extend(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    mut materials: WarmMaterials,
    shapes: Option<Res<Shapes>>,
    compiled: Option<Res<Compiled>>,
    mut warmup: ResMut<Warmup>,
    warmed: Res<WarmedSet>,
    module: Option<Res<WarmupModule>>,
    odyssey: OdysseyEntity<
        (Without<StandIn>, Or<(Added<Mesh3d>, Changed<MeshMaterial3d<OdysseyMaterial>>)>),
    >,
    glow: GlowEntity<
        (Without<StandIn>, Or<(Added<Mesh3d>, Changed<MeshMaterial3d<GlowMaterial>>)>),
    >,
    refracting: Query<
        MeshData,
        (
            With<MeshMaterial3d<RefractionMaterial>>,
            Without<StandIn>,
            Or<(Added<Mesh3d>, Changed<MeshMaterial3d<RefractionMaterial>>)>,
        ),
    >,
    grassy: Query<
        MeshData,
        (
            With<MeshMaterial3d<GrassMaterial>>,
            Without<StandIn>,
            Or<(Added<Mesh3d>, Changed<MeshMaterial3d<GrassMaterial>>)>,
        ),
    >,
) {
    todo!()
}
/// Remembers exact pairs of meshes spawned after a scene's warm-up.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn learn(
    meshes: Res<Assets<Mesh>>,
    shapes: Res<Shapes>,
    odyssey_assets: Res<Assets<OdysseyMaterial>>,
    glow_assets: Res<Assets<GlowMaterial>>,
    module: Option<Res<WarmupModule>>,
    odyssey: OdysseyEntity<
        (Without<StandIn>, Or<(Added<Mesh3d>, Changed<MeshMaterial3d<OdysseyMaterial>>)>),
    >,
    glow: GlowEntity<
        (Without<StandIn>, Or<(Added<Mesh3d>, Changed<MeshMaterial3d<GlowMaterial>>)>),
    >,
    refracting: Query<
        MeshData,
        (
            With<MeshMaterial3d<RefractionMaterial>>,
            Without<StandIn>,
            Or<(Added<Mesh3d>, Changed<MeshMaterial3d<RefractionMaterial>>)>,
        ),
    >,
    grassy: Query<
        MeshData,
        (
            With<MeshMaterial3d<GrassMaterial>>,
            Without<StandIn>,
            Or<(Added<Mesh3d>, Changed<MeshMaterial3d<GrassMaterial>>)>,
        ),
    >,
    mut known: Local<HashSet<String>>,
) {
    todo!()
}
/// A mesh of one triangle with the given topology, skinning and attributes.
fn made_shape(
    topology: &str,
    skinned: &str,
    attrs: &str,
    meshes: &mut Assets<Mesh>,
    bindposes: &mut Assets<SkinnedMeshInverseBindposes>,
) -> Option<Sample> {
    todo!()
}
/// How many pairs `prewarm` draws for the first time in one frame. On macOS
/// the render thread compiles every new pipeline of a frame before that
/// frame ends, and the main thread waits for it. With all the pairs in one
/// frame, that frame lasted about 200 ms, and the main thread could not
/// install the loaded session or spawn its scene in the meantime. On platforms
/// with async pipeline compilation, submit the whole batch at once so all
/// worker threads stay saturated from frame 1.
const PREWARM_BATCH: usize = if cfg!(target_os = "macos") { 4 } else { 64 };
/// The pairs `prewarm` has not drawn yet. `prewarm_more` draws the next
/// `PREWARM_BATCH` of them each frame.
#[derive(Resource)]
pub(crate) struct PrewarmQueue(Vec<String>);
/// Adds the next pairs of the queue to the warm-up under way. The queue is
/// dropped when no warm-up is under way any more.
fn prewarm_more(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    mut materials: WarmMaterials,
    mut queue: ResMut<PrewarmQueue>,
    warmup: Option<ResMut<Warmup>>,
    compiled: Res<Compiled>,
) {
    todo!()
}
/// While a session loads behind the loading screen: every exact
/// `(MaterialSpec, MeshLayout)` pair remembered for the game (or `CORE_PAIRS`
/// on a cold store) drawn through a camera matching the scene's features.
#[allow(clippy::too_many_arguments)]
pub(crate) fn prewarm(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    mut materials: WarmMaterials,
    screen: Query<Option<&RenderTarget>, With<Camera2d>>,
    compiled: Option<Res<Compiled>>,
    features: crate::scene::SceneCameraFeatures,
    module: Option<Res<WarmupModule>>,
) {
    todo!()
}
/// The camera of an install's pipeline pre-warm (`prewarm_install`). It is
/// not one of the scene's cameras (`lifecycle_view::SceneCamera`), so the
/// views that place, rest or read the scene's camera leave it alone while
/// the area left is still drawn. A session's pre-warm (`prewarm`) begins
/// before the session's first scene exists, and its camera stays among the
/// scene's cameras. The views that keep the cameras' features in step with
/// the settings and the scene then keep its features in step too. Without
/// that, the first warm-up of a run compiled 35 more pipelines.
#[derive(Component)]
pub struct PrewarmCamera;
/// What `prewarm` and `prewarm_install` draw their stand-ins with.
struct PrewarmStands<'a, 'w, 's, 'm> {
    commands: &'a mut Commands<'w, 's>,
    meshes: &'a mut Assets<Mesh>,
    bindposes: &'a mut Assets<SkinnedMeshInverseBindposes>,
    materials: &'a mut WarmMaterials<'m>,
}
impl PrewarmStands<'_, '_, '_, '_> {
    /// Draws `pairs` through a camera of their own that carries the scene's
    /// camera features and draws into `target` (none: the window). The
    /// first `PREWARM_BATCH` pairs are drawn now, and `prewarm_more` draws
    /// the rest, a batch a frame. `module` is the module the pairs are
    /// remembered for. Returns the camera.
    #[allow(clippy::too_many_arguments)]
    fn begin(
        self,
        compiled: &Compiled,
        features: &crate::scene::SceneCameraFeatures,
        target: Option<RenderTarget>,
        module: Option<String>,
        pairs: Vec<String>,
        include_ui: bool,
        phase: &'static str,
    ) -> Entity {
        todo!()
    }
}
/// While a module installs during play (an area change, or a save loaded in
/// play), the pairs remembered for it that this run has not drawn yet are
/// drawn behind the loading screen, as `prewarm` draws a session's. The
/// module is planned on a thread of its own for 200 to 350 ms, and the
/// render thread has little else to do meanwhile. On macOS the render
/// thread compiles each new pipeline before its frame ends: an area's took
/// 50 to 160 ms after its scene was spawned, and the loading screen waited
/// for them. The scene's warm-up (`start`) now finds them compiled. The
/// camera draws where the scene's cameras draw, with their features, so
/// that its pipelines are the ones the scene's meshes ask for.
#[allow(clippy::too_many_arguments)]
fn prewarm_install(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    mut materials: WarmMaterials,
    loading: Res<crate::sim_host::Loading>,
    scene_cameras: Query<Option<&RenderTarget>, With<crate::scene::FlyCamera>>,
    (
        compiled,
        warmup,
        warmed,
    ): (Option<Res<Compiled>>, Option<Res<Warmup>>, Res<WarmedSet>),
    features: crate::scene::SceneCameraFeatures,
    mut seen: Local<Option<Instant>>,
) {
    todo!()
}
/// Verifies every `CORE_PAIRS` entry parses through `spawn_pair_stand_ins` and
/// round-trips through `format_odyssey_pair` without being silently skipped.
#[cfg(feature = "probes")]
pub(crate) fn core_pairs_probe() -> Result<String, String> {
    todo!()
}
