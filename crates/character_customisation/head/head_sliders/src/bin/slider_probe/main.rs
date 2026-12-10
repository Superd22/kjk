//! The test of single sliders at full value on the bare bases of `base_build`: every slider of the named files, at each end of its
//! range, on each sex's base, read by reading 134 (folded skin at the mouth corners) and reading 135 (the pocket at the mouth corners).
//!
//! Usage: `slider_probe <base set dir> <work dir> <slider file> ...`. A slider file is read from `<base set dir>/sliders/` when it is
//! there, as `base_build` writes the mouth's, and from `~/.claude/tools/likeness-fit-data/sliders/web/` otherwise. The readings are
//! looked for next to this binary (`READINGS` overrides that folder).

#[allow(dead_code)]
#[path = "../base_build/mesh.rs"]
mod mesh;
#[allow(dead_code)]
#[path = "../base_build/sliders.rs"]
mod sliders;

use mesh::*;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (set, work) = (PathBuf::from(&args[0]), PathBuf::from(&args[1]));
    let data = PathBuf::from(std::env::var("HOME").unwrap()).join(".claude/tools/likeness-fit-data");
    let readings = std::env::var("READINGS").map(PathBuf::from).unwrap_or_else(|_| std::env::current_exe().unwrap().parent().unwrap().to_path_buf());
    let heads: Vec<String> = sliders::read(&data.join("sliders/web/heads.json")).as_array().unwrap().iter().map(|h| h["name"].as_str().unwrap().to_string()).collect();
    let mut sl = Vec::new();
    for f in &args[2..] {
        let own = set.join("sliders").join(f);
        let path = if own.exists() { own } else { data.join("sliders/web").join(f) };
        sl.extend(sliders::load(&sliders::read(&path), &sliders::prefix(f)));
    }
    let mut meshes = Vec::new();
    for k in ["m", "f"] {
        let base: Vec<P3> = points(&f32s(&set.join(format!("start_{k}.bin"))).iter().map(|&v| v as f64).collect::<Vec<_>>());
        meshes.extend(sliders::ends(&sl, &base).into_iter().map(|(n, p)| (format!("{k} {n}"), p)));
    }
    let r = sliders::probe(&readings, &heads, &meshes, &work);
    let (mut f134, mut f135) = (0, 0);
    for ((n, _), (a, b)) in meshes.iter().zip(&r) {
        let flag = if *a > 0.5 || *b > 0.5 { "  FLAGGED" } else { "" };
        f134 += (*a > 0.5) as usize;
        f135 += (*b > 0.5) as usize;
        println!("{n}: 134 {a:.2} mm, 135 {b:.2} mm²{flag}");
    }
    println!("{} slider ends; reading 134 flags {f134}, reading 135 flags {f135}", meshes.len());
}
