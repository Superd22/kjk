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
/// Whether the setup comes before the menu: a game is not found, or the
/// setup was never done.
pub fn needed(discovery: &Discovery) -> bool {
    todo!()
}
/// Like [`needed`], but when `odyssey_only` is true (Odyssey-native profile),
/// Jedi Academy is optional and only at least one KOTOR install is required.
pub fn needed_for_profile(discovery: &Discovery, odyssey_only: bool) -> bool {
    todo!()
}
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
    fn new(discovery: Discovery) -> Setup {
        todo!()
    }
    fn all_found(&self) -> bool {
        todo!()
    }
    /// The buttons on the screen, in the order focus moves through them.
    fn acts(&self) -> Vec<Act> {
        todo!()
    }
    /// `path` taken as the player's folder for `game`, and the games found
    /// again.
    fn choose(&mut self, game: Game, path: &Path) {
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
fn text(value: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(value), TextFont::from_font_size(size), TextColor(color))
}
fn button(act: Act, label: &str) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        act,
        Node {
            padding: UiRect::axes(px(18), px(9)),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(6)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(PANEL),
        BorderColor::all(EDGE),
        children![text(label, 17.0, TEXT)],
    )
}
/// Why `game`'s folder was refused, in the log, when it was and nothing
/// else was found for it.
fn log_refusal(discovery: &Discovery, game: Game) {
    todo!()
}
/// What the screen says of `game`'s install: where it is and how it was
/// found, or why not.
fn status(discovery: &Discovery, game: Game) -> (String, Color) {
    todo!()
}
/// The screen built again from the state, when it changed.
fn build(
    mut commands: Commands,
    mut setup: ResMut<Setup>,
    roots: Query<Entity, With<Root>>,
    cameras: Query<(Entity, Has<CompositingSpace>), With<Camera2d>>,
) {
    todo!()
}
fn game_row(
    page: &mut ChildSpawnerCommands,
    setup: &Setup,
    game: Game,
    name: &str,
    role: &str,
) {
    todo!()
}
fn footer(page: &mut ChildSpawnerCommands, setup: &Setup) {
    todo!()
}
/// Mouse: a button hovered takes the focus; pressed, it acts.
fn pointer(
    mut setup: ResMut<Setup>,
    pressed: Query<&Act, Added<Pressed>>,
    hovered: Query<(&Hovered, &Act), Changed<Hovered>>,
) {
    todo!()
}
/// Keys and gamepads: focus moves through the buttons and the focused one
/// acts; while a folder is typed, Enter takes it and Escape leaves it.
fn navigate(
    mut setup: ResMut<Setup>,
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: crate::pad::Pads,
    mut stick_was: Local<f32>,
) {
    todo!()
}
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
/// Where the folder dialog opens for `game`: its folder, else the folder of
/// another game found (the same store's library, likely), else none.
fn start_folder(discovery: &Discovery, game: Game) -> Option<PathBuf> {
    todo!()
}
/// The import's steps as they come; at its end, Ready (the setup done) or
/// why not; Ready's time up, the program starts again.
fn follow(mut setup: ResMut<Setup>, time: Res<Time>, mut exit: MessageWriter<AppExit>) {
    todo!()
}
/// The import, on its thread: the other two games opened (a broken install
/// is told now, not in the menu), then KOTOR's shared data made into the
/// store.
fn import(sender: &Sender<Step>) -> Result<(), String> {
    todo!()
}
/// The buttons painted for the focus and the pointer.
fn paint(
    setup: Res<Setup>,
    mut buttons: Query<(&Act, Has<Pressed>, &mut BackgroundColor, &mut BorderColor)>,
) {
    todo!()
}
/// A headless run's `ui setup …` requests, as a person's keys and gamepad
/// would send them: `ui setup type WORDS`, `ui setup key NAME` (Enter,
/// Escape, Tab, Backspace or Paste), `ui setup pad connect` and
/// `ui setup pad BUTTON` (South, East, DPadUp or DPadDown). A key goes to
/// the focused text field as Bevy sends it there in a window, and to the
/// keyboard's state. A key or button is let go one frame later.
#[allow(clippy::too_many_arguments)]
fn scripted_input(
    headless: Res<crate::scene::Headless>,
    requests: Option<ResMut<console::UiRequests>>,
    focus: Res<bevy::input_focus::InputFocus>,
    mut keyboard: MessageWriter<bevy::input::keyboard::KeyboardInput>,
    mut pads: MessageWriter<bevy::input::gamepad::RawGamepadEvent>,
    mut connections: MessageWriter<bevy::input::gamepad::GamepadConnectionEvent>,
    mut commands: Commands,
    mut held: Local<(Vec<bevy::input::keyboard::KeyboardInput>, Vec<GamepadButton>)>,
    mut pad: Local<Option<Entity>>,
) {
    todo!()
}
