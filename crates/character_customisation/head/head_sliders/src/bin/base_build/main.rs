//! The base-building command of the MakeHuman-only heads: from the shared base mesh and the free fits to the finished bases, in one
//! deterministic step. Running it twice gives byte-identical files. See `README.md` next to this file for every parameter.
//!
//! Usage: `base_build <out dir> [<params.json>]`. The parameters default to `params.json` next to this file, as built in.

mod eyes;
mod gate;
mod kbase;
mod mesh;
mod mouth;

use mesh::*;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
struct Gate {
    reference: String,
}

#[derive(Deserialize)]
struct Params {
    input: String,
    free_fits: String,
    corner: mouth::Params,
    average: kbase::Params,
    eyes: eyes::Params,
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

    let fr = Frame::new(m.eyes);
    // the corrections of the edge's targets, and each head's eye targets, which the solve (mhonly/scratch.py) reads
    let fix = eyes::corrections(&d, params.sex.keys(), &params.eyes);
    std::fs::write(out.join("eye_corrections.json"), serde_json::to_string(&fix).unwrap()).expect("eye_corrections.json");
    let et = eyes::all_targets(&m, &fr, &d, params.sex.keys(), &params.eyes, &fix);
    std::fs::write(out.join("eye_targets.json"), serde_json::to_string(&et).unwrap()).expect("eye_targets.json");
    let mut bases = BTreeMap::new();
    let mut before_eyes = BTreeMap::new();
    for k in ["m", "f"] {
        let names: Vec<&String> = params.sex.iter().filter(|(_, s)| s.as_str() == k).map(|(h, _)| h).collect();
        let fits: Vec<Vec<P3>> = names.iter().map(|h| f32s(&d.join(&params.free_fits).join(format!("{h}.bin"))).iter().map(|&v| v as f64).collect::<Vec<_>>().chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()).collect();
        let avg = kbase::base(&m, &shared, &fits, &params.average);
        let pre = mouth::clean(&m, &avg, &params.corner);
        println!("{k}: the average of {} fits", names.len());
        let (b, before, after) = eyes::step(&m, &fr, &d, &names, &pre, &params.eyes, &fix);
        println!("{k}: the eye step brings the opening and the eyeball to the sex's mean eye targets within {after:.2} mm (root mean square), from {before:.2} mm");
        let b = as_f32(&b);
        write_f32(&out.join(format!("start_{k}.bin")), &b);
        before_eyes.insert(k, as_f32(&pre));
        bases.insert(k, b);
    }
    let note = "the cleaned shared base (base.bin), and each sex's KOTOR-average base on it with its eye step (head_sliders base_build, params.json next to its code)";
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
    for (k, b) in &before_eyes {
        write_f32(&g.join(format!("start_{k}.bin")), b);
    }
    std::fs::write(g.join("sex").join("values.json"), serde_json::to_string(&serde_json::json!({ "sex": params.sex })).unwrap()).expect("values.json");
    let readings = std::env::var("READINGS").map(PathBuf::from).unwrap_or_else(|_| std::env::current_exe().unwrap().parent().unwrap().to_path_buf());
    let failed = gate::check(&readings, &d.join(&params.gate.reference), &g, &out.join("base.bin"));
    if !failed.is_empty() {
        for f in &failed {
            eprintln!("GATE FAILED: {f}");
        }
        std::process::exit(1);
    }
    println!("gates passed: readings 134, 135, 52, 133, 137 and 138 flag no head on the bare bases");
}
