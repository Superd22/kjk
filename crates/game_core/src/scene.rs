//! What a run draws: nothing, one model, or a module's rooms. Owns the
//! camera (placed by the scene, by `camera` commands, and in a window by the
//! fly controls) and turns the scene's models into Bevy meshes.
//!
//! Everything stays in the game's space (Z up) under one root turned into
//! Bevy's (Y up).
#[cfg(feature = "probes")]
pub mod camera_room_probes;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU32, Ordering};
use asset_odyssey::model::Matrix;
use asset_odyssey::texture::{Encoding, TextureFacts, TextureIr};
use bevy::asset::RenderAssetUsages;
use bevy::camera::{CameraOutputMode, ClearColorConfig, CompositingSpace, RenderTarget};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::image::{
    CompressedImageFormatSupport, CompressedImageFormats, ImageAddressMode,
    ImageFilterMode, ImageSampler, ImageSamplerDescriptor,
};
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::light::cluster::{ClusterConfig, GlobalClusterSettings};
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::render_resource::{
    BlendState, Extent3d, TextureDimension, TextureFormat, TextureUsages,
    TextureViewDescriptor, TextureViewDimension,
};
use bevy::render::renderer::RenderDevice;
use bevy::render::storage::ShaderBuffer;
use bevy::render::view::{
    NoIndirectDrawing, ResolveCompositingSpaces, ResolvedCompositingSpace,
    prepare_view_targets,
};
use bevy::render::{Render, RenderApp, RenderSystems};
use console::{AnimationTime, CameraPose, CameraRequest, CaptureTarget, DumpFacts};
use crate::material::{
    self, AreaLight, GpuLight, LightList, Lighting, MAX_LIGHTS, OdysseyMaterial,
    OdysseyMaterialPlugin, Surface,
};
use crate::quad_list::{QuadList, Quads};
use crate::transforms::Transforms;
use crate::viewer::{LoadedScene, Placed, RoomView};
/// How far from 1 a skinned vertex's weights may add up and still count as
/// whole. A vertex whose weights do not add up is drawn pulled towards the
/// world's origin, outside any box its model's size can give it.
const WHOLE_WEIGHT: f32 = 0.01;
/// The frame size of a headless run unless `--size` says otherwise.
pub const HEADLESS_SIZE: (u32, u32) = (1280, 720);
/// The viewer's vertical field of view until a `camera` command sets one:
/// the camera styles' first.
const FOV_DEGREES: f32 = crate::viewer::DEFAULT_VIEW_ANGLE;
/// Eye height above the entry point, metres.
const EYE_HEIGHT: f32 = crate::cast::HEAD_M;
/// The scene camera's near clip plane (metres); its far one is Bevy's.
const NEAR_M: f32 = 0.05;
#[derive(Resource)]
pub struct Headless(pub bool);
/// The headless frame size (width, height).
#[derive(Resource)]
pub struct FrameSize(pub u32, pub u32);
#[derive(Resource)]
pub struct SceneContent(pub Box<LoadedScene>);
/// The camera's direction in game space, kept so the fly controls and
/// `camera` commands agree on it.
#[derive(Component)]
pub struct FlyCamera {
    pub(crate) yaw: f32,
    pub(crate) pitch: f32,
}
/// A module room's root entity: index into `LoadedScene::rooms`.
#[derive(Component)]
pub(crate) struct RoomOf(pub(crate) usize);
/// A placed model's root: its index in `LoadedScene::models` and its node
/// entities (in the model's node order), for systems that pose it live.
#[derive(Component)]
pub struct SceneModel {
    pub index: usize,
    pub nodes: Vec<Entity>,
}
/// How far outside a room's model (metres) the camera's eye may be and
/// still count as in that room when no walkable floor lies under it
/// (`Culling::eye_rooms`). A camera stopped against a wall can sit a
/// little past the wall's face.
const EYE_ROOM_MARGIN: f32 = 0.5;
/// What the room culling knows: each room's bounds (game space), from the
/// scene's spawn, and which rooms show.
#[derive(Resource, Default)]
pub(crate) struct Culling {
    /// Each room's model's corners, lowest and highest; `None` without one.
    bounds: Vec<Option<(Vec3, Vec3)>>,
    shown: Vec<bool>,
    /// The rooms the VIS and the fog pick, before the occlusion queries
    /// (`room_queries`) leave out those hidden behind walls.
    picked: Vec<bool>,
    /// Where the camera stood (its place and turn, in Bevy's space) when
    /// the rooms were last picked, by `cull_rooms` or by
    /// `cull_rooms_at_cut`. `None` before the first pick.
    picked_at: Option<(Vec3, Quat)>,
    /// The room the controlled character (the one the local seat's body
    /// is) last stood in. It stays when that character steps off every
    /// floor, as the original keeps its last room.
    controlled_room: Option<usize>,
    /// What the rooms give a fight's light (its room, the rooms it does
    /// not reach), worked out when the scene is spawned.
    pub(crate) fight: crate::fight_rooms::FightRooms,
}
/// Whether two boxes, each its lowest and highest corner, come within
/// `margin` of each other on every axis.
pub(crate) fn boxes_meet(
    (low, high): (Vec3, Vec3),
    (other_low, other_high): (Vec3, Vec3),
    margin: f32,
) -> bool {
    todo!()
}
impl Culling {
    /// The box (game space) that holds every room of `rooms` but those
    /// that are only seen (a sky, whose bounds can hold the whole area);
    /// `None` without such a room.
    pub(crate) fn area(&self, rooms: &[RoomView]) -> Option<(Vec3, Vec3)> {
        todo!()
    }
    /// Whether room `room` shows now; every room before the first check.
    pub(crate) fn shows(&self, room: usize) -> bool {
        todo!()
    }
    pub(crate) fn shown(&self) -> &[bool] {
        todo!()
    }
    /// Puts in `out` the rooms whose model's bounds, grown by `margin`
    /// metres, meet the box from `low` to `high` (game space). A room that
    /// is only seen (a sky) is left out, because its bounds can hold the
    /// whole area. `out` stays empty for a box that meets no room.
    pub(crate) fn rooms_meeting(
        &self,
        rooms: &[RoomView],
        (low, high): (Vec3, Vec3),
        margin: f32,
        out: &mut Vec<usize>,
    ) {
        todo!()
    }
    /// The rooms the camera's eye at `eye` (game space) is in. Over a
    /// walkable floor it is the room of the topmost floor under `eye`
    /// (`room_at_z`). The third-person camera often stops against a wall,
    /// where no walkable floor lies under it. It is then in every room with
    /// a floor whose model's bounds, grown by `EYE_ROOM_MARGIN`, hold it,
    /// so a camera inside the wall between two rooms is in both. A room
    /// that is only seen (a sky) does not count, because its bounds can
    /// hold the whole area. A room whose walkmesh did not read counts.
    /// Outside every room it is in none (`None`), and then every room
    /// shows.
    fn eye_rooms(&self, rooms: &[RoomView], eye: Vec3) -> Option<Vec<usize>> {
        todo!()
    }
    /// Remembers the room the controlled character stands in, `room` of
    /// `count` rooms. A controlled character off every floor (`None`) or a
    /// room past the scene's last one (left over from the scene before)
    /// changes nothing. Returns whether the remembered room changed.
    fn see_controlled(&mut self, room: Option<usize>, count: usize) -> bool {
        todo!()
    }
    /// The rooms whose lists decide what shows: the rooms the camera is in
    /// (`eye_rooms`, `camera`) and the room the controlled character last
    /// stood in. The original picks the room from the controlled character
    /// alone. The camera here can stand further away, in a room that the
    /// controlled character's room does not list, so the camera's room
    /// counts too. The controlled character's room always counts, so a
    /// camera in a neighbouring room never hides what the controlled
    /// character's room lists. A camera in no room (a cutscene or a free
    /// camera) gives `None`, and then every room shows.
    fn shown_from(&self, camera: Option<Vec<usize>>) -> Option<Vec<usize>> {
        todo!()
    }
    /// Whether room `room` shows to an eye at `eye` (game space) standing
    /// in the rooms `here` (`shown_from`). The rooms linked with any room of
    /// `here` show (`fight_rooms::linked`). That covers the rooms either
    /// VIS lists and the rooms that are only seen, such as the Ebon Hawk's
    /// space outside its cockpit (003eboq). In an area with fog, any room some part of
    /// which is nearer the eye than `fog_far` also shows, because the fog
    /// would not yet hide it all (Q-0305). K1 draws only the VIS's rooms, so
    /// a room its designers thought the bar hid shows the fog colour through
    /// an archway. Without fog only the linked rooms show. Every room would
    /// pass the fog's test there, and the rooms behind walls would cost a
    /// full shading of each fragment they cover. In no room all rooms
    /// show.
    fn room_visible(
        &self,
        rooms: &[RoomView],
        here: Option<&[usize]>,
        eye: Vec3,
        fog_far: f32,
        room: usize,
    ) -> bool {
        todo!()
    }
    /// Which of `rooms` show to an eye at `eye` (game space), one flag per
    /// room, before the occlusion queries. `here` holds the rooms whose
    /// lists decide what shows (`shown_from`). The fog ends `fog_far`
    /// metres from the eye, or never in an area without fog
    /// (`room_visible`).
    fn pick(
        &self,
        rooms: &[RoomView],
        here: Option<&[usize]>,
        eye: Vec3,
        fog_far: f32,
    ) -> Vec<bool> {
        todo!()
    }
}
/// The names of the rooms `current` of `rooms`, joined by a plus. Off every
/// floor the camera can be in two rooms at once, and then both are named.
/// `None` when the camera is in no room.
fn room_names(rooms: &[RoomView], current: Option<&[usize]>) -> Option<String> {
    todo!()
}
/// Logs the line a change of the picked rooms writes, such as
/// "room m01aa_07a: 12 of 15 rooms visible". `name` is the camera's room or
/// rooms (`room_names`), and `picked` holds one flag per room. When `cut`
/// is set, the rooms were picked on the frame of a camera cut
/// (`cull_rooms_at_cut`), and the line ends with "after a camera cut".
fn log_picked(name: Option<&str>, picked: &[bool], cut: bool) {
    todo!()
}
/// The tag a mesh of room `room` carries. It is the room's index plus 1,
/// so a mesh with no tag (0) is in no room (`odyssey.wesl` `mesh_room`).
fn room_tag(room: usize) -> bevy::mesh::MeshTag {
    todo!()
}
/// The `MeshTag` of a mesh of model `model`, a character's or a
/// placeable's: the model with `shadows::OWNER_TAG` set. Its own capsules
/// or box cast no shadow on it (`odyssey.wesl`'s `near_casters`).
fn owner_tag(model: usize) -> bevy::mesh::MeshTag {
    todo!()
}
pub fn span(points: impl IntoIterator<Item = Vec3>) -> Option<(Vec3, Vec3)> {
    todo!()
}
/// The corners of a placed model's meshes, lowest and highest (game space).
fn model_bounds(placed: &crate::viewer::Placed) -> Option<(Vec3, Vec3)> {
    todo!()
}
/// The bounds of each room of `loaded` (game space).
pub(crate) fn room_bounds(
    loaded: &crate::viewer::LoadedScene,
) -> Vec<Option<(Vec3, Vec3)>> {
    todo!()
}
/// The model's corners in its own frame, before it is placed: the lowest
/// and the highest of its meshes' vertices at rest.
pub fn local_bounds(placed: &crate::viewer::Placed) -> Option<(Vec3, Vec3)> {
    todo!()
}
/// The triangles of a model's meshes in its own frame, before it is
/// placed, at rest. A face naming a vertex its mesh does not have is left
/// out.
pub fn local_triangles(ir: &asset_odyssey::model::ModelIr) -> Vec<[Vec3; 3]> {
    todo!()
}
/// The room the controlled character stands in (`room_at` under its
/// feet), found each frame; `None` off every floor.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct ControlledRoom(pub Option<usize>);
/// Where the controlled character stands (game space, metres): its feet
/// as the sim presents them, else (the viewers, no sim) on the floor
/// under the camera (the eye height under it off every floor).
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub(crate) struct ControlledAt(pub Option<Vec3>);
/// What a scene spawned at its top level: despawned (with everything
/// under it) when the next scene replaces it.
#[derive(Component)]
pub(crate) struct SceneEntity;
/// The scene's root, game space (metres, +Z up) turned to Bevy's: models
/// placed in the world hang from it.
#[derive(Component)]
pub struct SceneRoot;
pub struct ScenePlugin;
/// Where the lights the materials read are picked for the camera.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct LightsPicked;
/// Where the blades are drawn: after the transforms, before the meshes'
/// changes are sent on.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct BladesDrawn;
/// Where the rooms the camera sees are picked (`Culling`).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct RoomsCulled;
impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
    fn finish(&self, app: &mut App) {
        todo!()
    }
}
/// The game's Z-up space to Bevy's Y-up: game +Z becomes +Y and game +Y
/// becomes -Z (Bevy's forward).
pub fn game_to_bevy() -> Quat {
    todo!()
}
pub fn to_mat4(m: &Matrix) -> Mat4 {
    todo!()
}
/// A camera transform in Bevy space from a game-space pose.
pub(crate) fn camera_transform(pose: &CameraPose) -> Transform {
    todo!()
}
/// Where a placed model's root sits in game space: its offset, turned by
/// its facing, then its attachment (a head's `headhook`).
pub fn placement(placed: &Placed) -> Mat4 {
    todo!()
}
/// Where a mesh of `placed` is kept. A skinned mesh stays in main memory
/// too: a cut reads it (`severing`), and so do a body's marks
/// (`body_marks`), a head's too. Every other mesh is kept only where it is
/// drawn.
pub(crate) fn mesh_usage(
    placed: &Placed,
    part: &asset_odyssey::model::MeshIr,
    creature: bool,
) -> RenderAssetUsages {
    todo!()
}
/// The pose that frames a lone model: from its front (models face the
/// game's +Y), a little to the side and above, far enough to fit it.
/// The game-space box `models`' meshes fill at rest; `None` for none.
pub(crate) fn bounds(models: &[Placed]) -> Option<(Vec3, Vec3)> {
    todo!()
}
/// The same, of the meshes `keep` keeps.
pub(crate) fn bounds_where<'a>(
    models: impl IntoIterator<Item = &'a Placed>,
    keep: impl Fn(&asset_odyssey::model::MeshIr) -> bool,
) -> Option<(Vec3, Vec3)> {
    todo!()
}
fn framing(scene: &LoadedScene) -> CameraPose {
    todo!()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CameraPipelineKey {
    hdr: bool,
    msaa: u32,
    motion: bool,
    ao_level: u8,
    depth_full: bool,
    normals: bool,
    enhanced: bool,
    bloom: bool,
    legacy_blend: bool,
    decode_before_bloom: bool,
    classic_dlss_guard: bool,
    ssr: u8,
    volumetrics: bool,
    exposure: bool,
    rt_direct: bool,
    rt_gi: bool,
    fitted_in_shaders: bool,
}
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct SceneCameraFeatures<'w> {
    temporal: Res<'w, crate::temporal::Temporal>,
    display: Option<Res<'w, crate::display::Display>>,
    lighting: Option<Res<'w, crate::rolloff::LightingMode>>,
    visual: Option<Res<'w, crate::visual_settings::VisualSettings>>,
    ao: Res<'w, crate::ambient_occlusion::AmbientOcclusion>,
    ao_supported: Res<'w, crate::ambient_occlusion::Supported>,
    forced: Res<'w, crate::prepasses::Forced>,
    load_check: Res<'w, crate::prepasses::LoadCheck>,
    ray_queries: Option<Res<'w, crate::ray_structures::RayQueries>>,
    scene: Option<Res<'w, SceneContent>>,
}
struct DerivedCameraFlags {
    msaa: Msaa,
    hdr: bool,
    dlss: bool,
    fsr: bool,
    enhanced: bool,
    visual: crate::visual_settings::VisualSettings,
    ao_level: Option<bevy::pbr::ScreenSpaceAmbientOcclusionQualityLevel>,
    depth_needed: bool,
    normals: bool,
    motion: bool,
    ssr_on: bool,
    vol_on: bool,
    exposure_on: bool,
    rt_direct_on: bool,
    rt_gi_on: bool,
    legacy_blend: bool,
    decode_before_bloom: bool,
    classic_dlss_guard: bool,
}
impl SceneCameraFeatures<'_> {
    /// Whether the cameras upscale with DLSS or FSR, or FSR is starting. FSR
    /// keeps one history for every camera, so a second camera that draws
    /// beside the scene's would show in the scene's frames. DLSS makes a
    /// context for each camera, which takes time and memory.
    pub(crate) fn vendor_upscaler(&self) -> bool {
        todo!()
    }
    fn derive(&self) -> DerivedCameraFlags {
        todo!()
    }
    /// Key of the camera configuration that affects render pipeline specialization.
    pub(crate) fn pipeline_key(&self) -> CameraPipelineKey {
        todo!()
    }
}
/// Attaches the active temporal, HDR, AO, prepass, and Phase 1–6 pass
/// components to a newly spawned 3D scene camera so render frame 1 already
/// compiles the real scene and pass pipelines without multi-frame convergence.
pub(crate) fn attach_camera_features(
    camera: &mut EntityCommands,
    features: &SceneCameraFeatures,
) {
    todo!()
}
/// Applies `attach_camera_features` to `entity` directly on `world`.
pub(crate) fn attach_camera_features_world(world: &mut World, entity: Entity) {
    todo!()
}
fn spawn_camera(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    headless: Res<Headless>,
    size: Res<FrameSize>,
    scene: Option<Res<SceneContent>>,
    features: SceneCameraFeatures,
) {
    todo!()
}
/// The menu's camera given way to `scene`'s, drawing into what it drew
/// into (a session started from the menu).
pub(crate) fn replace_camera(world: &mut World, scene: &LoadedScene) {
    todo!()
}
/// A scene's camera, at its entry (or framing it all).
fn scene_camera(scene: &LoadedScene) -> impl Bundle {
    let pose = match scene.entry {
        Some((position, direction)) => {
            CameraPose {
                position: [position[0], position[1], position[2] + EYE_HEIGHT],
                yaw: direction[1].atan2(direction[0]).to_degrees(),
                pitch: -5.0,
                fov: None,
            }
        }
        None => framing(scene),
    };
    (
        camera_view(),
        camera_transform(&pose),
        FlyCamera {
            yaw: pose.yaw,
            pitch: pose.pitch,
        },
    )
}
/// What a scene's camera sees with, which every pipeline it draws with
/// depends on (`warmup::prewarm` makes one the same). Heat haze, glow
/// shells, refraction, speed blur, ring distortion and the modern water read
/// the transmission texture, which Bevy binds only for a camera with
/// `ScreenSpaceTransmission`.
pub(crate) fn camera_view() -> impl Bundle {
    (
        Camera3d::default(),
        bevy::pbr::ScreenSpaceTransmission::default(),
        crate::heat_haze::KeepTransmission,
        encoded_view(),
        Projection::Perspective(PerspectiveProjection {
            fov: FOV_DEGREES.to_radians(),
            ..view_clip()
        }),
    )
}
/// The scene camera's clip planes (`NEAR_M`, and the area's far plane), which
/// a view that set its own (a minigame's) puts back when it gives the
/// camera up.
pub(crate) fn view_clip() -> PerspectiveProjection {
    todo!()
}
/// The loaded area's far plane, in metres: Bevy's 1,000 m, unless the
/// area's look file sets its own (`look_file::Look::view_far`).
static AREA_FAR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(
    1000.0_f32.to_bits(),
);
/// Gives the scene cameras the new area's far plane. A look file's sky may
/// stand farther than 1,000 m, such as the Refugee Landing Pad's sky dome
/// at about 1,105 m.
fn area_far_plane(
    scene: Res<SceneContent>,
    mut cameras: Query<&mut Projection, crate::lifecycle_view::SceneCamera>,
) {
    todo!()
}
/// How every camera drawing onto the world's target draws: blending in
/// the stored (gamma-encoded) values, as the games' fixed-function
/// hardware blended in its framebuffer, with no tonemapping or dithering.
/// The main texture keeps encoded values and the shaders output them; Bevy
/// decodes once on the way to the window or the frame's sRGB image, which
/// stores them back unchanged. The texture is `Rgba8Unorm`. Under DLSS and
/// under the options' Enhanced lighting it is `Rgba16Float`, and its
/// values are still encoded (`temporal`, `rolloff`). The cameras on a target share
/// the world's main texture only while they agree on this.
pub(crate) fn encoded_view() -> impl Bundle {
    (Tonemapping::None, DebandDither::Disabled, CompositingSpace::Srgb, EncodedView)
}
/// On a camera made by `encoded_view`.
///
/// Bevy 0.20 accepts `CompositingSpace::Srgb` only on a `Camera2d` and its
/// stack. On a `Camera3d` it still gives the view its `Rgba8Unorm` texture,
/// but it resolves the view's space to linear. Bevy would then clear the
/// texture with linear values and copy it to the window without decoding it,
/// so every encoded value would be encoded a second time.
/// `keep_encoded_views` resolves these views to sRGB again after Bevy.
#[derive(Component, ExtractComponent, Clone, Copy)]
#[extract_app(bevy::render::RenderApp)]
pub(crate) struct EncodedView;
/// Puts back the sRGB space of every view made by `encoded_view`, after Bevy
/// resolved it to linear. The clear and the final copy to the window read it.
fn keep_encoded_views(
    mut views: Query<&mut ResolvedCompositingSpace, With<EncodedView>>,
) {
    todo!()
}
/// A camera drawing over the world on its target, at `order` (the fade,
/// the loading screen, the HUD, the screens, a movie): it does not clear,
/// and its frame replaces what the cameras before it left on the target.
/// They share the world's main texture (`encoded_view`), so each one's
/// frame already holds theirs; Bevy would blend it over their copy by the
/// world's alpha instead, and wherever the world wrote less than one (a
/// textured creature's alpha, a blended surface) the frame as it stood
/// before this camera drew (no bars, no fade) showed through.
pub(crate) fn over_world(order: isize) -> Camera {
    todo!()
}
/// What a `StandardMaterial` must be given to show `color` on the
/// world's encoded target: Bevy's shaders output linear values, which the
/// target stores as they are, so `color`'s encoded values go in as linear.
pub(crate) fn stored(color: Color) -> Color {
    todo!()
}
fn apply_camera_request(
    mut request: ResMut<CameraRequest>,
    mut cameras: Query<(&mut Transform, &mut FlyCamera, &mut Projection)>,
) {
    todo!()
}
/// How the fly controls take the keys and the mouse, where a program sets
/// it (the level editor). Without it, W, A, S, D, Q and E always fly and the
/// right mouse button looks.
#[derive(Resource, Default)]
pub struct FlyControls {
    /// The keys fly only while the right mouse button is held, as in a
    /// scene editor's viewport: the same keys pick tools otherwise.
    pub keys_need_look: bool,
    /// Nothing moves the camera: a text field has the keys, or the pointer
    /// is over a panel.
    pub paused: bool,
    /// The keys that fly, as the program sets them (the level editor's
    /// keys file). Without them, W, A, S, D, Q and E fly and Shift flies
    /// faster.
    pub keys: Option<FlyKeys>,
}
/// The keys that fly the camera: each direction's, and those that fly
/// faster while held.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FlyKeys {
    pub forward: Vec<KeyCode>,
    pub back: Vec<KeyCode>,
    pub left: Vec<KeyCode>,
    pub right: Vec<KeyCode>,
    pub down: Vec<KeyCode>,
    pub up: Vec<KeyCode>,
    pub faster: Vec<KeyCode>,
}
impl FlyKeys {
    /// W, A, S, D, Q and E, and Shift to fly faster.
    fn standard() -> FlyKeys {
        todo!()
    }
}
/// The way a free camera looking along `yaw` and `pitch` (degrees, the
/// pitch above the level) flies forward, and the way to its right, which
/// stays level (game space).
pub(crate) fn fly_axes(yaw: f32, pitch: f32) -> (Vec3, Vec3) {
    todo!()
}
type FlyCameraOwners<'w> = (
    Option<Res<'w, crate::play_view::View>>,
    Option<Res<'w, crate::photo_mode::PhotoMode>>,
    Option<Res<'w, crate::minigame_view::MinigameView>>,
);
/// WASD to move, Q/E down and up, Shift faster, right mouse button to look.
/// In walk mode (`walk`) the mouse also looks while the game holds the
/// cursor, and nothing moves while a screen is open (a bug report's box
/// takes typing).
pub(crate) fn fly(
    (time, controls): (Res<Time>, Option<Res<FlyControls>>),
    keys: Option<Res<ButtonInput<KeyCode>>>,
    buttons: Option<Res<ButtonInput<MouseButton>>>,
    motion: Option<Res<AccumulatedMouseMotion>>,
    (
        screens,
        windows,
    ): (
        Option<Res<crate::ui_view::UiOpen>>,
        Query<&bevy::window::CursorOptions, With<bevy::window::PrimaryWindow>>,
    ),
    (play, photo, minigame): FlyCameraOwners<'_>,
    mut cameras: Query<(&mut Transform, &mut FlyCamera)>,
) {
    todo!()
}
/// Whether the GPU samples BC formats, so DXT textures upload as their
/// blocks (set once the render device is up; until then, and without it,
/// they are decoded to RGBA8).
static BLOCKS_ON_GPU: AtomicBool = AtomicBool::new(false);
/// The longest side of a texture the GPU takes, in texels. It is set once
/// the render device is up. Until then it is wgpu's default limit, which
/// the GPUs the game runs on meet.
static TEXTURE_SIDE: AtomicU32 = AtomicU32::new(8192);
/// The longest side of a texture the GPU takes (`TEXTURE_SIDE`).
pub(crate) fn texture_side() -> u32 {
    todo!()
}
/// `texture` reduced to fit the GPU (`TextureIr::within`). `None` when it
/// fits as it is. The first time a texture `name` (or, without one, a size)
/// is reduced, a warning says so.
pub(crate) fn fit_to_gpu(texture: &TextureIr, name: Option<&str>) -> Option<TextureIr> {
    todo!()
}
/// The anisotropic filtering every texture uploaded from now on samples
/// with (the options' Anisotropic Filtering, `Settings::anisotropy`). A
/// texture keeps the filtering it was uploaded with, so a change applies
/// when the next area uploads its textures.
static ANISOTROPY: AtomicU16 = AtomicU16::new(16);
/// Sets the anisotropic filtering of textures uploaded from now on: 1
/// (off), 2, 4, 8 or 16.
pub(crate) fn set_anisotropy(samples: u16) {
    todo!()
}
/// `texture` for any material: a DXT1 with holes is decoded (its holes
/// opaque black), as only the scene's material samples it as the games did.
pub(crate) fn image(texture: &TextureIr) -> Image {
    todo!()
}
/// `texture` for the scene's material (`OdysseyMaterial`), which takes a
/// texture without alpha as opaque (`opaque_texture`): DXT1 with holes
/// stays in blocks.
pub(crate) fn material_image(texture: &TextureIr) -> Image {
    todo!()
}
/// A flip-book texture's frames (`proceduretype cycle`), one image each,
/// and its rate; none for a texture of one frame.
pub(crate) fn flipbook_images(
    texture: &TextureIr,
    images: &mut Assets<Image>,
) -> Option<(Vec<Handle<Image>>, f32)> {
    todo!()
}
/// The image of one of a flip-book texture's frames, its levels `mips`.
fn frame_image(texture: &TextureIr, mips: &[Vec<u8>]) -> Image {
    todo!()
}
/// The frame a flip-book of `count` frames at `fps` shows `seconds` in. As
/// TSL's executable plays one (its cycling texture controller), each frame
/// shows for `1 / fps` seconds, then the next, back to the first after the
/// last.
pub(crate) fn flipbook_frame(count: usize, fps: f32, seconds: f32) -> usize {
    todo!()
}
fn upload(texture: &TextureIr) -> Image {
    todo!()
}
/// `(diffuse, lightmap, surface, env map, and the rest)`: one material each.
/// Includes any Classic override surface when binary-alpha promotion changes
/// `OpaqueAlpha -> Cutout` only under Enhanced, plus `whole` when keyed to 1.
type MaterialKey<'a> = (
    Option<&'a str>,
    Option<&'a str>,
    Surface,
    Option<Surface>,
    Option<&'a str>,
    [u32; 11],
    Option<[u32; 2]>,
    bool,
    Option<Surface>,
);
/// Material that swaps between Classic and Enhanced variants in place when
/// `LightingMode` changes (opaque vs bump water, binary-promoted cutouts, or
/// 0.35 coverage-rescaled cutout mip chains). Inactive GPU texture handles are
/// cleared to `None` and rebuilt lazily on switch to avoid doubled cutout VRAM.
#[derive(Clone)]
struct ModeSwapped {
    id: AssetId<OdysseyMaterial>,
    classic: OdysseyMaterial,
    enhanced: OdysseyMaterial,
    classic_flipbook: Option<(Vec<Handle<Image>>, f32)>,
    enhanced_flipbook: Option<(Vec<Handle<Image>>, f32)>,
    /// When `Some`, Enhanced mode uses the coverage-rescaled `(name, 1)` image
    /// variant while Classic uses `(name, 0)`. Stores optional fallback stock IR
    /// if the texture is not present in `SceneContent`.
    rescaled_diffuse: Option<(String, Option<Arc<TextureIr>>)>,
    /// It is water whose Classic and Enhanced looks differ.
    water: bool,
}
#[derive(Resource, Default)]
pub(crate) struct AnimatedMaterials {
    /// Diffuse UVs that scroll, with their direction.
    scrolling: Vec<(AssetId<OdysseyMaterial>, Vec2)>,
    /// Flip-books: each frame's image, and frames per second.
    flipbooks: Vec<(AssetId<OdysseyMaterial>, Vec<Handle<Image>>, f32)>,
    /// Materials rebuilt/swapped in place on lighting mode change.
    mode_swapped: Vec<ModeSwapped>,
}
impl AnimatedMaterials {
    /// Whether the area has water that Modern Water draws.
    pub(crate) fn has_modern_water(&self) -> bool {
        todo!()
    }
    /// Takes over the scrolling materials and flip-books `spawner` met.
    pub fn adopt(&mut self, spawner: &mut Spawner) {
        todo!()
    }
    /// `copy` of material `from` (a model's own, its clips keying it:
    /// `model_fx::own_materials`) scrolls and flips as `from` does.
    pub fn copied(
        &mut self,
        from: &Handle<OdysseyMaterial>,
        copy: &Handle<OdysseyMaterial>,
    ) {
        todo!()
    }
    /// Drops the entries of materials that are gone.
    fn prune(&mut self, materials: &Assets<OdysseyMaterial>) {
        todo!()
    }
    /// How many materials scroll and flip (`facts`).
    pub fn counts(&self) -> (usize, usize) {
        todo!()
    }
}
/// How fast an animated surface (water, screens) scrolls: its texture's
/// direction scaled by this each second. It is KotOR.js's speed
/// (`ShaderOdysseyModel.ts`). It was reone's 250 until the owner said of
/// Peragus's force cage on 18 November 2026: "the force cage animation is
/// moving way too fast". [verify: the games' own rate; neither engine's
/// number is measured against the executable.]
const UV_ANIMATION_SPEED: f32 = 50.0;
/// Every light in the scene, and the ones the shader gets now (`None`
/// until the scene's first are picked).
#[derive(Resource, Default)]
pub(crate) struct SceneLights {
    pub(crate) all: Vec<GpuLight>,
    /// The room each of `all` is in (`LoadedScene::rooms`). A placeable's
    /// light is in none.
    rooms: Vec<Option<usize>>,
    /// The lights of the shader's list now, in its order: their places in
    /// `all`, then past it the carried and fight lights' (`pick_lights`).
    pub(crate) active: Option<Vec<usize>>,
}
/// Lights that move with what carries them (a worn item's light,
/// `script_fx`), in Bevy world space, as of this frame: candidates beside
/// the scene's.
#[derive(Resource, Default, PartialEq)]
pub(crate) struct CarriedLights(pub Vec<GpuLight>);
/// The lights creatures' bodies carry, where their nodes stand and as
/// their clips key them (`own_fx`), in Bevy world space, as of this frame:
/// candidates beside the scene's.
#[derive(Resource, Default, PartialEq)]
pub(crate) struct BodyLights(pub Vec<GpuLight>);
/// The lit blades' lights (`draw_blades`), in Bevy world space, as of the
/// last frame drawn: a fight's lights (`LIGHT_COMBAT`), so a saber tints
/// the walls and floor about it in its colour.
#[derive(Resource, Default, PartialEq)]
pub(crate) struct BladeLights(pub Vec<GpuLight>);
/// A lit blade's segment light spans from `0.3` to `0.8` of the blade length
/// (`centre = 0.55`, `half = 0.25`), reaching this far (metres) at this
/// strength, with its colour eased toward white (a blade's core is white).
const BLADE_LIGHT_CENTRE: f32 = 0.55;
const BLADE_LIGHT_HALF: f32 = 0.25;
const BLADE_LIGHT_RADIUS: f32 = 4.5;
const BLADE_LIGHT_STRENGTH: f32 = 0.95;
const BLADE_LIGHT_WHITE: f32 = 0.08;
/// How many times as bright a blade's core is drawn under the options'
/// Enhanced lighting (`rolloff`). The core then passes white, and bloom
/// spreads a glow of the blade's colour around it. This is our chosen
/// value. The glow sprites around the core and the trail are drawn as they
/// are. The sprites overlap, so their sum already passes white there.
const BLADE_CORE_GLOW: f32 = 1.85;
/// Outer saber sheath gamma-space boost (`<= 1.5` stays in `legacy_blend` for saturated skirt + bloom).
const BLADE_GLOW: f32 = 1.22;
/// Extra reach added to every light's radius: a light is a candidate while
/// the camera is within its radius plus this, so it eases in before the
/// player reaches its edge. Our chosen margin.
const LIGHT_RADIUS_BIAS: f32 = 64.0;
/// One entity per drawable mesh, placed by its model's offset and its node's
/// rest-pose world transform. A scene that replaces another (a module
/// installed) despawns the old one first; its meshes, materials and
/// images go with their last handles.
/// The asset stores spawning a model writes to.
pub(crate) struct Stores<'a> {
    pub meshes: &'a mut Assets<Mesh>,
    pub materials: &'a mut Assets<OdysseyMaterial>,
    pub bindposes: &'a mut Assets<SkinnedMeshInverseBindposes>,
    /// Emitters' particle lists (`model_fx::Spray`).
    pub buffers: &'a mut Assets<ShaderBuffer>,
    pub sway: &'a mut crate::dangly::SwaySlots,
    /// Blades drawn as tubes (`saber_capsule`), and the box and materials
    /// they share.
    pub capsules: &'a mut Assets<crate::saber_capsule::CapsuleMaterial>,
    pub looks: &'a mut crate::saber_capsule::Looks,
}
/// The asset stores as a system takes them.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct ModelAssets<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<OdysseyMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    bindposes: ResMut<'w, Assets<SkinnedMeshInverseBindposes>>,
    buffers: ResMut<'w, Assets<ShaderBuffer>>,
    sway: ResMut<'w, crate::dangly::SwaySlots>,
    capsules: ResMut<'w, Assets<crate::saber_capsule::CapsuleMaterial>>,
    looks: ResMut<'w, crate::saber_capsule::Looks>,
}
impl ModelAssets<'_> {
    /// The images (for a `Spawner`'s textures) and the stores its models
    /// go to.
    pub fn split(&mut self) -> (&mut Assets<Image>, Stores<'_>) {
        todo!()
    }
}
/// What spawning models counted, for the scene's dump.
#[derive(Default)]
pub(crate) struct Tally {
    pub drawn: usize,
    lightmapped: usize,
    hidden: usize,
    skinned_meshes: usize,
    dangly: usize,
    /// The placeables' meshes that take their baked light
    /// (`placeable_light`).
    vertex_lit: usize,
    /// The see-through room meshes cut into pieces, and their pieces.
    split: [usize; 2],
    animated: usize,
    additive_without_hint: usize,
    unweighted_skins: Vec<String>,
    surfaces: BTreeMap<&'static str, usize>,
    envmaps: BTreeMap<&'static str, usize>,
    /// Static room sub-meshes folded into merged buckets, and the resulting merged draw count.
    pub room_parts_merged: usize,
    pub room_merged_draws: usize,
    /// Static placeable sub-meshes folded into merged buckets, and the resulting merged draw count.
    pub prop_parts_merged: usize,
    pub prop_merged_draws: usize,
    /// Immutable meshes reused from `Spawner::mesh_cache` across identical instances.
    pub mesh_cache_hits: usize,
    /// Dead static `NodeIr` entities skipped on pure-static unreferenced rooms.
    pub room_nodes_pruned: usize,
}
/// Content-addressed key for deduplicating immutable `Mesh` assets across identical instances.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct MeshCacheKey {
    digest: [u8; 16],
    verts: u32,
    indices: u32,
    flags: u8,
}
/// Merge bucket key for static rigid sub-meshes within a room or placeable model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct StaticMergeKey {
    material: AssetId<OdysseyMaterial>,
    has_normals: bool,
    ray_room: bool,
    usage_bits: u8,
    cell_xy: (i32, i32),
}
/// What `Spawner::mesh` needs to put a static part into its model's merge
/// buckets instead of drawing it alone.
struct StaticMerge<'a> {
    /// The part's index among the model's meshes.
    part_index: usize,
    /// Which nodes can move (`dynamic_nodes`).
    dynamic: &'a [bool],
    /// Every node's rest pose (`node_rest_transforms`).
    rest: &'a [Mat4],
    /// Whether the model is a room, which may split its buckets by cell.
    room: bool,
    buckets: &'a mut BTreeMap<StaticMergeKey, Vec<PendingStaticPart>>,
}
/// A static part waiting in a merge bucket, its vertex data copied out.
struct PendingStaticPart {
    part_index: usize,
    node: usize,
    material: Handle<OdysseyMaterial>,
    usage: RenderAssetUsages,
    has_vertex_light: bool,
    positions: Vec<[f32; 3]>,
    normals: Option<Vec<[f32; 3]>>,
    uv1: Vec<[f32; 2]>,
    uv2: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    /// A shaped rock wall's tangents, which carry how far each corner is
    /// from the floor (`wall_shape::tangents`).
    tangents: Option<Vec<[f32; 4]>>,
    indices: Vec<u32>,
    ray_tris: Option<Vec<crate::ray_structures::RayTriLocal>>,
}
/// Decoded small mip (`<= 64 px`) of a diffuse texture for fast per-triangle
/// UV sampling when building `RayTriSurface` metadata at scene spawn.
struct SmallTex {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}
impl SmallTex {
    fn from_ir(texture: &TextureIr) -> Option<Self> {
        todo!()
    }
    fn sample_srgb(&self, uv: [f32; 2]) -> [f32; 3] {
        todo!()
    }
}
/// Builds per-triangle local-space surface metadata (`RayTriLocal`) for a room mesh part.
#[allow(clippy::too_many_arguments)]
fn build_ray_tris(
    positions: &[[f32; 3]],
    uv1: &[[f32; 2]],
    indices: &[u32],
    xform: Mat4,
    tex: Option<&SmallTex>,
    self_illum: [f32; 3],
    diffuse: [f32; 3],
    lamp_texels: bool,
) -> Vec<crate::ray_structures::RayTriLocal> {
    todo!()
}
/// The lowercase names of the nodes `clip` keys, by a track or a controller setting.
fn clip_node_names<'c>(
    clip: &'c asset_odyssey::anim::AnimationIr,
) -> impl Iterator<Item = String> + 'c {
    let tracks = clip.tracks.iter().map(|track| &track.node);
    let settings = clip.settings.iter().map(|setting| &setting.node);
    tracks.chain(settings).map(|name| name.to_ascii_lowercase())
}
/// Which nodes of `placed` can move, by node index. A node moves when a clip
/// keys it: the model's starting clip, one of its own clips, or a clip of a
/// conversation's stunt model. A stunt clip is bound to a placeable's nodes
/// by name (`animator`), so `stunt_nodes` holds every node name those clips
/// key. Every node under a moving node moves with it.
fn dynamic_nodes(
    placed: &Placed,
    stunt_nodes: &std::collections::HashSet<String>,
) -> Vec<bool> {
    todo!()
}
fn node_parent(
    model_root: Entity,
    nodes: &[Entity],
    rest_xforms: &[Mat4],
    node: usize,
) -> (Entity, Transform) {
    todo!()
}
/// The rest pose of every node in `nodes`, in the model's space. It is built
/// from each node's own position and turn, exactly as `Spawner::model` builds
/// the node entities, so a merged or pruned mesh stands where its node would
/// hold it. The node's stored `world` matrix is not used, because models built
/// by hand (the probes' among them) leave it at identity. A rest pose has no
/// scale or mirroring, as a node keeps only a position and a turn.
pub(crate) fn node_rest_transforms(nodes: &[asset_odyssey::model::NodeIr]) -> Vec<Mat4> {
    todo!()
}
fn mesh_cache_key(
    mesh: &Mesh,
    usage: RenderAssetUsages,
    whole_skin: bool,
    split_head: bool,
) -> MeshCacheKey {
    todo!()
}
/// One mesh of `parts`, in the model root's space: each part's vertices
/// placed by its node's rest pose (`node_rest_transforms`). A rest pose only
/// moves and turns, so triangles keep their winding and normals only turn.
fn merge_static_parts(parts: &[PendingStaticPart], rest_xforms: &[Mat4]) -> Mesh {
    todo!()
}
/// A rock wall's tangents, whose W carries how far each corner is from the
/// floor (`wall_shape::tangents`).
type WallTangents = Vec<[f32; 4]>;
/// Turns placed models into Bevy entities, meshes and materials: a scene's
/// all at once (`spawn_scene`), or weapons armed later (`armory`). It holds
/// the textures' images by name, the materials made so far (shared by
/// meshes alike), the flip-books and scrolling materials met, and counts.
pub(crate) struct Spawner<'t> {
    pub textures: BTreeMap<&'t str, Handle<Image>>,
    irs: &'t BTreeMap<String, TextureIr>,
    shared: Option<&'t SharedImages>,
    /// The area's default environment map (`are.DefaultEnvMap`), used when a
    /// texture's TXI specifies `envmaptexture DEFAULT`.
    pub default_envmap: Option<&'t str>,
    /// True when `irs` belongs to `SceneContent` (area meshes can look up stock
    /// textures in `SceneContent` lazily instead of storing a fallback `Arc`).
    in_scene_textures: bool,
    /// The cut-out textures' images with rescaled mips (`Cutouts`).
    cutouts: Cutouts<'t>,
    /// Decoded `<= 64 px` diffuse mips cached per spawn for building `RayTriSurface`.
    small_tex: BTreeMap<&'t str, Option<SmallTex>>,
    /// The stored lightmaps that baked ones replace in `irs`
    /// (`LoadedScene::stored_lightmaps`). Empty but for an area's scene.
    stored: &'t BTreeMap<String, TextureIr>,
    /// One image per frame for each flip-book diffuse, and its rate.
    frames: BTreeMap<&'t str, (Vec<Handle<Image>>, f32)>,
    area: AreaLight,
    cache: BTreeMap<MaterialKey<'t>, Handle<OdysseyMaterial>>,
    pub flipbooks: Vec<(Handle<OdysseyMaterial>, Vec<Handle<Image>>, f32)>,
    pub scrolling: Vec<(Handle<OdysseyMaterial>, Vec2)>,
    mode_swapped: Vec<ModeSwapped>,
    enhanced: bool,
    pub tally: Tally,
    /// The room whose model is spawned now. Its meshes carry the room as
    /// their `MeshTag` (the room's index plus 1), which tells the shader
    /// which fight's lights reach them (`GpuLight::unseen`). `None` for any
    /// other model, whose meshes carry no tag.
    pub room: Option<usize>,
    /// The room spawned now has a floor, so it is neither a sky nor a
    /// backdrop. Each of its meshes that writes depth then gets an
    /// acceleration structure, which stops a fight's light under Ultra
    /// (`ray_structures::RayRoom`).
    pub walled: bool,
    /// The model the meshes spawned now are part of, for their tag
    /// (`owner_tag`). A head or a weapon hung on a body is part of the
    /// body, including multi-hop attachments such as headgear on a head.
    /// `None` for a room, or for a model with no place in the scene.
    pub owner: Option<usize>,
    /// Root owner resolved for each spawned model index so multi-hop hooked
    /// attachments (e.g. headgear hooked on a head hooked on a body) inherit
    /// the body's owner tag and light probe slot.
    owners: BTreeMap<usize, usize>,
    /// The model spawned now has a solid surface, opaque and not a room's,
    /// in an area with shadows. Such a placeable casts a shadow as a box
    /// (`shadows::ShadowBox`).
    pub solid: bool,
    /// The models spawned now are characters, or what they wear and hold.
    /// Each gets shadow meshes for its tiles (`shadow_tiles::bake`). A
    /// placeable gets none: its kept tiles are drawn once.
    pub bakes: bool,
    /// The models spawned now are weapons armed during play, outside the
    /// scene's models. Their meshes are marked `light_probes::Unowned`, and
    /// take the number of the body they hang on once they are hung.
    pub unowned: bool,
    /// The baked light of the placeable spawned now, under the baked trial
    /// (`placeable_light`). Each of its meshes with light for every vertex
    /// takes it as its vertex colour.
    pub vertex_light: Option<std::sync::Arc<crate::placeable_light::BakedPlaceable>>,
    /// Whether rigid static sub-meshes of this non-room model may merge intra-model.
    pub merge_prop: bool,
    /// Whether external systems (`own_fx`, hooked children) reference this room's `SceneModel.nodes`.
    pub room_referenced: bool,
    /// The lowercase names of the nodes that the clips of the area's
    /// conversation stunt models key (`dynamic_nodes`). A placeable's node
    /// with one of these names is never merged, as a cutscene can move it.
    pub stunt_nodes: std::collections::HashSet<String>,
    /// Deduplicated immutable `Mesh` assets shared across identical instances (`(handle, whole_skin_bounds)`).
    mesh_cache: std::collections::HashMap<MeshCacheKey, (Handle<Mesh>, bool)>,
    rest_box: Option<(Vec3, Vec3)>,
    /// The glow maps, height maps and paint coats of its materials.
    pub(crate) maps: crate::material_maps::AreaMaps,
    /// Its area's look file, when it has one: the materials take its
    /// weather (`weather_of`).
    pub(crate) look: Option<Arc<crate::look_file::Look>>,
    /// The area's remaster data, whose rooms and models may be replaced
    /// (`replacement`). None draws every model as it is.
    pub(crate) area_data: Option<Arc<crate::area_data::AreaData>>,
    /// The textures whose room faces the area's ground takes over
    /// (`ground::Ground::textures`). Empty without a ground file.
    pub(crate) ground: Vec<String>,
    /// The textures whose room faces the rock walls take over
    /// (`surface_walls::Rock::textures`). Empty without a rock.
    pub(crate) walls: Vec<String>,
    /// The rock walls' real relief, from the area's bake (`wall_bake`),
    /// when the rock asks for it.
    pub(crate) wall_shapes: Option<std::sync::Arc<crate::wall_bake::WallShapes>>,
}
/// The images an area's textures were uploaded as, by texture name. Every
/// creature, placeable, weapon, change of clothes, visual effect and
/// blaster bolt spawned in the area takes an image that is still loaded
/// from here, so the GPU holds one copy of each texture however many of
/// them use it. Without it, each of them uploaded its own copy of every
/// texture it uses: eight mining droids held eight copies of the droid's
/// textures, and a card with 4 GB of memory ran out of it in a fight on
/// Peragus. It names images by
/// their ids alone, so an image no mesh uses any more is still let go; the
/// next character that needs it uploads it again. A new area starts with an
/// empty one, since another module may ship a texture of the same name.
#[derive(Default)]
pub struct SharedImages {
    /// Each image by its texture's name, its variant (`0` for the stock
    /// texture, `1` for the cut-out one with rescaled mips) and its frame
    /// (`0` for the texture itself, `n` for flip-book frame `n - 1`).
    images: std::sync::Mutex<BTreeMap<ImageKey, AssetId<Image>>>,
    /// One copy of each stock texture that a cut-out material keeps for a
    /// change of lighting mode (`ModeSwapped::rescaled_diffuse`).
    textures: std::sync::Mutex<BTreeMap<String, std::sync::Weak<TextureIr>>>,
    /// Cut-out images that spawns reserved and a material uses. The
    /// `build_cutouts` system builds them before the frame is drawn.
    cutout_jobs: std::sync::Mutex<Vec<(Arc<TextureIr>, VariantImages)>>,
    /// The area's look of the maps and its prepared height maps
    /// (`material_maps::AreaMaps::of_area`). Everything spawned in the area
    /// later draws its maps with them too.
    maps: std::sync::Mutex<crate::material_maps::AreaMaps>,
    /// The area's look file. Everything spawned in the area later takes its
    /// weather too.
    look: std::sync::Mutex<Option<Arc<crate::look_file::Look>>>,
    /// The area's remaster data. Everything spawned in the area later is
    /// drawn with its replacements too (`replacement`).
    area_data: std::sync::Mutex<Option<Arc<crate::area_data::AreaData>>>,
}
/// A texture's name, its variant and its frame (`SharedImages::images`).
type ImageKey = (String, u8, u16);
/// A texture's image and, for a flip-book, each frame's image and the rate.
type VariantImages = (Handle<Image>, Option<(Vec<Handle<Image>>, f32)>);
impl SharedImages {
    /// Puts `texture` in the place of the stock image uploaded as `name`,
    /// so every mesh drawn with that image shows the new one. False when no
    /// image of that name is loaded.
    pub fn replace(
        &self,
        name: &str,
        texture: &TextureIr,
        images: &mut Assets<Image>,
    ) -> bool {
        todo!()
    }
    /// The stock (`variant = 0`) image of texture `name`: the one uploaded before when it is
    /// still loaded, else `texture` uploaded now.
    fn image(
        &self,
        name: &str,
        texture: &TextureIr,
        images: &mut Assets<Image>,
    ) -> Handle<Image> {
        todo!()
    }
    /// The image of texture `name` in `variant`. It is the image uploaded before when that one
    /// is still loaded. Otherwise `build` makes the texture and it is uploaded now.
    pub(crate) fn image_variant<'a>(
        &self,
        name: &str,
        variant: u8,
        build: impl FnOnce() -> Cow<'a, TextureIr>,
        images: &mut Assets<Image>,
    ) -> Handle<Image> {
        todo!()
    }
    fn known(&self) -> std::sync::MutexGuard<'_, BTreeMap<ImageKey, AssetId<Image>>> {
        todo!()
    }
    /// The image of `key` when it is still loaded.
    fn loaded(
        &self,
        key: &ImageKey,
        images: &mut Assets<Image>,
    ) -> Option<Handle<Image>> {
        todo!()
    }
    fn remember(&self, key: ImageKey, id: AssetId<Image>) {
        todo!()
    }
    /// One shared copy of the stock texture `name`. Every material that keeps it holds the same
    /// copy, and the copy goes when the last of them does.
    fn texture(&self, name: &str, texture: &TextureIr) -> Arc<TextureIr> {
        todo!()
    }
    fn queue_cutout(&self, texture: Arc<TextureIr>, handles: VariantImages) {
        todo!()
    }
}
/// A flip-book texture's frame count and rate, as `flipbook_images` reads
/// them. None for a texture of one frame.
fn flipbook_rate(texture: &TextureIr) -> Option<(usize, f32)> {
    todo!()
}
/// The images of texture `name` in `variant`, and of its flip-book frames.
/// Each one still loaded in `shared` is taken from there. Each other one is
/// only reserved, and the second value is true. `fill_variant` builds those.
fn reserve_variant(
    shared: Option<&SharedImages>,
    (name, texture): (&str, &TextureIr),
    variant: u8,
    images: &mut Assets<Image>,
) -> (VariantImages, bool) {
    todo!()
}
/// Uploads `texture` into each image of `handles` that is not loaded yet.
/// With `rescale`, the texture's mips are rescaled for cut-outs first
/// (`rescaled_cutout_ir`). Nothing is rescaled when every image is loaded.
fn fill_variant(
    texture: &TextureIr,
    rescale: bool,
    (base, frames): &VariantImages,
    images: &mut Assets<Image>,
) {
    todo!()
}
/// Builds the cut-out images that spawns of this frame reserved and use
/// (`Cutouts::use_texture`), before the frame is drawn.
fn build_cutouts(scene: Option<Res<SceneContent>>, mut images: ResMut<Assets<Image>>) {
    todo!()
}
/// No stored lightmap, for a scene that shows no bake.
static NO_STORED: BTreeMap<String, TextureIr> = BTreeMap::new();
/// The cut-out textures of one spawn whose mips are rescaled for Enhanced
/// lighting (`rescaled_cutout_ir`). They are found only under Enhanced
/// lighting (`Spawner::prepare_enhanced`).
#[derive(Default)]
struct Cutouts<'t> {
    /// The images of each cut-out texture and of its flip-book frames. An
    /// image that was not loaded yet is only reserved here. It is built once
    /// a material uses it (`use_texture`).
    images: BTreeMap<&'t str, VariantImages>,
    /// The cut-out textures whose images are reserved and not built yet.
    pending: BTreeSet<&'t str>,
    /// The cut-out textures that a material of this spawn uses.
    used: BTreeSet<&'t str>,
    /// One copy of each stock texture that a cut-out material keeps for a
    /// change of lighting mode (`stock_texture`).
    stock: BTreeMap<&'t str, Arc<TextureIr>>,
    /// The bytes of the cut-out textures that materials of this spawn use
    /// (the `cutout_mips` fact).
    bytes: usize,
}
impl<'t> Cutouts<'t> {
    /// Notes that a material uses the cut-out images of texture `name`. If
    /// they are only reserved, they are queued for `build_cutouts`.
    fn use_texture(
        &mut self,
        name: &'t str,
        (irs, shared): (&'t BTreeMap<String, TextureIr>, Option<&SharedImages>),
    ) {
        todo!()
    }
    /// One copy of the stock texture `name` for this spawn. It is shared with
    /// every other spawn of the area when there are shared images.
    fn stock_texture(
        &mut self,
        name: &'t str,
        (irs, shared): (&'t BTreeMap<String, TextureIr>, Option<&SharedImages>),
    ) -> Option<Arc<TextureIr>> {
        todo!()
    }
}
/// A copy of `texture` whose mip levels' alpha is scaled up (by at most 2.5
/// times) so each level keeps the first level's coverage at the alpha test
/// `cut`.
pub(crate) fn rescaled_cutout_ir(texture: &TextureIr, cut: f32) -> TextureIr {
    todo!()
}
/// The weather a material of the area takes (`material::WeatherParams`),
/// or none in an area without a look file. A room's floor takes the
/// puddles. A room's surface, or one with a `_rm` map, gets wet. Water
/// takes neither.
fn weather_of(
    look: Option<&crate::look_file::AreaLook>,
    is_room: bool,
    not_water: bool,
    has_rm: bool,
) -> Option<crate::material::WeatherParams> {
    todo!()
}
impl<'t> Spawner<'t> {
    /// Images for `textures` (each flip-book's frames too).
    pub fn new(
        textures: &'t BTreeMap<String, TextureIr>,
        area: AreaLight,
        images: &mut Assets<Image>,
    ) -> Spawner<'t> {
        todo!()
    }
    /// `new`, taking each texture's image from the area's `shared` images
    /// when one of that name is still loaded.
    pub fn sharing(
        textures: &'t BTreeMap<String, TextureIr>,
        area: AreaLight,
        images: &mut Assets<Image>,
        shared: &'t SharedImages,
    ) -> Spawner<'t> {
        todo!()
    }
    fn with_images(
        textures: &'t BTreeMap<String, TextureIr>,
        handles: BTreeMap<&'t str, Handle<Image>>,
        area: AreaLight,
        images: &mut Assets<Image>,
        shared: Option<&'t SharedImages>,
    ) -> Spawner<'t> {
        todo!()
    }
    /// Sets the Spawner's lighting mode. Under Enhanced lighting, unless
    /// `KJK_ALPHA_MIP_COVERAGE=off` is set, it also finds the images for each
    /// cut-out texture with rescaled mips (`cutouts`). An image still loaded
    /// in the shared images is taken from there. Any other one is only
    /// reserved, and `Cutouts::use_texture` has it built when a material uses it. A
    /// Spawner without shared images builds its cut-out images now, because
    /// no system would build them later.
    pub(crate) fn prepare_enhanced(
        &mut self,
        enhanced: bool,
        images: &mut Assets<Image>,
    ) {
        todo!()
    }
    pub fn materials_made(&self) -> usize {
        todo!()
    }
    /// Uploads `mesh` or reuses an identical immutable mesh from `self.mesh_cache` so Bevy's
    /// binned render phases can hardware-instance identical props and models.
    fn add_cached_mesh(
        &mut self,
        stores: &mut Stores,
        mut mesh: Mesh,
        usage: RenderAssetUsages,
        whole_skin: bool,
        split_head: bool,
        cacheable: bool,
    ) -> (Handle<Mesh>, bool) {
        todo!()
    }
    /// One model (`index` in its scene; `is_room` lit as a room) under
    /// `parent` at `transform`: its root, carrying `SceneModel`, and one
    /// entity per node in the model's hierarchy, so bones can move.
    pub fn model(
        &mut self,
        commands: &mut Commands,
        stores: &mut Stores,
        (placed, index, is_room): (&Placed, usize, bool),
        (parent, transform): (Entity, Transform),
    ) -> (Entity, Vec<Entity>) {
        todo!()
    }
    /// A scene's model (`index`, `is_room` lit as a room) where it is
    /// placed: a hooked one (a head, a weapon) hangs under its body's node,
    /// so it follows the body's animation (`spawned`: the node entities of
    /// the scene's models from `first` on, spawned so far); anything else
    /// sits under the scene's `root`.
    pub fn placed(
        &mut self,
        commands: &mut Commands,
        stores: &mut Stores,
        (placed, index, is_room): (&Placed, usize, bool),
        (root, spawned, first): (Entity, &[Vec<Entity>], usize),
    ) -> (Entity, Vec<Entity>) {
        todo!()
    }
    /// Lights `specs` as live blades (`LiveBlades`, from its end on), each
    /// from its hilt (`hilt` of its model's index): the first one's index.
    pub fn live_blades(
        &mut self,
        commands: &mut Commands,
        stores: &mut Stores,
        lives: &mut LiveBlades,
        (specs, hilt): (&[crate::viewer::BladeSpec], impl Fn(usize) -> Entity),
    ) -> usize {
        todo!()
    }
    /// One mesh of a model, hung from its node. Gives each spawned mesh's
    /// entity, mesh asset id, material handle and whether it has a skin (usually
    /// one mesh, or two when a mixed head+body skinned mesh is split for
    /// first-person hiding).
    fn mesh(
        &mut self,
        commands: &mut Commands,
        stores: &mut Stores,
        (placed, part, is_room): (&Placed, &asset_odyssey::model::MeshIr, bool),
        (model_root, nodes, rest_xforms): (Entity, &[Entity], &[Mat4]),
        (light, contact): (Option<Vec<[f32; 3]>>, Option<WallTangents>),
        merge: Option<StaticMerge>,
    ) -> Vec<(Entity, AssetId<Mesh>, Handle<OdysseyMaterial>, bool)> {
        todo!()
    }
    /// The material one mesh of a blade a mod ships is drawn with
    /// (`BladeSpec::meshes`): by its texture's TXI, as KOTOR draws a hilt's
    /// mesh (its glows added), lit as `shipped_lighting` says, its
    /// flip-book cycling. `None` when its texture did not load.
    fn shipped_material(
        &mut self,
        stores: &mut Stores,
        part: &asset_odyssey::model::MeshIr,
    ) -> Option<Handle<OdysseyMaterial>> {
        todo!()
    }
    /// A saber blade (`index` in `LoadedScene::blades` and `LiveBlades`)
    /// grown from `hilt`: its glow, core and trail meshes, or the meshes of
    /// the blade its mod ships, hang under its `Blade` entity, so retiring
    /// it (`RetiredBlades`) takes them all.
    pub fn blade(
        &mut self,
        commands: &mut Commands,
        stores: &mut Stores,
        (index, spec): (usize, &crate::viewer::BladeSpec),
        hilt: Entity,
    ) {
        todo!()
    }
}
/// Blades whose weapons were put away (`armory`), by their index in
/// `LiveBlades`: despawned with their meshes before the blades are drawn.
#[derive(Resource, Default)]
pub struct RetiredBlades(pub Vec<usize>);
fn retire_blades(
    mut retired: ResMut<RetiredBlades>,
    blades: Query<(Entity, &Blade)>,
    mut lives: ResMut<LiveBlades>,
    mut commands: Commands,
) {
    todo!()
}
/// The current area's sRGB fog colour (black when the area has no fog),
/// stored so `rolloff` can adjust `ClearColor` between gamma and linear
/// space when `LightingMode` or `Msaa` changes.
#[derive(Resource, Default, Clone, Copy, Debug)]
pub(crate) struct AreaFogColor(pub [f32; 3]);
/// Builds and uploads the shoreline/cliff signed-distance field (`WATER_SDF`)
/// for the loaded scene so modern ocean water can render shoaling waves and foam.
fn update_water_sdf(
    scene: Option<Res<SceneContent>>,
    mut images: ResMut<Assets<Image>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    todo!()
}
/// The world is cleared to its area's fog colour, black where it has none,
/// as KOTOR sets its clear colour with the fog's: what no room draws (a
/// room the VIS leaves out beyond an open door, a gap in a wall) shows as
/// the far fog does.
fn clear_to_fog(scene: Res<SceneContent>, mut commands: Commands) {
    todo!()
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_scene(
    mut commands: Commands,
    scene: Option<Res<SceneContent>>,
    lighting: Option<Res<crate::rolloff::LightingMode>>,
    old: Query<Entity, With<SceneEntity>>,
    (
        mut culling,
        mut queries,
    ): (ResMut<Culling>, ResMut<crate::room_queries::RoomQueries>),
    mut assets: ModelAssets,
    mut refractions: ResMut<Assets<crate::scene_fx::RefractionMaterial>>,
    mut facts: ResMut<DumpFacts>,
    mut warmup_module: Option<ResMut<crate::warmup::WarmupModule>>,
) {
    todo!()
}
/// The room whose walkable floor is topmost at (x, y), as reone's elevation
/// test finds it (a ray cast down from high above; the nearest hit wins).
fn room_at(rooms: &[RoomView], x: f32, y: f32) -> Option<usize> {
    todo!()
}
/// The room whose walkable floor lies under `at` in Z, preferring the
/// vertical band `[at.z - 4.0, at.z + 0.5]` (matching `FightRooms::room_of`)
/// and falling back to the highest floor at or below `at.z + 0.5` for high
/// cameras (pulled-back orbits, tall rooms, cutscene cameras), so multi-story
/// areas (e.g. `101per`, overlapping decks) never pick an upper floor overhead.
fn room_at_z(rooms: &[RoomView], at: Vec3) -> Option<usize> {
    todo!()
}
/// That room and its floor's height under `at`: prefers `[at.z - 4.0, at.z + 0.5]`,
/// then falls back to the highest floor at or below `at.z + 0.5`.
fn floor_at_z(rooms: &[RoomView], at: Vec3) -> Option<(usize, f32)> {
    todo!()
}
/// That room and its floor's height there.
fn floor_at(rooms: &[RoomView], x: f32, y: f32) -> Option<(usize, f32)> {
    todo!()
}
/// The room of the highest walkable floor at `(x, y)` within `band` (`min..=max`),
/// or across all Z when `band` is `None`.
fn floor_at_band(
    rooms: &[RoomView],
    x: f32,
    y: f32,
    band: Option<(f32, f32)>,
) -> Option<(usize, f32)> {
    todo!()
}
/// Where the controlled character stands and the room it stands in: its
/// body's feet in the presented snapshot (the own seat's, seat 0's
/// without one), else the floor under the camera.
fn find_controlled(
    scene: Option<Res<SceneContent>>,
    presented: Option<Res<crate::sim_host::PresentedSnapshot>>,
    seat: Option<Res<crate::sim_host::OwnSeat>>,
    cameras: Query<&Transform, crate::lifecycle_view::SceneCamera>,
    (mut at, mut room): (ResMut<ControlledAt>, ResMut<ControlledRoom>),
) {
    todo!()
}
/// The triangle's height at (x, y), when (x, y) lies over it.
pub(crate) fn height_at(
    a: [f32; 3],
    b: [f32; 3],
    c: [f32; 3],
    x: f32,
    y: f32,
) -> Option<f32> {
    todo!()
}
/// Makes every camera that draws into a resized image take the image's new
/// size in the frame it was resized. A headless run draws into an image,
/// and the console's `size` command resizes it.
///
/// Bevy works a camera's size out again when its projection changes, or a
/// frame after its image changes, since it reads the image's change only
/// after it has sized the cameras. The scene camera's projection changes
/// every frame, so it took the new size at once, while the fade's camera
/// and the HUD's kept the old size for one frame. Bevy shares one depth
/// texture, and one of each prepass texture, between the cameras of a
/// target. Whichever camera comes first makes them at its size. When that
/// was a camera with the old size, the scene camera drew a new-sized frame
/// against old-sized depth and normals, and the frame failed validation.
/// Touching each such camera's projection makes Bevy size it again now.
fn follow_resized_images(
    images: Res<Assets<Image>>,
    mut cameras: Query<(&Camera, &RenderTarget, &mut Projection)>,
) {
    todo!()
}
/// Sizes every camera drawing a headless run's frame 0 by 0 while the frame
/// stands for a minimized window (`size 0 0`), as Bevy sizes the cameras of
/// a minimized window. Bevy then leaves those cameras out of the frame's
/// drawing, and the game's own systems read their size as 0 by 0. When the
/// frame is sized again, every such camera is sized from its image again.
pub(crate) fn minimized_frame(
    minimized: Option<Res<console::FrameMinimized>>,
    target: Option<Res<console::CaptureTarget>>,
    mut cameras: Query<(&mut Camera, &RenderTarget, &mut Projection)>,
) {
    todo!()
}
/// What every camera leaves out of Bevy's renderer: light clusters (see
/// `ScenePlugin::finish`), and GPU culling with its indirect draws
/// (`NoIndirectDrawing`; the meshes are still culled on the CPU, and still
/// built on the GPU). The culling's per-view compute, bind groups and
/// indirect buffers cost the render app 4 to 9 ms a frame (more the more
/// views: each overlay camera, each shadow map) for nothing a frame here
/// draws less of; the frames are the same.
fn lean_camera(add: On<Add<Camera>>, mut commands: Commands) {
    todo!()
}
/// Shows the rooms `Culling::room_visible` shows from the camera: its
/// room's VIS, the rooms only seen (skies, backdrops), and in an area with
/// fog the rooms near enough that the fog leaves something of them. Of
/// those, the occlusion queries leave out the rooms hidden behind walls and
/// closed doors (`room_queries`). The frustum culling of each mesh then
/// draws only those in view.
#[allow(clippy::type_complexity)]
fn cull_rooms(
    scene: Option<Res<SceneContent>>,
    cameras: Query<
        (Ref<Transform>, &bevy::camera::primitives::Frustum),
        With<FlyCamera>,
    >,
    mut rooms: Query<(&RoomOf, &mut Visibility)>,
    (mut culling, controlled): (ResMut<Culling>, Res<ControlledRoom>),
    mut occlusion: crate::room_queries::Occlusion,
    mut facts: ResMut<DumpFacts>,
    (
        casters,
        pose_epoch,
        mut doors,
        mut last_epoch,
        mut exempt,
    ): (
        Option<Res<crate::shadows::Casters>>,
        Option<Res<crate::shadows::PlaceablePoseEpoch>>,
        Local<Option<Vec<u8>>>,
        Local<u64>,
        Local<Vec<bool>>,
    ),
) {
    todo!()
}
/// How far from the eye, in metres, the fog of `scene` hides everything.
/// In an area without fog it is infinite.
fn fog_far(scene: &SceneContent) -> f32 {
    todo!()
}
/// Shows each room whose flag in `shown` is set and hides the others. A
/// room past the end of `shown` shows.
fn show_rooms(rooms: &mut Query<(&RoomOf, &mut Visibility)>, shown: &[bool]) {
    todo!()
}
/// Adds `cull_rooms_at_cut` to `app`. It runs after the camera is placed
/// and the transforms are propagated, and before the rooms' visibility is
/// propagated to their meshes.
pub(crate) fn add_cut_culling(app: &mut App) {
    todo!()
}
/// Picks the rooms again on the frame the camera cuts to a new view. This
/// is a deliberate difference from K1 (Q-0770).
///
/// A conversation, a cutscene and a script place the camera in
/// `PostUpdate` (`play_view::draw`). `cull_rooms` has already picked the
/// rooms in `Update` by then, from where the camera stood before. Without
/// this pass the first frame of the new view would show the old view's
/// rooms. The new view's own rooms would be missing, and the clear colour
/// would show where they belong. K1 also picks its rooms one frame late
/// after a cut.
///
/// The camera has cut when it moved more than 1 metre or turned more than
/// 0.18 radians since the rooms were last picked (`room_queries::is_cut`).
/// The occlusion queries hide no room on the frame of a cut, so the rooms
/// picked here are the rooms that show. On the next frame `cull_rooms`
/// sees the same cut, shows the same rooms and asks the queries again.
/// The lights (`pick_lights`) and the grass still follow the camera one
/// frame later.
fn cull_rooms_at_cut(
    scene: Option<Res<SceneContent>>,
    cameras: Query<&Transform, With<FlyCamera>>,
    mut rooms: Query<(&RoomOf, &mut Visibility)>,
    mut culling: ResMut<Culling>,
) {
    todo!()
}
/// The lights that come and go beside the scene's own, as `pick_lights`
/// takes them: carried, bodies', shots', blades' and the powers'.
type MovingLights<'w> = (
    Res<'w, CarriedLights>,
    Res<'w, BodyLights>,
    Res<'w, crate::blaster_view::ShotLights>,
    Res<'w, BladeLights>,
    Option<Res<'w, crate::force_view::ForceLights>>,
);
/// Chooses the lights as reone does: up to `MAX_LIGHTS` lights nearest
/// the camera, each within its radius plus `LIGHT_RADIUS_BIAS`, a fight's
/// (`LIGHT_COMBAT`) before the rest. When the
/// set changes the materials' shared list (`AREA_LIGHTS`) is written anew.
fn pick_lights(
    cameras: Query<Ref<Transform>, With<FlyCamera>>,
    (scene, culling): (Option<Res<SceneContent>>, Res<Culling>),
    lights: Option<ResMut<SceneLights>>,
    (carried, bodies, shots, blades, powers): MovingLights,
    (
        mut buffers,
        mut area,
    ): (ResMut<Assets<ShaderBuffer>>, ResMut<material::AreaLights>),
    (
        mut facts,
        mut picked,
        mut names,
    ): (ResMut<DumpFacts>, Local<Option<Picked>>, Local<RoomNames>),
) {
    todo!()
}
struct Picked {
    candidates: usize,
    active: usize,
    carried: usize,
    combat: usize,
    fights: Vec<FightLight>,
    rooms: RoomNames,
}
type RoomNames = std::sync::Arc<[String]>;
struct FightLight {
    at: [f32; 3],
    strength: f32,
    picked: bool,
    room: Option<usize>,
    unseen: u32,
}
impl Picked {
    fn fact(&self) -> serde_json::Value {
        todo!()
    }
}
/// Projects active combat lights in `AREA_LIGHTS` into the main camera's
/// `32x18` screen-space tile bitmask grid (`LightList::tile_masks`). Runs
/// after `TransformSystems::Propagate` and before `AssetEventSystems`, doing
/// zero work when no combat lights are present.
fn update_tile_lights(
    cameras: Query<(&Camera, &GlobalTransform, &Projection), With<FlyCamera>>,
    area: Option<ResMut<material::AreaLights>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    todo!()
}
/// The time animations read: the clock, or what `anim <seconds>` holds.
pub(crate) fn animation_seconds(time: &Time, held: &AnimationTime) -> f32 {
    todo!()
}
/// A surface's scrolling texture, as reone has it: the offset moves by
/// `250 × direction` per second and wraps to [0, 1). Computed from the
/// animation time rather than stepped, so a held time gives the same frame.
fn scroll_uvs(
    time: Res<Time>,
    held: Res<AnimationTime>,
    mut moving: ResMut<AnimatedMaterials>,
    (
        mut materials,
        mut animated,
    ): (ResMut<Assets<OdysseyMaterial>>, ResMut<material::Animated>),
) {
    todo!()
}
/// A new scene's materials take their slots afresh (`material::Animated`).
fn forget_animated(mut animated: ResMut<material::Animated>) {
    todo!()
}
/// Binary-alpha `OpaqueAlpha -> Cutout` promotion applied inside `scene::surface_at`
/// after `weapon_surface` and `worn_surface`, strictly under Enhanced lighting and never
/// for fading meshes' `whole` material.
pub(crate) fn promoted_surface(
    surface: Surface,
    (hint, skinned, alpha, fading, enhanced): (u32, bool, f32, bool, bool),
    diffuse: Option<&TextureFacts>,
) -> Surface {
    todo!()
}
/// Rebuilds mode-swapped materials in place (with lazy cutout diffuse variant
/// upload/release so inactive cutout textures stay out of GPU memory) and
/// re-specializes shader keys when `LightingMode` or `RayQueries::traced` changes.
#[allow(clippy::too_many_arguments)]
fn sync_lighting_mode_materials(
    lighting: Option<Res<crate::rolloff::LightingMode>>,
    queries: Option<Res<crate::ray_structures::RayQueries>>,
    scene: Option<Res<SceneContent>>,
    mut moving: ResMut<AnimatedMaterials>,
    mut materials: ResMut<Assets<OdysseyMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut last_state: Local<Option<(bool, bool)>>,
) {
    todo!()
}
/// Diffuse flip-books. Neither reference animates a diffuse flip-book;
/// this uses the timing of reone's bump-map cycle: the
/// cycle lasts `frames / fps`, and the frame is
/// `round((frames - 1) × time / length)`.
fn cycle_flipbooks(
    time: Res<Time>,
    held: Res<AnimationTime>,
    moving: Res<AnimatedMaterials>,
    mut materials: ResMut<Assets<OdysseyMaterial>>,
    (mut facts, dump_due): (ResMut<console::DumpFacts>, Res<console::DumpDue>),
) {
    todo!()
}
/// A clip looping on a model: each track bound to its node's entity and
/// rest pose.
#[derive(Component, Debug, Clone)]
pub struct Animator {
    clip: std::sync::Arc<asset_odyssey::anim::AnimationIr>,
    scale: f32,
    /// (node entity, rest translation, rest rotation, track index).
    bindings: Vec<(Entity, Vec3, Quat, usize)>,
}
/// A clip's tracks matched to a model's nodes by index, before the model is
/// spawned (`Unbound::bind` takes its node entities).
#[derive(Debug, Clone)]
pub struct Unbound {
    clip: std::sync::Arc<asset_odyssey::anim::AnimationIr>,
    scale: f32,
    /// (node index, rest translation, rest rotation, track index).
    tracks: Vec<(usize, Vec3, Quat, usize)>,
}
/// A clip's tracks matched to `ir`'s nodes (by name, animated nodes at or
/// under the clip's root, as reone); `None` for a clip that keys none of
/// them. A clip of length 0 is a pose.
pub(crate) fn unbound(
    ir: &asset_odyssey::model::ModelIr,
    clip: &std::sync::Arc<asset_odyssey::anim::AnimationIr>,
) -> Option<Unbound> {
    todo!()
}
impl Unbound {
    /// Its tracks bound to the spawned model's node entities.
    pub(crate) fn bind(&self, nodes: &[Entity]) -> Option<Animator> {
        todo!()
    }
}
/// Binds a clip that lasts a while to a model's nodes (`unbound`).
pub(crate) fn animator(
    placed: &Placed,
    clip: &std::sync::Arc<asset_odyssey::anim::AnimationIr>,
    nodes: &[Entity],
) -> Option<Animator> {
    todo!()
}
/// A clip's pose, as reone computes it: position = rest + scale × key, the
/// orientation the key's; nodes without a key keep their rest pose.
fn animate(
    time: Res<Time>,
    held: Res<AnimationTime>,
    slow: Option<Res<crate::loose_view::Slow>>,
    animators: Query<&Animator>,
    mut transforms: Query<&mut Transform>,
) {
    todo!()
}
impl Animator {
    /// This animator with its position keys times `scale` instead of the
    /// model's animation scale (reone plays a cutscene's stunt clips at 1).
    pub(crate) fn at_scale(self, scale: f32) -> Animator {
        todo!()
    }
    /// The clip's name.
    pub(crate) fn name(&self) -> &str {
        todo!()
    }
    /// The clip's length, seconds.
    pub(crate) fn length(&self) -> f32 {
        todo!()
    }
    /// Whether the clip poses node `node`.
    #[cfg(feature = "probes")]
    pub(crate) fn poses(&self, node: Entity) -> bool {
        todo!()
    }
    /// The clip it plays.
    pub(crate) fn clip(&self) -> &std::sync::Arc<asset_odyssey::anim::AnimationIr> {
        todo!()
    }
    /// How long a clip takes over from the one before it (seconds): its
    /// own transition time, else a quarter of a second (our
    /// chosen blend time for a clip that names none).
    pub(crate) fn transition(&self) -> f32 {
        todo!()
    }
    /// A bound node's place and turn `at` seconds in.
    fn local(
        &self,
        at: f32,
        (rest_t, rest_r, track): (Vec3, Quat, usize),
    ) -> (Vec3, Quat) {
        todo!()
    }
    /// The clip's name, as `model_fx` keys it (lowercase).
    pub(crate) fn clip_name(&self) -> String {
        todo!()
    }
    /// Poses the bound nodes as the clip has them `at` seconds in.
    pub(crate) fn pose(&self, at: f32, transforms: &mut impl Transforms) {
        todo!()
    }
    /// Poses the bound nodes of this clip and of `from` (another clip of
    /// the model, at its own time) `toward` (0 to 1) of the way from
    /// `from`'s pose to this one's: places lerped, turns slerped; a node
    /// one clip keys and the other does not mixes with its rest pose.
    pub(crate) fn pose_from(
        &self,
        at: f32,
        (from, from_at): (&Animator, f32),
        toward: f32,
        transforms: &mut impl Transforms,
    ) {
        todo!()
    }
    /// Mixes the clip `at` seconds in over the bound nodes' pose as it
    /// stands, `weight` (0 to 1) of the way: places lerped, turns slerped.
    pub(crate) fn pose_over(
        &self,
        at: f32,
        weight: f32,
        transforms: &mut impl Transforms,
    ) {
        todo!()
    }
    /// Adds the clip's motion `at` seconds in to the pose as it stands,
    /// `weight` (0 to 1) of it: each bound node of `turned` turns on by as
    /// much as the clip turns it from its first frame (in the node's own
    /// frame). Only nodes posed afresh this frame take it, or it would
    /// build up.
    pub(crate) fn add_over(
        &self,
        at: f32,
        weight: f32,
        turned: &[Entity],
        transforms: &mut impl Transforms,
    ) {
        todo!()
    }
    /// Puts the bound nodes back in their rest pose.
    pub(crate) fn rest(&self, transforms: &mut impl Transforms) {
        todo!()
    }
}
/// What a live blade (`BladeSpec::live`) should be this frame, by its
/// index in `LoadedScene::blades`; one past the end is out.
#[derive(Resource, Default)]
pub struct LiveBlades(pub Vec<LiveBlade>);
impl LiveBlades {
    pub fn get(&self, spec: usize) -> LiveBlade {
        todo!()
    }
}
/// Where each live blade was drawn this frame, by its index in
/// `LoadedScene::blades`: its hilt and tip in game space (metres), `None`
/// while it is out.
#[derive(Resource, Default)]
pub struct DrawnBlades(pub Vec<Option<[Vec3; 2]>>);
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LiveBlade {
    /// Lit: it grows to full length, as JA's cgame grows it
    /// (`asset_ja::Ignition`); out, it shrinks away.
    pub lit: bool,
    /// How long the trail segment it leaves this frame lasts (ms; 0: none).
    pub trail_ms: f32,
}
/// A live blade's state from frame to frame: its length, and where it
/// was the last frames, for its trail.
#[derive(Default)]
struct Live {
    ignition: asset_ja::Ignition,
    recent: std::collections::VecDeque<crate::viewer::TrailKey>,
}
/// The longest a trail segment lives (ms; a special's 2000 / 5).
const LONGEST_TRAIL_MS: f32 = 400.0;
impl Live {
    /// The blade's length (units) this frame, at `seconds`, toward `full`
    /// lit or 0 out.
    fn length(&mut self, lit: bool, seconds: f32, full: f32) -> f32 {
        todo!()
    }
    /// Adds the blade's place this frame to the trail (one key per frame,
    /// as the cgame adds one) and drops the segments gone by.
    fn trail(&mut self, key: crate::viewer::TrailKey) {
        todo!()
    }
}
/// A saber blade grown from its hilt each frame.
#[derive(Component)]
struct Blade {
    /// Its index in `LoadedScene::blades`.
    spec: usize,
    /// For a live blade, its state.
    live: Option<Live>,
    /// True for a non-lightsaber melee slash VFX (`BladeSpec::trail_only`).
    trail_only: bool,
    hilt: Entity,
    /// In the hilt's space (metres).
    origin: Vec3,
    dir: Vec3,
    length: f32,
    radius: f32,
    glow: QuadList,
    core: QuadList,
    /// (seconds, [Quake units, 0, 0]) keys, as `sample_position` reads
    /// them; empty for always `length`.
    extend: Vec<(f32, [f32; 3])>,
    period: f32,
    trail: Vec<crate::viewer::TrailKey>,
    trail_quads: QuadList,
    /// The trail's second shader stage, which Jedi Academy draws untinted
    /// as the white core of the trail.
    trail_core: Option<QuadList>,
    trail_color: [f32; 3],
    /// Seconds of the period the blade is drawn in; empty for always.
    shown: Vec<(f32, f32)>,
    /// Whether the glow and core meshes (or the shipped blade's), and the
    /// trail's, hold nothing now (so a blade that stays hidden is not
    /// rebuilt every frame).
    glow_empty: bool,
    trail_empty: bool,
    glow_entities: Vec<Entity>,
    trail_entities: Vec<Entity>,
    /// The blade its mod ships, drawn instead of the glow and core
    /// (`BladeSpec::meshes`); empty for JA's.
    shipped: Vec<Shipped>,
    /// How far the shipped blade's core reaches (`BladeSpec::reach`).
    reach: f32,
    /// The core and the glow drawn as tubes (`saber_capsule`), in place of
    /// JA's glow sprites and core quad. It is empty when the blade draws
    /// those.
    capsule: Vec<CapsulePart>,
}
/// One tube of a blade drawn by `saber_capsule`.
struct CapsulePart {
    part: crate::saber_capsule::Part,
    entity: Entity,
    material: Handle<crate::saber_capsule::CapsuleMaterial>,
}
/// The bounds of `saber_capsule::unit_box`.
const UNIT_BOX: bevy::camera::primitives::Aabb = bevy::camera::primitives::Aabb {
    center: bevy::math::Vec3A::ZERO,
    half_extents: bevy::math::Vec3A::ONE,
};
/// One mesh of a blade a mod ships: its vertices in the hilt's space, and
/// the mesh asset each frame writes where the hilt holds them.
struct Shipped {
    mesh: Handle<Mesh>,
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}
impl Shipped {
    /// Returns a vertex-transformed world-aligned blade mesh stretched to `stretch`
    /// length, from `origin` along `dir` (the hilt's space), centered around
    /// `center` in Bevy world space so the entity's transform holds its midpoint.
    fn mesh(
        &self,
        hilt: &GlobalTransform,
        (origin, dir): (Vec3, Vec3),
        stretch: f32,
        center: Vec3,
    ) -> Mesh {
        todo!()
    }
    /// Updates `asset` in-place when its position and normal buffers already match
    /// this shipped blade part, falling back to [`Self::mesh`] on first build or resize.
    fn write_mesh(
        &self,
        asset: &mut Mesh,
        hilt: &GlobalTransform,
        (origin, dir): (Vec3, Vec3),
        stretch: f32,
        center: Vec3,
    ) {
        todo!()
    }
}
/// A model moving on its own: its transform at times (seconds), within a
/// period.
#[derive(Component)]
struct FollowPath {
    keys: Vec<(f32, Vec3, Quat)>,
    period: f32,
}
/// A model shown only within these (from, to) seconds of each period.
#[derive(Component)]
struct ShownDuring {
    ranges: Vec<(f32, f32)>,
    period: f32,
}
/// Seconds into a repeating period (the time itself when there is none).
pub(crate) fn within(seconds: f32, period: f32) -> f32 {
    todo!()
}
fn show_during(
    time: Res<Time>,
    held: Res<AnimationTime>,
    mut models: Query<(&ShownDuring, &mut Visibility)>,
) {
    todo!()
}
/// Moves models along their paths: positions lerped, turns slerped between
/// keys, held before the first and after the last.
fn follow_paths(
    time: Res<Time>,
    held: Res<AnimationTime>,
    mut models: Query<(&FollowPath, &mut Transform)>,
) {
    todo!()
}
/// `part` as the scene draws a lightmapped mesh of a level, for a program
/// that changes such a mesh while it is shown (the level editor's rooms
/// tool) to put in the old one's place.
pub fn level_mesh(part: &asset_odyssey::model::MeshIr) -> Mesh {
    todo!()
}
/// `part` as a Bevy mesh: its positions, normals and diffuse UVs, the
/// lightmap's UVs when `lightmapped`; every triangle, or only `piece`'s
/// (corner indices into `part.positions`), its vertices numbered anew so
/// the mesh's bounds are the piece's.
pub(crate) fn odyssey_mesh(
    part: &asset_odyssey::model::MeshIr,
    usage: RenderAssetUsages,
    lightmapped: bool,
    piece: Option<&[u32]>,
) -> Mesh {
    todo!()
}
/// A see-through mesh's triangles grouped into the pieces that touch (share
/// a corner's place, to the millimetre), each piece its triangles' corner
/// indices in their order: a room's light panels, each one apart. One piece
/// when they all touch, or when there would be more than `MOST_PIECES`
/// (scattered glints are not worth a draw each).
fn see_through_pieces(positions: &[[f32; 3]], indices: &[u32]) -> Vec<Vec<u32>> {
    todo!()
}
/// Builds the material for one mesh of a mod-shipped lightsaber blade
/// (`BladeSpec::meshes`), kept unlit and unshadowed so directional lamp
/// shading and shadows never darken a 3D inner beam.
pub(crate) fn shipped_odyssey_material(
    image: Option<Handle<Image>>,
    part: &asset_odyssey::model::MeshIr,
    facts: &asset_odyssey::texture::TextureFacts,
    area: &crate::material::AreaLight,
) -> OdysseyMaterial {
    todo!()
}
/// How one mesh of a blade a mod ships is lit (`BladeSpec::meshes`), its
/// texture's facts `facts`. A mesh whose texture is a decal glows at full
/// light (`material::decal_glow`), as it does on any other model. The
/// Schematic Lightsaber Mod's blade cores are blended decal meshes with no
/// self-illumination. Lit by the area's lamps alone, they showed grey and
/// dark on the side away from the light.
pub(crate) fn shipped_lighting(
    part: &asset_odyssey::model::MeshIr,
    facts: &TextureFacts,
) -> Lighting {
    todo!()
}
/// How many times as bright one mesh of a blade a mod ships is drawn under
/// Enhanced lighting (`BLADE_CORE_GLOW`). Solid meshes without translucent
/// alpha coverage (whether `Surface::Opaque` or a `decal 1` `Surface::Blend`
/// 3D core like the Schematic Lightsaber Mod) receive `BLADE_CORE_GLOW` so
/// bloom spreads a colour halo around them. Additive planes and feathered
/// translucent alpha planes (`has_alpha`) stay at `1.0` so they composite in
/// gamma space through `legacy_blend` without `HDR_GLOW` blowing out faint
/// outer alpha texels into white slabs.
pub(crate) fn shipped_glow(surface: Surface, has_alpha: bool) -> f32 {
    todo!()
}
/// A mesh of quads. An empty one is given a single degenerate quad: Bevy's
/// mesh allocator logs use-after-free errors for meshes that go empty.
pub(crate) fn blade_mesh(mut positions: Vec<[f32; 3]>, mut uvs: Vec<[f32; 2]>) -> Mesh {
    todo!()
}
/// A blade's trail at `at` (seconds) from its keys, one per client frame
/// it was drawn: every two keys in a row are a segment, a quad from the
/// newer key's edge back to the older one's, showing for the newer key's
/// life and fading out over it, its texture sliding along as it ages.
/// Coloured `color`; none when no segment shows.
fn trail_quads(
    keys: &[crate::viewer::TrailKey],
    at: f32,
    color: [f32; 3],
) -> Option<Quads> {
    todo!()
}
/// The trail's untinted second stage over the same segments (JA's
/// `rgbGen identity`: white, with no fade of its own).
fn trail_core_quads(keys: &[crate::viewer::TrailKey], at: f32) -> Option<Quads> {
    todo!()
}
/// The trail's quads and, when the blade draws one (`with_core`), those of
/// its core over the same segments.
fn trail_and_core(
    keys: &[crate::viewer::TrailKey],
    at: f32,
    color: [f32; 3],
    with_core: bool,
) -> (Option<Quads>, Option<Quads>) {
    todo!()
}
fn trail_quads_of(
    keys: &[crate::viewer::TrailKey],
    at: f32,
    colour: impl Fn(f32) -> [f32; 4],
) -> Option<Quads> {
    todo!()
}
/// `blade_mesh` with vertex colours; never empty: an invisible quad keeps
/// the mesh allocated.
pub(crate) fn coloured_quads(
    mut positions: Vec<[f32; 3]>,
    mut uvs: Vec<[f32; 2]>,
    mut colours: Vec<[f32; 4]>,
) -> Mesh {
    todo!()
}
/// Triangles by `indices` with texture coordinates and colours (an
/// emitter's chunks); a degenerate quad when there are none, as
/// `coloured_quads`.
pub(crate) fn coloured_triangles(
    positions: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
) -> Mesh {
    todo!()
}
/// A repeatable stand-in for the game's per-frame random number in
/// [-1, 1], from the animation time and a counter, so held shots repeat.
fn flicker(seconds: f32, salt: u32) -> f32 {
    todo!()
}
/// Draws every saber blade this frame as JA's client draws one: a live
/// blade grows and shrinks with its ignition and leaves a trail key each
/// frame, a recorded one follows its clip's length and shown ranges. A lit
/// blade is two tubes from the hilt to the tip, a core and a glow
/// (`saber_capsule`). With `KJK_SABER_BLADE=sprites`, or when its textures
/// are missing, it is JA's row of camera-facing glow sprites from the tip
/// back to the hilt, each a little larger than the last, a larger sprite at
/// the hilt, and a core quad from the tip to a unit behind the hilt turned to
/// face the eye. The radii jitter a little each frame, and a blade still
/// growing or shrinking is drawn thicker. A blade its mod ships is its own
/// meshes instead, stretched along the blade to its length now. Fills
/// `DrawnBlades` and the `blade_ends` dump fact. Nothing happens without
/// exactly one scene camera.
#[allow(clippy::too_many_arguments)]
fn draw_blades(
    (time, held): (Res<Time>, Res<AnimationTime>),
    mut blades: Query<&mut Blade>,
    lives: Res<LiveBlades>,
    mut drawn: ResMut<DrawnBlades>,
    transforms: Query<
        &GlobalTransform,
        Without<crate::legacy_blend::DynamicLegacyBounds>,
    >,
    cameras: Query<&GlobalTransform, With<FlyCamera>>,
    mut stores: crate::model_fx::SprayStores,
    mut part_vis: Query<
        (
            &mut Visibility,
            &mut Transform,
            &mut GlobalTransform,
            &mut bevy::camera::primitives::Aabb,
            &mut crate::legacy_blend::DynamicLegacyBounds,
        ),
        Without<FlyCamera>,
    >,
    (mut lights, mut facts): (ResMut<BladeLights>, ResMut<DumpFacts>),
    mut capsules: ResMut<Assets<crate::saber_capsule::CapsuleMaterial>>,
) {
    todo!()
}
/// A lit blade's segment light from `origin` along `blade` (Bevy space), in
/// its `colour` eased toward white. Using one segment light in place of two
/// point lights halves combat shadow ray work per lightsaber while matching
/// brightness and giving line-shaped specular streaks.
fn blade_lights(
    origin: Vec3,
    blade: Vec3,
    colour: [f32; 3],
) -> impl Iterator<Item = GpuLight> {
    let colour = Vec3::from_array(colour).lerp(Vec3::ONE, BLADE_LIGHT_WHITE);
    let len = blade.length();
    let dir = if len > 1e-4 { blade / len } else { Vec3::Y };
    std::iter::once(GpuLight {
        position_radius: (origin + blade * BLADE_LIGHT_CENTRE)
            .extend(BLADE_LIGHT_RADIUS),
        color_multiplier: colour.extend(BLADE_LIGHT_STRENGTH),
        kind: material::fight_kind(false),
        way: dir.extend(len * BLADE_LIGHT_HALF),
        ..Default::default()
    })
}
/// Spawns a synthetic `backgroundgeometry` (`background: true`) MDL through
/// `ModelIr::from_model` and `Spawner::model` and verifies that room meshes
/// write depth, stay opaque, keep shadow reception, and join `RayRoom`, and
/// that non-room opaque meshes remain shadow casters.
#[cfg(feature = "probes")]
pub(crate) fn background_geometry_probe() -> Result<String, String> {
    todo!()
}
/// Visual regression probes for scene spawning (#1010 multi-hop headgear owner
/// tag resolution and dc1578531/gh998 centered blade bounds & opaque-only glow).
#[cfg(feature = "probes")]
pub fn visual_probes() -> sim::probe::Checks {
    todo!()
}
#[cfg(feature = "probes")]
pub fn alpha_mip_probes() -> sim::probe::Checks {
    todo!()
}
#[cfg(feature = "probes")]
fn headgear_owner_tag_probe() -> Result<String, String> {
    todo!()
}
#[cfg(feature = "probes")]
fn blade_centering_and_glow_probe() -> Result<String, String> {
    todo!()
}
#[cfg(feature = "probes")]
fn creature_weapon_fallback_probe() -> Result<String, String> {
    todo!()
}
#[cfg(feature = "probes")]
fn dead_klm_fallback_probe() -> Result<String, String> {
    todo!()
}
#[cfg(feature = "probes")]
fn binary_cutout_promotion_guards_probe() -> Result<String, String> {
    todo!()
}
#[cfg(feature = "probes")]
fn mode_swap_restores_classic_cutout_probe() -> Result<String, String> {
    todo!()
}
#[cfg(feature = "probes")]
fn mip0_untouched_probe() -> Result<String, String> {
    todo!()
}
#[cfg(feature = "probes")]
fn bc3_in_place_mode_safety_probe() -> Result<String, String> {
    todo!()
}
#[cfg(feature = "probes")]
fn thin_fence_distant_coverage_probe() -> Result<String, String> {
    todo!()
}
#[cfg(feature = "probes")]
fn shared_images_variant_isolation_probe() -> Result<String, String> {
    todo!()
}
#[cfg(feature = "probes")]
fn flipbook_cutout_rescaled_all_frames_probe() -> Result<String, String> {
    todo!()
}
/// A 4×4 opaque grey texture, for the batching probes.
#[cfg(feature = "probes")]
fn batching_probe_texture() -> TextureIr {
    todo!()
}
/// A node of a batching probe's model: `name` under `parent`, moved by `x` metres.
#[cfg(feature = "probes")]
fn batching_probe_node(
    name: &str,
    parent: Option<usize>,
    x: f32,
) -> asset_odyssey::model::NodeIr {
    todo!()
}
/// One triangle on `node`, textured "wall", at `alpha`.
#[cfg(feature = "probes")]
fn batching_probe_mesh(node: usize, alpha: f32) -> asset_odyssey::model::MeshIr {
    todo!()
}
/// A static model of `nodes` and `meshes` with `animations`, for the batching probes.
#[cfg(feature = "probes")]
fn batching_probe_model(
    nodes: Vec<asset_odyssey::model::NodeIr>,
    meshes: Vec<asset_odyssey::model::MeshIr>,
    animations: Vec<asset_odyssey::anim::AnimationIr>,
) -> Placed {
    todo!()
}
/// A clip named "default" that turns the node `node`.
#[cfg(feature = "probes")]
fn batching_probe_clip(node: &str) -> asset_odyssey::anim::AnimationIr {
    todo!()
}
/// Spawns `models` (each with its index and whether it is a room, at its
/// own offset) through one `Spawner` that `setup` prepares, and gives the
/// world and what `read` reads off the spawner's tally.
#[cfg(feature = "probes")]
fn batching_probe_spawn<T>(
    setup: impl FnOnce(&mut Spawner),
    models: &[(&Placed, usize, bool, Transform)],
    read: impl FnOnce(&Tally) -> T,
) -> (World, T) {
    todo!()
}
/// The mesh entities `world` holds, each with its transform and mesh.
#[cfg(feature = "probes")]
fn batching_probe_meshes(world: &mut World) -> Vec<(Transform, Mesh, bool)> {
    todo!()
}
/// A room of three opaque parts on three nodes: one merged mesh with every
/// triangle where its node holds it, its node entities pruned.
#[cfg(feature = "probes")]
fn room_merge_probe() -> Result<String, String> {
    todo!()
}
/// A room whose fan node a clip turns, with a see-through part: the fan and
/// its blade keep meshes of their own, and so does the see-through part.
#[cfg(feature = "probes")]
fn dynamic_and_transparent_unmerged_probe() -> Result<String, String> {
    todo!()
}
/// A room with no clips and a see-through part: its nodes are pruned, and
/// the see-through part hangs from the model's root at its node's place.
#[cfg(feature = "probes")]
fn pruned_room_see_through_probe() -> Result<String, String> {
    todo!()
}
/// A placeable whose lid node a conversation's stunt clip names: the lid
/// keeps a mesh of its own, so the cutscene can still move it.
#[cfg(feature = "probes")]
fn stunt_node_unmerged_probe() -> Result<String, String> {
    todo!()
}
/// Five copies of one placeable: one shared mesh for all of them.
#[cfg(feature = "probes")]
fn mesh_cache_dedup_probe() -> Result<String, String> {
    todo!()
}
