//! What the catalogue draws in its window around the virtual screen's
//! image, never in the image: the bar of the mode and the keys, the notice
//! of a change, and the outline of the device (docs/UI.md, "The status
//! bar and the device frame"). The text is in KOTOR's own font, taken from
//! the screens that are shown.
use std::sync::Arc;
use ui::virtual_screen::WindowSize;
use asset_odyssey::font::Font;
use ui::catalogue::Size;
use ui::draw::{DrawList, Quad, TextureId};
use ui::paint::{catalogue, opaque};
use ui::screens::key_mapping::PAD_RAW;
use super::{Action, KEYS};
/// How tall the bar's letters are in the display's own pixels, as near as a
/// whole number of the font's pixels gets.
const TEXT_PIXELS: f32 = 34.0;
/// How long a notice stays whole, and how long it then takes to fade, in
/// seconds.
const NOTICE_HELD: f32 = 1.8;
const NOTICE_FADE: f32 = 0.6;
fn label_col() -> [f32; 4] {
    todo!()
}
fn value_col() -> [f32; 4] {
    todo!()
}
fn key_col() -> [f32; 4] {
    todo!()
}
fn plate_col() -> [f32; 4] {
    todo!()
}
fn divider_col() -> [f32; 4] {
    todo!()
}
/// Which keys the bar shows: those of the last device the owner used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Hints {
    #[default]
    Keyboard,
    Pad,
}
/// What a notice says changed.
#[derive(Debug, Clone, PartialEq)]
struct Notice {
    title: String,
    detail: String,
    age: f32,
}
/// What the owner can see change: the notice says which of them did.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    pub size: Size,
    pub backdrop: &'static str,
    pub outlines: bool,
    pub overrides: bool,
}
#[derive(Debug, Default)]
pub struct Chrome {
    /// The bar is hidden, for a clean view.
    pub hidden: bool,
    pub hints: Hints,
    notice: Option<Notice>,
    seen: Option<Look>,
    font: Option<(TextureId, Arc<Font>)>,
}
/// What the bar says about the story on show.
pub struct Facts {
    pub story: String,
    pub game: &'static str,
    /// Which layouts the open screens are drawn from
    /// (`ui::layout_files::describe`).
    pub layouts: String,
    pub look: Look,
}
impl Chrome {
    /// The font to write with, from the screens just drawn. A font once
    /// found is kept.
    pub fn look_for_font(&mut self, layers: &[DrawList]) {
        todo!()
    }
    /// The font forgotten: it belongs to assets that were replaced.
    pub fn forget_font(&mut self) {
        todo!()
    }
    /// Time passed, and what changed since the last frame said in a notice.
    pub fn watch(&mut self, look: Look, dt: f32) {
        todo!()
    }
    pub fn say(&mut self, title: impl Into<String>, detail: &str) {
        todo!()
    }
    /// The bar's key for `action` in the words of the hints shown.
    pub fn key_of(&self, action: Action) -> String {
        todo!()
    }
    /// The height of the bar for a window `width` logical pixels wide with
    /// `factor` display pixels to each, nothing when it is hidden or no font
    /// is known yet.
    pub fn bar_height(&self, facts: &Facts, width: f32, factor: f32) -> f32 {
        todo!()
    }
    fn layout(&self, facts: &Facts, width: f32, factor: f32) -> Option<Layout> {
        todo!()
    }
    /// The bar along the bottom of a window `window` logical pixels large.
    pub fn bar(&self, facts: &Facts, window: WindowSize) -> Option<DrawList> {
        todo!()
    }
    /// The notice in the middle of the window, while it lasts.
    pub fn notice(&self, window: WindowSize) -> Option<DrawList> {
        todo!()
    }
}
struct Item {
    head: String,
    head_color: [f32; 4],
    tail: String,
    tail_color: [f32; 4],
}
struct Placed {
    x: f32,
    item: Item,
    group: usize,
}
struct Layout {
    rows: Vec<Vec<Placed>>,
    height: f32,
    row: f32,
    pad: f32,
    groups: Vec<usize>,
}
/// The font at a size that is a whole number of its pixels to the display's.
struct Pen<'a> {
    font: &'a Font,
    /// Logical pixels to each pixel of the font.
    scale: f32,
    /// The letters' height in logical pixels.
    height: f32,
}
impl<'a> Pen<'a> {
    fn new(font: &'a Font, factor: f32, times: f32) -> Pen<'a> {
        todo!()
    }
    fn advance(&self, byte: u8) -> f32 {
        todo!()
    }
    fn measure(&self, words: &str) -> f32 {
        todo!()
    }
    /// `words` with its top left at `at`. The pen's place after it.
    fn put(
        &self,
        out: &mut DrawList,
        texture: TextureId,
        words: &str,
        at: [f32; 2],
        color: [f32; 4],
    ) -> f32 {
        todo!()
    }
}
/// The font's bytes for `words`: its letters are those of Windows-1252.
fn latin1(words: &str) -> Vec<u8> {
    todo!()
}
fn item(label: &str, value: String) -> Item {
    todo!()
}
fn status(facts: &Facts) -> Vec<Item> {
    todo!()
}
fn device_title(size: &Size) -> String {
    todo!()
}
fn backdrop_detail(backdrop: &str) -> &'static str {
    todo!()
}
fn key_label(action: Action) -> &'static str {
    todo!()
}
/// A pad chord such as `LB+North`, as a pad's buttons are written.
fn pad_name(chord: &str) -> String {
    todo!()
}
