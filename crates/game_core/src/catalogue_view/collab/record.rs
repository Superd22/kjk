//! A tryout recorded as story steps. The owner's keys, clicks, wheel and
//! typing on the live screen become the steps `Staged::step` takes, each
//! resolved from the control that has the focus or that was clicked, never
//! from a pixel.
use std::path::Path;
use fmt_odyssey::gui::Kind;
use ui::catalogue::Step;
use ui::draw::{DrawList, Mark};
use ui::input::{Key, UiInput};
use ui::screen::FocusLink;
use super::super::Catalogue;
#[derive(Default)]
pub struct Recorder {
    /// The steps taken since the story opened, in order.
    pub steps: Vec<Step>,
    /// The control the pointer moved the focus to, until a step needs it.
    hovered: Option<String>,
    /// The list a click this frame landed on, and the place of its screen
    /// in the stack. The click may open a screen over that one, so the row
    /// is read from that screen once the click is taken, as the cursor the
    /// click moved.
    pub clicked_list: Option<(String, usize)>,
}
/// What the recorder needs to know of the frame the input lands on.
pub struct Frame<'a> {
    /// The screens as the owner saw them, bottom first.
    pub layers: &'a [DrawList],
    pub links: &'a [FocusLink],
    pub focused: Option<&'a str>,
    pub window: (f32, f32),
    /// The place of the top screen in the stack, from the bottom.
    pub depth: usize,
}
/// The name `UiInput::raw` gives the main mouse button, and the prefix of a
/// key let go. Neither is a press to replay.
const LEFT_CLICK: &str = "MouseLeft";
use ui::screens::key_mapping::RELEASED_RAW;
/// The controls of `list` under `point` (logical window pixels), the one
/// painted last first.
pub fn under(
    list: &DrawList,
    window: (f32, f32),
    point: [f32; 2],
) -> impl Iterator<Item = &Mark> {
    let (scale, [x, y]) = list.placed(window);
    let at = [(point[0] - x) / scale, (point[1] - y) / scale];
    list.marks
        .iter()
        .rev()
        .filter(move |mark| {
            let [left, top, width, height] = mark.rect;
            !mark.tag.is_empty() && at[0] >= left && at[0] < left + width && at[1] >= top
                && at[1] < top + height
        })
}
impl Recorder {
    /// The steps the input of one frame makes, before the screens take it.
    pub fn before(&mut self, input: &UiInput, frame: &Frame<'_>) -> Vec<Step> {
        todo!()
    }
    /// The row of the list the frame's click landed on, as the step that
    /// replays it: `row TAG N`.
    pub fn row_step(
        &mut self,
        row: impl FnOnce(&str, usize) -> Option<usize>,
    ) -> Option<Step> {
        todo!()
    }
    /// What the frame left: a focus the pointer moved is remembered, to be
    /// recorded as a hover if a later step depends on it.
    pub fn after(&mut self, input: &UiInput, before: Option<&str>, now: Option<&str>) {
        todo!()
    }
    fn hover_step(&mut self) -> Option<Step> {
        todo!()
    }
    pub fn clear(&mut self) {
        todo!()
    }
}
/// What a replay of the recorded steps must show again: each control's tag,
/// place, focus and words, as the screens drew them. The words are in it so
/// that a change of text alone, a credit count, counts as a change.
pub fn signature(layers: &[DrawList]) -> Vec<String> {
    todo!()
}
/// A number that is the same for two frames when `signature` is, which
/// takes no text made for each control: it is read every frame to know
/// whether the control tree is out of date. `extra` is anything else the
/// frame depends on.
pub fn fingerprint(layers: &[DrawList], extra: (&str, usize)) -> u64 {
    todo!()
}
/// The text of a story that starts as `from` does and then takes `steps`,
/// to append to the story file.
pub fn story_text(name: &str, from: &ui::catalogue::Story, steps: &[Step]) -> String {
    todo!()
}
/// `text` added to the end of the story file at `path`.
pub fn append(path: &Path, text: &str) -> Result<(), String> {
    todo!()
}
/// A story's name that no story of `taken` has, `base` or `base (2)`, …
pub fn free_name(base: &str, taken: &[String]) -> String {
    todo!()
}
/// The moment as a story's default name carries it: `Tryout 2026-11-27
/// 21:04`, in UTC.
pub fn tryout_name() -> String {
    todo!()
}
/// Whether a story staged anew from `steps` shows what `cat` shows now.
pub fn replays(cat: &Catalogue, steps: &[Step]) -> Result<(), String> {
    todo!()
}
