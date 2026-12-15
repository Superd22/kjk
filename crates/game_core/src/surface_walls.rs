//! Rock walls: the surface system's rock family on the room faces drawn
//! with some of KOTOR's cliff textures. A rock material takes over those
//! faces and is projected from the world's three axes, so the faces' own
//! UVs, which stretch KOTOR's small textures over metres of wall, are not
//! used.
//!
//! The materials are read from `surface/materials.toml` in the latest mod
//! folder that has one (`area_data`). The file is game-wide, the first part
//! of the material map that links KOTOR's textures to the surface families.
//! An area that uses none of its textures, a profile without the file, and
//! a run under Classic lighting draw KOTOR's walls exactly as before.
//!
//! The faces are drawn by the ground system's shader path (`ground`,
//! `GROUND_LAYERS`), with params of their own (`GroundParams::wall`), so
//! floors and walls share one engine.
//!
//! The file:
//!
//! ```toml
//! [[rock]]
//! name = "dxun_wet_rock"
//! # The KOTOR textures whose room faces it takes over.
//! textures = ["dxn_clif2", "dxn_clif3", "dxn_clif4"]
//! # Next to the file: its colour, and its height in alpha.
//! picture = "rock/dxun_wet_rock.png"
//! # Its normal's X and Y (OpenGL) in RG, its roughness in B and its
//! # occlusion in A, the same size as the picture.
//! pbr = "rock/dxun_wet_rock_pbr.png"
//! # The metres one repeat of the picture covers.
//! tile_m = 2.5
//! # How sharply the three projections part on a slanted face (default 4).
//! sharpness = 4.0
//! # How much the rock's height decides which projection shows where two
//! # meet (default 3).
//! height_blend = 3.0
//! # How much the colour and the roughness wander over tens of metres
//! # (default 0.25).
//! variation = 0.25
//! # Hex tiling, so the repeats do not line up (default true): the picture
//! # is cut into hexagons, each shifted and turned at random, up to `turn`
//! # of a full turn (0 to 1, default 1). A rock with layers that must keep
//! # their direction takes a small `turn`.
//! hex = true
//! turn = 1.0
//! # How many repeats of the picture a hexagon is across (default 1).
//! hex_size = 1.0
//! # Optional: a large picture, many metres to a repeat, that lays a cliff's
//! # big joints, ledges and stains over the rock. Its colour is light and
//! # dark around a mean of 0.5, which scales the rock's colour by up to
//! # `macro_colour` (default 0.6); its normal's tilt adds to the rock's by
//! # `macro_relief` (default 1). Packed like `picture` and `pbr`, the same
//! # size.
//! macro_picture = "rock/cliff_macro.png"
//! macro_pbr = "rock/cliff_macro_pbr.png"
//! macro_tile_m = 10.0
//! # How wet the whole rock is (default 0.25), and how much wetter it is in
//! # the streaks where rain runs down steep faces (default 0.6). Wet rock is
//! # darker and glossier.
//! wet = 0.25
//! streaks = 0.6
//! # Optional: moss on ledges and on faces that look up, in clumps, packed
//! # like `picture` and `pbr` (the soil family's moss fits), with how much
//! # grows (0 to 2, default 0.6) and the metres a repeat covers.
//! moss_picture = "rock/moss.png"
//! moss_pbr = "rock/moss_pbr.png"
//! moss = 0.6
//! moss_tile_m = 1.5
//! # Optional: the floor's soil, packed like `picture` and `pbr` (the
//! # ground's soil fits), with the metres a repeat covers. It paints the
//! # pile of soil at the foot of the walls and the soil on their ledges;
//! # without it they take one flat soil colour.
//! soil_picture = "rock/soil.png"
//! soil_pbr = "rock/soil_pbr.png"
//! soil_tile_m = 2.5
//! # Optional: real relief (`wall_shape`). The walls' triangles are cut
//! # into pieces of `shape_step_m` metres and pushed into the rock by up to
//! # `shape_depth_m` metres (default 0, off), in bulges about `shape_size_m`
//! # across (default 3) and in layers `shape_layer_m` high (default 0.9).
//! # They never move out, so paths and collisions stay where they are.
//! shape_depth_m = 0.5
//! shape_size_m = 3.0
//! shape_layer_m = 0.9
//! shape_step_m = 0.2
//! ```
//!
//! Only the first rock of the file is drawn for now.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use bevy::asset::uuid_handle;
use bevy::prelude::*;
use bevy::render::storage::ShaderBuffer;
use serde::Deserialize;
use crate::ground::{GroundParams, GroundView, Surfaces};
/// The rock's params, in `GroundParams`' layout (`wall.x` 1).
pub const WALL_PARAMS: Handle<ShaderBuffer> = uuid_handle!(
    "4f8e2a1c-6b3d-4e7a-9c05-d2a18b7e6f31"
);
/// The rock's colour, with its height in alpha.
pub const WALL_SURFACES: Handle<Image> = uuid_handle!(
    "5a9f3b2d-7c4e-4f8b-8d16-e3b29c8f7a42"
);
/// The rock's normal, roughness and occlusion.
pub const WALL_SURFACES_PBR: Handle<Image> = uuid_handle!(
    "6b0a4c3e-8d5f-4a9c-9e27-f4c3ad907b53"
);
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileToml {
    #[serde(default)]
    rock: Vec<RockToml>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RockToml {
    name: String,
    textures: Vec<String>,
    picture: String,
    pbr: String,
    tile_m: f32,
    #[serde(default = "default_sharpness")]
    sharpness: f32,
    #[serde(default = "default_height_blend")]
    height_blend: f32,
    #[serde(default = "default_variation")]
    variation: f32,
    #[serde(default = "default_hex")]
    hex: bool,
    #[serde(default = "default_hex_size")]
    hex_size: f32,
    #[serde(default)]
    macro_picture: Option<String>,
    #[serde(default)]
    macro_pbr: Option<String>,
    #[serde(default = "default_macro_tile")]
    macro_tile_m: f32,
    #[serde(default = "default_macro_colour")]
    macro_colour: f32,
    #[serde(default = "default_macro_relief")]
    macro_relief: f32,
    #[serde(default = "default_turn")]
    turn: f32,
    #[serde(default = "default_wet")]
    wet: f32,
    #[serde(default = "default_streaks")]
    streaks: f32,
    #[serde(default)]
    moss_picture: Option<String>,
    #[serde(default)]
    moss_pbr: Option<String>,
    #[serde(default = "default_moss")]
    moss: f32,
    #[serde(default = "default_moss_tile")]
    moss_tile_m: f32,
    #[serde(default)]
    soil_picture: Option<String>,
    #[serde(default)]
    soil_pbr: Option<String>,
    #[serde(default = "default_soil_tile")]
    soil_tile_m: f32,
    #[serde(default)]
    shape_depth_m: f32,
    #[serde(default = "default_shape_size")]
    shape_size_m: f32,
    #[serde(default = "default_shape_layer")]
    shape_layer_m: f32,
    #[serde(default = "default_shape_step")]
    shape_step_m: f32,
}
fn default_soil_tile() -> f32 {
    todo!()
}
fn default_shape_size() -> f32 {
    todo!()
}
fn default_shape_layer() -> f32 {
    todo!()
}
fn default_shape_step() -> f32 {
    todo!()
}
fn default_wet() -> f32 {
    todo!()
}
fn default_streaks() -> f32 {
    todo!()
}
fn default_moss() -> f32 {
    todo!()
}
fn default_moss_tile() -> f32 {
    todo!()
}
fn default_hex() -> bool {
    todo!()
}
fn default_turn() -> f32 {
    todo!()
}
fn default_hex_size() -> f32 {
    todo!()
}
fn default_macro_tile() -> f32 {
    todo!()
}
fn default_macro_colour() -> f32 {
    todo!()
}
fn default_macro_relief() -> f32 {
    todo!()
}
fn default_sharpness() -> f32 {
    todo!()
}
fn default_height_blend() -> f32 {
    todo!()
}
fn default_variation() -> f32 {
    todo!()
}
/// A rock material of the file.
#[derive(Clone, Debug)]
pub struct Rock {
    pub name: String,
    /// The KOTOR textures it takes over, in lower case.
    pub textures: Vec<String>,
    pub picture: PathBuf,
    pub pbr: PathBuf,
    pub tile_m: f32,
    pub sharpness: f32,
    pub height_blend: f32,
    pub variation: f32,
    /// Hex tiling: the picture cut into hexagons, each shifted and turned.
    pub hex: bool,
    /// How far a hexagon may turn, from 0 (not at all) to 1 (any angle).
    pub turn: f32,
    /// How many repeats of the picture a hexagon is across.
    pub hex_size: f32,
    /// The large picture laid over the rock, and its pbr picture.
    pub macro_picture: Option<PathBuf>,
    pub macro_pbr: Option<PathBuf>,
    pub macro_tile_m: f32,
    pub macro_colour: f32,
    pub macro_relief: f32,
    /// How wet the whole rock is, and how much wetter its rain streaks
    /// are, from 0 to 1.
    pub wet: f32,
    pub streaks: f32,
    /// Moss on its ledges: its pictures, how much grows, and the metres
    /// one repeat covers.
    pub moss_picture: Option<PathBuf>,
    pub moss_pbr: Option<PathBuf>,
    pub moss: f32,
    pub moss_tile_m: f32,
    /// The floor's soil, for the foot of the walls and their ledges, and
    /// the metres one repeat covers.
    pub soil_picture: Option<PathBuf>,
    pub soil_pbr: Option<PathBuf>,
    pub soil_tile_m: f32,
    /// Real relief (`wall_shape`): how deep the walls are pushed in, the
    /// size of the bulges, the height of the layers and the size of the
    /// pieces the triangles are cut into, in metres. A depth of 0 leaves
    /// the walls flat.
    pub shape_depth_m: f32,
    pub shape_size_m: f32,
    pub shape_layer_m: f32,
    pub shape_step_m: f32,
}
/// The file of rock materials.
#[derive(Clone, Debug)]
pub struct Materials {
    pub file: PathBuf,
    pub rocks: Vec<Rock>,
}
/// The material file under the mod folder `root`.
pub(crate) fn file_of(root: &Path) -> Option<PathBuf> {
    todo!()
}
impl Materials {
    pub fn read(file: &Path) -> Result<Materials, String> {
        todo!()
    }
    #[doc(hidden)]
    pub fn parse(text: &str, file: &Path) -> Result<Materials, String> {
        todo!()
    }
}
/// The rock an area draws: its material and its pictures.
pub struct AreaWalls {
    pub rock: Rock,
    /// Whether the rock has its large picture (the second surface).
    pub has_macro: bool,
    /// Which surface the moss is, when the rock has moss.
    pub moss_layer: Option<u32>,
    /// Which surface the soil is, when the rock has it.
    pub soil_layer: Option<u32>,
    pub surfaces: Surfaces,
    /// The walls' shapes from the area's bake (`wall_bake`), when the rock
    /// asks for shaping. The scene loader fills it in.
    pub shapes: Option<std::sync::Arc<crate::wall_bake::WallShapes>>,
}
impl AreaWalls {
    /// The first rock of `materials` with its pictures, when it has one
    /// and its pictures read.
    pub fn load(materials: &Materials) -> Result<Option<AreaWalls>, String> {
        todo!()
    }
    /// Its params. Of the ground's views only KOTOR's own texture
    /// (`GroundView::Kotor`) applies to walls; the others are the floor
    /// mask's.
    fn params(&self, view: GroundView) -> GroundParams {
        todo!()
    }
}
/// Uploads the loaded area's rock pictures and params.
fn update_walls(
    scene: Res<crate::scene::SceneContent>,
    view: Res<GroundView>,
    mut images: ResMut<Assets<Image>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    todo!()
}
/// The rock's placeholders and its upload.
pub struct SurfaceWallsPlugin;
impl Plugin for SurfaceWallsPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
