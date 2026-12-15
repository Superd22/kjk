//! The Ultra path's grass shapes (step 4 of the Ultra grass plan in
//! `docs/research/2026-12-12-youtube-grass-technique.md`).
//!
//! On the Ultra path (`grass::GrassContact`) a tuft can be drawn as more
//! than KOTOR's one upright quad. An area with a flora file (`flora`) draws
//! its layers of plants from the file's sheet: each tuft three curved cards
//! cut from its plant's cell. For tests, `KJK_GRASS_BLADES` draws an area
//! without a file in one of the first prototypes: crossed cards, curved
//! cards cut from a new grass picture, small clumps of modelled blades, or
//! blades made here with no picture. Those keep each tuft's quarter of the
//! area's texture by the area's chances.
//!
//! A patch's mesh holds no data of its own. `grass.wesl` takes each vertex
//! from two lists by the vertex's number: the patch's tufts
//! (`tuft_list`) and the shapes a tuft can take (`shape_list`), so a tuft
//! of a few hundred triangles costs a few bytes a vertex.
use asset_odyssey::grass::Tuft;
use asset_odyssey::texture::{Encoding, TextureIr};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{MeshVertexAttribute, PrimitiveTopology, VertexFormat};
use bevy::prelude::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
/// The shapes a tuft can take on the Ultra path.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    /// Three of KOTOR's own quads, crossed.
    Cross,
    /// Three curved cards cut from a new grass picture (`cards.png`).
    Cards,
    /// Small clumps of modelled blades (`clumps.obj`, `clumps.png`).
    Clumps,
    /// Blades made here, with no picture.
    Blades,
}
/// A prototype shape for an area without a flora file, asked for by
/// `KJK_GRASS_BLADES` (`cross`, `cards`, `clumps` or `blades`); none
/// otherwise, and the area draws KOTOR's quads.
pub fn shape() -> Option<Shape> {
    todo!()
}
/// The Grass Density setting (`settings::GRASS_DENSITY`), as the next area
/// loaded reads it.
static DENSITY: AtomicU32 = AtomicU32::new(0x3f80_0000);
/// Takes the Grass Density setting for the next area loaded.
pub fn set_density(density: f32) {
    todo!()
}
/// The Grass Density setting (1 Normal, 2 Dense, 4 Very Dense), or
/// `KJK_GRASS_DENSITY` for a test.
pub fn setting() -> f32 {
    todo!()
}
/// How many times the area's density a prototype shape's tufts are placed
/// at. `None` when no prototype is asked for, or its art is missing.
pub fn density() -> Option<f32> {
    todo!()
}
/// A prototype shape's art `file`: `KJK_GRASS_ART/<file>`, for a test.
/// The prototype shapes (`KJK_GRASS_BLADES`) are tests only, so their art
/// is not read from the mods. Without it the area draws KOTOR's quads.
fn art(file: &str) -> Option<PathBuf> {
    todo!()
}
/// A shaped patch's vertices: one attribute of 4 bytes, never read, which
/// only gives the mesh its number of vertices.
pub const SLOT: MeshVertexAttribute = MeshVertexAttribute::new(
    "GrassSlot",
    988_540_920,
    VertexFormat::Float32,
);
/// A mesh of `count` vertices that hold nothing (`grass.wesl` pulls them).
pub fn blank_mesh(count: usize) -> Mesh {
    todo!()
}
/// One vertex of a tuft's shape. `place` is across the ground in quads
/// (x, y, before the tuft's turn) and up as a share of the tuft's height
/// (z); `sway` its share of the wind's push; `uv` its place on the picture
/// (on its quarter when the shape is quartered), v rising up the plant;
/// `shade` the blade's own brightness.
#[derive(Clone, Copy, Debug)]
#[doc(hidden)]
pub struct ShapeVertex {
    pub place: Vec3,
    pub sway: f32,
    pub uv: Vec2,
    pub shade: f32,
    /// On a card that lies on the ground (the flora's `carpet_cell`).
    pub ground: bool,
    /// On the card that lies across the plant, showing it from above (the
    /// kind's `top_cell`).
    pub top: bool,
    /// A real mesh's own normal, in the template's space (Z up).
    pub normal: Option<Vec3>,
    /// The frond or leaf of a real mesh it belongs to (`find_fronds`): x a
    /// number from 0 to 1 that the frond's vertices share, y how much of
    /// the frond's turn it takes (0 at its root, 1 at its tip; 1 on a stiff
    /// blade, which turns about its stalk), z how much it flutters
    /// (0 to 1), w how far along the frond it is (0 its root, 1 its
    /// farthest point). All 0 on cards and blades.
    pub frond: Vec4,
    /// The root of its frond, in the same space as `place`.
    pub root: Vec3,
    /// On a stiff blade (a floating part), the point of its stem it hangs
    /// from, in the same space as `place`, and the share of the frond's
    /// turn that point takes. The blade then follows that point and rocks
    /// about it. `None` elsewhere.
    pub stalk: Option<(Vec3, f32)>,
}
/// The shapes a tuft can take and how they are drawn.
pub struct Shapes {
    /// Every shape has this many vertices (a triangle list).
    pub vertices: usize,
    templates: Vec<Vec<ShapeVertex>>,
    /// The picture is a sheet of this many cells across and down, one
    /// kind of plant each, the shape's uv on its kind's cell; 0 when the
    /// uv is on the whole picture.
    columns: u32,
    /// The shape samples a picture; else every texel is solid.
    textured: bool,
    /// Its vertices carry their own normals (a real mesh's).
    normals: bool,
    /// Per kind of plant: how it is drawn (`KindGpu`).
    kinds: Vec<KindGpu>,
    /// The picture the shape samples, when not the area's.
    pub art: Option<TextureIr>,
    /// The relief of its picture's leaves (`relief`), which bends the
    /// normals of the kinds shaded with `flora::Shading::relief`.
    pub relief: Option<TextureIr>,
    /// The maps of its leaves (`leaf_maps`), when its kind names any.
    pub maps: Option<TextureIr>,
    /// The flora's kinds that are not cards, each drawn apart from the
    /// rest (`split`): their shapes, and each plant's group (0 the cards,
    /// then one per entry of `others`).
    others: Vec<Group>,
    group_of: Vec<u8>,
}
/// The shapes of a kind of plant that is not drawn from the sheet's cards:
/// a real mesh's variants, or blades made here.
struct Group {
    templates: Vec<Vec<ShapeVertex>>,
    art: Option<TextureIr>,
    relief: Option<TextureIr>,
    maps: Option<TextureIr>,
    normals: bool,
}
/// The most kinds of plant (`grass.wesl`'s `KINDS`).
const KINDS: usize = crate::flora::MOST_KINDS;
/// `KindGpu::flags`: a card lies on the ground under the plant
/// (`carpet_cell`).
const KIND_CARPET: u32 = 1;
/// Far away, the plant is one flat card turned to the camera.
const KIND_FLAT_FAR: u32 = 2;
/// It fades with a dither between the camera and the main character.
const KIND_CAMERA_FADE: u32 = 4;
/// Its cards widen with the tuft's size, as they grow taller.
const KIND_WIDEN: u32 = 8;
/// A card lies across the plant, showing it from above (`top_cell`).
const KIND_TOP: u32 = 16;
/// A real mesh (`flora::KindShape::Mesh`): its own normals, and its base
/// at the ground.
const KIND_MESH: u32 = 32;
/// A piece that lies on the ground and follows its slope.
const KIND_LIE: u32 = 64;
/// A plant of the flora, shaded by its kind's `flora::Shading`. The
/// prototype shapes (`Shape`) are not.
const KIND_SHADED: u32 = 128;
/// A real mesh whose fronds and leaves each sway on their own
/// (`flora::Sway`, `find_fronds`).
const KIND_FRONDS: u32 = 256;
/// A kind of plant as `grass.wesl`'s `Kind` reads it.
#[derive(Clone, Copy, Debug)]
struct KindGpu {
    /// The colour multiplied in at the root and at the top.
    low: Vec3,
    high: Vec3,
    /// The tuft's height as a share of quad × size.
    height: f32,
    /// Its colour in the map pictures, and how high its layer stands
    /// (`flora::Height`, 0 to 3).
    map: Vec3,
    tier: f32,
    /// Its cell of the sheet, its flags, and the carpet's cell.
    cell: u32,
    flags: u32,
    carpet_cell: u32,
    /// Whole to this distance from the camera (metres), gone at the next,
    /// and flat from the third (0: never).
    near_m: f32,
    far_m: f32,
    flat_m: f32,
    /// Its cards' width against a quad.
    width: f32,
    /// The cell of its top card (`KIND_TOP`).
    top_cell: u32,
    /// The share of the floor's colour it takes at its base.
    floor: f32,
    /// How it is shaded (`KIND_SHADED`).
    shading: crate::flora::Shading,
    /// How its fronds move (`KIND_FRONDS`).
    sway: crate::flora::Sway,
}
/// KOTOR's grass is whole to 15 m and gone at 30 m (`grass::NEAR_M`,
/// `FAR_M`).
impl Default for KindGpu {
    fn default() -> KindGpu {
        todo!()
    }
}
/// What a quarter of a grass picture holds: the plant's height as a share
/// of the quarter, and its mean colour low and high on the plant (stored
/// values), and overall.
#[derive(Clone, Copy, Debug)]
struct Quarter {
    fill: f32,
    low: Vec3,
    high: Vec3,
    mean: Vec3,
}
/// The quarters of an RGBA8 picture whose row 0 is the plants' bottom (the
/// grass texture's stored order), in the executable's order: lower left,
/// lower right, upper left, upper right.
fn quarters(rgba: &[u8], width: usize, height: usize) -> [Quarter; 4] {
    todo!()
}
/// A texture's first level as RGBA8, rows in stored order.
fn rgba_of(texture: &TextureIr) -> Option<Vec<u8>> {
    todo!()
}
/// A PNG as an RGBA8 texture whose row 0 is the picture's bottom row, so
/// that v rises up the picture as it rises up a KOTOR grass quad.
fn picture(path: &std::path::Path) -> Option<TextureIr> {
    todo!()
}
/// A little generator for the shapes made here, the same every run.
struct Dice(u32);
impl Dice {
    fn unit(&mut self) -> f32 {
        todo!()
    }
    fn between(&mut self, low: f32, high: f32) -> f32 {
        todo!()
    }
}
/// A quad strip from `rows` (left, right) pairs, bottom first, as a
/// triangle list.
fn strip(rows: &[(ShapeVertex, ShapeVertex)], out: &mut Vec<ShapeVertex>) {
    todo!()
}
/// Half the width, in quads, of the card that lies on the ground under a
/// base layer tuft.
const CARPET_HALF: f32 = 0.3;
/// A square card lying on the ground under the tuft, turned by `angle`,
/// showing the carpet from above.
fn carpet_card(angle: f32, out: &mut Vec<ShapeVertex>) {
    todo!()
}
/// A card `width` quads wide, standing at `angle` through the tuft's
/// point, in `rows` rows, its middle bowed out along its face by `bow`
/// quads at the top, and leaning along its face by `lean`.
fn card(
    angle: f32,
    width: f32,
    rows: usize,
    bow: f32,
    lean: f32,
    out: &mut Vec<ShapeVertex>,
) {
    todo!()
}
/// One blade made here: from `root` (quads), `tall` of the tuft's height,
/// `wide` quads at the root, bending out along `way` by `bend` quads at
/// the tip, in `segments` segments to a point.
#[allow(clippy::too_many_arguments)]
fn blade(
    root: Vec2,
    way: Vec2,
    tall: f32,
    wide: f32,
    bend: f32,
    turn: f32,
    segments: usize,
    shade: f32,
    out: &mut Vec<ShapeVertex>,
) {
    todo!()
}
/// Every template padded to the longest with triangles of no area.
fn padded(mut templates: Vec<Vec<ShapeVertex>>) -> (usize, Vec<Vec<ShapeVertex>>) {
    todo!()
}
/// The clumps of `clumps.obj`: each object (`o`) a template, its triangles
/// in the model's metres, Z up, standing on its lowest point. They are
/// scaled so that the tallest stands 1 high and keeps its width.
fn clumps(path: &std::path::Path) -> Option<Vec<Vec<ShapeVertex>>> {
    todo!()
}
/// Three curved cards through the tuft's point, cut from a sheet whose
/// cells are as wide as they are tall (`flora`) or from a grass picture,
/// with a card lying on the ground under the tuft when `carpet`; in six
/// variations.
fn curved_cards(dice: &mut Dice, square: bool, carpet: bool) -> Vec<Vec<ShapeVertex>> {
    todo!()
}
/// The height (as a share of the plant's) at which its top card lies.
const TOP_AT: f32 = 0.75;
/// The card that lies across the plant at `TOP_AT` of its height, turned by
/// `angle`, showing it from above.
fn top_card(angle: f32, out: &mut Vec<ShapeVertex>) {
    todo!()
}
/// The variants of a real mesh: each object (`o`) of an OBJ file, Z up, in
/// metres, standing on its origin, as triangles with their own normals.
/// Across and up are shares of `height` (the tallest variant's). A piece
/// that does not `lie` moves with the wind by its height.
fn mesh_variants(
    path: &std::path::Path,
    height: f32,
    lie: bool,
) -> Option<Vec<Vec<ShapeVertex>>> {
    todo!()
}
/// A part of a plant whose lowest point stands higher than this share of
/// the plant's height floats: it joins the part nearest to it, and turns
/// with it as one stiff blade.
const FROND_ROOTED: f32 = 0.12;
/// A floating part is matched to its neighbour by at most this many of its
/// points.
const FROND_PROBES: usize = 96;
/// A stiff blade (a floating part) flutters this share of what a leaflet
/// does.
const FROND_BLADE_FLUTTER: f32 = 0.3;
/// A frond's middle line is found in this many steps from root to tip.
const FROND_STEPS: usize = 8;
/// The fronds and leaves of one variant of a real mesh, a list of
/// triangles whose corners are the file's points `ids`: each vertex's
/// `ShapeVertex::frond`. A frond is a connected part of the mesh: corners
/// of one triangle and corners of one point of the file belong together.
/// Fronds that only touch, as at a fern's root, stay apart. A part that floats (its lowest point above
/// `FROND_ROOTED`), such as a leaf blade apart from its stem, joins the part
/// nearest to it. A frond's root is its lowest point. How far along it a
/// vertex is is its distance from the root against the frond's farthest
/// point, and it takes that share of the frond's turn. A floating part is
/// a stiff blade: it follows the corner it hangs from (its stalk) and rocks
/// about it as one piece. A vertex flutters the further it is from the frond's middle
/// line, which follows the frond's points in `FROND_STEPS` steps from root
/// to tip, and not near the root.
#[doc(hidden)]
pub fn find_fronds(template: &mut [ShapeVertex], ids: &[usize]) {
    todo!()
}
/// 0 below `low`, 1 above `high`, and a smooth step between.
fn smooth(low: f32, high: f32, x: f32) -> f32 {
    todo!()
}
/// Blades made here for a plant of the flora (`flora::KindShape::Blades`):
/// `count` blades about the plant's point, up to its height, each `width`
/// of its height wide at the root; in eight variations. Across is in
/// shares of the plant's height.
fn flora_blades(dice: &mut Dice, count: u32, width: f32) -> Vec<Vec<ShapeVertex>> {
    todo!()
}
/// The mean colour of the solid texels of the lowest and highest thirds of
/// `cell` (counted from the bottom left) of a sheet `columns` cells across.
fn cell_colours(art: &TextureIr, columns: u32, cell: u32) -> Option<(Vec3, Vec3)> {
    todo!()
}
/// What the shading (`flora::Shading`) needs to know of one vertex of a
/// plant, measured on its whole shape.
#[derive(Clone, Copy, Debug, PartialEq)]
#[doc(hidden)]
pub struct PlantMeasure {
    /// The way out from the plant's middle, in the template's space: the
    /// normal of the rounded mass the plant shades as.
    pub out: Vec3,
    /// Its height as a share of the plant's tallest point.
    pub up: f32,
    /// Its reach from the plant's upright axis, as a share of the plant's
    /// widest reach.
    pub reach: f32,
    /// How far along the plant it is, from 0 (the root) to 1 (the tips).
    pub tip: f32,
}
/// The middle of the rounded mass a plant shades as, as a share of its
/// height: lower than half, so that most of a low, spreading plant faces
/// up and only its lowest leaves face down.
const MIDDLE_UP: f32 = 0.35;
/// The measures of each vertex of `template`: its height against the
/// plant's tallest point, its reach against the plant's widest, how far
/// along the plant it is, and its way out from the plant's middle. The plant's root is the template's origin.
/// The cards that lie on the ground or across the plant, and a template
/// with no height, take neutral measures.
#[doc(hidden)]
pub fn plant_measures(template: &[ShapeVertex]) -> Vec<PlantMeasure> {
    todo!()
}
/// The relief is made from a picture no wider than this many texels: a
/// larger picture's smaller mip level is used.
const RELIEF_MOST: u32 = 2048;
/// The relief of the leaves of `art`: for each texel, a height that rises
/// from 0 at the leaf's outline (the alpha test's edge) to 1 in its middle,
/// in a rounded profile, and that height's slope across and up the
/// picture. R holds the height, G and B the slopes (0.5 flat), each slope
/// 1 where the height rises by its whole range over `RELIEF_WIDTH` of a
/// typical leaf's half width. A leaf's half width is taken as the 80th
/// percentile of the distance of its texels to the outline. Texels outside
/// the leaves are flat. `None` when the picture has no cut-out leaves.
#[doc(hidden)]
pub fn relief(art: &TextureIr) -> Option<TextureIr> {
    todo!()
}
/// The maps of a mesh's leaves that `maps` names, in one picture laid out
/// as its colour picture `art` is: R and G the normal map's x and y, B the
/// roughness and A the translucency. A map left out takes the value that
/// leaves the look as it is without maps: a flat normal, a roughness of
/// 0.5 (`grass.wesl`'s sheen as before) and full translucency. A map of
/// another size than `art` is read at the same place. `None` when `maps`
/// names none, or none reads.
fn leaf_maps(maps: &crate::flora::LeafMaps, art: &TextureIr) -> Option<TextureIr> {
    todo!()
}
/// The alpha that cuts a leaf from its picture (`grass.wesl`'s
/// `ALPHA_TEST`).
const RELIEF_CUT: f32 = 0.4;
/// A relief slope of 1 (`relief`) is a rise of the whole height over this
/// share of a typical leaf's half width.
const RELIEF_WIDTH: f32 = 0.5;
/// Each texel's distance, in texels, to the nearest texel outside the
/// `inside` mask (0 outside), measured exactly (Felzenszwalb and
/// Huttenlocher's two passes of lower parabolas).
fn distance_to_outline(inside: &[bool], w: usize, h: usize) -> Vec<f32> {
    todo!()
}
/// The squared distance transform of one line `f` (0 outside the mask, a
/// huge number inside) into `out`.
fn lower_envelope(f: &[f64], out: &mut [f64]) {
    todo!()
}
/// A unit normal as two signed 16-bit numbers, folded onto an octahedron
/// (`grass.wesl`'s `unfold`).
fn octahedron_bits(n: Vec3) -> u32 {
    todo!()
}
impl Shapes {
    /// The shapes of an area's flora (`flora::Flora`): curved cards cut
    /// from the file's sheet, for an area whose own grass texture is `area`
    /// and whose quads are `quad` metres. `None` when the sheet does not
    /// read.
    pub fn flora(
        flora: &crate::flora::Flora,
        area: &TextureIr,
        quad: f32,
    ) -> Option<Shapes> {
        todo!()
    }
    /// The group (0 the sheet's cards, then one per kind that is not
    /// cards) of each of the flora's plants (an index of `Flora::kinds`).
    pub fn group_of(&self, plant: u8) -> usize {
        todo!()
    }
    /// The shapes split by group (`group_of`): the sheet's cards first,
    /// then each kind that is not cards, each drawn apart, so a tuft is
    /// padded only to the largest shape of its own group. Every group keeps
    /// the same kinds.
    pub fn split(mut self) -> Vec<Shapes> {
        todo!()
    }
    /// The kinds the tufts are drawn as: each plant a layer grows, with
    /// the layer's distances and how it fades. Returns the shapes and, per
    /// layer and plant (an index of `Flora::kinds`), the kind its tufts are
    /// drawn as (`tuft_bytes`). Past `KINDS` in all, a plant is drawn as
    /// the first kind.
    pub fn with_layers(
        mut self,
        flora: &crate::flora::Flora,
        quad: f32,
    ) -> (Shapes, Vec<Vec<u8>>) {
        todo!()
    }
    /// The shapes of the prototype `shape` for an area without a flora
    /// file, from the area's grass texture `area`.
    pub fn new(shape: Shape, area: &TextureIr) -> Option<Shapes> {
        todo!()
    }
    /// The shapes as `grass.wesl`'s `shape_list` reads them.
    pub fn bytes(&self) -> Vec<u8> {
        todo!()
    }
    /// A patch's tufts as `grass.wesl`'s `tuft_list` reads them, each with
    /// its kind (`kinds`, an index of the shapes' kinds; the tuft's own
    /// quarter of the area's texture when none), its ground light, its
    /// colour where the patch is lit per tuft, and the floor's colour under
    /// it (alpha 0 where none is known).
    pub fn tuft_bytes(
        &self,
        tufts: &[Tuft],
        ground: &[[f32; 3]],
        colours: Option<&[[f32; 4]]>,
        kinds: Option<&[u8]>,
        floor: Option<&[[f32; 4]]>,
        light_ways: Option<&[u32]>,
    ) -> Vec<u8> {
        todo!()
    }
}
/// The ground's normal across (x, y) as two signed 16-bit numbers, as
/// `unpack2x16snorm` reads them.
fn slope_bits(normal: [f32; 3]) -> u32 {
    todo!()
}
/// The way the strongest of a probe's light comes from (Bevy's space), its
/// length how much of the light comes that way (0 to 1), as three 10-bit
/// numbers from -1 to 1, as the grass's `light_way_of` reads them.
pub fn light_way_bits(way: [f32; 3]) -> u32 {
    todo!()
}
/// How much of the way a prototype's new art is turned toward the area's
/// own colour. All the way made the darkest of KOTOR's quarters (Dxun's
/// leafy weed) draw nearly black.
const TOWARD_AREA: f32 = 0.6;
/// The colour that turns new art of mean `art` the share `share` of the
/// way to `own`.
fn toward(own: Vec3, art: Vec3, share: f32) -> Vec3 {
    todo!()
}
/// The mean colour of a picture's solid texels.
fn art_mean(art: &TextureIr) -> Vec3 {
    todo!()
}
/// Where a tuft stands among the area's walkmesh: metres to the nearest
/// water, obstacle (a face no one walks on, or the walkmesh's edge), path
/// (a walkable face no grass grows on), walkable face, and gate (a door, or
/// a trigger zone, inside which it is 0), each at most `FIELD_REACH_M`, and
/// how upright its ground is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fields {
    pub water: f32,
    pub obstacle: f32,
    pub path: f32,
    pub up: f32,
    pub walk: f32,
    pub gate: f32,
    /// Metres from the middle line of the bare ground it stands on: the
    /// walkable ground that grows no grass, between grass, obstacles and
    /// the walkmesh's edge (`track_field`). 0 on that line, and
    /// `FIELD_REACH_M` on grass and far from bare ground. A rule that keeps
    /// plants off small values leaves a worn track down the middle of a
    /// path.
    pub track: f32,
    /// The tuft stands under drawn water (`water_faces`): no plant grows
    /// there, so none covers the water.
    pub submerged: bool,
    /// The tuft stands over a face of the walkmesh (within 1.5 m of its
    /// height).
    pub over_walk: bool,
}
/// A door or a trigger zone, which plants above the hip keep clear of
/// (`flora::Layer::clear_m`): a door's point, or a trigger's outline (game
/// space).
#[derive(Debug, Clone)]
pub enum Gate {
    Door([f32; 3]),
    Zone(Vec<[f32; 3]>),
}
#[doc(hidden)]
pub const FIELD_REACH_M: f32 = 12.0;
const FIELD_CELL_M: f32 = 2.0;
/// What a walkmesh surface is to the plants.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ground {
    Grass,
    Water,
    Obstacle,
    Path,
    Other,
}
/// The material given to a drawn water triangle (`water_faces`) among the
/// walkmesh faces.
pub const DRAWN_WATER: u32 = u32::MAX;
fn ground_of(surfaces: Option<&collision_odyssey::Surfaces>, material: u32) -> Ground {
    todo!()
}
/// Whether a walkmesh surface's label is water, which no plant grows on.
pub fn is_water_label(label: &str) -> bool {
    todo!()
}
/// Points along each face of a kind, on a grid of `FIELD_CELL_M` cells.
struct PointGrid(std::collections::HashMap<(i32, i32), Vec<Vec2>>);
impl PointGrid {
    fn cell(p: Vec2) -> (i32, i32) {
        todo!()
    }
    fn add(&mut self, p: Vec2) {
        todo!()
    }
    /// Points along a segment, no farther apart than half a cell.
    fn add_segment(&mut self, a: Vec2, b: Vec2) {
        todo!()
    }
    fn nearest(&self, p: Vec2) -> f32 {
        todo!()
    }
    /// The distance to the nearest point, at most `most`.
    fn nearest_within(&self, p: Vec2, most: f32) -> f32 {
        todo!()
    }
}
/// Whether `p` lies inside the polygon `outline` (seen from above).
fn inside(outline: &[Vec2], p: Vec2) -> bool {
    todo!()
}
/// Triangles (game space) by the cells of a grid they reach, seen from
/// above.
#[derive(Default)]
struct FaceGrid(std::collections::HashMap<(i32, i32), Vec<[[f32; 3]; 3]>>);
impl FaceGrid {
    const CELL_M: f32 = 2.0;
    fn add(&mut self, t: [[f32; 3]; 3]) {
        todo!()
    }
    /// A triangle lies under or over `p` within 1.5 m of its height.
    fn covers(&self, p: [f32; 3]) -> bool {
        todo!()
    }
}
/// The point stands inside a water triangle seen from above and below its
/// surface (with 5 cm to spare).
fn under_water(pools: &[[[f32; 3]; 3]], p: [f32; 3]) -> bool {
    todo!()
}
/// The area's walkmesh seen as distance fields (`Fields`): the grids of its
/// water, obstacles, paths, walkable faces and gates, which a measure can be
/// asked at any point (`FieldMap::fields_at`). The flora asks them at each
/// tuft (`place_fields`), the ground on a regular grid (`ground`).
pub struct FieldMap {
    water: PointGrid,
    obstacle: PointGrid,
    path: PointGrid,
    walkable: PointGrid,
    gate: PointGrid,
    zones: Vec<Vec<Vec2>>,
    pools: Vec<[[f32; 3]; 3]>,
    walkmesh: FaceGrid,
    edges_of: SegmentGrid,
    bare_faces: SegmentGrid,
}
impl FieldMap {
    /// The fields of every room's walkmesh faces (game space, with their
    /// materials). The walkmesh's open edges, where no other face continues
    /// it, count as obstacles: rocks, trees and walls are often holes in it.
    pub fn new(
        faces: &[(u32, [[f32; 3]; 3])],
        surfaces: Option<&collision_odyssey::Surfaces>,
        gates: &[Gate],
    ) -> FieldMap {
        todo!()
    }
    /// The distance from the middle line of the bare ground, on a grid of
    /// `TRACK_CELL_M` over the cells of `points` (`track_field`).
    pub fn track(&self, points: &[Vec2]) -> TrackField {
        todo!()
    }
    /// The measures at `at` (game space), on ground as upright as `up`,
    /// with `track` from a `TrackField` that holds its cell.
    pub fn fields_at(&self, at: [f32; 3], up: f32, track: &TrackField) -> Fields {
        todo!()
    }
    /// The bare ground's triangles (seen from above) in the grid's cells,
    /// for the log.
    fn bare_triangle_cells(&self) -> usize {
        todo!()
    }
}
/// Each shaped tuft's `Fields`, from every room's walkmesh faces (game
/// space, with their materials), as `FieldMap::new` reads them.
pub fn place_fields(
    patches: &mut [crate::viewer::GrassPatch],
    faces: &[(u32, [[f32; 3]; 3])],
    surfaces: Option<&collision_odyssey::Surfaces>,
    gates: &[Gate],
) {
    todo!()
}
/// Segments and triangles seen from above, by the cells of a 2 m grid they
/// reach: the exact edges and the bare ground of the track (`track_field`).
#[derive(Default)]
#[doc(hidden)]
pub struct SegmentGrid {
    segments: std::collections::HashMap<(i32, i32), Vec<(Vec2, Vec2)>>,
    triangles: std::collections::HashMap<(i32, i32), Vec<[Vec2; 3]>>,
}
impl SegmentGrid {
    const CELL_M: f32 = 2.0;
    fn cells(low: Vec2, high: Vec2) -> impl Iterator<Item = (i32, i32)> {
        let c = |v: f32| (v / Self::CELL_M).floor() as i32;
        let (lx, hx, ly, hy) = (c(low.x), c(high.x), c(low.y), c(high.y));
        let big = (hx - lx + 1) * (hy - ly + 1) > 4096;
        (lx..=hx).flat_map(move |x| (ly..=hy).map(move |y| (x, y))).filter(move |_| !big)
    }
    pub fn add(&mut self, a: Vec2, b: Vec2) {
        todo!()
    }
    pub fn add_triangle(&mut self, t: [Vec2; 3]) {
        todo!()
    }
    /// The distance to the nearest segment, at most `most`.
    fn nearest_within(&self, p: Vec2, most: f32) -> f32 {
        todo!()
    }
    /// Whether a triangle lies under `p`.
    fn inside(&self, p: Vec2) -> bool {
        todo!()
    }
}
/// The side (metres) of the cells of `TrackField`.
const TRACK_CELL_M: f32 = 0.5;
/// How far (metres) `TrackField` looks for the middle line of bare ground.
const TRACK_REACH_M: f32 = 4.0;
/// Each cell's distance from the middle line of the bare ground (the
/// tufts' `Fields::track`), on a grid of `TRACK_CELL_M` over the cells
/// that hold tufts and those within `TRACK_REACH_M` of them.
pub struct TrackField(std::collections::HashMap<(i32, i32), f32>);
impl TrackField {
    fn cell(p: Vec2) -> (i32, i32) {
        todo!()
    }
    pub fn at(&self, p: Vec2) -> f32 {
        todo!()
    }
}
/// The distance from the middle line of the bare ground at each of
/// `points`' cells. A cell's edge distance is how far it lies from the
/// nearest edge of a grass or obstacle face or the walkmesh's open edge
/// (`edges`), or 0 when its middle is not on a bare ground triangle
/// (`bare`). The middle line is where that distance peaks.
/// A cell's track value is the highest edge distance within
/// `TRACK_REACH_M`, less its own: on a corridor of bare ground, the
/// distance to its middle line.
#[doc(hidden)]
pub fn track_field(
    points: &[Vec2],
    edges: &SegmentGrid,
    bare: &SegmentGrid,
) -> TrackField {
    todo!()
}
/// Grass covers the ground every metre from `from` to `to` (one gap of a
/// metre allowed), and the ground never rises a metre above the line
/// between them.
fn clear_line(
    floor: &std::collections::HashMap<(i32, i32), f32>,
    from: Vec3,
    to: Vec3,
) -> bool {
    todo!()
}
/// A medium layer tuft for `log_showcase`: its point, kind and light rank.
type ShowTuft = ([f32; 3], u8, f32);
/// A test (`KJK_GRASS_SHOWCASE`): log, for each part of the flora, the
/// place where it shows best and a camera that looks at it, as photo
/// mode's `photo on` takes it (x y z pitch yaw, pitch down above 0, yaw 0
/// along x). `medium` holds the medium layer's tufts (point, kind, light
/// rank); `ground` every tuft's point, where a camera may stand.
/// `medium`'s kinds are the cells of the plants on the flora sheet that
/// Dxun's file lists.
pub fn log_showcase(area: &str, medium: &[([f32; 3], u8, f32)], ground: &[[f32; 3]]) {
    todo!()
}
/// The floor's colour under the flora's pieces (`flora::Kind::floor`): each
/// texture drawn on the floor shrunk to `FLOOR_GRID` cells a side, each
/// the mean of its texels, as a low mip level holds it, so a piece takes
/// the floor's colour about it and not one texel's.
#[derive(Default)]
pub struct FloorColours(std::collections::HashMap<String, Option<Vec<Vec3>>>);
/// The cells a side of `FloorColours`' shrunk textures.
const FLOOR_GRID: usize = 16;
impl FloorColours {
    /// The colour of texture `name` (of `textures`) about `uv`, in stored
    /// values, with alpha 1; alpha 0 when it is not known.
    pub fn at(
        &mut self,
        textures: &std::collections::BTreeMap<String, TextureIr>,
        name: &str,
        uv: [f32; 2],
    ) -> [f32; 4] {
        todo!()
    }
}
/// The light a lightmap holds at `uv` (its first level, the nearest texel),
/// as a brightness.
pub fn light_at(map: &TextureIr, uv: [f32; 2]) -> Option<f32> {
    todo!()
}
fn half_to_f32(h: u16) -> f32 {
    todo!()
}
/// `values` as ranks from 0 to 1 among themselves.
pub fn ranked(values: &[f32]) -> Vec<f32> {
    todo!()
}
