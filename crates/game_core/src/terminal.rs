//! Computers' conversations on KOTOR's computer screen (render side only:
//! it reads the presented snapshots' conversations and goods):
//!
//! - while this player is in a conversation whose DLG is a computer's
//!   (`ConversationType` 1), the `computer` screen shows its line and
//!   replies (`<CUSTOMn>` filled in), and what the terminals' scripts
//!   read: the user's Computer Use and Repair totals, with what
//!   effects, items and feats add and the key ability's modifier
//!   (`GetSkillRank` on `GetPartyMemberByIndex(0)`, the character its
//!   player controls, which is also what both games' computer screens
//!   show; in co-op the body standing in the conversation, a guest's
//!   companion too: `Engine::skilled`), and the
//!   stack of spikes and of parts they find on it (`GetItemPossessedBy`
//!   tags `K_COMPUTER_SPIKE`, `K_REPAIR_PART`, `GetNumStackedItems`);
//!   `dialogue_view` keeps only the voice;
//! - each new line starts the screen's rows over;
//! - a camera feed (a line filmed by a placed camera while it plays,
//!   including while paused by a script) steps the screen aside;
//! - while a camera feed shows, the feed's look is over the view
//!   (`ui::screens::feed`), and a click or Enter skips its line;
//! - it closes when the conversation ends, the screens over it staying;
//!   one closed any other way opens again;
//! - the screen's answers go into the command as the cinematic screen's do
//!   (`dialogue_view::ReplyInput`), a reply only among those offered;
//!   Leave too, its row or its key, while the conversation may be left
//!   (R6, `Snapshot::may_leave`).
use bevy::prelude::*;
use fmt_odyssey::dlg::Kind as DlgKind;
use sim::combat::sheet::skills;
use sim::inventory::{Goods, PARTY};
use sim::script::dialogue::Pick;
use ui::assets::GuiAssets;
use ui::draw::Textures;
use ui::intent::Intent;
use ui::skin::Source;
use ui::vm::ComputerView;
use crate::dialogue_view::{CONFIRM, ReplyInput, Watching, node_text, shown};
use crate::settings::{Action as KeyAction, KeyMap};
use crate::sim_host::{OwnSeat, PresentedSnapshot, SceneSwap};
use crate::ui_view::{Ui, UiIntents};
const SCREEN: &str = "computer";
const SPIKE: &str = "k_computer_spike";
const PART: &str = "k_repair_part";
pub struct TerminalPlugin;
impl Plugin for TerminalPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
/// The line shown: the conversation, its entry, when it was shown.
type Line = (u32, u32, u64);
/// The stacks of spikes and of parts the scripts find on `pc`: the first
/// item of each tag, by id, that it wears or the party carries.
fn stacks(assets: &mut GuiAssets, goods: &Goods, pc: u32) -> (u32, u32) {
    todo!()
}
/// This player's computer conversation as the screen shows it, and its
/// line; none when it is in none, or its line is a camera feed.
fn view(
    assets: &mut GuiAssets,
    snapshot: &sim::Snapshot,
    (seat, followed): (sim::Seat, Option<sim::SimId>),
    swap: &SceneSwap,
    map: &KeyMap,
) -> Option<(ComputerView, Line)> {
    todo!()
}
/// Whether a computer's line is on its camera feed: a line filmed by a
/// placed camera (its own `CameraAngle` is 6, its `CameraID` names the
/// camera) shows the camera's view while it plays (`until_ms != u64::MAX`,
/// including while paused by a script; both games' live feed screen,
/// `computercamera`, whose Enter cancels the feed back to the computer).
/// Once the line has finished playing and offers player replies
/// (`until_ms == u64::MAX`), the computer screen returns so those replies
/// can be chosen even if the entry itself is silent. Peragus' shift
/// console's camera lines carry their room's name and a 20 s delay. A
/// `CameraID` on a line of another angle films nothing: the cinematic
/// view does not use it either (`play_view::line_shot`).
fn feeds(entry: &fmt_odyssey::dlg::Node, until_ms: u64) -> bool {
    todo!()
}
/// Whether this player's computer conversation is on a camera feed
/// (`feeds`).
fn on_feed(
    snapshot: &sim::Snapshot,
    (seat, followed): (sim::Seat, Option<sim::SimId>),
    swap: &SceneSwap,
) -> bool {
    todo!()
}
fn show(
    presented: Option<Res<PresentedSnapshot>>,
    own: Option<Res<OwnSeat>>,
    watching: Option<Res<Watching>>,
    map: Option<Res<KeyMap>>,
    swap: Option<Res<SceneSwap>>,
    mut ui: ResMut<Ui>,
    mut line: Local<Option<Line>>,
) {
    todo!()
}
/// The keys, the key map and the mouse buttons the answers read.
type AnswerInput<'a> = (
    Option<Res<'a, ButtonInput<KeyCode>>>,
    Option<Res<'a, KeyMap>>,
    Option<Res<'a, ButtonInput<MouseButton>>>,
);
/// The screen's answers, for the command: a reply among those offered, the
/// end of the line, or Leave (its row, or its key while the conversation
/// may be left).
fn answer(
    ui: Res<Ui>,
    mut intents: ResMut<UiIntents>,
    mut input: ResMut<ReplyInput>,
    (keys, map, buttons): AnswerInput,
    mut swallowed: ResMut<crate::swallow::Swallowed>,
    pad: Option<Res<crate::pad::PadPresses>>,
) {
    todo!()
}
/// The probes (`kjk sim probes --only "computer camera feeds"`): which of a
/// computer conversation's lines step its screen aside for a camera feed.
/// The DLG is written here as a GFF and read back. A placed-camera line
/// (angle 6) feeds while it plays (`until_ms != u64::MAX`, timed or
/// paused by a script). Once it finishes and waits for player replies
/// (`until_ms == u64::MAX`), or on any other camera angle, the computer
/// screen shows instead.
#[cfg(feature = "probes")]
pub fn feed_probes() -> sim::probe::Checks {
    todo!()
}
