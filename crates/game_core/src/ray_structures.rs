//! The scene's acceleration structures (`docs/LIGHTING-PLAN.md`, steps 6c
//! and 6d). A shader traces rays against them with a ray query. Under
//! Shadows at Ultra, each light's shadow is one ray toward the light
//! (`odyssey.wesl`'s `ray_visibility`). The debug view `KJK_SHADOW_DEBUG=5`
//! also traces rays against them (`ray_debug`).
//!
//! The structures can be built on a card that offers ray queries
//! (`WgpuFeatures::EXPERIMENTAL_RAY_QUERY`, `RayQueries::available`). The
//! Odyssey material's layout and Bevy's buffers are then made for them when
//! the plugins finish (`available`). They are built and traced only while Shadows is at Ultra
//! and the anti-aliasing is TAA or DLSS (`RayQueries::traced`). Under MSAA,
//! Ultra draws as High does. `KJK_RAYS=on` makes a run use Ultra whatever
//! Shadows says. With `KJK_RAYS=off` the render device is made without ray
//! queries (`runtime`), so a run acts as a card that has none, and Ultra
//! draws as High does.
//!
//! A bottom-level structure holds triangles. There are four kinds.
//!
//! - A casting character's skinned mesh or shadow mesh gets one built from
//!   the vertices the skin-once pass places in the world (`skin_once`). It
//!   is built anew on each frame in which a character moved, because wgpu
//!   29 cannot refit a structure. The tile pass lists these meshes
//!   (`shadow_tiles::RayPiece`).
//! - A mesh with no skin that moves gets one of its own, built once from
//!   Bevy's own vertex buffer in the mesh's own frame. A character's weapon
//!   or helmet is such a mesh. So is a placeable's or a door's mesh while it
//!   moves or for `SETTLE_FRAMES` frames after it appeared or stopped. Their
//!   instances carry the mesh's place in the world, written each frame.
//! - The placeables' casting meshes that stand still share merged
//!   structures (`MergedProps`), and the doors' meshes that stand still
//!   share merged structures of their own. Each mesh is one geometry of a
//!   merged structure, placed in the world by its own matrix. A merged
//!   structure is built again only when a mesh in it goes, moves or changes
//!   its mesh, or when meshes that stood still for `SETTLE_FRAMES` frames
//!   are not in it yet. A door that opens makes its doors' structure be
//!   built twice, as it starts and after it stops. The placeables' structure
//!   is not built again then.
//! - An area's room meshes that write depth share merged structures too,
//!   with a geometry for each mesh (`RayRoom`, `MergedRooms`). Skies,
//!   backdrops and see-through meshes are left out (`scene`'s
//!   `Spawner::walled`). The merged structures are built again only once
//!   the list of room meshes has stayed the same for `STABLE_FRAMES`
//!   frames. The old ones are traced meanwhile. When no mesh of the old ones
//!   is listed any more, the area was left, and they are dropped at once.
//!   A room mesh that the area's animation moves, such as a turning fan, is
//!   left out of the list once it has moved `STABLE_FRAMES` frames after it
//!   was first seen. Otherwise the list would change on every frame, and the
//!   structures would never be built.
//!
//! wgpu 29 walks every instance of the top-level structure each time a pass
//! sets a bind group that holds it, at the frame's submit. The Odyssey
//! material's bind group holds it, and a frame sets a few hundred of them.
//! So the count of instances is what the merged structures keep small.
//!
//! One top-level structure holds an instance of each, and is built each
//! frame. An instance's 24-bit number holds its owner's model number in
//! bits 0 to 9, the character's place among the casters (`shadows`'s
//! `ShadowList::casters`) in bits 10 to 15, bit 16 for a placeable or a
//! door, and bit 17 for a door. A merged structure of placeables or doors
//! has bit 19, and its low 16 bits tell where its geometries' numbers start
//! in the numbers buffer (`RayStructures::numbers`). Each geometry's number
//! there is what the mesh's own instance would carry. A merged structure of
//! rooms has bit 18. Characters have mask 1, placeables and doors have mask 5
//! (`1 | 4`), and rooms have mask 2. A lamp's or the sun's ray traces mask 1
//! alone (hitting characters, placeables, and doors, never rooms). A fight's
//! light traces mask 3 so walls stop it (step 6e). DDGI probe rays trace mask
//! 6 (`2 | 4`) to hit rooms, placeables, and doors while skipping characters.
//! The Odyssey material binds the top-level structure at binding 17 and the
//! numbers buffer at binding 18 (`material`).
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;
use bevy::mesh::skinning::SkinnedMesh;
use bevy::pbr::MeshMaterial3d;
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::mesh::allocator::{MeshAllocator, MeshAllocatorSettings};
use bevy::render::mesh::{RenderMesh, RenderMeshBufferInfo};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    AccelerationStructureFlags, AccelerationStructureGeometryFlags,
    AccelerationStructureUpdateMode, Blas, BlasBuildEntry, BlasGeometries,
    BlasGeometrySizeDescriptors, BlasTriangleGeometry,
    BlasTriangleGeometrySizeDescriptor, Buffer, BufferDescriptor, BufferId,
    BufferInitDescriptor, BufferUsages, CommandEncoderDescriptor, CreateBlasDescriptor,
    CreateTlasDescriptor, Tlas, TlasInstance, VertexFormat,
};
use bevy::render::renderer::{
    RenderAdapterInfo, RenderContext, RenderDevice, RenderGraph, RenderGraphSystems,
    RenderQueue,
};
use bevy::render::settings::{Backends, WgpuFeatures};
use bevy::render::storage::GpuShaderBuffer;
use bevy::render::{Extract, ExtractSchedule, MainWorld, RenderApp, RenderStartup};
use crate::material::OdysseyMaterial;
use crate::shadow_tiles::{ModelMeshes, RayPlaced, Ready};
use crate::skin_once::{self, SkinOnce};
/// The features a card without ray queries lacks. `KJK_RAYS=off` takes
/// them away from the render device as it is made.
pub const RAY_FEATURES: WgpuFeatures = WgpuFeatures::EXPERIMENTAL_RAY_QUERY
    .union(WgpuFeatures::EXPERIMENTAL_RAY_HIT_VERTEX_RETURN)
    .union(WgpuFeatures::EXTENDED_ACCELERATION_STRUCTURE_VERTEX_FORMATS)
    .union(WgpuFeatures::ACCELERATION_STRUCTURE_BINDING_ARRAY);
/// The most instances the top-level structure holds. A mesh past them is
/// left out, and the dump counts it (`dropped`). The structure is made
/// once at this size, because the material's bind groups hold it. The
/// rooms come last, so a room is left out before a character.
const INSTANCES: usize = 4096;
/// The most geometries one merged room structure holds. A larger area's rooms
/// get more than one merged structure.
const GEOMETRIES: usize = 1024;
/// The most geometries one merged placeable chunk holds. Smaller chunks ensure
/// a moving or despawned placeable only rebuilds its own chunk instead of every
/// placeable in the area.
const PROP_CHUNK_GEOMETRIES: usize = 192;
/// The most geometries one merged door chunk holds. Merging settled doors into
/// 64-geometry chunks keeps TLAS instance counts tiny (e.g., ~7 instances for
/// 400 temple door meshes) while limiting a door open/close rebuild to one
/// small chunk.
const DOOR_CHUNK_GEOMETRIES: usize = 64;
/// The numbers buffer's length. A placeable's or door's mesh past its region
/// keeps an instance of its own.
const NUMBERS: usize = 8192;
/// Capacity of the merged-room geometry metadata table (`room_geoms`, 8 bytes/entry).
const ROOM_GEOMS: usize = 8192;
/// Initial capacity (in triangles) of the per-triangle room surface table (`room_tris`, 12 bytes/tri).
const INITIAL_ROOM_TRIS: usize = 131_072;
/// Bytes per GPU triangle record (`RayTri`: 3 x `u32` = 12 bytes).
const ROOM_TRI_BYTES: u64 = 12;
/// The doors' numbers start here in the numbers buffer. The placeables'
/// come before them.
const DOOR_NUMBERS_FROM: usize = 6144;
/// The bytes of a geometry's matrix: three rows of four floats.
const MATRIX_BYTES: u64 = 48;
/// The rooms' merged structures are built again only after the list of
/// room meshes has stayed the same for this many frames. An area's rooms
/// come a few at a time while it streams in.
const STABLE_FRAMES: u32 = 30;
/// A placeable's mesh joins a merged chunk only after it has stood still for
/// this many frames. New settled meshes are merged at most once in this many
/// frames.
const SETTLE_FRAMES: u32 = 30;
/// A mesh with no skin keeps its structure this many frames after it was
/// last shown. A door or a placeable shown again within them is not built
/// again.
const KEEP_FRAMES: u32 = 600;
/// A character's posed or swayed structure stays cached this many frames after
/// the character was last listed, so brief frustum-edge culling never drops
/// and recreates its BLAS.
const KEEP_POSED_FRAMES: u32 = 180;
/// Bit 16 of an instance's number: a placeable or a door.
const PROP: u32 = 1 << 16;
/// Bit 17 of an instance's number: a door. A door casts no shadow from a
/// lamp or the sun under Ultra, as it gets no box under the other settings.
/// A closed door stops a fight's light (step 6e).
const DOOR: u32 = 1 << 17;
/// Bit 18 of an instance's number: a merged structure of room meshes.
const ROOM: u32 = 1 << 18;
/// Bit 19 of an instance's number: a merged structure of placeables' or
/// doors' meshes. Its low 16 bits are where its geometries' numbers start
/// in the numbers buffer.
const MERGED: u32 = 1 << 19;
/// The mask of the characters' instances (and, combined with `PROP_MASK`,
/// placeables and doors).
const MASK: u8 = 1;
/// The mask of the rooms' instances.
const ROOM_MASK: u8 = 2;
/// Extra mask bit carried by placeables and doors (`MASK | PROP_MASK = 5`) so
/// DDGI probe rays (`mask = 6`) trace rooms, placeables, and doors while
/// skipping characters.
const PROP_MASK: u8 = 4;
/// Extra mask bit carried by doors (`MASK | PROP_MASK | DOOR_MASK = 13`) so
/// combat shadow rays with no nearby caster or placeable trace a single
/// hardware-opaque query against `ROOM_MASK | DOOR_MASK` (`10`).
const DOOR_MASK: u8 = 8;
/// Extra mask bit carried only by characters (`MASK | CHAR_MASK = 17`) so
/// character-only rays (such as baked-room fitted light shadows) skip
/// placeables and doors in hardware BVH traversal.
const CHAR_MASK: u8 = 16;
/// What `KJK_RAYS` asks for: Some(true) for `on`, Some(false) for `off`,
/// and None when it is unset.
pub fn asked() -> Option<bool> {
    todo!()
}
/// Whether the structures can be built this run. It is set when the
/// plugins finish (`RayStructuresPlugin::finish`). The material's static
/// functions read it, as they cannot read a resource.
static AVAILABLE: AtomicBool = AtomicBool::new(false);
/// Whether ray-traced acceleration structures are actively traced this frame
/// (`RayQueries::traced`). Material specialization reads it alongside `available()`.
static TRACED_IN_SHADERS: AtomicBool = AtomicBool::new(false);
/// Whether the structures can be built this run (`RayQueries::available`).
/// The Odyssey material's layout then has the top-level structure, and a
/// build can read Bevy's buffers.
pub fn available() -> bool {
    todo!()
}
/// Whether ray-traced structures are actively traced (`RayQueries::traced`).
pub fn traced_in_shaders() -> bool {
    todo!()
}
/// Records whether ray-traced structures are actively traced for material
/// key specialization.
pub fn set_traced_in_shaders(traced: bool) {
    todo!()
}
/// Whether the card offers ray queries, whether the structures can be
/// built, and whether they are built and traced this frame. It is in the
/// main world and the render world. The first two are set when the plugins
/// finish, after Bevy has made the render device. `traced` is chosen each
/// frame in the main world (`choose`) and copied to the render world.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct RayQueries {
    /// The render device has `WgpuFeatures::EXPERIMENTAL_RAY_QUERY`.
    pub offered: bool,
    /// The card offers ray queries and `KJK_RAYS` is not `off`. The options
    /// then offer Shadows at Ultra.
    pub available: bool,
    /// The structures are built and traced this frame. They are available,
    /// Shadows is at Ultra or `KJK_RAYS=on` asks for it, and the
    /// anti-aliasing is TAA or DLSS.
    pub traced: bool,
    /// The scene cameras are currently held on the warm-up layer while
    /// pipelines compile (`lifecycle_view::SceneHold`). Structures are kept
    /// empty without rebuilding BLAS/TLAS until the hold lifts.
    pub held: bool,
    /// The backend is Metal. A merged structure's matrices are then written
    /// as Metal reads them (`matrix_bytes`).
    pub metal: bool,
}
/// On a door's model root. Its meshes get structures as a placeable's do.
#[derive(Component, Clone, Copy, Debug)]
pub struct DoorModel;
/// One casting mesh of a placeable or a door: its mesh, where it is placed,
/// its instance's number, and whether it is opaque. A mesh cut by a
/// texture is not opaque.
#[derive(Clone, Copy, Debug)]
struct PropDraw {
    mesh: AssetId<Mesh>,
    placed: Mat4,
    number: u32,
    opaque: bool,
}
/// The placeables' and doors' meshes the main world lists each frame. The
/// render world swaps it for its own, so the list is never copied.
#[derive(Resource, Default)]
struct RayProps(Vec<PropDraw>);
/// On a room's mesh that is merged into the rooms' acceleration
/// structures, with the room's number (`scene`'s `Spawner::walled`). A wall,
/// a floor or a pillar of it then stops a fight's light under Ultra. Every
/// room mesh is merged alike, so the room's number is not read.
#[derive(Component, Clone, Copy, Debug)]
pub struct RayRoom(pub usize);
/// Local-space per-triangle surface metadata for a static room mesh (`RayTriSurface`).
///
/// Packed on upload into 12-byte GPU `RayTri` records (`w0 = srgb8 albedo + flags`,
/// `w1 = rgb9e5 HDR linear emission`, `w2 = octahedral world normal`).
#[derive(Clone, Copy, Debug)]
pub struct RayTriLocal {
    pub albedo_flags: u32,
    pub emissive_rgb9e5: u32,
    pub local_normal: [f32; 3],
}
/// Attached alongside `RayRoom` so `settle_rooms` can upload per-triangle albedo,
/// emission, and true geometric normals without enabling `ALLOW_RAY_HIT_VERTEX_RETURN`.
#[derive(Component, Clone)]
pub struct RayTriSurface(pub Arc<Vec<RayTriLocal>>);
/// Packs linear RGB albedo (`[0..1]`) as sRGB8 in the low 24 bits and `has_emissive` in bit 24.
pub fn pack_albedo_flags(linear_rgb: [f32; 3], has_emissive: bool) -> u32 {
    todo!()
}
/// Packs non-negative HDR linear RGB radiance into standard shared-exponent RGB9E5.
pub fn pack_rgb9e5(rgb: [f32; 3]) -> u32 {
    todo!()
}
/// Encodes a unit world-space normal into 2x16-bit octahedral snorm (`pack2x16snorm` layout).
pub fn pack_oct_normal(n: Vec3) -> u32 {
    todo!()
}
/// One room mesh: its mesh, where it is placed, its room index, and optional per-triangle surface data.
#[derive(Clone)]
struct RoomDraw {
    mesh: AssetId<Mesh>,
    placed: Mat4,
    room: u8,
    tris: Option<Arc<Vec<RayTriLocal>>>,
}
impl PartialEq for RoomDraw {
    fn eq(&self, other: &Self) -> bool {
        todo!()
    }
}
/// The rooms' meshes, listed in the main world while the structures are
/// traced. The list is made again only when a room mesh appears, goes,
/// moves or changes its mesh, and `generation` then counts up. The render
/// world copies the list only when the generation changed.
#[derive(Resource, Default)]
struct RayRooms {
    generation: u64,
    list: Vec<RoomDraw>,
    /// Whether the list was made for a traced frame.
    traced: bool,
    /// The frames `gather_rooms` has run, and the frame on which each room
    /// mesh was first seen.
    frame: u32,
    seen: HashMap<Entity, u32>,
    /// The room meshes that moved more than `STABLE_FRAMES` frames after
    /// they were first seen, such as a fan an area's animation turns. They
    /// are left out of the list. Otherwise the list would be made again on
    /// every frame, and the rooms' structures would never be built.
    moving: HashSet<Entity>,
}
/// The counts the dump gives (`facts`). The render world writes them.
static CHARACTER_STRUCTURES: AtomicU64 = AtomicU64::new(0);
static STILL_STRUCTURES: AtomicU64 = AtomicU64::new(0);
static INSTANCES_USED: AtomicU64 = AtomicU64::new(0);
/// The bottom-level structures the top-level structure's instances use,
/// each counted once.
static DEPENDENCIES: AtomicU64 = AtomicU64::new(0);
static TRIANGLES: AtomicU64 = AtomicU64::new(0);
static CHARACTER_TRIANGLES: AtomicU64 = AtomicU64::new(0);
static DROPPED: AtomicU64 = AtomicU64::new(0);
static UNFIT: AtomicU64 = AtomicU64::new(0);
static PROPS: AtomicU64 = AtomicU64::new(0);
/// The placeables' meshes and the doors' meshes with an instance of their
/// own, and the characters' rigid meshes.
static PROPS_APART: AtomicU64 = AtomicU64::new(0);
static DOORS_APART: AtomicU64 = AtomicU64::new(0);
static RIGID_MESHES: AtomicU64 = AtomicU64::new(0);
/// The placeables' merged structures, their geometries, and how many times
/// they were built since the run started.
static PROP_STRUCTURES: AtomicU64 = AtomicU64::new(0);
static PROP_GEOMETRIES: AtomicU64 = AtomicU64::new(0);
static PROP_BUILDS: AtomicU64 = AtomicU64::new(0);
/// The same for the doors' merged structures.
static DOOR_STRUCTURES: AtomicU64 = AtomicU64::new(0);
static DOOR_GEOMETRIES: AtomicU64 = AtomicU64::new(0);
static DOOR_BUILDS: AtomicU64 = AtomicU64::new(0);
/// Frames since the last dump, and the frames among them that built the
/// characters' structures anew.
static FRAMES: AtomicU64 = AtomicU64::new(0);
static CHARACTER_BUILDS: AtomicU64 = AtomicU64::new(0);
/// The rooms' merged structures, their geometries and triangles, the room
/// meshes listed, and those that could not be merged.
static ROOM_STRUCTURES: AtomicU64 = AtomicU64::new(0);
static ROOM_GEOMETRIES: AtomicU64 = AtomicU64::new(0);
static ROOM_TRIANGLES: AtomicU64 = AtomicU64::new(0);
static ROOM_MESHES: AtomicU64 = AtomicU64::new(0);
static ROOM_UNFIT: AtomicU64 = AtomicU64::new(0);
/// The room meshes left out of the list because they move
/// (`RayRooms::moving`). The main world writes it.
static ROOM_MOVING: AtomicU64 = AtomicU64::new(0);
/// How many times the main world made the room list since the run started.
static ROOM_LISTS: AtomicU64 = AtomicU64::new(0);
/// How many times the rooms' merged structures were built since the run
/// started. An area's rooms are built once as it loads.
static ROOM_BUILDS: AtomicU64 = AtomicU64::new(0);
/// Bottom-level structures created and dropped since the last dump, and
/// `build`'s CPU time in microseconds (sum and slowest frame).
static BLAS_CREATED: AtomicU64 = AtomicU64::new(0);
static BLAS_DROPPED: AtomicU64 = AtomicU64::new(0);
static BUILD_CPU_US: AtomicU64 = AtomicU64::new(0);
static BUILD_CPU_MAX_US: AtomicU64 = AtomicU64::new(0);
pub struct RayStructuresPlugin;
impl Plugin for RayStructuresPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
    /// Asks the render device whether it offers ray queries. With the
    /// structures available, has Bevy make its vertex and index buffers so
    /// that a structure can be built from them. Adds the systems that choose
    /// whether the structures are traced and that build them. Bevy makes its
    /// mesh allocator after this.
    fn finish(&self, app: &mut App) {
        todo!()
    }
}
/// Chooses whether the structures are built and traced this frame. They
/// are when Shadows is at Ultra, or `KJK_RAYS=on` asks for Ultra, and the
/// anti-aliasing blends the frames (TAA or DLSS). Each frame's ray goes to
/// another point of a light's source, and only that blend makes a soft
/// edge of them. Under MSAA, Ultra draws as High does.
fn choose(
    settings: Res<crate::shadows::ShadowSettings>,
    temporal: Option<Res<crate::temporal::Temporal>>,
    mut queries: ResMut<RayQueries>,
) {
    todo!()
}
/// Copies whether the structures are traced and whether the scene is held for
/// pipeline warm-up into the render world.
fn extract_traced(
    main: Extract<Res<RayQueries>>,
    hold: Extract<Option<Res<crate::lifecycle_view::SceneHold>>>,
    mut queries: ResMut<RayQueries>,
) {
    todo!()
}
/// A mesh with no skin's structure, in the mesh's own frame. `size` is
/// what it was made for. `shown` is the last frame an instance used it.
struct Still {
    size: BlasTriangleGeometrySizeDescriptor,
    blas: Blas,
    built: bool,
    shown: u32,
}
/// Stable identity of one posed or swayed character mesh: `(owner_model, mesh, ordinal)`.
type PosedKey = (u32, AssetId<Mesh>, u16);
/// A character's mesh's structure, built from the placed vertices. Keyed by
/// stable `(owner_model, mesh, ordinal)` so shifting `SkinOnce` offsets never
/// invalidates the BLAS handle. `first` is its current first vertex in the
/// vertex buffer, and `shown` is the last frame an instance used it.
struct Posed {
    mesh: AssetId<Mesh>,
    first: u32,
    size: BlasTriangleGeometrySizeDescriptor,
    blas: Blas,
    built: bool,
    shown: u32,
}
/// One geometry of a merged structure. It holds where the mesh's triangles
/// lie in Bevy's buffers and the matrix that places them in the world.
struct Input {
    vertices: Buffer,
    first_vertex: u32,
    stride: u64,
    indices: Buffer,
    first_index: u32,
    size: BlasTriangleGeometrySizeDescriptor,
    placed: [f32; 12],
}
/// One merged structure. `transforms` holds a matrix for each of its
/// geometries. `base` is where its geometries' numbers start in the numbers
/// buffer, for a merged structure of placeables or doors.
struct Part {
    blas: Blas,
    transforms: Buffer,
    geometries: u32,
    triangles: u64,
    base: u32,
}
/// A placeable's mesh as it stands this frame: its mesh, where it is
/// placed, its number, and whether it is opaque. A mesh with the same key on
/// two frames stood still between them.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct PropKey {
    mesh: AssetId<Mesh>,
    placed: [u32; 16],
    number: u32,
    opaque: bool,
}
impl PropKey {
    fn of(prop: &PropDraw) -> Self {
        todo!()
    }
}
/// One chunk of merged static placeables and the keys currently inside it.
struct PropChunk {
    part: Part,
    keys: Vec<PropKey>,
}
/// The placeables' chunked merged structures. Doors are never merged here;
/// they stay as individual cached `Still` structures moved via TLAS transforms.
#[derive(Default)]
struct MergedProps {
    chunks: Vec<Option<PropChunk>>,
    /// Each merged prop's chunk index in `chunks`.
    member_chunk: HashMap<PropKey, usize>,
    /// Each placeable's mesh listed this frame, with the first frame on
    /// which it stood where it stands, and the last frame it was listed.
    standing: HashMap<PropKey, (u32, u32)>,
    /// The frame new settled placeables were last merged on.
    built: u32,
}
/// The rooms' merged structures.
#[derive(Default)]
struct MergedRooms {
    parts: Vec<Part>,
    /// The meshes in them.
    meshes: HashSet<AssetId<Mesh>>,
    /// The generation of the room list they were built from, and how many
    /// of its meshes they hold.
    built: Option<(u64, usize)>,
    /// The same for the list as it stands now, and the frame from which it
    /// has stood so.
    wanted: Option<(u64, usize)>,
    since: u32,
    /// The generation of the room list last looked at.
    seen: u64,
    /// The listed room meshes that could not be merged.
    unfit: usize,
}
/// The structures the rays are traced against.
#[derive(Resource)]
pub struct RayStructures {
    tlas: Tlas,
    /// Always-empty top-level structure bound by non-traced materials
    /// (particles, non-depth-writing transparents, overlays, motion proxies)
    /// so wgpu skips per-bind-group TLAS instance walks for those draws.
    empty_tlas: Tlas,
    /// The number of each geometry of the placeables' merged structures, as
    /// the mesh's own instance would carry it. The shader reads it at a hit on
    /// a merged structure (`odyssey.wesl`'s `ray_number`).
    numbers: Buffer,
    /// Per-geometry header for merged room BLAS geometries (`vec2<u32>`: `first_tri`, `(tri_count << 8) | room`).
    room_geoms: Buffer,
    /// Per-triangle packed room surface table (`3 x u32` = 12 bytes/tri: albedo+flags, rgb9e5 emission, oct normal).
    room_tris: Buffer,
    /// Allocated triangle capacity of `room_tris`.
    room_tris_cap: usize,
    posed: HashMap<PosedKey, Posed>,
    swayed: HashMap<PosedKey, Posed>,
    last_skinned: Option<BufferId>,
    last_sway: Option<BufferId>,
    still: HashMap<AssetId<Mesh>, Still>,
    /// This frame's placeables and doors (`RayProps`).
    props: Vec<PropDraw>,
    /// The placeables' (0) and doors' (1) chunked merged structures.
    merged_props: [MergedProps; 2],
    /// The rooms' meshes (`RayRooms`), and the generation of the list they
    /// were copied from.
    rooms: Vec<RoomDraw>,
    rooms_generation: u64,
    merged_rooms: MergedRooms,
    /// How many instances the top-level structure held last frame.
    used: usize,
    frame: u32,
}
impl RayStructures {
    /// The top-level structure, which ray-tracing Odyssey materials bind.
    pub(crate) fn tlas(&self) -> &Tlas {
        todo!()
    }
    /// Always-empty top-level structure for materials that never trace rays.
    pub(crate) fn empty_tlas(&self) -> &Tlas {
        todo!()
    }
    /// The numbers of the merged placeables' geometries, which the Odyssey
    /// material binds.
    pub(crate) fn numbers(&self) -> &Buffer {
        todo!()
    }
    /// Per-geometry headers for merged room BLAS geometries (`rt_gi.wesl`).
    pub(crate) fn room_geoms(&self) -> &Buffer {
        todo!()
    }
    /// Per-triangle room albedo, emission, and world normals (`rt_gi.wesl`).
    pub(crate) fn room_tris(&self) -> &Buffer {
        todo!()
    }
}
/// Makes the top-level structure, the empty stand-in structure, and the
/// numbers buffer. Builds both top-level structures empty once, as a structure
/// must be built before a shader may read it.
fn init(mut commands: Commands, device: Res<RenderDevice>, queue: Res<RenderQueue>) {
    todo!()
}
/// Lists the casting meshes of the shown placeables and doors, each with
/// where it is placed, while the structures are traced. A placeable casts
/// when it has a shadow box (`shadows::ShadowBox`), which is what gets its
/// kept tiles. A skinned mesh is left out.
#[allow(clippy::type_complexity)]
fn gather_props(
    queries: Res<RayQueries>,
    roots: Query<
        (&crate::scene::SceneModel, &InheritedVisibility, Has<DoorModel>),
        Or<(With<crate::shadows::ShadowBox>, With<DoorModel>)>,
    >,
    models: Res<ModelMeshes>,
    meshes: Query<
        (
            &Mesh3d,
            &GlobalTransform,
            &InheritedVisibility,
            &MeshMaterial3d<OdysseyMaterial>,
        ),
        Without<SkinnedMesh>,
    >,
    materials: Res<Assets<OdysseyMaterial>>,
    mut props: ResMut<RayProps>,
) {
    todo!()
}
/// Lists the rooms' meshes, each with where it is placed, while the
/// structures are traced. The list is made again only on a frame on which
/// a room mesh appeared, went, moved or changed its mesh, or the structures
/// began to be traced. Rooms are listed whether they are shown or not, as a
/// wall of a room the camera cannot see still stops a fight's light. While
/// nothing is traced, the list is empty.
///
/// A room mesh that still moves `STABLE_FRAMES` frames after it was first
/// seen is left out of the list from then on (`RayRooms::moving`), and its
/// moves no longer make the list again. Such a mesh stops no ray.
#[allow(clippy::type_complexity)]
fn gather_rooms(
    queries: Res<RayQueries>,
    rooms: Query<
        (Entity, &Mesh3d, &GlobalTransform, &RayRoom, Option<&RayTriSurface>),
        With<RayRoom>,
    >,
    changed: Query<
        (Entity, Ref<Mesh3d>),
        (With<RayRoom>, Or<(Changed<GlobalTransform>, Changed<Mesh3d>)>),
    >,
    mut removed: RemovedComponents<RayRoom>,
    mut list: ResMut<RayRooms>,
) {
    todo!()
}
/// Takes this frame's placeables and doors into the render world, and the
/// rooms' meshes when their list was made again.
fn extract(mut main: ResMut<MainWorld>, structures: Option<ResMut<RayStructures>>) {
    todo!()
}
/// `placed` as an instance's transform: three rows of four.
fn rows(placed: Mat4) -> [f32; 12] {
    todo!()
}
/// The bytes of a geometry's matrix in a merged structure's transform
/// buffer. wgpu takes three rows of four floats (`rows`), as Vulkan does.
/// wgpu 30's Metal backend hands the buffer to Metal as it is, and Metal
/// reads it as four columns of three floats. So under Metal the matrix is
/// written as columns, or each geometry stands at a scrambled place and no
/// ray meets it.
fn matrix_bytes(rows: [f32; 12], metal: bool) -> [u8; MATRIX_BYTES as usize] {
    todo!()
}
/// A placed vertex is already in the world.
const IDENTITY: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
/// The geometry flags of a mesh. A mesh cut by a texture is not opaque, so
/// a later part can reject a hit on it. Under Ultra every hit comes as a
/// candidate, and such a mesh casts whole (`odyssey.wesl`'s
/// `ray_visibility`).
fn geometry_flags(opaque: bool) -> AccelerationStructureGeometryFlags {
    todo!()
}
/// Where a mesh's triangles lie in Bevy's buffers, for building its
/// structure from them. None when its position is not the first three
/// floats of its vertex, it has no indices, or a buffer was made without
/// `BLAS_INPUT`.
struct Source<'a> {
    vertices: Option<(&'a Buffer, u32, u64)>,
    indices: (&'a Buffer, u32),
    size: BlasTriangleGeometrySizeDescriptor,
}
/// The mesh `id` as a structure reads it from Bevy's buffers. With
/// `placed`, the vertices are the skin-once pass's instead: that buffer, the
/// mesh's first vertex in it, and how many it has.
fn source_of<'a>(
    id: AssetId<Mesh>,
    (meshes, allocator): (&RenderAssets<RenderMesh>, &'a MeshAllocator),
    placed: Option<(u32, u32)>,
    opaque: bool,
) -> Option<Source<'a>> {
    todo!()
}
/// A new bottom-level structure for one mesh of `size`.
fn new_blas(
    device: &RenderDevice,
    size: &BlasTriangleGeometrySizeDescriptor,
    fast: bool,
) -> Blas {
    todo!()
}
/// The mesh `id` as one geometry of a merged structure, placed by `placed`.
/// None when it cannot have a structure yet, or at all (`source_of`).
fn input_of(
    id: AssetId<Mesh>,
    buffers: (&RenderAssets<RenderMesh>, &MeshAllocator),
    opaque: bool,
    placed: [f32; 12],
) -> Option<Input> {
    todo!()
}
/// The most geometries one merged structure may hold on this device.
fn geometries_per(device: &RenderDevice) -> usize {
    todo!()
}
/// New merged structures for `inputs`, with at most `per` geometries in
/// each. Each geometry's matrix is written to the structure's transform
/// buffer as the buffer is made. `part_entries` builds the structures.
fn merged_parts(
    device: &RenderDevice,
    inputs: &[Input],
    (per, metal): (usize, bool),
    label: &'static str,
) -> Vec<Part> {
    todo!()
}
/// The entries that build `parts` from `inputs`, as `merged_parts` made
/// them with at most `per` geometries in each.
fn part_entries<'a>(
    parts: &'a [Part],
    inputs: &'a [Input],
    per: usize,
) -> Vec<BlasBuildEntry<'a>> {
    todo!()
}
/// Builds one merged `Part` for `inputs` at numbers-buffer offset `base`.
fn merged_one_part(
    device: &RenderDevice,
    inputs: &[Input],
    (base, metal): (u32, bool),
    label: &'static str,
) -> Part {
    todo!()
}
/// The entry that builds one merged `part` from `inputs`.
fn one_part_entry<'a>(part: &'a Part, inputs: &'a [Input]) -> BlasBuildEntry<'a> {
    todo!()
}
/// Which of the placeables' (0) or doors' (1) chunked merged structures a
/// mesh of `number` belongs in.
fn kind_of(number: u32) -> usize {
    todo!()
}
/// The numbers-buffer region `(from, capacity)` and chunk size for placeables
/// (`kind == 0`) or doors (`kind == 1`).
fn region_and_chunk(kind: usize, device_per: usize) -> (usize, usize, usize) {
    todo!()
}
/// Keeps the placeables' (`kind == 0`) or doors' (`kind == 1`) chunked merged
/// structures up to date with this frame's `props`, rebuilding only the
/// specific chunks whose membership changed.
fn settle_props(
    (merged, kind): (&mut MergedProps, usize),
    props: &[PropDraw],
    (frame, device_per, metal): (u32, usize, bool),
    buffers: (&RenderAssets<RenderMesh>, &MeshAllocator),
    (device, queue, numbers): (&RenderDevice, &RenderQueue, &Buffer),
) -> Vec<(usize, Vec<Input>)> {
    todo!()
}
/// Keeps the rooms' merged structures up to date with the room list
/// `rooms` of the generation `generation`, and returns the geometries to
/// build when it makes them anew. They are made anew once the list, and how
/// many of its meshes are on the GPU, have stayed the same for
/// `STABLE_FRAMES` frames. Until then the old ones are traced. When no mesh
/// of the old ones is listed any more, the area was left, and they are
/// dropped at once.
fn settle_rooms(
    merged: &mut MergedRooms,
    (rooms, generation): (&[RoomDraw], u64),
    (frame, per, metal): (u32, usize, bool),
    buffers: (&RenderAssets<RenderMesh>, &MeshAllocator),
    (device, queue): (&RenderDevice, &RenderQueue),
    surfaces: (&Buffer, &mut Buffer, &mut usize),
) -> Option<Vec<Input>> {
    todo!()
}
/// Builds the structures for this frame, after the tile pass has placed
/// the characters' vertices (`shadow_tiles::draw`). A character's
/// structure is built anew only on a frame in which the skin-once pass
/// placed the vertices again, which is a frame in which a character moved.
/// A swaying mesh's structure is built anew on a frame that moved a vertex
/// of the sway list. A mesh with an instance of its own is built the first
/// time it is shown.
/// The merged structures are built when `settle_props` and `settle_rooms`
/// make them anew. The top-level structure is built every frame.
#[allow(clippy::too_many_arguments)]
pub(crate) fn build(
    structures: Option<ResMut<RayStructures>>,
    queries: Res<RayQueries>,
    ready: Option<Res<Ready>>,
    skin: Option<Res<SkinOnce>>,
    (meshes, allocator): (Res<RenderAssets<RenderMesh>>, Res<MeshAllocator>),
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    (
        lists,
        sway,
    ): (Res<RenderAssets<GpuShaderBuffer>>, Option<Res<crate::dangly::SwayWrites>>),
    mut ctx: RenderContext,
) {
    todo!()
}
/// Drops every structure while nothing is traced, so their memory is given
/// back. The top-level structure is built empty once. A frame that traces
/// again builds them all anew.
fn forget(structures: &mut RayStructures, ctx: &mut RenderContext) {
    todo!()
}
/// Makes the structure of the mesh `id` with no skin in `held` if there is
/// none yet, to be built this frame. False when the mesh cannot have one.
fn still_structure(
    (held, frame): (&mut HashMap<AssetId<Mesh>, Still>, u32),
    id: AssetId<Mesh>,
    buffers: (&RenderAssets<RenderMesh>, &MeshAllocator),
    opaque: bool,
    device: &RenderDevice,
) -> bool {
    todo!()
}
/// Gives the dump the structures' counts. `instances` are the top-level
/// structure's instances. At the frame's submit, wgpu walks each of them
/// once for each bind group set that holds the structure.
/// `dependencies` are the bottom-level structures the instances use, each
/// counted once. `character_structures` are the characters' placed meshes'
/// structures, and `still_structures` the structures of meshes with an
/// instance of their own. `triangles` are what the instances hold, without
/// the rooms'. `character_builds` counts the frames since the last dump that
/// built the characters' structures, out of `frames`.
fn facts(queries: Res<RayQueries>, mut facts: ResMut<console::DumpFacts>) {
    todo!()
}
