//! Baked light for a room's meshes without a lightmap, in an area drawn
//! with its bake (`LoadedScene::baked`, the options' Enhanced Lightmaps).
//!
//! Such a mesh (`material::Lighting::room_flat`) is static, so the shader
//! gives it no ambient light, and the trial takes the game's lamps that lit
//! it away. Only its own self-illumination was left. The Refugee Landing
//! Pad (301nara) fills the hole in its floor under the Ebon Hawk with one,
//! a grate panel of `nar_tr03` with a self-illumination of 0.3, and it
//! showed as a black rectangle in the lit floor (10 December 2026).
//!
//! A vertex of such a mesh that lies in the plane of a lightmapped surface
//! of the same room takes that surface's baked light, read at the nearest
//! point of it. The panel then shows the light of the floor around it. The
//! mesh takes the light as its vertex colour, as a placeable that the bake
//! lit does (`placeable_light`), and the shader reads it in place of the
//! probes (`odyssey.wesl`'s `VERTEX_LIGHT`). A mesh that is not in the plane
//! of any lightmapped surface, a lamp hung in the air, keeps its light as
//! it was. An area whose bake asks for its unlit rooms to be dark
//! (`AreaLight::dark_unlit`, Nar Shaddaa's tunnels) is left out.
//!
//! A mesh with a look of its own keeps it (`takes_light`): one that glows
//! in a colour or brightly, a lamp the fitted lights switch on, and one
//! whose vertex colours fade it. A mesh that takes the light loses its dim
//! grey glow, which would only add to the floor's light.
use std::collections::BTreeMap;
use asset_odyssey::model::{Matrix, MeshIr, ModelIr};
use asset_odyssey::texture::{Encoding, TextureIr};
use bevy::math::Vec3;
use crate::stored_fill::StoredTexels;
/// A vertex is in a surface's plane when it is at most this far off it
/// (metres).
const PLANE_GAP: f32 = 0.15;
/// A surface is the vertex's own way when their normals' cosine is at
/// least this.
const SAME_WAY: f32 = 0.8;
/// The farthest point of a surface a vertex reads its light from (metres).
const REACH: f32 = 20.0;
/// The share of a mesh's vertices that must find a surface for the mesh to
/// take the light. The rest take the mean of the others.
const FOUND_SHARE: f32 = 0.75;
/// The shader shows a lightmap stored as 8 bits at twice its level, and a
/// `.klm` one at its level (`odyssey.wesl`'s `BAKED_GAIN`). A vertex's
/// light is stored as the 8-bit lightmaps are.
const BAKED_GAIN: f32 = 2.0;
/// One lightmapped triangle in the model's space.
struct Lit<'a> {
    corners: [Vec3; 3],
    uv2: [[f32; 2]; 3],
    normal: Vec3,
    map: &'a (StoredTexels, f32),
}
/// Whether mesh `part` of room `ir` is drawn as `Lighting::room_flat`.
pub fn is_room_flat(ir: &ModelIr, part: &MeshIr) -> bool {
    todo!()
}
/// The brightest self-illumination a mesh may have and still take the
/// bake's light. `nar_tr03`'s 0.3 is a dim fill. A brighter glow is a lamp
/// or a screen, which shows its own light.
const DIM_GLOW: f32 = 0.5;
/// The most a grey self-illumination's channels differ. A glow in a colour
/// (Peragus' pink kolto tank plates) is the mesh's own look.
const GREY_SPREAD: f32 = 0.02;
/// Whether a room's mesh that `light` found the bake's light for shows it.
/// A mesh keeps its own look when it glows in a colour or brightly
/// (`glow`), when it is a lamp that the fitted lights switch on
/// (`switched`), or when its vertex colours fade it (`vertex_alpha`, a
/// `BlendVertex` or `Lighten` surface), since the light would replace them.
pub fn takes_light(glow: [f32; 3], switched: bool, vertex_alpha: bool) -> bool {
    todo!()
}
/// The light of each vertex of each mesh of `draw` that is drawn as
/// `room_flat` and lies in the plane of a lightmapped mesh of `draw`, by
/// the mesh's number. `irs` holds the lightmaps the room is drawn with,
/// the bake's.
pub fn light(
    ir: &ModelIr,
    draw: &[MeshIr],
    irs: &BTreeMap<String, TextureIr>,
) -> Vec<Option<Vec<[f32; 3]>>> {
    todo!()
}
/// The baked light at the nearest point of the triangles of `lit` whose
/// plane holds `at` and that face the way of `normal`.
fn read(lit: &[&Lit], at: Vec3, normal: Option<Vec3>) -> Option<[f32; 3]> {
    todo!()
}
/// Applies a row-major matrix to a point.
fn transform_point(m: &Matrix, p: [f32; 3]) -> [f32; 3] {
    todo!()
}
/// Applies a row-major matrix's rotation to a direction, renormalised.
fn transform_dir(m: &Matrix, d: [f32; 3]) -> [f32; 3] {
    todo!()
}
/// The point of triangle `t` nearest `p`, and its barycentric weights
/// (Ericson, Real-Time Collision Detection, 5.1.5).
fn closest(t: [Vec3; 3], p: Vec3) -> (Vec3, [f32; 3]) {
    todo!()
}
