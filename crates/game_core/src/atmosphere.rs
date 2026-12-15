//! An area's air, drawn only for the view: rising steam, far speeder
//! traffic, soft beams of lamp light and the falling rain, as its look file
//! sets them (`look_file::AreaLook`). It also hands the fog grid the area's
//! tuning. An area without a look file that sets air or weather has none
//! of it, and until such an area loads, no weather pipeline is compiled
//! (`WeatherAndFogPlugin`). Never read by `sim`.
use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::Aabb;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crate::lifecycle_view::SceneCamera;
use crate::look_file::LightCone;
use crate::material::{AreaLight, Lighting, OdysseyMaterial, Surface};
use crate::rain_fall::{RainMaterial, RainSetup};
use crate::scene::{SceneContent, SceneEntity, game_to_bevy};
#[derive(Component)]
struct AtmosphereEntity;
/// View-only steam billboard puff driven purely in the render/view world.
#[derive(Component)]
struct SteamPuff {
    origin_bevy: Vec3,
    radius: f32,
    height: f32,
    phase: f32,
    speed: f32,
    sway_seed: f32,
    base_alpha: f32,
    tint: [f32; 3],
    material: Handle<OdysseyMaterial>,
}
/// A far speeder's glowing streak (`[[traffic]]`), drawn only for the view.
#[derive(Component)]
struct TrafficStreak {
    center_bevy: Vec3,
    rx: f32,
    rz: f32,
    angle0: f32,
    omega: f32,
    y_offset: f32,
    length: f32,
    width: f32,
}
/// View-only soft Gaussian volumetric light-shaft billboard (zero hard cone edges!).
#[derive(Component)]
struct LightBeam {
    origin_bevy: Vec3,
    dir_bevy: Vec3,
    length: f32,
    width: f32,
    /// The fog grid draws this lamp's light in the air instead, so the card
    /// is hidden while the grid runs.
    to_grid: bool,
}
/// The card and the textures the air is drawn with, made once.
#[derive(Resource, Default)]
struct AtmosphereAssets {
    mesh: Option<Handle<Mesh>>,
    texture: Option<Handle<Image>>,
    streak_tex: Option<Handle<Image>>,
    cone_tex: Option<Handle<Image>>,
}
fn make_steam_texture() -> Image {
    todo!()
}
/// Tapered additive light-streak texture for distant speeder traffic:
/// bright glowing headlight/engine core near u=0.88 with silky fading tail to u=0.0.
fn make_streak_texture() -> Image {
    todo!()
}
/// Soft 2D Gaussian volumetric beam billboard texture (zero hard edges from any angle!).
/// U in [0..1] = across beam width (tapers from narrow top to wide soft Gaussian bottom),
/// V in [0..1] = along beam length (0 = lamp fixture, 1 = smooth misty fade-out).
fn make_cone_texture() -> Image {
    todo!()
}
fn make_unit_quad() -> Mesh {
    todo!()
}
#[allow(clippy::too_many_arguments)]
fn spawn_atmosphere(
    mut commands: Commands,
    scene: Option<Res<SceneContent>>,
    mut steam_assets: ResMut<AtmosphereAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<OdysseyMaterial>>,
    mut rain_materials: ResMut<Assets<RainMaterial>>,
    mut fog_grid: ResMut<crate::fog_grid::FogGridArea>,
    (
        old_atmos,
        drawn,
    ): (Query<Entity, With<AtmosphereEntity>>, Option<Res<RainInProfile>>),
) {
    todo!()
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_atmosphere(
    (time, held): (Res<Time>, Res<console::AnimationTime>),
    cameras: Query<&GlobalTransform, SceneCamera>,
    mut puffs: Query<
        (&SteamPuff, &mut Transform),
        (Without<TrafficStreak>, Without<LightBeam>),
    >,
    mut streaks: Query<
        (&TrafficStreak, &mut Transform),
        (Without<SteamPuff>, Without<LightBeam>),
    >,
    mut beams: Query<
        (&LightBeam, &mut Transform, &mut Visibility),
        (Without<SteamPuff>, Without<TrafficStreak>),
    >,
    (
        mut materials,
        mut animated,
    ): (ResMut<Assets<OdysseyMaterial>>, ResMut<crate::material::Animated>),
    air: Res<crate::fog_grid::FogGridFrame>,
    beam_maps: Res<crate::fog_beams::BeamMaps>,
) {
    todo!()
}
/// Whether the game started with the falling rain's and the runoff's
/// material plugins (`rain_materials_wanted`). Without them, whose systems
/// would run every frame in every area, the rain and the runoff are not
/// spawned. A profile with rain in its look files chosen later in the menu
/// draws its fog, puddles and wet surfaces at once, and its falling rain
/// and runoff after the game starts again.
#[derive(Resource, Clone, Copy, Default)]
pub struct RainInProfile(pub bool);
/// Whether the game starts with the rain's material plugins: kjk Studio
/// always does, since its projects are mod folders whose look files can
/// appear while it runs; a run does when a mod of its profile has a look
/// file with rain, or when the area it starts in has one
/// (`kjk module --profile`). A look file that only tunes texture maps adds
/// no plugin.
pub fn rain_materials_wanted(
    profile: Option<&crate::profile::LoadedProfile>,
    scene: Option<&crate::viewer::LoadedScene>,
    studio: bool,
) -> bool {
    todo!()
}
/// Whether the game starts with the rain's material plugins
/// (`RainInProfile`). A run that does not say has none.
pub(crate) fn rain_in_profile(app: &App) -> bool {
    todo!()
}
/// Whether the loaded area's look file sets air or weather
/// (`look_file::Look::area`). Until one does, the fog grid, the sky haze
/// and the splashes queue no pipeline (`queue_weather_pipelines`).
#[derive(
    Resource,
    bevy::render::extract_resource::ExtractResource,
    Clone,
    Copy,
    Default
)]
#[extract_app(bevy::render::RenderApp)]
pub struct WeatherWanted(pub bool);
fn follow_weather_wanted(scene: Res<SceneContent>, mut wanted: ResMut<WeatherWanted>) {
    todo!()
}
/// Where `WeatherWanted` follows a new area: after `scene::spawn_scene`,
/// before the weather's `Update` systems.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct WeatherFollowed;
/// Where the area's steam, traffic, light cones and falling rain are
/// spawned (`spawn_atmosphere`), which also gives the fog grid its tuning.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct AtmosphereSpawned;
/// Whether the weather's per-frame systems run: while the loaded area wants
/// weather, on the frame that changes, and on the frame a new area arrives,
/// so each can put itself away. A game without such an area runs none of
/// them. The change of `WeatherWanted` reaches every schedule of that frame
/// in order, even when the area itself changed in `Last` (as kjk Studio
/// does when it opens a project).
pub(crate) fn weather_on(
    wanted: Res<WeatherWanted>,
    scene: Option<Res<SceneContent>>,
) -> bool {
    todo!()
}
/// Whether the render world's weather passes run: while the loaded area
/// wants weather (the extracted `WeatherWanted`).
pub(crate) fn weather_drawn(wanted: Option<Res<WeatherWanted>>) -> bool {
    todo!()
}
/// Whether a weather pass should queue its pipelines (`P`) now: an area
/// wants weather and they are not queued yet. Once queued, they stay.
pub(crate) fn queue_weather_pipelines<P: Resource>(
    wanted: Option<Res<WeatherWanted>>,
    pipeline: Option<Res<P>>,
) -> bool {
    todo!()
}
/// The weather and fog of look files (`docs/WEATHER-AND-FOG.md`): the
/// rain map and the weather profile, the fog grid and its beams, the sky
/// haze, the falling rain with its splashes and runoff, and the steam,
/// traffic and light cones. Look files come from the profile's mods
/// (`look_file`). An area without a look file that sets air or weather
/// runs none of the per-frame work and keeps no GPU memory of it, and the
/// passes' pipelines are queued only when the first such area loads.
pub struct WeatherAndFogPlugin;
impl Plugin for WeatherAndFogPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
