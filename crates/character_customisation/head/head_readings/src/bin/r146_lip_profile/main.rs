//! Reading 146, the lips in profile against KOTOR's. Seen from the side, KOTOR's upper lip is a wedge: the skin slopes down and forward
//! from the base of the nose to a sharp ridge at the lip's border, and the red lip turns back from that ridge to the line between the
//! lips. The lower lip is smaller, tucked under the upper one, and drops steeply to the fold over the chin. Our lips were soft round
//! rolls (the round of 2026-11-30 that David rejected: "from the side the upper lip looks completely wrong").
//!
//! The reading cuts both meshes at several places across the mouth, on each side, at COLS (0, 0.35 and 0.7) of each mouth's own half
//! width, so corresponding places along the lip are compared even when the mouths differ in width. Each cut is the front-most skin over
//! a band of BAND (1 mm) each side of the cut, every STEP (0.25 mm) up the face, in the head frame (mm). KOTOR's mouth line and half
//! widths come from the scorecard's file of KOTOR's lips, ours from the lip paint's opening curves.
//!
//! The landmarks of a cut, found the same way on both meshes: the line between the lips (the deepest point within 2.5 mm of the given
//! line), the groove above the lip (the deepest point 6 to 22 mm above the line, the nose's base in the middle), the ridge (the point
//! between the groove and the line that stands furthest in front of their chord), the fold under the lower lip (the deepest point 6 to 22
//! mm below the line) and the lower lip's front (the point between the line and the fold furthest in front of their chord).
//!
//! The numbers of a cut:
//! - upper height: the ridge's height over the line (mm);
//! - upper forward: how far the ridge stands in front of the line (mm);
//! - ridge turn: the turn of the profile at the ridge, between the 2 mm above it and the 2 mm below it (degrees; a sharp wedge turns
//!   far, a soft roll little);
//! - lower height and lower forward, the same for the lower lip's front;
//! - set-back: how far the lower lip's front sits behind the ridge (mm);
//! - drop: the angle of the fall from the lower lip's front to the fold, from the vertical (degrees);
//! - gap: the root mean square distance between the two profiles over 12 mm below the line to 14 mm above it, in the head frame, with no
//!   line-up, and the same once ours is moved so its line meets KOTOR's (shape only).
//!
//! A head is flagged when, at the middle or at 0.35 of the half width, its ridge turns TURN_MARK (15) degrees less than KOTOR's, or its
//! upper height, upper forward or set-back is off by more than MM_MARK (1.5 mm). The marks come from KOTOR's own wobble (left side against
//! right side) and spread, printed with `--proof`.
//!
//! Usage: `r146_lip_profile <label=build dir> ...`, env `OUT` (json), `DUMP` (a folder for each head's cuts, as json), `HEADS`,
//! `TURN_MARK`, `MM_MARK`. With the label `kotor`, the reading reads KOTOR's own meshes on both sides and prints the wobble (the proof).

#[path = "../lowlip_common/mod.rs"]
#[allow(dead_code)]
mod common;

use common::stats::nanmedian;
use common::lip_cuts::*;
use common::{Frame, Opening, V3};
use serde_json::{Value, json};
use std::path::PathBuf;

const COLS: [f64; 3] = [0.0, 0.35, 0.7];

fn env(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(default)
}

struct KLips {
    cols: [Vec<(f64, f64)>; 2],
    halves: [f64; 2],
}

impl KLips {
    fn of(v: &Value) -> Option<KLips> {
        let side = |s: usize| -> Vec<(f64, f64)> {
            v["columns"][s].as_array().map(|a| a.iter().filter_map(|c| Some((c["x"].as_f64()?, c["line"][1].as_f64()?))).collect()).unwrap_or_default()
        };
        Some(KLips { cols: [side(0), side(1)], halves: [v["halves"][0].as_f64()?, v["halves"][1].as_f64()?] })
    }

    fn line(&self, x: f64) -> f64 {
        let cols = &self.cols[if x >= 0.0 { 0 } else { 1 }];
        let ax = x.abs();
        let mut best = cols[0];
        for c in cols {
            if (c.0 - ax).abs() < (best.0 - ax).abs() {
                best = *c;
            }
        }
        best.1
    }
}

/// One mesh's cuts: for each column fraction and each side, the cut, its line guess and its marks and numbers.
struct Side {
    cuts: Vec<Vec<(Vec<f64>, f64, Option<Marks>, Option<Numbers>)>>,
}

fn read_mesh(v: &[V3], f: &[[u32; 3]], halves: [f64; 2], line_at: &dyn Fn(f64) -> f64) -> Side {
    let cuts = COLS
        .iter()
        .map(|&c| {
            [1.0, -1.0]
                .iter()
                .enumerate()
                .map(|(s, sign)| {
                    let x = sign * c * halves[s];
                    let lg = line_at(x);
                    let z = cut(v, f, x, lg);
                    let m = marks(&z, lg);
                    let n = m.as_ref().map(|m| Numbers::of(&z, lg, m));
                    (z, lg, m, n)
                })
                .collect()
        })
        .collect();
    Side { cuts }
}

fn marks_json(m: &Marks) -> Value {
    json!({ "line": m.line, "groove": m.groove, "ridge": m.ridge, "fold": m.fold, "lower": m.lower })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: r146_lip_profile <label=build dir> ...");
        std::process::exit(2);
    }
    let (turn_mark, mm_mark) = (env("TURN_MARK", 15.0), env("MM_MARK", 1.5));
    let frame = Frame::load();
    let opening = Opening::load();
    let kotor_lips = common::json_tolerant(&common::data().join("makehuman_test/mouth/mouth13/values/lips_kotor_m13.json"));
    let tris = common::skin_triangles();
    let names: Vec<String> = match std::env::var("HEADS") {
        Ok(s) if !s.is_empty() => s.split(',').map(str::to_string).collect(),
        _ => common::heads(),
    };
    let dump = std::env::var("DUMP").ok().map(PathBuf::from);
    if let Some(d) = &dump {
        std::fs::create_dir_all(d).unwrap();
    }
    // KOTOR's cuts once
    let kotor: Vec<Option<(KLips, Side)>> = common::par_map(&names, |name| {
        let k = KLips::of(&kotor_lips[name.as_str()])?;
        let (kv, kf) = common::kotor_mesh(&frame, name);
        let side = read_mesh(&kv, &kf, k.halves, &|x| k.line(x));
        Some((k, side))
    });
    let mut out = serde_json::Map::new();
    let mut flagged_all = serde_json::Map::new();
    for a in &args {
        let (label, dir) = a.split_once('=').map(|(l, d)| (l.to_string(), PathBuf::from(d))).unwrap_or((a.clone(), PathBuf::from(a)));
        let is_kotor = dir.to_str() == Some("kotor");
        let rows: Vec<(String, Option<Value>)> = common::par_map(&names.iter().cloned().zip(kotor.iter()).collect::<Vec<_>>(), |(name, k)| {
            let Some((kl, ks)) = k else { return (name.clone(), None) };
            let ours = if is_kotor {
                // the proof: KOTOR's own right side read as "ours" against its left side
                let (kv, kf) = common::kotor_mesh(&frame, name);
                read_mesh(&kv, &kf, kl.halves, &|x| kl.line(x))
            } else {
                let p = common::read_dir(&frame, &dir, name);
                let pts = opening.points(&p);
                let halves = [pts.iter().map(|q| q[0]).fold(f64::NEG_INFINITY, f64::max), -pts.iter().map(|q| q[0]).fold(f64::INFINITY, f64::min)];
                read_mesh(&p, &tris, halves, &|x| opening.line(&p, x))
            };
            let mut cols = Vec::new();
            let mut flags = Vec::new();
            for (ci, c) in COLS.iter().enumerate() {
                let mut col = serde_json::Map::new();
                let mut diffs: serde_json::Map<String, Value> = serde_json::Map::new();
                let mut per_key: Vec<Vec<f64>> = vec![Vec::new(); KEYS.len()];
                let mut gaps = Vec::new();
                let mut gaps_lined = Vec::new();
                for s in 0..2 {
                    // the proof compares KOTOR's side 0 with its side 1 once
                    if is_kotor && s == 1 {
                        continue;
                    }
                    let (kz, klg, km, kn) = &ks.cuts[ci][if is_kotor { 1 - s } else { s }];
                    let (oz, olg, om, on) = &ours.cuts[ci][s];
                    if let (Some(kn), Some(on), Some(km), Some(om)) = (kn, on, km, om) {
                        for (ki, key) in KEYS.iter().enumerate() {
                            per_key[ki].push(on.get(key) - kn.get(key));
                        }
                        gaps.push(gap(kz, *klg, oz, *olg, 0.0, 0.0));
                        gaps_lined.push(gap(kz, *klg, oz, *olg, om.line[0] - km.line[0], km.line[1] - om.line[1]));
                    }
                    col.insert(format!("side{s}"), json!({ "kotor": kn.as_ref().map(Numbers::json), "ours": on.as_ref().map(Numbers::json), "kotor_marks": km.as_ref().map(marks_json), "our_marks": om.as_ref().map(marks_json) }));
                }
                for (ki, key) in KEYS.iter().enumerate() {
                    diffs.insert((*key).into(), json!(nanmedian(&per_key[ki])));
                }
                let dm = |k: &str| diffs[k].as_f64().unwrap_or(f64::NAN);
                if ci < 2 {
                    if dm("turn") < -turn_mark {
                        flags.push(format!("ridge turn {:.0} degrees less at {c}", -dm("turn")));
                    }
                    for k in ["upper_height", "upper_forward", "set_back"] {
                        if dm(k).abs() > mm_mark {
                            flags.push(format!("{} off by {:.1} mm at {c}", k.replace('_', " "), dm(k)));
                        }
                    }
                }
                col.insert("diff".into(), Value::Object(diffs));
                col.insert("gap".into(), json!(nanmedian(&gaps)));
                col.insert("gap_lined".into(), json!(nanmedian(&gaps_lined)));
                cols.push(Value::Object(col));
            }
            if let Some(d) = &dump {
                let rec: Vec<Value> = COLS
                    .iter()
                    .enumerate()
                    .map(|(ci, c)| {
                        let sides: Vec<Value> = (0..2)
                            .map(|s| {
                                let (kz, klg, km, _) = &ks.cuts[ci][if is_kotor { 1 - s } else { s }];
                                let (oz, olg, om, _) = &ours.cuts[ci][s];
                                json!({ "frac": c, "side": s, "y0_kotor": klg - LO, "y0_ours": olg - LO, "step": STEP, "kotor": kz, "ours": oz,
                                    "kotor_marks": km.as_ref().map(marks_json), "our_marks": om.as_ref().map(marks_json) })
                            })
                            .collect();
                        Value::Array(sides)
                    })
                    .collect();
                std::fs::write(d.join(format!("{label}_{name}.json")), serde_json::to_string(&Value::Array(rec)).unwrap()).unwrap();
            }
            (name.clone(), Some(json!({ "columns": cols, "flags": flags })))
        });
        let mut per = serde_json::Map::new();
        let mut flagged = Vec::new();
        let mut medians: Vec<Vec<Vec<f64>>> = vec![vec![Vec::new(); KEYS.len() + 2]; COLS.len()];
        println!("{label}: {:<20} {:>7} {:>7} {:>7} {:>7} {:>7} {:>7} {:>6} {:>6}  flags", "head", "up h", "up fwd", "turn", "low h", "low fw", "setbk", "gap", "lined");
        for (name, rec) in rows {
            let Some(rec) = rec else {
                println!("{name:<20} no KOTOR lips");
                continue;
            };
            let c0 = &rec["columns"][0];
            let d = |k: &str| c0["diff"][k].as_f64().unwrap_or(f64::NAN);
            for (ci, col) in rec["columns"].as_array().unwrap().iter().enumerate() {
                for (ki, key) in KEYS.iter().enumerate() {
                    medians[ci][ki].push(col["diff"][key].as_f64().unwrap_or(f64::NAN));
                }
                medians[ci][KEYS.len()].push(col["gap"].as_f64().unwrap_or(f64::NAN));
                medians[ci][KEYS.len() + 1].push(col["gap_lined"].as_f64().unwrap_or(f64::NAN));
            }
            let fl: Vec<String> = rec["flags"].as_array().unwrap().iter().map(|f| f.as_str().unwrap().to_string()).collect();
            println!(
                "{name:<20} {:>+7.1} {:>+7.1} {:>+7.0} {:>+7.1} {:>+7.1} {:>+7.1} {:>6.2} {:>6.2}  {}",
                d("upper_height"),
                d("upper_forward"),
                d("turn"),
                d("lower_height"),
                d("lower_forward"),
                d("set_back"),
                c0["gap"].as_f64().unwrap_or(f64::NAN),
                c0["gap_lined"].as_f64().unwrap_or(f64::NAN),
                fl.join("; ")
            );
            if !fl.is_empty() {
                flagged.push(name.clone());
            }
            per.insert(name, rec);
        }
        for (ci, c) in COLS.iter().enumerate() {
            let m: Vec<String> = KEYS.iter().enumerate().map(|(ki, k)| format!("{k} {:+.2}", nanmedian(&medians[ci][ki]))).collect();
            let abs: Vec<String> = KEYS
                .iter()
                .enumerate()
                .map(|(ki, k)| format!("{k} {:.2}", nanmedian(&medians[ci][ki].iter().map(|x| x.abs()).collect::<Vec<_>>())))
                .collect();
            println!(
                "{label} at {c} of the half width, median of (ours - KOTOR): {}; median |.|: {}; gap {:.2} mm, lined up {:.2} mm",
                m.join(", "),
                abs.join(", "),
                nanmedian(&medians[ci][KEYS.len()]),
                nanmedian(&medians[ci][KEYS.len() + 1])
            );
        }
        println!("{label}: {} of {} heads flagged: {}", flagged.len(), per.len(), flagged.join(", "));
        flagged_all.insert(label.clone(), json!(flagged));
        out.insert(label, Value::Object(per));
    }
    if let Ok(p) = std::env::var("OUT") {
        std::fs::write(p, serde_json::to_string(&json!({ "flagged": flagged_all, "values": out })).unwrap()).unwrap();
    }
}
