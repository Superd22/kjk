//! Reading 132, the lower lip sunk behind the upper lip. On a broken head the lower lip folds up behind the upper lip, so the skin under
//! the line between the lips falls straight back, and the upper lip looks pulled up and thin over a mouth with no lower lip.
//!
//! On each of three columns (x of -6, 0 and 6 mm), the middle profile gives the upper lip's crest (the front-most place from 0.5 to 8 mm
//! over the line between the lips) and the lower lip's front (the front-most place from 3 to 10 mm under the line). The value of a
//! column is how far the lower lip's front lies behind the upper lip's crest. Starting 3 mm under the line keeps the upper lip's overhang
//! out of the lower lip. A head's value is the mean over the columns that read. Our line is the lip paint's opening, and KOTOR's
//! is its own line between the lips (`lips_kotor.json`), so a head that sits further back or lower as a whole reads the same.
//!
//! A head's gap is its value less its KOTOR head's value: how much further its lower lip sinks. Reading 126 compares the two lips' crests
//! instead, and on a sunk lip it takes the upper lip's overhang under the line for the lower lip's crest. A head is off when its gap is
//! more than OFF (3 mm), and broken when it is more than BROKEN (5 mm).
//!
//! Usage: `r132_lowlip_sunk <label=build dir> ...`, env `OUT` (json).

#[path = "../lowlip_common/mod.rs"]
mod common;

use common::stats::{fixed, mean, median};
use common::{Frame, J, Lips, Opening, V3, ys};
use std::collections::HashMap;
use std::path::PathBuf;

const COLS: [f64; 3] = [-6.0, 0.0, 6.0];

fn env_f64(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// How far the lower lip's front (the front-most skin 3 to 10 mm under the line) lies behind the upper lip's crest, on one column's
/// profile.
fn sunk(z: &[f64], line: f64) -> Option<f64> {
    let within = |lo: f64, hi: f64| -> Vec<f64> {
        (0..common::YS_LEN).filter(|&i| ys(i) >= lo && ys(i) <= hi && !z[i].is_nan()).map(|i| z[i]).collect()
    };
    let crest = within(line + 0.5, line + 8.0).into_iter().fold(f64::NAN, f64::max);
    let under = within(line - 10.0, line - 3.0);
    (crest.is_finite() && under.len() >= 6).then(|| crest - under.iter().copied().fold(f64::NAN, f64::max))
}

fn head_value(z_of: impl Fn(f64) -> Vec<f64>, line: impl Fn(f64) -> f64) -> Option<f64> {
    let got: Vec<f64> = COLS.iter().filter_map(|&x| sunk(&z_of(x), line(x))).collect();
    (got.len() >= 2).then(|| mean(&got))
}

fn main() {
    let off = env_f64("OFF", 3.0);
    let broken = env_f64("BROKEN", 5.0);
    let frame = Frame::load();
    let opening = Opening::load();
    let lips = Lips::load();
    let ft = common::skin_triangles();
    let names: Vec<String> = common::heads().into_iter().filter(|h| lips.has(h)).collect();
    let kv = common::par_map(&names, |h| {
        let (v, f) = common::kotor_mesh(&frame, h);
        head_value(|x| common::profile(&v, &f, x), |x| lips.line(h, x))
    });
    let kotor: HashMap<String, Option<f64>> = names.iter().cloned().zip(kv).collect();
    let kvals: Vec<f64> = kotor.values().filter_map(|v| *v).collect();
    println!("KOTOR: lower lip's front {} mm behind the upper lip's crest at the median", fixed(median(&kvals), 1));
    let mut out: Vec<(String, J)> = vec![("kotor".into(), J::obj(names.iter().map(|h| (h.clone(), J::opt(kotor[h]))).collect()))];
    for arg in std::env::args().skip(1) {
        let (lab, dir) = arg.split_once('=').expect("label=build dir");
        let dir = PathBuf::from(dir);
        let vals = common::par_map(&names, |h| {
            let p: Vec<V3> = common::read_dir(&frame, &dir, h);
            head_value(|x| common::profile(&p, &ft, x), |x| opening.line(&p, x))
        });
        let (mut flags, mut bad, mut gaps) = (Vec::new(), Vec::new(), Vec::new());
        let mut heads_json = Vec::new();
        for (h, v) in names.iter().zip(&vals) {
            let gap = match (v, kotor[h]) {
                (Some(a), Some(b)) => Some(a - b),
                _ => None,
            };
            if let Some(g) = gap {
                gaps.push(g);
                let text = format!("{h} (lower lip sunk {} mm further than KOTOR's)", fixed(g, 1));
                if g > off {
                    flags.push(text.clone());
                }
                if g > broken {
                    bad.push(text);
                }
            }
            heads_json.push((h.clone(), J::obj(vec![("value", J::opt(*v)), ("gap", J::opt(gap))])));
        }
        println!("{lab}: lower lip sunk behind the upper lip, median gap to KOTOR {} mm", fixed(median(&gaps), 1));
        println!("  {} heads broken: {}", bad.len(), bad.join("; "));
        println!("  {} heads flagged: {}", flags.len(), flags.join("; "));
        out.push((lab.to_string(), J::obj(heads_json)));
    }
    if let Ok(path) = std::env::var("OUT")
        && !path.is_empty()
    {
        std::fs::write(&path, J::obj(out).render()).unwrap_or_else(|e| panic!("{path}: {e}"));
    }
}
