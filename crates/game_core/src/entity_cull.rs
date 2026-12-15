//! Objects that stand only in hidden rooms are not drawn by the scene
//! camera.
//!
//! Room culling (`scene::cull_rooms`) hides a room's own model when the
//! room's VIS, the fog or the occlusion queries (`room_queries`) leave it
//! out. The placeables, doors, creatures and effects standing in that room
//! are not children of the room's model, so without this module they still
//! draw whenever they are inside the camera's view. On Peragus about 85% of
//! the objects the camera draws stand only in hidden rooms.
//!
//! Each frame, after Bevy has listed what the scene camera sees, this
//! module takes the meshes of those objects out of the scene camera's list.
//! Only that list changes, so shadows, ray-traced structures and every
//! other view still see the objects. `KJK_ENTITY_CULL=off` turns this off.
//! `KJK_ENTITY_CULL=count` keeps every object drawn but still counts the
//! objects that would be left out. Either way the counts go into the dump
//! as `entity_cull`.
//!
//! An object is the topmost entity above a mesh below the scene's root. Its
//! box is the union of the boxes of its meshes that the camera sees. The
//! object stands in every room whose model's bounds come within `MARGIN_M`
//! of that box (`Culling::rooms_meeting`). It is left out when it stands in
//! at least one room and every one of those rooms is hidden. An object that
//! stands in no room (outside every room, or only in a sky) is always
//! drawn, and so is the player's own character. A motion proxy
//! (`motion_proxy`) belongs to the object of the mesh it stands for.
//!
//! Some meshes have no box. A particle spray that never frustum-culls
//! (weather, scripted effects) keeps its particles in a buffer, so Bevy
//! never gives its mesh a box. Such a mesh does not count towards its
//! object's box, and an object with no mesh that has a box is always
//! drawn. A mesh that is not under the scene's root at all, such as the
//! empty refraction batch that keeps Force Speed's screen copy alive, is
//! always drawn too.
//!
//! The rooms an object stands in are kept from frame to frame. They are
//! found again only when a corner of the object's box has moved more than
//! `MOVE_M` from where it was when they were found. To make up for that
//! movement, the rooms are found with a margin of `MARGIN_M + MOVE_M`.
use std::any::TypeId;
use std::sync::OnceLock;
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{VisibilitySystems, VisibleEntities};
use bevy::ecs::entity::Entities;
use bevy::ecs::system::SystemParam;
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use console::DumpFacts;
use crate::grass::GrassOf;
use crate::motion_proxy::MotionProxy;
use crate::play_view::OwnBody;
use crate::scene::{
    Culling, FlyCamera, RoomOf, SceneContent, SceneModel, SceneRoot, game_to_bevy,
};
use crate::sky_box::SkyBox;
/// How far (metres) from a room's bounds an object still counts as
/// standing in that room. An object against a wall or in a doorway then
/// counts as standing in both rooms.
pub(crate) const MARGIN_M: f32 = 0.5;
/// How far (metres) a corner of an object's box may move before the rooms
/// it stands in are found again.
const MOVE_M: f32 = 0.5;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Off,
    Count,
    Prune,
}
fn mode() -> Mode {
    todo!()
}
pub struct EntityCullPlugin;
impl Plugin for EntityCullPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
/// The draws counted since the scene began, summed over its frames.
#[derive(Resource, Default)]
struct Tally {
    frames: u64,
    /// Meshes of the rooms' own models and of their grass.
    room_draws: u64,
    /// Meshes of every other object: placeables, doors, creatures, effects.
    entity_draws: u64,
    /// Those of `entity_draws` whose object stands only in hidden rooms.
    hidden_draws: u64,
    /// The most hidden draws in one frame, and that frame's entity draws.
    peak: (u32, u32),
}
/// What a visible mesh belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Owner {
    Room,
    Object(Entity),
    /// Not under the scene's root, so never left out.
    Outside,
}
/// The entities whose meshes belong to the rooms: rooms' models and grass.
type RoomParts = Or<(With<RoomOf>, With<GrassOf>)>;
/// What finds the owner of a mesh (`Owners::of`).
#[derive(SystemParam)]
struct Owners<'w, 's> {
    parents: Query<'w, 's, &'static ChildOf>,
    rooms: Query<'w, 's, (), RoomParts>,
    skies: Query<'w, 's, (), With<SkyBox>>,
    roots: Query<'w, 's, (), With<SceneRoot>>,
}
impl Owners<'_, '_> {
    /// Walks up from `entity` to the scene's root. A mesh under a room's
    /// model or a grass patch belongs to the rooms. A sky box or a mesh that
    /// never reaches the scene's root belongs to nothing (`Owner::Outside`).
    /// Any other mesh belongs to the topmost entity below the scene's root.
    fn of(&self, mut entity: Entity) -> Owner {
        todo!()
    }
}
/// Whether `current` extended more than `move_m` past `found_for` on any axis.
/// Shrinking strictly inside `found_for` (e.g. when sibling meshes are
/// frustum-culled as the camera turns) does NOT trigger a recompute, preventing
/// partially visible multi-mesh objects from popping out.
fn expanded_beyond(found_for: (Vec3, Vec3), current: (Vec3, Vec3), move_m: f32) -> bool {
    todo!()
}
/// Whether an object that stands in the rooms `meeting` stands only in
/// hidden ones. An object in no room is never hidden.
fn only_hidden(meeting: &[usize], shows: impl Fn(usize) -> bool) -> bool {
    todo!()
}
fn abs(m: Mat3) -> Mat3 {
    todo!()
}
/// A mesh's box in game space: its own box placed by its transform.
/// `to_game` turns Bevy's axes into the game's; `abs_to_game` is `abs(to_game)`.
fn game_box(
    to_game: Mat3,
    abs_to_game: Mat3,
    global: &GlobalTransform,
    aabb: &Aabb,
) -> (Vec3, Vec3) {
    todo!()
}
/// The rooms an object stands in, and the box they were found for.
#[derive(Default)]
struct Membership {
    found_for: Option<(Vec3, Vec3)>,
    rooms: Vec<usize>,
}
/// One frame's object: the box of its meshes that have one, and how many
/// meshes it draws.
type Seen = (Option<(Vec3, Vec3)>, u32);
/// Adds one of an object's meshes to what the frame has seen of it. A mesh
/// with no box (`mesh_box` is `None`) is counted but leaves the box alone.
fn add_mesh((bounds, count): &mut Seen, mesh_box: Option<(Vec3, Vec3)>) {
    todo!()
}
/// Marker additions that change whether an entity belongs to a room or sky.
type AddedMarkers = Or<(Added<RoomOf>, Added<GrassOf>, Added<SkyBox>)>;
/// Hierarchy-change signals that invalidate the per-mesh `Owner` cache.
#[derive(SystemParam)]
struct HierarchyChanges<'w, 's> {
    parents: Query<'w, 's, (), Changed<ChildOf>>,
    markers: Query<'w, 's, (), AddedMarkers>,
}
impl HierarchyChanges<'_, '_> {
    fn any(&self) -> bool {
        todo!()
    }
}
#[allow(clippy::too_many_arguments)]
fn cull(
    scene: Option<Res<SceneContent>>,
    culling: Res<Culling>,
    entities: &Entities,
    mut cameras: Query<(&mut VisibleEntities, &GlobalTransform), With<FlyCamera>>,
    meshes: Query<(&GlobalTransform, Option<&Aabb>, Option<&MotionProxy>)>,
    owners_of: Owners,
    changes: HierarchyChanges,
    (models, own): (Query<&SceneModel>, Option<Res<OwnBody>>),
    mut tally: ResMut<Tally>,
    mut facts: ResMut<DumpFacts>,
    mut memberships: Local<HashMap<Entity, Membership>>,
    mut owner_cache: Local<HashMap<Entity, Owner>>,
    mut seen: Local<HashMap<Entity, Seen>>,
    mut owners: Local<Vec<Owner>>,
    mut hidden: Local<HashSet<Entity>>,
) {
    todo!()
}
#[cfg(feature = "probes")]
pub fn probes() -> sim::probe::Checks {
    todo!()
}
/// A mesh two levels under an object belongs to that object, a mesh under
/// a room's model belongs to the rooms, and a sky box or mesh outside the
/// scene's root belongs to nothing.
#[cfg(feature = "probes")]
fn owner_probe() -> Result<String, String> {
    todo!()
}
