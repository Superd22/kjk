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
}
/// `lamp`'s model as it is drawn: the whole model, or its one mesh with
/// the mesh's middle at the model's origin.
pub fn model(resolver: &Resolver, lamp: &Lamp) -> Result<ModelIr, String> {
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
