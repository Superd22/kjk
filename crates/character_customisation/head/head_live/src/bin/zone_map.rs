//! Writes the skin's shading zones of the kit's head (`head_live::paint::Painted::zones`) to a picture, for viewer 2, which has no painter
//! of its own for them. The zones stay in the same place of the layout on every head, so one picture serves every head. It also writes
//! where the skin is thin (`Painted::thin`) next to it, with `_thin` added to its name.
//!
//! `zone_map <out.png> [<kit folder>]`

use std::path::PathBuf;

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("zone_map <out.png> [<kit folder>]"));
    let folder = PathBuf::from(args.next().unwrap_or(head_live::FOLDER.into()));
    let kit = head_live::Kit::read(&folder).unwrap_or_else(|e| panic!("{e}"));
    let mut painter = head_live::paint::Painter::new(&kit, &folder).unwrap_or_else(|e| panic!("{e}"));
    let painted = painter.paint(&kit, kit.world(&kit.meta.values()));
    let size = head_live::paint::ZONE_SIZE;
    image::RgbaImage::from_raw(size, size, std::sync::Arc::unwrap_or_clone(painted.zones)).expect("texels").save(&out).expect("a picture");
    let thin = out.with_file_name(format!("{}_thin.png", out.file_stem().and_then(|s| s.to_str()).unwrap_or("zones")));
    image::RgbaImage::from_raw(size, size, std::sync::Arc::unwrap_or_clone(painted.thin)).expect("texels").save(&thin).expect("a picture");
}
