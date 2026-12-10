//! Makes a set of bases' eye opening sliders again (base_build's `opening`), from the bases' own sex bases and new opening parameters,
//! without the rest of base_build. The other files of the bases are left as they are, so a new solve on them changes only the opening.
//!
//! Usage: `opening_rebuild <bases dir> <params.json> [out file]`. The params are base_build's; only `input`, `eyes.lids` and `opening`
//! are read. The out file defaults to `<bases dir>/sliders/eyes/sliders_eye_opening.json`.

#[allow(dead_code)]
#[path = "base_build/mesh.rs"]
mod mesh;
#[allow(dead_code)]
#[path = "base_build/opening.rs"]
mod opening;

use mesh::*;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let bases = PathBuf::from(&args[0]);
    let params: serde_json::Value = serde_json::from_slice(&read_bytes(&PathBuf::from(&args[1]))).expect("params");
    let out = args.get(2).map(PathBuf::from).unwrap_or_else(|| bases.join("sliders/eyes/sliders_eye_opening.json"));
    let d = std::env::var("LIKENESS_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").expect("HOME")).join(".claude/tools/likeness-fit-data"));
    let m = Mesh::load(&d.join(params["input"].as_str().expect("input")));
    let fr = Frame::new(m.eyes);
    let lids: serde_json::Value = serde_json::from_slice(&read_bytes(&d.join(params["eyes"]["lids"].as_str().expect("eyes.lids")))).expect("lids");
    let op: opening::Params = serde_json::from_value(params["opening"].clone()).expect("opening params");
    let base = |k: &str| -> Vec<P3> { points(&f32s(&bases.join(format!("start_{k}.bin"))).iter().map(|&v| f64::from(v)).collect::<Vec<_>>()) };
    std::fs::write(&out, serde_json::to_string(&opening::sliders(&m, &fr, &lids, &base("m"), &base("f"), &op)).unwrap()).expect("slider file");
    println!("{}: the eye opening's sliders", out.display());
}
