//! Writes the brow that each exported head has, for `brow_refit`: the painted brow's sliders that its brow group gives, the look of
//! its hairs and both brows' middle lines with their half thickness, in millimetres.
//!
//! `brow_dump <heads folder> <out.json> <head>...`

use head_paint::brows::BrowHead;
use head_paint::hair_groups::HairGroups;
use serde_json::json;
use std::path::PathBuf;

fn main() {
    let mut args = std::env::args().skip(1);
    let root = PathBuf::from(args.next().expect("brow_dump <heads folder> <out.json> <head>..."));
    let out = PathBuf::from(args.next().expect("brow_dump <heads folder> <out.json> <head>..."));
    let mut all = serde_json::Map::new();
    for name in args {
        let folder = root.join(&name);
        let kit = head_live::Kit::read(&folder).unwrap_or_else(|e| panic!("{e}"));
        let text = std::fs::read_to_string(folder.join(head_live::paint::HAIR_GROUPS)).expect("the hair groups");
        let groups = HairGroups::from_json(&text).expect("hair groups");
        let g = groups.brow().expect("a brow");
        let b = g.brows();
        let world = kit.world(&kit.meta.values());
        let triangles: Vec<[u32; 3]> = kit.paint_triangles.as_chunks::<3>().0.to_vec();
        let map: Vec<usize> = kit.paint_to_head.iter().map(|&v| v as usize).collect();
        let head = BrowHead::new(&world, &triangles, &map).expect("a brow head");
        let lines: Vec<_> = (0..2)
            .map(|side| {
                let l = head.line(&b, side);
                json!({ "points": l.points, "across": l.across, "length": l.length })
            })
            .collect();
        all.insert(name, json!({ "values": b.values().to_vec(), "look": g.brow_look().to_vec(), "lines": lines }));
    }
    std::fs::write(out, serde_json::to_string(&all).expect("json")).expect("the brows");
}
