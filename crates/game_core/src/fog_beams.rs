//! Beams cut by what blocks them (`docs/WEATHER-AND-FOG.md`, `[[beam]]`).
//!
//! The fog grid (`fog_grid.rs`) lights each cell from the lamps that reach
//! it. Without help, a lamp lights the air on both sides of a wall or a hull
//! alike. This module tells the grid where that light is blocked, in two ways.
//!
//! - **Shadow maps** (Volumetrics at High). A few chosen lights get a map of
//!   the distance to the nearest solid surface in each direction. They are
//!   the sun and the lamps a look file marks with `[[beam]]`. The maps are
//!   drawn on the CPU from the area's rooms', doors' and placeables' meshes
//!   on the loader thread, as the rain map is (`rain.rs`), and uploaded only
//!   while Volumetrics is at High or Ultra (`make_maps`). They hold what
//!   stands still, so a character does not cut a beam this way. An aimed
//!   lamp gets one map along its aim. A lamp that shines every way gets six,
//!   one for each side of a cube. The sun gets one map that looks down its
//!   way over the whole area.
//! - **Rays** (Volumetrics at Ultra). Each cell sends a ray toward each lamp
//!   that lights it, against the scene's ray-traced structures
//!   (`ray_structures.rs`). Every lamp's light in the air is then cut, by
//!   characters too. It needs the structures to be traced, which they are
//!   while Shadows is at Ultra. Otherwise Ultra draws as High.
//!
//! The grid lists the chosen lights first, in the order of `BeamMaps::lights`,
//! so that the shader finds a light's maps from its place in the list.
//!
//! A look file marks a lamp like this, in game space:
//!
//! ```toml
//! [[beam]]
//! near = [-111.9, 14.4, 10.4]
//! within = 1.0
//! reach = 22.0
//! cone = 0.94
//! gain = 2.0
//! width = 0.0
//! ```
//!
//! Every fitted light aimed one way that lights the air within `within`
//! metres of `near` gets a map (`aimed = false` takes the lights that shine
//! every way too). The other numbers change only its light in the air, at
//! every Volumetrics level, and not its light on surfaces. `reach` is how
//! far its beam reaches in metres, `cone` the cosine of the beam's half
//! angle, `gain` how bright it is against the grid's other aimed lamps, and
//! `width` half the length of the line it shines from, in metres (0: a
//! point). A wide panel of light then throws one clear beam. `glow` keeps
//! the lamp's own light in the air as well, its glow round the lamp, at this
//! share of its brightness (1 by default, 0 for the beam alone). The glow is
//! not cut by the maps.
//! `KJK_FOG_BEAMS=off` turns the maps and rays off, for a benchmark.
use asset_odyssey::texture::Blending;
use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_resource::{
    Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor,
    TextureViewDimension,
};
use crate::viewer::LoadedScene;
use crate::visual_settings::VolumetricsQuality;
use crate::volumetrics::FittedVolumeLights;
/// The shadow maps, one layer for each face.
pub const BEAM_MAPS: Handle<Image> = uuid_handle!(
    "b7e41c2a-6d93-4f08-a5c1-3e9f72d4b0a6"
);
/// A face's map is this many texels on a side.
const MAP_SIZE: usize = 512;
/// The most lights that get maps (`fog_grid.wesl`'s `BEAM_LIGHTS`).
pub const MAX_BEAMS: usize = 16;
/// The most faces all the maps have together (`fog_grid.wesl`'s `BEAM_FACES`).
const MAX_FACES: usize = 24;
/// The uniform `fog_grid.wesl` reads as `FogBeams`: its counts, a slot for
/// each light, and each face's matrix and numbers.
pub const UNIFORM_BYTES: usize = 16 + MAX_BEAMS * 16 + MAX_FACES * 80;
/// What a map holds where nothing stands.
const OPEN: f32 = 1.0e9;
/// A surface this close to the lamp is the lamp's own housing, and is left
/// out of its map.
const NEAR_M: f32 = 0.6;
/// The widest an aimed lamp's single map may be, as the half angle in
/// degrees. A lamp that shines wider gets a cube of six.
const WIDEST_DEG: f32 = 70.0;
/// How many maps a lamp shining from a line gets along it, such as a
/// floodlight bank's strip. Its beam then comes from the whole strip.
const LINE_MAPS: usize = 3;
/// How far the sun's map reaches past the walkable rooms, in metres.
const SUN_MARGIN_M: f32 = 30.0;
/// The sun's map is at most this many metres on a side.
const SUN_MOST_M: f32 = 600.0;
/// Geometry this far above the highest walkable floor is sky, not a roof.
const SKY_ABOVE_FLOOR_M: f32 = 60.0;
/// One lamp the look file marks for a beam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeamMark {
    /// Where it is, in Bevy space.
    pub at: Vec3,
    pub within: f32,
    /// Whether only lights aimed one way are taken.
    pub aimed: bool,
    /// Its beam in the air: how far it reaches (metres), the cosine of its
    /// half angle, how bright it is, and half the length of its line.
    pub reach: Option<f32>,
    pub cone: Option<f32>,
    pub gain: f32,
    pub width: Option<f32>,
    /// How bright the lamp's own glow in the air stays, beside its beam.
    pub glow: f32,
}
/// A chosen light's light in the air, as the grid takes it.
#[derive(Clone, Copy, Debug)]
pub struct AirLight {
    pub pos: Vec3,
    /// How far it reaches in the air, in metres.
    pub reach: f32,
    pub colour: Vec3,
    /// Its aim, and the cosine of its beam's half angle.
    pub aim: Vec4,
    pub way: Vec4,
}
/// Reads a look file's `[[beam]]` entries.
pub fn parse_marks(table: &toml_edit::Table) -> Vec<BeamMark> {
    todo!()
}
/// Whether `KJK_FOG_BEAMS=off` turns the beams' shadow maps off, for a
/// benchmark that measures what they cost. The perf server can change it
/// while kjk runs (`live_env`).
pub(crate) fn switched_off() -> bool {
    todo!()
}
/// One face of a map: where it looks from and how wide.
#[derive(Clone, Copy, Debug)]
struct Face {
    /// From the world to the face's own frame: x right, y up, z along its look.
    from_world: Mat4,
    /// x and y over z (perspective) or x and y (the sun's) times this give
    /// the map's -1 to 1.
    scale: f32,
    ortho: bool,
    /// Depths nearer than this are left out.
    near: f32,
    /// Depths farther than this are left out.
    far: f32,
}
impl Face {
    fn looking(from: Vec3, forward: Vec3, up_hint: Vec3) -> Mat4 {
        todo!()
    }
}
/// The area's beam maps, while the grid uses them (`make_maps`).
#[derive(Resource, Default)]
pub struct BeamMaps {
    /// The places in `FittedVolumeLights` of the lights that have maps, in
    /// the order the grid lists them.
    pub lights: Vec<usize>,
    /// For each of `lights`, its light in the air.
    pub air: Vec<AirLight>,
    /// For each of `lights`, how bright its own glow stays (`BeamMark::glow`).
    pub glow: Vec<f32>,
    /// The maps' faces and depths, as the loader or `make_maps` drew them.
    built: Option<std::sync::Arc<Built>>,
    /// The area load and what the maps were drawn from.
    made_for: Option<(u32, BuiltKey)>,
    /// Incremented whenever the maps are rebuilt, so callers can cache
    /// `FogBeamFrame` and avoid re-packing and re-uploading every frame.
    pub generation: u64,
}
/// One frame of the beams, for the fog grid's render pass.
#[derive(Resource, ExtractResource, Clone, Default)]
#[extract_app(bevy::render::RenderApp)]
pub struct FogBeamFrame {
    /// The uniform `fog_grid.wesl` reads as `FogBeams`.
    pub uniform: Vec<u8>,
    /// Whether each cell traces rays toward the lamps (Ultra).
    pub rays: bool,
    /// How many of the grid's first lights have maps.
    pub lights: usize,
    /// Mirrors `BeamMaps::generation` when this frame was packed.
    pub generation: u64,
}
pub struct FogBeamsPlugin;
impl Plugin for FogBeamsPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
fn map_image(layers: usize, depths: &[f32]) -> Image {
    todo!()
}
/// The beam maps of an area, drawn on the loader thread
/// (`prebuild`), or on the main thread when the area's lights, marks or
/// grid change while it is loaded.
pub struct Built {
    lights: Vec<usize>,
    air: Vec<AirLight>,
    glow: Vec<f32>,
    slots: Vec<UVec3>,
    faces: Vec<Face>,
    sun_face: Option<u32>,
    depths: Vec<f32>,
    /// What the maps were made for, without the area load.
    key: BuiltKey,
}
/// What a set of beam maps was drawn from: the fitted lights' count, the
/// marks, the sun and the beams' cone and reach.
type BuiltKey = (usize, Vec<BeamMark>, Option<Vec3>, f32, f32);
/// The sun of `scene` that the sun's map looks down from, if it has one.
fn scene_sun(scene: &LoadedScene) -> Option<Vec3> {
    todo!()
}
/// Draws the beam maps of a loaded area on the loader thread, when its look
/// file has a fog grid and its fitted lights were made there too
/// (`viewer::LoadedScene::beams`). The main thread then only uploads them
/// (`make_maps`).
pub fn prebuild(scene: &LoadedScene) -> Option<std::sync::Arc<Built>> {
    todo!()
}
/// Draws the maps of the lights in `fitted` that `marks` chooses.
fn build(
    scene: &LoadedScene,
    fitted: &[crate::fitted_lights::GridLight],
    marks: &[BeamMark],
    tuning: &crate::fog_grid::FogGridLook,
) -> Built {
    todo!()
}
/// Puts the area's beam maps in place when the area, its lights, its look
/// or the Volumetrics setting change. The maps are drawn on the loader
/// thread (`prebuild`). They are uploaded only while the grid uses them, at
/// Volumetrics High or Ultra, and drawn here only when the lights, the
/// marks or the grid's tuning no longer match what the loader drew.
#[allow(clippy::too_many_arguments)]
fn make_maps(
    scene: Option<Res<crate::scene::SceneContent>>,
    fitted: Res<FittedVolumeLights>,
    grid: Res<crate::fog_grid::FogGridArea>,
    visual: Option<Res<crate::visual_settings::VisualSettings>>,
    mut maps: ResMut<BeamMaps>,
    mut images: ResMut<Assets<Image>>,
    mut marks: Local<(u32, Vec<BeamMark>)>,
    mut switches: Local<Option<(bool, bool, bool)>>,
) {
    todo!()
}
impl BeamMaps {
    /// How much of the `k`th chosen light's light reaches `p`, from its maps,
    /// as `fog_grid.wesl`'s `beam_lit` gives it. `along` is where on the
    /// light's line its light comes from, and `half_length` half the line.
    pub(crate) fn lit(&self, k: usize, p: Vec3, along: f32, half_length: f32) -> f32 {
        todo!()
    }
}
impl Built {
    fn lit(&self, k: usize, p: Vec3, along: f32, half_length: f32) -> f32 {
        todo!()
    }
    fn face_lit(&self, f: u32, p: Vec3) -> f32 {
        todo!()
    }
}
/// The sun's map: it looks down the sun's way over the walkable rooms.
fn sun_face_for(tris: &[[Vec3; 3]], way: Vec3) -> Option<Face> {
    todo!()
}
/// The area's solid triangles in Bevy space, as the rain map takes them.
fn solid_triangles(scene: &LoadedScene) -> Vec<[Vec3; 3]> {
    todo!()
}
/// Writes each face's map as a grey picture (`KJK_FOG_BEAMS_DUMP`): black
/// at the lamp, white at its reach or where nothing stands.
fn dump(dir: &std::path::Path, faces: &[Face], depths: &[f32]) {
    todo!()
}
/// Draws every face's map on Bevy's compute threads, so a machine with
/// few cores, such as a Steam Deck, runs no more threads than it has.
fn draw_faces(faces: &[Face], tris: &[[Vec3; 3]]) -> Vec<f32> {
    todo!()
}
/// Draws one face: the nearest depth along its look in each texel.
fn draw_face(face: &Face, tris: &[[Vec3; 3]], out: &mut [f32]) {
    todo!()
}
/// Fills the texels whose centres a triangle on the map covers.
fn fill(ortho: bool, a: Vec3, b: Vec3, c: Vec3, out: &mut [f32]) {
    todo!()
}
/// Writes this frame's beams for the grid. `quality` is the Volumetrics
/// setting; `traced` says whether the ray-traced structures are traced.
pub(crate) fn frame(
    maps: &BeamMaps,
    quality: VolumetricsQuality,
    traced: bool,
) -> FogBeamFrame {
    todo!()
}
