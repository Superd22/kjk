//! The game's window as the options have it (`settings`, `Display`): a
//! window of a size, borderless over its whole screen, or fullscreen in
//! one of the screen's own modes; v-sync; a frame rate limit (`pace`); the
//! samples a pixel takes on every camera drawing to the window (they share
//! its main texture only while they agree); and the brightness, a gamma
//! over the whole frame (`ui_composite`). Alt+Enter goes between the window and borderless.
//! The screen resolution page offers (`vm.displays`) the sizes of common
//! windows that fit the window's screen, borderless, and the screen's own
//! modes. Sizes are the screen's pixels, not its points.
//!
//! Only Linux uses the screen's own modes (`exclusive_on`). On macOS and
//! Windows fullscreen is borderless over the whole screen, and the page
//! offers no screen modes. macOS has no exclusive fullscreen worth the name
//! (winit panics when the screen's mode will not change). On Windows,
//! winit changes the whole desktop's mode and makes the window topmost,
//! while the render thread may still be presenting to the swapchain made
//! for the old mode. A player on Vulkan with an NVIDIA card (v0.17.0) had
//! the GPU device lost one second after the switch. Bevy quits on a lost
//! device at the next frame, and its log never said so, so that frame never
//! came. The topmost window then covered the screen at the changed mode
//! with nothing answering, and the whole PC seemed frozen until it was
//! forced off. Borderless changes no mode and is not topmost, and
//! Alt+Enter's switch to it worked for both players who reported this.
//!
//! A change of display is put to the window once (`show`). A fullscreen
//! mode waits for its screen to be known, with the window left as it is
//! meanwhile, so no mode is put to the screen twice.
//!
//! What the settings ask is put to the screen and the GPU first
//! (`placed`): a window bigger than the screen, or than the GPU draws, and a
//! mode the screen no longer has are not tried. A display other than the
//! default is on trial until frames have run a while (`TRIAL`, a file
//! beside the settings): a start that finds the file opens in a window and
//! says so (`recover`); `kjk --reset-display` does the same by hand.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use bevy::app::MainScheduleOrder;
use bevy::camera::RenderTarget;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::prelude::*;
use bevy::render::renderer::RenderDevice;
use bevy::window::{
    Monitor, MonitorSelection, OnMonitor, PresentMode, PrimaryMonitor, PrimaryWindow,
    VideoModeSelection, WindowMode, WindowPosition, WindowResizeConstraints,
};
use ui::vm::DisplayChoice;
use crate::settings::Settings;
use crate::temporal::Antialias;
use crate::ui_composite::UiComposite;
use crate::ui_view::Ui;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayMode {
    Window,
    Borderless,
    Fullscreen,
}
impl DisplayMode {
    /// The mode a setting names (a window when it names none).
    pub fn named(name: &str) -> DisplayMode {
        todo!()
    }
    pub fn name(self) -> &'static str {
        todo!()
    }
}
/// How the window is shown.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct Display {
    pub mode: DisplayMode,
    /// The window's or the fullscreen mode's size (screen pixels); none:
    /// as it is (a window), the screen's own (fullscreen).
    pub size: Option<UVec2>,
    pub vsync: bool,
    /// The most frames a second the game draws (`pace`); none: as many as
    /// the GPU or v-sync allow.
    pub frame_limit: Option<u32>,
    /// Multisampling, TAA or DLSS (`temporal`).
    pub antialias: Antialias,
    /// How strongly a temporal choice's frame is sharpened, 0 to 1
    /// (`sharpen`).
    pub sharpening: f32,
    /// The frame's encoded values to the power of 1 / this.
    pub gamma: f32,
    /// The area's grass is drawn (`grass::option`).
    pub grass: bool,
    /// How many times KOTOR's density the Ultra path's grass shapes grow
    /// at (`grass_blades`), from the next area loaded.
    pub grass_density: f32,
    /// Frame generation mode (`frame_gen`).
    pub frame_gen: crate::frame_gen::FrameGenMode,
}
impl Default for Display {
    fn default() -> Display {
        todo!()
    }
}
/// A size a setting names (`1920x1080`).
pub fn size_named(name: &str) -> Option<UVec2> {
    todo!()
}
fn size_name(size: UVec2) -> String {
    todo!()
}
/// A display as the resolution page names it (`Window 1280 x 720`).
fn label(mode: DisplayMode, size: Option<UVec2>) -> String {
    todo!()
}
/// The smallest window the player can drag the game's window to, in the
/// window's points. Bevy's ambient occlusion makes a texture with 5 mip
/// levels, which needs a frame at least 16 pixels on each side. Bevy's bloom
/// makes a texture 512 pixels high and as wide as the frame's shape asks, so
/// a frame 1280 pixels wide and 16 high asked for one 40,960 pixels wide.
/// Either made the graphics device refuse the frame, and the game quit.
/// Bevy's own smallest window is 180 by 120 points, and a window wider than
/// 3840 points at that height still asked for a bloom texture too wide. A
/// window at least 320 by 240 points keeps both inside the device's limits
/// on screens up to 7680 points wide. The sizes the options offer are all
/// larger than this. A minimized window is still 0 by 0 pixels, and Bevy
/// draws nothing into it.
pub const SMALLEST_WINDOW: Vec2 = Vec2::new(320.0, 240.0);
/// The limits the game's window is resized within (`SMALLEST_WINDOW`).
pub fn window_limits() -> WindowResizeConstraints {
    todo!()
}
/// Whether a window of `size` fits a screen of `full`, with room for its
/// title bar.
fn fits_window(size: UVec2, full: UVec2) -> bool {
    todo!()
}
/// The brightness slider's gamma: a half to twice, 1 in the middle.
pub fn gamma(fraction: f32) -> f32 {
    todo!()
}
/// Windows offered where they fit the screen: 4:3, 16:10, 16:9, 21:9.
const WINDOWS: [(u32, u32); 16] = [
    (1024, 768),
    (1280, 720),
    (1280, 800),
    (1280, 960),
    (1366, 768),
    (1440, 900),
    (1600, 900),
    (1600, 1200),
    (1680, 1050),
    (1920, 1080),
    (1920, 1200),
    (2560, 1080),
    (2560, 1440),
    (2560, 1600),
    (3440, 1440),
    (3840, 2160),
];
/// Whether the screen's own modes are offered and used on the system named
/// `os` (`std::env::consts::OS`). Windows and macOS take fullscreen as
/// borderless (see the module's notes).
fn exclusive_on(os: &str) -> bool {
    todo!()
}
/// Whether this system's fullscreen uses the screen's own modes
/// (`exclusive_on`). A resource, so a probe can try either.
#[derive(Resource, Debug, Clone, Copy)]
struct ScreenModes {
    exclusive: bool,
}
impl Default for ScreenModes {
    fn default() -> ScreenModes {
        todo!()
    }
}
/// The smallest fullscreen mode offered.
const SMALLEST: UVec2 = UVec2::new(800, 600);
/// The mode the game's window is made in. It is borderless when the saved
/// settings ask for borderless, or for fullscreen on a system that takes
/// fullscreen as borderless. It is a window when the settings ask for
/// anything else, or when the last start did not get going with its
/// display (its trial's file is still there).
///
/// A window made borderless does not switch to borderless at startup. On
/// Windows, v0.22.0 made that switch 76 ms after the window was made, and
/// the window then kept drawing at its first size of 1280 x 720.
pub fn opening_mode() -> WindowMode {
    todo!()
}
/// `opening_mode` for a saved `mode` and `size`. A mode that needs the
/// screen to be known (a window of a size, a screen's own mode) is made as
/// a window, and `show` puts it to the window later.
fn opening(
    mode: DisplayMode,
    size: Option<UVec2>,
    on_trial: bool,
    exclusive: bool,
) -> WindowMode {
    todo!()
}
/// How long a borderless window may differ from its screen's size before
/// `fill_screen` puts it to the screen's size.
const FILL_SECONDS: f64 = 1.0;
/// How many times `fill_screen` puts one borderless window to its screen's
/// size before it stops trying.
const FILL_TRIES: u8 = 3;
/// On Windows, a borderless window that is not its screen's size for
/// `FILL_SECONDS` is put to the screen's size, and the log says so.
///
/// Windows reports a window's new size after each change. When the report
/// of the window's first size (1280 x 720) comes after the report of its
/// borderless size, Bevy takes the first size as the window's size. Bevy
/// then draws at 1280 x 720 and asks Windows for a window of that size. A
/// minimized window (0 x 0) is left alone.
fn fill_screen(
    mut windows: Query<(&mut Window, Option<&OnMonitor>), With<PrimaryWindow>>,
    monitors: Query<(Entity, &Monitor, Has<PrimaryMonitor>)>,
    time: Res<Time<Real>>,
    mut wrong: Local<(Option<f64>, u8)>,
) {
    todo!()
}
pub struct DisplayPlugin;
impl Plugin for DisplayPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
    /// `Pace` runs last of all the frame's schedules, after every plugin
    /// has put its own in order (the vitals' `FrameEnd` among them).
    fn finish(&self, app: &mut App) {
        todo!()
    }
}
/// The schedule that holds a frame for the frame rate limit. It runs after
/// the frame's work, so the time spent waiting is not counted as work by
/// the vitals of a dump.
#[derive(ScheduleLabel, Debug, Hash, PartialEq, Eq, Clone)]
struct Pace;
/// The most frames a second the game draws in play when v-sync is off and
/// the player set no frame rate limit. Without it a graphics card runs at
/// its full power draw all the time, and a weak power supply can switch the
/// whole computer off under that load (issue 318).
const PLAY_CEILING: u32 = 240;
/// The most frames a second the game draws while a screen is open or the
/// window is in the background. A menu draws little, so without this it
/// would draw many hundreds of frames a second for nothing.
const RESTING_CEILING: u32 = 60;
/// Whether the safety ceilings are switched off (`KJK_UNCAPPED=1`). The
/// benchmark sets it, because it measures how fast the game can draw.
pub(crate) fn uncapped() -> bool {
    todo!()
}
/// The frame rate the pacer holds frames to, or none to leave them alone.
/// The player's own limit counts first. When v-sync is off and no limit is
/// set, play is held to `PLAY_CEILING`. A screen or a background window is
/// held to `RESTING_CEILING` whether v-sync is on or off.
fn paced_rate(display: &Display, resting: bool, ceilings: bool) -> Option<u32> {
    todo!()
}
/// Effective real-frame pacer target when `fg_generating` is active: halves
/// the play ceiling so the player's `frame_limit` (and `PLAY_CEILING`) caps
/// **presented** output frames rather than real frames alone.
pub fn paced_rate_for_fg(
    display: &Display,
    resting: bool,
    ceilings: bool,
    fg_generating: bool,
) -> Option<u32> {
    todo!()
}
/// The most frames a second `pace` lets the game draw in this run, as the
/// bug report tells them: in play, then while a screen is open or the window
/// is in the background. None means no limit. `window` says whether the run has a
/// window, since the ceilings apply only then.
pub(crate) fn paced_rates(
    display: &Display,
    window: bool,
) -> (Option<u32>, Option<u32>) {
    todo!()
}
/// Holds each frame until its time while a frame rate is due (`paced_rate`),
/// so the GPU and CPU rest between frames. It runs in every frame the app
/// runs, a menu's too. The ceilings apply only to a game with a window.
/// A headless run keeps its own pace of 60 frames a second, or no limit at
/// all with `KJK_UNCAPPED=1` (`runtime`). The sim keeps its own clock
/// (`sim_host`), so a limit changes how many ticks a frame steps, never what
/// a tick does.
fn pace(
    display: Res<Display>,
    windows: Query<&Window, With<PrimaryWindow>>,
    screens: Option<Res<crate::ui_view::UiOpen>>,
    fg_status: Option<Res<crate::frame_gen::FrameGenStatus>>,
    mut ceilings: Local<Option<bool>>,
    mut next: Local<Option<Instant>>,
) {
    todo!()
}
/// How long a frame ending at `now` waits, and when the next frame is due:
/// a period after the one before, so a frame that waited too long is made
/// up by the next one's shorter wait. A frame later than a whole period
/// waits for nothing and starts the count again from itself.
fn paced(due: Option<Instant>, now: Instant, period: Duration) -> (Duration, Instant) {
    todo!()
}
/// Every camera drawing to the window takes the window's new size in the
/// frame it changes. Bevy sizes a camera anew only when the window's
/// resize message comes, or when the camera is new or its projection
/// changes; but the window holds the size `show` asks for at once, and the
/// message comes only once the system has resized the window (later, on
/// Windows; a fullscreen mode's change takes a second). A camera made
/// meanwhile (a movie's, a fade's) took the new size while the others
/// kept the old, and the cameras on one window share the colour texture
/// the first of them sized: the new one's depth no longer matched it, and
/// wgpu ended the game ("Attachments have differing sizes": a resolution
/// changed in the options, or the settings' size taken at start).
fn cameras_in_step(
    windows: Query<&Window, (With<PrimaryWindow>, Changed<Window>)>,
    mut seen: Local<Option<(UVec2, f32)>>,
    mut cameras: Query<(&RenderTarget, &mut Projection)>,
) {
    todo!()
}
#[cfg(feature = "probes")]
pub fn probes() -> sim::probe::Checks {
    todo!()
}
/// The mode the window is made in: borderless for borderless, and for
/// fullscreen where fullscreen is borderless. A window for a window of a
/// size, for a screen's own mode, and for a borderless display whose last
/// start did not get going.
#[cfg(feature = "probes")]
fn window_opens_borderless() -> Result<String, String> {
    todo!()
}
/// A 1920 x 1080 screen at 60 Hz with that one mode.
#[cfg(feature = "probes")]
fn probe_screen() -> Monitor {
    todo!()
}
/// Windows and macOS use no screen modes and Linux does. Where none are
/// used, the resolution page offers no fullscreen rows, and a stored
/// fullscreen of 1920 x 1080 opens borderless over the screen. Where they
/// are used, the page offers the screen's 1920 x 1080 mode.
#[cfg(feature = "probes")]
fn fullscreen_by_system() -> Result<String, String> {
    todo!()
}
/// `show` over seven frames for each display, with the screen known only
/// from the third: the window's mode changes once, to the display's own,
/// and no mode is put meanwhile. Fullscreen 1920 x 1080 with the screen's
/// modes waits for the screen and then takes its mode; fullscreen without
/// them and borderless are borderless from the first frame. The same
/// display asked again changes nothing, and a window after it is one
/// change more. The trial's file names the display tried.
#[cfg(feature = "probes")]
fn change_put_once() -> Result<String, String> {
    todo!()
}
/// Each display mode chosen on the resolution page is saved, and two starts
/// after it, each with its trial run out, open in it: a window of 1280 x
/// 720, borderless, and fullscreen at 1920 x 1080. Alt+Enter's choice is
/// saved too: a window becomes borderless, and borderless and fullscreen
/// become a window.
#[cfg(feature = "probes")]
fn display_modes_kept() -> Result<String, String> {
    todo!()
}
/// The frame rate limit's setting and pacing at 50 frames a second (20 ms
/// a frame): 0 and words set no limit; a first frame waits for nothing; a
/// frame done 5 ms after the one before waits 15 ms; one that woke 2 ms
/// late and then took 5 ms waits 13 ms, so the rate holds; one 30 ms late
/// waits for nothing and counts again from itself.
#[cfg(feature = "probes")]
fn frame_limit_paces() -> Result<String, String> {
    todo!()
}
/// `paced_rate` for each mix of v-sync, a player's limit (none, 30 or 144),
/// a screen or background window, and the ceilings on or off. Play with
/// v-sync on and no limit is left alone. Play with v-sync off and no limit
/// is held to 240. A screen is held to 60, or to the player's limit when it
/// is lower. With the ceilings off (`KJK_UNCAPPED`), only the player's limit
/// counts.
#[cfg(feature = "probes")]
fn frame_rate_ceilings() -> Result<String, String> {
    todo!()
}
/// `placed` over the displays a settings file can hold, on a 1920 x 1080
/// screen at 60 Hz (or none), with a GPU of 16384 a side (or 1024).
#[cfg(feature = "probes")]
fn stored_displays_fit() -> Result<String, String> {
    todo!()
}
/// A settings file of a fullscreen mode, a game's folder and a key bound,
/// with the mode on trial: another process's trial is not ended by this
/// one; the next start puts the display back to a window and says what it
/// tried, once, keeping the folder and the key; a trial this process ends
/// leaves no file.
#[cfg(feature = "probes")]
fn failed_start() -> Result<String, String> {
    todo!()
}
/// Bevy's own camera sizing over a window resized without its message yet
/// (as `show` leaves it until the system resizes the window), with a
/// camera made meanwhile: with `cameras_in_step` the old camera and the
/// new agree on the new size; without it they do not (the crash's cause,
/// shown so the probe can still see it).
#[cfg(feature = "probes")]
fn cameras_share_a_resize() -> Result<String, String> {
    todo!()
}
/// The game's window cannot be dragged smaller than a frame that Bevy's
/// bloom and ambient occlusion can draw. Bloom's texture is 512 pixels high
/// and as wide as the frame's shape asks, and it must fit the 16,384 pixels
/// a device allows. Ambient occlusion needs 16 pixels a side, and the
/// upscaler at Performance draws half the window's side.
#[cfg(feature = "probes")]
fn smallest_window_draws() -> Result<String, String> {
    todo!()
}
/// A minimized window is 0 by 0 pixels. The screens' image is kept at its
/// size while the window stays minimized, rather than made again on every
/// frame, and it is made at the window's new size once when the window comes
/// back at another size.
#[cfg(feature = "probes")]
fn minimized_keeps_screens() -> Result<String, String> {
    todo!()
}
/// `size 0 0` in a headless run sizes every camera drawing the frame 0 by 0,
/// as Bevy sizes the cameras of a minimized window, and keeps their
/// projections finite. `size` with the frame's own size brings them back.
#[cfg(feature = "probes")]
fn minimized_frame_sizes_cameras() -> Result<String, String> {
    todo!()
}
/// The screen the window is on, else the primary one.
fn screen<'a>(
    window: Option<&OnMonitor>,
    monitors: &'a Query<(Entity, &Monitor, Has<PrimaryMonitor>)>,
) -> Option<&'a Monitor> {
    todo!()
}
/// `screen`, with its entity.
pub(crate) fn screen_entity<'a>(
    window: Option<&OnMonitor>,
    monitors: &'a Query<(Entity, &Monitor, Has<PrimaryMonitor>)>,
) -> Option<(Entity, &'a Monitor)> {
    todo!()
}
/// The screen's sizes it can be put in, the largest first.
fn modes(monitor: &Monitor) -> Vec<UVec2> {
    todo!()
}
/// What the resolution page offers: windows that fit the screen (with
/// room for a title bar), the largest first; borderless; the screen's
/// own modes where `exclusive`. The one `window` is shown as now is marked.
pub(crate) fn choices(
    monitor: &Monitor,
    window: &Window,
    exclusive: bool,
) -> Vec<DisplayChoice> {
    todo!()
}
/// The one choice of a run with no window: a window as large as the frame
/// it draws.
fn headless_choice(frame: (f32, f32)) -> DisplayChoice {
    todo!()
}
/// Whether the area being played has water that Modern Water draws and
/// grass, for the graphics menu's descriptions. Nothing outside an area.
/// It is looked at only while a screen is open, as nothing else reads it.
fn area_has(
    ui: Option<ResMut<Ui>>,
    scene: Option<Res<crate::scene::SceneContent>>,
    materials: Option<Res<crate::scene::AnimatedMaterials>>,
) {
    todo!()
}
/// The resolution page's choices, for the screen the window is on now. Also
/// the anti-aliasing choices, Shadows at Ultra and Volumetrics at Ultra this
/// machine offers in this area, and
/// Lighting at Enhanced Lightmaps where the lighting download is installed.
fn offer(
    windows: Query<(&Window, Option<&OnMonitor>), With<PrimaryWindow>>,
    monitors: Query<(Entity, &Monitor, Has<PrimaryMonitor>)>,
    ui: Option<ResMut<Ui>>,
    temporal: Option<Res<crate::temporal::Temporal>>,
    screen_modes: Res<ScreenModes>,
    rays: Option<Res<crate::ray_structures::RayQueries>>,
    fog_grid: Option<Res<crate::fog_grid::FogGridArea>>,
) {
    todo!()
}
/// Alt+Enter: the window borderless, or back to a window. The choice is
/// saved at once and shown on the options pages. It went through the
/// screens' intents before, which the frame could drop unheard when this
/// system ran after the settings had taken theirs.
fn alt_enter(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Option<ResMut<Settings>>,
    mut display: ResMut<Display>,
    ui: Option<ResMut<Ui>>,
) {
    todo!()
}
/// A window made borderless, or a borderless or fullscreen one put back to
/// a window, and saved.
fn switch_window(settings: &mut Settings) {
    todo!()
}
/// Where `show` puts the window: its mode, the size a window takes (none:
/// as it is), and whether the screen was known to choose them by.
#[derive(Debug, Clone, PartialEq)]
struct Placed {
    mode: WindowMode,
    size: Option<UVec2>,
    settled: bool,
}
/// The window `mode` and `size` make on `screen` (the window's, if known),
/// with a GPU drawing at most `limit` pixels a side, `exclusive` where the
/// screen's own modes are used. What would not hold is not tried:
/// - a window's size that does not fit the screen, or the GPU, leaves the
///   window as it is (the size kept from another screen, or edited);
/// - a fullscreen size the screen has no mode of (no longer), or the GPU
///   cannot draw, is borderless;
/// - of a size's modes, the one at the screen's refresh rate now, else the
///   fastest; the deepest colour of those;
/// - the screen named by its entity: winit's own idea of the window's
///   screen can be none, and Bevy panics then.
///
/// A window's size and a fullscreen mode wait for the screen. `show` puts
/// nothing to the window until they are settled.
fn placed(
    mode: DisplayMode,
    size: Option<UVec2>,
    screen: Option<(Entity, &Monitor)>,
    limit: u32,
    exclusive: bool,
) -> Placed {
    todo!()
}
/// The window as `Display` has it: mode and size when either changed,
/// v-sync always, put to the screen and the GPU first (`placed`). A change
/// is put to the window once, when its screen is known; until then the
/// window stays as it is. A display other than the default goes on trial
/// (`Trial`).
#[allow(clippy::too_many_arguments)]
fn show(
    display: Res<Display>,
    mut windows: Query<(&mut Window, Option<&OnMonitor>), With<PrimaryWindow>>,
    monitors: Query<(Entity, &Monitor, Has<PrimaryMonitor>)>,
    device: Option<Res<RenderDevice>>,
    screen_modes: Res<ScreenModes>,
    mut trial: ResMut<Trial>,
    time: Res<Time<Real>>,
    mut shown: Local<Option<(DisplayMode, Option<UVec2>)>>,
) {
    todo!()
}
/// The file a display on trial is noted in, beside the settings.
const TRIAL: &str = "display-trial";
/// How long frames run before a display on trial is taken as good.
const TRIAL_SECONDS: f64 = 5.0;
/// The display on trial: since when (real seconds) and in which file.
#[derive(Resource)]
struct Trial {
    since: Option<f64>,
    file: Option<PathBuf>,
}
impl Default for Trial {
    fn default() -> Trial {
        todo!()
    }
}
impl Trial {
    /// `tried` (its label) on trial from `now`; none ends the trial.
    fn start(&mut self, tried: Option<String>, now: f64) {
        todo!()
    }
}
/// The trial's file: `TRIAL` beside the settings' file.
fn trial_file() -> Option<PathBuf> {
    todo!()
}
/// Notes `tried` on trial by this process in `file`.
fn begin_trial(file: &Path, tried: &str) {
    todo!()
}
/// Removes `file` when this process wrote it (another may be trying its
/// own: the menu's next process, started as this one ends).
fn end_trial(file: &Path) {
    todo!()
}
/// A display on trial that has run `TRIAL_SECONDS` of frames is good.
fn trial_settles(mut trial: ResMut<Trial>, time: Res<Time<Real>>) {
    todo!()
}
/// The run ended well: a display still on trial did no harm.
pub fn ended_well() {
    todo!()
}
/// The display the last start tried and did not get going with, put back
/// to a window: what the main menu tells (`crash::notice`).
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct DisplayReset(pub String);
impl DisplayReset {
    pub fn notice(&self) -> String {
        todo!()
    }
}
/// A start after one that did not get going with the display it tried
/// (the trial's file is there): the window's mode and size back to their
/// defaults, saved; nothing else changes.
pub(crate) fn recover(settings: &mut Settings) -> Option<DisplayReset> {
    todo!()
}
fn recover_from(settings: &mut Settings, file: &Path) -> Option<DisplayReset> {
    todo!()
}
/// `kjk --reset-display`: the window's mode and size back to their
/// defaults, and no display on trial.
pub fn reset() {
    todo!()
}
/// The composite's gamma (the brightness slider).
fn brightness(display: Res<Display>, mut composites: Query<&mut UiComposite>) {
    todo!()
}
/// The share of the player's most health at or under which the low health
/// vignette creeps in.
const LOW_HEALTH: f32 = 0.25;
/// How long the low health vignette takes to come all the way in (seconds).
const LOW_HEALTH_IN_SECONDS: f32 = 0.25;
/// How long the low health vignette takes to fade all the way out
/// (seconds).
const LOW_HEALTH_OUT_SECONDS: f32 = 1.5;
/// Where the low health vignette's fade stands: whether it is heading in,
/// how far in it was when it last turned, and how far along the turn's
/// fade it is (0 to 1).
#[derive(Default)]
struct VignetteFade {
    low: bool,
    from: f32,
    along: f32,
    shown: f32,
}
impl VignetteFade {
    /// The fade `seconds` later, heading in while `low`. A change of way
    /// starts a new fade from where the vignette stands, so it never jumps.
    /// A fade that has only part of the way to go takes that part of the
    /// full time. Coming in, it starts fast and slows (a cubic ease out).
    /// Fading out, it eases in and out (smoothstep).
    fn step(&mut self, low: bool, seconds: f32) -> f32 {
        todo!()
    }
}
/// The low health vignette (`UiComposite::vignette`, drawn by
/// `ui_composite.wgsl` under every screen). It comes in while the HUD shows
/// the player's health at a quarter of its most or less, and the camera
/// page's "Low Health Vignette" is on (`ui::draw::low_health_vignette`).
/// It comes in from the screen's edges over a quarter of a second
/// (`LOW_HEALTH_IN_SECONDS`), starting fast. Above a quarter it fades back
/// out over a second and a half (`LOW_HEALTH_OUT_SECONDS`), easing in and
/// out (`VignetteFade`). A run's `dump` writes how far it is in
/// (`low_health`).
fn low_health(
    time: Res<Time>,
    (ui, photo): (Option<Res<Ui>>, Option<Res<crate::photo_mode::PhotoMode>>),
    mut composites: Query<&mut UiComposite>,
    (mut facts, dump_due): (ResMut<console::DumpFacts>, Res<console::DumpDue>),
    mut fade: Local<VignetteFade>,
) {
    todo!()
}
/// `dump`'s `display`: the window as it is, and what the options ask.
fn facts(
    display: Res<Display>,
    windows: Query<&Window, With<PrimaryWindow>>,
    monitors: Query<(Entity, &Monitor, Has<PrimaryMonitor>)>,
    mut facts: ResMut<console::DumpFacts>,
) {
    todo!()
}
/// The low health vignette's fade (`VignetteFade`), stepped 1 ms at a time.
/// Coming in, it is fully in after 0.25 s and nearly half in after a
/// fifth of that, because it starts fast. Fading out, it is fully out after
/// 1.5 s and near half way at the middle. Health that drops again halfway
/// through the fade out turns it back in from where it stands, so no step
/// moves it more than a little.
#[cfg(feature = "probes")]
fn vignette_fades() -> Result<String, String> {
    todo!()
}
