//! Each head's gaze for the live eye paint, for a solved set of heads.
//!
//! The live paint puts each iris at the middle of the eye's opening, moved by the head's gaze (`eye_gaze_in_mm`, `eye_gaze_up_mm`), on
//! the eyeball's square seen from the front (`head_paint::eyeball::iris_centres_on`). One gaze moves both irises. The step reads where
//! KOTOR's pupil lies on KOTOR's own eyeball (`gk.json` of the top of the face's link 9: the darkest 2% of KOTOR's eye texture, carried
//! onto its eyeball in 3D), seen from the front against our eyeball's centre, and sets the gaze that puts the iris there. The gaze is
//! the mean of what each eye asks for. A head with one KOTOR pupil uses that eye alone. A head with none, and every head named after
//! the files, keeps its gaze from the old gaze file (Kreia's blind eyes have no pupil to read).
//!
//! Usage: `set_gaze <set dir> <gk.json> <old gaze json> <out json> [<head> ...]`. The set dir holds one `<head>.bin` per head (4,750
//! float32 positions in metres). `EDGE=loop` reads the lids from the edge loop instead of the eye curve's rim, which viewer 2 uses for
//! heads built from the sliders.

use head_paint::eyeball::{iris_centres_on, Eyeball};
use head_paint::eyes::{eye_shapes_on, LidEdge};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

fn json(path: &str) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"))).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [set, pupils, old, out] = [0, 1, 2, 3].map(|i| args.get(i).expect("usage: set_gaze <set dir> <gk.json> <old gaze json> <out json> [<head> ...]").clone());
    let keep = &args[4..];
    let edge = if std::env::var("EDGE").as_deref() == Ok("loop") { LidEdge::Loop } else { LidEdge::Rim };
    let (k, old_gaze) = (json(&pupils), json(&old));
    let mut names: Vec<String> = std::fs::read_dir(&set)
        .expect("set dir")
        .filter_map(|e| e.ok()?.file_name().to_str()?.strip_suffix(".bin").map(String::from))
        .collect();
    names.sort();
    let (mut heads, mut kept) = (BTreeMap::new(), Vec::new());
    for h in &names {
        let bytes = std::fs::read(Path::new(&set).join(format!("{h}.bin"))).expect("head");
        let pos: Vec<[f64; 3]> = bytes.chunks_exact(12).map(|c| [0, 1, 2].map(|k| f64::from(f32::from_le_bytes(c[4 * k..4 * k + 4].try_into().unwrap())))).collect();
        let (Some(shapes), false) = (eye_shapes_on(&pos, edge), keep.contains(h)) else {
            heads.insert(h.clone(), old_gaze["heads"][h.as_str()].clone());
            kept.push(h.clone());
            continue;
        };
        let mids = iris_centres_on(&pos, &Eyeball::DEFAULT, edge);
        // the first eye is on the x < 0 side, where toward the nose is +x; KOTOR's entries name their side by the sign of x
        let (mut ins, mut ups) = (Vec::new(), Vec::new());
        for (s, sign) in [(0usize, -1i64), (1, 1)] {
            let Some(e) = k[h.as_str()]["kotor"].as_array().into_iter().flatten().find(|e| e["side"].as_i64() == Some(sign) && e.get("pupil").is_some()) else { continue };
            let p = [0, 1].map(|a| 1000.0 * e["pupil"][a].as_f64().unwrap() - shapes[s].centre[a]);
            ins.push(if s == 0 { p[0] - mids[s][0] } else { mids[s][0] - p[0] });
            ups.push(p[1] - mids[s][1]);
        }
        if ins.is_empty() {
            heads.insert(h.clone(), old_gaze["heads"][h.as_str()].clone());
            kept.push(h.clone());
            continue;
        }
        let mean = |v: &[f64]| (100.0 * v.iter().sum::<f64>() / v.len() as f64).round() / 100.0;
        heads.insert(h.clone(), serde_json::json!({ "eye_gaze_up_mm": mean(&ups), "eye_gaze_in_mm": mean(&ins) }));
    }
    let note = format!(
        "Each head's gaze for the live paint on the set {set}: the iris moved onto KOTOR's pupil (link 9's gk.json), seen from the front against our eyeball's centre, the mean of both eyes. Written by head_paint's set_gaze. Kept from {old}: {}.",
        kept.join(", ")
    );
    std::fs::write(&out, serde_json::to_string_pretty(&serde_json::json!({ "note": note, "heads": heads })).unwrap()).expect("out");
    println!("{} heads, {} kept from the old gaze: {}", heads.len(), kept.len(), kept.join(" "));
}
