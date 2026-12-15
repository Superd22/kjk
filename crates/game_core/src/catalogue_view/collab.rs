//! What the catalogue offers an agent and its owner beyond looking (docs/UI-LOOP.md,
//! "Working with the catalogue"): the bridge an agent drives it through, a
//! tryout saved as a story, hot reload, outlines and backdrops. The
//! catalogue calls the functions here at a few places of its frame and from
//! its keys, so that its own file stays small.
mod backdrop;
mod bridge;
mod outline;
mod record;
use bevy::prelude::*;
use serde_json::{Value, json};
use ui::catalogue::{SIZES, Step, Story};
use ui::draw::DrawList;
use ui::input::UiInput;
use super::{Catalogue, Start};
use crate::story_watch::Watch;
pub use backdrop::{Backdrop, Shown, show};
use bridge::Bridge;
#[cfg(feature = "probes")]
pub use bridge::probes as command_probes;
use record::Recorder;
/// How long the controls must stay as they are, in seconds, before the
/// control tree is built for them. The tree draws the screens a second
/// time to read the colours behind the words, so it is not built while the
/// controls keep changing.
const TREE_SETTLE: f32 = 0.3;
/// What the catalogue showed when the log last looked, to log what changed.
#[derive(Debug, Clone, PartialEq, Default)]
struct Seen {
    story: String,
    size: String,
    outlines: bool,
    backdrop: String,
    still: String,
}
pub struct Collab {
    bridge: Option<Bridge>,
    bridge_failed: bool,
    recorder: Recorder,
    watch: Watch,
    outlines: bool,
    backdrop: Backdrop,
    stills: backdrop::Stills,
    /// The still the play backdrop shows now: its key, and what it is
    /// (`making`, `ready` or the failure).
    still: Option<(String, String)>,
    /// Where the change this frame comes from, for the log: `keyboard`,
    /// `mouse`, `pad`, `console`, `agent` or `disk`. It is empty when
    /// nothing was asked this frame.
    pub source: &'static str,
    seen: Seen,
    /// The control tree of the frame it was built for, with the
    /// fingerprint of that frame's controls (`record::fingerprint`).
    tree: Option<(u64, Value)>,
    /// The fingerprint of the controls last frame, and how many seconds
    /// they have been as they are.
    tree_print: u64,
    tree_settled: f32,
    /// What the state file holds besides its revision and its tree, and the
    /// version of the tree it holds.
    written: Option<(Value, u64)>,
    tree_version: u64,
    revision: u64,
    /// The stories this tryout has been saved as.
    saved: Vec<String>,
    /// The console's commands that the bridge's `console LINE` asked for,
    /// until the frame hands them to the console (`console::Appended`).
    pub console: Vec<console::Command>,
    /// The focus before the frame's input.
    focus: Option<String>,
    commands: bridge::Queue,
    /// The save key pressed this frame, with where it came from. It saves
    /// once the frame is drawn.
    save_key: Option<&'static str>,
}
impl Collab {
    /// Whether the outline view is on.
    pub fn outlines(&self) -> bool {
        todo!()
    }
    /// The name of the backdrop behind the screens.
    pub fn backdrop_name(&self) -> &'static str {
        todo!()
    }
    pub fn new(start: &Start) -> Collab {
        todo!()
    }
    /// Another story of `module` opened: its file is the one watched, and
    /// what was recorded of the last tryout goes.
    pub fn opened(&mut self, module: &str) {
        todo!()
    }
    /// The story opened again: what was recorded of the last tryout goes.
    pub fn restaged(&mut self) {
        todo!()
    }
}
/// What the catalogue's keys for the tools of this module do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Outlines,
    Backdrop,
    SaveTryout,
}
/// The catalogue's key for `tool` was pressed.
pub fn act(cat: &mut Catalogue, tool: Tool) {
    todo!()
}
fn log(cat: &mut Catalogue, source: &str, change: &str, detail: Value) {
    todo!()
}
/// Where the input of this frame came from.
pub fn source_of(
    keyboard: bool,
    mouse: bool,
    pad: bool,
    scripted: bool,
) -> &'static str {
    todo!()
}
/// The start of a frame: the bridge opened on the first one, the files
/// that changed on disk read again, and the agent's commands taken.
pub fn begin(cat: &mut Catalogue, run: Option<&std::path::Path>, dt: f32) {
    todo!()
}
/// One line of the command file.
fn command(cat: &mut Catalogue, line: &str) -> Result<(), String> {
    todo!()
}
fn switch(word: &str) -> Result<Option<bool>, String> {
    todo!()
}
/// The story `module/name` opened, on the game it is on now when it is
/// drawn on it.
fn open(cat: &mut Catalogue, wanted: &str) -> Result<(), String> {
    todo!()
}
/// `step` taken on the staged screen, as `source` asked.
fn step(cat: &mut Catalogue, step: &str, source: &str) -> Result<(), String> {
    todo!()
}
/// The open story read from disk and staged again, the steps of the tryout
/// taken once more.
fn reload(cat: &mut Catalogue, changed: &[String]) {
    todo!()
}
/// The tryout saved as a story at the end of its module's story file. It
/// starts as the open story does and takes the recorded steps after its own,
/// and its replay is checked before it is written.
fn save(cat: &mut Catalogue, name: Option<&str>, source: &str) -> Result<(), String> {
    todo!()
}
/// The recorder before the screens take `input`, which came from `source`.
pub fn before(cat: &mut Catalogue, input: &UiInput, source: &'static str) {
    todo!()
}
/// The end of a frame: what changed is logged, and the state file written
/// when something it holds changed.
pub fn end(cat: &mut Catalogue, input: &UiInput, dt: f32) {
    todo!()
}
/// What the catalogue shows differently from the last look is logged, with
/// the source that asked for it, and taken as the new look. The first look
/// logs nothing.
fn log_changes(cat: &mut Catalogue) {
    todo!()
}
/// The control tree of the frame is built when the frame's controls changed
/// and have stayed as they are for `TREE_SETTLE` seconds. Whether the tree
/// is of this frame.
fn tree(cat: &mut Catalogue) -> bool {
    todo!()
}
/// The state file, rewritten when anything but the revision differs from
/// what it holds.
fn publish(cat: &mut Catalogue) {
    todo!()
}
/// What the screens' image is drawn from: the screens, with the backdrop
/// under them and the outlines over them when those are on. The screens'
/// own lists are borrowed, not copied, so a frame with the outlines on
/// copies nothing of them.
pub struct Composed<'a> {
    under: Option<DrawList>,
    layers: &'a [DrawList],
    over: Option<DrawList>,
}
impl Composed<'_> {
    /// The lists, bottom first.
    pub fn lists(&self) -> Vec<&DrawList> {
        todo!()
    }
}
pub fn composed(cat: &Catalogue) -> Composed<'_> {
    todo!()
}
/// The still of the game world that the play backdrop needs, asked for
/// and looked at once a frame. It is made in the background, so the
/// screens show the plain backdrop until it is ready.
fn still_tick(cat: &mut Catalogue) {
    todo!()
}
/// The still the play backdrop shows now, with its name, once it is made.
pub fn still(cat: &Catalogue) -> Option<(&str, &backdrop::Picture)> {
    todo!()
}
