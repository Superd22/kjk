//! Checks of the rooms the camera is in for the room culling, on rooms
//! made here (no install): over a floor, against the wall between two
//! rooms, inside a sky's bounds only, outside every room, and with the
//! controlled character in another room than the camera.
//!
//! A second set of checks runs the pass that picks the rooms again on the
//! frame a camera cuts to a new view (`cull_rooms_at_cut`), in a headless
//! app with no install.
use bevy::camera::visibility::VisibilitySystems;
use bevy::prelude::*;
use bevy::transform::{TransformPlugin, TransformSystems};
use super::{Culling, FlyCamera, RoomOf, SceneContent, add_cut_culling, game_to_bevy};
use crate::probe_kit::{Checks, check};
use crate::room_queries::is_cut;
use crate::viewer::{LoadedScene, RoomView};
/// The checks, for `camera_rooms` in the approved tests.
pub fn probes() -> Checks {
    todo!()
}
/// The checks of the rooms picked on the frame of a camera cut, for
/// `camera_cut_rooms` in the approved tests.
pub fn cut_probes() -> Checks {
    todo!()
}
/// Room a's VIS lists b, b's lists a and c, and c's lists b. Each room has
/// a floor from 1 m to 9 m across its 10 m width in x (a 1 m strip under
/// each wall has no walkable floor) and spans 0 to 4 m in z. Room d is a
/// sky with no floor whose bounds hold the whole area.
fn rooms() -> (Vec<RoomView>, Culling) {
    todo!()
}
/// The rooms that show to an eye at `eye`, without fog, from the rooms
/// `culling` remembers the controlled character in.
fn shown(rooms: &[RoomView], culling: &Culling, eye: Vec3) -> Vec<usize> {
    todo!()
}
/// An eye 1.6 m over room a's floor is in a. Rooms a and b show, and the
/// sky d, but not c, which only b sees.
fn over_a_floor() -> Result<String, String> {
    todo!()
}
/// An eye against the wall between rooms b and c, 0.2 m short of it on b's
/// side, has no floor under it. It is in b and in c, whose bounds it is
/// within 0.5 m of. Every room shows, because b sees a. An eye against
/// room a's far wall, over no floor, is in a only, and c stays hidden.
fn against_a_wall() -> Result<String, String> {
    todo!()
}
/// An eye 50 m above the area is within only the sky's bounds. The sky
/// has no floor and does not count, so the eye is in no room and every
/// room shows.
fn inside_a_sky_only() -> Result<String, String> {
    todo!()
}
/// An eye outside every room's floor and bounds, sky included, is in no
/// room, and every room shows.
fn outside_every_room() -> Result<String, String> {
    todo!()
}
/// The controlled character stands in room c, whose VIS lists only b. The
/// camera is 4 m away over room a's floor, and a lists only b. Rooms a, b
/// and the sky d show from the camera alone, but c would be missing around
/// the controlled character. With the controlled character's room counted,
/// c shows too. After the controlled character steps off every floor, c
/// still shows, because its room is kept. A camera outside every room still
/// shows all four rooms.
fn controlled_in_another_room() -> Result<String, String> {
    todo!()
}
/// Where the stand-in for a conversation's camera puts the camera's eye in
/// `PostUpdate`, in game space. `None` leaves the camera where it is.
#[derive(Resource, Default)]
struct PlaceEye(Option<Vec3>);
/// The rooms that show, by index, as the propagation of the rooms'
/// visibility to their meshes reads them.
#[derive(Resource, Default)]
struct SeenRooms(Vec<usize>);
/// A camera transform in Bevy space for an eye at `eye` in game space.
fn eye_at(eye: Vec3) -> Transform {
    todo!()
}
/// Stands in for `play_view::draw`, which places a conversation's camera
/// in `PostUpdate`, before the transforms are propagated.
fn place_eye(place: Res<PlaceEye>, mut cameras: Query<&mut Transform, With<FlyCamera>>) {
    todo!()
}
/// Reads which rooms show at the point where Bevy propagates the rooms'
/// visibility to their meshes.
fn see_rooms(rooms: Query<(&RoomOf, &Visibility)>, mut seen: ResMut<SeenRooms>) {
    todo!()
}
/// A headless app with the rooms of `rooms()` and the cut pass in its
/// place. The rooms are already picked for an eye at `start` (game space),
/// as `cull_rooms` leaves them in `Update`. A stand-in for a
/// conversation's camera moves the eye to where `PlaceEye` says.
fn cut_app(start: Vec3) -> App {
    todo!()
}
/// Runs one frame of `app` with the camera's eye moved to `eye` (game
/// space) in `PostUpdate`. Returns the rooms that showed on that frame.
fn frame_with_eye(app: &mut App, eye: Option<Vec3>) -> Vec<usize> {
    todo!()
}
/// A move of 1.2 metres or a turn of 0.3 radians between two frames is a
/// cut. A move of 0.8 metres or a turn of 0.1 radians is not.
fn cut_thresholds() -> Result<String, String> {
    todo!()
}
/// The camera's eye stands over room a's floor, where rooms a and b and the
/// sky d show. A frame with no move keeps those rooms. A conversation then
/// places the camera over room c's floor, 20 metres away, in `PostUpdate`.
/// On that same frame rooms b, c and d show, and a is hidden.
fn cut_picks_on_the_same_frame() -> Result<String, String> {
    todo!()
}
/// The camera's eye stands over room a's floor, 0.1 metres short of the
/// floor's edge, where rooms a and b and the sky d show. It moves 0.8
/// metres, to 0.3 metres short of the wall between rooms a and b. No floor
/// lies under it there, and it is within 0.5 metres of room b's bounds, so
/// it is in rooms a and b. Picked anew from there, every room would show.
/// A move under 1 metre is no cut, so the cut pass leaves the rooms as they
/// were. The next frame's `cull_rooms` picks them as usual.
fn small_move_keeps_the_rooms() -> Result<String, String> {
    todo!()
}
