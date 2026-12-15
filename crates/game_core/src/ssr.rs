//! Screen-Space Reflections pass (`ssr.wesl`) for single-sample linear HDR cameras.
//!
//! Runs immediately after `main_opaque_pass_3d` and before transparent / legacy
//! blend / transmissive passes (`heat_haze`, `legacy_blend`, `main_transparent_pass_3d`).
//! Smooth / metallic / env-mapped opaque surfaces encode `(r_bin << 4 | s_bin) + 2.0`
//! into `ViewTarget.a` inside `odyssey.wesl`; this pass raymarches only those pixels
//! against `depth_prepass_texture`, reads HDR radiance and the main pass's own
//! shading normals (`detail_normals`, falling back to `normal_prepass_texture`
//! where no surface wrote one), blends Fresnel reflections into `ViewTarget`,
//! and restores `alpha = 1.0`.
//!
//! Controlled via `KJK_SSR=off` (or `KJK_PHASE5=off`) and `KJK_SSR_DEBUG=1`.
use std::collections::HashMap;
use std::num::NonZero;
use std::sync::OnceLock;
use crate::shader_checks::load_internal_asset;
use bevy::asset::uuid_handle;
use bevy::camera::{Hdr, MainPassResolutionOverride, Viewport};
use bevy::core_pipeline::core_3d::{main_opaque_pass_3d, main_transparent_pass_3d};
use bevy::core_pipeline::prepass::ViewPrepassTextures;
use bevy::core_pipeline::{Core3d, Core3dSystems, FullscreenShader};
use bevy::diagnostic::FrameCount;
use bevy::prelude::*;
use bevy::render::camera::{ExtractedCamera, TemporalJitter};
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::binding_types::{
    acceleration_structure, sampler, storage_buffer_read_only,
    storage_buffer_read_only_sized, texture_2d, texture_depth_2d, uniform_buffer,
};
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
    Buffer, BufferDescriptor, BufferId, BufferUsages, CachedRenderPipelineId,
    ColorTargetState, ColorWrites, Extent3d, FilterMode, FragmentState, LoadOp,
    Operations, PipelineCache, RenderPassColorAttachment, RenderPassDescriptor,
    RenderPipelineDescriptor, Sampler, SamplerBindingType, SamplerDescriptor,
    ShaderStages, ShaderType, StoreOp, Texture, TextureDescriptor, TextureDimension,
    TextureFormat, TextureSampleType, TextureUsages, TextureView, TextureViewDescriptor,
    TextureViewId,
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::storage::GpuShaderBuffer;
use bevy::render::texture::GpuImage;
use bevy::render::view::{
    ExtractedView, RetainedViewEntity, ViewTarget, ViewUniform, ViewUniformOffset,
    ViewUniforms,
};
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};
use bevy::shader::ShaderDefVal;
use crate::detail_normals::{MainOpaquePass, ViewDetailNormals};
use crate::lifecycle_view::SceneCamera;
use crate::material::{AREA_LIGHTS, LightList};
use crate::prepasses::{
    DeclarePrepassNeeds, DepthCoverage, DerivedPrepasses, Need, PrepassNeeds,
};
use crate::ray_structures::{RayQueries, RayStructures};
use crate::rolloff::LightingMode;
use crate::rt_gi::RtGiResources;
const SHADER: Handle<Shader> = uuid_handle!("3f8a1e62-7c4d-4b90-8a53-1d2e7c9f4b01");
/// System set grouping `ssr::pass` between `main_opaque_pass_3d` and transparents.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct SsrPass;
/// Marks a single-sample linear HDR scene camera eligible for Screen-Space Reflections.
#[derive(Component, ExtractComponent, Clone, Copy)]
#[extract_app(bevy::render::RenderApp)]
pub(crate) struct SsrEnabled;
#[derive(Clone, Copy, ShaderType)]
struct SsrParams {
    bounds: UVec4,
    frame_debug: UVec4,
    wave_time: Vec4,
    surroundings: Vec4,
    surroundings_sphere: Vec4,
}
/// The size of `SsrParams` in the uniform buffer. Its fields are whole
/// 16-byte vectors, so it has no padding, and `pass` writes them in order.
const PARAMS_BYTES: usize = 80;
const _: () = assert!(std::mem::size_of::< SsrParams > () == PARAMS_BYTES);
fn debug_mode() -> u32 {
    todo!()
}
fn rt_debug_mode() -> u32 {
    todo!()
}
pub struct SsrPlugin;
impl Plugin for SsrPlugin {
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
        (Entity, Has<Hdr>, &Msaa, Has<SsrEnabled>),
        (SceneCamera, With<DerivedPrepasses>),
    >,
    mut commands: Commands,
) {
    todo!()
}
#[derive(Resource)]
struct Pipeline {
    layout: BindGroupLayoutDescriptor,
    rt_layout: Option<BindGroupLayoutDescriptor>,
    composite_layout: BindGroupLayoutDescriptor,
    /// Group 1 of the trace: what the main pass knows of each pixel's
    /// surface, its shading normal (`detail_normals`).
    surface_layout: BindGroupLayoutDescriptor,
    /// Group 1 of the trace in an area with surroundings: the shading
    /// normal, then the picture of the surroundings (`surroundings`).
    surroundings_layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    fullscreen: FullscreenShader,
    /// The trace pipelines (`TraceKey`).
    trace_ids: HashMap<TraceKey, CachedRenderPipelineId>,
    half_composite_ids: HashMap<TextureFormat, CachedRenderPipelineId>,
}
/// What a trace pipeline is built for.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct TraceKey {
    /// The view's format for a full-size trace, which writes the frame.
    /// None for a half-size trace, which writes `ssr_half`.
    format: Option<TextureFormat>,
    /// Whether the reflections that miss are ray traced.
    rt: bool,
    /// Whether the area has surroundings (`surroundings`).
    surroundings: bool,
    /// Whether the area has rain (`rain::RainArea`), whose rings bend the
    /// puddles' reflections (`RAIN_RINGS`).
    rain: bool,
}
#[derive(Component, Clone, Copy, PartialEq, Eq)]
struct PipelineId {
    full: Option<CachedRenderPipelineId>,
    half_trace: Option<CachedRenderPipelineId>,
    half_composite: Option<CachedRenderPipelineId>,
}
type SsrTraceBindKey = ([TextureViewId; 4], BufferId, Option<BufferId>, bool);
type SsrCompBindKey = [TextureViewId; 2];
/// The shading normal's view and the surroundings' view, if any.
type SsrSurfaceBindKey = (TextureViewId, Option<TextureViewId>);
struct ViewSsrCache {
    param_buf: Buffer,
    half_target: Option<(Texture, TextureView, UVec2)>,
    trace_bind_groups: Vec<(SsrTraceBindKey, BindGroup)>,
    comp_bind_groups: Vec<(SsrCompBindKey, BindGroup)>,
    surface_bind_group: Option<(SsrSurfaceBindKey, BindGroup)>,
}
fn create_half_target(
    device: &RenderDevice,
    size: UVec2,
) -> (Texture, TextureView, UVec2) {
    todo!()
}
fn init(
    mut commands: Commands,
    device: Res<RenderDevice>,
    fullscreen: Res<FullscreenShader>,
) {
    todo!()
}
/// The trace pipeline `key` asks for, queued the first time.
fn trace_pipeline(
    pipeline: &mut Pipeline,
    cache: &PipelineCache,
    key: TraceKey,
    ss_opt: bool,
) -> CachedRenderPipelineId {
    todo!()
}
/// Whether the area's surroundings picture is on the GPU. The reflection
/// pass is built and drawn without it until it is.
fn surroundings_on_gpu<'a>(
    surroundings: Option<&crate::surroundings::AreaSurroundings>,
    gpu_images: &'a RenderAssets<GpuImage>,
) -> Option<&'a GpuImage> {
    todo!()
}
#[allow(clippy::too_many_arguments)]
fn prepare(
    mut commands: Commands,
    cache: Res<PipelineCache>,
    visual: Option<Res<crate::visual_settings::VisualSettings>>,
    queries: Option<Res<RayQueries>>,
    (
        surroundings,
        rain,
    ): (
        Option<Res<crate::surroundings::AreaSurroundings>>,
        Option<Res<crate::rain::RainArea>>,
    ),
    gpu_images: Res<RenderAssets<GpuImage>>,
    mut pipeline: ResMut<Pipeline>,
    views: Query<(Entity, &ExtractedView, Option<&PipelineId>), With<SsrEnabled>>,
) {
    todo!()
}
type SsrView = (
    &'static ExtractedView,
    &'static ExtractedCamera,
    &'static ViewTarget,
    &'static ViewUniformOffset,
    &'static ViewPrepassTextures,
    Option<&'static MainPassResolutionOverride>,
    &'static PipelineId,
    &'static ViewDetailNormals,
    Has<TemporalJitter>,
);
type SsrRtRes<'w> = (
    Option<Res<'w, RayQueries>>,
    Option<Res<'w, RayStructures>>,
    Option<Res<'w, RtGiResources>>,
);
/// The shader buffers, and how much rain falls now with its clock.
type SsrRainRes<'w> = (
    Res<'w, RenderAssets<GpuShaderBuffer>>,
    Option<Res<'w, crate::rain::RainIntensity>>,
    Option<Res<'w, crate::rain::RainClock>>,
);
#[allow(clippy::too_many_arguments)]
fn pass(
    view: ViewQuery<SsrView, With<SsrEnabled>>,
    pipeline: Option<Res<Pipeline>>,
    visual: Option<Res<crate::visual_settings::VisualSettings>>,
    view_uniforms: Res<ViewUniforms>,
    frame: Res<FrameCount>,
    time: Res<Time>,
    gpu_images: Res<RenderAssets<GpuImage>>,
    (shader_buffers, rain, rain_clock): SsrRainRes<'_>,
    (queries, structures, rt_gi): SsrRtRes<'_>,
    surroundings: Option<Res<crate::surroundings::AreaSurroundings>>,
    compiled: Res<crate::warmup::Compiled>,
    cache: Res<PipelineCache>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    mut view_cache: Local<HashMap<RetainedViewEntity, ViewSsrCache>>,
    mut ctx: RenderContext,
) {
    todo!()
}
/// Maximum short edge (pixels) of the half-resolution SSR trace under
/// `KJK_SS_OPT`. A 4K frame traces at 1280x720 in place of 1920x1080, which
/// is 2.25 times fewer rays. Frames up to 1440 pixels tall, ultrawide ones
/// included, keep their full half resolution.
pub(crate) const HALF_MAX_SHORT_EDGE: u32 = 720;
pub(crate) fn half_target_size(vp_w: u32, vp_h: u32, ss_opt: bool) -> UVec2 {
    todo!()
}
/// Pack `(roughness, refl)` into an exact `f16` opaque alpha tag (`>= 3.0`),
/// matching `odyssey.wesl` and `ssr.wesl`. Returns `1.0` when surface should not
/// receive SSR.
#[cfg_attr(not(feature = "probes"), allow(dead_code))]
pub(crate) fn pack_alpha(roughness: f32, refl: f32) -> f32 {
    todo!()
}
/// Unpack `(roughness, refl)` from `ViewTarget.a` as `ssr.wesl` does.
#[cfg_attr(not(feature = "probes"), allow(dead_code))]
pub(crate) fn unpack_alpha(alpha: f32) -> Option<(f32, f32)> {
    todo!()
}
