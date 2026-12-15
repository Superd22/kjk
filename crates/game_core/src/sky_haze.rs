//! The sky's light in the far haze (`sky_haze.wesl`).
//!
//! Far parts of an area are often painted on its skybox, such as Nar
//! Shaddaa's tower neon and lit windows 280 to 900 m away. They give no
//! light, so without this pass the air over them stays dark, and near and
//! far buildings look equally sharp. Each frame four steps run:
//!
//! 1. `gather` averages the far part of the frame (pixels past `source`
//!    metres, and empty sky) into an image an eighth of the view's size.
//!    Nearer pixels are left out, so the image holds only the far light.
//! 2. `blur` blurs that image wide, across and then down. Each texel then
//!    holds the light the far city sends from around that direction.
//! 3. `settle` blends it with the previous frame's image, keeping
//!    `history` of the old one, so lights that move far away, such as
//!    passing speeders, do not make the haze flicker. The old image is
//!    turned with the camera first, so the haze does not trail a turn.
//! 4. `composite` lays the blurred light over each pixel as haze. A pixel
//!    farther than `start` metres gets more of it the farther it is, up
//!    to `most`, and what lies behind the haze is dimmed by `dim` of that.
//!
//! The haze thus takes the colours of the far city's own lights. Near
//! buildings get almost none, so they stand out dark and sharp against a
//! far city that glows into the rain.
//!
//! The pass runs in an area whose look file has a `[sky_haze]` table, under
//! the Volumetrics option of Enhanced lighting. `KJK_SKY_HAZE=off` turns it
//! off, for a benchmark. Its density follows the weather's air (`weather_air.rs`): at the
//! look file's own rain it is the table's `density`.
use std::collections::HashMap;
use crate::shader_checks::load_internal_asset;
use bevy::asset::uuid_handle;
use bevy::camera::{MainPassResolutionOverride, Viewport};
use bevy::core_pipeline::prepass::ViewPrepassTextures;
use bevy::core_pipeline::{Core3d, Core3dSystems, FullscreenShader};
use bevy::prelude::*;
use bevy::render::camera::ExtractedCamera;
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::binding_types::{
    sampler, texture_2d, texture_depth_2d, texture_storage_2d, uniform_buffer_sized,
};
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
    BlendComponent, BlendFactor, BlendOperation, BlendState, Buffer, BufferDescriptor,
    BufferUsages, CachedComputePipelineId, CachedRenderPipelineId, ColorTargetState,
    ColorWrites, ComputePassDescriptor, ComputePipelineDescriptor, Extent3d, FilterMode,
    FragmentState, LoadOp, Operations, PipelineCache, RenderPassColorAttachment,
    RenderPassDescriptor, RenderPipelineDescriptor, Sampler, SamplerBindingType,
    SamplerDescriptor, ShaderStages, StorageTextureAccess, StoreOp, TextureDescriptor,
    TextureDimension, TextureFormat, TextureSampleType, TextureUsages, TextureView,
    TextureViewDescriptor, TextureViewId,
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::texture::GpuImage;
use bevy::render::view::{ExtractedView, RetainedViewEntity, ViewTarget};
use bevy::render::{Render, RenderApp, RenderSystems};
use crate::rolloff::LightingMode;
use crate::scene::SceneContent;
use crate::volumetrics::{VolumetricsEnabled, VolumetricsPass};
const SHADER: Handle<Shader> = uuid_handle!("b3a1f6d2-4c8e-4e07-9a52-7d1e0c6f2b84");
/// How many pixels one texel of the small image covers, each way.
const STEP: u32 = 8;
pub(crate) const UNIFORM_BYTES: usize = 6 * 16 + 64 + 2 * 16;
/// Settled sky-haze output handed off to `fog_grid_composite` when both passes
/// run on the same frame, avoiding a second full-screen HDR render pass.
pub(crate) struct SkyHazeViewOut {
    pub uniform: Buffer,
    pub settled: TextureView,
}
#[derive(Resource, Default)]
pub(crate) struct SkyHazePending(pub HashMap<RetainedViewEntity, SkyHazeViewOut>);
/// How the haze is tuned in an area: the look file's `[sky_haze]` table.
#[derive(Clone, Debug, PartialEq)]
pub struct SkyHazeLook {
    /// How far a pixel must be, in metres, for its light to feed the haze.
    pub source: f32,
    /// Over how many metres past `source` the light fades in.
    pub source_fade: f32,
    /// The distance given to empty sky, in metres.
    pub sky_distance: f32,
    /// How wide the light is blurred, as a share of the view's height.
    pub blur: f32,
    /// Where the haze starts, in metres from the camera.
    pub start: f32,
    /// How fast the haze thickens past `start`, per metre.
    pub density: f32,
    /// The most of a pixel the haze can cover, from 0 to 1.
    pub most: f32,
    /// How much of what lies behind the haze it hides, from 0 (none: the
    /// haze only adds light) to 1.
    pub dim: f32,
    /// How bright the haze's light is against the far light it comes from.
    /// The haze is a power mean of the far light (`sky_haze.wesl`), so the
    /// gain acts raised to 1 / 2.2: a gain of 2 brightens it 1.37 times.
    pub gain: f32,
    /// The share of far pixels round a direction under which the unseen
    /// rest count as dark, from 0 to 1. Higher keeps a lone sign seen
    /// through a gap from colouring the haze round it.
    pub fill: f32,
    /// The brightest a far pixel counts as, in the frame's values (1 is
    /// white). A few hot pixels, such as a speeder's streak, then do
    /// not outweigh the many lit windows round them.
    pub ceiling: f32,
    /// How much of the previous frame's far light each frame keeps, from 0
    /// to 0.98.
    pub history: f32,
}
impl Default for SkyHazeLook {
    fn default() -> Self {
        todo!()
    }
}
use crate::look_file::number as get_f32;
/// Reads a look file's `[sky_haze]` table.
pub fn parse_look(table: &toml_edit::Table) -> Option<SkyHazeLook> {
    todo!()
}
/// Whether the haze may run: `KJK_SKY_HAZE=off` turns it off in every
/// area, for a benchmark that measures what it costs. The perf server can
/// change it while kjk runs (`live_env`).
fn enabled_by_env() -> bool {
    todo!()
}
/// The area's haze tuning, and the fog grid density its look file was made
/// with, which the weather's air is measured against.
#[derive(Resource, Clone, Default)]
struct SkyHazeArea {
    look: Option<SkyHazeLook>,
    made_density: f32,
    generation: u32,
}
/// One frame of the haze's input, sent to the render world.
#[derive(Resource, ExtractResource, Clone, Default)]
#[extract_app(bevy::render::RenderApp)]
struct SkyHazeFrame {
    look: Option<SkyHazeLook>,
    tint: Vec3,
    /// Counts area loads, so the haze forgets the previous area's light.
    generation: u32,
}
pub struct SkyHazePlugin;
impl Plugin for SkyHazePlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
fn load(scene: Res<SceneContent>, mut area: ResMut<SkyHazeArea>) {
    todo!()
}
fn gather(
    lighting: Option<Res<LightingMode>>,
    visual: Option<Res<crate::visual_settings::VisualSettings>>,
    area: Res<SkyHazeArea>,
    air: Option<Res<crate::weather_air::AirNow>>,
    cameras: Query<Has<VolumetricsEnabled>, crate::lifecycle_view::SceneCamera>,
    mut frame: ResMut<SkyHazeFrame>,
) {
    todo!()
}
#[derive(Resource)]
struct Pipeline {
    gather_layout: BindGroupLayoutDescriptor,
    blur_layout: BindGroupLayoutDescriptor,
    settle_layout: BindGroupLayoutDescriptor,
    composite_layout: BindGroupLayoutDescriptor,
    fullscreen: FullscreenShader,
    gather: CachedComputePipelineId,
    blur_across: CachedComputePipelineId,
    blur_down: CachedComputePipelineId,
    settle: CachedComputePipelineId,
    composites: HashMap<TextureFormat, CachedRenderPipelineId>,
    sampler: Sampler,
}
#[derive(Component)]
struct CompositeId(CachedRenderPipelineId);
fn uniform_size() -> std::num::NonZeroU64 {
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
/// Each view's haze textures (`ViewHaze`), kept while the area has a haze
/// and let go when it has none (`prepare`).
#[derive(Resource, Default)]
struct ViewHazes(HashMap<RetainedViewEntity, ViewHaze>);
fn prepare(
    mut commands: Commands,
    cache: Res<PipelineCache>,
    frame: Res<SkyHazeFrame>,
    mut pipeline: ResMut<Pipeline>,
    views: Query<(Entity, &ExtractedView), With<VolumetricsEnabled>>,
    mut hazes: ResMut<ViewHazes>,
) {
    todo!()
}
fn small_texture(
    device: &RenderDevice,
    size: UVec2,
    label: &'static str,
) -> TextureView {
    todo!()
}
struct ViewHaze {
    uniform: Buffer,
    size: UVec2,
    /// The gathered image, then the blur's two halves.
    images: [TextureView; 2],
    /// The settled image of this frame and of the last, by turns.
    settled: [TextureView; 2],
    parity: usize,
    generation: u32,
    /// The previous frame's camera turn (`view_from_world`'s rotation) and
    /// projection, for `settle`.
    previous: Option<(Mat3, Vec4)>,
    /// Whether the settled image holds a frame of this area at this size.
    warm: bool,
    /// Cached bind groups (invalidated when `size` or external view IDs change).
    gather_bg: Option<((TextureViewId, TextureViewId), BindGroup)>,
    across_bg: Option<BindGroup>,
    down_bg: Option<BindGroup>,
    settle_bg: [Option<BindGroup>; 2],
    composite_bg: [Option<(TextureViewId, BindGroup)>; 2],
}
fn push_f32s(bytes: &mut [u8], at: &mut usize, values: &[f32]) {
    todo!()
}
fn push_u32s(bytes: &mut [u8], at: &mut usize, values: &[u32]) {
    todo!()
}
/// Packs the uniform `sky_haze.wesl` reads (`SkyHaze`).
#[allow(clippy::too_many_arguments)]
fn pack_uniform(
    clip_from_view: Mat4,
    bounds: UVec4,
    small: UVec2,
    look: &SkyHazeLook,
    tint: Vec3,
    keep: f32,
    to_previous: Mat3,
    prev_proj: Vec4,
) -> [u8; UNIFORM_BYTES] {
    todo!()
}
/// The projection's x scale, y scale, x offset and y offset.
fn projection(clip_from_view: Mat4) -> Vec4 {
    todo!()
}
type SkyHazeView = (
    &'static ExtractedView,
    &'static ExtractedCamera,
    &'static ViewTarget,
    &'static ViewPrepassTextures,
    Option<&'static MainPassResolutionOverride>,
    &'static CompositeId,
);
#[allow(clippy::too_many_arguments)]
fn pass(
    view: ViewQuery<SkyHazeView, With<VolumetricsEnabled>>,
    pipeline: Option<Res<Pipeline>>,
    frame: Res<SkyHazeFrame>,
    fog_frame: Option<Res<crate::fog_grid::FogGridFrame>>,
    fog_pipeline: Option<Res<crate::fog_grid::Pipeline>>,
    mut pending: ResMut<SkyHazePending>,
    pass_times: Option<Res<crate::pass_times::PassTimes>>,
    compiled: Res<crate::warmup::Compiled>,
    cache: Res<PipelineCache>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    images: Res<RenderAssets<GpuImage>>,
    mut hazes: ResMut<ViewHazes>,
    mut ctx: RenderContext,
) {
    todo!()
}
