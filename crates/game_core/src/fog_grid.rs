//! The fog grid (`fog_grid.wesl`): the light that the area's lamps put in the
//! air, held in a grid of cells over the view.
//!
//! The view is cut into `GRID_X` by `GRID_Y` columns, and each column into
//! `GRID_Z` slices that grow longer with distance, up to `far` metres. Every
//! frame four steps run:
//!
//! 0. `depth_bounds` reduces the scene depth buffer to the farthest slice in
//!    each column so occluded blocks and slices are skipped.
//! 1. `inject` finds, for each active block of 8 by 3 by 4 cells, the
//!    frustum-culled lamps whose reach touches it, then gives each cell the
//!    light those lamps scatter toward the camera. It blends the result with
//!    the previous frame's grid, moved to where the camera is now, so the grid
//!    stays smooth.
//! 2. `integrate` sums the active cells along each column, front to back, and
//!    dims what lies far behind by the fog's own density.
//! 3. `composite` adds, to each pixel, the sum up to the pixel's depth (and
//!    merges `sky_haze`'s composite when both passes are active).
//!
//! The cost depends on the grid's size and on how many lights reach each
//! block, not on how many lights the area has.
//!
//! The area's weather profile (`weather_air.rs`) sets the air: how dense
//! it is now, how it thins with height, its pockets and steam, the colour
//! it gives to light, and the sky's and the sun's light it scatters under
//! open sky (the rain map, `rain.rs`, says where the sky is open).
//!
//! It replaces the local lights of the volumetrics pass (`volumetrics.rs`),
//! which keeps drawing the sun's shafts. It runs in an area whose look file
//! has a `[fog_grid]` table. `KJK_FOG_GRID=off` keeps the old pass in every
//! area, for a benchmark that measures what the grid costs.
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use crate::shader_checks::load_internal_asset;
use bevy::asset::uuid_handle;
use bevy::camera::{MainPassResolutionOverride, Viewport};
use bevy::core_pipeline::prepass::ViewPrepassTextures;
use bevy::core_pipeline::{Core3d, Core3dSystems, FullscreenShader};
use bevy::diagnostic::FrameCount;
use bevy::prelude::*;
use bevy::render::camera::ExtractedCamera;
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_resource::binding_types::{
    acceleration_structure, sampler, storage_buffer_read_only_sized, texture_2d,
    texture_2d_array, texture_3d, texture_depth_2d, texture_storage_2d,
    texture_storage_3d, uniform_buffer_sized,
};
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
    BlendComponent, BlendFactor, BlendOperation, BlendState, Buffer, BufferDescriptor,
    BufferId, BufferUsages, CachedComputePipelineId, CachedRenderPipelineId,
    ColorTargetState, ColorWrites, ComputePassDescriptor, ComputePipelineDescriptor,
    Extent3d, FilterMode, FragmentState, LoadOp, Operations, PipelineCache,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, Sampler,
    SamplerBindingType, SamplerDescriptor, ShaderStages, StorageTextureAccess, StoreOp,
    TextureDescriptor, TextureDimension, TextureFormat, TextureSampleType, TextureUsages,
    TextureView, TextureViewDescriptor, TextureViewId,
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::view::{ExtractedView, RetainedViewEntity, ViewTarget};
use bevy::render::{Render, RenderApp, RenderSystems};
use crate::lifecycle_view::SceneCamera;
use crate::rolloff::LightingMode;
use crate::scene::BladeLights;
use crate::volumetrics::{FittedVolumeLights, VolumetricsEnabled, VolumetricsPass};
const SHADER: Handle<Shader> = uuid_handle!("5d0b7c1e-93a4-4f62-b8e1-2c7a9f40d613");
const AIR_LIGHT_SHADER: Handle<Shader> = uuid_handle!(
    "7c2e5b10-3d6a-4f84-9e1b-0a8f4c6d2e37"
);
/// System set grouping `fog_grid::pass` between `sky_haze::pass` and `VolumetricsPass`.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct FogGridPass;
/// The grid's cells across, down and in depth.
const GRID_X: u32 = 160;
const GRID_Y: u32 = 90;
const GRID_Z: u32 = 64;
/// The grid's cells at Volumetrics Low (`fog_grid.wesl`'s `FOG_LOW`).
const LOW_GRID: UVec3 = UVec3::new(80, 45, 32);
/// The grid's cells across, down and in depth.
fn grid_dims(low: bool) -> UVec3 {
    todo!()
}
/// A block of cells shares one list of lights (`fog_grid.wesl`'s `BLOCK_*`).
/// 8 * 3 * 4 = 96 threads = 3 full SIMD-32 groups on Apple GPUs, dividing both grids.
const BLOCK: UVec3 = UVec3::new(8, 3, 4);
/// The most lights the grid takes in one frame. The ones that matter least
/// to the camera are left out first.
const MAX_GRID_LIGHTS: usize = 4096;
const LIGHT_BYTES: usize = 64;
const CULL_BYTES: usize = 16;
/// The uniform: 336 bytes of the grid's own, then the air's six vectors
/// and its pockets, two vectors each.
const UNIFORM_BYTES: usize = 336 + 6 * 16 + crate::weather_air::MAX_POCKETS * 32;
/// Where the grid starts, in metres from the camera.
const NEAR: f32 = 0.5;
/// A lamp within this many metres of a hand-placed cone in the look file is
/// left out of the grid while the cones are kept, so its light is not added twice.
const CONE_CLEARANCE: f32 = 1.5;
/// Cell size in metres for the CPU 2D spatial grid used by `drop_light` on steam puffs.
const DROP_CELL_M: f32 = 8.0;
/// How the grid is tuned in an area: the look file's `[fog_grid]` table.
#[derive(Clone, Debug)]
pub struct FogGridLook {
    /// How much of the light the air scatters, per metre.
    pub density: f32,
    /// How bright the scattered light is, times the Volumetric Strength.
    pub gain: f32,
    /// How far a lamp lights the air, as a share of how far it lights surfaces.
    pub reach: f32,
    /// The radius of a lamp's bright core in the air, in metres. Past it the
    /// lamp's light in the air falls off with the square of the distance.
    pub core: f32,
    /// The radius of the core of a lamp aimed one way, such as a floodlight,
    /// as a share of its reach in the air. The wider core spreads the same
    /// light along the beam instead of round the lamp.
    pub beam: f32,
    /// How bright an aimed lamp's beam is in the air, against a plain lamp's halo.
    pub beam_gain: f32,
    /// The narrowest an aimed lamp's beam is in the air, as the cosine of the
    /// angle from its aim where the beam ends. A wide panel that lights the
    /// floor round it then still shows a beam in the air.
    pub beam_cone: f32,
    /// How much more light the air scatters forward than to the side, from 0
    /// (the same every way) to under 1.
    pub anisotropy: f32,
    /// How far the grid reaches, in metres.
    pub far: f32,
    /// How much of the previous frame's grid each frame keeps, from 0 to 0.98.
    pub history: f32,
    /// Whether the grid draws every hand-placed cone's lamp itself, and the
    /// cones are hidden while it runs (`replace_cones = true`). A single cone
    /// hands its lamp to the grid with `fog_grid = true`.
    pub replace_cones: bool,
    /// The radius of a lamp's core in the light it shines on rain and steam
    /// (`air_light.rs`), in metres. A drop nearer the lamp than this is lit
    /// about as much as one at this distance.
    pub drop_core: f32,
    /// How much the lamps' light brightens the look file's steam plumes:
    /// a puff's colour is its tint times one plus this times the light.
    pub steam_light: f32,
    /// Whether the area's rain takes the grid's light, so the grid works
    /// out the light of the drops in the air (`air_light.rs`). Set from the
    /// look file's rain, not read as a key.
    pub drops: bool,
}
impl Default for FogGridLook {
    fn default() -> Self {
        todo!()
    }
}
use crate::look_file::number as get_f32;
/// Reads a look file's `[fog_grid]` table.
pub fn parse_look(table: &toml_edit::Table) -> Option<FogGridLook> {
    todo!()
}
/// Whether `KJK_FOG_GRID=off` turns the grid off in every area, for a
/// benchmark that measures what it costs. The perf server can change it
/// while kjk runs (`live_env`).
pub(crate) fn switched_off() -> bool {
    todo!()
}
fn debug_mode() -> u32 {
    todo!()
}
/// The area's fog grid tuning, set when an area loads
/// (`atmosphere::spawn_atmosphere`).
#[derive(Resource, Clone, Default)]
pub struct FogGridArea {
    pub look: Option<FogGridLook>,
    /// Where the look file's hand-placed cones that are still drawn start, in
    /// Bevy space. The grid leaves out the lamps there.
    pub cone_spots: Vec<Vec3>,
    /// Counts area loads, so the grid forgets the previous area's light.
    pub generation: u32,
}
impl FogGridArea {
    /// The tuning the grid runs with in this area, or `None` when the old
    /// pass draws the lamps' light in the air.
    pub fn tuning(&self) -> Option<FogGridLook> {
        todo!()
    }
}
#[derive(Clone, Copy, Default)]
struct FogLight {
    pos_radius: Vec4,
    colour_core: Vec4,
    aim: Vec4,
    way: Vec4,
}
/// Static 2D XZ spatial index of area fog lights so `drop_light` (called per
/// steam puff every frame) only tests nearby lamps instead of scanning all 700+.
struct DropLightGrid {
    lights: Vec<FogLight>,
    beam_lights: usize,
    cells: HashMap<(i32, i32), Vec<u32>>,
}
impl DropLightGrid {
    fn build(beam_lights: &[FogLight], static_lights: &[FogLight]) -> Self {
        todo!()
    }
}
/// One frame of the grid's input, sent to the render world.
#[derive(Resource, ExtractResource, Clone, Default)]
#[extract_app(bevy::render::RenderApp)]
pub(crate) struct FogGridFrame {
    tuning: Option<FogGridLook>,
    air: Option<crate::weather_air::Air>,
    time: f32,
    strength: f32,
    generation: u32,
    lights: Vec<FogLight>,
    /// Dynamic non-static lights (e.g. saber blades) checked alongside `drop_grid`.
    dynamic_lights: Vec<FogLight>,
    /// Shared static spatial grid for fast CPU `drop_light` queries.
    drop_grid: Option<Arc<DropLightGrid>>,
    /// Volumetrics at Low: a coarser grid (`LOW_GRID`).
    low: bool,
    /// How many of the first lights have maps (`fog_beams.rs`).
    beam_lights: usize,
}
fn eval_drop_light(
    light: &FogLight,
    p: Vec3,
    core2: f32,
    plain_core: f32,
    beam: Option<(usize, &crate::fog_beams::BeamMaps)>,
) -> Vec3 {
    todo!()
}
impl FogGridFrame {
    pub(crate) fn active(&self) -> bool {
        todo!()
    }
    /// The light the grid's lamps shine on a wisp of steam at `p`, as
    /// `fog_grid.wesl`'s `drop_light` gives it to the rain, times the look
    /// file's `steam_light`. None when the grid does not run. A light with
    /// maps lights the wisp only where
    /// its maps say it reaches it (`fog_beams::BeamMaps::lit`).
    pub(crate) fn drop_light(
        &self,
        p: Vec3,
        beams: &crate::fog_beams::BeamMaps,
    ) -> Option<Vec3> {
        todo!()
    }
}
/// The light in the air (`air_light::AIR_LIGHT`), the size of the grid in
/// an area with a grid, and one texel in any other, so an area without a
/// grid keeps none of its 7 MB.
pub(crate) fn size_air_light(area: Res<FogGridArea>, mut images: ResMut<Assets<Image>>) {
    todo!()
}
pub struct FogGridPlugin;
impl Plugin for FogGridPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct TuningLightKey {
    reach: u32,
    core: u32,
    beam: u32,
    beam_gain: u32,
    beam_cone: u32,
    replace_cones: bool,
}
impl TuningLightKey {
    fn from_look(t: &FogGridLook) -> Self {
        todo!()
    }
}
struct StaticLightEntry {
    luma_reach: f32,
    bound: f32,
    light: FogLight,
}
struct StaticLightCache {
    key: (u32, usize, u64, usize, TuningLightKey),
    beam_entries: Vec<(f32, FogLight)>,
    fitted_entries: Vec<StaticLightEntry>,
    drop_grid: Arc<DropLightGrid>,
}
fn make_static_light(
    tuning: &FogGridLook,
    pos: Vec3,
    radius: f32,
    colour: Vec3,
    aim: Vec4,
    way: Vec4,
) -> Option<(f32, f32, FogLight)> {
    todo!()
}
#[allow(clippy::too_many_arguments)]
fn gather(
    lighting: Option<Res<LightingMode>>,
    visual: Option<Res<crate::visual_settings::VisualSettings>>,
    area: Res<FogGridArea>,
    fitted: Res<FittedVolumeLights>,
    blades: Option<Res<BladeLights>>,
    air: Option<Res<crate::weather_air::AirNow>>,
    (time, held): (Res<Time>, Res<console::AnimationTime>),
    cameras: Query<(&GlobalTransform, Has<VolumetricsEnabled>), SceneCamera>,
    beam_maps: Res<crate::fog_beams::BeamMaps>,
    rays: Option<Res<crate::ray_structures::RayQueries>>,
    mut scored: Local<Vec<(f32, FogLight)>>,
    mut static_cache: Local<Option<StaticLightCache>>,
    mut beam_cache: Local<
        Option<(u64, crate::visual_settings::VolumetricsQuality, bool, bool)>,
    >,
    mut logged: Local<Option<(u32, usize)>>,
    mut frame: ResMut<FogGridFrame>,
    mut beams: ResMut<crate::fog_beams::FogBeamFrame>,
) {
    todo!()
}
#[derive(Resource)]
pub(crate) struct Pipeline {
    depth_layout: BindGroupLayoutDescriptor,
    inject_layout: BindGroupLayoutDescriptor,
    empty_map: (bevy::render::render_resource::Texture, TextureView),
    integrate_layout: BindGroupLayoutDescriptor,
    composite_layout: BindGroupLayoutDescriptor,
    sky_haze_layout: BindGroupLayoutDescriptor,
    /// The beams' maps (`fog_beams.rs`), and with the scene's rays.
    beams_layout: BindGroupLayoutDescriptor,
    beams_rays_layout: Option<BindGroupLayoutDescriptor>,
    no_beam_maps: (bevy::render::render_resource::Texture, TextureView),
    fullscreen: FullscreenShader,
    /// At High and at Low (`FOG_LOW`).
    depth: [CachedComputePipelineId; 2],
    inject: [CachedComputePipelineId; 2],
    /// At Ultra, made once the card is known to trace rays.
    inject_rays: Option<CachedComputePipelineId>,
    integrate: [CachedComputePipelineId; 2],
    composites: HashMap<(TextureFormat, bool, bool), CachedRenderPipelineId>,
    /// Merged fog + sky haze composite pipelines, keyed by `(format, low)`.
    composites_sky: HashMap<(TextureFormat, bool), CachedRenderPipelineId>,
    sampler: Sampler,
}
/// Whether `fog_grid::pass` is guaranteed to run and merge `sky_haze_composite`
/// into its own fullscreen composite pass for this view.
pub(crate) fn can_merge_sky_haze(
    frame: &FogGridFrame,
    pipeline: Option<&Pipeline>,
    compiled: &crate::warmup::Compiled,
    cache: &PipelineCache,
    images: &bevy::render::render_asset::RenderAssets<bevy::render::texture::GpuImage>,
    format: TextureFormat,
) -> bool {
    todo!()
}
/// Whether the grid's light texture (`air_light::AIR_LIGHT`) has the grid's
/// size yet (`size_air_light`). Until then the grid pass cannot run.
fn air_light_sized(
    images: &bevy::render::render_asset::RenderAssets<bevy::render::texture::GpuImage>,
) -> bool {
    todo!()
}
#[derive(Component)]
struct CompositeId(CachedRenderPipelineId);
fn uniform_size() -> std::num::NonZeroU64 {
    todo!()
}
fn beams_uniform_size() -> std::num::NonZeroU64 {
    todo!()
}
fn sky_haze_uniform_size() -> std::num::NonZeroU64 {
    todo!()
}
fn init(
    mut commands: Commands,
    cache: Res<PipelineCache>,
    fullscreen: Res<FullscreenShader>,
    device: Res<RenderDevice>,
) {
    todo!()
}
/// Each view's grid textures and buffers (`ViewGrid`), kept while the area
/// has a fog grid and let go when it has none (`prepare`).
#[derive(Resource, Default)]
struct ViewGrids(HashMap<RetainedViewEntity, ViewGrid>);
#[allow(clippy::too_many_arguments)]
fn prepare(
    mut commands: Commands,
    cache: Res<PipelineCache>,
    frame: Res<FogGridFrame>,
    mut pipeline: ResMut<Pipeline>,
    views: Query<(Entity, &ExtractedView), With<VolumetricsEnabled>>,
    queue: Res<RenderQueue>,
    shader_buffers: Res<
        bevy::render::render_asset::RenderAssets<bevy::render::storage::GpuShaderBuffer>,
    >,
    beam_frame: Res<crate::fog_beams::FogBeamFrame>,
    mut grids: ResMut<ViewGrids>,
    mut air_ready: Local<bool>,
) {
    todo!()
}
struct GridTexture {
    view: TextureView,
}
fn grid_texture(device: &RenderDevice, label: &'static str, dims: UVec3) -> GridTexture {
    todo!()
}
fn depth_bounds_texture(device: &RenderDevice, dims: UVec3) -> TextureView {
    todo!()
}
struct ViewGrid {
    uniform: Buffer,
    beams: Buffer,
    dims: UVec3,
    lights: Buffer,
    cull: Buffer,
    depth_bounds: TextureView,
    injected: [GridTexture; 2],
    integrated: GridTexture,
    parity: usize,
    previous: Option<(Mat4, Vec4)>,
    generation: u32,
    beams_uploaded: Option<(u64, bool, usize)>,
    lights_scratch: Vec<u8>,
    cull_scratch: Vec<u8>,
    depth_bg: Option<(TextureViewId, BindGroup)>,
    inject_bg: [Option<(TextureViewId, BufferId, TextureViewId, BindGroup)>; 2],
    integrate_bg: [Option<BindGroup>; 2],
    beams_bg: Option<(TextureViewId, BindGroup)>,
    /// The beams' bind group with the ray-traced structures (Ultra), made
    /// again only when the maps change. The structures are made once.
    rays_bg: Option<(TextureViewId, BindGroup)>,
    composite_bg: Option<(TextureViewId, BindGroup)>,
    sky_haze_bg: [Option<(BufferId, TextureViewId, BindGroup)>; 2],
    sky_haze_next: usize,
}
fn push_f32s(bytes: &mut [u8], at: &mut usize, values: &[f32]) {
    todo!()
}
fn push_u32s(bytes: &mut [u8], at: &mut usize, values: &[u32]) {
    todo!()
}
/// Gribb-Hartmann view-space frustum side planes (left, right, bottom, top),
/// normalized so `plane.xyz.dot(c) + plane.w` is signed distance inside frustum.
fn view_frustum_planes(clip_from_view: Mat4) -> [Vec4; 4] {
    todo!()
}
/// Packs the uniform `fog_grid.wesl` reads (`FogGrid`).
#[allow(clippy::too_many_arguments)]
fn pack_uniform(
    world_from_view: Mat4,
    view_from_world: Mat4,
    clip_from_view: Mat4,
    previous: Option<(Mat4, Vec4)>,
    tuning: &FogGridLook,
    drop_core: f32,
    air: Option<&crate::weather_air::Air>,
    time: f32,
    strength: f32,
    light_count: u32,
    frame: u32,
    bounds: UVec4,
) -> [u8; UNIFORM_BYTES] {
    todo!()
}
type FogGridView = (
    &'static ExtractedView,
    &'static ExtractedCamera,
    &'static ViewTarget,
    &'static ViewPrepassTextures,
    Option<&'static MainPassResolutionOverride>,
    &'static CompositeId,
);
#[allow(clippy::too_many_arguments)]
fn pass(
    view: ViewQuery<FogGridView, With<VolumetricsEnabled>>,
    pipeline: Option<Res<Pipeline>>,
    frame_data: Res<FogGridFrame>,
    frame: Res<FrameCount>,
    compiled: Res<crate::warmup::Compiled>,
    cache: Res<PipelineCache>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    pass_times: Option<Res<crate::pass_times::PassTimes>>,
    (
        beam_frame,
        mut sky_pending,
    ): (
        Res<crate::fog_beams::FogBeamFrame>,
        Option<ResMut<crate::sky_haze::SkyHazePending>>,
    ),
    (
        queries,
        structures,
    ): (
        Option<Res<crate::ray_structures::RayQueries>>,
        Option<Res<crate::ray_structures::RayStructures>>,
    ),
    images: Res<
        bevy::render::render_asset::RenderAssets<bevy::render::texture::GpuImage>,
    >,
    shader_buffers: Res<
        bevy::render::render_asset::RenderAssets<bevy::render::storage::GpuShaderBuffer>,
    >,
    mut grids: ResMut<ViewGrids>,
    mut ctx: RenderContext,
) {
    todo!()
}
