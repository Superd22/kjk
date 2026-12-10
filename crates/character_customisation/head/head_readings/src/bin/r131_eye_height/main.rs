//! Reading 131, the eyes' height against KOTOR's. On a broken head, the eyes sit far higher or lower in the face than KOTOR's eyes do.
//!
//! Each eyeball's centre is read from the page (`<set>/eyes/<head>.json`, as read57.mjs writes it), and KOTOR's from its eyeballs
//! (sliders/eyes/kotor_eyes.json), both in the head frame. The eyes are paired by side. A head's value is the mean over its two eyes of
//! our centre's height less KOTOR's, in mm. A head is off when the value is more than OFF (2 mm) either way, and broken when it is more
//! than BROKEN (5 mm). Today's slider heads, whose eyeballs were put on KOTOR's, lie within 2 mm on all but a few heads.
//!
//! Usage: `r131_eye_height <label=scorecard set dir> ...` (the folder that holds `eyes/`), env `OUT` (json).

#[path = "../top_a_common/mod.rs"]
mod common;

use common::{Frame, P3, data_dir, env_f64, fixed, median, read_heads};
use head_readings::io;
use std::fmt::Write as _;
use std::path::PathBuf;

/// The two centres sorted by x, in the head frame.
fn by_side(mut c: Vec<P3>) -> Vec<P3> {
    c.sort_by(|a, b| a[0].total_cmp(&b[0]));
    c
}

fn main() {
    let off = env_f64("OFF", 2.0);
    let broken = env_f64("BROKEN", 5.0);
    let frame = Frame::head();
    let heads = read_heads();
    let kotor = io::json(&data_dir().join("sliders/eyes/kotor_eyes.json"));
    let centre = |v: &serde_json::Value| -> P3 {
        let a = v.as_array().expect("a centre");
        frame.local([a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a[2].as_f64().unwrap()])
    };
    let mut json = String::from("{");
    for (n, arg) in std::env::args().skip(1).enumerate() {
        let (lab, dir) = arg.split_once('=').expect("label=scorecard set dir");
        let dir = PathBuf::from(dir);
        let mut vals = Vec::new();
        let (mut flags, mut bad) = (Vec::new(), Vec::new());
        let _ = write!(json, "{}\"{lab}\": {{", if n > 0 { ", " } else { "" });
        for (i, h) in heads.iter().enumerate() {
            let e = io::json(&dir.join("eyes").join(format!("{h}.json")));
            let ours = by_side(e["balls"].as_array().expect("balls").iter().map(|b| centre(&b["c"])).collect());
            let k = by_side(kotor[h].as_array().expect("KOTOR's eyes").iter().map(|b| centre(&b["centre"])).collect());
            let dy = (ours[0][1] - k[0][1] + ours[1][1] - k[1][1]) / 2.0;
            vals.push(dy);
            let way = if dy > 0.0 { "higher" } else { "lower" };
            if dy.abs() > off {
                flags.push(format!("{h} (eyes {} mm {way} than KOTOR's)", fixed(dy.abs(), 1)));
            }
            if dy.abs() > broken {
                bad.push(format!("{h} (eyes {} mm {way} than KOTOR's)", fixed(dy.abs(), 1)));
            }
            let _ = write!(json, "{}\"{h}\": {}", if i > 0 { ", " } else { "" }, common::json_num(dy));
        }
        json.push('}');
        let abs: Vec<f64> = vals.iter().map(|v| v.abs()).collect();
        println!("{lab}: eyes' height against KOTOR's, median gap {} mm", fixed(median(&abs), 1));
        println!("  {} heads broken: {}", bad.len(), bad.join("; "));
        println!("  {} heads flagged: {}", flags.len(), flags.join("; "));
    }
    json.push('}');
    if let Ok(path) = std::env::var("OUT")
        && !path.is_empty()
    {
        std::fs::write(&path, json).unwrap_or_else(|e| panic!("{path}: {e}"));
    }
}
