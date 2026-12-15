//! Phase 6 Live ReSTIR DI compute pass (`rt_direct.wesl`).
//!
//! Performs half-resolution (960x540) spatiotemporal reservoir resampling over the
//! fitted-lights grid plus 1-spp HW RT shadow rays for Twin Suns and the chosen
//! fitted light. Enables crisp real-time lighting and shadows on unbaked areas
//! (Dune Sea, custom mods) or baked areas under `KJK_RT_DIRECT=all`.
//!
//! Only registered and compiled when `RayStructures` is available (HW RT GPUs).
//! Controlled via `KJK_RT_DIRECT=off|auto|all` (or `KJK_RT=off`) and `KJK_RT_DIRECT_DEBUG=1`.
use std::num::NonZero;
use std::sync::OnceLock;
use crate::shader_checks::load_internal_asset;
use bevy::asset::uuid_handle;
use bevy::camera::{MainPassResolutionOverride, Viewport};
use bevy::core_pipeline::prepass::ViewPrepassTextures;
use bevy::core_pipeline::{Core3d, Core3dSystems};
use bevy::diagnostic::FrameCount;
use bevy::prelude::*;
use bevy::render::camera::ExtractedCamera;
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::binding_types::{
    acceleration_structure, storage_buffer, storage_buffer_read_only,
    storage_buffer_sized, texture_2d, texture_depth_2d, uniform_buffer,
};
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
    Buffer, BufferDescriptor, BufferId, BufferUsages, CachedComputePipelineId,
    ComputePassDescriptor, ComputePipelineDescriptor, PipelineCache, ShaderStages,
    TextureSampleType, TextureViewId,
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::storage::GpuShaderBuffer;
use bevy::render::view::{ViewUniform, ViewUniformOffset, ViewUniforms};
use bevy::render::{RenderApp, RenderStartup};
use crate::lifecycle_view::SceneCamera;
use crate::light_probes::fallback_suns;
use crate::ray_structures::{RayQueries, RayStructures};
use crate::rolloff::{LightingMode, rt_direct_active_for};
use crate::scene::{SceneContent, SceneLights};
const SHADER: Handle<Shader> = uuid_handle!("4a1e8b92-6c0f-4d37-8b25-9c1d3e7f4a08");
pub const RT_DI_W: u32 = 960;
pub const RT_DI_H: u32 = 540;
pub const RT_DI_PIXELS: u32 = RT_DI_W * RT_DI_H;
const HEADER_BYTES: u64 = 64;
const TEXEL_BYTES: u64 = 48;
const RESERVOIR_BYTES: u64 = 32;
const HISTORY_BYTES: u64 = 32;
pub(crate) const OUTPUT_BYTES: u64 = HEADER_BYTES + (RT_DI_PIXELS as u64) * TEXEL_BYTES;
const RESERVOIRS_BYTES: u64 = (RT_DI_PIXELS as u64) * RESERVOIR_BYTES;
const IRRAD_HIST_BYTES: u64 = (RT_DI_PIXELS as u64) * HISTORY_BYTES;
const PARAMS_BYTES: usize = 128;
fn debug_mode() -> u32 {
    todo!()
}
#[derive(Component, ExtractComponent, Clone, Copy)]
#[extract_app(bevy::render::RenderApp)]
pub(crate) struct RtDirectEnabled;
type RtDirectBindKey = (usize, [TextureViewId; 3], [BufferId; 2]);
/// GPU buffers and compute pipelines for ReSTIR DI.
#[derive(Resource)]
pub struct RtDirectResources {
    output: Buffer,
    res_temp: Buffer,
    res_history: [Buffer; 2],
    irrad_history: [Buffer; 2],
    params_buf: Buffer,
    parity: usize,
    last_gen: u32,
    last_dims: UVec2,
    was_active: bool,
    layout: BindGroupLayoutDescriptor,
    initial_pipeline: CachedComputePipelineId,
    spatial_pipeline: CachedComputePipelineId,
    bind_groups: Vec<(RtDirectBindKey, BindGroup)>,
}
impl RtDirectResources {
    pub(crate) fn output(&self) -> &Buffer {
        todo!()
    }
}
/// Extracted frame state controlling `rt_direct.wesl`.
#[derive(Resource, ExtractResource, Clone, Default)]
#[extract_app(bevy::render::RenderApp)]
struct RtDirectState {
    active: bool,
    force_baked: bool,
    debug: u32,
    generation: u32,
    sun1_dir_on: Vec4,
    sun1_col: Vec4,
    sun2_dir_on: Vec4,
    sun2_col: Vec4,
}
pub struct RtDirectPlugin;
impl Plugin for RtDirectPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
    fn finish(&self, app: &mut App) {
        todo!()
    }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_state(
    lighting: Option<Res<LightingMode>>,
    visual: Option<Res<crate::visual_settings::VisualSettings>>,
    queries: Option<Res<RayQueries>>,
    scene: Option<Res<SceneContent>>,
    scene_lights: Option<Res<SceneLights>>,
    cameras: Query<
        (Entity, Has<bevy::camera::Hdr>, &Msaa, Has<RtDirectEnabled>),
        SceneCamera,
    >,
    mut last_gen: Local<(u32, bool)>,
    mut state: ResMut<RtDirectState>,
    mut commands: Commands,
) {
    todo!()
}
fn init(mut commands: Commands, device: Res<RenderDevice>, cache: Res<PipelineCache>) {
    todo!()
}
fn write_words(bytes: &mut [u8], at: &mut usize, words: [u32; 4]) {
    todo!()
}
fn pack_params(
    state: &RtDirectState,
    active_dims: UVec2,
    bounds: Vec4,
    tex_dims: UVec2,
    frame: u32,
    reset: bool,
) -> [u8; PARAMS_BYTES] {
    todo!()
}
type RtDirectView = (
    &'static ExtractedCamera,
    &'static ViewUniformOffset,
    &'static ViewPrepassTextures,
    Option<&'static MainPassResolutionOverride>,
);
#[allow(clippy::too_many_arguments)]
fn pass(
    view: Option<ViewQuery<RtDirectView, With<RtDirectEnabled>>>,
    state: Res<RtDirectState>,
    queries: Res<RayQueries>,
    res: Option<ResMut<RtDirectResources>>,
    structures: Option<Res<RayStructures>>,
    shader_buffers: Res<RenderAssets<GpuShaderBuffer>>,
    view_uniforms: Res<ViewUniforms>,
    frame: Res<FrameCount>,
    compiled: Res<crate::warmup::Compiled>,
    cache: Res<PipelineCache>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    mut ctx: RenderContext,
) {
    todo!()
}
/// CPU probes for ReSTIR octahedral encoding & reservoir invariants.
#[cfg(feature = "probes")]
pub fn probes() -> sim::probe::Checks {
    todo!()
}
