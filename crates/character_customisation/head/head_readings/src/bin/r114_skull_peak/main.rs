//! Reading 114, the peak at the top of the skull: how far the top of the dome stands above a smooth bowl fitted to the dome below it. It gives
//! the same numbers as `makehuman_test/skull_peak.py` of the head-fold-1127 worktree.
//!
//! A person sees a head whose top comes to a point, from the front or the side, where KOTOR's dome is round. The skin is sampled every 1.5 mm
//! over its triangles in the head frame (mm). A quadratic height y = f(x, z) is fitted to the samples from 6 to 25 mm under the highest
//! sample. The peak is the largest height of the samples above that bowl, over the top 6 mm. A round dome continues the bowl and reads near 0.
//! KOTOR is read the same way, on its bald reference where it has one.
//!
//! Usage: `r114_skull_peak <out.json> <label=build dir> ...`, with the env `MARK` (mm over KOTOR's own peak, 1.5).
//! The python script's first argument, the folder of its scripts, is not needed and is left out.

#[path = "../skull_top_common/mod.rs"]
mod common;

use common::*;
use nalgebra::{DMatrix, DVector};
use std::path::Path;

const BAND: (f64, f64) = (6.0, 25.0);

fn row(q: &P3) -> [f64; 6] {
    [1.0, q[0], q[2], q[0] * q[0], q[0] * q[2], q[2] * q[2]]
}

/// The peak (mm) and where it is (rounded to 0.1 mm).
fn peak(v: &[P3], t: &[[usize; 3]]) -> (f64, [f64; 3]) {
    let p = sample(v, t, 1.5);
    let top = p.iter().map(|q| q[1]).fold(f64::NEG_INFINITY, f64::max);
    let ring: Vec<&P3> = p.iter().filter(|q| (BAND.0..=BAND.1).contains(&(top - q[1]))).collect();
    let cap: Vec<&P3> = p.iter().filter(|q| top - q[1] < BAND.0).collect();
    let a = DMatrix::from_fn(ring.len(), 6, |i, j| row(ring[i])[j]);
    let y = DVector::from_fn(ring.len(), |i, _| ring[i][1]);
    // numpy's lstsq cuts the singular values under eps times the larger side of the matrix, times the largest one
    let svd = a.svd(true, true);
    let cut = f64::EPSILON * ring.len().max(6) as f64 * svd.singular_values.max();
    let c = svd.solve(&y, cut).expect("least squares");
    let mut best = (f64::NEG_INFINITY, 0usize);
    for (k, q) in cap.iter().enumerate() {
        let r = q[1] - row(q).iter().zip(c.iter()).map(|(a, b)| a * b).sum::<f64>();
        if r > best.0 {
            best = (r, k);
        }
    }
    let at = cap[best.1];
    let one = |x: f64| format!("{x:.1}").parse::<f64>().unwrap();
    (best.0, [one(at[0]), one(at[1]), one(at[2])])
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mark: f64 = std::env::var("MARK").map_or(1.5, |v| v.parse().expect("MARK"));
    let shared = Shared::load(true);
    let names = heads();
    let visible = shared.visible();
    let kotor: Vec<(f64, [f64; 3])> = par_map(names.len(), |i| {
        let (v, t) = shared.kotor_surface(&names[i]);
        peak(&v, &t)
    });
    let as_json = |r: &[(f64, [f64; 3])]| J::Obj(names.iter().zip(r).map(|(h, (p, at))| (h.clone(), J::Arr(vec![J::Num(*p), J::Arr(at.iter().map(|&x| J::Num(x)).collect())]))).collect());
    let mut out = vec![("kotor".to_string(), as_json(&kotor))];
    let mut sets = Vec::new();
    for (label, dir) in sources(&args[1..]) {
        let r = par_map(names.len(), |i| peak(&shared.build(&dir, &names[i]), &visible));
        out.push((label.clone(), as_json(&r)));
        sets.push((label, r));
    }
    J::Obj(out).save(Path::new(&args[0]));
    let k: Vec<f64> = kotor.iter().map(|r| r.0).collect();
    println!("kotor: peak median {:.2} mm, max {:.2}", median(&k), k.iter().copied().fold(f64::NEG_INFINITY, f64::max));
    for (label, r) in &sets {
        let mut bad: Vec<(f64, &String, f64)> = (0..names.len()).filter(|&i| r[i].0 > kotor[i].0 + mark).map(|i| (r[i].0, &names[i], kotor[i].0)).collect();
        bad.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| b.1.cmp(a.1)));
        let p: Vec<f64> = r.iter().map(|x| x.0).collect();
        let said: Vec<String> = bad.iter().map(|(p, h, k)| format!("{h} ({p:.1} mm against KOTOR's {k:.1})")).collect();
        println!("{label}: peak median {:.2} mm; heads flagged: {}", median(&p), said.join("; "));
    }
}
