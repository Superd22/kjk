//! The shaped rock walls of an area, baked once into a mod folder
//! (`surface/shapes/<area>.bin`) and drawn from there.
//!
//! The shaping (`wall_shape`) cuts every rock wall into small pieces and
//! pushes them into the rock. It is too slow to run while an area loads, so
//! `kjk bake-walls` runs it once and writes the result next to the rock's
//! material file. The game and kjk Studio read the file when the area loads
//! and do no shaping.
//!
//! The file says what it was made from. Its area key is a BLAKE3 hash of
//! the shape's numbers, the rock's and the floor's textures, and every room
//! mesh in the game's space. Each shaped mesh carries a key of its own
//! input, so the meshes of a mod's room replacement are covered too. A bake
//! whose keys do not match what the area loads now is stale. A stale or
//! missing bake is never drawn: the walls are drawn unshaped, and one loud
//! line in the log (and in kjk Studio's agent link) says why and how to
//! bake them again.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
use asset_odyssey::model::MeshIr;
use bevy::math::Mat4;
use crate::surface_walls::Rock;
use crate::viewer::{AreaRooms, Placed, RoomView};
use crate::wall_shape::{AreaShape, RoomMesh, Shape};
/// The version of the shaping's output. Raise it with any change to
/// `wall_shape` that moves a corner, so every older bake turns stale.
pub const FORMAT: &str = "kjk wall shape 1";
const MAGIC: &[u8; 8] = b"KJKWALL1";
/// A BLAKE3 hash.
pub type Key = [u8; 32];
/// The bake of `area` in the mod folder `root`.
pub fn file_in(root: &Path, area: &str) -> PathBuf {
    todo!()
}
/// The shape the rock asks for, or none when it asks for no shaping.
pub fn shape_of(rock: &Rock) -> Option<Shape> {
    todo!()
}
/// What an area's bake was made from, each part hashed apart, so a stale
/// bake can say which part changed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct AreaKey {
    pub numbers: Key,
    pub textures: Key,
    pub rooms: Key,
}
impl AreaKey {
    /// The key of shaping with `shape` the walls of `textures` among
    /// `rooms`, whose foot blends into the floor of `floor`.
    pub fn of<'a>(
        shape: Shape,
        textures: &[String],
        floor: &[String],
        rooms: impl Iterator<Item = RoomMesh<'a>>,
    ) -> AreaKey {
        todo!()
    }
    /// The parts of `self` that differ from `other`, in words.
    fn changes(&self, other: &AreaKey) -> Vec<&'static str> {
        todo!()
    }
    fn all(&self) -> Key {
        todo!()
    }
}
/// The key of shaping `mesh` in an area of key `area`.
pub fn mesh_key(area: &AreaKey, mesh: &RoomMesh) -> Key {
    todo!()
}
fn put_str(h: &mut blake3::Hasher, s: &str) {
    todo!()
}
fn hash_mesh(h: &mut blake3::Hasher, mesh: &RoomMesh) {
    todo!()
}
fn put_floats(h: &mut blake3::Hasher, values: &[f32]) {
    todo!()
}
/// Every room mesh of a scene in the game's space, as the spawn places it.
pub fn room_meshes<'a>(rooms: &[RoomView], models: &'a [Placed]) -> Vec<RoomMesh<'a>> {
    todo!()
}
/// A rock wall mesh the spawn may shape: a room's own, or a mod's
/// replacement of it (`replacement`).
pub struct Candidate {
    pub room: String,
    pub mesh: usize,
    pub part: MeshIr,
    pub to_game: Mat4,
}
impl Candidate {
    pub fn room_mesh(&self) -> RoomMesh<'_> {
        todo!()
    }
}
/// Every mesh of the rooms with one of `textures` (lower case), drawn as
/// the room's own or as its replacement.
pub fn candidates(
    rooms: &[RoomView],
    models: &[Placed],
    area_data: &crate::area_data::AreaData,
    textures: &[String],
) -> Vec<Candidate> {
    todo!()
}
/// One shaped mesh of a bake.
pub struct Entry {
    /// The room and its mesh's number, for messages.
    pub room: String,
    pub mesh: u32,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uv1: Vec<[f32; 2]>,
    pub uv2: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
    /// `wall_shape`'s contact of each shaped corner.
    pub contact: Vec<f32>,
    /// The contact of each corner of the mesh unshaped, for a spawn that
    /// keeps its shape (`AreaShape::contacts`).
    pub kept_contact: Vec<f32>,
}
/// An area's bake.
pub struct Bake {
    pub key: AreaKey,
    /// How long the shaping took, in milliseconds.
    pub took_ms: u64,
    pub corners: u64,
    pub entries: HashMap<Key, Entry>,
}
/// What `bake` did.
pub struct Report {
    pub meshes: usize,
    pub corners: u64,
    pub build_ms: f64,
    pub shape_ms: f64,
    pub searches_outside: usize,
}
/// The inputs of an area's shaping: the shape, the rock's textures, the
/// floor's, the room meshes and the candidates.
struct Inputs<'a> {
    shape: Shape,
    textures: Vec<String>,
    floor: Vec<String>,
    rooms: Vec<RoomMesh<'a>>,
    candidates: Vec<Candidate>,
}
impl<'a> Inputs<'a> {
    fn of(area: &'a AreaRooms) -> Result<Inputs<'a>, String> {
        todo!()
    }
    fn key(&self) -> AreaKey {
        todo!()
    }
    /// The candidates by their key, each key once, in order.
    fn unique(&self, key: &AreaKey) -> Vec<(Key, &Candidate)> {
        todo!()
    }
}
/// The floor's textures: the ground system's, which the foot of a wall
/// blends into.
pub fn floor_textures(ground: Option<&crate::ground::AreaGround>) -> Vec<String> {
    todo!()
}
/// Shapes the rock walls of `area` (`wall_shape`) into a bake.
pub fn bake(area: &AreaRooms) -> Result<(Bake, Report), String> {
    todo!()
}
impl Bake {
    /// The file's bytes: a magic word and a header, then each mesh
    /// compressed apart, its numbers in byte planes (all first bytes, then
    /// all second bytes, ...), which compress far better than whole numbers.
    pub fn encode(&self) -> Vec<u8> {
        todo!()
    }
    /// The bake in `bytes`, or why it does not read.
    pub fn decode(bytes: &[u8]) -> Result<Bake, String> {
        todo!()
    }
    /// The bake's numbers, for the log: its meshes, corners and time.
    pub fn summary(&self) -> String {
        todo!()
    }
}
fn put_bytes(w: &mut Vec<u8>, bytes: &[u8]) {
    todo!()
}
/// `values` as their count, then their first bytes, then their second
/// bytes, and so on.
fn put_planes(w: &mut Vec<u8>, values: impl ExactSizeIterator<Item = u32> + Clone) {
    todo!()
}
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        todo!()
    }
    fn u32(&mut self) -> Result<u32, String> {
        todo!()
    }
    fn u64(&mut self) -> Result<u64, String> {
        todo!()
    }
    fn key(&mut self) -> Result<Key, String> {
        todo!()
    }
    fn bytes(&mut self) -> Result<&'a [u8], String> {
        todo!()
    }
    /// Numbers written by `put_planes`.
    fn planes(&mut self) -> Result<Vec<u32>, String> {
        todo!()
    }
}
/// The rock walls' shapes as an area draws them: from its bake, or none
/// when the bake is missing or stale.
pub struct WallShapes {
    /// The rock's textures, in lower case.
    textures: Vec<String>,
    key: AreaKey,
    bake: Option<Bake>,
    /// The line the log and kjk Studio show about the bake.
    pub note: String,
    /// Shaped meshes the spawn found no entry for.
    missed: AtomicUsize,
}
impl WallShapes {
    /// The shapes of the walls of `scene`'s area, whose rock is `rock`,
    /// read from `file` when a mod has one. None when the rock asks for no
    /// shaping. Says in the log what it found.
    pub fn load(
        area: &str,
        rock: &Rock,
        floor: &[String],
        rooms: &[RoomView],
        models: &[Placed],
        area_data: &crate::area_data::AreaData,
        file: Option<&Path>,
    ) -> Option<WallShapes> {
        todo!()
    }
    /// Whether `part` is a rock wall the rock asks to shape.
    pub fn shapes(&self, part: &MeshIr) -> bool {
        todo!()
    }
    fn entry(&self, part: &MeshIr, to_game: Mat4) -> Option<&Entry> {
        todo!()
    }
    /// The rock wall `part` (`to_game` taking it to the game's space)
    /// shaped, with its tangents (`wall_shape::tangents`), from the bake.
    /// None when the walls are drawn unshaped, or the bake has no such mesh.
    pub fn shaped(
        &self,
        part: &MeshIr,
        to_game: Mat4,
    ) -> Option<(MeshIr, Vec<[f32; 4]>)> {
        todo!()
    }
    /// The tangents of the rock wall `part` drawn with its own shape.
    pub fn kept(&self, part: &MeshIr, to_game: Mat4) -> Option<Vec<[f32; 4]>> {
        todo!()
    }
    /// Whether the walls are drawn from a bake.
    pub fn baked(&self) -> bool {
        todo!()
    }
    /// How many meshes the spawns looked for in the bake and did not find.
    pub fn missed(&self) -> usize {
        todo!()
    }
}
