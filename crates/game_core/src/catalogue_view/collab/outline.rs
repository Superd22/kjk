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
fn frame(out: &mut DrawList, [x, y, w, h]: [f32; 4], thick: f32, color: [f32; 4]) {
    todo!()
}
