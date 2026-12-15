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
impl Staged {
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
    pub fn game(&self) -> Game {
        todo!()
    }
    pub fn stack(&self) -> &ui::screen::Stack {
        todo!()
    }
    pub fn vm(&self) -> &ui::vm::ViewModel {
        todo!()
    }
    pub fn assets(&self) -> &GuiAssets {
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
    /// The frame as it stands, bottom layer first. What a screen refused
    /// to draw is printed.
    pub fn frame(&mut self) -> Vec<Shown> {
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
/// What only the game knows, for a story staged on `assets`.
struct Known<'a> {
    discovery: &'a Discovery,
    assets: &'a mut GuiAssets,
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
