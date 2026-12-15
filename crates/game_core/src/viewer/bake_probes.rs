//! Checks of how the viewer takes a lighting bake, on verdicts and
//! lightmaps made here (no install). The viewer picks one set of an area's
//! bakes by their verdicts. It adds the stored fill to a baked lightmap in
//! linear light, and it raises a texel darker than its floor to the floor.
//! A set with exact lines is taken lightmap by lightmap and placeable by
//! placeable.
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;
use asset_odyssey::texture::TextureIr;
use bevy::math::Vec3;
use super::{
    BakeFolder, FolderUse, LitPlaceables, Picture, Used, add_stored_fill, chosen_bake,
    detail_baked, judge, light_numbers, lightmap_source,
};
use crate::bake_fingerprint::{
    Current, Facing, Fingerprint, Fit, Placed, Verdict, fit, stamp as stamp_of,
};
use crate::probe_kit::{Checks, check};
/// The checks, for `lighting_bake_in_the_viewer` in the approved tests.
pub fn probes() -> Checks {
    todo!()
}
/// The checks of sets with exact lines, for
/// `lighting_bake_by_lightmap_in_the_viewer` in the approved tests.
pub fn fit_probes() -> Checks {
    todo!()
}
/// No set is chosen when every set is refused. A set the game may take
/// whole wins over one whose placeables differ, and of two alike the later
/// one wins.
fn a_whole_bake_wins_over_lightmaps_only_and_the_later_wins() -> Result<String, String> {
    todo!()
}
/// A lightmap of one texel of grey `level` (0 to 255).
fn one_texel(level: u8) -> TextureIr {
    todo!()
}
/// The baked level `baked` (0 to 255) after `add_stored_fill` with the
/// stored grey `stored`. Fails when the texel's red and green differ, or
/// when the sun's share in its alpha is not kept.
fn filled(baked: u8, stored: u8, fill: f32, floor: bool) -> Result<u8, String> {
    todo!()
}
/// The byte the bake writes for linear light `light` (`level_of`, at
/// half its level).
fn byte_of(light: f32) -> u8 {
    todo!()
}
/// The linear light of a stored grey (0 to 255), as `add_stored_fill`
/// reads it.
fn stored_light(stored: u8) -> f32 {
    todo!()
}
/// The linear light of a baked byte.
fn baked_light(baked: u8) -> f32 {
    todo!()
}
/// No fill, or a black stored texel, leaves the lamps' light. A room with
/// no lamp light takes the stored light times the fill. The two add in
/// linear light.
fn the_stored_fill_adds_to_the_lamps_light() -> Result<String, String> {
    todo!()
}
/// A texel brighter than its floor keeps its own light. A darker one is
/// raised to the floor, and nothing is added.
fn the_floor_is_the_least_a_texel_shows() -> Result<String, String> {
    todo!()
}
/// A set of one area, in a folder that is never read, with a PNG of each
/// lightmap of `pngs`, the lightmaps of `stored` in `stored.txt`, and a fill
/// for every lightmap of both.
fn folder_of(pngs: &[&str], stored: &[&str]) -> BakeFolder {
    todo!()
}
/// The fit of a set whose PNGs `matching` match and `differing` do not,
/// with the backdrops `backdrops`.
fn fit_of(matching: &[&str], differing: &[&str], backdrops: &[&str]) -> Fit {
    todo!()
}
/// The lightmaps of the area's room meshes in the cases below.
const ROOM_LIGHTMAPS: [&str; 6] = ["lm0", "lm1", "added", "sky", "stored", "renamed"];
/// In a set with exact lines, a lightmap whose PNG matches shows its PNG. A
/// room lightmap whose PNG does not match, one that a mod adds, and one
/// that a mod renames are drawn from the stored lightmap at half its light,
/// which the shader doubles back to the stored light. They take no fill,
/// although `fill.txt` lists one of them. A backdrop the bake left alone is
/// kept as it is, and a `stored.txt` backdrop is drawn as before. A PNG that
/// no room mesh draws shows as it did, and a set without exact lines leaves
/// a lightmap it does not know alone.
fn a_room_lightmap_without_a_fitting_png_shows_its_stored_light() -> Result<
    String,
    String,
> {
    todo!()
}
/// A lit placeable `instance` of model `model` at `x` along X, at the
/// bearing `bearing`.
fn placed(instance: usize, model: &str, x: f32, bearing: f32) -> Placed {
    todo!()
}
/// The player's files of area 101per: the lightmaps `lightmaps` with their
/// digests, and the lit placeables `placed` of models `crate01` and
/// `table01`.
fn files(lightmaps: &[(&str, &str)], placed: Vec<Placed>) -> Current {
    todo!()
}
/// A set baked over lightmaps `lm0` and `lm1` and no placeables is taken in
/// full over the same files, and in part when one lightmap differs. It is
/// refused when no lightmap matches, so the area is drawn with the game's
/// own lighting.
fn an_area_where_no_lightmap_matches_is_not_baked() -> Result<String, String> {
    todo!()
}
/// The scene's lit placeables, by object, of the models `models`.
fn lit_of(models: &[&str]) -> LitPlaceables {
    todo!()
}
/// A crate that a mod adds first shifts the instance numbers of the others.
/// They keep their baked light under their old numbers, and the added crate
/// keeps its usual light. A table turned in place loses its baked light. A
/// set without exact lines reads each placeable under its own number.
fn a_placeable_keeps_its_light_by_its_place() -> Result<String, String> {
    todo!()
}
