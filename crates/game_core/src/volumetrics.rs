//! Volumetric Fog, Sun Light Shafts & Local Fitted/Saber Light Cones (`volumetrics.wesl`).
//!
//! Runs once per frame in linear HDR after `Core3dSystems::MainPass` and before
//! temporal resolve / upscaling (`Core3dSystems::EarlyPostProcess`).
//!
//! Controlled via `KJK_VOLUMETRICS=off` (or `KJK_PHASE5=off`),
//! `KJK_VOLUMETRICS_STRENGTH=<f32>` (default `1.0`), and `KJK_VOLUMETRICS_DEBUG=1`.
use std::collections::HashMap;
use std::sync::OnceLock;
use crate::shader_checks::load_internal_asset;
use bevy::asset::uuid_handle;
use bevy::camera::{Hdr, MainPassResolutionOverride, Viewport};
use bevy::core_pipeline::prepass::ViewPrepassTextures;
use bevy::core_pipeline::{Core3d, Core3dSystems, FullscreenShader};
use bevy::diagnostic::FrameCount;
use bevy::prelude::*;
use bevy::render::camera::ExtractedCamera;
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_resource::binding_types::{
    acceleration_structure, texture_2d, texture_depth_2d, uniform_buffer,
};
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
    BlendComponent, BlendFactor, BlendOperation, BlendState, Buffer, BufferDescriptor,
    BufferId, BufferUsages, CachedRenderPipelineId, ColorTargetState, ColorWrites,
    Extent3d, FragmentState, LoadOp, Operations, PipelineCache,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor,
    ShaderStages, StoreOp, Texture, TextureDescriptor, TextureDimension, TextureFormat,
    TextureSampleType, TextureUsages, TextureView, TextureViewDescriptor, TextureViewId,
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::view::{
    ExtractedView, RetainedViewEntity, ViewTarget, ViewUniform, ViewUniformOffset,
    ViewUniforms,
};
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};
use bevy::shader::ShaderDefVal;
use crate::fitted_lights::GridLight;
use crate::lifecycle_view::SceneCamera;
use crate::prepasses::{
    DeclarePrepassNeeds, DepthCoverage, DerivedPrepasses, Need, PrepassNeeds,
};
use crate::ray_structures::{RayQueries, RayStructures};
use crate::rolloff::LightingMode;
use crate::scene::{BladeLights, SceneContent, SceneLights};
const SHADER: Handle<Shader> = uuid_handle!("8c3f1d90-4a2b-4e78-9d12-6f0e3a5b8c74");
const MAX_LIGHTS: usize = 32;
const MAX_DIST: f32 = 36.0;
const LOCAL_DENSITY: f32 = 0.0065;
const SUN_DENSITY: f32 = 0.009;
const UNIFORM_BYTES: usize = 1648;
/// System set grouping `volumetrics::pass` between `MainPass` and `EarlyPostProcess`.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct VolumetricsPass;
/// Marks a single-sample linear HDR scene camera eligible for volumetric scattering.
#[derive(Component, ExtractComponent, Clone, Copy)]
#[extract_app(bevy::render::RenderApp)]
pub(crate) struct VolumetricsEnabled;
/// Fitted lights of the active scene kept on CPU for volumetric selection (`scene.rs`).
#[derive(Resource, Default)]
pub(crate) struct FittedVolumeLights(pub(crate) Vec<GridLight>);
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct VolLight {
    pub(crate) pos_radius: Vec4,
    pub(crate) color_strength: Vec4,
    pub(crate) aim_cone: Vec4,
}
/// Extracted frame parameters consumed by `volumetrics.wesl`.
#[derive(Resource, ExtractResource, Clone)]
#[extract_app(bevy::render::RenderApp)]
pub(crate) struct VolumetricState {
    pub(crate) sun_dir: Vec4,
    pub(crate) sun_color: Vec4,
    pub(crate) sun2_dir: Vec4,
    pub(crate) sun2_color: Vec4,
    pub(crate) light_count: u32,
    pub(crate) lights: [VolLight; MAX_LIGHTS],
}
impl Default for VolumetricState {
    fn default() -> Self {
        todo!()
    }
}
fn debug_mode() -> u32 {
    todo!()
}
pub struct VolumetricsPlugin;
impl Plugin for VolumetricsPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
#[allow(clippy::type_complexity)]
fn mark(
    lighting: Option<Res<LightingMode>>,
    visual: Option<Res<crate::visual_settings::VisualSettings>>,
    mut needs: ResMut<PrepassNeeds>,
    cameras: Query<
        (Entity, Has<Hdr>, &Msaa, Has<VolumetricsEnabled>),
        (SceneCamera, With<DerivedPrepasses>),
    >,
    mut commands: Commands,
) {
    todo!()
}
#[allow(clippy::too_many_arguments)]
fn gather_volumetric_lights(
    lighting: Option<Res<LightingMode>>,
    visual: Option<Res<crate::visual_settings::VisualSettings>>,
    scene: Option<Res<SceneContent>>,
    fitted: Res<FittedVolumeLights>,
    scene_lights: Option<Res<SceneLights>>,
    blades: Option<Res<BladeLights>>,
    fog_grid: Option<Res<crate::fog_grid::FogGridArea>>,
    air: Option<Res<crate::weather_air::AirNow>>,
    cameras: Query<(&GlobalTransform, Has<VolumetricsEnabled>), SceneCamera>,
    mut candidates: Local<Vec<(f32, VolLight)>>,
    mut state: ResMut<VolumetricState>,
) {
    todo!()
}
#[derive(Resource)]
struct Pipeline {
    march_layout: BindGroupLayoutDescriptor,
    march_rt_layout: Option<BindGroupLayoutDescriptor>,
    composite_layout: BindGroupLayoutDescriptor,
    fullscreen: FullscreenShader,
    march_id: CachedRenderPipelineId,
    march_rt_id: Option<CachedRenderPipelineId>,
    composite_ids: HashMap<(TextureFormat, bool), CachedRenderPipelineId>,
}
#[derive(Component)]
struct PipelineId {
    march: CachedRenderPipelineId,
    march_rt: Option<CachedRenderPipelineId>,
    composite: CachedRenderPipelineId,
}
struct ViewVolumetricsCache {
    uniform_buf: Buffer,
    half_tex: Texture,
    half_view: TextureView,
    half_size: UVec2,
    march_bind_groups: Vec<((TextureViewId, BufferId), BindGroup)>,
    march_rt_bind_groups: Vec<((TextureViewId, BufferId), BindGroup)>,
    comp_bind_groups: Vec<((TextureViewId, TextureViewId, BufferId), BindGroup)>,
}
fn create_half_target(device: &RenderDevice, size: UVec2) -> (Texture, TextureView) {
    todo!()
}
fn init(
    mut commands: Commands,
    cache: Res<PipelineCache>,
    fullscreen: Res<FullscreenShader>,
) {
    todo!()
}
fn prepare(
    mut commands: Commands,
    cache: Res<PipelineCache>,
    mut pipeline: ResMut<Pipeline>,
    views: Query<(Entity, &ExtractedView), With<VolumetricsEnabled>>,
) {
    todo!()
}
fn write_words(bytes: &mut [u8], at: &mut usize, words: [u32; 4]) {
    todo!()
}
/// Frustum-culled volumetric draw plan for the active camera.
#[derive(Clone, Debug)]
pub(crate) struct CulledVolumetrics {
    pub(crate) sun1_visible: bool,
    pub(crate) sun2_visible: bool,
    pub(crate) lights: Vec<VolLight>,
    /// Optional tight viewport-pixel scissor `[x, y, w, h]` when no suns are
    /// visible and visible local light spheres cover a strict sub-rect of the
    /// viewport. `None` means draw full viewport.
    pub(crate) scissor: Option<[u32; 4]>,
}
/// Tests whether any ray inside a perspective view frustum can have a positive
/// dot product with world-space `sun_dir`.
pub(crate) fn sun_in_frustum(view_from_world: Mat4, proj: Mat4, sun_dir: Vec3) -> bool {
    todo!()
}
/// Frustum-culls volumetric suns and local light spheres against `extracted`,
/// sorts surviving lights by front-of-sphere distance `(|to_c| - radius)`
/// ascending for exact shader early-break, and computes a conservative
/// screen-space scissor rectangle when only local lights are visible.
pub(crate) fn cull_volumetrics(
    state: &VolumetricState,
    world_from_view: Mat4,
    proj: Mat4,
    bounds: UVec4,
) -> CulledVolumetrics {
    todo!()
}
fn pack_uniform(
    state: &VolumetricState,
    culled: Option<&CulledVolumetrics>,
    cam_pos: Vec3,
    bounds: UVec4,
    frame_count: u32,
    strength: f32,
    quality: u32,
) -> [u8; UNIFORM_BYTES] {
    todo!()
}
type VolumetricsView = (
    &'static ExtractedView,
    &'static ExtractedCamera,
    &'static ViewTarget,
    &'static ViewUniformOffset,
    &'static ViewPrepassTextures,
    Option<&'static MainPassResolutionOverride>,
    &'static PipelineId,
);
#[allow(clippy::too_many_arguments)]
fn pass(
    view: ViewQuery<VolumetricsView, With<VolumetricsEnabled>>,
    pipeline: Option<Res<Pipeline>>,
    visual: Option<Res<crate::visual_settings::VisualSettings>>,
    state: Res<VolumetricState>,
    queries: Option<Res<RayQueries>>,
    structures: Option<Res<RayStructures>>,
    view_uniforms: Res<ViewUniforms>,
    frame: Res<FrameCount>,
    compiled: Res<crate::warmup::Compiled>,
    cache: Res<PipelineCache>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    pass_times: Option<Res<crate::pass_times::PassTimes>>,
    mut view_cache: Local<HashMap<RetainedViewEntity, ViewVolumetricsCache>>,
    mut ctx: RenderContext,
) {
    todo!()
}
/// Evaluates the Henyey-Greenstein scattering phase function for cosine angle `cos_theta`
/// and asymmetry factor `g` in `(-1, 1)`.
#[cfg_attr(not(feature = "probes"), allow(dead_code))]
pub(crate) fn hg_phase(cos_theta: f32, g: f32) -> f32 {
    todo!()
}
