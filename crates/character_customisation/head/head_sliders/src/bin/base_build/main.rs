//! The base-building command of the MakeHuman-only heads: from the shared base mesh and the free fits to the finished bases, in one
//! deterministic step. Running it twice gives byte-identical files. See `README.md` next to this file for every parameter.
//!
//! Usage: `base_build <out dir> [<params.json>]`. The parameters default to `params.json` next to this file, as built in.

mod eyes;
mod gate;
mod kbase;
mod mesh;
mod mouth;
mod moves;
mod nose;
mod opening;
#[allow(dead_code)]
mod sliders;
mod slit;

use mesh::*;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
struct Gate {
    reference: String,
    sliders: Vec<String>,
    split_mm: f64,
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
    slit: slit::Params,
    separate: slit::Separate,
    eyes: eyes::Params,
    /// The eye opening's own sliders, or none.
    #[serde(default)]
    opening: Option<opening::Params>,
    gate: Gate,
    sex: BTreeMap<String, String>,
    /// Heads that the eye step's mean targets leave out, though they keep their eye targets for the solve: Admiral's eyes are a known
    /// bad case. The averages of the free fits keep every head: without Admiral, the male base's mouth corners fold (reading 134).
    #[serde(default)]
    not_learned: Vec<String>,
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

    // The later steps read the cleaned shared base before its lips are moved apart: the average's change and the sliders' weights at
    // the mouth are taken from it. Only the written base has its lips apart.
    let shared = mouth::clean(&m, &m.base, &params.corner);
    let (written, apart) = slit::separate(&m, &shared, &params.separate);
    println!("shared base: the lips moved {apart:.2} mm apart inside the slit, so that they do not pass through each other");
    write_f64(&out.join("base.bin"), &written);
    let moved = m.base.iter().zip(&written).filter(|(a, b)| a != b).count();
    println!("shared base: {moved} of {} vertices moved by the clean-up of the mouth corners and the lips' separation", m.base.len());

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

    let nose_file = "nose/sliders_nb2.json";
    let path = out.join("sliders").join(nose_file);
    let mut d_nose = if path.exists() { serde_json::from_slice(&read_bytes(&path)).expect("nose sliders") } else { sliders::read(&d.join(&params.sliders).join(nose_file)) };
    d_nose["sliders"].as_array_mut().expect("sliders").push(nose::roundness(&m, &shared, &params.nose));
    std::fs::create_dir_all(path.parent().unwrap()).expect("sliders dir");
    std::fs::write(&path, serde_json::to_string(&d_nose).unwrap()).expect("slider file");
    println!("{nose_file}: \"{}\" added", params.nose.roundness.name);

    let fr = Frame::new(m.eyes);
    // the corrections of the edge's targets, and each head's eye targets, which the solve (mhonly/scratch.py) reads
    let fix = eyes::corrections(&d, params.sex.keys(), &params.eyes);
    std::fs::write(out.join("eye_corrections.json"), serde_json::to_string(&fix).unwrap()).expect("eye_corrections.json");
    let exc = eyes::exceptions(&d, &params.eyes);
    let et = eyes::all_targets(&m, &fr, &d, params.sex.keys(), &params.eyes, &fix, &exc);
    std::fs::write(out.join("eye_targets.json"), serde_json::to_string(&et).unwrap()).expect("eye_targets.json");
    let mut bases = BTreeMap::new();
    let mut before_eyes = BTreeMap::new();
    for k in ["m", "f"] {
        let names: Vec<&String> = params.sex.iter().filter(|(_, s)| s.as_str() == k).map(|(h, _)| h).collect();
        let eye_names: Vec<&String> = names.iter().copied().filter(|h| !params.not_learned.contains(h) && exc["not_learned"].get(h.as_str()).is_none() && exc["inner_corner_broken"].get(h.as_str()).is_none()).collect();
        let fits: Vec<Vec<P3>> = names.iter().map(|h| f32s(&d.join(&params.free_fits).join(format!("{h}.bin"))).iter().map(|&v| v as f64).collect::<Vec<_>>().chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()).collect();
        let avg = kbase::base(&m, &shared, &fits, &params.average);
        let b = if params.slit.after_corners {
            slit::restore(&m, &shared, &mouth::clean(&m, &avg, &params.corner), &params.slit)
        } else {
            mouth::clean(&m, &slit::restore(&m, &shared, &avg, &params.slit), &params.corner)
        };
        // the shared base's lift, then whatever more this base needs
        let b: Vec<P3> = b.iter().zip(written.iter().zip(&shared)).map(|(p, (w, s))| add(*p, sub(*w, *s))).collect();
        let (b, apart) = slit::separate(&m, &b, &params.separate);
        println!("{k}: the shared base's separation, then the lips moved {apart:.2} mm more apart inside the slit");
        let pre = nose::soften(&m, &b, &params.nose);
        println!("{k}: the average of {} fits", names.len());
        let (b, before, after) = eyes::step(&m, &fr, &d, &eye_names, &pre, &params.eyes, &fix);
        println!("{k}: the eye step brings the opening and the eyeball to the sex's mean eye targets within {after:.2} mm (root mean square), from {before:.2} mm");
        let b = as_f32(&b);
        write_f32(&out.join(format!("start_{k}.bin")), &b);
        before_eyes.insert(k, as_f32(&pre));
        bases.insert(k, b);
    }
    if let Some(size) = &params.eyes.size {
        let file = "eyes/sliders_eyeball.json";
        let path = out.join("sliders").join(file);
        std::fs::create_dir_all(path.parent().unwrap()).expect("sliders dir");
        let lids = eyes::json(&d.join(&params.eyes.lids));
        std::fs::write(&path, serde_json::to_string(&eyes::size_sliders(&lids, &bases["m"], &bases["f"], size, &fr)).unwrap()).expect("slider file");
        println!("{file}: the eyeball size sliders");
    }
    if let Some(op) = &params.opening {
        let file = "eyes/sliders_eye_opening.json";
        let path = out.join("sliders").join(file);
        std::fs::create_dir_all(path.parent().unwrap()).expect("sliders dir");
        let lids = eyes::json(&d.join(&params.eyes.lids));
        std::fs::write(&path, serde_json::to_string(&opening::sliders(&m, &fr, &lids, &bases["m"], &bases["f"], op)).unwrap()).expect("slider file");
        println!("{file}: the eye opening's sliders");
    }
    let note = "the cleaned shared base (base.bin), and each sex's KOTOR-average base on it with its eye step (head_sliders base_build, params.json next to its code)";
    let meta = serde_json::json!({ "note": note, "sex": params.sex, "values": {} });
    std::fs::write(out.join("mhonly.json"), serde_json::to_string(&meta).unwrap()).expect("mhonly.json");

    let g = out.join("_gate");
    for (set, pick) in [("shared", None), ("sex", Some(&bases))] {
        std::fs::create_dir_all(g.join(set)).expect("gate dir");
        for (h, s) in &params.sex {
            let p = pick.map_or_else(|| as_f32(&written), |b| b[s.as_str()].clone());
            write_f32(&g.join(set).join(format!("{h}.bin")), &p);
        }
    }
    for (k, b) in &before_eyes {
        write_f32(&g.join(format!("start_{k}.bin")), b);
    }
    std::fs::write(g.join("sex").join("values.json"), serde_json::to_string(&serde_json::json!({ "sex": params.sex })).unwrap()).expect("values.json");
    let readings = std::env::var("READINGS").map(PathBuf::from).unwrap_or_else(|_| std::env::current_exe().unwrap().parent().unwrap().to_path_buf());
    let mut failed = gate::check(&readings, &d.join(&params.gate.reference), &g, &out.join("base.bin"));
    for (k, b) in [("shared", &as_f32(&written)), ("m", &bases["m"]), ("f", &bases["f"])] {
        let n = slit::crossings(&m, b, params.separate.radius_mm).len();
        if n > 0 {
            failed.push(format!("the lips pass through each other on the {k} base: {n} skin edges cross the skin round the mouth"));
        }
    }
    let pairs = moves::pairs(&m, &shared, &blend);
    failed.extend(gate::sliders(&m, &pairs, &d.join(&params.sliders), &out, &params.gate.sliders, params.gate.split_mm));
    if !failed.is_empty() {
        for f in &failed {
            eprintln!("GATE FAILED: {f}");
        }
        std::process::exit(1);
    }
    println!("gates passed: readings 134, 135, 52, 133, 137 and 138 flag no head on the bare bases, the lips pass through each other on no base, and no slider at either end of its range moves the lips apart near the corners");
}
