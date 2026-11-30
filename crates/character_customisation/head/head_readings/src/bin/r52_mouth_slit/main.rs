//! The slit between the lips at rest: is it lopsided, opened, or are the lips passing each other? Read on the lip paint's opening (its
//! upper and lower edges, 43 points from corner to corner), on each build against the same head of a reference build (viewer 2):
//! - lopsided: the largest difference of the gap between the two edges at mirrored points on the two halves of the mouth (mm);
//! - open: the widest gap away from the corners (mm);
//! - overlap: how far the upper edge lies under the lower edge in the middle of the mouth (mm).
//!
//! A head is flagged when it is lopsided by more than 1.0 mm and 0.6 mm more than the reference, open by 0.6 mm more than the
//! reference, or overlapping by more than 0.3 mm and more than the reference.
//!
//! Usage: r52_mouth_slit <reference dir> <label=build dir> ...   env OUT (json { label: [flagged heads] })

#[path = "../mouth_a_common/mod.rs"]
#[allow(dead_code)]
mod common;

use common::*;
use std::path::Path;

struct Slit {
    lopsided: f64,
    open: f64,
    overlap: f64,
}

fn read(fr: &Frame, gap: &[Vec<(usize, f64)>], d: &Path, h: &str) -> Slit {
    let p = fr.read_dir(d, h);
    let g: Vec<f64> = gap.iter().map(|row| dot(row, &p)[1]).collect();
    let lopsided = (3..19).map(|k| (g[k] - g[42 - k]).abs()).fold(f64::NEG_INFINITY, f64::max);
    let open = g[3..40].iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let low = g[8..35].iter().copied().fold(f64::INFINITY, f64::min);
    Slit { lopsided, open, overlap: (-low).max(0.0) }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let fr = Frame::load();
    let op = opening();
    let gap: Vec<Vec<(usize, f64)>> = op
        .upper
        .iter()
        .zip(&op.lower)
        .map(|(u, l)| {
            let mut row = vec![0.0; VC];
            u.iter().for_each(|&(i, w)| row[i] += w);
            l.iter().for_each(|&(i, w)| row[i] -= w);
            row.iter().enumerate().filter(|(_, w)| **w != 0.0).map(|(i, w)| (i, *w)).collect()
        })
        .collect();
    let heads = heads();
    let ref_dir = Path::new(&args[0]);
    let reference: Vec<Slit> = heads.iter().map(|h| read(&fr, &gap, ref_dir, h)).collect();
    let mut out = serde_json::Map::new();
    for a in &args[1..] {
        let (lab, d) = labelled(a);
        let r: Vec<Slit> = heads.iter().map(|h| read(&fr, &gap, &d, h)).collect();
        let mut bad: Vec<(&String, Vec<String>)> = Vec::new();
        for (i, h) in heads.iter().enumerate() {
            let (x, f) = (&r[i], &reference[i]);
            let mut why = Vec::new();
            if x.lopsided > 1.0 && x.lopsided > f.lopsided + 0.6 {
                why.push(format!("lopsided {:.1}", x.lopsided));
            }
            if x.open > f.open + 0.6 {
                why.push(format!("open {:.1}", x.open));
            }
            if x.overlap > 0.3 && x.overlap > f.overlap {
                why.push(format!("overlap {:.1}", x.overlap));
            }
            if !why.is_empty() {
                bad.push((h, why));
            }
        }
        let mut names: Vec<&String> = bad.iter().map(|b| b.0).collect();
        names.sort();
        out.insert(lab.clone(), serde_json::json!(names));
        let v = |f: fn(&Slit) -> f64| median(&r.iter().map(f).collect::<Vec<_>>());
        let shown: Vec<String> = bad.iter().take(10).map(|(h, w)| format!("{h} ({})", w.join(", "))).collect();
        println!(
            "{lab}: lopsided {:.2}, open {:.2}, overlap {:.2} mm on a typical head; {} heads flagged: {}",
            v(|s| s.lopsided),
            v(|s| s.open),
            v(|s| s.overlap),
            bad.len(),
            shown.join(", ")
        );
    }
    if let Ok(path) = std::env::var("OUT") {
        std::fs::write(path, serde_json::to_string(&out).unwrap()).unwrap();
    }
}
