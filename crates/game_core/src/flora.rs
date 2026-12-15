//! The flora system: the plants of an open area, in layers, as the area's
//! flora file lists them (the section "The flora system" of
//! `docs/research/2026-12-12-youtube-grass-technique.md`).
//!
//! Each area may have one file, `flora/<area>.toml` in a mod folder of the
//! profile, which the area's remaster data reads (`area_data`). It names
//! the sheet of plant pictures, the kinds of plant cut from it, and the
//! layers: per layer its plants, their size, its density per Grass Density
//! setting, where it grows (the walkmesh's grass faces, or the room meshes
//! beside the walkmesh), and the rules that choose each tuft's plant
//! (`flora_rules`). A file may instead say `same_as = "<other>"` and use
//! another area's file. The engine knows no area by name.
//!
//! An area without a file draws KOTOR's own grass. The flora is drawn only
//! on the Ultra path (`grass::GrassContact`), so Classic lighting always
//! draws KOTOR's own grass. `KJK_FLORA_VARIANT=<name>` reads
//! `<area>.<name>.toml` first, for a test.
use std::path::{Path, PathBuf};
use bevy::math::Vec2;
use serde::Deserialize;
use crate::flora_rules::{Expr, MEASURES, Names};
/// The most kinds of plant a file may list (`grass.wesl`'s `KINDS`).
pub const MOST_KINDS: usize = 32;
/// A plant whose top is above this height (metres) is "above the hip":
/// a layer's `clear_m` keeps such plants off paths, doors and triggers.
pub const HIP_M: f32 = 1.0;
/// How far a tuft's height may grow by its own variation (`grass.wesl`'s
/// `TUFT_TALLER`).
const TALLER: f32 = 1.22;
/// A tuft's chosen plant: none.
pub const NONE: u8 = 255;
/// How high a layer's plants stand. It sets the colour of the layer in the
/// map pictures (`grass.wesl`'s flat colours) and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Height {
    Feet,
    Hips,
    Head,
    Above,
}
/// Where a layer grows.
#[derive(Clone, Debug, PartialEq)]
pub enum Ground {
    /// On the walkmesh's grass faces, as KOTOR's grass.
    Walkmesh,
    /// On the walkable faces of the walkmesh whose surface is one of
    /// `surfaces` (lowercase labels of surfacemat.2da, such as `dirt` and
    /// `grass`), and never on water. KOTOR's paths are such faces with no
    /// grass, so a layer that grows here can cover them (with the measure
    /// `track` to keep a worn track bare).
    Walk { surfaces: Vec<String> },
    /// On the faces of the rooms' drawn meshes whose texture starts with one
    /// of `textures`, no steeper than `min_up` (the faces' normal's height),
    /// and not over the walkmesh.
    Beside { textures: Vec<String>, min_up: f32 },
}
/// How a layer chooses a tuft's plant.
#[derive(Clone, Debug)]
pub enum Pick {
    /// The first plant whose `when` passes a number from 0 to 1 that stays
    /// with the tuft. A tuft no plant takes grows nothing.
    First,
    /// The tuft grows something with the chance `cover` gives (which may
    /// read `strongest`, the strongest plant's weight). Then the plants'
    /// weights to the `power` share the tuft out, so where two groups meet
    /// the stronger takes most of the tufts.
    Strongest { cover: Expr, power: i32 },
}
/// A kind of plant: a cell of the sheet.
#[derive(Clone, Debug)]
pub struct Kind {
    pub name: String,
    /// The sheet's cell, counted from the bottom left, row by row.
    pub cell: u32,
    /// The plant's height against the cell's (`cell_m`).
    pub scale: f32,
    /// It keeps its own colour; the area's colour sets only its brightness.
    pub pastel: bool,
    /// A card lies on the ground under it, showing the carpet seen from
    /// above (`carpet_cell`).
    pub carpet: bool,
    /// The cell its ground card shows, when not the file's `carpet_cell`.
    pub carpet_cell: Option<u32>,
    /// The cell of the plant seen from above. A card showing it lies
    /// across the plant at half its height, and fades in as the camera
    /// looks down on it.
    pub top_cell: Option<u32>,
    /// What the plant is drawn as.
    pub shape: KindShape,
    /// How much of the floor's colour under the plant it takes at its base,
    /// from 0 to 1. A piece that lies on the ground takes it all over.
    pub floor: f32,
    /// Its colour in the map pictures.
    pub map: [f32; 3],
    /// How it is shaded, so it reads as one solid plant (`Shading`).
    pub shading: Shading,
    /// How its fronds and leaves move in the wind (`Sway`).
    pub sway: Sway,
}
/// How the fronds and leaves of a kind drawn as a real mesh move in the
/// wind. Each frond or leaf is found on the mesh when the kind is built: a
/// connected part of the mesh is one frond, and a part that floats, such as
/// a leaf blade apart from its stem, joins the part nearest to it and turns
/// with it as one stiff blade. Each frond turns about its own root by small
/// angles that grow toward its tip, so the plant's crown stays still. It
/// sways from side to side with its own timing and amount, dips a little in
/// the gusts, and its tip follows its base a moment later. The whole plant
/// tilts a little downwind in the gusts. Its leaflets flutter slightly
/// while a gust blows. Cards and blades keep their old motion and do not
/// read these values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sway {
    /// How far the whole plant tilts downwind in a full gust, in radians.
    pub lean: f32,
    /// How far a frond turns from side to side at its tip, in radians.
    pub bend: f32,
    /// How far a frond dips at its tip in a full gust, in radians.
    pub droop: f32,
    /// How many times a second a frond sways from side to side.
    pub speed: f32,
    /// How much one frond differs from the next in its amount and speed:
    /// 0 all alike, 1 up to half more or less.
    pub spread: f32,
    /// How far a leaflet's edge flutters in a full gust, as a share of the
    /// plant's height.
    pub flutter: f32,
    /// How many times a second a leaflet flutters.
    pub flutter_speed: f32,
}
impl Default for Sway {
    fn default() -> Sway {
        todo!()
    }
}
/// A kind's `sway` as the file writes it: each value it leaves out comes
/// from the file's own `sway`, then from `Sway::default`.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct SwayToml {
    lean: Option<f32>,
    bend: Option<f32>,
    droop: Option<f32>,
    speed: Option<f32>,
    spread: Option<f32>,
    flutter: Option<f32>,
    flutter_speed: Option<f32>,
}
impl SwayToml {
    /// These values over `under`.
    fn over(self, under: Sway) -> Sway {
        todo!()
    }
}
/// How a kind of plant is shaded. Each value is the strength of one trick
/// that gives a plant depth. What each trick needs from the plant (its
/// centre, height and reach) is measured on its shape when the kind is
/// built, so the same values work on meshes, blades and cards.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Shading {
    /// How dark the inside and the base of the plant are, as if the plant
    /// shaded itself, from 0 (no darkening) to 1 (black). A point keeps
    /// more light the higher it stands and the further out from the
    /// plant's middle it reaches.
    pub occlusion: f32,
    /// How much each point's normal bends outward from the plant's middle,
    /// from 0 (its own facing) to 1 (the facing of a ball the size of the
    /// plant). The whole plant then shades as one rounded mass, with a lit
    /// side and a side in shadow.
    pub round: f32,
    /// How much light passes through a leaf whose seen side faces away
    /// from the light, as through a thin leaf: 0 none, 1 as much as the
    /// light on its lit side.
    pub through: f32,
    /// How much lighter the plant's tips are, and darker its side near the
    /// stem, against its middle: 0.2 makes the tips 20% lighter and the
    /// stem side 20% darker.
    pub tips: f32,
    /// How much one plant's colour differs from the next one's: 1 is the
    /// grass's own spread of brightness, hue and dry tufts, 0 none.
    pub vary: f32,
    /// How much each leaf bulges in its middle and rolls down at its edges,
    /// from 0 (flat) to 1. The leaf's outline is the picture's alpha edge:
    /// how far each texel is from it is measured when the kind is built.
    pub relief: f32,
    /// How bright the soft highlight a leaf catches along its length is,
    /// from 0 (none) to 1. It follows the leaf's relief, and it shows under
    /// the sky's light as under a sun.
    pub sheen: f32,
    /// How much paler and greyer the back of a leaf is than its front, from
    /// 0 (the same) to 1 (grey). Only meshes have a back.
    pub back: f32,
    /// The back's brightness against the front's (1 the same), and its
    /// tint, multiplied in.
    pub back_bright: f32,
    pub back_tint: [f32; 3],
    /// How far (metres) a point of the plant looks toward the light for
    /// another plant, a rock or the ground in front of it in the picture,
    /// whose shadow it then takes: 1.5 for grass, longer for big leaves
    /// that shade each other from further away.
    pub shadow_reach: f32,
    /// How dark that shadow is at most, from 0 (none) to 1 (black).
    pub shadow: f32,
}
impl Default for Shading {
    fn default() -> Shading {
        todo!()
    }
}
/// A kind's `shading` as the file writes it: each value it leaves out comes
/// from the file's own `shading`, then from `Shading::default`.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ShadingToml {
    occlusion: Option<f32>,
    round: Option<f32>,
    through: Option<f32>,
    tips: Option<f32>,
    vary: Option<f32>,
    relief: Option<f32>,
    sheen: Option<f32>,
    back: Option<f32>,
    back_bright: Option<f32>,
    back_tint: Option<[f32; 3]>,
    shadow_reach: Option<f32>,
    shadow: Option<f32>,
}
impl ShadingToml {
    /// These values over `under`.
    fn over(self, under: Shading) -> Shading {
        todo!()
    }
}
/// What a kind of plant is drawn as.
#[derive(Clone, Debug, PartialEq)]
pub enum KindShape {
    /// Three curved cards cut from its cell of the sheet.
    Cards,
    /// A real mesh: each object of an OBJ file (Z up, metres, standing on
    /// its origin) is one variant, with its picture. `height_m` is the
    /// tallest variant's height. With `lie`, the piece lies on the ground
    /// and follows its slope, as a leaf, a twig or a pebble does.
    Mesh { obj: PathBuf, picture: PathBuf, height_m: f32, lie: bool, maps: LeafMaps },
    /// Blades made here, with no picture, coloured as its cell of the sheet
    /// is: `count` blades to a plant, each `width` of the plant's height
    /// wide at its root.
    Blades { count: u32, width: f32 },
}
/// The maps of a mesh's leaves that its file names, each a picture laid
/// out as the mesh's colour picture is. A map left out leaves its part of
/// the look as it is without maps.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LeafMaps {
    /// A tangent-space normal map (OpenGL's way: green points up the
    /// picture). It bends the leaf's normal on top of its relief.
    pub normal: Option<PathBuf>,
    /// How rough the leaf is, from black (glossy) to white (matte). A
    /// glossier leaf catches more sheen.
    pub roughness: Option<PathBuf>,
    /// How much light the leaf lets through, from black (none) to white
    /// (all of its kind's `through`).
    pub translucency: Option<PathBuf>,
}
impl LeafMaps {
    /// Whether it names any map.
    pub fn any(&self) -> bool {
        todo!()
    }
}
impl KindShape {
    /// Whether it is drawn from the sheet's cells (`Cards`).
    pub fn is_cards(&self) -> bool {
        todo!()
    }
}
/// A layer of plants.
#[derive(Clone, Debug)]
pub struct Layer {
    pub name: String,
    pub height: Height,
    /// Tufts per KOTOR tuft at the current Grass Density setting.
    pub count: f32,
    /// The tufts' size against KOTOR's.
    pub size: f32,
    /// The placement's seed: each layer has its own, so its tufts stand
    /// apart from the other layers'.
    pub seed: u32,
    pub ground: Ground,
    /// The values the rules define, in order, each into its slot.
    vars: Vec<(usize, Expr)>,
    /// How many slots the rules read.
    slots: usize,
    strongest: usize,
    pub pick: Pick,
    /// Each plant of the layer (an index of `Flora::kinds`) and its rule.
    grow: Vec<(u8, Expr)>,
    /// Whole to `fade_m.0` metres from the camera, gone at `fade_m.1`.
    pub fade_m: (f32, f32),
    /// Past this distance (metres) each plant is drawn as one flat card
    /// turned to the camera.
    pub flat_from_m: Option<f32>,
    /// It casts shadows in the sun's shadow map (`flora_shadow`).
    pub shadows: bool,
    /// It fades out with a dither where it stands between the camera and
    /// the main character.
    pub camera_fade: bool,
    /// Its plants are as wide as their cells against their height, at every
    /// size. Off, their cards are one of KOTOR's quads wide at any height,
    /// as the first layers were drawn.
    pub widen: bool,
    /// Plants of this layer whose top is above the hip (`HIP_M`) keep this
    /// many metres from paths, doors and trigger zones.
    pub clear_m: f32,
}
/// An area's flora, read from its file.
#[derive(Clone, Debug)]
pub struct Flora {
    /// The file it was read from.
    pub file: PathBuf,
    pub sheet: PathBuf,
    pub columns: u32,
    pub cell_m: f32,
    pub carpet_cell: u32,
    /// How much of the way each plant's colour turns toward the mean colour
    /// of the area's own grass texture (1 all the way).
    pub toward_area: f32,
    /// How much brighter than the area's colour the pastel kinds are.
    pub pastel_lift: f32,
    pub kinds: Vec<Kind>,
    pub layers: Vec<Layer>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileToml {
    same_as: Option<String>,
    sheet: Option<String>,
    columns: Option<u32>,
    cell_m: Option<f32>,
    carpet_cell: Option<u32>,
    toward_area: Option<f32>,
    pastel_lift: Option<f32>,
    #[serde(default)]
    shading: ShadingToml,
    #[serde(default)]
    sway: SwayToml,
    #[serde(default)]
    vars: Vec<String>,
    #[serde(default)]
    kinds: Vec<KindToml>,
    #[serde(default)]
    layers: Vec<LayerToml>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KindToml {
    name: String,
    cell: u32,
    #[serde(default = "one")]
    scale: f32,
    #[serde(default)]
    pastel: bool,
    #[serde(default)]
    carpet: bool,
    carpet_cell: Option<u32>,
    top_cell: Option<u32>,
    /// An OBJ file under the remaster's root, and its picture.
    mesh: Option<String>,
    picture: Option<String>,
    /// A mesh's leaf maps (`LeafMaps`), under the remaster's root.
    normal_map: Option<String>,
    roughness_map: Option<String>,
    translucency_map: Option<String>,
    #[serde(default)]
    lie: bool,
    blades: Option<BladesToml>,
    #[serde(default)]
    floor: f32,
    #[serde(default = "white")]
    map: [f32; 3],
    #[serde(default)]
    shading: ShadingToml,
    #[serde(default)]
    sway: SwayToml,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BladesToml {
    count: u32,
    #[serde(default = "blade_width")]
    width: f32,
}
fn blade_width() -> f32 {
    todo!()
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DensityToml {
    normal: f32,
    dense: Option<f32>,
    very_dense: Option<f32>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GrowToml {
    kind: String,
    when: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LayerToml {
    name: String,
    height: Height,
    density: DensityToml,
    #[serde(default = "one")]
    size: f32,
    #[serde(default)]
    seed: u32,
    #[serde(default)]
    beside: Option<Vec<String>>,
    #[serde(default)]
    walk: Option<Vec<String>>,
    #[serde(default = "steepest_beside")]
    beside_min_up: f32,
    #[serde(default)]
    vars: Vec<String>,
    pick: String,
    cover: Option<String>,
    #[serde(default = "four")]
    power: i32,
    grow: Vec<GrowToml>,
    #[serde(default = "kotor_fade")]
    fade_m: [f32; 2],
    flat_from_m: Option<f32>,
    #[serde(default)]
    shadows: bool,
    #[serde(default)]
    camera_fade: bool,
    #[serde(default = "yes")]
    widen: bool,
    #[serde(default)]
    clear_m: f32,
}
fn yes() -> bool {
    todo!()
}
fn one() -> f32 {
    todo!()
}
fn four() -> i32 {
    todo!()
}
fn white() -> [f32; 3] {
    todo!()
}
fn steepest_beside() -> f32 {
    todo!()
}
/// KOTOR's grass fades from 15 m to 30 m (`grass::NEAR_M`, `FAR_M`).
fn kotor_fade() -> [f32; 2] {
    todo!()
}
/// The file of area `area` under `root`, following `same_as`, with
/// `variant` (`KJK_FLORA_VARIANT`) tried first.
pub(crate) fn file_of(
    root: &Path,
    area: &str,
    variant: Option<&str>,
) -> Option<PathBuf> {
    todo!()
}
impl Flora {
    /// Reads `file` (under the remaster's `root`).
    pub fn read(root: &Path, file: &Path, density: f32) -> Result<Flora, String> {
        todo!()
    }
    fn from_toml(
        root: &Path,
        file: PathBuf,
        t: FileToml,
        density: f32,
    ) -> Result<Flora, String> {
        todo!()
    }
    /// The flora of the file text `text`, as if read from `file` under
    /// `root`, without following `same_as`.
    #[doc(hidden)]
    pub fn parse(
        root: &Path,
        file: PathBuf,
        text: &str,
        density: f32,
    ) -> Result<Flora, String> {
        todo!()
    }
    /// Whether any layer grows beside the walkmesh.
    pub fn grows_beside(&self) -> bool {
        todo!()
    }
    /// The tallest a plant of `kind` can stand, in metres, on a tuft of
    /// size `size` (KOTOR's 0.8 to 1.2 times its layer's `size`).
    pub fn top_m(&self, kind: u8, size: f32) -> f32 {
        todo!()
    }
}
impl Kind {
    /// The plant's height at size 1, in metres: its cell's, or its mesh's,
    /// times its scale.
    pub fn height_m(&self, cell_m: f32) -> f32 {
        todo!()
    }
}
/// The height of the tallest object of an OBJ file (Z up), in its units.
fn obj_height(path: &Path) -> Result<f32, String> {
    todo!()
}
/// An area's flora as a scene holds it: shared, and equal to another when
/// it is the same.
#[derive(Clone, Debug)]
pub struct Shared(pub std::sync::Arc<Flora>);
impl Shared {
    pub fn new(flora: Flora) -> Shared {
        todo!()
    }
}
impl PartialEq for Shared {
    fn eq(&self, other: &Shared) -> bool {
        todo!()
    }
}
impl std::ops::Deref for Shared {
    type Target = Flora;
    fn deref(&self) -> &Flora {
        todo!()
    }
}
/// `name = expression`, defined into `names`.
fn definition(line: &str, names: &mut Names) -> Result<(usize, Expr), String> {
    todo!()
}
/// What a tuft's plant is chosen from: its measures, in `MEASURES`'s order,
/// and where it stands (game space, metres).
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub measures: [f32; MEASURES.len()],
    pub at: [f32; 3],
    /// No plant grows here: under drawn water, or a beside layer's tuft over
    /// the walkmesh.
    pub barred: bool,
}
/// A number from 0 to 1 that stays with the point `p`.
pub fn point_dice(p: [f32; 3], salt: u32) -> f32 {
    todo!()
}
impl Layer {
    /// The plants the layer grows (indices of `Flora::kinds`), each once,
    /// in the file's order.
    pub fn plants(&self) -> Vec<u8> {
        todo!()
    }
    /// The plant (an index of `Flora::kinds`) a tuft of this layer grows at
    /// `place`, or `NONE`.
    pub fn choose(&self, place: &Place) -> u8 {
        todo!()
    }
}
