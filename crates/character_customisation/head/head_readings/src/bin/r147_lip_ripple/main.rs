//! Reading 147, ripples along the lips. The border of KOTOR's upper lip runs as one clean arch from corner to corner, with the Cupid's
//! bow in the middle, and the lower lip's height tapers evenly to the corners. On our heads the lip's crest wanders: a soft roll has no
//! single ridge, and a push toward a sharp edge between two rows of points about 2.7 mm apart makes lumps along the lip (the round of
//! 2026-11-30, set mqd5, grew lumps near the corners of the upper lip that David called crumpled skin).
//!
//! The reading cuts the mesh every DX (1 mm) across the mouth, from 0.85 of the half width on one side to the other, and reads reading
//! 146's landmarks on each cut: the ridge at the upper lip's border and the lower lip's front. That gives five lines along the lip: the
//! ridge's height over the line between the lips, its depth, the turn at the ridge, the lower lip's height and its depth. The ripple of
//! a line is the root mean square of the line less its running mean over MEAN (7) cuts, the outer half window left out (mm, or degrees
//! for the turn). A head is flagged when its ridge height ripples more than MARK_RIDGE (0.6 mm) or its lower height more than MARK_LOWER
//! (0.7 mm).
//!
//! What it sees and what it does not: on set mqd5 the ridge height ripple reads 0.51 mm on a typical head and 0.75 mm at the 90th
//! percentile, against 0.41 and 0.52 on mq5s before the Lip definition slider, so it sees that slider's lumps. KOTOR's own lines read
//! 0.29 mm on a typical head, but 1.0 mm at the 90th percentile, because on a few heads the landmark jumps between facets, so the marks
//! sit above KOTOR's typical head and not above its worst. The mottled shading of the skin over the upper lip, which both the sets
//! before and after show, is not read by this reading nor by five other tries (rows of depth along the lip, the normals' second
//! difference, curvature alternation, a band-pass of the rendered shading, and normals against a smoothed field): every mesh-local
//! measure reads the shared base as rough as the heads, because the triangles round the mouth are laid out irregularly, and KOTOR's
//! facets read rougher still. That mottling is judged in the close-ups.
//!
//! Usage: `r147_lip_ripple <label=build dir> ...`, env `OUT` (json), `DUMP` (a folder for each head's lines), `HEADS`, `MARK_RIDGE`,
//! `MARK_LOWER`. The label `kotor` reads KOTOR's own meshes.

#[path = "../lowlip_common/mod.rs"]
#[allow(dead_code)]
mod common;

use common::lip_cuts::{cut, marks, turn};
use common::stats::median;
use common::{Frame, Opening, V3};
use serde_json::{Value, json};
use std::path::PathBuf;

const DX: f64 = 1.0;
const REACH: f64 = 0.85;
const MEAN: usize = 7;
const LINES: [&str; 5] = ["ridge height", "ridge depth", "ridge turn", "lower height", "lower depth"];

fn env(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(default)
}

fn boxed(z: &[f64], w: usize) -> Vec<f64> {
    let h = w / 2;
    (0..z.len())
        .map(|i| {
            let (lo, hi) = (i.saturating_sub(h), (i + h).min(z.len() - 1));
            let ok: Vec<f64> = (lo..=hi).map(|k| z[k]).filter(|x| !x.is_nan()).collect();
            if ok.is_empty() { f64::NAN } else { ok.iter().sum::<f64>() / ok.len() as f64 }
        })
        .collect()
}

/// The ripple of a line along the lip: the root mean square of the line less its running mean over MEAN points, the outer half window
/// left out.
fn ripple(z: &[f64]) -> (f64, Vec<f64>) {
    let m = boxed(z, MEAN);
    let r: Vec<f64> = z.iter().zip(&m).map(|(a, b)| a - b).collect();
    let h = MEAN / 2;
    let inner: Vec<f64> = r[h..r.len().saturating_sub(h)].iter().copied().filter(|x| !x.is_nan()).collect();
    let rms = if inner.is_empty() { f64::NAN } else { (inner.iter().map(|x| x * x).sum::<f64>() / inner.len() as f64).sqrt() };
    (rms, r)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: r147_lip_ripple <label=build dir> ...");
        std::process::exit(2);
    }
    let (mark_ridge, mark_lower) = (env("MARK_RIDGE", 0.6), env("MARK_LOWER", 0.7));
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
    let mut out = serde_json::Map::new();
    let mut flagged_all = serde_json::Map::new();
    for a in &args {
        let (label, dir) = a.split_once('=').map(|(l, d)| (l.to_string(), PathBuf::from(d))).unwrap_or((a.clone(), PathBuf::from(a)));
        let is_kotor = dir.to_str() == Some("kotor");
        let rows: Vec<(String, Option<(Vec<f64>, Value)>)> = common::par_map(&names, |name| {
            let k = &kotor_lips[name.as_str()];
            let kline = |x: f64| -> Option<f64> {
                let cols = k["columns"][if x >= 0.0 { 0 } else { 1 }].as_array()?;
                let mut best: Option<(f64, f64)> = None;
                for c in cols {
                    let (cx, y) = (c["x"].as_f64()?, c["line"][1].as_f64()?);
                    if best.is_none_or(|b| (cx - x.abs()).abs() < (b.0 - x.abs()).abs()) {
                        best = Some((cx, y));
                    }
                }
                best.map(|b| b.1)
            };
            let (v, f, half, line_at): (Vec<V3>, Vec<[u32; 3]>, f64, Box<dyn Fn(f64) -> Option<f64>>) = if is_kotor {
                let (kv, kf) = common::kotor_mesh(&frame, name);
                let Some(half) = k["halves"][0].as_f64() else { return (name.clone(), None) };
                (kv, kf, half, Box::new(kline))
            } else {
                let p = common::read_dir(&frame, &dir, name);
                let pts = opening.points(&p);
                let half = pts.iter().map(|q| q[0].abs()).fold(0.0, f64::max);
                let p2 = p.clone();
                let op = &opening;
                (p, tris.clone(), half, Box::new(move |x| Some(op.line(&p2, x))))
            };
            let n = (2.0 * REACH * half / DX).floor() as usize + 1;
            let mut lines: Vec<Vec<f64>> = vec![vec![f64::NAN; n]; 5];
            let mut xs = Vec::new();
            for i in 0..n {
                let x = -REACH * half + i as f64 * DX;
                xs.push(x);
                let Some(lg) = line_at(x) else { continue };
                let z = cut(&v, &f, x, lg);
                let Some(m) = marks(&z, lg) else { continue };
                lines[0][i] = m.ridge[0] - m.line[0];
                lines[1][i] = m.ridge[1];
                lines[2][i] = turn(&z, lg, m.ridge);
                if let Some(l) = m.lower {
                    lines[3][i] = m.line[0] - l[0];
                    lines[4][i] = l[1];
                }
            }
            let mut vals = Vec::new();
            let mut rec = Vec::new();
            for (li, l) in lines.iter().enumerate() {
                let (rms, left) = ripple(l);
                vals.push(rms);
                rec.push(json!({ "line": LINES[li], "x": xs, "values": l, "ripple": left, "rms": rms }));
            }
            if let Some(d) = &dump {
                std::fs::write(d.join(format!("{label}_{name}.json")), serde_json::to_string(&Value::Array(rec)).unwrap()).unwrap();
            }
            (name.clone(), Some((vals.clone(), json!({ "lines": LINES, "rms": vals }))))
        });
        let mut per = serde_json::Map::new();
        let mut flagged = Vec::new();
        let mut per_line: Vec<Vec<f64>> = vec![Vec::new(); 5];
        println!("{label}: {:<20} {:>8} {:>8} {:>8} {:>8} {:>8}", "head", "ridge h", "ridge z", "turn", "low h", "low z");
        for (name, r) in rows {
            let Some((vals, rec)) = r else {
                println!("{name:<20} not read");
                continue;
            };
            for i in 0..5 {
                per_line[i].push(vals[i]);
            }
            let flag = vals[0] > mark_ridge || vals[3] > mark_lower;
            println!("{name:<20} {:>8.3} {:>8.3} {:>8.1} {:>8.3} {:>8.3}{}", vals[0], vals[1], vals[2], vals[3], vals[4], if flag { "  *" } else { "" });
            if flag {
                flagged.push(name.clone());
            }
            let mut o = rec.as_object().unwrap().clone();
            o.insert("flag".into(), json!(flag));
            per.insert(name, Value::Object(o));
        }
        let med = |v: &[f64]| median(&v.iter().copied().filter(|x| !x.is_nan()).collect::<Vec<_>>());
        let p90 = |v: &[f64]| common::stats::percentile(&v.iter().copied().filter(|x| !x.is_nan()).collect::<Vec<_>>(), 90.0);
        println!(
            "{label}: ripple on a typical head (and the 90th percentile): {}; {} of {} heads flagged: {}",
            (0..5).map(|i| format!("{} {:.3} ({:.3})", LINES[i], med(&per_line[i]), p90(&per_line[i]))).collect::<Vec<_>>().join(", "),
            flagged.len(),
            per.len(),
            flagged.join(", ")
        );
        flagged_all.insert(label.clone(), json!(flagged));
        out.insert(label, Value::Object(per));
    }
    if let Ok(p) = std::env::var("OUT") {
        std::fs::write(p, serde_json::to_string(&json!({ "flagged": flagged_all, "values": out })).unwrap()).unwrap();
    }
}
