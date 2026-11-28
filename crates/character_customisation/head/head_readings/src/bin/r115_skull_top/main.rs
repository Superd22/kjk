//! Reading 115, the height of the skull's top: our highest skin vertex minus KOTOR's highest, on the bald reference where KOTOR has one. It
//! gives the same numbers as `compare_catalog/readings/skull_top.py`.
//!
//! A person sees a head whose top sits higher or lower than KOTOR's. The reading takes only the highest point, so it cannot see the dome's
//! shape. Our hidden vertices do not count.
//!
//! Usage: `r115_skull_top <label=build dir> ...`, with the env `MARK` (mm either way, 5) and `OUT` (json).

#[path = "../skull_top_common/mod.rs"]
mod common;

use common::*;
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mark: f64 = std::env::var("MARK").map_or(5.0, |v| v.parse().expect("MARK"));
    let shared = Shared::load(false);
    let names = heads();
    let kotor: Vec<f64> = par_map(names.len(), |i| shared.kotor_surface(&names[i]).0.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max));
    let mut out = vec![("kotor".to_string(), J::Obj(names.iter().zip(&kotor).map(|(h, &k)| (h.clone(), J::Num(k))).collect()))];
    for (label, dir) in sources(&args) {
        let t: Vec<f64> = par_map(names.len(), |i| {
            let v = shared.build(&dir, &names[i]);
            let top = v.iter().zip(&shared.hidden).filter(|(_, h)| !**h).map(|(p, _)| p[1]).fold(f64::NEG_INFINITY, f64::max);
            top - kotor[i]
        });
        let mut off: Vec<(f64, &String)> = t.iter().copied().zip(&names).filter(|(v, _)| v.abs() > mark).collect();
        off.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
        println!("{label}: skull top median {:+.1} mm, over {} mm either way on {} heads", median(&t), general(mark), off.len());
        let said: Vec<String> = off.iter().map(|(v, h)| format!("{h} ({} by {:.1} mm)", if *v > 0.0 { "higher" } else { "lower" }, v.abs())).collect();
        println!("heads flagged: {}", said.join("; "));
        out.push((label, J::Obj(names.iter().zip(&t).map(|(h, &v)| (h.clone(), J::Num(v))).collect())));
    }
    if let Ok(path) = std::env::var("OUT") {
        J::Obj(out).save(Path::new(&path));
    }
}
