//! The lights of the games' own light fittings, placed by the game itself
//! (docs/LIGHTING-PLAN.md; a trial, `KJK_FITTED_LIGHTS=on` under Enhanced
//! lighting).
//!
//! A kind of fitting is a texture that glows. What each kind does is the
//! rule data of `data/lights/`: `k1.toml` and `tsl.toml` hold one entry for
//! each kind, and `fittings.toml` the lights placed by hand in one area.
//! `tools/light-kinds/kinds.py` says what an entry's fields mean.
//!
//! - **The lamps of a mesh** (`parts`). A mesh often holds several lamps.
//!   They are its pieces that do not touch, or the bright patches of its
//!   texture where the kind says so (`lamps = "bright"`).
//! - **A light on each lamp** (`lights`). It stands a little off the lamp,
//!   shines the way the lamp faces, and is a strip where the lamp is long.
//! - **The rooms' hidden lamps shine too.** A room's model holds lamps
//!   that light only characters today. Under the trial they light the
//!   rooms, each room's at one strength. That strength puts back the
//!   half of the room's baked light that the trial takes away, so a room with
//!   no fitting is about as bright as today. In a room with fittings the
//!   hidden lamps keep only `FILL_BESIDE` of that: the owner expects the
//!   glowing fittings to be what lights the room (17 November 2026).
//!
//! - **An area's light file.** The file `lights/<area>.toml` of a mod in
//!   the profile (`area_data`) changes the area's fitted lights
//!   and adds lights to them (`remaster_lights`), and states its rooms'
//!   levels for the bake (`remaster_levels`). Without the file nothing
//!   changes.
//!
//! The survey of `kjk light-kinds` finds the lamps with the same code, so
//! the pictures the owner approved and the game agree.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use asset_odyssey::texture::{Encoding, TextureIr};
use bevy::math::{Mat4, Vec2, Vec3};
use fmt_odyssey::dxt;
use crate::scene::{placement, to_mat4};
use crate::viewer::LoadedScene;
/// How the rooms are lit, where `KJK_FITTED_LIGHTS` chose it (`chosen`). Without a choice, each area is lit
/// as the options' Lighting setting says (`baked_area`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// The game's stored lightmaps alone.
    #[default]
    Off,
    /// The trial: the rooms keep half of their stored light, and the
    /// fitted lights give the rest.
    Live,
    /// The rooms keep none of their stored light. Only the fitted lights
    /// show, so the player can see what each one does.
    LampsOnly,
    /// The rooms show a bake of the fitted lights in place of their live
    /// light. The rooms' lightmapped surfaces then show the baked lightmap
    /// whole and take no fitted light. Doors, placeables and characters are
    /// lit as under `Live`.
    Baked,
}
impl Mode {
    /// The shaders' trial for the mode (`shadows::ShadowDebug`): 0 for
    /// `Off`, 7 for `Live`, 8 for `Baked` and 9 for `LampsOnly`.
    pub fn trial(self) -> u32 {
        todo!()
    }
}
/// `KJK_FITTED_LIGHTS`, when it is set.
fn variable() -> Option<&'static str> {
    todo!()
}
/// The mode `KJK_FITTED_LIGHTS` names for every area: `off` is `Off`,
/// `baked` is `Baked`, `lamps` is `LampsOnly`, and any other value is
/// `Live`. `None` when the variable is not set.
fn variable_mode() -> Option<Mode> {
    todo!()
}
/// The mode chosen for every area: the one `KJK_FITTED_LIGHTS` names.
/// `None` when the variable is not set. Each area is then lit as the
/// options say (`baked_area`).
pub fn chosen() -> Option<Mode> {
    todo!()
}
/// The mode an area is drawn in, where `baked` says whether it is drawn
/// under the bake (`LoadedScene::baked`): the chosen mode (`chosen`), else
/// `Baked` for an area under the bake of Enhanced Lightmaps and `Off` for
/// any other.
pub fn mode_of_area(baked: bool) -> Mode {
    todo!()
}
/// Whether the player's Lighting option is Classic (rather than Enhanced or
/// Enhanced Lightmaps). Under Classic lighting (decision D23), mod lights,
/// mod lamps, and mod bakes stay off.
pub fn classic() -> bool {
    todo!()
}
/// Resolves the fitted-lights `Mode` and whether baked lightmaps are active
/// (`LoadedScene::baked`) for a module under decision D23.
///
/// Priority when `override_mode` (`KJK_FITTED_LIGHTS`) is `None`:
/// - Explicit `--bake <folder>` override with an accepted bake: `(Mode::Baked, true)`.
/// - Classic lighting: `(Mode::Off, false)` (mod lights, lamps, and bakes stay off).
/// - Mod bake present and accepted: `(Mode::Baked, true)`.
/// - Mod adds `[[light]]` or `[[lamp]]` or sets `own_lights = true` with no
///   accepted mod bake: `(Mode::Live, false)` (live lighting instead of the
///   official bake).
/// - Enhanced Lightmaps (`lightmaps`) with an accepted official bake:
///   `(Mode::Baked, true)`.
/// - Otherwise: `(Mode::Off, false)`.
pub fn resolve_mode(
    override_mode: Option<Mode>,
    classic: bool,
    lightmaps: bool,
    has_bake_override: bool,
    has_mod_bake: bool,
    has_mod_lights: bool,
    has_accepted_bake: bool,
) -> (Mode, bool) {
    todo!()
}
/// Whether an area is drawn under the baked trial, where `lightmaps` says
/// whether it loads with Enhanced Lightmaps (`lighting_bakes::next_area`)
/// and `has_bake` whether it has a bake the game shows
/// (`viewer::takes_bake`). The rooms
/// then show a bake of the fitted lights in place of their live light. The
/// rooms' lightmapped surfaces show the baked lightmap whole and take no
/// fitted light. Doors, placeables and characters are lit as under `on`.
///
/// A chosen mode (`chosen`) decides for every area. `Baked` puts each one
/// under it, with the baked lightmaps from `--bake <folder>`
/// (`kjk detail-bake --lights`). Without a chosen mode, an area is under it when it loads
/// with Enhanced Lightmaps and has a bake the game shows. Any other area,
/// one the download lacks, one of the other game, or one whose files differ
/// from the bake's, is drawn as under Enhanced.
pub fn baked_area(lightmaps: bool, has_bake: bool) -> bool {
    todo!()
}
/// Whether the fitted lights shine in an area whose resolved mode is `mode`.
pub fn wanted_in_mode(mode: Mode) -> bool {
    todo!()
}
/// Whether the fitted lights grid should be built for an area whose resolved
/// mode is `mode`, including unbaked areas running under Phase 6 HW RT
/// (`RayStructures` available so live toggles work).
pub fn wanted_in_rt_mode(mode: Mode, baked: bool) -> bool {
    todo!()
}
/// Whether the fitted lights shine in an area, where `baked` says whether
/// the area is drawn under the baked trial (`LoadedScene::baked`). A
/// chosen mode other than `Off` turns them on in every area. Without a
/// chosen mode they shine only in an area under the bake.
pub fn wanted_in(baked: bool) -> bool {
    todo!()
}
/// Whether the fitted lights grid should be built for an area, including unbaked
/// areas running under Phase 6 HW RT (`RayStructures` available so live toggles work).
pub fn wanted_in_rt(baked: bool) -> bool {
    todo!()
}
/// Whether an area may show a bake: under `KJK_FITTED_LIGHTS=baked`, or,
/// without the variable, when the area loads with Enhanced Lightmaps
/// (`lightmaps`). The download's folders are read then
/// (`viewer::bake_folders_for`).
pub fn baked_anywhere(lightmaps: bool) -> bool {
    todo!()
}
/// Whether the currently drawn scene uses fitted lights (`Mode != Mode::Off`).
/// Updated on every scene swap (`settings::follow_area`, `scene::spawn_scene`)
/// so `FITTED_LIGHTS` turns on for scenes with mod lighting and back off for
/// areas without it (finding 10).
static ACTIVE_SCENE_FITTED: AtomicBool = AtomicBool::new(false);
/// Records the active scene's resolved lighting mode so `in_shaders()` follows
/// it without latching `FITTED_LIGHTS` on for the rest of the process.
pub fn note_scene_mode(mode: Mode) {
    todo!()
}
/// Whether the shaders hold the fitted lights and the trials that use them
/// (`odyssey.wesl`'s `FITTED_LIGHTS`). They do for the whole run when
/// `KJK_FITTED_LIGHTS` is set to anything but `off`, under
/// `KJK_SHADOW_DEBUG=7` (the light kinds' trial), under `KJK_FOUND_LIGHTS`
/// (whose lights may shine in a cone), and under `KJK_MODEL_LIGHT`. Without
/// any of these, they do while the area drawn loaded with Enhanced
/// Lightmaps (`lighting_bakes::chosen`) or resolved to a live/baked fitted
/// lighting mode (`note_scene_mode`). Otherwise the shaders leave that code
/// out.
///
/// Left in, that code cost GPU time under Classic and Enhanced lighting,
/// although none of it ran there. Under Classic on an RTX 4070 Ti SUPER, the
/// Harbinger's medbay took 1.80 ms of GPU time against 1.41 ms without it.
/// The crowd brawl's particles took 0.71 ms against 0.14 ms. The calls to
/// `fitted_lights` and the trials' code each cost about as much alone.
/// Each material asks this as it is prepared (`material::OdysseyKey`). When
/// the answer changes, the game prepares every material again
/// (`settings::follow_area`).
pub fn in_shaders() -> bool {
    todo!()
}
/// The shaders' trial for an area, where `baked` says whether it is drawn
/// under the bake (`LoadedScene::baked`). A chosen mode decides for every
/// area (`Mode::trial`). Without one it is 8 for an area under the bake of
/// Enhanced Lightmaps, and 0 for any other (`shadows::ShadowDebug`).
pub fn trial_of_area(baked: bool) -> u32 {
    todo!()
}
/// Whether the fitted lights' grid holds lights (`note_grid`).
static GRID_FILLED: AtomicBool = AtomicBool::new(false);
/// Notes whether the grid now holds lights, and says whether it held them
/// before. An area with no fitted lights after one with them empties the
/// grid again (`scene`).
pub fn note_grid(filled: bool) -> bool {
    todo!()
}
/// What `fittings.toml` places by hand (`fittings`).
pub(crate) struct Fittings {
    /// The `[[placed]]` lights, by their area's name in lower case.
    placed: BTreeMap<String, Vec<Light>>,
    /// The `[[lamp]]` tables built into `fittings.toml`.
    pub(crate) lamps: crate::lamps::BuiltInLamps,
}
impl Fittings {
    fn read(text: &str) -> Fittings {
        todo!()
    }
}
/// What the `fittings.toml` built into the program places by hand. The
/// file is parsed once in a run. Before, every area that loaded parsed the
/// file's 1,400 lines.
pub(crate) fn fittings() -> &'static Fittings {
    todo!()
}
/// A light of a fitting, in game space.
#[derive(Debug, Clone, PartialEq)]
pub struct Light {
    pub at: Vec3,
    pub colour: Vec3,
    pub radius: f32,
    /// The way a strip runs and half its length (metres); zeros for a
    /// light at one place.
    pub way: Vec3,
    pub half: f32,
    /// The way it shines and how narrow (`material::GpuLight::aim`); zeros
    /// for a light that shines all ways.
    pub aim: Vec3,
    pub cone: f32,
    /// How much it lights the air (the volumetrics): 1 for a lamp, less for
    /// a light that a remaster light file places with no lamp to show it.
    pub air: f32,
}
/// What a kind of fitting does (an entry of `data/lights/<game>.toml`).
#[derive(Clone)]
struct Kind {
    form: String,
    colour: Vec3,
    reach: f32,
    strength: f32,
    cone: f32,
    line: bool,
    gather: bool,
    off: Option<f32>,
    bright: bool,
    longest: Option<f32>,
    tint: bool,
    /// It shines where its mesh does not glow too.
    always: bool,
    /// A large lamp of it shines stronger than a small one (`GROW_WIDTH`).
    grow: bool,
    /// It shines although little of its texture is bright (a terminal's
    /// small displays).
    dark: bool,
    /// One light for each screen, aimed out of it and this far up from
    /// level (radians), as `LIFT_GATHER` says.
    lift: Option<f32>,
    /// A door of this texture takes this kind too. Other doors shed light
    /// only as force fields. Malachor's doors hold its red lamps, and the
    /// owner asked on 22 November 2026 that its red lights light it.
    door: bool,
}
/// A game's kinds by texture and whether it is on a placeable. `None` is a
/// kind that is no lamp.
type Kinds = BTreeMap<(String, bool), Option<Kind>>;
const TABLES: [&str; 2] = [
    include_str!("../../../data/lights/k1.toml"),
    include_str!("../../../data/lights/tsl.toml"),
];
const FITTINGS: &str = include_str!("../../../data/lights/fittings.toml");
/// How far off its surface a fitting's light stands (metres).
const OFF: f32 = 0.25;
/// A lamp lies on a piece when it is no farther from the piece's middle
/// than half the piece's length or width and this (metres). The piece then
/// takes the lamp's colour.
const ON_PIECE: f32 = 0.1;
/// A lamp longer than this from its middle shines as a strip, which ends
/// `STRIP_SHORT` metres before the lamp does.
const STRIP_FROM: f32 = 1.0;
const STRIP_SHORT: f32 = 0.3;
/// A fitting whose facing is shorter than this (its square) faces no one
/// way, so its light has no cone.
const FACES: f32 = 0.25;
/// The tiny pieces of a gathered kind within this of each other (metres)
/// share one light, which stands `GATHER_UP` metres above their middle.
const GATHER: f32 = 3.0;
const GATHER_UP: f32 = 0.6;
/// The pieces of a kind with a `lift` within this of each other (metres)
/// are one screen and share one light. It stands `OFF` out of their middle
/// and shines the way they face, turned up by the lift. A terminal had a
/// light on every glowing piece, about eleven, and with no cone they lit
/// every side alike. The owner, walking KOTOR 1 on 21 November 2026: a
/// terminal's light should come out of its monitor, diagonally up.
const LIFT_GATHER: f32 = 1.0;
/// A mesh larger than this is a sky or a backdrop (square metres).
const SKY_M2: f32 = 2000.0;
/// A texel brighter than this counts as bright, and a texture with at
/// least `BRIGHT_SHARE` of its texels bright looks like a light
/// (`kjk room-lights`).
const BRIGHT: f32 = 0.75;
const BRIGHT_SHARE: f32 = 0.1;
/// The longest side at which a texture's brightness is read (texels).
const BRIGHTNESS_SIDE: usize = 64;
/// A hidden lamp of one strong colour (its strongest channel more than
/// twice the next) counts at this much, or its room turns that colour.
const STRONG_COLOUR: f32 = 0.35;
/// How much of the baked light taken away the hidden lamps put back. It
/// was fitted on the Harbinger (2.8) and the Dantooine enclave (3.1).
const FILL_GAIN: f32 = 3.0;
/// The least and the most an area's hidden lamps are strengthened.
const FILL_RANGE: (f32, f32) = (0.05, 2.0);
/// How much of their strength the hidden lamps keep in a room that has
/// light fittings.
const FILL_BESIDE: f32 = 0.3;
/// How bright the lights may make a room (`level`), as a stored level of
/// light where 1 is full white. Over all its baked surfaces the room may
/// show `LEVEL_OVER` times what it shows today, or `LEVEL_LIFT` where that
/// is more: a dark room may be lifted, and a bright one stays as bright as
/// it is. The brightest twentieth of its surfaces may show `LEVEL_HOT`, and
/// the brightest hundredth `LEVEL_PEAK` times that. On the Harbinger, which
/// the owner walked and approved, the rooms show up to 0.55, 1.06 and
/// 1.35, so nothing changes there.
const LEVEL_OVER: f32 = 1.1;
const LEVEL_LIFT: f32 = 0.56;
const LEVEL_HOT: f32 = 1.1;
const LEVEL_PEAK: f32 = 1.24;
/// A room that is bright today may show less on its brightest surfaces:
/// `LEVEL_HOT_BRIGHT` where it shows `LEVEL_BRIGHT.1` today, and
/// `LEVEL_HOT` where it shows `LEVEL_BRIGHT.0` or less, which every room
/// of the Harbinger does. The Endar Spire's rooms show 0.26 to 0.55 today,
/// and their walls are near white beside a lamp already. With `LEVEL_HOT`
/// a wall beside a row of lamps showed twice what it shows today, and the
/// owner said of it: "this side is too bright, the opposite wall is not as
/// bright". The two numbers are this branch's judgement from pictures of
/// six places there. The owner has not seen them.
const LEVEL_HOT_BRIGHT: f32 = 0.7;
const LEVEL_BRIGHT: (f32, f32) = (0.38, 0.54);
/// A light no stronger than this is faint (a screen, a sign, a room's
/// hidden lamp). `level` leaves it as it is where the faint lights alone
/// keep the room's brightest surfaces under `LEVEL_FAINT_PART` of what
/// they may show, so that every fitting still sheds a little light in a
/// room whose lamps are made much weaker. Where they do not (a bridge
/// full of screens), they are made weaker by one share too, and the lamps
/// have the rest.
const LEVEL_FAINT: f32 = 0.65;
const LEVEL_FAINT_PART: f32 = 0.8;
/// A piece of a room's surface is at most this large where the level is
/// measured (square metres), and the brightest pieces are these shares of
/// the surfaces.
const LEVEL_PIECE: f32 = 0.5;
const LEVEL_HOT_SHARE: f32 = 0.05;
const LEVEL_PEAK_SHARE: f32 = 0.01;
/// A length cut from a long lamp that bends (`lengths`) shines at this
/// much of its kind's strength. The lengths lie end to end and each
/// lights the wall beside its neighbours too, so together at full strength
/// they would light the hall more than one long lamp does.
const CUT_SHARE: f32 = 0.6;
/// A lamp of a kind that grows (`grow`) shines at its kind's strength
/// when its size is no more than this, as a tube or two are. Its size is
/// the square root of its glowing area (metres). A larger one, a panel of
/// several tubes, shines stronger by its size, up to `GROW_MOST` times.
const GROW_WIDTH: f32 = 0.7;
const GROW_MOST: f32 = 1.5;
/// How far under a hidden lamp its light is measured (metres).
const FILL_UNDER: f32 = 1.5;
/// A lamp of a room that the files do not set to glow is switched on by
/// the stored lightmap on it. The games light such a lamp with the lightmap
/// alone, so it looks lit and sheds no light. It shines from `ON_FROM` of
/// full white on its brighter surfaces, and at its kind's whole strength
/// from `ON_FULL`. The owner walked Peragus on 18 November 2026 and said of
/// such lamps: "these light panels only emit light at the top of them" and
/// "its actual panels dont emit any light at all, we should make them glow".
const ON_FROM: f32 = 0.3;
const ON_FULL: f32 = 0.6;
/// The share of a lamp's surfaces that are darker than the level it is
/// judged by. Its housing lies in shadow, and its tubes do not.
const ON_ABOVE: f32 = 0.75;
/// A switched lamp shines at this share of its kind's strength at the most,
/// and its brightest texels glow this much over their baked light. At its
/// kind's whole strength and a full glow its frame showed as white as its
/// tubes, and the owner said: "it just looks too bright and the frame of the
/// lamp is equally bright like the panel". It was 0.6 until the Harbinger's
/// ceiling lamps filled in the shadow under a terminal, and the owner said
/// on 18 November 2026: "I'm missing the shadow from the terminal". At a
/// quarter the shadow shows as it did before these lamps shone.
const SWITCHED_SHARE: f32 = 0.25;
pub const SWITCHED_GLOW: f32 = 0.35;
/// A glowing texture that the rule data does not name is a screen or a
/// panel. Each bright patch of it sheds a faint light of the patch's own
/// colour, this strong and this far (metres), in a cone this narrow. The
/// owner said of Peragus's consoles and displays: "this can emit some light
/// from its panels" and "give em a lil light from the panels".
const UNNAMED_STRENGTH: f32 = 0.5;
const UNNAMED_REACH: f32 = 3.0;
const UNNAMED_CONE: f32 = 0.2;
/// An unnamed glowing piece wider than this is a wall or a backdrop, and
/// sheds nothing (metres, the square root of its area).
const UNNAMED_WIDEST: f32 = 8.0;
/// An unnamed glowing piece no wider than this sheds light although no
/// texel of it is bright: a beacon or a crystal (metres).
const UNNAMED_SMALL: f32 = 1.0;
/// A door's glowing mesh sheds light only where its bright texels are this
/// strongly coloured (the strongest channel less the weakest): a force
/// field. A door of grey metal glows in the files in place of baked light.
const FIELD_CHROMA: f32 = 0.5;
/// What a glowing texture that the rule data does not name does.
fn unnamed() -> Kind {
    todo!()
}
/// How much of its kind's strength a room's lamp that the files do not set
/// to glow shines at, from 0 to 1 (`ON_FROM`). `stored` is the lightmap the
/// game's data stores for the mesh. `wanted` says whether the area's
/// fitted lights shine (`wanted_in`). Without them, and for a mesh that
/// glows, a mesh of no lamp or a faint kind's mesh, it gives 0.
pub fn switched_on(
    mesh: &asset_odyssey::model::MeshIr,
    wanted: bool,
    stored: impl FnOnce() -> Option<TextureIr>,
) -> f32 {
    todo!()
}
fn switched_on_with(
    mesh: &asset_odyssey::model::MeshIr,
    wanted: bool,
    all_kinds: &[Kinds; 2],
    stored: impl FnOnce() -> Option<TextureIr>,
) -> f32 {
    todo!()
}
/// Each game's kinds, read once from the tables built into the program.
fn kinds() -> &'static [Kinds; 2] {
    todo!()
}
/// Built-in kinds with `level_data`'s `lighting/kinds.toml` overrides layered
/// on top without mutating global state.
enum KindsRef {
    BuiltIn(&'static [Kinds; 2]),
    Merged([Kinds; 2]),
}
impl std::ops::Deref for KindsRef {
    type Target = [Kinds; 2];
    fn deref(&self) -> &[Kinds; 2] {
        todo!()
    }
}
fn kind_from_shine(shine: &level_data::kinds::Shine) -> Kind {
    todo!()
}
fn kinds_for(
    game: Option<vfs::Game>,
    level_data: &crate::level_data::LevelData,
) -> KindsRef {
    todo!()
}
fn number(item: Option<&toml_edit::Item>) -> Option<f32> {
    todo!()
}
fn three(item: Option<&toml_edit::Item>) -> Option<Vec3> {
    todo!()
}
fn read_kinds(text: &str) -> Option<Kinds> {
    todo!()
}
/// The module a scene's name names. Play's scene is named for the
/// player's body and the module (`play pmbal in danm13`, `play::compose`);
/// a module's own scene is named for the module alone.
fn module_of(scene: &str) -> &str {
    todo!()
}
/// The lights placed by hand in `module` under decision D23:
/// - Under Classic lighting (`classic == true`), both built-in and mod lights
///   stay off.
/// - Under Enhanced lighting, a mod's `[[light]]` entries add to the built-in
///   `[[placed]]` entries of `fittings.toml`, unless the mod sets
///   `own_lights = true`, which turns off the built-in lights first.
pub fn placed_for_area(
    module: &str,
    level_data: &crate::level_data::LevelData,
    classic: bool,
) -> Vec<Light> {
    todo!()
}
/// The area a scene shows: its ARE's resref. A play scene's name is
/// "play <who> in <module>", and a K1 module's name is not its area's, so
/// the area's light file is found by the resref.
fn area_of(loaded: &LoadedScene) -> String {
    todo!()
}
/// The `[[placed]]` lights of an area's light file `text`, each with the
/// texture it stands in for (`instead_of`), if any. An entry that names an
/// area other than `area` is left out.
fn placed_in(text: &str, area: &str) -> Vec<(Light, Option<String>)> {
    todo!()
}
/// How the area's light file changes its fitted lights, after `level`. A
/// `[[change]]` finds the lights of one texture (`texture`, the name
/// `KJK_FITTED_DUMP` gives as what a light is from) whose place lies within
/// `within` metres of `near`. It sets their `reach` (metres), their
/// `colour`, the way they shine (`aim`), how narrow (`cone`) and how much
/// they light the air (`air`), and multiplies their colour by `strength`. A
/// light is found by its place and not by its number in the list, so a
/// change still finds its light when other lights join the list. Its
/// `[[placed]]` lights are added after `level`, so they do not dim the
/// room's other lamps. A placed light with `instead_of` stands in for a
/// lamp of that texture that the game gives no light today. It is left out
/// once a light of that texture lies within `CHANGE_WITHIN` of it, so it
/// gives way to the lamp's own light when the game finds the lamp. The
/// placed lights are added before the changes run, and a stand-in goes by
/// its lamp's texture, so a change reaches the stand-in today and the
/// lamp's own light later. A placed light without `instead_of` goes by
/// `remaster`.
#[doc(hidden)]
pub fn remaster_lights(
    area: &str,
    text: &str,
    lights: &mut Vec<Light>,
    sources: &mut Vec<String>,
) {
    todo!()
}
/// How far from a change's `near` its lights may lie (metres).
const CHANGE_WITHIN: f32 = 0.5;
/// The rooms' levels that the area's light file states for the bake
/// (`[[level]]`: a room and its level), as a levels file of
/// `data/lights/levels/` holds them. `detail-bake` aims set `b` at them
/// before any level its `--levels` file gives.
pub fn remaster_levels(area_data: &crate::area_data::AreaData) -> Vec<(String, f32)> {
    todo!()
}
/// A texture's colours (0 to 1, as stored) at its first level no wider or
/// taller than `side`, row by row, with its width and height.
fn texels(texture: &TextureIr, side: usize) -> Option<(usize, usize, Vec<[f32; 3]>)> {
    todo!()
}
fn brightness(texel: &[f32; 3]) -> f32 {
    todo!()
}
/// A texel's strongest channel. A red or an orange lamp is bright by it
/// and dim by `brightness`.
fn strongest(texel: &[f32; 3]) -> f32 {
    todo!()
}
/// The lights of one kind's fittings. A fitting is as `parts` gives a
/// lamp.
fn lights_of(kind: &Kind, fittings: &[[f32; 14]], cut: &[bool], out: &mut Vec<Light>) {
    todo!()
}
/// How much of a fight's light is left at a distance (`odyssey.wesl`,
/// `fight_falloff`).
pub(crate) fn falloff(distance: f32, radius: f32) -> f32 {
    todo!()
}
/// The fitted lights of a scene: a light on each lamp of each kind the
/// rule data knows, the lights placed by hand in its area, and the rooms'
/// hidden lamps (the module doc).
pub fn lights(loaded: &LoadedScene) -> Vec<Light> {
    todo!()
}
/// `lights`, each with where it comes from: its kind's texture for a
/// fitting's light, `placed` for one placed by hand, `hidden lamp` for a
/// room's hidden lamp; and whether its fitting is on a placeable (the
/// kind's `on`).
pub fn explained(loaded: &LoadedScene) -> Vec<(Light, String, bool)> {
    todo!()
}
/// Writes `loaded`'s lights to `path` as `KJK_FITTED_DUMP` would have the
/// game write them, for `kjk detail-bake --lights`, lit as under the live
/// trial (`Mode::Live`) without mutating any global mode state (finding 85).
pub fn dump_lights(loaded: &LoadedScene, path: &str) {
    todo!()
}
fn explain(
    loaded: &LoadedScene,
    dump_to: Option<&str>,
    force_live: bool,
) -> Vec<(Light, String, bool)> {
    todo!()
}
/// What `light` gives a surface at `at` that faces `normal`, by its
/// strongest channel, as `odyssey.wesl`'s `fitted_lights` works it out.
fn gives(light: &Light, at: Vec3, normal: Option<Vec3>) -> f32 {
    todo!()
}
/// Keeps each room about as bright as it is today. It works out what
/// each piece of a room's baked surfaces shows with the lights on
/// (`shown`, from the piece's own baked light), and holds the room to
/// `LEVEL_OVER`, `LEVEL_LIFT`, `LEVEL_HOT` and `LEVEL_PEAK`. Where a room
/// shows more, its lights are made weaker by one share, so the lamps keep
/// their pools. The faint lights have a share of their own
/// (`LEVEL_FAINT`). The rooms' hidden lamps, the lights from `hidden` on,
/// have the third share: what the fittings leave. A large room's many hidden
/// lamps were faint lights at first, and together they took the whole of the
/// faint lights' part. Its terminals then shed nothing, and the owner said
/// on 18 November 2026: "no light from this terminal for some reason".
///
/// The owner's rule is that a room's general level stays about as it is,
/// and that a hot spot reads as wrong. Each kind's strength was approved
/// in a picture of a few fittings. A room with hundreds of them, as the
/// Endar Spire's halls have, was washed out white. He walked it on 17
/// November 2026 with a first, looser form of this rule and said of its
/// halls and door openings: "too bright". He also said its screens and
/// panels gave too little light, because that form made them weaker too.
fn level(
    loaded: &LoadedScene,
    lights: &mut [Light],
    rooms: &[Option<usize>],
    hidden: usize,
) {
    todo!()
}
/// The stored level of light a surface shows, where its baked light is
/// `baked` and the fitted lights give it `given`
/// (`odyssey.wesl`): half of the baked light, and the lights' sum read as a
/// stored level, added as linear light.
fn shown(baked: f32, given: f32) -> f32 {
    todo!()
}
/// `KJK_FITTED_DUMP=<file>`: every textured mesh of the rooms and
/// placeables (its model, texture, glow, middle and size) and every fitted
/// light (what it is from, its place, colour and reach), a line each, to
/// find why a fitting gives no light. Each light also has a line that
/// starts with `fitted`, which `kjk detail-bake --lights` reads. It holds,
/// in full precision and in game space, the light's place (3 numbers), its
/// colour (3), its radius, the way a strip runs (3), half the strip's
/// length, the way the light shines (3) and its cone. The lights are
/// written after `level` has made them weaker, so they are the lights the
/// shader's grid is built from. A room's lamp that shines although the
/// files do not set it to glow (`switched_on`) has a line that starts with
/// `switched`: its model, the number of its mesh in the model, and how much
/// it shines. The bake lets such a lamp glow as the game does.
fn dump(
    loaded: &LoadedScene,
    lights: &[Light],
    sources: &[String],
    switched: &BTreeMap<(usize, usize), f32>,
    path: &str,
) {
    todo!()
}
/// The room whose floor lies under `at` (game space).
fn room_over(loaded: &LoadedScene, at: Vec3) -> Option<usize> {
    todo!()
}
/// The rooms' hidden lamps as lights that reach the rooms. Each room has
/// its own strength, which puts back the half of that room's baked light.
/// One strength for the
/// whole area made a room with many far-reaching lamps, the Harbinger's
/// medical bay, twice as bright as it is today (the owner, 17 November
/// 2026: "this area is too bright").
fn fill(loaded: &LoadedScene, lit_rooms: &BTreeSet<usize>) -> Vec<Light> {
    todo!()
}
/// A texel whose strongest channel is at least this (0 to 1, as stored) is
/// part of a lamp's bright face. The trial shader keeps a surface's own
/// glow from about here up (`dull_glow` in `odyssey.wesl`).
const LAMP_TEXEL: f32 = 0.75;
const LAMP_TOP: f32 = 0.88;
/// The longest side at which a lamp's texture is read (texels).
pub const LAMP_TEXTURE: usize = 128;
/// A welded piece with at least this share of its face bright is one lamp
/// as it is.
const WHOLE: f32 = 0.9;
/// A welded piece with less than this share of its face bright is taken
/// as it is too: its few bright texels are no lamp.
const DIM: f32 = 0.1;
/// How many places of one welded piece are tried for bright texels, and
/// how many for a first rough look.
const SPOTS: usize = 30_000;
const ROUGH_SPOTS: usize = 1_500;
/// The least distance between those places (metres).
const SPOT_FINEST: f32 = 0.01;
/// A bright patch smaller than this share of its piece's largest is a
/// speck (a rivet, a status light) and no lamp.
const SPECK: f32 = 0.15;
/// A lamp whose facing rises by at least `TILTED_UP` of its length and by
/// less than `STRAIGHT_UP` shines level (`parts`).
const TILTED_UP: f32 = 0.6;
const STRAIGHT_UP: f32 = 0.95;
/// How far a place may lie from where its texture coordinates put it, as
/// a share of the repeat's size, and still be in the same repeat as the
/// repeat's first place. A curved face bends away a little.
const SAME_REPEAT: f32 = 0.25;
/// Bright patches of one piece whose middles are nearer than this are one
/// lamp (metres). The tubes of one fitting are a few decimetres apart.
/// Lamps that light pools of their own are a metre apart or more.
const ONE_LAMP: f32 = 0.6;
/// A lamp at least this many times longer than thick is a tube, and a
/// tube is no thicker than `TUBE_THICK` metres.
const SLENDER: f32 = 2.0;
const TUBE_THICK: f32 = 0.5;
/// Two tubes that lie end to end are one lamp when the gap between them is
/// at most this share of their thickness, and at most `JOIN_GAP` metres: a
/// clamp at a tube's middle cuts it in two.
const JOIN_THICK: f32 = 0.4;
const JOIN_GAP: f32 = 0.08;
/// A lamp's texture and how bright a texel of it must be to be part of
/// the lamp's bright face: its strongest channel at least `LAMP_TEXEL`,
/// and at least `LAMP_TOP` of the texture's brightest texels (the top
/// fiftieth), so a white tube on a light grey panel is told from the panel.
pub struct LampTexture {
    width: usize,
    height: usize,
    texels: Vec<[f32; 3]>,
    bright: f32,
}
impl LampTexture {
    /// A texture of `width` by `height` texels, row by row, each 0 to 1
    /// as stored.
    pub fn new(width: usize, height: usize, texels: Vec<[f32; 3]>) -> LampTexture {
        todo!()
    }
    /// The texel at `uv`, nearest, repeating.
    fn at(&self, uv: [f32; 2]) -> [f32; 3] {
        todo!()
    }
}
/// A place on a mesh's face whose texel is bright.
struct Spot {
    at: Vec3,
    /// Its texture coordinates, and how far a step of 1 in each moves it on
    /// the face (zeros where the face's texture coordinates are a line).
    uv: Vec2,
    across: [Vec3; 2],
    /// The face's front there, of length 1.
    front: Vec3,
    /// How much of the face it stands for (square metres).
    area: f32,
    colour: Vec3,
}
/// One lamp of a mesh, as `Glow::parts` gives it.
struct Found {
    area: f32,
    centre: Vec3,
    facing: Vec3,
    /// The way it is longest and half its length that way.
    way: Vec3,
    half: f32,
    /// How far it reaches across that way (metres).
    thick: f32,
    colour: Vec3,
}
impl Found {
    fn part(&self) -> [f32; 14] {
        todo!()
    }
}
/// How far `points` reach from the line through `centre` along `way`,
/// both sides together.
fn thickness(points: &[Vec3], centre: Vec3, way: Vec3) -> f32 {
    todo!()
}
/// A welded piece as one lamp: what `parts` gave before it read textures.
fn whole(piece: &[Vec3]) -> Option<Found> {
    todo!()
}
/// Bright texels' colours as a light's colour: the strongest channel is 1.
/// `sum` is their colours added up, each weighed by how coloured it is, so
/// a tube's white middle does not wash out its red rim.
fn light_colour(sum: Vec3) -> Vec3 {
    todo!()
}
/// The bright places of a welded piece, given its triangles' corners and
/// texture coordinates three by three, and how far apart the places are
/// (metres). About `budget` places are tried at most. Where that allows,
/// they lie closer than half a texel.
fn bright_spots(
    piece: &[Vec3],
    uv: &[Vec2],
    texture: &LampTexture,
    budget: usize,
) -> (Vec<Spot>, f32) {
    todo!()
}
/// The lamps among a piece's bright places: places nearer each other than
/// one and a half `step` are one lamp. Specks are left out.
fn patches(spots: &[Spot], step: f32) -> Vec<Found> {
    todo!()
}
/// Joins tubes that lie end to end (`JOIN_THICK`). Each join is the first
/// pair, in the order of `found`, that lies end to end. A pair already
/// found apart is looked at again only when a join changed one of its two
/// lamps.
fn join_tubes(found: &mut Vec<Found>) {
    todo!()
}
/// The most pieces and the most lamps one glowing mesh gives. No stock mesh
/// comes near: the most is 725 lamps, on Dxun's `mg_ms1` in 421dxn. The cap
/// keeps a mod's mesh of many thousand glowing pieces from slowing an
/// area's load, as joining tubes compares lamps two by two.
const MOST_PER_MESH: usize = 2048;
/// Keeps the `most` items of `items` with the largest `area`, in their
/// order.
fn keep_largest<T>(items: &mut Vec<T>, most: usize, area: impl Fn(&T) -> f32) {
    todo!()
}
/// The pieces and the lamps of a mesh, given its triangles' corners three
/// by three, and their texture coordinates and the texture where the mesh
/// has them.
///
/// Triangles that share a corner (to the millimetre) are one piece. The
/// pieces are as `Glow::parts` says, the largest first. Up to
/// `MOST_PER_MESH` pieces and lamps are kept, which is every one of a
/// stock mesh. Before 11 December 2026 only the 48 largest pieces and the
/// 96 largest lamps were, and a room that draws all its lamps with one mesh
/// lost its small ones: the 20 lamp posts of Nar Shaddaa's deck shed no
/// light.
///
/// The lamps are as `Glow::lamps` says. A piece whose texture is bright all
/// over, or hardly at all, is one lamp. In any other piece each bright
/// patch of the face is a lamp, at the middle of its bright texels and
/// facing as they do. The patches of one repeat of the texture are one
/// lamp, and so are patches nearer than `ONE_LAMP`: a panel of four tubes
/// is one lamp, and a band that repeats its texture has one lamp for each
/// repeat. Tubes cut in two by a clamp are joined. A lamp that faces
/// more up than out shines level.
///
/// With `follow` a long piece that bends, such as a strip along a curved
/// hall, is cut into lengths of `BEND_LENGTH` first, and each is a piece.
/// The game asks for that. The survey does not, so its numbers stay as
/// the owner approved them.
pub fn parts(
    corners: &[Vec3],
    uv: &[Vec2],
    texture: Option<&LampTexture>,
    follow: bool,
) -> (Vec<[f32; 11]>, Vec<[f32; 14]>) {
    todo!()
}
/// A piece longer than this from its middle (metres) is looked at for a
/// bend. It bends when the middle of one of its lengths lies farther than
/// `BEND_OFF` metres from the straight line through the piece. Each length
/// is at most `BEND_LENGTH` metres.
const BEND_FROM: f32 = 3.0;
const BEND_OFF: f32 = 0.3;
const BEND_LENGTH: f32 = 3.0;
/// A welded piece cut into lengths where it is long and bends (`parts`,
/// `follow`). Any other piece comes back whole. A light stands on the
/// straight line through its lamp, and the straight line through a strip
/// that follows a curved hall leaves the hall. The Harbinger's curved hall
/// had lights 17 to 23 m long that lit odd wedges of its wall, which the
/// owner took for baked shadows (17 November 2026).
fn lengths(piece: Vec<Vec3>, uv: Vec<Vec2>) -> Vec<(Vec<Vec3>, Vec<Vec2>)> {
    todo!()
}
/// The way `corners` spread most about `centre` (a unit vector) and half
/// their length that way. The way is found by multiplying a guess by the
/// corners' spread a few times, which turns it to the longest axis.
pub fn longest(corners: &[Vec3], centre: Vec3) -> [f32; 4] {
    todo!()
}
fn find(parent: &mut [usize], mut at: usize) -> usize {
    todo!()
}
/// The fitted lights as the shader reads them (`odyssey.wesl`, `fitted`):
/// a grid over the area's floor plan, built once when the area loads. Each
/// cell lists the lights that reach it, so a surface reads only the lights
/// near it, every light of the area is always lit, and nothing depends on
/// where the camera is.
///
/// The grid's buffer is made when the first area with fitted lights
/// spawns (`fill_grid`), and kept at its size for the rest of the run.
/// Until then the materials bind `NO_GRID` (`grid_handle`).
pub const GRID: bevy::asset::Handle<bevy::render::storage::ShaderBuffer> = bevy::asset::uuid_handle!(
    "7b1e4c92-3a6d-4f58-9c07-d2e5a8f1b634"
);
/// The grid with no light, one `vec4<u32>` of zeros, which the materials
/// bind until an area has fitted lights. A player who never sees fitted
/// lights holds 16 bytes for them in place of the 8 MB of `GRID`.
pub const NO_GRID: bevy::asset::Handle<bevy::render::storage::ShaderBuffer> = bevy::asset::uuid_handle!(
    "4ead95fc-2172-45fe-850e-c18e0992c9fb"
);
/// Whether `GRID` is made (`fill_grid`).
static GRID_MADE: AtomicBool = AtomicBool::new(false);
/// How many 32-bit words the grid's buffer holds. `odyssey.wesl`'s
/// `fitted` is a quarter as many `vec4<u32>`.
pub const GRID_WORDS: usize = 1 << 21;
/// Where the rooms' links start (words), after the two heads: four words
/// for each of `VIS_ROOMS` rooms. Then the cells start.
const LINKS_AT: usize = 8;
/// Where each room's set `b` direct-light receiving scale starts (words),
/// one `f32` per room (`VIS_ROOMS` words = 32 `vec4`), followed by the cells.
const SCALES_AT: usize = LINKS_AT + 4 * crate::material::VIS_ROOMS;
const CELLS_AT: usize = SCALES_AT + crate::material::VIS_ROOMS;
/// How many words a light takes in a cell's list: two `vec4`.
const ENTRY_WORDS: usize = 8;
/// The strongest colour a list can hold. A channel has 10 bits.
const COLOUR_MOST: f32 = 4.0;
/// The smallest cell (metres) and the most cells along one side.
const CELL: f32 = 1.0;
const CELLS_ACROSS: usize = 256;
/// The most lights one cell lists: its count has 12 bits.
const CELL_LIGHTS: usize = 4095;
/// A light's room where it is in none, and so reaches every room.
const NO_ROOM: u32 = 255;
/// A light is left out of a cell where it gives less than this
/// (`odyssey.wesl`, `FAINT`).
const FAINT: f32 = 0.002;
/// A fitted light as the grid holds it, in Bevy world space
/// (`material::GpuLight`'s fields of the same names).
#[derive(Clone, Copy)]
pub struct GridLight {
    pub position_radius: bevy::math::Vec4,
    pub colour: Vec3,
    pub way: bevy::math::Vec4,
    pub aim: bevy::math::Vec4,
    /// The room it is in, which decides the rooms it reaches.
    pub room: Option<usize>,
    /// How much it lights the air (`Light::air`).
    pub air: f32,
}
/// The grid with no light in it.
pub fn no_grid() -> Vec<u8> {
    todo!()
}
/// `NO_GRID`'s buffer: the grid's heads read as no light.
pub fn empty_grid() -> Vec<u8> {
    todo!()
}
/// The grid a material binds when it is prepared: `GRID` once it is made,
/// else `NO_GRID`.
///
/// A material keeps the buffer it was prepared with. Bevy prepares a
/// material's bind group once, and does not prepare it again when a buffer
/// it binds is made anew at another size. So `GRID` is never resized, and
/// a material made before `GRID` binds `NO_GRID` and shows no fitted light
/// until it is made again. Every area's scene makes its materials anew as
/// it spawns, after `fill_grid`. A material prepared in the frame that
/// makes `GRID`, before its buffer is on the card, is prepared again in the
/// next frame.
pub fn grid_handle() -> bevy::asset::Handle<bevy::render::storage::ShaderBuffer> {
    todo!()
}
/// Prebuilt fitted-lights GPU grid buffer and colocated volumetric light list.
#[derive(Clone)]
pub struct Prebuilt {
    pub grid: Vec<u8>,
    pub placed: Vec<GridLight>,
}
/// Builds `(grid, placed)` for `fitted` using `fight`'s room links.
pub(crate) fn prebuild_from_lights(
    loaded: &LoadedScene,
    fight: &crate::fight_rooms::FightRooms,
    fitted: &[Light],
) -> Prebuilt {
    todo!()
}
/// Computes each room's receiving direct-light linear scale (`0.5..=6.0`),
/// matching Enhanced Lightmaps set `b` (`detail_bake/gpu.rs::room_levels`).
///
/// Baked areas with `probes-hybrid.bin` already carry each room's exact
/// `RoomLevels::scale` in `Probe::direct_scale`. Rooms without hybrid probes
/// (unbaked areas or rescued rooms) fall back to the same unshadowed set `b`
/// formula (`B_MEAN = 0.484`).
fn room_direct_scales(loaded: &LoadedScene, fitted: &[Light]) -> Vec<f32> {
    todo!()
}
const GRID_CACHE_FORMAT: &str = "fitted-lights-v5";
/// The bytes of one placed light in the grid's cache.
const PLACED_BYTES: usize = 68;
fn encode_prebuilt(prebuilt: &Prebuilt) -> Vec<u8> {
    todo!()
}
fn decode_prebuilt(bytes: &[u8]) -> Option<Prebuilt> {
    todo!()
}
/// What a scene's fitted lights are read from besides the scene itself
/// (`lights`). The key of the grid kept on disk (`grid_key`) covers each
/// of them.
#[derive(Clone, Debug, Default)]
pub struct LightInputs {
    /// The texts of the light data's `k1.toml`, `tsl.toml` and
    /// `fittings.toml` built into the program, which `kinds` and `fittings`
    /// read.
    pub data: [&'static str; 3],
    /// Digest of merged `lighting/kinds.toml` overrides from active mods, if any.
    pub own_kinds: Option<[u8; 32]>,
    /// Digest of this module's lighting data (`own_lights`, `lights`, `lamps`,
    /// `sun`) from active mods, if any. Quests, scripts, boxes, props, panels,
    /// links, and effects are excluded so non-lighting edits do not invalidate
    /// the fitted-lights grid cache.
    pub level: Option<[u8; 32]>,
}
impl LightInputs {
    /// The inputs of a scene with no active mod level data.
    pub fn of_run() -> LightInputs {
        todo!()
    }
    /// The inputs of `module`'s scene using `level_data`.
    pub fn of(module: &str, level_data: &crate::level_data::LevelData) -> LightInputs {
        todo!()
    }
}
/// The key of `loaded`'s grid of fitted lights in the store, for the game
/// `game_key`. It covers the scene's rooms, doors, placeables and lamps, with
/// their models and textures, the modes that choose whether the lights
/// shine, and `inputs`. A scene whose lights would differ has another key,
/// so a light data file changed does not leave the old lights in the
/// cache.
pub fn grid_key(
    loaded: &LoadedScene,
    game_key: &str,
    inputs: &LightInputs,
) -> store::Key {
    todo!()
}
/// Computes (or loads from `store`) the fitted lights GPU grid buffer and
/// colocated volumetric lights off the main thread.
pub fn build_for_scene(loaded: &LoadedScene, game_key: &str) -> Prebuilt {
    todo!()
}
/// Puts `grid` (`grid`) in `GRID`, and makes `GRID` the first time.
pub fn fill_grid(
    buffers: &mut bevy::asset::Assets<bevy::render::storage::ShaderBuffer>,
    grid: Vec<u8>,
) {
    todo!()
}
/// How far from a light it still gives a surface `FAINT` or more.
fn shown_to(light: &GridLight) -> f32 {
    todo!()
}
/// A direction as three signed bytes in the low bytes of a word, which
/// `odyssey.wesl` reads back with `unpack4x8snorm`.
fn bytes_of(way: Vec3) -> u32 {
    todo!()
}
/// The square of how far the line from `from` to `to` is from the
/// rectangle between `low` and `high`. It is 0 where they meet.
fn apart(from: Vec2, to: Vec2, low: Vec2, high: Vec2) -> f32 {
    todo!()
}
/// The grid's buffer for `lights`. `linked` has, for each room, a bit for
/// each room whose lights reach it. The buffer holds, in this order:
/// - two heads: how many columns and rows, where the lists start, the
///   grid's corner and one over a cell's width;
/// - the rooms' links;
/// - a word for each cell: where its list starts and how long it is;
/// - the cells' lists. A light in a list is two `vec4` side by side. The
///   first is its place and how far around it anything is lit. A surface
///   outside that reads no more of the light. The second is the rest,
///   packed: its colour (10 bits a channel, up to `COLOUR_MOST`), its
///   radius, the way a strip runs with its cone, and the way it shines
///   with its room.
///
/// A cell lists a light that shows anywhere over it. A strip shows
/// around its line, not around its middle, so it is left out of the cells
/// off its ends' sides.
///
/// A light is written into every list that holds it. A surface then
/// reads memory that lies together, which the graphics card does much
/// faster than reads all over a list of lights (measured on the Harbinger,
/// 17 November 2026).
///
/// A cell is `CELL` wide, or wider in an area too large for
/// `CELLS_ACROSS` of them or with too many lights for the buffer.
pub fn grid(
    lights: &[GridLight],
    linked: &[bevy::math::UVec4],
    room_scales: &[f32],
) -> Vec<u8> {
    todo!()
}
