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
impl<'a> Pen<'a> {}
fn status(facts: &Facts) -> Vec<Item> {
    todo!()
}
