//! The gates on the bare bases. The command writes two builds of the 57 heads: `shared`, where every head is the cleaned shared base,
//! and `sex`, where every head is its sex's KOTOR-average base. It runs six readings of the scorecard on them, as the Rust binaries of
//! `head_readings`, and fails if any of them flags a head:
//! - reading 134, folded skin at the mouth corners, on both builds;
//! - reading 135, the pocket at the mouth corners, on both builds;
//! - reading 52, the slit at rest, on both builds, against the reference build (viewer 2's own scorecard set);
//! - reading 133, crumpled skin round the mouth, on `sex`, read as the change from the cleaned shared base. On `shared` that change is
//!   zero, so it would read nothing.
//! - reading 137, crumpled skin round the eyes, on `sex`, read as the change from each sex's base before the eye step (`start_m.bin`
//!   and `start_f.bin` in the gate folder), so it reads the eye step alone.
//! - reading 138, the eyeball through the skin, on `sex`.

use std::path::Path;
use std::process::Command;

/// Starts one reading, writing to its `OUT` file.
fn start(bin: &Path, args: &[String], envs: &[(&str, &Path)], out: &Path) -> std::process::Output {
    let mut c = Command::new(bin);
    c.args(args).env("OUT", out);
    for (k, v) in envs {
        c.env(k, v);
    }
    c.output().unwrap_or_else(|e| panic!("{}: {e}", bin.display()))
}

/// Prints a finished reading's printout and returns the heads it flags, read from its `OUT` file.
fn flagged(bin: &Path, o: &std::process::Output, out: &Path) -> Vec<(String, Vec<String>)> {
    print!("{}", String::from_utf8_lossy(&o.stdout));
    assert!(o.status.success(), "{} failed: {}", bin.display(), String::from_utf8_lossy(&o.stderr));
    let j: serde_json::Value = serde_json::from_slice(&std::fs::read(out).expect("reading output")).expect("reading output");
    let flagged = j.get("flagged").unwrap_or(&j);
    flagged.as_object().expect("flagged").iter().map(|(k, v)| (k.clone(), v.as_array().unwrap().iter().map(|h| h.as_str().unwrap().to_string()).collect())).collect()
}

/// Runs the gates and returns what failed, one line per reading and build.
pub fn check(readings: &Path, reference: &Path, dir: &Path, shared_base: &Path) -> Vec<String> {
    let lab = |n: &str| format!("{n}={}", dir.join(n).display());
    let mut failed = Vec::new();
    let runs: [(&str, &str, Vec<String>, Vec<(&str, &Path)>); 6] = [
        ("134", "r134_corner_fold", vec![lab("shared"), lab("sex")], vec![]),
        ("135", "r135_corner_pocket", vec![lab("shared"), lab("sex")], vec![]),
        ("52", "r52_mouth_slit", vec![reference.display().to_string(), lab("shared"), lab("sex")], vec![]),
        ("133", "r133_lip_crumple", vec![lab("sex")], vec![("BASE", shared_base)]),
        ("137", "r137_eye_crumple", vec![lab("sex")], vec![("SEXBASE", dir)]),
        ("138", "r138_eye_inside", vec![lab("sex")], vec![]),
    ];
    // the readings run side by side, each into its own file, and their printouts follow in this order
    let outputs: Vec<std::process::Output> = std::thread::scope(|sc| {
        let jobs: Vec<_> = runs.iter().map(|(n, bin, args, envs)| sc.spawn(move || start(&readings.join(bin), args, envs, &dir.join(format!("r{n}.json"))))).collect();
        jobs.into_iter().map(|j| j.join().expect("reading thread")).collect()
    });
    for ((n, bin, _, _), o) in runs.iter().zip(&outputs) {
        for (set, heads) in flagged(&readings.join(bin), o, &dir.join(format!("r{n}.json"))) {
            if !heads.is_empty() {
                failed.push(format!("reading {n} flags {} heads of the {set} build: {}", heads.len(), heads.join(", ")));
            }
        }
    }
    failed
}

/// The gate on single sliders: every slider of `files` at each end of its range must move the two lips' edges near the mouth corners
/// together, within `split_mm` of each other (`moves::split`, over the pairs of vertices that face each other across the slit). A file
/// is read from `out/sliders/` when the command changed it, and from `sliders` otherwise. Returns one line per slider end that fails.
///
/// Readings 134 and 135 on single sliders are not the gate. At full value, a slider that juts the lower lip or the chin out hides the
/// corner from the reading's 35-degree view, and the narrow gap left there counts as a pocket or a fold. No change to the movements
/// near the corners moves those readings.
pub fn sliders(m: &crate::mesh::Mesh, pairs: &[(usize, usize, f64)], sliders: &Path, out: &Path, files: &[String], split_mm: f64) -> Vec<String> {
    let mut failed = Vec::new();
    let (mut n, mut worst) = (0, 0.0f64);
    for f in files {
        let own = out.join("sliders").join(f);
        for s in crate::sliders::load(&crate::sliders::read(&if own.exists() { own } else { sliders.join(f) }), &crate::sliders::prefix(f)) {
            for (value, mv, k) in [(s.high, &s.up, s.high.abs()), (s.low, s.dn.as_ref().unwrap_or(&s.up), s.low.abs())] {
                if value == 0.0 {
                    continue;
                }
                n += 1;
                let d = crate::moves::split(m, pairs, mv) * k;
                worst = worst.max(d);
                if d > split_mm {
                    failed.push(format!("{} at {value:+}: the lips move {d:.2} mm apart near a corner", s.key));
                }
            }
        }
    }
    println!("single sliders: {n} slider ends; the lips move at most {worst:.2} mm apart near the corners");
    failed
}
