//! The gates on the bare bases. The command writes two builds of the 57 heads: `shared`, where every head is the cleaned shared base,
//! and `sex`, where every head is its sex's KOTOR-average base. It runs four readings of the scorecard on them, as the Rust binaries of
//! `head_readings`, and fails if any of them flags a head:
//! - reading 134, folded skin at the mouth corners, on both builds;
//! - reading 135, the pocket at the mouth corners, on both builds;
//! - reading 52, the slit at rest, on both builds, against the reference build (viewer 2's own scorecard set);
//! - reading 133, crumpled skin round the mouth, on `sex`, read as the change from the cleaned shared base. On `shared` that change is
//!   zero, so it would read nothing.

use crate::mesh::P3;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

/// Runs one reading and returns the heads it flags, read from its `OUT` file.
fn run(bin: &Path, args: &[String], envs: &[(&str, &Path)], out: &Path) -> Vec<(String, Vec<String>)> {
    let mut c = Command::new(bin);
    c.args(args).env("OUT", out);
    for (k, v) in envs {
        c.env(k, v);
    }
    let o = c.output().unwrap_or_else(|e| panic!("{}: {e}", bin.display()));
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
    let runs: [(&str, &str, Vec<String>, Vec<(&str, &Path)>); 4] = [
        ("134", "r134_corner_fold", vec![lab("shared"), lab("sex")], vec![]),
        ("135", "r135_corner_pocket", vec![lab("shared"), lab("sex")], vec![]),
        ("52", "r52_mouth_slit", vec![reference.display().to_string(), lab("shared"), lab("sex")], vec![]),
        ("133", "r133_lip_crumple", vec![lab("sex")], vec![("BASE", shared_base)]),
    ];
    for (n, bin, args, envs) in runs {
        for (set, heads) in run(&readings.join(bin), &args, &envs, &dir.join(format!("r{n}.json"))) {
            if !heads.is_empty() {
                failed.push(format!("reading {n} flags {} heads of the {set} build: {}", heads.len(), heads.join(", ")));
            }
        }
    }
    failed
}

/// The gate on single sliders: every slider of `files` at each end of its range, on each sex's base, must pass readings 134 and 135.
/// A file is read from `out/sliders/` when the command changed it, and from `sliders` otherwise. Returns one line per flagged slider end.
pub fn sliders(readings: &Path, sliders: &Path, out: &Path, files: &[String], sex: &BTreeMap<String, String>, bases: &BTreeMap<&str, Vec<P3>>, dir: &Path) -> Vec<String> {
    let mut sl = Vec::new();
    for f in files {
        let own = out.join("sliders").join(f);
        sl.extend(crate::sliders::load(&crate::sliders::read(&if own.exists() { own } else { sliders.join(f) }), &crate::sliders::prefix(f)));
    }
    let heads: Vec<String> = sex.keys().cloned().collect();
    let mut meshes = Vec::new();
    for (k, b) in bases {
        meshes.extend(crate::sliders::ends(&sl, b).into_iter().map(|(n, p)| (format!("{n} on the {k} base"), p)));
    }
    let r = crate::sliders::probe(readings, &heads, &meshes, dir);
    let mut failed = Vec::new();
    let (mut w134, mut w135) = (0.0f64, 0.0f64);
    for ((n, _), &(a, b)) in meshes.iter().zip(&r) {
        w134 = w134.max(a);
        w135 = w135.max(b);
        if a > 0.5 || b > 0.5 {
            failed.push(format!("{n}: reading 134 reads {a:.2} mm and reading 135 {b:.2} mm²"));
        }
    }
    println!("single sliders: {} slider ends; the largest reading 134 is {w134:.2} mm and the largest reading 135 {w135:.2} mm²", meshes.len());
    failed
}

