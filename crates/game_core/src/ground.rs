//! An area's ground: layers of soil, moss and litter that take over the
//! floor faces drawn with some of KOTOR's textures, placed by rules over
//! the same measures as the flora (`grass_blades::FieldMap`).
//!
//! The ground is read from `ground/<area>.toml` in the latest mod folder
//! that has one (`area_data`). An area without that file, or a run under
//! Classic lighting, draws its floors as kjk main draws them.
//!
//! When the area loads, the rules are worked out on a grid over the
//! walkmesh, the mask (`GroundMask`): one weight per layer in each cell.
//! The room shader reads it under `GROUND_LAYERS`, at each pixel's place
//! seen from above. A layer can also grow only in shade, which the shader
//! reads from the room's own lightmap at that pixel (`Layer::shade`).
//!
//! The file:
//!
//! ```toml
//! # The KOTOR textures whose floor faces the ground takes over.
//! textures = ["dxn_grs6", "dxn_dirt2"]
//! # The side of the mask's cells, in metres.
//! cell_m = 0.5
//! # Values defined from the measures, as in a flora file.
//! vars = ["worn = 1 - smooth(0.4, 1.2, track)"]
//!
//! [[layers]]
//! name = "track"
//! # A surface blends with the others by height; a cover lies on top.
//! kind = "surface"
//! # Its colour in the map view (`GroundView::Masks`).
//! map = [0.93, 0.9, 0.8]
//! when = "1.2 * worn"
//! # Optional: it grows only where the lightmap is darker than this, fully
//! # under the first value and not at all over the second (0 to 1).
//! shade = [0.15, 0.3]
//! # A surface's picture, next to the file: its colour, and its height in
//! # alpha. Every surface's picture has the same square size.
//! picture = "402dxn/track.png"
//! # Its normal's X and Y (OpenGL) in RG, its roughness in B and its
//! # occlusion in A, the same size as the picture.
//! pbr = "402dxn/track_pbr.png"
//! # The metres one repeat of the picture covers.
//! tile_m = 2.5
//! ```
//!
//! Where the surfaces meet, the one standing higher wins: each surface's
//! weight plus its height times `blend_depth` (default 0.6), and the
//! surfaces within `blend_soft` (default 0.15) of the highest are mixed.
//! Their heights also sink the pixels by parallax, up to `relief_m`
//! (default 0.04) under the face, within 16 m of the camera. The relief
//! casts its own shadows away from the main light, as dark as `shadow`
//! (0.8). Its hollows are darker by `cavity` (0.4) and wet and glossy by
//! `wet_hollows` (0.5). The colour and the roughness wander by `variation`
//! (0.12) over tens of metres.
//!
//! A cover layer's pieces, such as dead leaves, are drawn from pictures
//! rendered at a few levels, each showing the pieces that fell first:
//!
//! ```toml
//! picture = "402dxn/leaves_{tile}_{level}.png"
//! # The normal's X and Y in RG, the height in B, each piece's rank in A.
//! pbr = "402dxn/leaves_{tile}_{level}_data.png"
//! levels = [6, 15, 35, 100]
//! # A second tile is turned 30 degrees and shifted, to hide the repeats.
//! tiles = ["a", "b"]
//! tile_m = 1.5
//! roughness = 0.6
//! # The height in metres the data's blue stands for at 1.
//! height_m = 0.08
//! ```
//!
//! A file has at most `MAX_LAYERS` layers. The measure `light` is 1 in the
//! mask: shade comes from the lightmap in the shader instead. The ground
//! has one measure of its own, `plants`: the distance in metres to the
//! nearest plant of the flora above its first layer, up to `PLANTS_FAR_M`.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::image::{
    ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, ShaderType, TextureDimension, TextureFormat, TextureViewDescriptor,
    TextureViewDimension,
};
use bevy::render::storage::ShaderBuffer;
use serde::Deserialize;
use crate::flora_rules::{Expr, MEASURES, Names};
use crate::grass_blades::{FieldMap, Gate};
/// The mask of the loaded area, bound to the floors the ground takes over.
pub const GROUND_MASK: Handle<Image> = uuid_handle!(
    "8b2c4e61-7d3f-4a95-b0c6-2e1f9d8a7b54"
);
/// The surfaces' pictures of the loaded area (`Surfaces`).
pub const GROUND_SURFACES: Handle<Image> = uuid_handle!(
    "ad4e6083-9f5b-4cb7-92e8-4a3b1fac9d76"
);
/// The cover's colours and data (`Cover`).
pub const GROUND_COVER: Handle<Image> = uuid_handle!(
    "cf6a82a5-b17d-4ed9-b40a-6c5d31cebf98"
);
pub const GROUND_COVER_DATA: Handle<Image> = uuid_handle!(
    "d07b93b6-c28e-4fea-a51b-7d6e42dfc0a9"
);
/// The surfaces' normals, roughness and occlusion (`Surfaces::pbr`).
pub const GROUND_SURFACES_PBR: Handle<Image> = uuid_handle!(
    "be5f7194-a06c-4dc8-a3f9-5b4c20bdae87"
);
/// Where the mask lies and how its layers are drawn (`GroundParams`).
pub const GROUND_PARAMS: Handle<ShaderBuffer> = uuid_handle!(
    "9c3d5f72-8e4a-4ba6-81d7-3f2a0e9b8c65"
);
/// The share of a cover each of its two tiles shows: a little over half,
/// so together they cover it all.
const COVER_TILE_SHARE: f32 = 0.55;
/// How dark the ground is next to a cover's pieces, under their edges.
const COVER_CONTACT: f32 = 0.7;
/// The most layers a ground file may have: one per channel of the mask.
pub const MAX_LAYERS: usize = 4;
/// The most cells a side of the mask may have; a bigger area gets bigger
/// cells.
const MAX_CELLS: usize = 2048;
/// A weight is kept from 0 to this in the mask.
const MAX_WEIGHT: f32 = 2.0;
/// How far, in cells, the mask reaches past the walkable faces, so the
/// drawn floor at the walkmesh's edge still finds its weights.
#[doc(hidden)]
pub const MARGIN_CELLS: i32 = 4;
/// The `plants` measure of a cell with no plant nearer than this.
#[doc(hidden)]
pub const PLANTS_FAR_M: f32 = 16.0;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileToml {
    textures: Vec<String>,
    #[serde(default = "default_cell")]
    cell_m: f32,
    #[serde(default)]
    vars: Vec<String>,
    #[serde(default)]
    layers: Vec<LayerToml>,
    #[serde(default = "default_blend_depth")]
    blend_depth: f32,
    #[serde(default = "default_blend_soft")]
    blend_soft: f32,
    #[serde(default = "default_relief")]
    relief_m: f32,
    #[serde(default = "default_shadow")]
    shadow: f32,
    #[serde(default = "default_cavity")]
    cavity: f32,
    #[serde(default = "default_variation")]
    variation: f32,
    #[serde(default = "default_wet_hollows")]
    wet_hollows: f32,
}
fn default_shadow() -> f32 {
    todo!()
}
fn default_cavity() -> f32 {
    todo!()
}
fn default_variation() -> f32 {
    todo!()
}
fn default_wet_hollows() -> f32 {
    todo!()
}
fn default_relief() -> f32 {
    todo!()
}
fn default_blend_depth() -> f32 {
    todo!()
}
fn default_blend_soft() -> f32 {
    todo!()
}
fn default_tile() -> f32 {
    todo!()
}
fn default_cell() -> f32 {
    todo!()
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LayerToml {
    name: String,
    kind: Kind,
    map: [f32; 3],
    when: String,
    shade: Option<[f32; 2]>,
    picture: Option<String>,
    pbr: Option<String>,
    levels: Option<Vec<u32>>,
    tiles: Option<Vec<String>>,
    roughness: Option<f32>,
    height_m: Option<f32>,
    #[serde(default = "default_tile")]
    tile_m: f32,
}
/// How a layer draws: blended with the others by height, or on top of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Surface,
    Cover,
}
/// One layer of the ground.
#[derive(Clone, Debug)]
pub struct Layer {
    pub name: String,
    pub kind: Kind,
    /// Its colour in the map view.
    pub map: [f32; 3],
    /// Its weight at a cell, from the measures and `Ground::vars`.
    pub when: Expr,
    /// Grows only where the lightmap is darker: fully under the first
    /// value, not at all over the second.
    pub shade: Option<[f32; 2]>,
    /// A surface's picture: its colour, and its height in alpha.
    pub picture: Option<PathBuf>,
    /// Its normal's X and Y (OpenGL) in RG, its roughness in B and its
    /// occlusion in A. For a cover, its data instead (`Cover::data`).
    pub pbr: Option<PathBuf>,
    /// A cover's levels: the percent of its pieces each level's pictures
    /// show, from the fewest to all of them.
    pub levels: Vec<u32>,
    /// A cover's tiles: each a set of pictures laid over the others, turned
    /// and shifted.
    pub tiles: Vec<String>,
    /// A cover's roughness.
    pub roughness: f32,
    /// How high a cover's pieces stand over the face at their top, in
    /// metres: the height its data's blue stands for at 1.
    pub height_m: f32,
    /// The metres one repeat of the picture covers.
    pub tile_m: f32,
}
/// An area's ground file.
#[derive(Clone, Debug)]
pub struct Ground {
    pub file: PathBuf,
    /// The KOTOR textures it takes over, in lower case.
    pub textures: Vec<String>,
    pub cell_m: f32,
    /// The values the file defines, in order, each into its slot.
    vars: Vec<(usize, Expr)>,
    slots: usize,
    pub layers: Vec<Layer>,
    /// How much a surface's height counts against its weight where
    /// surfaces meet.
    pub blend_depth: f32,
    /// How close to the highest surface another one is still mixed in.
    pub blend_soft: f32,
    /// How deep the surfaces' relief goes under the face, in metres, seen
    /// by parallax.
    pub relief_m: f32,
    /// How dark the relief's own shadows are, from 0 to 1.
    pub shadow: f32,
    /// How much darker the relief's hollows are, from 0 to 1.
    pub cavity: f32,
    /// How much the colour and the roughness wander over tens of metres.
    pub variation: f32,
    /// How wet and glossy the relief's hollows are, from 0 to 1.
    pub wet_hollows: f32,
}
/// The ground file of area `area` under the mod folder `root`.
pub(crate) fn file_of(root: &Path, area: &str) -> Option<PathBuf> {
    todo!()
}
impl Ground {
    pub fn read(file: &Path) -> Result<Ground, String> {
        todo!()
    }
    #[doc(hidden)]
    pub fn parse(text: &str, file: &Path) -> Result<Ground, String> {
        todo!()
    }
    /// The pictures of the surface layers, one slice per layer in the
    /// layers' order (a flat grey for a layer without one), or none when no
    /// surface has a picture.
    pub fn surfaces(&self) -> Result<Option<Surfaces>, String> {
        todo!()
    }
    /// The pictures of the first cover layer that has them: each tile's
    /// levels, `{tile}` and `{level}` in its picture's and its data's names
    /// standing for the tile's name and the level's percent.
    pub fn cover(&self) -> Result<Option<Cover>, String> {
        todo!()
    }
    /// The picture `which` names for each surface layer, if any.
    fn read_pictures(
        &self,
        which: impl Fn(&Layer) -> Option<&PathBuf>,
    ) -> Result<Vec<Option<image::RgbaImage>>, String> {
        todo!()
    }
    /// Each layer's weight at `at` (game space) from its measures, in the
    /// order `MEASURES` names them, then `plants`.
    #[doc(hidden)]
    pub fn weights(
        &self,
        measures: [f32; MEASURES.len() + 1],
        at: Vec2,
    ) -> [f32; MAX_LAYERS] {
        todo!()
    }
}
/// The weights of the ground's layers on a grid seen from above: one RGBA
/// cell per `cell` metres, a layer per channel, from 0 to `MAX_WEIGHT`.
pub struct GroundMask {
    /// The corner of the grid with the least X and Y (game space).
    pub min: Vec2,
    pub cell: f32,
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}
/// The walkable faces of the walkmesh worked out on the mask's grid: each
/// cell's height and how upright its face is, where a face covers it.
fn raster(
    faces: &[(u32, [[f32; 3]; 3])],
    min: Vec2,
    cell: f32,
    width: usize,
    height: usize,
) -> Vec<Option<(f32, f32)>> {
    todo!()
}
/// Each cell's distance in metres to the nearest of `points`, up to
/// `PLANTS_FAR_M`, on a grid of `width` by `height` cells of `cell` metres
/// from `min`. It is a chamfer distance: within 8% of the true one.
#[doc(hidden)]
pub fn distance_to(
    points: &[Vec2],
    min: Vec2,
    cell: f32,
    width: usize,
    height: usize,
) -> Vec<f32> {
    todo!()
}
impl GroundMask {
    /// The mask of `ground` over every room's walkmesh faces (game space,
    /// with their materials) and the flora's `plants` (game space, seen
    /// from above), or none when the area has no walkable face.
    pub fn build(
        ground: &Ground,
        faces: &[(u32, [[f32; 3]; 3])],
        surfaces: Option<&collision_odyssey::Surfaces>,
        gates: &[Gate],
        plants: &[Vec2],
    ) -> Option<GroundMask> {
        todo!()
    }
    fn image(&self) -> Image {
        todo!()
    }
}
/// Each picture of `pictures` with its mipmaps, one after the other, and
/// `blank` in place of a missing one.
pub(crate) fn with_mips(
    pictures: Vec<Option<image::RgbaImage>>,
    size: u32,
    mips: u32,
    blank: [u8; 4],
) -> Vec<u8> {
    todo!()
}
/// The surfaces' pictures as one texture array: each layer's slice with
/// its mipmaps, layer after layer. Their colours are read as they are
/// stored, as KOTOR's textures are.
pub struct Surfaces {
    pub size: u32,
    pub mips: u32,
    pub layers: u32,
    /// The colour, and the height in alpha.
    pub colour: Vec<u8>,
    /// The normal's X and Y (OpenGL) in RG, the roughness in B and the
    /// occlusion in A.
    pub pbr: Vec<u8>,
}
impl Surfaces {
    pub(crate) fn image(&self, data: &[u8]) -> Image {
        todo!()
    }
}
/// Square pictures of one size as a texture array, each with its mipmaps,
/// one after the other.
pub struct TextureArray {
    pub size: u32,
    pub mips: u32,
    pub layers: u32,
    pub data: Vec<u8>,
}
/// A cover layer's pictures: for each tile, its levels from the fewest
/// pieces to all of them, in a texture array of colours (with alpha) and
/// one of data: the normal's X and Y (OpenGL) in RG, the height in B and
/// each piece's rank in A, the order it fell in from 0 to 1. A level shows
/// the pieces whose rank is under its share.
pub struct Cover {
    /// Which of the ground's layers it is.
    pub layer: usize,
    /// Each level's share of the pieces, from 0 to 1.
    pub levels: Vec<f32>,
    pub tiles: u32,
    pub tile_m: f32,
    pub roughness: f32,
    pub height_m: f32,
    pub colour: TextureArray,
    pub data: TextureArray,
}
impl TextureArray {
    fn image(&self) -> Image {
        todo!()
    }
}
/// An area's ground as the loader made it: the file, its mask and its
/// surfaces' pictures.
pub struct AreaGround {
    pub ground: Ground,
    pub mask: GroundMask,
    pub surfaces: Option<Surfaces>,
    pub cover: Option<Cover>,
}
impl AreaGround {
    fn params(&self, view: GroundView) -> GroundParams {
        todo!()
    }
}
/// What `odyssey.wesl` reads of the ground (`GroundParams` there).
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub struct GroundParams {
    /// xy: the mask's corner (game X and Y), z: 1 over the cell's side,
    /// w: the cell's side in metres.
    pub bounds: Vec4,
    /// x, y: the mask's cells across and along, z: the view
    /// (`GroundView`), w: how many layers there are.
    pub info: Vec4,
    /// Each layer's colour in the map view, and in w 1 for a cover layer.
    pub colours: [Vec4; MAX_LAYERS],
    /// Each layer's shade: x, y the lightmap's brightness where it grows
    /// fully and where it stops, z 1 when it grows only in shade.
    pub shade: [Vec4; MAX_LAYERS],
    /// One over the metres each layer's picture covers.
    pub tiles: Vec4,
    /// x: how much a surface's height counts where surfaces meet, y: how
    /// close to the highest surface another is still mixed in, z: 1 when
    /// the surfaces have pictures, w: how deep the relief goes in metres.
    pub blend: Vec4,
    /// x: how dark the relief's shadows are, y: how much darker its
    /// hollows are, z: how much the colour wanders, w: how wet its hollows
    /// are.
    pub look: Vec4,
    /// The cover's pictures: x which layer they are (-1 for none), y how
    /// many levels, z how many tiles, w one over the metres a tile covers.
    pub cover: Vec4,
    /// Each level's share of the cover's pieces.
    pub cover_levels: Vec4,
    /// x the cover's roughness, y the share of the cover each tile shows,
    /// z how dark the cover's shadow on the ground under it is, w how high
    /// its pieces stand over the face in metres.
    pub cover_look: Vec4,
    /// Rock walls (`surface_walls`): x 1 when the faces are rock walls,
    /// whose first surface is projected from the world's three axes, y how
    /// sharply the projections part, z how much their heights decide where
    /// one gives way to another, w how far each hex tile may turn (under 0
    /// without hex tiling). All 0 on floors.
    pub wall: Vec4,
    /// A rock wall's large picture (the second surface, `tiles.y` repeats a
    /// metre): x 1 when it has one, y how much its light and dark scale the
    /// colour, z how much its tilt adds to the normal; w how many of the
    /// rock's repeats its hex tiles are across. All 0 on floors.
    pub wall_macro: Vec4,
    /// A rock wall's water and moss: x how wet the whole rock is, y how
    /// much wetter the rain streaks are, z how much moss grows on its
    /// ledges, w which surface the moss is (`tiles.z` its repeats a metre).
    /// All 0 on floors.
    pub wall_wet: Vec4,
}
/// How the floors the ground takes over are drawn.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum GroundView {
    /// The ground's layers drawn as they are meant to be.
    #[default]
    Off = 0,
    /// Each cell in the colour of its strongest layer, unlit.
    Masks = 1,
    /// The lightmap's brightness under the ground, as a ramp of colours
    /// from blue (dark) to red (0.5 and over), to set the layers' shade by.
    Shade = 2,
    /// KOTOR's own texture, to compare with.
    Kotor = 3,
}
impl GroundView {
    pub fn parse(word: &str) -> Option<GroundView> {
        todo!()
    }
}
/// A placeholder for the surfaces' pictures: one grey texel.
pub(crate) fn empty_surfaces() -> Image {
    todo!()
}
/// A placeholder mask: one empty cell.
pub fn empty_image() -> Image {
    todo!()
}
/// Uploads the loaded area's mask and its params, again when the view
/// changes.
fn update_ground(
    scene: Res<crate::scene::SceneContent>,
    view: Res<GroundView>,
    mut images: ResMut<Assets<Image>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    todo!()
}
/// The ground's placeholders and its upload.
pub struct GroundPlugin;
impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
