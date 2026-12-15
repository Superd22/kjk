//! Rain that runs off the area's meshes and drips or pours from their
//! edges (`rain_runoff.wesl`).
//!
//! When an area loads, `build` finds the drip edges of its static meshes
//! (rooms, doors and placeables) and how much water reaches each one:
//!
//! 1. The meshes' vertices are welded by position, since KOTOR meshes
//!    repeat a vertex along every seam of their texture mapping.
//! 2. Each face that faces up or sideways catches the rain that falls on it
//!    (its area seen from above, times `RainExposure`), and its water runs
//!    downhill: along gravity projected on the face. The water leaves the
//!    face across the edges that downhill points out of, each taking its
//!    share of the flow through it.
//! 3. Water that crosses into a face that faces up or sideways joins that
//!    face's water. Water that crosses an open edge (one with no face on its
//!    other side), or an edge into a face that points down, leaves the mesh
//!    there. Such an edge is a drip edge. Water that meets a face whose
//!    downhill comes back toward it (a floor meeting a wall) stays in the
//!    crease.
//!
//! The faces are visited from the top of the flow down, so a face's water
//! has been gathered before it passes the water on.
//!
//! Each drip edge becomes one or more drip points. A point with little
//! water lets drops hang under the edge and fall almost straight down. A
//! point with more than `stream_at` keeps the film's speed and pours in a
//! thin ribbon along a ballistic arc, under gravity and the look file's
//! wind. A point with more than `sheet_at` hangs a thin sheet off its
//! stretch of edge, which splits into wandering fingers and pours on as
//! streams. The arc is traced against the meshes on the CPU, so the shader
//! knows when the water lands. The splash system (`rain_splashes`) splashes
//! there, from extra slots timed to the drops (`ExtraSplashes`).
//!
//! The look file's `[rain_runoff]` table tunes it. `exclude` lists models
//! or mesh nodes (by name, any case) that shed no water.
//!
//! `KJK_RAIN_RUNOFF_DEBUG=1` draws the drip edges instead of the water,
//! coloured by the water that reaches them: blue for the odd drop, through
//! green and yellow, to red for a stream.
use std::collections::HashMap;
use crate::shader_checks::load_internal_asset;
use asset_odyssey::texture::Blending;
use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState,
    RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use crate::material::AREA_LIGHTS;
use crate::rain::RainExposure;
use crate::scene::{SceneContent, SceneEntity, game_to_bevy};
use crate::viewer::LoadedScene;
const SHADER: Handle<Shader> = uuid_handle!("8a2d6f13-4c7e-4b95-a1e8-9f3b5c7d2e61");
/// The weather's clock, which the runoff's drops and sheets and the falling
/// rain (`rain_fall`) bind (`tick_clock`): x the seconds of the animation
/// clock, the clock the splashes are timed by, y how much of the water runs
/// now, against the look file's rain (`RunoffShare`).
pub const CLOCK: Handle<ShaderBuffer> = uuid_handle!(
    "3f6c1a2e-8d47-4b09-9e5a-71c2d4b8f6a3"
);
/// How much of the look file's water runs now, which the weather sets
/// (`weather_air.rs`): 1 at the look file's own rain, 0 when it is dry.
#[derive(Resource, Clone, Copy)]
pub struct RunoffShare(pub f32);
impl Default for RunoffShare {
    fn default() -> Self {
        todo!()
    }
}
/// Quads drawn per drip point: drops in flight, or a stream's ribbon
/// pieces.
const SLOTS: u32 = 10;
/// About how long a splash lasts (`rain_splashes`' own `life`), to give a
/// drip point enough splash slots that no landing waits for a free one.
const SPLASH_LIFE_S: f32 = 0.24;
/// Splashes a second where a stream lands, at the least stream.
const STREAM_SPLASHES: f32 = 12.0;
const MAX_CONES: usize = 8;
const GRAVITY: f32 = 9.81;
/// How quickly a falling drop takes the wind's speed (seconds).
const DRAG_S: f32 = 0.6;
/// A face whose normal points lower than this (its y in Bevy space) faces
/// down: water does not run on it, it drips from the edge before it.
const DOWN_Y: f32 = -0.25;
/// A face whose slope's sine is under this is flat: its water does not run.
const FLAT_SIN: f32 = 0.03;
/// How far past the rain zones, across, the runoff still takes the meshes'
/// triangles. Water runs downhill at under 1 m/s and falls for at most
/// `LONGEST_FALL_S`, so neither it nor the wind takes it this far.
const ZONE_MARGIN_M: f32 = 10.0;
/// Water that has run this far on a slope moves at the film's full speed.
const FULL_RUN_M: f32 = 3.0;
/// The longest a drop or a stream falls before it is let go of (seconds):
/// one that falls off the pad into the pit.
const LONGEST_FALL_S: f32 = 2.5;
/// The longest stretch of a drip edge one drip point stands for.
const PIECE_M: f32 = 0.6;
/// The bend water meets when it drips onto a panel laid under the edge.
const GAP_BEND: f32 = 1.2;
/// A flat patch bigger than this (square metres) is a floor with drains.
const FLOOR_M2: f32 = 60.0;
fn smoothstep(lo: f32, hi: f32, x: f32) -> f32 {
    todo!()
}
/// The look file's `[rain_runoff]`, with the rain's light and wind.
#[derive(Clone, Debug)]
struct RunoffLook {
    /// Drops a second per square metre of rain-catching area, at a rain
    /// amount of 1.
    drops_per_m2: f32,
    /// The catching area (square metres, times the rain amount) past which
    /// an edge pours a stream instead of dripping.
    stream_at: f32,
    /// The catching area past which an edge hangs a sheet.
    sheet_at: f32,
    /// The least catching area a drip point needs to be drawn.
    least: f32,
    max_points: usize,
    /// The least height the water falls (metres): an edge closer to the
    /// floor than this sheds its water out of sight.
    min_fall: f32,
    drop_width: f32,
    stream_width: f32,
    /// How much brighter a drop is within 4 metres of the camera than past 16.
    near_gain: f32,
    /// How much brighter a drip's splash is than a raindrop's; a stream's
    /// is brighter again by its water.
    splash_gain: f32,
    brightness: f32,
    exclude: Vec<String>,
    wind: Vec3,
    zones: Vec<(Vec3, Vec3)>,
    amount: f32,
    ambient: Vec3,
    tint: Vec3,
    light_gain: f32,
    grid_gain: f32,
    cone_gain: f32,
    streak_s: f32,
    /// Whether the water takes the fog grid's light (`rain_fall::RainLit`).
    from_grid: bool,
    /// Light cones: apex, unit way, length, the cosine of the half angle,
    /// colour.
    cones: Vec<(Vec3, Vec3, f32, f32, Vec3)>,
}
use crate::look_file::number as get_f32;
/// The runoff of an area's look file `file`, which runs only with its rain
/// (`[rain]` with drops).
fn read_look(file: &crate::look_file::Look) -> Option<RunoffLook> {
    todo!()
}
fn debug_view() -> bool {
    todo!()
}
/// One face of the welded meshes, in Bevy space.
struct Face {
    v: [u32; 3],
    normal: Vec3,
    area: f32,
    centroid: Vec3,
    /// The way water runs on it (unit, in its plane), zero on a flat face.
    downhill: Vec3,
    slope_sin: f32,
    /// Its extent along `downhill` (metres).
    run: f32,
    /// It catches and carries water (not excluded, not facing down).
    carries: bool,
}
/// Where a face's water goes across one of its edges.
#[derive(Clone, Copy)]
enum Out {
    /// Onto a face, over an edge where the surface turns down by an angle
    /// (radians, 0 where it does not): fast, heavy water leaves there.
    Face(u32, f32, (u32, u32)),
    Drip(u32),
    Stays,
}
/// A drip edge and the water that leaves the mesh over it.
#[derive(Default, Clone)]
struct DripEdge {
    a: Vec3,
    b: Vec3,
    /// Catching area (square metres, rain-exposed) that drains here.
    water: f32,
    /// The water's way and speed, weighted by the water.
    flow: Vec3,
    speed: f32,
}
/// One drip point as the shader reads it: three `vec4`s.
struct Point {
    origin: Vec3,
    /// Seconds until it lands; negative when it falls out of reach.
    land: f32,
    launch: Vec3,
    water: f32,
    other: Vec3,
}
/// Triangles in a grid of columns over x and z, for tracing the arcs.
struct Grid {
    min: Vec2,
    cell: f32,
    width: usize,
    depth: usize,
    cells: Vec<Vec<u32>>,
    tris: Vec<[Vec3; 3]>,
    /// Each triangle's face, `u32::MAX` for one too small to be a face.
    faces: Vec<u32>,
    /// The lowest point of any triangle. Water below it meets nothing.
    floor: f32,
}
impl Grid {
    fn new(tris: Vec<[Vec3; 3]>, faces: Vec<u32>) -> Self {
        todo!()
    }
    /// The first hit along the segment `p` to `q`, as a share of it, and
    /// the face hit.
    fn hit(&self, p: Vec3, q: Vec3) -> Option<(f32, u32)> {
        todo!()
    }
}
/// Where the segment `p` to `q` crosses the triangle, as a share of it
/// (Möller and Trumbore, both faces).
fn segment_hit(p: Vec3, q: Vec3, t: &[Vec3; 3]) -> Option<f32> {
    todo!()
}
/// Where water launched at `origin` with `launch` is after `t` seconds, as
/// `rain_runoff.wesl`'s `arc` has it.
fn arc(origin: Vec3, launch: Vec3, wind: Vec3, t: f32) -> Vec3 {
    todo!()
}
/// The seconds water launched at `origin` falls before it meets a mesh,
/// or `None` when it falls further than `LONGEST_FALL_S` or below every
/// triangle.
fn landing(grid: &Grid, origin: Vec3, launch: Vec3, wind: Vec3) -> Option<f32> {
    todo!()
}
fn in_zones(zones: &[(Vec3, Vec3)], p: Vec3) -> bool {
    todo!()
}
/// The drip edges of `scene`'s static meshes and their water, as drip
/// points, with the triangles their arcs land on.
/// The drip points of an area's runoff, made on the loader thread
/// (`prebuild`).
pub struct RunoffPoints(Vec<Point>);
/// The drip points of `scene`'s runoff, made off the main thread when the
/// area loads, after its rain map (`viewer::module_scene_with`). None in an
/// area whose look file has no runoff.
pub fn prebuild(scene: &LoadedScene) -> Option<std::sync::Arc<RunoffPoints>> {
    todo!()
}
fn build(scene: &LoadedScene, exposure: &RainExposure, look: &RunoffLook) -> Vec<Point> {
    todo!()
}
#[derive(Clone, Copy, Debug, Default, ShaderType)]
pub struct RunoffCone {
    at_length: Vec4,
    way_cos: Vec4,
    colour: Vec4,
}
#[derive(Clone, Debug, Default, ShaderType)]
pub struct RunoffParams {
    /// x the drip points, y the quads each draws, z 1 for the debug view.
    counts: UVec4,
    /// xyz the wind, w gravity.
    fall: Vec4,
    /// x a drop's width, y a stream's, z the streak's time, w the drag's.
    shape: Vec4,
    /// x drops a second per unit of water, y the water a stream needs, z
    /// how much brighter a drop is near the camera, w the water a sheet
    /// needs.
    flow: Vec4,
    /// x the brightness, y the area lights' gain, z the cones', w the
    /// cones' count.
    look: Vec4,
    ambient: Vec4,
    tint: Vec4,
    cones: [RunoffCone; MAX_CONES],
    /// x 1 when the water takes the fog grid's light (`air_light.rs`), y its gain.
    grid: Vec4,
}
/// The runoff's drops and streams (`vertex` and `fragment`), or, with
/// `sheet`, the sheets of water the wettest drip points hang
/// (`sheet_vertex` and `sheet_fragment`). The sheets show the frame behind
/// them, so they are drawn in the transmissive phase, after everything
/// else, like the heat haze. Both kinds share one material type, so the
/// game runs one material plugin for them.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(RunoffKey)]
pub struct RunoffMaterial {
    #[uniform(0)]
    params: RunoffParams,
    #[storage(1, read_only, visibility(vertex))]
    lights: Handle<ShaderBuffer>,
    #[storage(2, read_only, visibility(vertex))]
    points: Handle<ShaderBuffer>,
    #[texture(3, dimension = "3d", visibility(vertex))]
    #[sampler(4, visibility(vertex))]
    air: Handle<Image>,
    #[storage(5, read_only, visibility(vertex))]
    air_params: Handle<ShaderBuffer>,
    #[storage(6, read_only, visibility(vertex, fragment))]
    clock: Handle<ShaderBuffer>,
    /// It draws the sheets rather than the drops and streams.
    sheet: bool,
}
/// What the runoff's pipeline differs by: the sheets' or the drops'.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct RunoffKey {
    sheet: bool,
}
impl From<&RunoffMaterial> for RunoffKey {
    fn from(material: &RunoffMaterial) -> RunoffKey {
        todo!()
    }
}
/// The drip points of the warm-up's stand-ins (`RunoffMaterial::stand_in`):
/// one point of zeros.
const STAND_IN_POINTS: Handle<ShaderBuffer> = uuid_handle!(
    "e41a9c73-2b6d-4f08-9d5e-7c3a1b8f0e26"
);
impl RunoffMaterial {
    /// Runoff with no drip point, whose pipeline is the runoff's own (or
    /// the sheets' with `sheet`), for the pipeline warm-up (`warmup`).
    pub(crate) fn stand_in(sheet: bool) -> RunoffMaterial {
        todo!()
    }
    /// Whether it draws the sheets (`RunoffMaterial::sheet`).
    pub(crate) fn is_sheet(&self) -> bool {
        todo!()
    }
}
impl Material for RunoffMaterial {
    fn vertex_shader() -> ShaderRef {
        todo!()
    }
    fn fragment_shader() -> ShaderRef {
        todo!()
    }
    /// The sheets keep the opaque alpha mode, which with
    /// `reads_view_transmission_texture` puts them in the transmissive
    /// phase. `specialize` sets their blend.
    fn alpha_mode(&self) -> AlphaMode {
        todo!()
    }
    fn reads_view_transmission_texture(&self) -> bool {
        todo!()
    }
    fn enable_prepass() -> bool {
        todo!()
    }
    fn enable_shadows() -> bool {
        todo!()
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        todo!()
    }
}
/// `count` × `SLOTS` quads, each vertex holding its corner in x and y and
/// its quad's number in z.
fn quads_mesh(count: u32) -> Mesh {
    todo!()
}
#[derive(Component)]
struct RunoffEntity;
/// Rows a sheet is drawn in down its fall (`rain_runoff.wesl`'s
/// `SHEET_ROWS`).
const SHEET_ROWS: u32 = 16;
/// The sheets of the drip points `sheets`: `SHEET_ROWS` quads each, every
/// vertex holding its corner in x and y and its point's row in z.
fn sheet_mesh(sheets: &[u32]) -> Mesh {
    todo!()
}
/// The splash slots for where `p`'s water lands. A drip point's splashes
/// land with its drops, as `rain_runoff.wesl` times them. A stream's land
/// at random, a little apart.
fn splash_slots(
    p: &Point,
    seed: f32,
    look: &RunoffLook,
) -> Vec<crate::rain_splashes::ExtraSplash> {
    todo!()
}
#[allow(clippy::too_many_arguments)]
fn spawn_runoff(
    mut commands: Commands,
    scene: Res<SceneContent>,
    old: Query<Entity, With<RunoffEntity>>,
    mut splashes: ResMut<crate::rain_splashes::ExtraSplashes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RunoffMaterial>>,
    (
        mut buffers,
        drawn,
    ): (ResMut<Assets<ShaderBuffer>>, Option<Res<crate::atmosphere::RainInProfile>>),
) {
    todo!()
}
/// Writes the weather's clock (`CLOCK`) each frame it changes, in an area
/// with runoff or rain. The materials are left alone, so their bind groups are not
/// made again. When no water runs, the runoff is hidden, so its sheets do
/// not make the view copy the frame for their refraction.
fn tick_clock(
    mut runoff: Query<&mut Visibility, With<RunoffEntity>>,
    rain: Query<(), With<crate::rain_fall::Cover>>,
    (time, held): (Res<Time>, Res<console::AnimationTime>),
    share: Res<RunoffShare>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut written: Local<Option<Vec2>>,
) {
    todo!()
}
pub struct RainRunoffPlugin;
impl Plugin for RainRunoffPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
