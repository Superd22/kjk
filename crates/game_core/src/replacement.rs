//! Room and model replacement: a mod may give a room or a placeable's (or a
//! door's) model new geometry, as `rooms/<room>.glb` or `models/<model>.glb`
//! (`area_data::AreaData::replacement_file`). `kjk export-room` and `kjk
//! export-model` write the file to start from (`model_glb`).
//!
//! The replacement is drawn only. The room's or the model's own meshes keep
//! their lights, light probes, walkmesh, collision, emitters and clips. A
//! mesh of the file with `kjk_index` replaces that mesh of the model, which
//! keeps its texture and lightmap. A mesh with `kjk_add` is added after the
//! model's own, taking the node and settings of its `template` mesh and its
//! own texture and lightmap. Every original mesh keeps its index. A room or
//! model without a file in the mods is drawn as it is, and a file that does
//! not fit its model is reported and left out.
//!
//! An added mesh may name a lightmap that no mesh of the room's own model
//! names (`new_lightmaps`), such as a ground that had none. The game files
//! hold no picture of it, so only a bake can light it. A room with such a
//! lightmap is drawn replaced only under a bake (`Spawner`), and detail-bake
//! bakes it.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use asset_odyssey::model::{MeshIr, ModelIr};
use bevy::log::{info, warn};
use crate::area_data::AreaData;
/// A built replacement, by the file it was built from and when that file
/// last changed.
type Built = (Option<std::time::SystemTime>, Option<Arc<Vec<MeshIr>>>);
/// The meshes the room or model `ir` is drawn with, when a mod replaces it:
/// its own meshes with the file's in their place, and the file's added
/// meshes after them. `None` draws the model's own. A result is kept until
/// its file changes, so the loader thread can build it first.
pub fn draw_meshes(
    area_data: &AreaData,
    ir: &ModelIr,
    is_room: bool,
) -> Option<Arc<Vec<MeshIr>>> {
    todo!()
}
/// A lightmap that a room's replacement gives its added meshes and that no
/// mesh of the room's own model names, such as the lightmap of a ground
/// that had none and was given lightmap coordinates. The game files hold
/// no picture of it, so only a bake can light it.
#[derive(Clone, Debug, PartialEq)]
pub struct NewLightmap {
    /// Lower case.
    pub name: String,
    /// The self-illumination of the room's own mesh that the added mesh
    /// takes the place of (same node and texture), which is the light that
    /// mesh showed. Black when there is none.
    pub shown: [f32; 3],
}
/// The new lightmaps of the meshes `drawn` that replace room `ir`'s.
pub fn new_lightmaps(ir: &ModelIr, drawn: &[MeshIr]) -> Vec<NewLightmap> {
    todo!()
}
/// The new lightmaps of room `ir`'s replacement, empty when it has none.
pub fn room_new_lightmaps(area_data: &AreaData, ir: &ModelIr) -> Vec<NewLightmap> {
    todo!()
}
/// The meshes of the file `bytes` fitted to the model `ir`.
fn build_draw_override(
    ir: &ModelIr,
    bytes: &[u8],
    is_room: bool,
) -> Result<Vec<MeshIr>, String> {
    todo!()
}
