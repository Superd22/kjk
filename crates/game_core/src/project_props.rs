//! The props and panels that a mod places in a KOTOR area (`level_data`),
//! drawn in the area's scene. Play draws the ones in force for the module from
//! `LevelData` (`add_from_level_data`); Studio draws its own props and panels.
//!
//! A Jedi Academy prop's model is an MD3 from Jedi Academy's `base/`
//! archives. Its surfaces become meshes of one node, in Jedi Academy's
//! units turned to metres (`collision::UNIT`) and scaled by the prop's
//! scale. Its textures are read through the surfaces' shaders, as the Jedi
//! Academy viewer reads them (`viewer_ja::textures`).
//!
//! A KOTOR prop's model is one of the area's own game's models
//! (`kotor_model`), drawn at rest: its meshes are moved to where its nodes
//! hold them and become meshes of one node, so it scales and is lit as a
//! Jedi Academy prop is. A panel is a box with one of the game's textures
//! (`panel_mesh`).
use std::collections::{BTreeMap, HashSet};
use asset_odyssey::model::{IDENTITY, MeshIr, ModelIr, NodeIr};
use asset_odyssey::texture::TextureIr;
use level_data::area::{Panel, Prop, Source};
use vfs::resolver::Resolver;
use crate::level_data::{BakeSource, LevelData};
use crate::viewer::{LoadedScene, Placed};
use crate::viewer_ja::Files;
/// Either a prop (`[[prop]]`) or a panel (`[[panel]]`) from `level_data`.
#[derive(Clone, Copy, Debug)]
pub enum SceneProp<'a> {
    Prop(&'a Prop),
    Panel(&'a Panel),
}
impl<'a> SceneProp<'a> {
    pub fn name(&self) -> &'a str {
        todo!()
    }
    pub fn position(&self) -> [f32; 3] {
        todo!()
    }
    pub fn yaw(&self) -> f32 {
        todo!()
    }
    pub fn scale(&self) -> f32 {
        todo!()
    }
}
/// The light a prop gives itself, 0 to 1 of its texture's own colour, where
/// the room's light at it is not known (`room_glow`): an area whose rooms
/// have no lightmaps, or a prop over no room's floor. A KOTOR room is lit
/// by its lightmaps, which a Jedi Academy prop has none of, and the area's
/// ambient light alone leaves a prop nearly black.
const PROP_GLOW: f32 = 0.45;
/// How much stronger a baked lightmap shows than it is stored
/// (`BAKED_GAIN` in `odyssey.wesl`).
const BAKED_GAIN: f32 = 2.0;
/// How far over the floor (metres) a prop's light is read: where the light
/// probes stand (`light_probes`).
const PROBE_RISE: f32 = 1.0;
/// How far (metres) under and over a prop its room's floor is looked for.
const FLOOR_BELOW: f32 = 3.0;
const FLOOR_ABOVE: f32 = 0.5;
/// The room's light at a prop whose resolved floor sample is `floor`, as a glow.
fn room_glow(
    scene: &LoadedScene,
    floor: Option<(usize, bevy::math::Vec3)>,
) -> Option<[f32; 3]> {
    todo!()
}
/// Precomputed 2D room AABBs for fast floor queries across props (finding 61).
struct RoomFloorBounds {
    room: usize,
    min_x: f32,
    max_x: f32,
    min_y: f32,
    max_y: f32,
}
struct FloorIndex {
    rooms: Vec<RoomFloorBounds>,
}
impl FloorIndex {}
/// The side of a triangle's block in a prop's grid lightmap, in texels.
const GRID_BLOCK: usize = 2;
/// A corner whose light from above is less than this share of the middle
/// value of its prop's corners read a pocket the rest of the prop is not in
/// (`lit_by_probes`).
const POCKET_SHARE: f32 = 0.35;
/// Lights the prop `made` under a bake that does not hold it, from the
/// light probes' six sides (`AreaProbes::light_at`, which holds the baked
/// lightmaps' light).
fn lit_by_probes(
    made: &mut Placed,
    base: &[bevy::math::Vec3; 6],
    light_near: &dyn Fn(bevy::math::Vec3) -> Option<[bevy::math::Vec3; 6]>,
    name: &str,
) -> TextureIr {
    todo!()
}
/// The file beside a bake's lightmaps that lists the props it baked
/// (`kjk detail-bake`).
pub const BAKED_PROPS: &str = "props.txt";
/// A [`BakeSource`] and its `BAKED_PROPS` lines indexed into a `HashSet` for
/// O(1) lookup per prop (finding 61).
struct BakedProps {
    source: BakeSource,
    lines: HashSet<String>,
}
/// A prop's model read once: its meshes at scale 1 (metres) and the
/// textures they name.
#[derive(Clone)]
pub struct PropModel {
    pub ir: ModelIr,
    pub textures: BTreeMap<String, TextureIr>,
}
/// Each vertex's normal: the sum of the normals of the faces that use it,
/// each as long as its face is large, made one long. `triangles` wind
/// counter-clockwise seen from outside (`wound`).
fn normals(positions: &[[f32; 3]], triangles: &[[u32; 3]]) -> Vec<[f32; 3]> {
    todo!()
}
/// An MD3 surface's triangles as the scene draws them (flipped from clockwise
/// to counter-clockwise).
fn wound(triangles: &[[u32; 3]]) -> Vec<[u32; 3]> {
    todo!()
}
/// An MD3 as a model of one node, in metres. A surface named as JA's tags
/// are (`tag_…`) or with no triangles is left out.
pub fn model(name: &str, md3: &fmt_ja::md3::Md3) -> ModelIr {
    todo!()
}
/// Where props' models and textures are read from: Jedi Academy's
/// archives for a Jedi Academy prop, and the area's own game for a KOTOR
/// prop and for a panel.
#[derive(Clone, Copy)]
pub struct Sources<'a> {
    pub ja: Option<&'a Files<'a>>,
    pub game: Option<&'a Resolver>,
}
/// A point moved by a node's matrix (`NodeIr::world`).
fn moved(
    matrix: &asset_odyssey::model::Matrix,
    point: [f32; 3],
    translate: bool,
) -> [f32; 3] {
    todo!()
}
/// The game's model `name` as scenery, with its textures: its drawn meshes
/// at rest, each moved to where its node holds it, as meshes of one node.
pub fn kotor_model(resolver: &Resolver, name: &str) -> Result<PropModel, String> {
    todo!()
}
/// A panel's mesh: a box `size` long along X, Y and Z, its underside's
/// middle at the origin, drawn with `texture`.
pub fn panel_mesh(texture: &str, size: [f32; 3], tile: f32, offset: [f32; 2]) -> MeshIr {
    todo!()
}
/// The model at `path` in Jedi Academy's archives, with its textures.
pub fn read(files: &Files, path: &str) -> Result<PropModel, String> {
    todo!()
}
/// `prop` placed: its model scaled, at its position, turned by its yaw. A
/// panel's model is shaped here, to its own size, tile and offset.
pub fn placed(model: &PropModel, prop: SceneProp<'_>) -> Placed {
    todo!()
}
/// Adds the props and panels of `module` from `level_data` to `scene`,
/// reading baked prop lightmaps only through `bake_sources`.
pub fn add_from_level_data(
    scene: &mut LoadedScene,
    resolver: &Resolver,
    level_data: &LevelData,
    module: &str,
    bake_sources: &[BakeSource],
) {
    todo!()
}
