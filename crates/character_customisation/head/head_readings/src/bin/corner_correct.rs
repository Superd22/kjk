//! A step of the solve's eye targets, not a reading: moves each opening's edge targets so the visible white reaches KOTOR's corners.
//!
//! Reading 136's dumps (`DUMP`) give, per head and eye, our visible white and KOTOR's painted outline in the head frame. Along KOTOR's
//! corner line seen from the front, the white falls short of KOTOR's inner corner by `s_in` and of its outer corner by `s_out` (mm,
//! negative when it reaches past). Each edge target at share t of the way from the inner corner (`lid_edges.json`) moves along KOTOR's
//! corner line, in the kit's frame, by `GAIN` times `s_out` toward the temple, weighted ((t - 1 + SPAN) / SPAN)² over the last `SPAN`
//! of the lid (0.5 when not given), and by `GAIN` times `s_in` toward the nose, weighted ((SPAN - t) / SPAN)² over the first. The targets with their own weight (the corner
//! rule's and the rim holds) do not move. With `LOWER_ONLY=1`, the upper lid's targets but the two corners do not move either. A head listed in `eye_exceptions.json`'s "inner_corner_broken" keeps its inner targets.
//!
//! Usage: `corner_correct <bases dir> <dump dir> <dump label> <out eye_targets.json>`, env `GAIN` (1). `MAX_MM` limits each corner's
//! shortfall to that many mm, so a head far from KOTOR's corner does not have its corner moved far enough in one step to fold its skin.

use head_readings::io;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (bases, dump, label, out) = (PathBuf::from(&args[0]), PathBuf::from(&args[1]), &args[2], PathBuf::from(&args[3]));
    let gain: f64 = std::env::var("GAIN").ok().map_or(1.0, |v| v.parse().expect("GAIN"));
    let lower_only = std::env::var("LOWER_ONLY").is_ok_and(|v| v == "1");
    let max_mm: f64 = std::env::var("MAX_MM").ok().map_or(f64::INFINITY, |v| v.parse().expect("MAX_MM"));
    let part: f64 = std::env::var("SPAN").ok().map_or(0.5, |v| v.parse().expect("SPAN"));
    let data = PathBuf::from(std::env::var("HOME").unwrap()).join(".claude/tools/likeness-fit-data");
    let lids = io::json(&data.join("lids/lid_edges.json"));
    let broken: Vec<String> = io::json(&data.join("top_face_v4_inputs/link8/eye_exceptions.json"))["inner_corner_broken"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    let mut targets = io::json(&bases.join("eye_targets.json"));
    let (mut moved, mut most) = (0usize, (0.0f64, String::new()));
    for (h, rows) in targets.as_object_mut().unwrap() {
        // a head the reading leaves out (Admiral) keeps its targets
        let file = dump.join(format!("{label}_{h}.json"));
        if !file.exists() {
            continue;
        }
        let d = io::json(&file);
        let kw = io::json(&data.join(format!("top_face_v4_inputs/link8/targets_w/{h}.json")));
        for (key, side) in [("L", "left"), ("R", "right")] {
            let e = &d[key];
            let xy = |v: &serde_json::Value| -> Vec<[f64; 2]> { v.as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()]).collect() };
            let (ku, kl, vu, vl) = (xy(&e["kotor_upper"]), xy(&e["kotor_lower"]), xy(&e["upper"]), xy(&e["lower"]));
            let ax = [ku[ku.len() - 1][0] - ku[0][0], ku[ku.len() - 1][1] - ku[0][1]];
            let n = ax[0].hypot(ax[1]);
            let t = |p: &[f64; 2]| ((p[0] - ku[0][0]) * ax[0] + (p[1] - ku[0][1]) * ax[1]) / n;
            let span = |a: &[[f64; 2]], b: &[[f64; 2]]| a.iter().chain(b).map(t).fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
            let (k_lo, k_hi) = span(&ku, &kl);
            let (v_lo, v_hi) = span(&vu, &vl);
            let s_in = (if broken.contains(h) { 0.0 } else { v_lo - k_lo }).clamp(-max_mm, max_mm);
            let s_out = (k_hi - v_hi).clamp(-max_mm, max_mm);
            // KOTOR's corner line in the kit's frame, from its inner corner to its outer corner
            let w = |a: &serde_json::Value| [a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a[2].as_f64().unwrap()];
            let up = kw[side]["upper"].as_array().unwrap();
            let (wi, wo) = (w(&up[0]), w(&up[up.len() - 1]));
            let dw = [wo[0] - wi[0], wo[1] - wi[1], wo[2] - wi[2]];
            let dn = (dw[0] * dw[0] + dw[1] * dw[1] + dw[2] * dw[2]).sqrt();
            let dir = dw.map(|x| x / dn);
            let ed = &lids["eyes"][key];
            let (inner, outer) = (ed["inner_corner"].as_u64().unwrap(), ed["outer_corner"].as_u64().unwrap());
            for ((v, share), lid) in ed["edge"].as_array().unwrap().iter().zip(ed["share_from_inner_corner"].as_array().unwrap()).zip(ed["lid"].as_array().unwrap()) {
                let (v, s) = (v.as_u64().unwrap(), share.as_f64().unwrap());
                if lower_only && lid.as_str() == Some("upper") && v != inner && v != outer {
                    continue;
                }
                let mm = gain * (s_out * ((s - 1.0 + part) / part).max(0.0).powi(2) - s_in * ((part - s) / part).max(0.0).powi(2));
                for r in rows.as_array_mut().unwrap() {
                    let r = r.as_array_mut().unwrap();
                    if r.len() == 4 && r[0].as_u64() == Some(v) {
                        for k in 0..3 {
                            r[k + 1] = serde_json::json!(r[k + 1].as_f64().unwrap() + dir[k] * mm / 1000.0);
                        }
                        moved += 1;
                        if mm.abs() > most.0 {
                            most = (mm.abs(), format!("{h} {key}"));
                        }
                    }
                }
            }
        }
    }
    std::fs::write(&out, serde_json::to_string(&targets).unwrap()).unwrap();
    println!("{moved} edge targets moved, the most {:.2} mm ({})", most.0, most.1);
}
