//! The base-building command of the MakeHuman-only heads: from the shared base mesh and the free fits to the finished bases, in one
//! deterministic step. Running it twice gives byte-identical files. See `README.md` next to this file for every parameter.
//!
//! Usage: `base_build <out dir> [<params.json>]`. The parameters default to `params.json` next to this file, as built in.

mod gate;
mod kbase;
mod mesh;
mod mouth;
mod moves;
mod nose;
mod sliders;

use mesh::*;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
struct Gate {
    reference: String,
    sliders: Vec<String>,
}

#[derive(Deserialize)]
struct Params {
    input: String,
    free_fits: String,
    corner: mouth::Params,
    average: kbase::Params,
    sliders: String,
    moves: moves::Params,
    nose: nose::Params,
    gate: Gate,
    sex: BTreeMap<String, String>,
}

fn data() -> PathBuf {
    std::env::var("LIKENESS_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").expect("HOME")).join(".claude/tools/likeness-fit-data"))
}

fn write_f32(path: &Path, p: &[P3]) {
    let b: Vec<u8> = p.iter().flat_map(|q| q.iter().flat_map(|&v| (v as f32).to_le_bytes())).collect();
    std::fs::write(path, b).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

fn write_f64(path: &Path, p: &[P3]) {
    let b: Vec<u8> = p.iter().flat_map(|q| q.iter().flat_map(|&v| v.to_le_bytes())).collect();
    std::fs::write(path, b).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

/// A mesh as written to a float32 file and read back, so the gates read exactly what the solve will start from.
fn as_f32(p: &[P3]) -> Vec<P3> {
    p.iter().map(|q| q.map(|v| v as f32 as f64)).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = PathBuf::from(args.first().expect("usage: base_build <out dir> [<params.json>]"));
    let params: Params = match args.get(1) {
        Some(p) => serde_json::from_slice(&read_bytes(Path::new(p))).expect("params"),
        None => serde_json::from_str(include_str!("params.json")).expect("params.json"),
    };
    let d = data();
    let m = Mesh::load(&d.join(&params.input));
    std::fs::create_dir_all(&out).expect("out dir");

    let shared = mouth::clean(&m, &m.base, &params.corner);
    write_f64(&out.join("base.bin"), &shared);
    let moved = m.base.iter().zip(&shared).filter(|(a, b)| a != b).count();
    println!("shared base: {moved} of {} vertices moved by the clean-up of the mouth corners", m.base.len());

    let blend = moves::blend(&m, &shared, &params.moves);
    for f in &params.moves.files {
        let d_root = &d;
        let (d, n) = moves::file(&m, &blend, sliders::read(&d_root.join(&params.sliders).join(f)), params.moves.rounds);
        if n > 0 {
            let path = out.join("sliders").join(f);
            std::fs::create_dir_all(path.parent().unwrap()).expect("sliders dir");
            std::fs::write(&path, serde_json::to_string(&d).unwrap()).expect("slider file");
        }
        println!("{f}: {n} movements changed at the mouth corners");
        if std::env::var("DIAG").is_ok() {
            let pr = moves::pairs(&m, &shared, &blend);
            let old = sliders::load(&sliders::read(&d_root.join(&params.sliders).join(f)), &sliders::prefix(f));
            let new = sliders::load(&d, &sliders::prefix(f));
            for (a, b) in old.iter().zip(&new) {
                let (s0, s1) = (moves::split(&m, &pr, &a.up), moves::split(&m, &pr, &b.up));
                let (t0, t1) = a.dn.as_ref().zip(b.dn.as_ref()).map_or((0.0, 0.0), |(x, y)| (moves::split(&m, &pr, x), moves::split(&m, &pr, y)));
                if s0.max(t0) > 0.05 {
                    println!("  {} ({} pairs): split at +1 {s0:.2} -> {s1:.2} mm, at -1 {t0:.2} -> {t1:.2} mm", a.key, pr.len());
                }
            }
        }
    }

    let mut bases = BTreeMap::new();
    for k in ["m", "f"] {
        let names: Vec<&String> = params.sex.iter().filter(|(_, s)| s.as_str() == k).map(|(h, _)| h).collect();
        let fits: Vec<Vec<P3>> = names.iter().map(|h| f32s(&d.join(&params.free_fits).join(format!("{h}.bin"))).iter().map(|&v| v as f64).collect::<Vec<_>>().chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()).collect();
        let avg = kbase::base(&m, &shared, &fits, &params.average);
        let b = as_f32(&nose::soften(&m, &mouth::clean(&m, &avg, &params.corner), &params.nose));
        write_f32(&out.join(format!("start_{k}.bin")), &b);
        println!("{k}: the average of {} fits", names.len());
        bases.insert(k, b);
    }
    let note = "the cleaned shared base (base.bin), and each sex's KOTOR-average base on it (head_sliders base_build, params.json next to its code)";
    let meta = serde_json::json!({ "note": note, "sex": params.sex, "values": {} });
    std::fs::write(out.join("mhonly.json"), serde_json::to_string(&meta).unwrap()).expect("mhonly.json");

    let g = out.join("_gate");
    for (set, pick) in [("shared", None), ("sex", Some(&bases))] {
        std::fs::create_dir_all(g.join(set)).expect("gate dir");
        for (h, s) in &params.sex {
            let p = pick.map_or_else(|| as_f32(&shared), |b| b[s.as_str()].clone());
            write_f32(&g.join(set).join(format!("{h}.bin")), &p);
        }
    }
    let readings = std::env::var("READINGS").map(PathBuf::from).unwrap_or_else(|_| std::env::current_exe().unwrap().parent().unwrap().to_path_buf());
    let mut failed = gate::check(&readings, &d.join(&params.gate.reference), &g, &out.join("base.bin"));
    failed.extend(gate::sliders(&readings, &d.join(&params.sliders), &out, &params.gate.sliders, &params.sex, &bases, &g.join("sliders")));
    if !failed.is_empty() {
        for f in &failed {
            eprintln!("GATE FAILED: {f}");
        }
        std::process::exit(1);
    }
    println!("gates passed: readings 134, 135, 52 and 133 flag no head on the bare bases, and readings 134 and 135 flag no slider at either end of its range");
}
