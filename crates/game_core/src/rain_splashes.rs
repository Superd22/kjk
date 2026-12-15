//! Rain splashes where the drops land (`rain_splashes.wesl`).
//!
//! The splashes are placed and drawn on the GPU, right after the opaque pass
//! and before the screen-space reflections, from what that pass left: the
//! depth prepass says where the surfaces are, the normal prepass which way
//! they face, and the drawn frame how much light falls there and whether a
//! spot is a puddle (its alpha tag). Nothing on the CPU knows where the
//! Hawk's hull or a crate's top is, and the area's lights are baked into the
//! frame rather than kept as a list, so the frame is the one place that
//! knows both. A splash out of the camera's sight is not needed, so placing
//! them from the screen loses nothing.
//!
//! A slot of `SLOT_BYTES` holds one splash. Each slot lands a drop at a
//! world-fixed point of a square window around the camera once per cycle, so
//! a splash stays where it fell while the camera moves.
//!
//! A splash is drawn from a sheet of frames (`rain_splash_sheet.png`): a drop
//! hitting a thin film of water and a drop hitting a puddle, simulated and
//! rendered in Blender, seen from four sides and from above.
//!
//! Splashes appear only in an area whose look file has a `[rain]` table, and
//! only inside its `[[rain_zone]]` boxes. The `[rain_splashes]` table sets how
//! many fall, how big and how bright they are.
use std::collections::HashMap;
use std::num::NonZeroU64;
use std::sync::Arc;
use crate::shader_checks::load_internal_asset;
use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::camera::Hdr;
use bevy::core_pipeline::core_3d::main_opaque_pass_3d;
use bevy::core_pipeline::prepass::ViewPrepassTextures;
use bevy::core_pipeline::{Core3d, Core3dSystems};
use bevy::image::{
    ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor,
};
use bevy::prelude::*;
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::binding_types::{
    sampler, storage_buffer_read_only, storage_buffer_read_only_sized,
    storage_buffer_sized, texture_2d, texture_depth_2d, uniform_buffer,
    uniform_buffer_sized,
};
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
    BlendComponent, BlendFactor, BlendOperation, BlendState, Buffer, BufferDescriptor,
    BufferId, BufferUsages, CachedComputePipelineId, CachedRenderPipelineId,
    ColorTargetState, ColorWrites, ComputePassDescriptor, ComputePipelineDescriptor,
    Extent3d, FragmentState, LoadOp, Operations, PipelineCache,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor,
    SamplerBindingType, ShaderStages, StoreOp, TextureDimension, TextureFormat,
    TextureSampleType, TextureViewId, VertexState,
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::storage::GpuShaderBuffer;
use bevy::render::texture::GpuImage;
use bevy::render::view::{
    ExtractedView, RetainedViewEntity, ViewTarget, ViewUniform, ViewUniformOffset,
    ViewUniforms,
};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::shader::ShaderDefVal;
use crate::lifecycle_view::SceneCamera;
use crate::prepasses::{
    DeclarePrepassNeeds, DepthCoverage, DerivedPrepasses, Need, PrepassNeeds,
};
use crate::scene::SceneContent;
use crate::ssr::SsrPass;
const SHADER: Handle<Shader> = uuid_handle!("c4d1e8a2-5b7f-4e39-9a06-2f8b1d7c3e54");
const SHEET: Handle<Image> = uuid_handle!("7a3f5c19-2e84-4b6d-9f01-c8d2e4a6b730");
const SHEET_PNG: &[u8] = include_bytes!("../textures/rain_splash_sheet.png");
/// Halvings of the sheet. Its smallest tiles are 4 by 2 texels.
const SHEET_MIPS: u32 = 6;
/// One splash on the GPU: where, its age, the surface's normal, the puddle
/// share, its light and its random number (`Splash` in the shader).
const SLOT_BYTES: u64 = 48;
const MAX_SLOTS: u32 = 65_536;
const MAX_ZONES: usize = 8;
const PARAMS_BYTES: usize = 16 * (5 + 2 * MAX_ZONES);
/// The share of a slot's cycle a splash lives at the most.
const DUTY: f32 = 0.6;
/// One extra splash slot on the GPU: two `vec4`s.
const EXTRA_BYTES: u64 = 32;
/// Splash slots that other systems place, such as rain running off a mesh
/// where its stream or drips land. The compute pass places each one as it
/// places its own, from the surface the camera sees there, and draws it with
/// the same look. Each slot lands a splash once every `period` seconds.
#[derive(Resource, Clone, Default, ExtractResource)]
#[extract_app(bevy::render::RenderApp)]
pub struct ExtraSplashes(pub Arc<Vec<ExtraSplash>>);
#[derive(Clone, Copy, Debug)]
pub struct ExtraSplash {
    /// Where it lands (Bevy world space).
    pub at: Vec3,
    pub period: f32,
    /// When in its period it lands, from 0 to 1.
    pub phase: f32,
    /// How far each landing strays from `at` (metres).
    pub spread: f32,
    /// How much brighter it is than a raindrop's splash.
    pub gain: f32,
}
/// The area's splashes, from its look file. `on` is false where it does not
/// rain.
#[derive(Resource, Clone, Default, ExtractResource)]
#[extract_app(bevy::render::RenderApp)]
pub struct SplashLook {
    pub on: bool,
    /// Splashes per square metre per second on open ground in a downpour.
    /// The weather (`weather_air.rs`) lets a share of them land, as
    /// `rain::RainIntensity` says.
    pub rate: f32,
    /// The rain amount the look file is tuned for, against which the
    /// runoff's drips splash.
    pub made_amount: f32,
    /// Splashes fall within this many metres of the camera.
    pub radius: f32,
    /// How long a splash lasts, in seconds.
    pub life: f32,
    /// The size of a splash on a floor and in a puddle, in metres. The crown
    /// stands about two thirds of it tall at its tallest.
    pub height: [f32; 2],
    /// The widest a puddle's ring spreads, in metres.
    pub ring: f32,
    /// How bright a splash is against the light of the floor around it.
    pub brightness: f32,
    /// The least light a splash keeps where the floor is black.
    pub least_light: f32,
    pub tint: Vec3,
    /// The rain zones (Bevy world space, min and max). None means rain
    /// everywhere.
    pub zones: Vec<(Vec3, Vec3)>,
}
impl SplashLook {
    fn slots(&self) -> u32 {
        todo!()
    }
}
use crate::look_file::number as get_f32;
/// The splashes of an area's look file `file`, which fall only with its
/// rain (`[rain]` with drops).
fn read_look(file: &crate::look_file::Look) -> Option<SplashLook> {
    todo!()
}
fn load_on_scene(
    scene: Option<Res<SceneContent>>,
    mut look: ResMut<SplashLook>,
    mut images: ResMut<Assets<Image>>,
) {
    todo!()
}
/// Decodes the splash sheet for an area with splashes, and lets it go in
/// an area without them.
fn load_sheet(on: bool, images: &mut Assets<Image>) {
    todo!()
}
/// The sheet with its mip chain. Each smaller level averages the colour by
/// coverage, so the clear texels around the water do not darken its edge or
/// pull its normals flat.
fn sheet_image() -> Result<Image, image::ImageError> {
    todo!()
}
/// Marks a single-sample HDR scene camera that draws rain splashes.
#[derive(Component, ExtractComponent, Clone, Copy)]
#[extract_app(bevy::render::RenderApp)]
pub struct SplashesEnabled;
/// The animation clock's seconds, which the splashes are timed by, as the
/// runoff's drops are (`rain_runoff::CLOCK`). `anim` holds it still.
#[derive(Resource, ExtractResource, Clone, Copy, Default)]
#[extract_app(bevy::render::RenderApp)]
pub struct SplashClock(pub f32);
#[allow(clippy::type_complexity)]
fn mark(
    look: Res<SplashLook>,
    (
        time,
        held,
        mut clock,
    ): (Res<Time>, Res<console::AnimationTime>, ResMut<SplashClock>),
    intensity: Res<crate::rain::RainIntensity>,
    lighting: Option<Res<crate::rolloff::LightingMode>>,
    mut needs: ResMut<PrepassNeeds>,
    cameras: Query<
        (Entity, Has<Hdr>, &Msaa, Has<SplashesEnabled>),
        (SceneCamera, With<DerivedPrepasses>),
    >,
    mut commands: Commands,
) {
    todo!()
}
pub struct RainSplashesPlugin;
impl Plugin for RainSplashesPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
#[derive(Resource)]
struct Pipeline {
    place_layout: BindGroupLayoutDescriptor,
    draw_layout: BindGroupLayoutDescriptor,
    place: CachedComputePipelineId,
    draws: HashMap<TextureFormat, CachedRenderPipelineId>,
}
#[derive(Component)]
struct DrawPipeline(CachedRenderPipelineId);
fn init(mut commands: Commands, cache: Res<PipelineCache>) {
    todo!()
}
fn prepare(
    mut commands: Commands,
    cache: Res<PipelineCache>,
    mut pipeline: ResMut<Pipeline>,
    views: Query<(Entity, &ExtractedView), With<SplashesEnabled>>,
    mut caches: ResMut<ViewCaches>,
) {
    todo!()
}
/// The views and buffers a bind group was made with: the frame, the depth,
/// the normals, the rain map and the splash sheet, then the view's uniforms
/// and the rain map's settings.
type BindKey = ([TextureViewId; 5], BufferId, BufferId);
/// Each view's splash buffers and bind groups (`ViewCache`), kept while a
/// view draws splashes (`prepare`).
#[derive(Resource, Default)]
struct ViewCaches(HashMap<RetainedViewEntity, ViewCache>);
struct ViewCache {
    params: Buffer,
    slots: Buffer,
    slot_count: u32,
    extra: Buffer,
    /// The list `extra` holds.
    extra_of: Option<Arc<Vec<ExtraSplash>>>,
    place: Vec<(BindKey, BindGroup)>,
    draw: Vec<(BindKey, BindGroup)>,
}
fn cached(
    list: &mut Vec<(BindKey, BindGroup)>,
    key: BindKey,
    make: impl FnOnce() -> BindGroup,
) -> &BindGroup {
    todo!()
}
#[allow(clippy::too_many_arguments)]
fn pass(
    view: ViewQuery<
        (
            &ExtractedView,
            &ViewTarget,
            &ViewUniformOffset,
            &ViewPrepassTextures,
            &DrawPipeline,
        ),
        With<SplashesEnabled>,
    >,
    pipeline: Option<Res<Pipeline>>,
    look: Res<SplashLook>,
    rain: Option<Res<crate::rain::RainIntensity>>,
    extra_splashes: Res<ExtraSplashes>,
    view_uniforms: Res<ViewUniforms>,
    clock: Res<SplashClock>,
    compiled: Res<crate::warmup::Compiled>,
    cache: Res<PipelineCache>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    pass_times: Option<Res<crate::pass_times::PassTimes>>,
    images: Res<RenderAssets<GpuImage>>,
    shader_buffers: Res<RenderAssets<GpuShaderBuffer>>,
    mut view_cache: ResMut<ViewCaches>,
    mut ctx: RenderContext,
) {
    todo!()
}
