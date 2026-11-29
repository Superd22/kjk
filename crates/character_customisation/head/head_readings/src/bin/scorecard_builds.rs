//! The scorecard's builds of a set, read from the set's own files with no browser. It writes what `read57.mjs` read from a viewer 2 page:
//! - `<out>/builds/<head>.bin`: the head as the page builds it, its ear flaps filled in (float32, metres, 4,750 vertices);
//! - `<out>/builds/<head>.full.bin`, `full_tris.bin` and `full_parents.bin`: the head with the finer triangles below the lower lids. Their
//!   new vertices sit at fixed weights of their three parents, as `shots-2026-11-28/crumple/full.py` places them for the from-scratch
//!   heads: the triangles and parents are those of the reference builds (the page's own read of the set `mho2-zs`), and each new vertex's
//!   weights are fitted by least squares to three of its heads;
//! - `<out>/eyes/<head>.json`: the two eyeballs' centres and radii and the points of the pushed eyeball mesh, as the page draws them.
//!
//! Usage: `scorecard_builds <out dir> [set] [--root <served folder>] [--reference <builds dir>]`. Without a set, the SET that the served
//! sliders.js names. Every head is written again, so the builds always match the set's files.
//! `--raw` writes the heads as the solve wrote them, without the page's filled ear flaps, as full.py built from a set's own files.
//! `scorecard_builds <out dir> --from-builds <builds dir>` writes only the full builds, from the 4,750-vertex builds of another folder
//! (for example the page's own builds of today's heads), to compare the fixed weights with the page's own finer triangles.

use head_readings::viewer2::{Kit, ROOT, f32s, u32s};
use nalgebra::{DMatrix, DVector};
use std::path::{Path, PathBuf};
use std::time::Instant;

const REFERENCE: &str = ".claude/tools/likeness-fit-data/catalog/_scorecard/mho2-zs/builds";
// the heads full.py fits the weights to
const FIT: [&str; 3] = ["pfhb04", "comm_a_m", "p_bastilah"];

fn floats(path: &Path) -> Vec<f64> {
    f32s(&std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).into_iter().map(f64::from).collect()
}

/// Each new vertex's weights on its three parents, and the largest miss of the fit on the three heads, in metres.
fn weights(reference: &Path, parents: &[[usize; 3]]) -> (Vec<[f64; 3]>, f64) {
    let heads: Vec<(Vec<f64>, Vec<f64>)> = FIT
        .iter()
        .map(|h| {
            let b = floats(&reference.join(format!("{h}.bin")));
            let f = floats(&reference.join(format!("{h}.full.bin")));
            let n = b.len();
            (b, f[n..].to_vec())
        })
        .collect();
    let mut w = Vec::with_capacity(parents.len());
    let mut miss = 0.0f64;
    for (k, p) in parents.iter().enumerate() {
        let m = DMatrix::from_fn(3 * FIT.len(), 3, |row, col| {
            let (h, c) = (row / 3, row % 3);
            heads[h].0[3 * p[col] + c]
        });
        let y = DVector::from_fn(3 * FIT.len(), |row, _| heads[row / 3].1[3 * k + row % 3]);
        let x = m.clone().svd(true, true).solve(&y, 1e-18).expect("least squares");
        miss = miss.max((m * &x - y).amax());
        w.push([x[0], x[1], x[2]]);
    }
    (w, miss)
}

fn main() {
    let t0 = Instant::now();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut root = PathBuf::from(ROOT);
    let mut reference = PathBuf::from(std::env::var("HOME").unwrap()).join(REFERENCE);
    let (mut out, mut set, mut from, mut raw) = (None, None, None::<PathBuf>, false);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => {
                root = PathBuf::from(&args[i + 1]);
                i += 1;
            }
            "--raw" => raw = true,
            "--from-builds" => {
                from = Some(PathBuf::from(&args[i + 1]));
                i += 1;
            }
            "--reference" => {
                reference = PathBuf::from(&args[i + 1]);
                i += 1;
            }
            a if out.is_none() => out = Some(PathBuf::from(a)),
            a => set = Some(a.to_string()),
        }
        i += 1;
    }
    let out = out.expect("usage: scorecard_builds <out dir> [set] [--root <served folder>] [--reference <builds dir>]");
    let (bdir, edir) = (out.join("builds"), out.join("eyes"));
    std::fs::create_dir_all(&bdir).unwrap();
    std::fs::create_dir_all(&edir).unwrap();
    let tris = std::fs::read(reference.join("full_tris.bin")).expect("the reference's full_tris.bin");
    let pbytes = std::fs::read(reference.join("full_parents.bin")).expect("the reference's full_parents.bin");
    let parents: Vec<[usize; 3]> = u32s(&pbytes).as_chunks::<3>().0.iter().map(|c| [c[0] as usize, c[1] as usize, c[2] as usize]).collect();
    let (w, miss) = weights(&reference, &parents);
    std::fs::write(bdir.join("full_tris.bin"), &tris).unwrap();
    std::fs::write(bdir.join("full_parents.bin"), &pbytes).unwrap();
    let full_of = |b: &[f32]| -> Vec<u8> {
        // full.py: the build as float64, the new vertices as the weighted sum of their parents, all written as float32
        let mut full: Vec<u8> = b.iter().flat_map(|x| x.to_le_bytes()).collect();
        for (p, wk) in parents.iter().zip(&w) {
            for c in 0..3 {
                let x: f64 = (0..3).map(|j| f64::from(b[3 * p[j] + c]) * wk[j]).sum();
                full.extend_from_slice(&(x as f32).to_le_bytes());
            }
        }
        full
    };
    if let Some(from) = from {
        let mut n = 0;
        for e in std::fs::read_dir(&from).unwrap().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let Some(h) = name.strip_suffix(".bin").filter(|h| !h.ends_with(".full") && !h.starts_with("full_")) else { continue };
            let b = f32s(&std::fs::read(e.path()).unwrap());
            std::fs::write(bdir.join(&name), std::fs::read(e.path()).unwrap()).unwrap();
            std::fs::write(bdir.join(format!("{h}.full.bin")), full_of(&b)).unwrap();
            n += 1;
        }
        println!("{n} heads' full builds from {} written to {}; the weights miss the reference by up to {:.4} mm", from.display(), out.display(), miss * 1000.0);
        return;
    }
    let kit = Kit::load(&root, set.as_deref());
    let names = kit.names();
    for h in &names {
        let b: Vec<f32> = if raw { kit.raw(h).iter().map(|x| *x as f32).collect() } else { kit.build(h) };
        let full = full_of(&b);
        std::fs::write(bdir.join(format!("{h}.bin")), &full[..4 * b.len()]).unwrap();
        std::fs::write(bdir.join(format!("{h}.full.bin")), &full).unwrap();
        let balls: Vec<serde_json::Value> =
            kit.balls(&b).iter().map(|(c, r)| serde_json::json!({"c": c, "r": r})).collect();
        let eye: Vec<f64> = kit.eyeball_points(h, &b).into_iter().map(f64::from).collect();
        std::fs::write(edir.join(format!("{h}.json")), serde_json::to_string(&serde_json::json!({"balls": balls, "eye": eye})).unwrap()).unwrap();
    }
    println!(
        "{} heads of {} (bases {}) written to {} in {:.1} s; the finer triangles' weights miss the reference by up to {:.4} mm",
        names.len(),
        kit.set,
        kit.bases,
        out.display(),
        t0.elapsed().as_secs_f64(),
        miss * 1000.0
    );
}
