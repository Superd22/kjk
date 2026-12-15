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
pub fn run(options: RunOptions) -> AppExit {
    todo!()
}
/// The game's screens' assets being opened on a thread (`open_screens`).
static SCREENS: Mutex<Option<JoinHandle<Result<GuiAssets, String>>>> = Mutex::new(None);
pub fn open_screens(campaign: vfs::Game) {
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
