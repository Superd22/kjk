//! Rain exposure: how much of the sky's rain reaches a point, from 0 (under
//! a roof or a parked ship) to 1 (open sky). Falling rain, splashes, wet
//! surfaces and puddles all ask it, so they agree on where it rains.
//!
//! The CPU side is `RainExposure::at`; the shader side is `rain_exposure` in
//! `odyssey.wesl`. Both read the area's rain occlusion map (`RainMap`): a
//! top-down picture of the highest solid surface above each point of the
//! area, made once as the area loads. Only an area whose look file has
//! rain (`look_file::AreaLook::rain`) has a map. Everywhere else the map is
//! empty and nothing is wet.
//!
//! The map is drawn on the CPU from the rooms', doors' and placeables'
//! meshes, not from the walkmesh (which has no roofs, awnings or hulls) and
//! not by a GPU render from above: the loader thread already holds every
//! mesh, the CPU side needs the same heights with no read-back, and an area
//! of 100 000 triangles draws in a few milliseconds.
use std::sync::Arc;
use crate::shader_checks::load_internal_asset;
use asset_odyssey::texture::Blending;
use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_resource::{
    Extent3d, ShaderType, TextureDimension, TextureFormat,
};
use bevy::render::storage::ShaderBuffer;
use crate::viewer::LoadedScene;
const SHADER: Handle<Shader> = uuid_handle!("5e3a1c79-2d4f-4b8a-96e3-7f0a1b2c3d4e");
const RIPPLES_SHADER: Handle<Shader> = uuid_handle!(
    "6f4b2d8a-3e5a-4c9b-a7f4-8a1b2c3d4e5f"
);
pub const RAIN_MAP: Handle<Image> = uuid_handle!("3c1e9a57-0b2d-4f68-a4c1-5d7e8f90a1b2");
/// The puddles' field over the rain map's cells (`PuddleField`), which the
/// wet surfaces read instead of working out its noise for every pixel.
pub const PUDDLE_MAP: Handle<Image> = uuid_handle!(
    "9b4e2c71-5a3d-4e8f-b6c0-2d7f1a9e4c53"
);
pub const RAIN_MAP_PARAMS: Handle<ShaderBuffer> = uuid_handle!(
    "4d2f0b68-1c3e-4079-b5d2-6e8f9a01b2c3"
);
/// The size of a map cell. A quarter metre places the edge of an awning or
/// a hull to a hand's width, finer than the soft edge (`SOFT_EDGE_M`) blurs.
const CELL_M: f32 = 0.25;
/// The most cells a side may have; a bigger area gets bigger cells.
/// 1024 × 1024 heights are 4 MB on the card.
const MAX_CELLS: usize = 1024;
/// How far the map reaches past the walkable rooms.
const MARGIN_M: f32 = 6.0;
/// Geometry this far above the highest walkable floor is sky or skyline,
/// never a roof (Nar Shaddaa's sky dome sits a kilometre up).
const SKY_ABOVE_FLOOR_M: f32 = 60.0;
/// A surface must stand this far above a point to keep rain off it, so a
/// floor's own bumps, kerbs and plates never cover it.
const COVER_BIAS_M: f32 = 0.35;
/// The half-width of the soft edge between wet and dry.
const SOFT_EDGE_M: f32 = 0.4;
/// The height of a cell nothing covers.
const OPEN_SKY: f32 = -1.0e6;
/// The area's rain occlusion map: the highest solid surface above each
/// cell, in Bevy space.
pub struct RainMap {
    /// The cells' corner with the least X and Z.
    pub min: Vec2,
    pub cell: f32,
    pub width: usize,
    pub depth: usize,
    /// Row by row along Z, `OPEN_SKY` where nothing stands.
    pub heights: Vec<f32>,
    /// The exposure over the look file's rain zones, for the falling rain
    /// (`rain_fall`), when the look file names zones.
    pub cover: Option<RainCover>,
    /// The puddles' field at each cell, when the look file has puddles.
    pub puddles: Option<PuddleField>,
}
/// The puddles' shapes at the middle of each of the rain map's cells, as
/// `odyssey.wesl`'s `puddle_field` works them out: in the first byte of a
/// cell the pools' field, in the second the noise that breaks their edges,
/// from -`RIM_RANGE` (0) to `RIM_RANGE` (255). The field does not change
/// with time or the weather, so it is made once, on the loader thread.
#[derive(Debug)]
pub struct PuddleField(Vec<u8>);
/// How far the noise on the puddles' edges moves the field either way.
const RIM_RANGE: f32 = 0.055;
/// The integer hash of the wet surfaces (`odyssey.wesl`'s `wet_u32_hash`).
fn wet_u32_hash(v: u32) -> u32 {
    todo!()
}
/// A lattice corner's gradient (`odyssey.wesl`'s `wet_hash22`).
fn wet_hash22(i: IVec2) -> Vec2 {
    todo!()
}
/// The puddles' gradient noise (`odyssey.wesl`'s `puddle_gnoise2`).
fn puddle_noise(p: Vec2) -> f32 {
    todo!()
}
/// Turns `p` by the puddles' octave rotation (`odyssey.wesl`'s `rot`).
fn puddle_turn(p: Vec2) -> Vec2 {
    todo!()
}
/// Four octaves of the puddles' noise (`odyssey.wesl`'s `puddle_fbm`).
fn puddle_fbm(p_in: Vec2) -> f32 {
    todo!()
}
/// The pools' field and the noise on their edges at `xz`, Bevy's x and z
/// (`odyssey.wesl`'s `puddle_field`).
fn puddle_field(xz: Vec2) -> (f32, f32) {
    todo!()
}
impl PuddleField {
    /// The field at the middle of each cell of `map`, worked out a row at a
    /// time on Bevy's compute threads.
    fn of(map: &RainMap) -> PuddleField {
        todo!()
    }
}
/// The rain's exposure over the box that holds every rain zone, on a grid
/// of at most `COVER_CELLS` cells of about 0.75 m, which the falling rain
/// reads as a 3D texture (`rain_fall`). Made on the loader thread with the
/// rain map.
#[derive(Debug)]
pub struct RainCover {
    /// The box's lowest corner and its size, Bevy space, metres.
    pub min: Vec3,
    pub size: Vec3,
    /// The cells along Bevy x, y and z.
    pub cells: UVec3,
    /// Each cell's exposure, from 0 to 255, x first, then y, then z.
    pub data: Vec<u8>,
}
/// The most cells the cover grid has along each axis (Bevy x, y, z).
const COVER_CELLS: UVec3 = UVec3::new(160, 48, 160);
impl RainMap {
    /// The exposure over the box that holds every one of `zones` (Bevy
    /// space), or none without zones.
    fn cover(&self, zones: &[(Vec3, Vec3)]) -> Option<RainCover> {
        todo!()
    }
}
/// The shader's view of `RainMap` (`odyssey.wesl`'s `RainMapParams`).
#[derive(Clone, Copy, Debug, Default, ShaderType)]
pub struct RainMapParams {
    /// `(min_x, min_z, 1 / cell, cell)`.
    pub bounds: Vec4,
    /// `(width, depth, active, 1 with the puddles' field in PUDDLE_MAP)`.
    pub info: Vec4,
    /// `(cover_bias, soft_edge, 0, 0)`.
    pub extra: Vec4,
    /// The weather now against what the surfaces were made with
    /// (`weather_air::AirNow::surfaces`): how wet, how full the puddles, the
    /// rain amount now, and 1 while the weather sets them.
    pub weather: Vec4,
    /// The fog's near and far distances and the height fog against then.
    pub fog: Vec4,
    /// What the fog colour now adds to the one the surfaces were made with.
    pub fog_shift: Vec4,
}
impl RainMapParams {
    /// No map, and no weather setting the surfaces.
    pub fn unweathered() -> Self {
        todo!()
    }
}
impl RainMap {
    fn height(&self, x: i64, z: i64) -> f32 {
        todo!()
    }
    /// The share of four cells around `cell` that leave a point at `y` open,
    /// weighted as a bilinear sample weighs them.
    fn open_bilinear(&self, cell: Vec2, y: f32) -> f32 {
        todo!()
    }
    /// As `rain_exposure` in `odyssey.wesl` answers it.
    pub fn exposure(&self, world: Vec3) -> f32 {
        todo!()
    }
    fn params(&self) -> RainMapParams {
        todo!()
    }
    fn image(&self) -> Image {
        todo!()
    }
    /// The puddles' field as a picture the size of the map, filtered
    /// between cells; the empty picture without puddles.
    fn puddle_image(&self) -> Image {
        todo!()
    }
}
/// The rain map's params as last uploaded to `RAIN_MAP_PARAMS`, so the
/// weather (`weather_air.rs`) can change its own fields and keep the map's.
#[derive(Resource, Default, Clone, Copy)]
pub struct MapParams(pub RainMapParams);
/// What the CPU asks before it places rain, a splash or a drip.
#[derive(Resource, Default)]
pub struct RainExposure(Option<Arc<RainMap>>);
impl RainExposure {
    /// The exposure under `map`, open sky everywhere without one.
    pub fn of(map: Option<Arc<RainMap>>) -> RainExposure {
        todo!()
    }
    /// The share of the rain that reaches `world`, a point in Bevy space.
    pub fn at(&self, world: Vec3) -> f32 {
        todo!()
    }
    /// The exposure over the rain zones, made with the map.
    pub fn cover(&self) -> Option<&RainCover> {
        todo!()
    }
}
/// How much rain falls in the loaded area (`look_file::rain_amount`):
/// 1 in heavy rain, 2.5 in a downpour, 0 where it does not rain.
#[derive(Resource, ExtractResource, Clone, Copy, Default)]
#[extract_app(bevy::render::RenderApp)]
pub struct RainIntensity(pub f32);
/// Whether the loaded area has a rain map, so rain can fall in it at some
/// point. The reflections (`ssr.rs`) bend the puddles' mirror only then.
#[derive(Resource, ExtractResource, Clone, Copy, Default, PartialEq)]
#[extract_app(bevy::render::RenderApp)]
pub struct RainArea(pub bool);
/// The animation clock in seconds (`scene::animation_seconds`), in an area
/// with a rain map only. The reflections' rain rings (`ssr.rs`) move with
/// it, so `anim` holds them still with the rest of the rain.
#[derive(Resource, ExtractResource, Clone, Copy, Default, PartialEq)]
#[extract_app(bevy::render::RenderApp)]
pub struct RainClock(pub Option<f32>);
fn tick_clock(
    area: Res<RainArea>,
    time: Res<Time>,
    held: Res<console::AnimationTime>,
    mut clock: ResMut<RainClock>,
) {
    todo!()
}
/// A placeholder `PUDDLE_MAP`: one cell. The surfaces then work the field
/// out themselves (`RainMapParams::info`'s w is 0).
pub fn empty_puddle_image() -> Image {
    todo!()
}
/// A placeholder `RAIN_MAP`: one open cell.
pub fn empty_image() -> Image {
    todo!()
}
/// Draws the area's rain occlusion map from its rooms', doors' and
/// placeables' solid meshes. `None` for a scene with no walkable room.
pub fn build(scene: &LoadedScene) -> Option<Arc<RainMap>> {
    todo!()
}
/// Whether `scene` has a rain map: its look file has rain, with drops.
pub fn wanted(scene: &LoadedScene) -> bool {
    todo!()
}
/// Uploads the loaded area's rain map and hands it to `RainExposure`.
pub(crate) fn update_rain_map(
    scene: Res<crate::scene::SceneContent>,
    mut exposure: ResMut<RainExposure>,
    (mut intensity, mut area): (ResMut<RainIntensity>, ResMut<RainArea>),
    mut map_params: ResMut<MapParams>,
    mut images: ResMut<Assets<Image>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    todo!()
}
/// Loads the rain map's and the ripples' shaders, which `odyssey.wesl`
/// imports under `MATERIAL_WEATHER`, and `ssr.wesl` under `RAIN_RINGS`.
pub(crate) fn load_shaders(app: &mut App) {
    todo!()
}
/// The rain map and the rain's intensity, added by
/// `atmosphere::WeatherAndFogPlugin`.
pub struct RainPlugin;
impl Plugin for RainPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
