//! Shows that the paint follows the head's shape: it paints the kit's head at its own values and with one slider at its lowest and
//! highest value, and writes where the skin's picture changed. It prints how long each paint took.
//!
//! `paint_check <slider name> [<kit folder>]`, or `<tab>/<slider name>` for a name that more than one tab has, writes `paint_low.png`, `paint_high.png` and `paint_change.png` (each texel's change,
//! eight times brighter) into the kit folder.

use std::path::PathBuf;
use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1);
    let name = args.next().expect("paint_check <slider name> [<kit folder>]");
    let folder = PathBuf::from(args.next().unwrap_or(head_live::FOLDER.into()));
    let kit = head_live::Kit::read(&folder).unwrap_or_else(|e| panic!("{e}"));
    let (tab, slider) = name.split_once('/').map_or((None, name.as_str()), |(t, n)| (Some(t), n));
    let at = (kit.meta.sliders.iter())
        .position(|s| s.name == slider && tab.is_none_or(|t| s.tab == t))
        .unwrap_or_else(|| panic!("the kit has no slider {name}"));
    let mut painter = head_live::paint::Painter::new(&kit, &folder).unwrap_or_else(|e| panic!("{e}"));
    let size = head_live::paint::SIZE;
    let mut paint = |value: f32| {
        let mut values = kit.meta.values();
        values[at] = value;
        let started = Instant::now();
        let painted = painter.paint(&kit, kit.world(&values));
        println!("{name} at {value:+.2}: painted in {:.0} ms", started.elapsed().as_secs_f64() * 1000.0);
        std::sync::Arc::unwrap_or_clone(painted.skin)
    };
    let _ = paint(kit.meta.sliders[at].value);
    let low = paint(kit.meta.sliders[at].low);
    let high = paint(kit.meta.sliders[at].high);
    let change: Vec<u8> = low.as_chunks::<4>().0.iter().zip(high.as_chunks::<4>().0).flat_map(|(a, b)| {
        let d = (0..3).map(|k| a[k].abs_diff(b[k])).max().unwrap_or(0);
        let v = d.saturating_mul(8);
        [v, v, v, 255]
    }).collect();
    let changed = change.as_chunks::<4>().0.iter().filter(|c| c[0] > 16).count();
    println!("{changed} texels of {} changed by more than 2 steps of 255", size * size);
    for (file, rgba) in [("paint_low.png", low), ("paint_high.png", high), ("paint_change.png", change)] {
        image::RgbaImage::from_raw(size, size, rgba).expect("texels").save(folder.join(file)).expect("a picture");
    }
}
