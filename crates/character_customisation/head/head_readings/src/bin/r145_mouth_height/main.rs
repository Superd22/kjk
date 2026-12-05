//! Reading 145, the mouth's height: how much higher our line between the lips sits than KOTOR's, in the middle of the mouth, in the head's
//! frame (millimetres below the eyes). KOTOR's line and the base of its nose come from the scorecard's file of KOTOR's lips, ours from the
//! lip paint's opening curves on the build.
//!
//! A head is flagged when its line sits more than `LIMIT` mm (2.0) higher or lower than KOTOR's.
//!
//! Usage: `r145_mouth_height <build dir>`, env `OUT` (json), `HEADS` (comma separated) and `LIMIT`.

#[path = "../lowlip_common/mod.rs"]
#[allow(dead_code)]
mod common;

use common::Opening;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let Some(dir) = a.first().map(std::path::PathBuf::from) else {
        eprintln!("usage: r145_mouth_height <build dir>");
        std::process::exit(2);
    };
    let limit: f64 = std::env::var("LIMIT").ok().and_then(|s| s.parse().ok()).unwrap_or(2.0);
    let names: Vec<String> = match std::env::var("HEADS") {
        Ok(s) if !s.is_empty() => s.split(',').map(str::to_string).collect(),
        _ => common::heads(),
    };
    let kotor = common::json_tolerant(&common::data().join("makehuman_test/mouth/values/lips_kotor.json"));
    let frame = common::Frame::load();
    let opening = Opening::load();
    println!("{:<20} {:>10} {:>10} {:>10} {:>9}", "head", "KOTOR nose", "KOTOR line", "our line", "high by");
    let mut offs = Vec::new();
    let mut out = serde_json::Map::new();
    for h in &names {
        let k = &kotor[h.as_str()];
        let middle = k["columns"][0].as_array().and_then(|c| c.iter().find(|c| c["x"].as_f64() == Some(0.0)));
        let Some(middle) = middle else {
            println!("{h:<20} no KOTOR line");
            continue;
        };
        let k_line = middle["line"][1].as_f64().expect("line");
        let k_nose = k["nose"][1].as_f64().unwrap_or(f64::NAN);
        let ours = opening.line(&common::read_dir(&frame, &dir, h), 0.0);
        let high = ours - k_line;
        let flag = high.abs() > limit;
        offs.push(high);
        println!("{h:<20} {k_nose:>10.1} {k_line:>10.1} {ours:>10.1} {high:>9.1}{}", if flag { "  *" } else { "" });
        out.insert(h.clone(), serde_json::json!({ "kotor_nose": k_nose, "kotor_line": k_line, "our_line": ours, "high_by": high, "flag": flag }));
    }
    let flagged = offs.iter().filter(|x| x.abs() > limit).count();
    let high = offs.iter().filter(|x| **x > limit).count();
    offs.sort_by(f64::total_cmp);
    println!(
        "median high by {:.1} mm; {flagged} of {} heads flagged (more than {limit} mm), {high} of them too high",
        offs[offs.len() / 2],
        offs.len()
    );
    if let Ok(p) = std::env::var("OUT") {
        std::fs::write(p, serde_json::to_string_pretty(&serde_json::Value::Object(out)).unwrap()).unwrap();
    }
}
