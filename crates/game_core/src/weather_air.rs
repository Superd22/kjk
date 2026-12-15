//! The area's weather profile: how its air looks in each weather, and the
//! one rain intensity that the game's own weather roll (`weather.rs`) and
//! the look file's rain (`rain_fall`, `rain_splashes`, `rain_runoff`, the
//! wet surfaces and puddles of `odyssey.wesl`) share.
//!
//! A profile's defaults come from the area file: the fog's distances and
//! colour, the chances of rain and snow, and the wind. The look file's
//! `[weather]` table can override any of it. It lives in the look file
//! because the look file already holds the area's fog, rain and fog grid,
//! so an area's whole weather is tuned in one file.
//!
//! Every frame the rain intensity moves toward the weather the roll gives:
//! up to the profile's `rain` while it rains, down to 0 when it stops, over
//! `rise` seconds. The intensity then sets:
//!
//! - how many raindrops fall and how many splashes land;
//! - how wet surfaces are, how full the puddles are and how many rings the
//!   drops make on them;
//! - how much water runs off roofs and hulls;
//! - the fog: its distances, its colour and the height fog;
//! - the fog grid's air: how dense it is, the colour it gives to light, its
//!   own glow and how much of the sun it scatters.
//!
//! A value that follows the rain is given at three points: in clear
//! weather, at the profile's `rain`, and in a downpour (rain 1). Between
//! them it is drawn on straight lines. The look file's own values are the
//! ones at the profile's `rain`, so an area looks exactly as its look file
//! made it when it rains as hard as the look file says.
//!
//! An area without a look file, or whose look file sets no air or weather,
//! has no profile: its weather, its fog and its clear colour stay as the
//! area file makes them.
//!
//! Two switches are for tests and films (`docs/RUN.md`). `KJK_WEATHER`
//! forces the roll of an area with a profile: `rain`, `snow`, `clear`, or
//! `roll` (the default). `KJK_WEATHER_ROLL_S` makes the roll of such an area
//! come every that many seconds instead of every 300, to watch it change.
//!
//! A film script's `rain` command (`console::RainSet`) sets how hard it
//! rains on the film clock instead, whatever the roll gives, so a film can
//! show the rain coming slowly. The fog, the puddles and the wet surfaces
//! follow it as they follow the weather.
use asset_odyssey::module::AreaWeather;
use asset_odyssey::weather::Fall;
use bevy::prelude::*;
use bevy::render::storage::ShaderBuffer;
use crate::rain::{RAIN_MAP_PARAMS, RainIntensity, RainMapParams};
use crate::scene::{SceneContent, game_to_bevy};
/// How many fog pockets and steam plumes the fog grid takes.
pub const MAX_POCKETS: usize = 24;
/// What is in the air.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AirKind {
    /// Nothing set: the air keeps the fog grid's own look.
    #[default]
    Plain,
    Rain,
    Mist,
    Dust,
    Sand,
    Snow,
    Ash,
}
impl AirKind {
    fn named(name: &str) -> Option<AirKind> {
        todo!()
    }
    /// The colour this air gives to the light it scatters. Dust and sand
    /// are warm, rain and mist grey-blue.
    fn colour(self) -> Vec3 {
        todo!()
    }
}
/// A value that follows the rain: its value in clear weather, at the
/// profile's rain, and in a downpour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curve<T> {
    pub clear: T,
    pub at_rain: T,
    pub downpour: T,
}
impl<T: Copy> Curve<T> {
    pub fn constant(value: T) -> Self {
        todo!()
    }
}
impl<T> Curve<T>
where
    T: Copy + std::ops::Sub<Output = T> + std::ops::Add<Output = T>
        + std::ops::Mul<f32, Output = T>,
{
    /// The value at rain `r`, with the profile's rain at `level`. At
    /// `level` itself it is `at_rain`, exactly.
    pub fn at(&self, r: f32, level: f32) -> T {
        todo!()
    }
}
/// A place where the air is denser, such as a pit full of smog or a steam
/// plume, in Bevy space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pocket {
    /// Where its foot is.
    pub at: Vec3,
    pub radius: f32,
    /// How far up from its foot it reaches (0 for a ball).
    pub height: f32,
    /// The density it adds at its middle, per metre.
    pub density: f32,
}
/// An area's weather profile (the look file's `[weather]` table over the
/// area file's values).
#[derive(Clone, Debug)]
pub struct WeatherProfile {
    pub air: AirKind,
    /// The chances of rain, snow and lightning in each roll, and the wind
    /// power, as the area file gives them or the look file overrides them.
    pub chances: AreaWeather,
    /// The wind, metres a second in Bevy space. The game's rain and snow,
    /// the look file's rain and runoff, and the fog grid's drifting air all
    /// take it.
    pub wind: Vec3,
    /// The profile's own rain (`rain`, else the look file's): the rain at
    /// which a three-valued setting takes its middle value.
    pub anchor: f32,
    /// The rain the look file's surfaces, drops and runoff are made for
    /// (`[rain]`'s `rain_intensity`).
    pub authored: f32,
    /// How many seconds the rain takes to rise or die away.
    pub rise_s: f32,
    /// The fog grid's density, per metre.
    pub density: Curve<f32>,
    pub fog_near: Curve<f32>,
    pub fog_far: Curve<f32>,
    /// The distance fog's colour, as the look file or the area file gives it.
    pub fog_colour: Curve<Vec3>,
    /// The height fog's density (the look file's `height_fog_density`).
    pub height_fog: Curve<f32>,
    /// The colour the air gives to the light it scatters.
    pub colour: Curve<Vec3>,
    /// The air's own glow: the sky's and the area's light it scatters
    /// everywhere under open sky, linear.
    pub ambient: Curve<Vec3>,
    /// How much of the sun's light the air scatters under open sky.
    pub sun: Curve<f32>,
    /// The fog grid's air thins with height above `floor` (Bevy y): it
    /// halves every `scale` metres. A scale of 0 keeps it the same at
    /// every height.
    pub height_floor: f32,
    pub height_scale: f32,
    /// How much the air's density wavers as the wind blows it, from 0 (it
    /// does not) to 1.
    pub wisps: f32,
    /// Places where the air is denser, the steam plumes among them.
    pub pockets: Vec<Pocket>,
}
fn num(value: &toml_edit::Value) -> Option<f32> {
    todo!()
}
fn colour_of(value: &toml_edit::Value) -> Option<Vec3> {
    todo!()
}
/// A number, or three numbers for clear weather, the profile's rain and a
/// downpour.
fn number_curve(table: &toml_edit::Table, key: &str) -> Option<Curve<f32>> {
    todo!()
}
/// A colour, or three colours for clear weather, the profile's rain and a
/// downpour.
fn colour_curve(table: &toml_edit::Table, key: &str) -> Option<Curve<Vec3>> {
    todo!()
}
/// The fog an area's surfaces are made with: the area file's `fog`, under
/// the look file's `fog_*` values (`viewer::LoadedScene::area_light`).
pub fn look_fog(
    mut fog: Option<crate::material::Fog>,
    look: Option<&crate::look_file::AreaLook>,
) -> Option<crate::material::Fog> {
    todo!()
}
/// The weather that `KJK_WEATHER` forces, if any.
pub fn forced() -> Option<Fall> {
    todo!()
}
/// How often the weather of an area with a profile is rolled again, in
/// milliseconds (`KJK_WEATHER_ROLL_S`, else the executable's 300 s).
pub fn roll_ms() -> u64 {
    todo!()
}
use crate::look_file::{number, puddle_fill, rain_amount, wet_share};
impl WeatherProfile {
    /// The profile of `scene`, with its look file's air and weather `look`
    /// and that file's table `doc`.
    pub fn new(
        scene: &crate::viewer::LoadedScene,
        look: &crate::look_file::AreaLook,
        doc: &toml_edit::Table,
    ) -> WeatherProfile {
        todo!()
    }
}
/// The area's profile and what its surfaces were made with.
#[derive(Resource, Default)]
pub struct AreaProfile {
    pub profile: Option<WeatherProfile>,
    /// The fog the surfaces were made with.
    made_fog: Option<crate::material::Fog>,
    made_height_fog: f32,
    /// Whether the look file draws its own rain.
    look_rain: bool,
    /// The sun's way (toward it) and linear colour, Bevy space.
    pub sun: Option<(Vec3, Vec3)>,
}
/// The air now, for the fog grid (`fog_grid.rs`) and the volumetrics pass.
#[derive(Clone, Debug, PartialEq)]
pub struct Air {
    pub density: f32,
    pub colour: Vec3,
    pub ambient: Vec3,
    /// The sun's way toward it, and its light the air scatters (linear).
    pub sun_way: Vec3,
    pub sun: Vec3,
    pub height_floor: f32,
    pub height_scale: f32,
    pub wisps: f32,
    pub wind: Vec3,
    pub pockets: Vec<Pocket>,
}
/// The weather now: the rain's intensity and what it sets.
#[derive(Resource, Default)]
pub struct AirNow {
    /// From 0 (dry) to 1 (a downpour).
    pub intensity: f32,
    /// The same for the air when snow falls, or rain.
    pub air_intensity: f32,
    /// What the roll gives now.
    pub fall: Fall,
    /// Whether the intensity has been set for this area yet.
    started: bool,
    /// The air for the fog grid; `None` without a profile.
    pub air: Option<Air>,
    last_params: Option<RainMapParams>,
}
impl AreaProfile {
    /// The wind the game's own rain and snow drift with (game space), or
    /// `None` without a profile.
    pub fn wind_game(&self) -> Option<Vec2> {
        todo!()
    }
}
pub struct WeatherAirPlugin;
impl Plugin for WeatherAirPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
/// Reads the new area's profile.
fn load(
    scene: Res<SceneContent>,
    mut area: ResMut<AreaProfile>,
    mut now: ResMut<AirNow>,
) {
    todo!()
}
/// Moves the rain toward the weather the roll gives, and hands what it
/// sets to the surfaces, the rain, the splashes, the runoff and the air.
#[allow(clippy::too_many_arguments)]
pub(crate) fn step(
    time: Res<Time>,
    area: Res<AreaProfile>,
    weather: Res<crate::weather::WeatherNow>,
    mut now: ResMut<AirNow>,
    mut intensity: ResMut<RainIntensity>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    map_params: Res<crate::rain::MapParams>,
    mut clear: Option<ResMut<crate::scene::AreaFogColor>>,
    mut rains: Option<ResMut<Assets<crate::rain_fall::RainMaterial>>>,
    mut runoff: Option<ResMut<crate::rain_runoff::RunoffShare>>,
    (mut facts, dump_due): (ResMut<console::DumpFacts>, Res<console::DumpDue>),
    (timeline, scripted): (Res<console::Timeline>, Res<console::RainSet>),
) {
    todo!()
}
