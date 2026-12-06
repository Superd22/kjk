//! Paints a kit's skin at its own values and writes the skin's picture, for readings of the brows (`brow_measure`) without starting the
//! game. The test settings that the game reads, such as `KJK_HEAD_BROW` and `KJK_HEAD_PAINT`, work here too.
//!
//! `brow_skin <kit folder> <out picture>`

use std::path::PathBuf;

fn main() {
    let mut args = std::env::args().skip(1);
    let folder = PathBuf::from(args.next().expect("brow_skin <kit folder> <out picture>"));
    let out = PathBuf::from(args.next().expect("brow_skin <kit folder> <out picture>"));
    let kit = head_live::Kit::read(&folder).unwrap_or_else(|e| panic!("{e}"));
    let mut painter = head_live::paint::Painter::new(&kit, &folder).unwrap_or_else(|e| panic!("{e}"));
    let painted = painter.paint(&kit, kit.world(&kit.meta.values()));
    let size = head_live::paint::SIZE;
    image::RgbaImage::from_raw(size, size, std::sync::Arc::unwrap_or_clone(painted.skin)).expect("texels").save(&out).expect("a picture");
}
