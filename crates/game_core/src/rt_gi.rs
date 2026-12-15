//! Phase 6 Live Diffuse Global Illumination (2-Cascade Clipmap DDGI) compute pass (`rt_gi.wesl`).
//!
//! Runs two scrolling toroidal cascades centered on the scene camera:
//! - Far cascade (C1): 16x16x16 probes at [8.0, 4.0, 8.0] m (128x64x128 m span),
//!   updated first with 4-frame temporal staggering and 16-frame sleep for invalid/occluded probes.
//! - Near cascade (C0): 16x8x16 probes at [2.25, 2.0, 2.25] m (36x16x36 m span),
//!   updated second so newly scrolled probes seed seamlessly from C1 and C0 multi-bounce reads C1.
//!   When only RT Reflections is enabled (RT GI off), only C1 runs.
//!
//! Uses 64-thread workgroups (2 probes x 32 rays/probe) and HW ray queries (`wgpu_ray_query`)
//! against static scene geometry (rooms, placeables, and doors; characters excluded via mask 6)
//! in `RayStructures` to accumulate:
//! - Static+dynamic diffuse GI for unbaked / RT-direct areas
//! - Dynamic-only combat bounce GI (lightsabers, blasters, explosions) in C0, gated by CPU combat bounds
//! - Clamped Chebyshev radial visibility moments & automatic probe relocation
//!
//! Only registered and compiled when `RayStructures` is available (HW RT GPUs).
//! Controlled via `KJK_RTGI=off` (or `KJK_RT=off`), `KJK_RTGI_STRENGTH=<f32>`,
//! and `KJK_RTGI_DEBUG=1|2`.
use std::num::NonZero;
use std::sync::OnceLock;
use crate::shader_checks::load_internal_asset;
use bevy::asset::uuid_handle;
use bevy::core_pipeline::{Core3d, Core3dSystems};
use bevy::prelude::*;
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::binding_types::{
    acceleration_structure, storage_buffer_read_only, storage_buffer_sized,
    uniform_buffer,
};
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
    Buffer, BufferDescriptor, BufferId, BufferUsages, CachedComputePipelineId,
    ComputePassDescriptor, ComputePipelineDescriptor, PipelineCache, ShaderStages,
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::storage::GpuShaderBuffer;
use bevy::render::{RenderApp, RenderStartup};
use crate::lifecycle_view::SceneCamera;
use crate::light_probes::fallback_suns;
use crate::material::{AREA_LIGHTS, AreaLights, LIGHT_COMBAT, LightList};
use crate::ray_structures::{RayQueries, RayStructures};
use crate::rolloff::{LightingMode, linear_main_active};
use crate::scene::{SceneContent, SceneLights};
const SHADER: Handle<Shader> = uuid_handle!("9f4c2a18-7d3e-4b02-9a61-3e8d7f5b2c19");
pub const DDGI_NEAR_DIM_X: u32 = 16;
pub const DDGI_NEAR_DIM_Y: u32 = 8;
pub const DDGI_NEAR_DIM_Z: u32 = 16;
pub const DDGI_NEAR_COUNT: u32 = DDGI_NEAR_DIM_X * DDGI_NEAR_DIM_Y * DDGI_NEAR_DIM_Z;
pub const DDGI_NEAR_SPACING: [f32; 3] = [2.25, 2.0, 2.25];
pub const DDGI_FAR_DIM_X: u32 = 16;
pub const DDGI_FAR_DIM_Y: u32 = 16;
pub const DDGI_FAR_DIM_Z: u32 = 16;
pub const DDGI_FAR_COUNT: u32 = DDGI_FAR_DIM_X * DDGI_FAR_DIM_Y * DDGI_FAR_DIM_Z;
pub const DDGI_FAR_SPACING: [f32; 3] = [8.0, 4.0, 8.0];
pub const DDGI_TOTAL_COUNT: u32 = DDGI_NEAR_COUNT + DDGI_FAR_COUNT;
/// Two probes (2 x 32 rays = 64 threads) per compute workgroup for full SM/wave64 occupancy.
const PROBES_PER_WG: u32 = 2;
/// Shared ray distance (m) for both cascades so C0 and C1 agree on sky vs geometry hits.
const MAX_RAY_DIST: f32 = 40.0;
/// Sun occlusion ray reach (m), matching `rt_direct.wesl`'s `SUN_REACH`.
const SUN_REACH: f32 = 42.0;
/// Per-cascade Chebyshev moment distance clamps (~1.5x cell diagonal) to keep variance sharp.
const NEAR_MOMENT_CAP: f32 = 5.65;
const FAR_MOMENT_CAP: f32 = 18.0;
/// Per-cascade temporal hysteresis (C1 is staggered 4x, so its alpha is larger per update).
const ALPHA_NEAR: f32 = 0.08;
const ALPHA_DYN: f32 = 0.24;
const ALPHA_FAR: f32 = 0.22;
/// Hysteresis in cells around each snap boundary to prevent origin ping-pong during bob/jumps.
const ORIGIN_HYSTERESIS: f32 = 0.25;
/// Frames after the last combat light during which dynamic bounce GI decays to zero.
const COMBAT_TAIL_FRAMES: u32 = 48;
/// Extra bounce reach (m) added around the active combat light bounding sphere.
const COMBAT_BOUNCE_MARGIN: f32 = 12.0;
/// Header (128 B) + 6,144 probes * (3 * 6 * 16 + 32 = 320 B) = 1,966,208 B.
const HEADER_BYTES: u64 = 128;
const PROBE_BYTES: u64 = 320;
pub(crate) const VOLUME_BYTES: u64 = HEADER_BYTES
    + (DDGI_TOTAL_COUNT as u64) * PROBE_BYTES;
/// `DdgiHeader` (128 B = 8 vec4) + 4 sun vec4s (64 B) + `combat_bounds` (16 B) = 208 B (13 vec4).
const PARAMS_BYTES: usize = 208;
fn debug_mode() -> u32 {
    todo!()
}
/// Symmetrically snaps a cascade origin along one axis with hysteresis.
///
/// Guarantees `|center / spacing - (origin + dim / 2)| <= 0.5 + ORIGIN_HYSTERESIS`
/// so both ends of `[origin, origin + dim - 1]` keep at least `dim / 2 - 1.25`
/// cells of margin around the continuous center.
fn snap_origin_axis(center: f32, spacing: f32, dim: u32, prev: Option<i32>) -> i32 {
    todo!()
}
fn snap_origin(
    center: Vec3,
    spacing: [f32; 3],
    dims: [u32; 3],
    prev: Option<IVec3>,
) -> IVec3 {
    todo!()
}
/// Computes a conservative world-space bounding sphere `(center, radius)` around all active
/// combat lights plus `COMBAT_BOUNCE_MARGIN`, or `Vec4::ZERO` when no combat lights exist.
fn combat_bounding_sphere(area: Option<&AreaLights>) -> (bool, Vec4) {
    todo!()
}
/// Marks the one scene camera whose view updates the DDGI volume, so the probe update runs
/// once per frame and not again for every overlay camera.
#[derive(Component, ExtractComponent, Clone, Copy)]
#[extract_app(bevy::render::RenderApp)]
pub(crate) struct RtGiEnabled;
/// GPU buffer and compute pipelines backing the live 2-cascade DDGI volume.
#[derive(Resource)]
pub struct RtGiResources {
    volume: Buffer,
    params_buf: Buffer,
    layout: BindGroupLayoutDescriptor,
    far_pipeline: CachedComputePipelineId,
    near_pipeline: CachedComputePipelineId,
    bind_groups: Vec<([BufferId; 4], BindGroup)>,
    was_active: bool,
    frame_counter: u32,
}
impl RtGiResources {
    pub(crate) fn volume(&self) -> &Buffer {
        todo!()
    }
}
/// Frame parameters extracted from main world into render world for `rt_gi.wesl`.
#[derive(Resource, ExtractResource, Clone, Default)]
#[extract_app(bevy::render::RenderApp)]
struct RtGiState {
    active: bool,
    c1_only: bool,
    skip_far: bool,
    skip_near: bool,
    flags: i32,
    near_origin: IVec3,
    far_origin: IVec3,
    cam_center: Vec3,
    sky_ambient: Vec4,
    sun1_dir_on: Vec4,
    sun1_col: Vec4,
    sun2_dir_on: Vec4,
    sun2_col: Vec4,
    combat_bounds: Vec4,
    generation: u32,
    strength: f32,
}
pub struct RtGiPlugin;
impl Plugin for RtGiPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
    fn finish(&self, app: &mut App) {
        todo!()
    }
}
fn decode_22_color(c: [f32; 3]) -> Vec3 {
    todo!()
}
#[allow(clippy::too_many_arguments)]
fn update_state(
    lighting: Option<Res<LightingMode>>,
    visual: Option<Res<crate::visual_settings::VisualSettings>>,
    queries: Option<Res<RayQueries>>,
    scene: Option<Res<SceneContent>>,
    scene_lights: Option<Res<SceneLights>>,
    area_lights: Option<Res<AreaLights>>,
    msaa_q: Query<&Msaa, SceneCamera>,
    cam_q: Query<(Entity, &GlobalTransform, Has<RtGiEnabled>), SceneCamera>,
    mut last_gen: Local<(u32, bool, bool)>,
    mut prev_origins: Local<Option<(IVec3, IVec3)>>,
    mut combat_tail: Local<u32>,
    mut state: ResMut<RtGiState>,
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
fn pack_params(state: &RtGiState, frame: u32) -> [u8; PARAMS_BYTES] {
    todo!()
}
#[allow(clippy::too_many_arguments)]
fn update_pass(
    view: Option<ViewQuery<(), With<RtGiEnabled>>>,
    state: Res<RtGiState>,
    queries: Res<RayQueries>,
    res: Option<ResMut<RtGiResources>>,
    structures: Option<Res<RayStructures>>,
    shader_buffers: Res<RenderAssets<GpuShaderBuffer>>,
    compiled: Res<crate::warmup::Compiled>,
    cache: Res<PipelineCache>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    mut ctx: RenderContext,
) {
    todo!()
}
/// CPU verification probes for 2-cascade DDGI toroidal mapping, symmetric origin hysteresis,
/// Chebyshev visibility, relocation bounds, and buffer byte layout.
#[cfg(feature = "probes")]
pub fn probes() -> sim::probe::Checks {
    todo!()
}
