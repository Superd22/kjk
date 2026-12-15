//! The running game: a window, or a headless run that renders into an image.
//! Either way a run gets its own folder under `kjk-artifacts/runs/` with a
//! log, a manifest and whatever its commands produce. A player's build (no
//! `probes`) keeps its runs in the user's own folder instead, the last
//! [`KEPT_RUNS`] of them: the logs a bug report wants, and nothing written
//! where the program was started from.
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use bevy::app::ScheduleRunnerPlugin;
use bevy::log::{BoxedLayer, LogPlugin, tracing_subscriber};
use bevy::prelude::*;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::window::{ExitCondition, WindowMode};
use bevy::winit::WinitPlugin;
use console::{CaptureTarget, Command, ConsolePlugin, DumpFacts, RunFolder};
use ui::assets::GuiAssets;
use crate::scene::{FrameSize, Headless, SceneContent, ScenePlugin};
use crate::viewer::LoadedScene;
pub struct RunOptions {
    pub commands: Vec<Command>,
    pub script: String,
    pub headless: bool,
    /// The headless frame size.
    pub size: (u32, u32),
    /// Facts about the machine for the manifest (games, fingerprints):
    /// gathered on a thread while the app runs (indexing every install
    /// took half a second and more before the app could start), and added
    /// to the manifest when the run ends.
    pub games: Box<dyn FnOnce() -> serde_json::Value + Send>,
    pub scene: Scene,
    /// What a program built on the game adds to its app (the level editor's
    /// plugins, `crates/level_editor`), after the game's own.
    pub plugins: Option<AddPlugins>,
    /// The program decides what a request to close the window does (the
    /// level editor asks first about changes not saved); without it the
    /// window closes.
    pub asks_before_closing: bool,
    /// The run opens a mixer even when its scene has no thunder to play.
    /// The level editor plays a level's music, its ambient sound and its
    /// sound objects through it, for its user to hear them.
    pub sound: bool,
    /// The title of a window opened by a tool, such as kjk Studio, which
    /// sets it from milestone M4 of its port. No command of `kjk` sets it.
    /// Such a window is never a player's run (`crash::PlayerRun`). It opens
    /// as a normal window,
    /// maximized, with a title bar and a close button, whatever display
    /// mode the game is set to. Without a title the run opens as the game
    /// does, in the player's display mode.
    pub tool_window: Option<&'static str>,
    /// Active `--profile` (path and loaded state) for main-menu and `--load` sessions.
    pub profile: Option<(PathBuf, std::sync::Arc<crate::profile::LoadedProfile>)>,
    /// Active `--bake <folder>` override for main-menu and `--load` sessions.
    pub bake: Option<PathBuf>,
    /// Built-in native combat modes compiled into this build.
    pub combat_modes: sim::CombatModeRegistry,
}
/// Adds a program's own plugins to the game's app (`RunOptions::plugins`).
pub type AddPlugins = Box<dyn FnOnce(&mut App) + Send>;
/// What the run shows.
pub enum Scene {
    Empty,
    Loaded(Box<LoadedScene>),
    /// The sim's placeholder world, stepped live (`kjk sim view`).
    #[cfg_attr(not(feature = "probes"), allow(dead_code))]
    Sim(Box<crate::sim_host::SimSetup>),
    /// A player on a stage, loading behind the window's loading screen
    /// (`kjk play`, `host`, `join`: `session_flow::launch`).
    Launch(crate::session_flow::Launch),
    /// The first-run setup (`setup`): the games found or chosen, then
    /// imported; `start`: the import at once.
    Setup { start: bool },
    /// A story of the UI catalogue on a virtual screen (`kjk gui
    /// catalogue`).
    Catalogue(Box<crate::catalogue_view::Start>),
}
/// Keeps the Chrome trace writer alive until the app is dropped; dropping it
/// flushes `trace.json`.
#[derive(Resource)]
struct TraceGuard(#[allow(dead_code)] std::sync::Mutex<tracing_chrome::FlushGuard>);
#[derive(Resource)]
struct Manifest(serde_json::Value);
/// Parses `KJK_VULKAN_EXTRA_EXTS` (comma-separated Vulkan device extension names),
/// filtering invalid entries and preserving first-seen order without duplicates.
pub(crate) fn parse_vulkan_extra_exts(raw: &str) -> Vec<String> {
    todo!()
}
fn configure_vulkan_extra_exts(app: &mut App) {
    todo!()
}
pub fn run(options: RunOptions) -> AppExit {
    todo!()
}
/// The game's screens' assets being opened on a thread (`open_screens`).
static SCREENS: Mutex<Option<JoinHandle<Result<GuiAssets, String>>>> = Mutex::new(None);
/// Starts opening the screens' assets of `campaign` (the game the run plays:
/// its tables, talk table and items; on the install the run shares,
/// `installs`) on a thread, so they open while a run loads.
/// The game's window as it is first made. The player cannot drag it smaller
/// than `display::SMALLEST_WINDOW`.
pub(crate) fn game_window() -> Window {
    todo!()
}
pub fn open_screens(campaign: vfs::Game) {
    todo!()
}
fn spawn_default_screens() -> JoinHandle<Result<GuiAssets, String>> {
    todo!()
}
/// Starts opening the default campaign's screens' assets (the newest save's
/// game, else KOTOR 1, falling back to KOTOR 2) on a background thread so
/// desktop launches warm them during startup.
pub fn open_screens_default() {
    todo!()
}
/// Returns either an already-finished `GuiAssets` result (`Ok`) or the
/// in-flight background `JoinHandle` (`Err`) for non-blocking windowed startup.
fn take_or_start_screens() -> Result<
    Result<GuiAssets, String>,
    JoinHandle<Result<GuiAssets, String>>,
> {
    todo!()
}
/// The screens' assets: those `open_screens` started, else opened now.
fn screen_assets() -> Result<GuiAssets, String> {
    todo!()
}
/// The screens moved to `campaign`'s data (`GuiAssets::set_campaign`, on
/// its shared install): the menu's New Game of it, a session of it. What
/// character creation chose from is read again; an install that does not
/// open leaves them as they are. When no mod profile is active, this keeps
/// cached textures and fonts through `GuiAssets::set_campaign`.
pub fn set_campaign(ui: &mut crate::ui_view::Ui, campaign: vfs::Game) {
    todo!()
}
/// Like [`set_campaign`], also wiring an active [`crate::profile::LoadedProfile`]
/// into both the campaign install and KOTOR 2's skin install, and reloading
/// runtime `UiTokens` and cached layouts even when the campaign game did not
/// change (Phase 3.2).
pub fn set_campaign_with_profile(
    ui: &mut crate::ui_view::Ui,
    campaign: vfs::Game,
    profile: Option<&crate::profile::LoadedProfile>,
) {
    todo!()
}
/// Explicit profile reload entry point for the currently active campaign.
pub fn reload_profile(
    ui: &mut crate::ui_view::Ui,
    profile: Option<&crate::profile::LoadedProfile>,
) {
    todo!()
}
/// Opens KOTOR 2's skin resolver with any active profile overlays mounted so
/// `Source::Skin` layouts and textures resolve mod assets in both K1 and TSL.
/// In a KOTOR 1 campaign, only the mods' UI files, UI art, and fonts are
/// layered onto KOTOR 2's base resolver so a K1 mod's `dialog.tlk` or other
/// non-UI files never replace KOTOR 2 skin data.
fn skin_resolver_with_profile(
    discovery: &vfs::Discovery,
    profile: Option<&crate::profile::LoadedProfile>,
    campaign_overlays: &[(String, std::sync::Arc<vfs::DirIndex>)],
) -> Result<vfs::resolver::Resolver, String> {
    todo!()
}
/// The screens' assets on `campaign`'s shared install (its index, base
/// resolver and talk table: the menu's is KOTOR 1's), skinned (`skinned`).
fn campaign_screens(campaign: vfs::Game) -> Result<GuiAssets, String> {
    todo!()
}
/// The campaign's screens in KOTOR 2's layouts and art: KOTOR 2 is
/// required.
pub fn skinned(
    assets: GuiAssets,
    discovery: &vfs::Discovery,
) -> Result<GuiAssets, String> {
    todo!()
}
/// Like [`skinned`], mounting any active profile onto KOTOR 2's skin resolver.
pub fn skinned_with_profile(
    mut assets: GuiAssets,
    discovery: &vfs::Discovery,
    profile: Option<&crate::profile::LoadedProfile>,
) -> Result<GuiAssets, String> {
    todo!()
}
/// Before a player's game first touches the saves with a new release, the
/// whole saves' folder kept in `save-backups` beside it
/// (`saves::backup_on_new_version`); not for saves elsewhere (`KJK_SAVES`).
fn back_saves_up() -> Result<(), String> {
    todo!()
}
/// The games' facts into the manifest the run wrote.
fn add_games(path: &std::path::Path, games: serde_json::Value) {
    todo!()
}
/// The engine's crates that open a span per system, per schedule, per
/// render pass and per parallel query, every frame. Logged from warnings
/// up, those spans are never made: at Bevy's `info`, the log's layers took
/// a sixth of each frame recording them (2026-11-07: Harbinger 141 to 160
/// fps). A trace (`KJK_PERF=1`) keeps them: they are what it shows.
const SPANNING: [&str; 6] = [
    "bevy_ecs",
    "bevy_render",
    "bevy_core_pipeline",
    "bevy_pbr",
    "bevy_app",
    "rapier3d",
];
/// The log's filter: Bevy's, and the spanning crates' spans off unless a
/// trace is wanted (`RUST_LOG` still overrides it all).
fn log_filter() -> String {
    todo!()
}
fn perf_enabled() -> bool {
    todo!()
}
/// Where what the runs write goes (run folders, checkpoints, extracts,
/// caches), under the working folder.
pub fn artifacts() -> &'static Path {
    todo!()
}
/// How many of its runs' folders a player's build keeps.
pub const KEPT_RUNS: usize = 10;
/// Where every run's folder is made: under the working folder, or in a
/// player's build the user's own folder's `logs`.
pub fn runs() -> PathBuf {
    todo!()
}
/// A player's build's oldest runs removed, so `keep` are left beside the
/// one about to be made, and the recent crashes (`crash::kept`). Their
/// names sort by their start.
fn prune_runs(runs: &Path, keep: usize) {
    todo!()
}
/// A folder named after the start time (UTC) and the process id.
pub fn create_run_folder() -> std::io::Result<PathBuf> {
    todo!()
}
/// The run's log file, and with `KJK_PERF=1` a Chrome/Perfetto trace, as
/// extra layers beside the console output.
fn run_layers(app: &mut App) -> Option<BoxedLayer> {
    todo!()
}
fn log_render_adapter(adapter: Res<RenderAdapterInfo>, mut facts: ResMut<DumpFacts>) {
    todo!()
}
fn write_manifest(
    manifest: Res<Manifest>,
    folder: Res<RunFolder>,
    facts: Res<DumpFacts>,
) {
    todo!()
}
/// Writes `facts` to `facts.json` in a new run folder, and says where;
/// the folder.
pub fn write_facts(facts: serde_json::Value) -> Option<std::path::PathBuf> {
    todo!()
}
/// Writes `facts` to `facts.json` in `folder`, and says where.
pub fn write_facts_in(folder: &Path, mut facts: serde_json::Value) {
    todo!()
}
/// A probe's checks, and its scenes' replays.
#[derive(Default)]
pub struct Report {
    checks: Vec<(String, bool)>,
    replays: Vec<(&'static str, bool)>,
}
impl Report {
    /// A line of the report, and whether it holds.
    pub fn check(&mut self, pass: bool, what: String) {
        todo!()
    }
    /// Whether scene `name`'s recording replayed to its end.
    #[cfg(feature = "probes")]
    pub fn replayed(&mut self, name: &'static str, same: bool) {
        todo!()
    }
    /// The last check (every replay the same, when there were scenes), the
    /// count, and `facts` with the checks written to `facts.json`.
    pub fn finish(mut self, mut facts: serde_json::Value) -> std::process::ExitCode {
        todo!()
    }
}
