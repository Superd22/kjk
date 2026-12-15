//! An area's look file: `looks/<module>.toml` in a mod of the profile,
//! which a texture pack, a remaster or a kjk Studio project ships to tune
//! how its area is drawn. The latest mod in the load order that has the
//! file wins, whether it is a mod folder or a packed mod
//! (`Resolver::mod_file`). An area without one is drawn with the defaults.
//! Texture packs tune their maps in it (`material_maps`), and the area its
//! air and weather (`AreaLook`). The file is read once, on the loader
//! thread, when its area loads (`Look::read`), and every part of the game
//! reads it from the loaded scene (`viewer::LoadedScene::look`). Never read
//! by `sim`.
use std::sync::Arc;
use bevy::prelude::*;
use vfs::resolver::Resolver;
/// The look file of `module` from the profile's mods, when one has it. A
/// file that does not read or does not parse is reported and left out.
pub fn load(resolver: &Resolver, module: &str) -> Option<toml_edit::DocumentMut> {
    todo!()
}
/// The keys and tables of a look file that give its area air or weather.
/// A file with none of them, such as one that tunes only texture maps
/// (`docs/TEXTURE-MAPS.md`), leaves the area's air and weather alone.
const WEATHER_KEYS: [&str; 18] = [
    "fog_color",
    "fog_colour",
    "fog_near",
    "fog_far",
    "height_fog_density",
    "water_amount",
    "wetness",
    "rain",
    "rain_zone",
    "rain_splashes",
    "rain_runoff",
    "weather",
    "fog_grid",
    "beam",
    "sky_haze",
    "steam",
    "traffic",
    "cone",
];
/// An area's look file, read and parsed once when its area loads.
#[derive(Debug)]
pub struct Look {
    /// The file's whole table, which each part of the game reads its own
    /// keys from.
    pub table: toml_edit::Table,
    /// Its air and weather, or none when it sets no key of them
    /// (`WEATHER_KEYS`).
    pub area: Option<AreaLook>,
    /// The camera's far plane in the area, in metres (`view_far`), for a
    /// sky that stands farther than Bevy's 1,000 m. None keeps 1,000 m.
    pub view_far: Option<f32>,
    /// The visual settings it tunes for the area (`VisualSettings::in_area`).
    pub visual: crate::visual_settings::AreaVisual,
}
impl Look {
    /// The look file of `module` from the profile's mods, read and parsed,
    /// when one has it.
    pub fn read(resolver: &Resolver, module: &str) -> Option<Arc<Look>> {
        todo!()
    }
    /// The look of a file whose text is `text`, or why it does not parse.
    pub fn parse(text: &str) -> Result<Look, String> {
        todo!()
    }
    /// The look of a file whose table is `table`.
    pub fn of(table: toml_edit::Table) -> Look {
        todo!()
    }
    /// Its air and weather, when it sets them.
    pub fn area(look: Option<&Look>) -> Option<&AreaLook> {
        todo!()
    }
    /// Whether it has rain (`[rain]` with drops), which the falling rain
    /// and the runoff need. Their material plugins are added only for a
    /// profile with such a file (`profile_has_rain`).
    pub fn has_rain(&self) -> bool {
        todo!()
    }
}
/// The number `key` holds in `table`, whether written as a float or as an
/// integer. A key that holds something else, or a number that is not
/// finite, is reported and left out.
pub fn number(table: &toml_edit::Table, key: &str) -> Option<f32> {
    todo!()
}
/// Three numbers `key` holds in `table` as an array `[x, y, z]`, such as a
/// position. A key that holds anything else is reported and left out.
pub fn vec3(table: &toml_edit::Table, key: &str) -> Option<[f32; 3]> {
    todo!()
}
/// `value` as a finite number, whether written as a float or an integer.
pub(crate) fn finite(value: &toml_edit::Value) -> Option<f32> {
    todo!()
}
/// Two numbers `key` holds in `table`, such as a wind.
pub fn vec2(table: &toml_edit::Table, key: &str) -> Option<[f32; 2]> {
    todo!()
}
/// A count `key` holds in `table`.
fn count(table: &toml_edit::Table, key: &str) -> Option<i64> {
    todo!()
}
/// One rising steam plume (`[[steam]]`), drawn only for the view.
#[derive(Clone, Debug)]
pub struct SteamPlume {
    /// Where it starts, in game coordinates, metres.
    pub pos: [f32; 3],
    /// How far its puffs spread, in metres.
    pub radius: f32,
    /// How high it rises, in metres.
    pub height: f32,
    /// How many puffs make the column.
    pub puffs: usize,
    /// The most a puff hides of what lies behind it, from 0 to 1.
    pub alpha: f32,
    pub tint: [f32; 3],
    /// How fast it rises, in metres a second.
    pub speed: f32,
}
/// One lane of far speeder traffic (`[[traffic]]`): glowing streaks that
/// circle an ellipse in the sky.
#[derive(Clone, Debug)]
pub struct TrafficLane {
    /// The ellipse's centre, in game coordinates, metres.
    pub center: [f32; 3],
    /// Its two radii, in metres.
    pub radius_x: f32,
    pub radius_y: f32,
    /// How many streaks circle it.
    pub count: usize,
    /// How fast they go, in metres a second. A negative speed turns the
    /// other way.
    pub speed: f32,
    /// A streak's length and width, in metres.
    pub length: f32,
    pub width: f32,
    pub tint: [f32; 3],
    pub alpha: f32,
}
/// One soft beam of lamp light in the air (`[[cone]]`), drawn as a glowing
/// card that turns to the camera.
#[derive(Clone, Debug)]
pub struct LightCone {
    /// The lamp, in game coordinates, metres.
    pub pos: [f32; 3],
    /// Where the beam points, in game coordinates.
    pub dir: [f32; 3],
    pub length: f32,
    pub top_radius: f32,
    pub bottom_radius: f32,
    pub tint: [f32; 3],
    pub alpha: f32,
    /// The fog grid draws this lamp's light in the air instead of the card
    /// (`fog_grid = true`), so the card is hidden while the grid runs.
    pub to_grid: bool,
}
impl LightCone {
    /// The cone in Bevy space, as the rain and its runoff take it: its
    /// apex, its unit way, its length, the cosine of its half angle, and
    /// its colour.
    pub fn in_bevy(&self) -> (Vec3, Vec3, f32, f32, Vec3) {
        todo!()
    }
}
/// The falling rain (`[rain]`, `rain_fall`), drawn only inside `zones`.
#[derive(Clone, Debug)]
pub struct RainConfig {
    /// The drops of the middle, near and far layers at a rain amount of 1
    /// (`count`, `near_count` and `far_count`).
    pub per_amount: [usize; 3],
    /// The drops of the middle layer, the near layer and the far haze at
    /// the look file's own rain (`AreaLook::rain_intensity`).
    pub count: usize,
    pub near_count: usize,
    pub far_count: usize,
    /// Half the middle layer's width round the camera, and its height, in
    /// metres.
    pub radius: f32,
    pub height: f32,
    pub speed: f32,
    /// The wind, in game coordinates `(x, y)`, metres a second.
    pub wind: [f32; 2],
    /// How long a streak lasts on the screen, in seconds.
    pub streak: f32,
    /// A middle-layer drop's width, in metres.
    pub width: f32,
    pub alpha: f32,
    pub tint: [f32; 3],
    /// The light every drop has, lit or not.
    pub ambient: [f32; 3],
    /// How strongly the area's lamps and the light cones light the drops.
    pub light_gain: f32,
    pub cone_gain: f32,
    /// How bright the far haze of rain is against the middle layer.
    pub haze: f32,
    /// How the drops take their light from what is round them.
    pub lit: crate::rain_fall::RainLit,
    /// The boxes, in game coordinates (`[[rain_zone]]`'s `min` and `max`),
    /// where rain falls.
    pub zones: Vec<([f32; 3], [f32; 3])>,
}
/// What an area's look file sets for its air and weather: its fog, its
/// rain, puddles and wet surfaces, its steam, traffic and light beams, its
/// fog grid and its sky haze. An area without a look file has none of it.
#[derive(Clone, Debug, Default)]
pub struct AreaLook {
    /// The distance fog's colour and distances, over the area file's.
    pub fog_color: Option<[f32; 3]>,
    pub fog_near: Option<f32>,
    pub fog_far: Option<f32>,
    /// How dense the fog is that fills low ground, such as a pit, and the
    /// height in Bevy's Y, metres, where it starts. 0 without such fog.
    pub height_fog_density: f32,
    pub height_fog_floor_y: f32,
    /// Where the fog of low ground gives way to a thinner fog over the far
    /// sky, in metres from the camera: it starts at x and is whole at y,
    /// and z is the most fog the far sky keeps. All 0 without such a sky
    /// (`sky_fog_start`, `sky_fog_end` and `sky_fog_most`).
    pub sky_fog: Vec3,
    /// How far above or below `height_fog_floor_y` puddles still form, in
    /// metres, with the fog of low ground. 0 lets them form at any height
    /// (`puddle_band`).
    pub puddle_band: f32,
    /// The least roughness of a room's floor where no puddle lies, so the
    /// floor between the puddles asks for no reflection. 0 keeps every
    /// floor's own roughness (`dry_floor_roughness`).
    pub dry_floor_roughness: f32,
    /// How much of the floor under open sky the puddles cover, from 0 to 1,
    /// at the look file's own rain.
    pub water_amount: f32,
    /// How rain wets every surface under it: x how wet, from 0 (dry) to 1,
    /// y the share of its colour the most porous surface keeps, z how
    /// bright the lights' highlights on the water film are, w how strongly
    /// water runs down walls and hulls in streaks. x is 1 when the look has
    /// rain and 0 otherwise, unless `wetness` sets it.
    pub wet: Vec4,
    /// The rain the look file is tuned for (`[rain]`'s `rain_intensity`),
    /// from 0 (stopped) to 1 (a downpour). 1 when unset. The counts of the
    /// rain, `wet` and `water_amount` are made for it, and the weather
    /// (`weather_air`) scales them from there.
    pub rain_intensity: f32,
    pub steam: Vec<SteamPlume>,
    pub traffic: Vec<TrafficLane>,
    pub cones: Vec<LightCone>,
    pub rain: Option<RainConfig>,
    /// The fog grid's tuning (`[fog_grid]`), which turns the grid on in the
    /// area unless `KJK_FOG_GRID` is `off`.
    pub fog_grid: Option<crate::fog_grid::FogGridLook>,
    /// The sky's light in the far haze (`[sky_haze]`).
    pub sky_haze: Option<crate::sky_haze::SkyHazeLook>,
}
impl RainConfig {
    /// The rain's boxes in Bevy space, each as its lowest and its highest
    /// corner.
    pub fn zones_in_bevy(&self) -> Vec<(Vec3, Vec3)> {
        todo!()
    }
}
impl AreaLook {
    /// How much rain falls against the look file's drop counts and splash
    /// rate: 1 at an intensity of 0.6 (heavy rain), 2.5 at 1 (a downpour)
    /// and 0.2 at 0.25 (light rain).
    pub fn rain_amount(&self) -> f32 {
        todo!()
    }
}
/// How much rain falls at intensity `r`, from 0 (stopped) to 1 (a
/// downpour), against a look file's drop counts and splash rate: 1 at 0.6
/// (heavy rain), 2.5 at 1 and 0.2 at 0.25 (light rain).
pub fn rain_amount(r: f32) -> f32 {
    todo!()
}
/// How wet surfaces are at rain amount `amount`, against fully wet.
/// Surfaces are soaked well before a downpour, and dry when no rain falls.
pub fn wet_share(amount: f32) -> f32 {
    todo!()
}
/// How full the puddles are at rain amount `amount`, against the look
/// file's `water_amount`. They fill up to heavy rain and spread only a
/// little past it.
pub fn puddle_fill(amount: f32) -> f32 {
    todo!()
}
/// The air and weather that a look file's `table` sets.
pub fn area_of(table: &toml_edit::Table) -> AreaLook {
    todo!()
}
/// The falling rain of a look file whose `[rain]` table is `rain`, or none
/// when its `count` is 0.
fn rain_config(table: &toml_edit::Table, rain: &toml_edit::Table) -> Option<RainConfig> {
    todo!()
}
/// Whether an enabled mod of `loaded` holds a look file
/// (`looks/<module>.toml`) with rain (`Look::has_rain`), whether it is a mod
/// folder or a packed mod. A look file that only tunes texture maps does
/// not count. A packed mod is read from the profile's opened sources, never
/// from disk again. The game asks this once when it starts
/// (`atmosphere::rain_materials_wanted`), and a profile has only a few look
/// files to parse.
pub fn profile_has_rain(loaded: &crate::profile::LoadedProfile) -> bool {
    todo!()
}
/// Whether the look file at `path` has rain (`Look::has_rain`).
fn file_has_rain(path: &std::path::Path) -> bool {
    todo!()
}
/// Whether the look file whose bytes are `bytes` has rain (`Look::has_rain`).
fn text_has_rain(bytes: &[u8]) -> bool {
    todo!()
}
