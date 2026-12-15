//! The first-run setup: before the main menu, the three games kjk
//! plays from found or chosen (KOTOR for the campaign, Jedi Academy for
//! movement, sabers and the Force, KOTOR II for the screens' look), then
//! KOTOR's shared data imported into the store (`import_verbs::prepare`).
//! It draws with Bevy's UI and its own font: no game's may be found yet.
//!
//! A folder is chosen with the platform's dialog, or typed or pasted; the
//! choice goes in the settings (`install.k1`, …), which `discover` reads
//! after the environment's variables. Mouse, keys and gamepads all drive it.
//! When it is done (`setup.done`), the program starts again on its main
//! menu (`restart`).
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use bevy::camera::CompositingSpace;
use bevy::ecs::system::NonSendMarker;
use bevy::input::gamepad::GamepadButton;
use bevy::input_focus::AutoFocus;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle};
use bevy::ui::Pressed;
use bevy::ui_widgets::{Button, TextInput};
use vfs::{Discovery, Game, Source};
use crate::settings::{Settings, install_key};
/// The setting saying the setup was done.
const DONE: &str = "setup.done";
/// The games as the setup lists them: their names and what each brings.
const GAMES: [(Game, &str, &str); 3] = [
    (
        Game::Kotor1,
        "Star Wars: Knights of the Old Republic",
        "The campaign: its worlds, story and dialogue.",
    ),
    (
        Game::JediAcademy,
        "Star Wars Jedi Knight: Jedi Academy",
        "Movement, lightsabers and the Force.",
    ),
    (Game::Kotor2, "Star Wars: Knights of the Old Republic II", "The look of the menus."),
];
const BACKGROUND: Color = Color::srgb(0.035, 0.045, 0.06);
const PANEL: Color = Color::srgb(0.07, 0.085, 0.11);
const EDGE: Color = Color::srgb(0.16, 0.19, 0.24);
const ACCENT: Color = Color::srgb(0.36, 0.66, 0.92);
const TEXT: Color = Color::srgb(0.9, 0.92, 0.95);
const DIM: Color = Color::srgb(0.55, 0.6, 0.67);
const FOUND: Color = Color::srgb(0.45, 0.82, 0.52);
const MISSING: Color = Color::srgb(0.95, 0.68, 0.3);
const REFUSED: Color = Color::srgb(0.95, 0.45, 0.42);
/// How long "Ready" shows before the program starts again.
const READY_SECONDS: f32 = 1.0;
/// This run's setup finished: the program starts again (`restart`).
static FINISHED: AtomicBool = AtomicBool::new(false);
/// Whether this run's setup finished.
pub fn finished() -> bool {
    todo!()
}
/// This program again with no arguments (its main menu), in place of this
/// process (on Windows, beside it as this one ends).
pub fn restart() -> std::io::Error {
    todo!()
}
/// The setup's screen. `start`: its import starts at once when every game
/// is found (`kjk setup --start`, for scripted runs).
#[derive(Default)]
pub struct SetupPlugin {
    pub start: bool,
}
impl Plugin for SetupPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
/// What a button does.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
    /// The platform's folder dialog, for the game.
    Locate(Game),
    /// The folder typed or pasted.
    Type(Game),
    /// The typed folder taken, or left.
    Accept,
    Cancel,
    /// The import, then the menu.
    Start,
    Quit,
}
enum Phase {
    Choosing,
    Importing,
    Failed(String),
    /// Imported: seconds left before the program starts again.
    Ready(f32),
}
/// What the import's thread sends: a step begun, a step's detail, the end.
enum Step {
    Begin(String),
    Detail(String),
    Done(Result<(), String>),
}
#[derive(Resource)]
struct Setup {
    discovery: Discovery,
    phase: Phase,
    /// The game whose folder is being typed.
    editing: Option<Game>,
    /// The import's steps so far, and whether each is a detail.
    lines: Vec<(String, bool)>,
    job: Option<Mutex<Receiver<Step>>>,
    /// The focused button's place in `acts`.
    focus: usize,
    /// The screen is built again this frame.
    dirty: bool,
    /// Buttons pressed, to act on this frame.
    pending: Vec<Act>,
}
impl Setup {
    /// The buttons on the screen, in the order focus moves through them.
    fn acts(&self) -> Vec<Act> {
        todo!()
    }
    fn chosen(game: Game) -> Option<String> {
        todo!()
    }
}
/// The screen's root.
#[derive(Component)]
struct Root;
/// The folder being typed.
#[derive(Component)]
struct PathField;
/// The buttons pressed this frame acted on. On the main thread: the
/// platform's folder dialog wants it (macOS).
fn act(
    mut setup: ResMut<Setup>,
    fields: Query<&EditableText, With<PathField>>,
    headless: Res<crate::scene::Headless>,
    mut exit: MessageWriter<AppExit>,
    _main_thread: NonSendMarker,
) {
    todo!()
}
/// The import, on its thread: the other two games opened (a broken install
/// is told now, not in the menu), then KOTOR's shared data made into the
/// store.
fn import(sender: &Sender<Step>) -> Result<(), String> {
    todo!()
}
