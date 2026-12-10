//! The modern character designer, the screen that takes the place of
//! character creation's portrait picker when the setting
//! `ui.character_designer` is `modern`. It keeps KOTOR 2's frame, colours,
//! fonts and sounds, and lays them out as a character creator of 2026
//! would. Its layout is `data/ui/layouts/designer_modern.toml`.
//!
//! - The head takes most of the left side. Dragging it with the mouse, the
//!   arrows under it and the triggers turn it. The zoom button, the pad's X
//!   and the wheel over it go from the face to the head and shoulders and
//!   to the whole body. The face button plays one of KOTOR's expressions on
//!   the head: still, talking, laughing or sad.
//! - Under it, the KOTOR heads of the sex are presets, as portraits. The
//!   design starts from the one chosen: our own fitted version of that
//!   head, with its sex, its shape and its painted skin
//!   (`head_live::starting`), when there is one.
//! - On the right, a row of icons names the groups of sliders. The bumpers
//!   step through them. Typing anywhere searches every group's sliders by
//!   name.
//! - Each row is a slider's name, its slider and its value. The rows
//!   scroll past their first and last, with the wheel and the right stick,
//!   and a bar beside them shows where they are.
//! - In a group with a left and a right side, three buttons choose whether
//!   a slider moves both sides or one of them.
//! - The last group, Portrait, chooses the expression, the pose and the
//!   head's turn of the main character's portrait. While it is open, the
//!   head shows them, held still, and Take picture keeps them in the head
//!   record (`head_live::portrait`), with a small picture of the view.
//!
//! The design is shown as our own head, when the tool `kjk_head` has
//! written one (`kjk_game::our_head`). With the head's kit, the panel lists
//! its sliders (`sliders::panel`), and each change of a value rebuilds the
//! head in the view (`ControlState::design`).

mod sliders;

use fmt_odyssey::gui::{Control, Gui};

use crate::draw::{DrawList, Quad, Textures};
use crate::edit::EditBox;
use crate::input::Key;
use crate::intent::Intent;
use crate::layout_files::{Numbered, copy_of};
use crate::paint::{ControlState, Painter};
use crate::screen::{Pointer, Screen, ScreenId};
use crate::screens::tab::{enabled, hidden, image, shown, text};
use crate::skin::Source;
use crate::vm::{Pose, SceneView, ViewModel};
use head_live::portrait::{BACKGROUND_COLOURS, Background, Choice, EXPRESSIONS, POSES};
use sliders::{
    CHOICES, COLOURING, PORTRAIT_TURN, RANDOM_REACH, SKIN_ABOUT, SKIN_SLIDERS, Tab, Values,
    splitmix,
};

/// The rows the page shows at once.
const ROWS: usize = 10;
const LABELS: Numbered = Numbered::new("LBL_ROW#", ROWS);
const SLIDES: Numbered = Numbered::new("SLI_ROW#", ROWS);
const VALUES: Numbered = Numbered::new("LBL_VAL#", ROWS);
const CHOOSES: Numbered = Numbered::new("BTN_ROW#", ROWS);
/// The swatch of a colour choice's colour, over its button's left end.
const SWATCH_ROWS: Numbered = Numbered::new("SWATCH_ROW#", ROWS);

/// The group tabs, in the panel's order, then the colouring group's and
/// the portrait group's. Each shows its tab's icon. The tabs past the
/// portrait group's are hidden.
const TABS: Numbered = Numbered::new("BTN_TAB#", 12);

/// The portrait group's name, and how far the arrows, the triggers and the
/// turn's slider turn the portrait's head at each step (degrees).
const PORTRAIT: &str = "Portrait";
const PORTRAIT_STEP: i8 = 5;
/// How far the background's direction moves at each step of its slider (degrees).
const DIRECTION_STEP: i16 = 15;
const PORTRAIT_ZOOM: usize = 1;
/// How long a slider being dragged rests before the portrait's view shows its value, so that a drag does not ask for a view at each
/// step.
const DRAG_REST: f32 = 0.15;
/// How long the view flashes when a picture is taken (seconds).
const FLASH: f32 = 0.4;

/// The KOTOR heads shown at once as presets.
const PRESETS: Numbered = Numbered::new("BTN_PRESET#", 6);

/// The side buttons: both sides, the left one, the right one.
const SIDES: [&str; 3] = ["BTN_SIDE0", "BTN_SIDE1", "BTN_SIDE2"];
const SIDE_WORDS: [&str; 3] = ["Both sides", "Left", "Right"];

/// The parts of the brow and forehead group, in the side buttons' place:
/// the forehead's sliders, the brow ridge's and the eyebrows' section.
const PARTS: [&str; 3] = ["BTN_PART0", "BTN_PART1", "BTN_PART2"];
const PART_WORDS: [&str; 3] = ["Forehead", "Brow ridge", "Eyebrows"];
const EYEBROWS: usize = 2;
/// The kit's tab that holds the brow ridge (`sliders::RIDGE`).
const BROW_TAB: &str = "mh_brow";

/// The places in `head_paint::brows::Panel::values` of the eyebrows'
/// sliders under each heading, before Advanced. Grey hairs sits with the
/// colour.
const BROW_GREY: usize = 11;
const BROW_SHAPE: std::ops::Range<usize> = 0..9;
const BROW_HAIR: std::ops::Range<usize> = 9..11;
const BROW_ADVANCED: std::ops::Range<usize> = 12..head_paint::brows::PANEL_CONTROLS;

/// The brow colour choice's words, in the order of
/// `head_paint::hair_groups::HairGroup::brow_colour_choice`: its own
/// colour, the hair's, then each hair colour as a swatch.
fn brow_colour_words(choice: usize) -> &'static str {
    match choice {
        0 => "Its own colour",
        1 => "Match the hair",
        k => head_live::hair_colour::HAIR_COLOUR_NAMES.get(k - 2).copied().unwrap_or(""),
    }
}
const BROW_COLOUR_CHOICES: usize = 2 + head_live::hair_colour::HAIR_COLOURS.len();

/// How far the arrows and the triggers turn the head (degrees), and how
/// far a drag turns it for each layout pixel.
const TURN_STEP: f32 = 30.0;
const TURN_PER_PIXEL: f32 = 1.2;

/// The zooms, closest first: the words, whether the view is the head's,
/// and its pose's span and lowering.
const ZOOMS: [(&str, bool, f32, f32); 3] = [
    ("Face", true, 1.2, -0.08),
    ("Head and shoulders", true, 1.7, 0.2),
    ("Whole body", false, 1.0, 0.0),
];

/// The expressions the head shows, and the clip of KOTOR's that plays each
/// on the head (none: the body's idle).
const FACES: [(&str, Option<&str>); 4] = [
    ("Still", None),
    ("Talking", Some("talk")),
    ("Laughing", Some("tlklaugh")),
    ("Sad", Some("tlksad")),
];

/// The colours the swatches of the colouring group's choices show, by
/// choice and option (`CHOICES`). The hair's style has none. They are the
/// colours themselves, so they are not recoloured for KOTOR 1.
const SWATCHES: [&[[f32; 3]]; 6] = [
    &[],
    &[],
    &[
        [0.40, 0.24, 0.12],
        [0.55, 0.45, 0.22],
        [0.30, 0.50, 0.28],
        [0.30, 0.48, 0.72],
        [0.55, 0.58, 0.62],
        [0.78, 0.55, 0.18],
    ],
    &[],
    &HAIR_SWATCHES,
    &[],
];

/// The swatches of the hair colours (`head_live::hair_colour`).
const HAIR_SWATCHES: [[f32; 3]; 7] = {
    let mut swatches = [[0.0; 3]; 7];
    let mut k = 0;
    while k < 7 {
        swatches[k] = head_live::hair_colour::HAIR_COLOURS[k].swatch;
        k += 1;
    }
    swatches
};

/// The place of the hair colour among the colouring group's choices.
const HAIR_COLOUR: usize = 4;

/// The longest search.
const SEARCH_LONGEST: usize = 24;

/// What one line of the rows shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Line {
    /// Slider `slider` of group `group`.
    Slider { group: usize, slider: usize },
    /// Choice `choice` of the colouring group.
    Choice(usize),
    /// Slider `slider` of the colouring group.
    Skin(usize),
    /// The eyebrows' style (`head_paint::brows::STYLES`).
    BrowStyle,
    /// Where the eyebrows' colour comes from.
    BrowColour,
    /// The eyebrows' control at this place in `head_paint::brows::Panel::values`.
    Brow(usize),
    /// A heading over the eyebrows' sliders.
    Heading(&'static str),
    /// The button that shows or hides the eyebrows' advanced sliders.
    Advanced,
    /// The portrait's expression (`head_live::portrait::EXPRESSIONS`).
    Expression,
    /// The portrait's pose (`head_live::portrait::POSES`).
    Pose,
    /// The portrait's head turn.
    Turn,
    /// One colour of the portrait's background: its end when true, else its start.
    BackgroundColour(bool),
    /// The direction of the portrait's background.
    BackgroundDirection,
    /// The button that takes the portrait's picture.
    Take,
}

/// Which side of a paired group's sliders a slider moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Both,
    Left,
    Right,
}

pub struct DesignerModern {
    female: bool,
    /// The KOTOR head the design starts from, among the sex's portraits.
    head: usize,
    /// The first KOTOR head the presets show.
    first_preset: usize,
    /// The panel's tabs (`sliders::panel`).
    tabs: Vec<Tab>,
    /// Our head's kit's words and numbers at the values of the starting head
    /// the design starts from, when there is a kit.
    kit: Option<head_live::Meta>,
    /// The shipped kit's own words and numbers, and the starting heads
    /// fitted to KOTOR's heads (`head_live::starting`).
    own: Option<head_live::Meta>,
    starts: Option<head_live::starting::Table>,
    /// The group the rows show: one of `tabs`, or `tabs.len()` for the
    /// colouring group. A search shows every group's.
    group: usize,
    search: EditBox,
    /// The first line the rows show.
    first: usize,
    side: Side,
    /// The part of the brow and forehead group the rows show (`PARTS`).
    part: usize,
    /// Whether the eyebrows' advanced sliders show.
    advanced: bool,
    /// The style last picked, which the style row steps from when the
    /// sliders have moved away from every style.
    brow_style: usize,
    values: Values,
    /// The values Reset and Random start from: the KOTOR head's.
    start: Values,
    undo: Vec<Values>,
    redo: Vec<Values>,
    /// The slider the last change moved, so that a drag is one change.
    moving: Option<(Line, Side)>,
    zoom: usize,
    /// The expression the head shows (`FACES`).
    face: usize,
    turn: f32,
    /// Where a drag on the head began: the pointer's x and the turn then.
    drag: Option<(f32, f32)>,
    /// The head's view and the rows' area as drawn (layout pixels).
    head_rect: [f32; 4],
    rows_rect: [f32; 4],
    focus: Option<String>,
    draws: u64,
    /// Whether the campaign is KOTOR 2's, whose bodies have more poses, and whether the session named it (`follow_start`).
    kotor2: bool,
    campaign_known: bool,
    /// How many pictures the player has taken. The last picture taken has this number.
    shots: u32,
    /// When the last picture was taken, for the view's flash.
    flash: Option<std::time::Instant>,
    /// The portrait's choice the view shows, and the choice a drag moved to last and how long it has rested there, in seconds
    /// (`DRAG_REST`).
    shown: Choice,
    dragged: Option<(Choice, f32)>,
    /// The background of the KOTOR portrait the design starts from, which the portrait keeps until the player chooses another
    /// (`cursor_to` follows the chosen head).
    kotor_background: Background,
    /// The head whose KOTOR head's lips the design last took (`start_lips`).
    lips_of: Option<usize>,
}

impl DesignerModern {
    /// `""` or `male` for a man, `female` for a woman.
    pub fn new(then: &str) -> DesignerModern {
        DesignerModern::starting(then == "female", 0)
    }

    /// A design of a woman's head or a man's, from KOTOR head `head` of the
    /// sex's portraits.
    pub fn starting(female: bool, head: usize) -> DesignerModern {
        let folder = crate::catalogue::designer_head();
        let (tabs, kit) = sliders::panel(&folder);
        let mut values = Values::of(&tabs, kit.as_ref().map(head_live::Meta::values).as_deref());
        values.hair = sliders::hair(&folder);
        if let Some(kit) = &kit {
            values.set_look(&head_live::skin_look::SkinLook::of_meta(kit));
        }
        DesignerModern {
            values: values.clone(),
            start: values,
            tabs,
            own: kit.clone(),
            starts: head_live::starting::Table::read(&folder).ok(),
            kit,
            part: EYEBROWS,
            advanced: false,
            brow_style: 2,
            female,
            head,
            first_preset: head.saturating_sub(PRESETS.count / 2),
            group: 0,
            search: EditBox::new(SEARCH_LONGEST),
            first: 0,
            side: Side::Both,
            undo: Vec::new(),
            redo: Vec::new(),
            moving: None,
            zoom: 0,
            face: 0,
            turn: 0.0,
            drag: None,
            head_rect: [0.0; 4],
            rows_rect: [0.0; 4],
            focus: None,
            draws: 0,
            kotor2: true,
            campaign_known: false,
            shots: 0,
            flash: None,
            shown: Choice::default(),
            dragged: None,
            kotor_background: head_live::portrait::DEFAULT_BACKGROUND,
            lips_of: None,
        }
    }

    /// The KOTOR head the design starts from, among the sex's portraits.
    pub fn head(&self) -> usize {
        self.head
    }

    /// The head made, as a head record: the kit's sliders, the paint and
    /// the colouring group by id, the hair groups, and the KOTOR portrait the
    /// design started from. None without a kit, whose sliders move no head.
    pub fn record(&self, vm: &ViewModel) -> Option<head_live::record::Record> {
        let kit = self.kit.as_ref()?;
        let values = self.values.kit(&self.tabs, &kit.values());
        let start = self.portraits(vm).get(self.head).cloned()?;
        let mut record = head_live::record::Record::of_kit(
            kit,
            &values,
            &self.values.look(),
            self.female,
            &start,
            serde_json::from_str(&self.values.hair.to_json()).unwrap_or_default(),
        );
        if let Some((taken, _)) = self.values.taken {
            taken.write(&mut record);
        }
        Some(record)
    }

    fn portraits(&self, vm: &ViewModel) -> Vec<String> {
        crate::screens::chargen::portraits_of(vm, self.female)
    }

    fn searching(&self) -> bool {
        !self.search.text.is_empty()
    }

    fn query(&self) -> String {
        self.search.as_str().trim().to_lowercase()
    }

    fn group_name(&self, group: usize) -> &str {
        match self.tabs.get(group) {
            Some(tab) => tab.name.as_str(),
            None if group == self.tabs.len() => COLOURING,
            None => PORTRAIT,
        }
    }

    /// The portrait group's place, after the colouring group's.
    fn portrait_group(&self) -> usize {
        self.tabs.len() + 1
    }

    fn on_portrait(&self) -> bool {
        !self.searching() && self.group == self.portrait_group()
    }

    /// The poses the campaign's bodies have, by their places in `POSES`.
    fn poses(&self) -> Vec<usize> {
        (0..POSES.len()).filter(|&at| POSES[at].in_game(self.kotor2)).collect()
    }

    fn step_expression(&mut self, by: isize) {
        self.remember();
        let count = EXPRESSIONS.len() as isize;
        let portrait = &mut self.values.portrait;
        portrait.expression = (portrait.expression as isize + by).rem_euclid(count) as usize;
    }

    fn step_pose(&mut self, by: isize) {
        let poses = self.poses();
        let at = poses.iter().position(|&pose| pose == self.values.portrait.pose).unwrap_or(0);
        self.remember();
        self.values.portrait.pose = poses[(at as isize + by).rem_euclid(poses.len() as isize) as usize];
    }

    fn turn_portrait(&mut self, by: i8) {
        self.remember();
        let turn = &mut self.values.portrait.turn;
        *turn = turn.saturating_add(by).clamp(-PORTRAIT_TURN, PORTRAIT_TURN);
    }

    /// Takes the portrait's picture: the head record keeps the choice shown,
    /// and the view flashes.
    fn take(&mut self) {
        self.remember();
        self.shots += 1;
        self.values.taken = Some((self.values.portrait, self.shots));
        self.flash = Some(std::time::Instant::now());
    }

    /// The campaign's game and the KOTOR portrait's background follow the session and the KOTOR head the design starts from. Character creation, which holds the designer,
    /// calls this as it opens it, and each press, key and pointer calls it too.
    pub(crate) fn follow_start(&mut self, vm: &ViewModel) {
        if let Some(campaign) = vm.session.campaign {
            self.kotor2 = campaign == vfs::Game::Kotor2;
            self.campaign_known = true;
        }
        if let Some(start) = self.portraits(vm).get(self.head) {
            self.kotor_background = Background::of_kotor(start);
        }
        if self.lips_of != Some(self.head)
            && let Some(start) = self.portraits(vm).get(self.head)
        {
            self.lips_of = Some(self.head);
            self.start_head(start);
            self.start_lips(start);
        }
    }

    /// Starts the design again from the starting head of the portrait `start` (`head_live::starting`): the kit takes that head's
    /// slider values and paint, and the rows, the skin's look and the hair groups with the brow start from them. A portrait with no
    /// fitted head starts from the shipped kit's own head.
    fn start_head(&mut self, start: &str) {
        let Some(own) = &self.own else { return };
        let fitted = self.starts.as_ref().and_then(|starts| starts.of_portrait(start));
        let meta = fitted.map_or_else(|| own.clone(), |fitted| own.starting(fitted));
        let mut values = Values::of(&self.tabs, Some(&meta.values()));
        values.hair = match fitted.filter(|fitted| !fitted.hair.is_null()) {
            Some(fitted) => sliders::hair_of(Some(&fitted.hair.to_string())),
            None => sliders::hair(&crate::catalogue::designer_head()),
        };
        values.set_look(&head_live::skin_look::SkinLook::of_meta(&meta));
        self.start = values.clone();
        self.values = values;
        self.kit = Some(meta);
    }

    /// Gives the head the lips of the KOTOR head of the portrait `start` (`head_live::lips::PRESETS`), or the kit's own lips when it
    /// has none.
    fn start_lips(&mut self, start: &str) {
        let Some(kit) = &self.kit else { return };
        let Some(first) = kit.lips else { return };
        let own = kit.values();
        let preset = head_live::lips::preset(&crate::catalogue::designer_head(), &head_live::lips::head_of_portrait(start));
        for k in 0..head_live::lips::SLIDERS.len() {
            let value = preset.as_ref().map_or(own[first + k], |lips| lips[k]);
            self.start.set_kit(&self.tabs, first + k, value);
            self.values.set_kit(&self.tabs, first + k, value);
        }
    }

    /// The portrait's background as the view shows it.
    fn background(&self) -> Background {
        self.values.portrait.background.unwrap_or(self.kotor_background)
    }

    /// The colours a background colour row offers: the KOTOR portrait's own first, then the `BACKGROUND_COLOURS` other than it.
    fn background_colours(&self, end: bool) -> impl Iterator<Item = ([u8; 3], &'static str)> + use<> {
        let own = if end { self.kotor_background.end } else { self.kotor_background.start };
        let others = (BACKGROUND_COLOURS.iter()).filter(move |(_, colour)| *colour != own);
        std::iter::once((own, "KOTOR's")).chain(others.map(|(name, colour)| (*colour, *name)))
    }

    /// The place of the background's start or end colour among `background_colours`, if it is one of them.
    fn background_colour_at(&self, end: bool) -> Option<usize> {
        let background = self.background();
        let now = if end { background.end } else { background.start };
        self.background_colours(end).position(|(colour, _)| colour == now)
    }

    fn step_background_colour(&mut self, end: bool, by: isize) {
        let count = self.background_colours(end).count() as isize;
        let to = (self.background_colour_at(end).unwrap_or(0) as isize + by).rem_euclid(count) as usize;
        let Some((colour, _)) = self.background_colours(end).nth(to) else {
            return;
        };
        self.remember();
        let mut background = self.background();
        *(if end { &mut background.end } else { &mut background.start }) = colour;
        self.values.portrait.background = Some(background);
    }

    /// The name of the background's start or end colour, or "Custom" for one the rows do not offer.
    fn background_colour_words(&self, end: bool) -> &'static str {
        self.background_colour_at(end)
            .and_then(|at| self.background_colours(end).nth(at))
            .map_or("Custom", |(_, name)| name)
    }

    fn turn_words(turn: i8) -> String {
        match turn {
            0 => "straight ahead".into(),
            left if left > 0 => format!("turned {left}° to the left"),
            right => format!("turned {}° to the right", -right),
        }
    }

    /// Every line of the chosen group, or every line the search finds.
    fn lines(&self) -> Vec<Line> {
        let colouring = (0..CHOICES.len())
            .map(Line::Choice)
            .chain((0..SKIN_SLIDERS.len()).map(Line::Skin));
        let portrait = [
            Line::Expression,
            Line::Pose,
            Line::Turn,
            Line::BackgroundColour(false),
            Line::BackgroundColour(true),
            Line::BackgroundDirection,
            Line::Take,
        ];
        if !self.searching() {
            if self.on_brow_tab() {
                return self.brow_part_lines();
            }
            if self.on_portrait() {
                return portrait.into();
            }
            return match self.tabs.get(self.group) {
                Some(tab) => (0..tab.rows.len())
                    .map(|slider| Line::Slider {
                        group: self.group,
                        slider,
                    })
                    .collect(),
                None => colouring.collect(),
            };
        }
        let query = self.query();
        let found = |words: &str| words.to_lowercase().contains(&query);
        (self.tabs.iter())
            .enumerate()
            .flat_map(|(at, tab)| {
                (0..tab.rows.len()).map(move |slider| Line::Slider { group: at, slider })
            })
            .chain(colouring)
            .chain(self.brow_tab().map_or_else(Vec::new, |_| {
                [Line::BrowStyle, Line::BrowColour]
                    .into_iter()
                    .chain((0..head_paint::brows::PANEL_CONTROLS).map(Line::Brow))
                    .collect()
            }))
            .chain(portrait)
            .filter(|line| found(&self.label_of(*line)))
            .collect()
    }

    /// The kit's brow and forehead tab, among `tabs`.
    fn brow_tab(&self) -> Option<usize> {
        self.tabs.iter().position(|tab| tab.key == BROW_TAB)
    }

    fn on_brow_tab(&self) -> bool {
        !self.searching() && self.brow_tab() == Some(self.group)
    }

    /// The lines of the brow and forehead group's part shown: the
    /// forehead's sliders, the brow ridge's, or the eyebrows' section.
    fn brow_part_lines(&self) -> Vec<Line> {
        let group = self.group;
        let ridge = |slider: &usize| {
            let id = &self.tabs[group].rows[*slider].id;
            sliders::RIDGE.iter().any(|(ridge, ..)| ridge == id)
        };
        let slider = |slider| Line::Slider { group, slider };
        let rows = 0..self.tabs[group].rows.len();
        match self.part {
            0 => rows.filter(|at| !ridge(at)).map(slider).collect(),
            1 => rows.filter(ridge).map(slider).collect(),
            _ => {
                let mut lines = vec![Line::BrowStyle, Line::BrowColour, Line::Brow(BROW_GREY)];
                lines.push(Line::Heading("Shape"));
                lines.extend(BROW_SHAPE.map(Line::Brow));
                lines.push(Line::Heading("Hair"));
                lines.extend(BROW_HAIR.map(Line::Brow));
                lines.push(Line::Advanced);
                if self.advanced {
                    lines.extend(BROW_ADVANCED.map(Line::Brow));
                }
                lines
            }
        }
    }

    /// The brow, which `sliders::hair` always gives the design.
    fn brow(&self) -> Option<&head_paint::hair_groups::HairGroup> {
        self.values.hair.groups.iter().find(|g| g.kind == head_paint::hair_groups::GroupKind::Brow)
    }

    fn brow_mut(&mut self) -> Option<&mut head_paint::hair_groups::HairGroup> {
        (self.values.hair.groups.iter_mut()).find(|g| g.kind == head_paint::hair_groups::GroupKind::Brow)
    }

    /// The style the brow has: the one whose look its sliders keep, or
    /// none once they have moved away from every style.
    fn brow_style_now(&self) -> Option<usize> {
        let brow = self.brow()?;
        if brow.hidden {
            return head_paint::brows::STYLES.iter().position(|style| style.panel.is_none());
        }
        let own = brow.brow_panel();
        let near = |a: &head_paint::brows::Panel, b: &head_paint::brows::Panel| {
            a.values().iter().zip(b.values()).all(|(a, b)| (a - b).abs() < 0.01)
        };
        (head_paint::brows::STYLES.iter())
            .position(|style| style.panel.as_ref().is_some_and(|panel| near(&own.styled(panel), &own)))
    }

    fn step_brow_style(&mut self, by: isize) {
        let count = head_paint::brows::STYLES.len() as isize;
        let from = self.brow_style_now().unwrap_or(self.brow_style);
        let to = (from as isize + by).rem_euclid(count) as usize;
        self.remember();
        self.brow_style = to;
        if let Some(brow) = self.brow_mut() {
            brow.set_brow_style(&head_paint::brows::STYLES[to]);
        }
    }

    fn step_brow_colour(&mut self, by: isize) {
        let Some(was) = self.brow().map(head_paint::hair_groups::HairGroup::brow_colour_choice) else {
            return;
        };
        self.remember();
        let to = (was as isize + by).rem_euclid(BROW_COLOUR_CHOICES as isize) as usize;
        if let Some(brow) = self.brow_mut() {
            brow.set_brow_colour_choice(to);
        }
    }

    /// The eyebrows' control at `at` in `head_paint::brows::Panel::values`.
    fn brow_slider(at: usize) -> &'static head_paint::hair_groups::GroupSlider {
        (head_paint::hair_groups::GROUP_SLIDERS.iter())
            .filter(|s| s.brow_only)
            .nth(at)
            .expect("a brow control")
    }

    /// The colour the brow colour row's swatch shows: the brow's own
    /// colour, the brow that matches the hair, or the swatch's brow.
    fn brow_swatch(&self) -> Option<[f32; 3]> {
        use head_live::hair_colour::{HAIR_COLOURS, lch_to_srgb};
        let brow = self.brow()?;
        let lch = match brow.brow_colour_choice() {
            0 => {
                let b = brow.brows();
                [b.lightness, b.hue, b.chroma]
            }
            1 => HAIR_COLOURS.get(self.values.choices[HAIR_COLOUR])?.brow,
            k => HAIR_COLOURS.get(k - 2)?.brow,
        };
        Some(lch_to_srgb(lch))
    }

    /// Whether row `row` shows a line the focus can rest on.
    fn focusable(&self, row: usize) -> bool {
        self.line(row).is_some_and(|line| !matches!(line, Line::Heading(_)))
    }

    /// Scrolls so that the next line the focus can rest on, past the
    /// focused row's, shows in that row, when no row under it can take
    /// the focus (`by` 1), or the one before it when no row over it can
    /// (`by` -1).
    fn scroll_to_next(&mut self, row: usize, by: isize) -> bool {
        let lines = self.lines();
        let mut at = (self.first + row) as isize + by;
        while at >= 0 && (at as usize) < lines.len() {
            if !matches!(lines[at as usize], Line::Heading(_)) {
                return self.scroll(at - (self.first + row) as isize);
            }
            at += by;
        }
        false
    }

    /// The line row `row` shows, if it shows one.
    fn line(&self, row: usize) -> Option<Line> {
        self.lines().get(self.first + row).copied()
    }

    fn row_of(tag: &str) -> Option<usize> {
        copy_of(tag, &[LABELS, SLIDES, VALUES, CHOOSES, SWATCH_ROWS]).map(|(row, _)| row)
    }

    fn paired(&self, line: Line) -> bool {
        matches!(line, Line::Slider { group, slider } if self.tabs[group].rows[slider].paired)
    }

    /// Whether the side buttons apply: a line shown has two sides.
    fn sided(&self) -> bool {
        self.lines().into_iter().any(|line| self.paired(line))
    }

    /// A slider line's range, from its lowest value to its highest.
    fn range_of(&self, line: Line) -> Option<(f32, f32)> {
        match line {
            Line::Slider { group, slider } => {
                let row = self.tabs.get(group)?.rows.get(slider)?;
                Some((row.low, row.high))
            }
            Line::Skin(at) => SKIN_SLIDERS.get(at).map(|s| (s.low, s.high)),
            Line::Brow(_) => Some((0.0, 100.0)),
            Line::Turn => Some((f32::from(-PORTRAIT_TURN), f32::from(PORTRAIT_TURN))),
            Line::BackgroundDirection => Some((-180.0, 180.0)),
            _ => None,
        }
    }

    /// The value of a slider line on the side the side buttons choose (the
    /// left one for both sides), in its own range.
    fn value(&self, line: Line) -> Option<f32> {
        match line {
            Line::Slider { group, slider } => {
                let pair = self.values.sliders[group][slider];
                Some(if self.side == Side::Right && self.paired(line) {
                    pair[1]
                } else {
                    pair[0]
                })
            }
            Line::Skin(at) => Some(self.values.skin[at]),
            Line::Brow(at) => Some(self.brow()?.brow_panel().values()[at] as f32),
            Line::Turn => Some(f32::from(self.values.portrait.turn)),
            Line::BackgroundDirection => Some(f32::from((self.background().direction + 180).rem_euclid(360) - 180)),
            _ => None,
        }
    }

    fn share(&self, line: Line) -> Option<f32> {
        let (low, high) = self.range_of(line)?;
        let value = self.value(line)?;
        Some((value - low) / (high - low).max(f32::EPSILON))
    }

    fn remember(&mut self) {
        self.undo.push(self.values.clone());
        self.redo.clear();
        self.moving = None;
    }

    fn set(&mut self, line: Line, share: f32) {
        let Some((low, high)) = self.range_of(line) else {
            return;
        };
        let value = low + share.clamp(0.0, 1.0) * (high - low);
        let paired = self.paired(line);
        if self.moving != Some((line, self.side)) {
            self.remember();
            self.moving = Some((line, self.side));
        }
        match line {
            Line::Slider { group, slider } => {
                let pair = &mut self.values.sliders[group][slider];
                match self.side {
                    _ if !paired => *pair = [value; 2],
                    Side::Both => *pair = [value; 2],
                    Side::Left => pair[0] = value,
                    Side::Right => pair[1] = value,
                }
            }
            Line::Skin(at) => self.values.skin[at] = value,
            // Each turn shown is a view of its own, so the turn moves in steps.
            Line::Turn => self.values.portrait.turn = (value / f32::from(PORTRAIT_STEP)).round() as i8 * PORTRAIT_STEP,
            Line::BackgroundDirection => {
                let mut background = self.background();
                background.direction = (value / f32::from(DIRECTION_STEP)).round() as i16 * DIRECTION_STEP;
                self.values.portrait.background = Some(background);
            }
            Line::Brow(at) => {
                if let Some(brow) = self.brow_mut() {
                    let mut values = brow.brow_panel().values();
                    values[at] = f64::from(value);
                    brow.set_brow_panel(&head_paint::brows::Panel::from_values(&values));
                }
            }
            _ => {}
        }
    }

    fn undo(&mut self) {
        if let Some(values) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.values, values));
            self.moving = None;
        }
    }

    fn redo(&mut self) {
        if let Some(values) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.values, values));
            self.moving = None;
        }
    }

    fn step_choice(&mut self, choice: usize, by: isize) {
        let count = CHOICES[choice].options.len() as isize;
        let was = self.values.choices[choice];
        self.remember();
        self.values.choices[choice] = (was as isize + by).rem_euclid(count) as usize;
    }

    /// The group shown, or every slider the search shows, back to the
    /// KOTOR head's.
    fn reset(&mut self) {
        self.remember();
        for line in self.lines() {
            match line {
                Line::Slider { group, slider } => {
                    self.values.sliders[group][slider] = self.start.sliders[group][slider];
                }
                Line::Skin(at) => self.values.skin[at] = self.start.skin[at],
                Line::Choice(at) => self.values.choices[at] = self.start.choices[at],
                Line::BrowStyle => self.values.hair = self.start.hair.clone(),
                Line::BrowColour | Line::Brow(_) => {
                    let start = self.start.hair.groups.iter().find(|g| g.kind == head_paint::hair_groups::GroupKind::Brow).cloned();
                    if let (Some(start), Some(brow)) = (start, self.brow_mut()) {
                        match line {
                            Line::Brow(at) => {
                                let mut values = brow.brow_panel().values();
                                values[at] = start.brow_panel().values()[at];
                                brow.set_brow_panel(&head_paint::brows::Panel::from_values(&values));
                            }
                            _ => brow.set_brow_colour_choice(start.brow_colour_choice()),
                        }
                    }
                }
                Line::Expression => self.values.portrait.expression = self.start.portrait.expression,
                Line::Pose => self.values.portrait.pose = self.start.portrait.pose,
                Line::Turn => self.values.portrait.turn = self.start.portrait.turn,
                Line::BackgroundColour(_) | Line::BackgroundDirection => {
                    self.values.portrait.background = self.start.portrait.background;
                }
                Line::Heading(_) | Line::Advanced | Line::Take => {}
            }
        }
    }

    /// A new face near the KOTOR head: every slider moved by up to
    /// `RANDOM_REACH` of its range, both sides alike.
    fn randomise(&mut self) {
        self.remember();
        let mut state = 0x5eed_u64 ^ self.draws.wrapping_mul(0x9e37_79b9);
        self.draws += 1;
        for (at, tab) in self.tabs.iter().enumerate() {
            for (row, (pair, start)) in tab.rows.iter().zip(
                self.values.sliders[at]
                    .iter_mut()
                    .zip(&self.start.sliders[at]),
            ) {
                let draw = (splitmix(&mut state) >> 11) as f32 / (1u64 << 53) as f32;
                let by = (draw * 2.0 - 1.0) * RANDOM_REACH * (row.high - row.low);
                *pair = [(start[0] + by).clamp(row.low, row.high); 2];
            }
        }
    }

    fn choose_group(&mut self, group: usize) {
        let group = group.min(self.portrait_group());
        self.search.clear();
        if group != self.group {
            self.group = group;
            self.first = 0;
        }
    }

    fn choose_head(&mut self, head: usize, count: usize) {
        self.head = head % count.max(1);
        let shown = PRESETS.count.min(count);
        if self.head < self.first_preset {
            self.first_preset = self.head;
        } else if self.head >= self.first_preset + shown {
            self.first_preset = self.head + 1 - shown;
        }
        self.values = self.start.clone();
        self.undo.clear();
        self.redo.clear();
        self.moving = None;
    }

    /// Scrolls the rows by `by` lines, as far as there are lines.
    fn scroll(&mut self, by: isize) -> bool {
        let most = self.lines().len().saturating_sub(ROWS);
        let to = (self.first as isize + by).clamp(0, most as isize) as usize;
        let moved = to != self.first;
        self.first = to;
        moved
    }

    fn step_zoom(&mut self, by: isize) {
        self.zoom = (self.zoom as isize + by).clamp(0, ZOOMS.len() as isize - 1) as usize;
    }

    fn turn_by(&mut self, by: f32) {
        self.turn = (self.turn + by + 180.0).rem_euclid(360.0) - 180.0;
    }

    fn label_of(&self, line: Line) -> String {
        match line {
            Line::Slider { group, slider } => {
                let label = &self.tabs[group].rows[slider].label;
                if self.searching() {
                    format!("{} {}", self.tabs[group].name, label.to_lowercase())
                } else {
                    label.clone()
                }
            }
            Line::Choice(at) => CHOICES[at].label.into(),
            Line::Skin(at) => SKIN_SLIDERS[at].label.into(),
            Line::BrowStyle if self.searching() => "Eyebrows style".into(),
            Line::BrowStyle => "Style".into(),
            Line::BrowColour if self.searching() => "Eyebrows colour".into(),
            Line::BrowColour => "Colour".into(),
            Line::Brow(at) if self.searching() => {
                format!("Eyebrows {}", DesignerModern::brow_slider(at).label.to_lowercase())
            }
            Line::Brow(at) => DesignerModern::brow_slider(at).label.into(),
            Line::Heading(words) => words.into(),
            Line::Advanced => "Advanced".into(),
            Line::Expression if self.searching() => "Portrait expression".into(),
            Line::Expression => "Expression".into(),
            Line::Pose if self.searching() => "Portrait pose".into(),
            Line::Pose => "Pose".into(),
            Line::Turn if self.searching() => "Portrait head turn".into(),
            Line::Turn => "Head turn".into(),
            Line::BackgroundColour(false) if self.searching() => "Portrait background start colour".into(),
            Line::BackgroundColour(false) => "Background start".into(),
            Line::BackgroundColour(true) if self.searching() => "Portrait background end colour".into(),
            Line::BackgroundColour(true) => "Background end".into(),
            Line::BackgroundDirection if self.searching() => "Portrait background direction".into(),
            Line::BackgroundDirection => "Background direction".into(),
            Line::Take if self.searching() => "Portrait picture".into(),
            Line::Take => "Picture".into(),
        }
    }

    /// A slider line's value as its row shows it.
    fn value_words(&self, line: Line) -> String {
        match line {
            Line::Skin(at) => self.skin_words(at),
            Line::Brow(BROW_GREY) => format!("{:.0}%", self.value(line).unwrap_or(0.0)),
            Line::Brow(_) => format!("{:.0}", self.value(line).unwrap_or(0.0)),
            Line::Turn => format!("{:+}°", self.values.portrait.turn).replace("+0°", "0°"),
            Line::BackgroundDirection => format!("{:.0}°", self.value(line).unwrap_or(0.0)),
            _ => format!("{:+.2}", self.value(line).unwrap_or(0.0)),
        }
    }

    /// A skin slider's value in words: the skin colour in degrees round the
    /// wheel, the undertone as a share with its sign, the others as a share.
    fn skin_words(&self, at: usize) -> String {
        let value = self.values.skin[at];
        match at {
            sliders::SKIN_HUE => format!("{value:.0}°"),
            sliders::UNDERTONE => format!("{:+.0}%", value * 100.0).replace("+0%", "0%"),
            _ => format!("{:.0}%", value * 100.0),
        }
    }

    /// A slider line's unit after its numbers, such as " mm", or nothing.
    fn unit_of(&self, line: Line) -> String {
        match line {
            Line::Slider { group, slider } => match self.tabs[group].rows[slider].unit.as_str() {
                "" => String::new(),
                unit => format!(" {unit}"),
            },
            _ => String::new(),
        }
    }

    fn side_words(&self, line: Line) -> String {
        match (self.paired(line), self.side) {
            (false, _) => String::new(),
            (true, Side::Both) => " Both sides move together.".into(),
            (true, Side::Left) => " Only the left side moves.".into(),
            (true, Side::Right) => " Only the right side moves.".into(),
        }
    }

    /// What the description says of the focused control.
    fn description(&self, vm: &ViewModel) -> String {
        let focus = self.focus.as_deref().unwrap_or("");
        if let Some(line) = DesignerModern::row_of(focus).and_then(|row| self.line(row)) {
            return match line {
                Line::Choice(at) => {
                    let choice = &CHOICES[at];
                    format!(
                        "{}: {}. {} Left and right step through the {} choices.",
                        choice.label,
                        choice.options[self.values.choices[at]],
                        choice.about,
                        choice.options.len()
                    )
                }
                Line::Skin(at) => format!(
                    "{}: {}. {}",
                    SKIN_SLIDERS[at].label,
                    self.skin_words(at),
                    SKIN_ABOUT[at]
                ),
                Line::BrowStyle => format!(
                    "Style: {}. A style sets the brow's shape and its hair. It keeps the brow's \
                     height, slant, length and colour. Left and right step through the {} styles.",
                    self.brow_style_now().map_or("Custom", |at| head_paint::brows::STYLES[at].name),
                    head_paint::brows::STYLES.len()
                ),
                Line::BrowColour => format!(
                    "Colour: {}. Matching the hair gives the brow the hair colour a shade darker, \
                     with at least the hair's grey hairs. Its own colour is the one the KOTOR head's \
                     brow has. Left and right step through the {BROW_COLOUR_CHOICES} choices.",
                    brow_colour_words(self.brow().map_or(1, |b| b.brow_colour_choice()))
                ),
                Line::Brow(at) => {
                    let slider = DesignerModern::brow_slider(at);
                    format!(
                        "{}: {}. {} at 0, {} at 100. {}",
                        slider.label,
                        self.value_words(line),
                        slider.words[0],
                        slider.words[1].to_lowercase(),
                        slider.help
                    )
                }
                Line::Heading(_) => String::new(),
                Line::Expression => format!(
                    "Expression: {}. The face the portrait shows. Still keeps the face as the pose \
                     holds it. Left and right step through the {} expressions.",
                    EXPRESSIONS[self.values.portrait.expression].name(),
                    EXPRESSIONS.len()
                ),
                Line::Pose => format!(
                    "Pose: {}. How the body stands in the portrait. Left and right step through \
                     the {} poses.",
                    POSES[self.values.portrait.pose].name,
                    self.poses().len()
                ),
                Line::Turn => format!(
                    "Head turn: the head is {}. The head turns up to {PORTRAIT_TURN}° to the left \
                     or to the right of the body. The arrows under the head and the triggers turn it \
                     too.",
                    DesignerModern::turn_words(self.values.portrait.turn)
                ),
                Line::BackgroundColour(end) => format!(
                    "{}: {}. The portrait's background is a gradient from its start colour to its end \
                     colour. KOTOR's is the colour of the KOTOR portrait the design starts from. Left \
                     and right step through {} colours.",
                    if end { "Background end" } else { "Background start" },
                    self.background_colour_words(end),
                    self.background_colours(end).count()
                ),
                Line::BackgroundDirection => format!(
                    "Background direction: {}. The way the background's gradient runs across the portrait. At 0° \
                     it runs from the left edge to the right edge, and at 90° from the top edge to the \
                     bottom edge. The slider moves it in steps of {DIRECTION_STEP}°.",
                    self.value_words(Line::BackgroundDirection)
                ),
                Line::Take => "Takes the portrait's picture with the expression, the pose, the head \
                               turn and the background shown. The main character's portrait is made from it when the \
                               design is accepted. Undo takes the picture back."
                    .into(),
                Line::Advanced if self.advanced => format!(
                    "Hides the {} advanced sliders.",
                    BROW_ADVANCED.len()
                ),
                Line::Advanced => format!(
                    "Shows {} more sliders, for close-ups: where the brow is thickest, the hairs' \
                     length, thickness and angle, the plucking, the shadow and the tone.",
                    BROW_ADVANCED.len()
                ),
                Line::Slider { group, slider } => {
                    let row = &self.tabs[group].rows[slider];
                    let about = if row.about.is_empty() {
                        "At 0 the head keeps the KOTOR head's shape."
                    } else {
                        row.about.as_str()
                    };
                    let unit = self.unit_of(line);
                    format!(
                        "{} {}: {:+.2}{unit}, from {:+.2}{unit} to {:+.2}{unit}. {about}{}",
                        self.tabs[group].name,
                        row.label.to_lowercase(),
                        self.value(line).unwrap_or(0.0),
                        row.low,
                        row.high,
                        self.side_words(line)
                    )
                }
            };
        }
        if let Some(group) = TABS.copy(focus) {
            return match self.tabs.get(group) {
                Some(tab) if tab.about.is_empty() => {
                    format!("{}. The group has {} sliders.", tab.name, tab.rows.len())
                }
                Some(tab) => format!(
                    "{}. {} The group has {} sliders.",
                    tab.name,
                    tab.about,
                    tab.rows.len()
                ),
                None if group == self.tabs.len() => {
                    "The painted skin and its colour, the eyes' colour, and the hair.".into()
                }
                None => "The main character's portrait: its expression, its pose, the head's turn, \
                         and the button that takes its picture."
                    .into(),
            };
        }
        if let Some(at) = PRESETS.copy(focus) {
            return format!(
                "KOTOR head {} of {}. Choosing a head starts the design again from our version of it, \
                 with its shape and its painted skin. Every slider goes back to that head's value, \
                 and the lips take the shape of that KOTOR head's lips. A KOTOR head with no version of ours \
                 starts from the default head.",
                self.first_preset + at + 1,
                self.portraits(vm).len().max(1)
            );
        }
        match focus {
            "EDIT_SEARCH" => "Type a word to find the sliders whose names hold it, in every \
                              group. Back empties the search."
                .into(),
            "BTN_PART0" => "The forehead's sliders, which move the skin.".into(),
            "BTN_PART1" => "The brow ridge's sliders, which move the skin of the ridge under \
                            the brow. The brow's hair moves with it."
                .into(),
            "BTN_PART2" => "The eyebrows' hair: its style, its colour, its shape and its hair. \
                            Both brows change together."
                .into(),
            "BTN_SIDE0" => "Each slider moves the left and the right side together.".into(),
            "BTN_SIDE1" => "Each slider moves the left side only. The value shown is the \
                            left side's."
                .into(),
            "BTN_SIDE2" => "Each slider moves the right side only. The value shown is the \
                            right side's."
                .into(),
            "BTN_TURN_L" | "BTN_TURN_R" if self.on_portrait() => format!(
                "Turns the portrait's head to the left or to the right, up to {PORTRAIT_TURN}°, in \
                 steps of {PORTRAIT_STEP}°. The triggers turn it too."
            ),
            "BTN_TURN_L" | "BTN_TURN_R" => "Turns the head. Dragging the head with the mouse \
                                            turns it too, and so do the triggers."
                .into(),
            "BTN_ZOOM" => "Shows the face, the head and shoulders, or the whole body. The \
                           wheel over the head zooms too."
                .into(),
            "BTN_FACE" => "Plays one of KOTOR's expressions on the head, to see the face \
                           move: still, talking, laughing or sad."
                .into(),
            "BTN_PRE_L" | "BTN_PRE_R" => "Shows the other KOTOR heads.".into(),
            "BTN_UNDO" => "Takes back the last change.".into(),
            "BTN_REDO" => "Makes the last change that Undo took back again.".into(),
            "BTN_RESET" if self.searching() => {
                "Puts the sliders found back to the KOTOR head's shape.".into()
            }
            "BTN_RESET" if self.on_portrait() => "Puts the expression, the pose and the head's turn \
                                                  back to Still, Standing and straight ahead. The \
                                                  picture taken stays."
                .into(),
            "BTN_RESET" => "Puts this group's sliders back to the KOTOR head's shape.".into(),
            "BTN_RANDOM" => "Makes a new face near the KOTOR head's.".into(),
            "BTN_ACCEPT" => "Keeps this face and goes on to the next step.".into(),
            "BTN_BACK" => "Leaves the designer without keeping the changes.".into(),
            _ => String::new(),
        }
    }

    fn row_state(&self, tag: &str, row: usize) -> ControlState {
        let Some(line) = self.line(row) else {
            return hidden();
        };
        let is = |tags: &Numbered| tags.tag(row) == tag;
        // The focused row's name is lit, as a modern list lights its row.
        let lit =
            [SLIDES.tag(row), CHOOSES.tag(row)].contains(&self.focus.as_deref().unwrap_or(""));
        let heading = matches!(line, Line::Heading(_));
        if is(&LABELS) {
            return ControlState {
                tint: (lit || heading).then_some(crate::paint::Palette::TSL.hilight),
                ..text(self.label_of(line))
            };
        }
        let slider = matches!(
            line,
            Line::Slider { .. } | Line::Skin(_) | Line::Brow(_) | Line::Turn | Line::BackgroundDirection
        );
        if is(&SLIDES) {
            return match self.share(line) {
                Some(share) => ControlState {
                    value: Some(share),
                    ..ControlState::default()
                },
                None => hidden(),
            };
        }
        if is(&VALUES) {
            return if slider {
                ControlState {
                    tint: lit.then_some(crate::paint::Palette::TSL.hilight),
                    ..text(self.value_words(line))
                }
            } else {
                hidden()
            };
        }
        if is(&SWATCH_ROWS) {
            let shown = match line {
                Line::Choice(at) => SWATCHES[at].get(self.values.choices[at]).copied(),
                Line::BrowColour => self.brow_swatch(),
                Line::BackgroundColour(end) => {
                    let background = self.background();
                    let colour = if end { background.end } else { background.start };
                    Some(colour.map(|c| f32::from(c) / 255.0))
                }
                _ => None,
            };
            return match shown {
                Some(colour) => ControlState {
                    shown_colour: Some(colour),
                    ..ControlState::default()
                },
                None => hidden(),
            };
        }
        match line {
            Line::Choice(at) => text(format!(
                "< {} >",
                CHOICES[at].options[self.values.choices[at]]
            )),
            Line::BrowStyle => text(format!(
                "< {} >",
                self.brow_style_now().map_or("Custom", |at| head_paint::brows::STYLES[at].name)
            )),
            Line::BrowColour => text(format!(
                "< {} >",
                brow_colour_words(self.brow().map_or(1, |b| b.brow_colour_choice()))
            )),
            Line::Advanced if self.advanced => text("Hide"),
            Line::Advanced => text(format!("Show {} more", BROW_ADVANCED.len())),
            Line::Expression => text(format!("< {} >", EXPRESSIONS[self.values.portrait.expression].name())),
            Line::Pose => text(format!("< {} >", POSES[self.values.portrait.pose].name)),
            Line::BackgroundColour(end) => text(format!("< {} >", self.background_colour_words(end))),
            Line::Take => text("Take picture"),
            _ => hidden(),
        }
    }

    /// The head's 3D view: our head, on the body of the KOTOR head the
    /// design started from. The portrait group shows the portrait's choice.
    fn view(&self, vm: &ViewModel) -> Option<SceneView> {
        self.view_of(vm, self.on_portrait().then_some(self.shown))
    }

    /// The head's 3D view, holding `portrait` when there is one.
    fn view_of(&self, vm: &ViewModel, portrait: Option<Choice>) -> Option<SceneView> {
        Some(SceneView::Made {
            portrait: self.portraits(vm).get(self.head).cloned()?,
            class: 0,
            head: portrait.is_some() || ZOOMS[self.zoom].1,
            centred: true,
            ours: true,
            clip: FACES[self.face].1.filter(|_| portrait.is_none()).map(String::from),
            posed: portrait,
        })
    }

    /// The still picture of the portrait last taken (`SceneView::Still`).
    fn taken_view(&self, vm: &ViewModel) -> Option<SceneView> {
        let (portrait, shot) = self.values.taken?;
        Some(SceneView::Still {
            of: Box::new(self.view_of(vm, Some(portrait))?),
            shot,
        })
    }

    /// The view's turn and zoom. The portrait group shows the figure from
    /// the front, its head and shoulders.
    fn pose(&self) -> Pose {
        let (zoom, turn) = match self.on_portrait() {
            true => (PORTRAIT_ZOOM, 0.0),
            false => (self.zoom, self.turn),
        };
        let (_, _, span, lower) = ZOOMS[zoom];
        Pose { turn, span, lower }
    }

    fn head_view(&self, vm: &ViewModel) -> ControlState {
        ControlState {
            scene: self.view(vm),
            pose: Some(self.pose()),
            design: (self.kit.as_ref()).map(|kit| head_live::Design {
                head: kit.head.clone(),
                sliders: self.values.kit(&self.tabs, &kit.values()),
                hair_colour: self.values.choices[HAIR_COLOUR],
                hair: self.values.hair.to_json(),
                skin: Some(self.values.skin_look()),
            }),
            ..ControlState::default()
        }
    }
}

fn rect_of(control: &Control) -> [f32; 4] {
    let extent = &control.extent;
    [
        extent.left as f32,
        extent.top as f32,
        extent.width as f32,
        extent.height as f32,
    ]
}

fn inside(rect: [f32; 4], at: [f32; 2]) -> bool {
    at[0] >= rect[0] && at[0] < rect[0] + rect[2] && at[1] >= rect[1] && at[1] < rect[1] + rect[3]
}

impl Screen for DesignerModern {
    fn id(&self) -> ScreenId {
        ScreenId("designer_modern")
    }

    fn layout(&self) -> &str {
        "kjk:designer_modern"
    }

    fn state(&self, control: &Control, vm: &ViewModel) -> ControlState {
        let tag = control.tag.as_str();
        if let Some(row) = DesignerModern::row_of(tag) {
            return self.row_state(tag, row);
        }
        if let Some(at) = TABS.copy(tag) {
            let icon = match self.tabs.get(at) {
                Some(tab) => tab.icon.as_str(),
                None if at == self.tabs.len() => "colouring",
                None if at == self.portrait_group() => "portrait",
                None => return hidden(),
            };
            let chosen = !self.searching() && at == self.group;
            let lit = chosen || self.focus.as_deref() == Some(tag);
            return ControlState {
                selected: chosen,
                ..image(Some(crate::icons::face_texture(icon, lit)))
            };
        }
        if let Some(at) = PRESETS.copy(tag) {
            let head = self.first_preset + at;
            return match self.portraits(vm).get(head) {
                Some(portrait) => ControlState {
                    selected: head == self.head,
                    ..image(Some(portrait.clone()))
                },
                None => hidden(),
            };
        }
        if let Some(at) = PARTS.iter().position(|part| *part == tag) {
            return ControlState {
                hidden: !self.on_brow_tab(),
                selected: self.part == at,
                ..text(PART_WORDS[at])
            };
        }
        if let Some(at) = SIDES.iter().position(|side| *side == tag) {
            let side = [Side::Both, Side::Left, Side::Right][at];
            if self.on_brow_tab() || self.on_portrait() {
                return hidden();
            }
            return ControlState {
                selected: self.side == side && self.sided(),
                disabled: !self.sided(),
                ..text(SIDE_WORDS[at])
            };
        }
        let count = self.portraits(vm).len().max(1);
        match tag {
            "LBL_HEAD" => self.head_view(vm),
            "BTN_ZOOM" | "BTN_FACE" if self.on_portrait() => hidden(),
            "BTN_ZOOM" => text(format!("Zoom: {}", ZOOMS[self.zoom].0)),
            "BTN_FACE" => text(format!("Face: {}", FACES[self.face].0)),
            "LBL_SHOT" => match self.taken_view(vm).filter(|_| self.on_portrait()) {
                Some(still) => ControlState {
                    scene: Some(still),
                    ..ControlState::default()
                },
                None => hidden(),
            },
            "LBL_SHOT_WORDS" if !self.on_portrait() => hidden(),
            "LBL_SHOT_WORDS" => text(match self.values.taken {
                Some((taken, _)) => format!(
                    "The picture taken: {}, {}, the head {}.",
                    EXPRESSIONS[taken.expression].name(),
                    POSES[taken.pose].name.to_lowercase(),
                    DesignerModern::turn_words(taken.turn)
                ),
                None => "No picture is taken yet. Until one is, the portrait shows the face still, \
                         standing, with the head straight ahead."
                    .into(),
            }),
            "LBL_PRESETS" => text(format!(
                "Start from a KOTOR head ({} of {count})",
                self.head + 1
            )),
            "BTN_PRE_L" => enabled(self.first_preset > 0),
            "BTN_PRE_R" => enabled(self.first_preset + PRESETS.count < count),
            "LBL_GROUP" if self.searching() => text("Search"),
            "LBL_GROUP" => text(self.group_name(self.group)),
            "LBL_COUNT" if self.on_portrait() => hidden(),
            "LBL_COUNT" => {
                let count = self.lines().len();
                if count == 0 {
                    text("Nothing found")
                } else if count <= ROWS {
                    text(format!("{count} sliders"))
                } else {
                    text(format!(
                        "{} to {} of {count}",
                        self.first + 1,
                        (self.first + ROWS).min(count)
                    ))
                }
            }
            "LBL_SEARCH_HINT" => ControlState {
                hidden: self.searching(),
                ..text("Type to search")
            },
            "LBL_SEARCH_ICON" => image(Some(crate::icons::face_texture(
                "search",
                self.focus.as_deref() == Some("EDIT_SEARCH"),
            ))),
            "LBL_SCROLL" => shown(self.lines().len() > ROWS),
            "LBL_DESC" => text(self.description(vm)),
            "BTN_UNDO" => enabled(!self.undo.is_empty()),
            "BTN_REDO" => enabled(!self.redo.is_empty()),
            _ => ControlState::default(),
        }
    }

    fn press(&mut self, tag: &str, vm: &ViewModel, _: &mut Vec<Intent>) {
        self.follow_start(vm);
        if let Some(row) = DesignerModern::row_of(tag) {
            match self.line(row) {
                Some(Line::Choice(at)) => self.step_choice(at, 1),
                Some(Line::BrowStyle) => self.step_brow_style(1),
                Some(Line::BrowColour) => self.step_brow_colour(1),
                Some(Line::Expression) => self.step_expression(1),
                Some(Line::Pose) => self.step_pose(1),
                Some(Line::BackgroundColour(end)) => self.step_background_colour(end, 1),
                Some(Line::Take) => self.take(),
                Some(Line::Advanced) => {
                    self.advanced = !self.advanced;
                    self.scroll(0);
                }
                _ => {}
            }
            return;
        }
        if let Some(at) = PARTS.iter().position(|part| *part == tag) {
            self.part = at;
            self.first = 0;
            self.moving = None;
            return;
        }
        if let Some(group) = TABS.copy(tag) {
            self.choose_group(group);
            return;
        }
        let count = self.portraits(vm).len().max(1);
        if let Some(at) = PRESETS.copy(tag) {
            self.choose_head(self.first_preset + at, count);
            self.follow_start(vm);
            return;
        }
        if let Some(at) = SIDES.iter().position(|side| *side == tag) {
            self.side = [Side::Both, Side::Left, Side::Right][at];
            self.moving = None;
            return;
        }
        match tag {
            "BTN_TURN_L" if self.on_portrait() => self.turn_portrait(-PORTRAIT_STEP),
            "BTN_TURN_R" if self.on_portrait() => self.turn_portrait(PORTRAIT_STEP),
            "BTN_TURN_L" => self.turn_by(-TURN_STEP),
            "BTN_TURN_R" => self.turn_by(TURN_STEP),
            "BTN_ZOOM" => self.zoom = (self.zoom + 1) % ZOOMS.len(),
            "BTN_FACE" => self.face = (self.face + 1) % FACES.len(),
            "BTN_PRE_L" => self.first_preset = self.first_preset.saturating_sub(PRESETS.count),
            "BTN_PRE_R" => {
                self.first_preset =
                    (self.first_preset + PRESETS.count).min(count.saturating_sub(PRESETS.count));
            }
            "BTN_UNDO" => self.undo(),
            "BTN_REDO" => self.redo(),
            "BTN_RESET" => self.reset(),
            "BTN_RANDOM" => self.randomise(),
            _ => {}
        }
    }

    fn slide(&mut self, tag: &str, value: f32, _: &mut Vec<Intent>) {
        if let Some(line) = DesignerModern::row_of(tag).and_then(|row| self.line(row)) {
            self.set(line, value);
        }
    }

    fn key(&mut self, key: Key, vm: &ViewModel, _: &mut Vec<Intent>) -> bool {
        self.follow_start(vm);
        let row = self.focus.as_deref().and_then(DesignerModern::row_of);
        match key {
            Key::NextPage if self.on_portrait() => self.turn_portrait(PORTRAIT_STEP),
            Key::PrevPage if self.on_portrait() => self.turn_portrait(-PORTRAIT_STEP),
            Key::Primary if self.on_portrait() => self.take(),
            Key::NextPage => self.turn_by(TURN_STEP),
            Key::PrevPage => self.turn_by(-TURN_STEP),
            Key::Primary => self.zoom = (self.zoom + 1) % ZOOMS.len(),
            Key::ScrollDown => {
                self.scroll(1);
            }
            Key::ScrollUp => {
                self.scroll(-1);
            }
            // Back empties a search before it leaves.
            Key::Back if self.searching() => {
                self.search.clear();
                self.first = 0;
            }
            // Past the last row shown that the focus can rest on, the rows
            // scroll and the focus stays.
            Key::Down if row.is_some_and(|row| !(row + 1..ROWS).any(|r| self.focusable(r))) => {
                return self.scroll_to_next(row.unwrap_or(0), 1);
            }
            Key::Up if row.is_some_and(|row| !(0..row).any(|r| self.focusable(r))) => {
                return self.scroll_to_next(row.unwrap_or(0), -1);
            }
            Key::Left | Key::Right => {
                let by = if key == Key::Right { 1 } else { -1 };
                match row.and_then(|row| self.line(row)) {
                    Some(Line::Choice(at)) => self.step_choice(at, by),
                    Some(Line::BrowStyle) => self.step_brow_style(by),
                    Some(Line::BrowColour) => self.step_brow_colour(by),
                    Some(Line::Expression) => self.step_expression(by),
                    Some(Line::Pose) => self.step_pose(by),
                    Some(Line::BackgroundColour(end)) => self.step_background_colour(end, by),
                    _ => return false,
                }
            }
            _ => return false,
        }
        true
    }

    fn pointer(&mut self, pointer: Pointer<'_>, vm: &ViewModel, _: &mut Vec<Intent>) {
        self.follow_start(vm);
        let Some(at) = pointer.at else {
            return;
        };
        if !pointer.held {
            self.drag = None;
        }
        // The portrait's figure faces the front, at its own zoom.
        let on_head = inside(self.head_rect, at) && pointer.under.is_none() && !self.on_portrait();
        if pointer.press && on_head {
            self.drag = Some((at[0], self.turn));
        }
        if let Some((from, turn)) = self.drag {
            self.turn = turn;
            self.turn_by((at[0] - from) * TURN_PER_PIXEL);
        }
        if pointer.notches != 0.0 {
            if on_head {
                self.step_zoom(-pointer.notches.signum() as isize);
            } else if inside(self.rows_rect, at) {
                self.scroll(-pointer.notches as isize);
            }
        }
    }

    fn fit_drawn(&mut self, gui: &mut Gui, textures: &mut dyn Textures, source: Source) {
        // KOTOR 2's art is recoloured for a KOTOR 1 campaign. The session names the campaign when it knows it (`follow_start`).
        if !self.campaign_known {
            self.kotor2 = !textures.recoloured(source);
        }
        if let Some(head) = gui.find("LBL_HEAD") {
            self.head_rect = rect_of(head);
        }
        if let (Some(top), Some(bottom)) = (gui.find(LABELS.tag(0)), gui.find(VALUES.tag(ROWS - 1)))
        {
            let (top, bottom) = (rect_of(top), rect_of(bottom));
            self.rows_rect = [
                top[0],
                top[1],
                bottom[0] + bottom[2] - top[0],
                bottom[1] + bottom[3] - top[1],
            ];
        }
    }

    /// The scroll bar's thumb, over its track (`LBL_SCROLL`), as long as the
    /// share of the lines the rows show.
    fn quads(&self, gui: &Gui, _: &ViewModel, painter: &mut Painter) -> Vec<Quad> {
        let mut out = DrawList::default();
        let count = self.lines().len();
        if let Some(track) = gui.find("LBL_SCROLL").filter(|_| count > ROWS) {
            let [left, top, width, height] = rect_of(track);
            let long = (height * ROWS as f32 / count as f32).max(width);
            let down = (height - long) * self.first as f32 / (count - ROWS) as f32;
            let [r, g, b] = painter.interface_colour();
            out.quads.push(Quad::solid(
                [left + 2.0, top + down + 2.0, width - 4.0, long - 4.0],
                [r, g, b, 1.0],
            ));
        }
        // The picture taken, framed, and the view's flash as it is taken.
        if let Some(shot) = gui.find("LBL_SHOT").filter(|_| self.on_portrait() && self.values.taken.is_some()) {
            let [left, top, width, height] = rect_of(shot);
            let [r, g, b] = painter.interface_colour();
            for edge in [
                [left - 2.0, top - 2.0, width + 4.0, 2.0],
                [left - 2.0, top + height, width + 4.0, 2.0],
                [left - 2.0, top, 2.0, height],
                [left + width, top, 2.0, height],
            ] {
                out.quads.push(Quad::solid(edge, [r, g, b, 1.0]));
            }
        }
        if let Some(taken) = self.flash {
            let fade = 1.0 - taken.elapsed().as_secs_f32() / FLASH;
            if fade > 0.0 {
                out.quads.push(Quad::solid(self.head_rect, [1.0, 1.0, 1.0, 0.8 * fade]));
            }
        }
        out.quads
    }

    fn tabs(&self) -> Vec<&'static str> {
        TABS.tags().take(self.tabs.len() + 1).collect()
    }

    fn more_hints(&self) -> Vec<(&'static [&'static str], &'static str)> {
        if self.on_portrait() {
            return vec![
                (&["LeftTrigger2", "RightTrigger2"], "Turn the head"),
                (&["West"], "Take picture"),
            ];
        }
        vec![
            (&["LeftTrigger2", "RightTrigger2"], "Turn"),
            (&["West"], "Zoom"),
        ]
    }

    fn edit(&mut self, tag: &str) -> Option<&mut EditBox> {
        (tag == "EDIT_SEARCH").then_some(&mut self.search)
    }

    /// Typing anywhere searches.
    fn typing(&self) -> Option<&str> {
        Some("EDIT_SEARCH")
    }

    /// The view follows the portrait's choice at once, or once a slider being dragged has rested (`DRAG_REST`).
    fn animate(&mut self, dt: f32, _: Option<&str>) {
        let now = self.values.portrait;
        if now == self.shown {
            self.dragged = None;
            return;
        }
        let dragging = matches!(self.moving, Some((Line::Turn | Line::BackgroundDirection, _)));
        match &mut self.dragged {
            Some((to, rested)) if dragging && *to == now && *rested < DRAG_REST => *rested += dt,
            Some((to, _)) if dragging && *to != now => self.dragged = Some((now, 0.0)),
            None if dragging => self.dragged = Some((now, 0.0)),
            _ => {
                self.shown = now;
                self.dragged = None;
            }
        }
    }

    fn cursor_to(&mut self, vm: &ViewModel) -> Option<(&'static str, usize)> {
        self.follow_start(vm);
        None
    }

    fn focused(&mut self, tag: &str, _: &ViewModel) {
        self.focus = Some(tag.to_string());
    }

    /// A row the focus is on keeps it when the rows scroll and the row's
    /// line takes the other control: its slider or its button.
    fn focus_to(&mut self, _: &ViewModel) -> Option<String> {
        let focus = self.focus.as_deref()?;
        let row = DesignerModern::row_of(focus)?;
        let tag = match self.line(row)? {
            Line::Slider { .. } | Line::Skin(_) | Line::Brow(_) | Line::Turn | Line::BackgroundDirection => SLIDES.tag(row),
            Line::Heading(_) => return None,
            _ => CHOOSES.tag(row),
        };
        (tag != focus).then(|| tag.to_string())
    }

    fn accept(&self) -> Option<&str> {
        Some("BTN_ACCEPT")
    }

    fn second(&self) -> Option<&str> {
        Some("BTN_UNDO")
    }

    fn first_focus(&self) -> Option<&str> {
        Some(SLIDES.tag(0))
    }
}
