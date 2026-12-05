//! Reading 111, the ear turn: how far each of our ears turns toward the front. It gives the same numbers as `makehuman_test/skull3_earyaw.py`
//! of the mh-skull-2 worktree, in its mode for a build.
//!
//! Seen from the front, KOTOR's ears show only their edge, while ours show their bowl. The turn is the angle of the ear's plane against the
//! head's side, seen from above. A plane is fitted by least squares to the vertices of the ear's flap. The turn is the angle of the plane's
//! outward normal from straight sideways, positive toward the front.
//!
//! Usage: `r111_ear_turn <build dir> <out.json>`. KOTOR's own turns (the python script's `kotor` mode) are read once and kept in
//! `makehuman_test/skull3/yaw_kotor.json`, so they are not ported.

#[path = "../skull_top_common/mod.rs"]
mod common;

use common::*;
use nalgebra::{Matrix3, SymmetricEigen};
use std::path::{Path, PathBuf};

/// The angle (degrees) of the plane's outward normal from straight sideways, toward the front, for the side `sg` (+1 left, -1 right).
fn turn(p: &[P3], sg: f64) -> f64 {
    let n = p.len() as f64;
    let c = [p.iter().map(|q| q[0]).sum::<f64>() / n, p.iter().map(|q| q[1]).sum::<f64>() / n, p.iter().map(|q| q[2]).sum::<f64>() / n];
    let mut cov = Matrix3::<f64>::zeros();
    for q in p {
        let d = [q[0] - c[0], q[1] - c[1], q[2] - c[2]];
        for i in 0..3 {
            for j in 0..3 {
                cov[(i, j)] += d[i] * d[j];
            }
        }
    }
    let eig = SymmetricEigen::new(cov);
    let k = (0..3).min_by(|&a, &b| eig.eigenvalues[a].total_cmp(&eig.eigenvalues[b])).unwrap();
    let mut nrm = [eig.eigenvectors[(0, k)], eig.eigenvectors[(1, k)], eig.eigenvectors[(2, k)]];
    if nrm[0] * sg <= 0.0 {
        nrm = [-nrm[0], -nrm[1], -nrm[2]];
    }
    nrm[2].atan2(nrm[0].abs()).to_degrees()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    assert!(args.len() == 2, "usage: r111_ear_turn <build dir> <out.json>");
    let dir = PathBuf::from(&args[0]);
    let shared = Shared::load(false);
    let names: Vec<String> = heads().into_iter().filter(|h| Shared::has_build(&dir, h)).collect();
    let turns: Vec<[f64; 2]> = par_map(names.len(), |i| {
        let v = shared.build(&dir, &names[i]);
        let mut both = [0.0; 2];
        for (slot, sg) in [1.0, -1.0].into_iter().enumerate() {
            let inner = shared.flaps.iter().find(|f| f.iter().map(|&k| v[k][0]).sum::<f64>() / f.len() as f64 * sg > 0.0).expect("an ear flap on each side");
            let pts: Vec<P3> = inner.iter().map(|&k| v[k]).collect();
            both[slot] = turn(&pts, sg);
        }
        both
    });
    let obj = J::Obj(
        names
            .iter()
            .zip(&turns)
            .map(|(h, t)| (h.clone(), J::Obj(vec![("left".into(), J::Num(t[0])), ("right".into(), J::Num(t[1]))])))
            .collect(),
    );
    obj.save(Path::new(&args[1]));
    let all: Vec<f64> = turns.iter().flat_map(|t| t.iter().copied()).collect();
    let left: Vec<f64> = turns.iter().map(|t| t[0]).collect();
    let right: Vec<f64> = turns.iter().map(|t| t[1]).collect();
    let lo = all.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = all.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    println!(
        "{} heads; the ear turns toward the front by {:.1} degrees at the median (left {:.1}, right {:.1}; range {:.1} to {:.1})",
        names.len(),
        median(&all),
        median(&left),
        median(&right),
        lo,
        hi
    );
}
