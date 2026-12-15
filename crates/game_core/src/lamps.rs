//! Lamps placed by hand (`level_data::area::Lamp`): models of the game drawn
//! where an area had no lamp, so the lighting of a level can be reworked with
//! new fittings and not only with invisible lights.
//!
//! A lamp is a whole model (a placeable's lamp) or one mesh of a model (a
//! light mesh, such as a ceiling panel of a room). Every scene of a module
//! draws its area's lamps (`place`, from `viewer::module_scene`). The fitted
//! lights then light a lamp's glowing meshes as they light a fitting of the
//! area's own (`fitted_lights`), by the kind its texture names.
//!
//! Under Classic lighting, both built-in lamps and mod lamps stay off
//! (decision D23). Under Enhanced lighting, a mod's `[[lamp]]` entries add to
//! the built-in lamps of `data/lights/fittings.toml`, unless the mod sets
//! `own_lights = true`, which turns off the built-in lamps first.
//!
//! A light mesh drops the lightmap of the room it was taken from, which was
//! baked for another place. It is lit at runtime as a placeable is. A light
//! mesh that does not glow in its model's files (a room's lamp that its
//! lightmap alone made bright) is set to glow fully, so it looks lit. No
//! lamp casts a shadow, so its own mesh never darkens its light. A lamp is
//! not solid.
use std::collections::BTreeMap;
use asset_odyssey::model::{IDENTITY, MeshIr, ModelIr, NodeIr};
use bevy::math::Vec3;
use level_data::area::{Fixture, Lamp};
use vfs::Game;
use vfs::resolver::Resolver;
use crate::level_data::LevelData;
use crate::scene::to_mat4;
use crate::viewer::Placed;
/// Built-in `[[lamp]]` tables read once from `data/lights/fittings.toml`,
/// keyed by `(game_lower, module_lower)`.
#[derive(Debug, Clone, Default)]
pub(crate) struct BuiltInLamps(BTreeMap<(String, String), Vec<Lamp>>);
impl BuiltInLamps {
    pub(crate) fn read(text: &str) -> Self {
        todo!()
    }
    pub(crate) fn of_area(&self, game: &str, module: &str) -> &[Lamp] {
        todo!()
    }
}
/// The lamps of `game`'s module `module` under decision D23:
/// - Under Classic lighting (`classic == true`), both built-in and mod lamps
///   stay off.
/// - Under Enhanced lighting, a mod's `[[lamp]]` entries add to the built-in
///   lamps of `fittings.toml`, unless `own_lights = true`, which turns off the
///   built-in lamps first.
pub fn of_area(
    game: Game,
    module: &str,
    level_data: &LevelData,
    classic: bool,
) -> Vec<Lamp> {
    todo!()
}
/// How a lamp's mesh is drawn: without the lightmap of the place it came
/// from, and casting no shadow. A light mesh (`glow`) that does not glow
/// in its files glows fully.
fn lamp_look(mesh: &mut MeshIr, glow: bool) {
    todo!()
}
/// `lamp`'s model as it is drawn: the whole model, or its one mesh with
/// the mesh's middle at the model's origin.
pub fn model(resolver: &Resolver, lamp: &Lamp) -> Result<ModelIr, String> {
    todo!()
}
/// The mesh of `ir`'s node `node` alone, as a model of one node: its
/// vertices in the model's space, then moved so the middle of its bounds is
/// at the origin.
pub fn light_mesh(ir: ModelIr, node: &str) -> Result<ModelIr, String> {
    todo!()
}
/// A lamp's pitch and roll as the turn its model takes under its yaw
/// (`Placed::attach`, which `scene::placement` applies after the facing):
/// its roll about X first, then its pitch about Y. `None` for a lamp that
/// is neither tipped nor rolled.
pub fn tilt(lamp: &Lamp) -> Option<asset_odyssey::model::Matrix> {
    todo!()
}
fn label(lamp: &Lamp) -> String {
    todo!()
}
/// Adds `game`'s module `module`'s lamps to `models` (a module's scene
/// before its textures are read). Returns each lamp's model index (`None`
/// for one whose model does not read) and whether its glowing texture is a
/// placeable's kind, in the order the area lists them
/// (`LoadedScene::lamps`).
pub fn place(
    resolver: &Resolver,
    game: Game,
    module: &str,
    level_data: &LevelData,
    classic: bool,
    models: &mut Vec<Placed>,
) -> Vec<(Option<usize>, bool)> {
    todo!()
}
