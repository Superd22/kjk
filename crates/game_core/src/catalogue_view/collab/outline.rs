//! The outline view: a frame around every control of the current frame and
//! its tag beside it, drawn from the same marks the control tree is made
//! from (`ui::render`).
use std::sync::Arc;
use asset_odyssey::font::Font;
use ui::draw::{DrawList, Mark, Quad, TextureId};
use ui::paint::catalogue;
/// How much of its colour the frame of a screen that another screen covers
/// keeps.
const COVERED: f32 = 0.45;
/// The text beside a control's frame. The UI lint of
/// https://github.com/kjk-engine/roadmap/issues/24 adds the numbers of the
/// rules a control breaks here.
fn label(mark: &Mark) -> String {
    todo!()
}
/// The outlines of `layers` in a window of `window` logical pixels, each
/// display pixel taking `pixel` of them.
pub fn list(layers: &[DrawList], window: (f32, f32), pixel: f32) -> DrawList {
    todo!()
}
fn frame(out: &mut DrawList, [x, y, w, h]: [f32; 4], thick: f32, color: [f32; 4]) {
    todo!()
}
/// `words` in `font`, `height` logical pixels tall, on a dark plate, its
/// top left at `at`.
fn text(
    out: &mut DrawList,
    (texture, font): (TextureId, &Font),
    words: &str,
    at: [f32; 2],
    height: f32,
    [r,
    g,
    b,
    alpha,
    ]: [f32; 4],
) {
    todo!()
}
