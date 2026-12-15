//! A screen opened on stand-in data, or on a capture of play, and taken
//! through a story's steps (`kjk gui screen --step`, docs/UI-CATALOGUE.md).
//! The shell's catalogue verbs draw what this stages, and the in-game
//! catalogue shows it.
use ui::assets::GuiAssets;
use ui::catalogue::{Banner, Lobby, Size, Stage, Step};
use ui::icons::Kind;
use ui::over_play::Shown;
use ui::render::Render;
use vfs::{Discovery, Game};
/// What a story stages on one game: the screen as `screens::open` names it
/// (or `ui::catalogue::PLAY`), the steps taken on it, the session's error
/// the message screen shows, and the capture of play it starts from
/// (`data/ui/captures`) instead of stand-ins.
pub struct Scene {
    pub game: Game,
    pub screen: String,
    pub steps: Vec<Step>,
    pub error: Option<String>,
    pub capture: Option<String>,
}
impl Scene {
    /// `story` on `game`, played with `input` at `size`: the input's own
    /// steps (`Input::steps`) and then the story's, from the story's
    /// capture for that game and input or from stand-ins. It fails when the
    /// story is not drawn so (`Story::capture_for`).
    pub fn of(
        story: &ui::catalogue::Story,
        game: Game,
        input: ui::catalogue::Input,
        size: Size,
    ) -> Result<Scene, String> {
        todo!()
    }
}
/// A screen as a story left it: the stack it is open in, the view model
/// it is drawn from, and the assets it draws with.
pub struct Staged {
    scene: Scene,
    size: Size,
    assets: GuiAssets,
    vm: ui::vm::ViewModel,
    stack: ui::screen::Stack,
    /// A frame of input with nothing pressed, in the stack's window.
    quiet: ui::input::UiInput,
    /// Where the pointer is: the window's middle until `point` moves it.
    pointer: [f32; 2],
    /// How many times a step changed `vm.settings`. What is drawn over
    /// play keeps its pictures until this changes
    /// (`ui::hud_layer::Frame::settings`).
    settings: u32,
    /// What is drawn over play, for the story screen `play`
    /// (`ui::catalogue::PLAY`).
    over: Option<ui::over_play::OverPlay>,
    /// Photo mode's corner lines, after the step `photo on`.
    photo: Option<ui::screens::photo::Lines>,
    /// The kind of pad the step `pad` played with.
    pad: Kind,
}
/// A staged frame after the owner's input: its layers, and what the screens
/// made of the input.
pub struct Live {
    pub shown: Vec<Shown>,
    pub sounds: Vec<ui::intent::GuiSound>,
    pub intents: Vec<ui::intent::Intent>,
    pub refusals: Vec<String>,
}
/// `scene` opened as play opens it, in a window of `size`, and its steps
/// taken in turn.
pub fn stage(discovery: &Discovery, scene: Scene, size: Size) -> Result<Staged, String> {
    todo!()
}
/// `stage`, with the assets of the games in `kept` used again, when it
/// has them for the scene's game.
pub fn stage_with(
    kept: Option<&mut Kept>,
    discovery: &Discovery,
    scene: Scene,
    size: Size,
) -> Result<Staged, String> {
    todo!()
}
/// The assets of each game that a program staging many stories keeps
/// between them, so that a story of a game it has shown before does not
/// load them again: their textures, fonts, tables and the items looked up.
/// The staged screen in use owns its assets. `Kept::reclaim` takes them
/// back from it, before the next story is staged.
#[derive(Default)]
pub struct Kept {
    spare: std::collections::HashMap<Game, GuiAssets>,
}
impl Kept {
    /// The assets of `staged` taken into the keep, for the next staging to
    /// use. Until `staged` is replaced, or `restore`d, it draws with empty
    /// assets of its game.
    pub fn reclaim(
        &mut self,
        discovery: &Discovery,
        staged: &mut Staged,
    ) -> Result<(), String> {
        todo!()
    }
    /// The assets of `staged`, which failed to stage, taken into the keep.
    pub fn keep(&mut self, staged: Staged) {
        todo!()
    }
    /// The assets `reclaim` took from `staged` given back to it, when
    /// staging the next story failed.
    pub fn restore(&mut self, staged: &mut Staged) {
        todo!()
    }
}
/// The index of `game`'s talk table (`ui::catalogue::TalkIndex`), made once
/// for the program: it takes about as long as a story's whole staging.
fn talk_index(
    game: Game,
    tlk: &fmt_odyssey::tlk::Tlk,
) -> std::sync::Arc<ui::catalogue::TalkIndex> {
    todo!()
}
impl Staged {
    /// The party selection's stand-in companions given their bodies, which
    /// the in-game catalogue's 3D view draws. `kjk gui story` does not call
    /// this, because its pictures show a 3D view as a white box, and the
    /// party screen shows none without a body.
    pub fn name_models(&mut self) {
        todo!()
    }
    /// The screen opened, before any step but `level`, which sets the
    /// member before the screen opens. The view model is that of the
    /// scene's capture, or else what the game fills for the screen
    /// (character creation's choices, the session's error for `message`).
    pub fn open(
        discovery: &Discovery,
        scene: Scene,
        size: Size,
    ) -> Result<Staged, String> {
        todo!()
    }
    /// `open`, with the assets of the scene's game that `kept` holds used
    /// again.
    pub fn open_with(
        kept: Option<&mut Kept>,
        discovery: &Discovery,
        scene: Scene,
        size: Size,
    ) -> Result<Staged, String> {
        todo!()
    }
    /// The frame as it stands, drawn at the scene's size, with what Back
    /// does on its top screen. Back is taken last, so the stack is left
    /// as Back left it.
    pub fn render(&mut self) -> Render<'_> {
        todo!()
    }
    pub fn game(&self) -> Game {
        todo!()
    }
    pub fn stack(&self) -> &ui::screen::Stack {
        todo!()
    }
    /// The stack, to drive by hand, and the view model it draws from.
    pub fn stack_mut(&mut self) -> (&mut ui::screen::Stack, &ui::vm::ViewModel) {
        todo!()
    }
    pub fn vm(&self) -> &ui::vm::ViewModel {
        todo!()
    }
    pub fn assets(&self) -> &GuiAssets {
        todo!()
    }
    pub fn assets_mut(&mut self) -> &mut GuiAssets {
        todo!()
    }
    /// Whether the scene is the story screen `play`, what is drawn over
    /// play.
    pub fn is_play(&self) -> bool {
        todo!()
    }
    /// The control tree of `layers`, a frame of this stack that `live`
    /// drew, as `shown` names it. Back is not taken, so the stack is left
    /// as it is.
    pub fn tree(
        &self,
        layers: Vec<Shown>,
        shown: serde_json::Value,
    ) -> serde_json::Value {
        todo!()
    }
    /// The setting `key` set to `value` in the view model, which draws
    /// what stands over play again.
    pub fn set_setting(&mut self, key: &str, value: String) {
        todo!()
    }
    /// The frame as it stands, bottom layer first. What a screen refused
    /// to draw is printed.
    pub fn frame(&mut self) -> Vec<Shown> {
        todo!()
    }
    /// The frame after a frame of input with nothing pressed.
    pub fn quiet_frame(&mut self) -> Live {
        todo!()
    }
    /// The stack's window changed to the one of `size`. The pointer keeps
    /// its place relative to the window.
    pub fn set_size(&mut self, size: Size) {
        todo!()
    }
    /// The frame after `input`, which the catalogue in the game gives it
    /// (what the owner's mouse, keys and pad did, in the stack's window),
    /// as a frame of play stacks it (`ui::over_play::OverPlay::compose`):
    /// what is drawn over play, the screens of the stack and what stands
    /// over them.
    pub fn live(&mut self, input: &ui::input::UiInput) -> Live {
        todo!()
    }
    /// `step` taken, and a quiet frame after it. A raw press and a screen
    /// move print the intents they raised, and a screen move prints where
    /// it left the focus.
    pub fn step(&mut self, discovery: &Discovery, step: &Step) -> Result<(), String> {
        todo!()
    }
}
/// The bars over two enemies' heads (`duel_view`), to either side of the
/// window's middle: one hurt with most of its Stamina, one with little of
/// either, both of a level 8 character.
fn stand_in_overhead() -> Vec<ui::vm::OverheadView> {
    todo!()
}
/// The host's request card (`dialogue_view::requests`): the second player
/// asking the host into a conversation with the game's first companion,
/// with the keys of the input in use (`pad` while a pad plays).
fn stand_in_requests(
    assets: &mut GuiAssets,
    game: Game,
    pad: Option<crate::pad::PadKind>,
) -> ui::vm::RequestsView {
    todo!()
}
/// The banner over every screen (`party_calls::banner`) in a game of three
/// players: a break the second called, or a ready check the second asked
/// for to the Taris upper city (KOTOR 2's Telos crew quarters), the third
/// not ready.
fn stand_in_banner(banner: Banner, game: Game) -> String {
    todo!()
}
/// `kind` the pad the view model's hints are drawn for.
fn padded(vm: &mut ui::vm::ViewModel, kind: crate::pad::PadKind) {
    todo!()
}
/// The view model of the scene's screen on stand-ins, as play fills it
/// for that screen, with the settings as play shows them
/// (`KJK_SETTINGS` names another).
fn stand_ins(
    discovery: &Discovery,
    scene: &Scene,
    assets: &mut GuiAssets,
) -> Result<ui::vm::ViewModel, String> {
    todo!()
}
/// What only the game knows, for a story staged on `assets`.
struct Known<'a> {
    discovery: &'a Discovery,
    assets: &'a mut GuiAssets,
}
/// The pad of `kind`, as the game names its buttons.
fn pad_kind(kind: Kind) -> Result<crate::pad::PadKind, String> {
    todo!()
}
impl ui::catalogue::Source for Known<'_> {
    fn assets(&mut self) -> &mut dyn ui::assets::Assets {
        todo!()
    }
    fn game(&self) -> Game {
        todo!()
    }
    fn item(&mut self, template: &str) -> Option<ui::assets::ItemLook> {
        todo!()
    }
    fn chargen(&mut self) -> ui::vm::ChargenView {
        todo!()
    }
    fn workbench(&mut self, lab: bool) -> ui::vm::WorkbenchView {
        todo!()
    }
    fn member(&mut self) -> ui::vm::CharacterView {
        todo!()
    }
    fn stances(&mut self) -> Vec<(String, String)> {
        todo!()
    }
    fn stance_title(&mut self, folder: &str) -> String {
        todo!()
    }
    fn credits(&mut self) -> Vec<Vec<u8>> {
        todo!()
    }
    fn displays(&mut self) -> Vec<ui::vm::DisplayChoice> {
        todo!()
    }
    fn party(&mut self, all: bool) -> ui::vm::PartySelectionView {
        todo!()
    }
    fn lobby(&mut self, lobby: &Lobby) -> Result<ui::vm::LobbyView, String> {
        todo!()
    }
    fn duel_bars(&mut self) -> Vec<ui::vm::OverheadView> {
        todo!()
    }
    fn requests(&mut self, pad: Option<Kind>) -> ui::vm::RequestsView {
        todo!()
    }
    fn banner(&mut self, banner: Banner) -> String {
        todo!()
    }
    fn photo_lines(&mut self, pad: Option<Kind>) -> ui::screens::photo::Lines {
        todo!()
    }
    fn pad_names(&mut self, pad: Kind) -> Result<Vec<(String, String)>, String> {
        todo!()
    }
    fn level(
        &mut self,
        vm: &mut ui::vm::ViewModel,
        class: u8,
        level: u8,
    ) -> Result<(), String> {
        todo!()
    }
}
/// The sizes the resolution screen offers on a 1920 x 1080 screen at 60
/// Hz, the window at its first size (1280 x 720).
fn stand_in_displays() -> Vec<ui::vm::DisplayChoice> {
    todo!()
}
/// The save id the `lobby checkpoint PATH` step opens: the checkpoint at
/// `path` written into the saves folder (`KJK_SAVES`, a scratch folder in a
/// check) as the game's checkpoint save 99 (`tsl-99`), named by the
/// checkpoint's file name, so the lobby reads a copy.
fn checkpoint_save(game: Game, path: &str) -> Result<String, String> {
    todo!()
}
/// The host's view of the lobby on the save `id`, with two guests.
fn saved_lobby(discovery: &Discovery, id: String) -> Result<ui::vm::LobbyView, String> {
    todo!()
}
/// What the lobby on a real save shows, as one line of JSON for the lobby's
/// checks (`cargo xtask lobby --sections`): the story's character in the
/// main character's place, each companion offered and its choice, what each
/// slot plays, how the save's party table marks the part of the story (the
/// companion the first seat is switched to, the companion leading, the
/// party's members and its puppets), the main character (`main_facts`),
/// and the companion leading once Start has written the lobby's party.
fn lobby_facts(
    chosen: &crate::lobby_host::Chosen,
    lobby: &session::lobby::Lobby,
) -> String {
    todo!()
}
/// The main character as `save` holds it: whether its avatar is there,
/// whether it can be played (`lobby_host::main_playable`), and how far it
/// stands from the companion leading the party.
fn main_facts(save: &sim::Save) -> serde_json::Value {
    todo!()
}
/// The companions a stand-in lobby lists, by party number and template, in
/// each game's party selection order.
const LOBBY_K1: &[(u8, &str)] = &[
    (0, "p_bastilla"),
    (1, "p_cand"),
    (2, "p_carth"),
    (3, "p_hk47"),
    (4, "p_jolee"),
    (5, "p_juhani"),
    (6, "p_mission"),
    (7, "p_t3m4"),
    (8, "p_zaalbar"),
];
const LOBBY_TSL: &[(u8, &str)] = &[
    (0, "p_atton"),
    (1, "p_baodur"),
    (2, "p_mand"),
    (3, "p_g0t0"),
    (4, "p_handmaiden"),
    (5, "p_hk47"),
    (6, "p_kreia"),
    (7, "p_mira"),
    (8, "p_t3m4"),
    (9, "p_visas"),
];
/// The two KOTOR 2 companions that take another's place, Hanharr (in
/// Mira's) and the Disciple (in the Handmaiden's). A mod can recruit them
/// beside the companions whose place they take.
const LOBBY_TSL_STAND_INS: &[(u8, &str)] = &[(10, "p_hanharr"), (11, "p_disciple")];
/// The companions a stand-in screen lists: the game's usual ten (nine in
/// KOTOR 1), and with `all` KOTOR 2's stand-ins too, as a mod that recruits
/// every companion makes them.
fn stand_in_roster(game: Game, all: bool) -> Vec<(u8, &'static str)> {
    todo!()
}
/// The table a script's party selection screen shows (`kjk gui screen
/// <game> party`, and the `party all` step for every companion of KOTOR 2
/// available): the game's companions by their own names and portraits,
/// the first and third picked.
fn stand_in_party(
    assets: &mut GuiAssets,
    game: Game,
    all: bool,
) -> ui::vm::PartySelectionView {
    todo!()
}
/// A lobby the lobby screen shows (`kjk gui screen <game> lobby`, the
/// `lobby guest` step for a guest's view, and the `lobby hero` and `lobby
/// hero guest` steps where the first guest plays the main character): the
/// game's companions by its own names and portraits, two guests who chose
/// the third and first, the fifth taken away by the story, the main
/// character played by slot `hero`, seen from slot `own`. With `all` (the
/// `lobby all` step) every companion of KOTOR 2 is recruited, as a mod
/// makes them, and none is taken away.
fn stand_in_lobby(
    assets: &mut GuiAssets,
    game: Game,
    own: usize,
    hero: usize,
    all: bool,
) -> ui::vm::LobbyView {
    todo!()
}
/// A lobby whose save's party has one companion and no other recruited
/// (the Endar Spire with Trask): the first guest plays him and the second
/// flies a remote droid, seen from the second guest's slot.
fn droid_lobby(assets: &mut GuiAssets, game: Game) -> ui::vm::LobbyView {
    todo!()
}
/// The member the character page shows: the first seat's character, whose
/// stance may be picked, with level 1 and scores of 10.
fn stand_in_member() -> ui::vm::CharacterView {
    todo!()
}
/// The member the character page shows and the level-up screen levels
/// (`level CLASS N`): a level `N` character of `CLASS` (a `classes.2da`
/// row) with the class's recommended scores and every feat the class grants
/// up to level `N`, who has the experience for level `N + 1`. The level-up
/// screen offers that level's picks as the game's levelling counts them.
fn stand_in_level(
    vm: &mut ui::vm::ViewModel,
    assets: &mut GuiAssets,
    class: u8,
    level: u8,
) -> Result<(), String> {
    todo!()
}
/// What the bench draws (`workbench_view::of`): TSL's prologue's table
/// (`tutitemcreate.2da`, what its garage workbench opens), or the lab
/// station's (`lab`), 12 components (chemicals), a stand-in maker with 4
/// ranks of each skill, carrying two blasters, a vibroblade and medpacs.
fn stand_in_bench(assets: &mut GuiAssets, lab: bool) -> ui::vm::WorkbenchView {
    todo!()
}
