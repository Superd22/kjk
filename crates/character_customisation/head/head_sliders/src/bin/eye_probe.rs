//! The test of the eye opening's sliders at the ends of their ranges on the bare bases of `base_build`, read by reading 137 (crumpled
//! skin round the eyes), reading 138 (the plain eyeball through the skin) and reading 143 (the lid's lining under the lower lid).
//!
//! Without `PAIRS`, every slider of the opening's file is set to each end of its range alone, on each sex's base. With `PAIRS=1` (the
//! compatibility sweep), each of MakeHuman's eye sliders that the opening keeps ("Position (down / up)", "Position (in / out)" and
//! "Size") is set to each end together with each opening slider of the same side at each end. Each line gives the three readings, the
//! bare base's own values first.
//!
//! Usage: `eye_probe <base set dir> <work dir>`. The readings are looked for in `READINGS` (head-readings' target/release). With
//! `ELLIPSOID=1` the readings draw the eyeballs that viewer 2 fits to each opening (head_eyes' ellipsoid).

#[allow(dead_code)]
#[path = "base_build/mesh.rs"]
mod mesh;
#[allow(dead_code)]
#[path = "base_build/sliders.rs"]
mod sliders;

use mesh::*;
use std::path::{Path, PathBuf};

const KEPT: [&str; 3] = ["Position (down / up)", "Position (in / out)", "Size ("];

/// One reading's values on every slot of the builds, read from its `OUT` file.
fn values(bin: &Path, dirs: &[(String, PathBuf)], heads: &[String], out: &Path, env: &[(&str, String)]) -> Vec<Vec<f64>> {
    let o = std::process::Command::new(bin)
        .args(dirs.iter().map(|(l, d)| format!("{l}={}{}", d.display(), if std::env::var("ELLIPSOID").is_ok_and(|v| v == "1") { ":ellipsoid" } else { "" })))
        .env("OUT", out)
        .envs(env.iter().map(|(k, v)| (*k, v.as_str())))
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}", bin.display()));
    assert!(o.status.success(), "{} failed: {}", bin.display(), String::from_utf8_lossy(&o.stderr));
    let j = sliders::read(out);
    dirs.iter().map(|(l, _)| heads.iter().map(|h| j["values"][l][h].as_f64().unwrap_or(f64::NAN)).collect()).collect()
}

/// The meshes written into builds of the 57 heads' slots under `dir`, read by the three readings: (137, 138, 143) per mesh. `base` is
/// the sex base they are built on, for reading 137.
fn probe(readings: &Path, heads: &[String], meshes: &[(String, Vec<P3>)], dir: &Path, base: &[P3]) -> Vec<[f64; 3]> {
    std::fs::create_dir_all(dir).expect("probe dir");
    let mut dirs = Vec::new();
    for (b, chunk) in meshes.chunks(heads.len()).enumerate() {
        let d = dir.join(format!("b{b}"));
        std::fs::create_dir_all(&d).expect("probe dir");
        for (i, h) in heads.iter().enumerate() {
            let p = &chunk[i.min(chunk.len() - 1)].1;
            let bytes: Vec<u8> = p.iter().flat_map(|q| q.iter().flat_map(|&v| (v as f32).to_le_bytes())).collect();
            std::fs::write(d.join(format!("{h}.bin")), bytes).expect("probe head");
        }
        dirs.push((format!("b{b}"), d));
    }
    let base_file = dir.join("base.bin");
    std::fs::write(&base_file, base.iter().flat_map(|q| q.iter().flat_map(|v| v.to_le_bytes())).collect::<Vec<u8>>()).expect("probe base");
    let r137 = values(&readings.join("r137_eye_crumple"), &dirs, heads, &dir.join("r137.json"), &[("BASE", base_file.display().to_string())]);
    let r138 = values(&readings.join("r138_eye_inside"), &dirs, heads, &dir.join("r138.json"), &[]);
    let r143 = values(&readings.join("r143_lining_strip"), &dirs, heads, &dir.join("r143.json"), &[]);
    (0..meshes.len()).map(|i| [r137[i / heads.len()][i % heads.len()], r138[i / heads.len()][i % heads.len()], r143[i / heads.len()][i % heads.len()]]).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (set, work) = (PathBuf::from(&args[0]), PathBuf::from(&args[1]));
    let data = PathBuf::from(std::env::var("HOME").unwrap()).join(".claude/tools/likeness-fit-data");
    let readings = PathBuf::from(std::env::var("READINGS").expect("READINGS: head-readings' target/release"));
    let pairs = std::env::var("PAIRS").is_ok_and(|v| v == "1");
    let heads: Vec<String> = sliders::read(&data.join("sliders/web/heads.json")).as_array().unwrap().iter().map(|h| h["name"].as_str().unwrap().to_string()).collect();
    let open = sliders::load(&sliders::read(&set.join("sliders/eyes/sliders_eye_opening.json")), "eye_open");
    let mh_file = set.join("sliders/mh/sliders_mh_eyes.json");
    let mh_file = if mh_file.exists() { mh_file } else { data.join("sliders/web/mh/sliders_mh_eyes.json") };
    let kept: Vec<sliders::Slider> = sliders::load(&sliders::read(&mh_file), "mh_eyes").into_iter().filter(|s| KEPT.iter().any(|k| s.key.contains(&format!(":{k}")))).collect();
    let side = |key: &str| if key.ends_with("(left)") { "left" } else { "right" };
    let mut flagged = 0;
    let mut total = 0;
    for k in ["m", "f"] {
        let base: Vec<P3> = points(&f32s(&set.join(format!("start_{k}.bin"))).iter().map(|&v| v as f64).collect::<Vec<_>>());
        let mut meshes = vec![("bare base".to_string(), base.clone())];
        if pairs {
            for (kn, kp) in sliders::ends(&kept, &base) {
                let key = kn.rsplit_once(" at ").unwrap().0.to_string();
                let delta: Vec<P3> = kp.iter().zip(&base).map(|(a, b)| sub(*a, *b)).collect();
                for (on, op) in sliders::ends(&open, &base) {
                    if side(on.rsplit_once(" at ").unwrap().0) != side(&key) {
                        continue;
                    }
                    meshes.push((format!("{kn} with {on}"), op.iter().zip(&delta).map(|(p, d)| add(*p, *d)).collect()));
                }
            }
        } else {
            meshes.extend(sliders::ends(&open, &base));
        }
        let r = probe(&readings, &heads, &meshes, &work.join(k), &base);
        let bare = r[0];
        println!("{k} bare base: 137 {:.3} mm, 138 {:.1} mm², 143 {:.2} mm", bare[0], bare[1], bare[2]);
        for ((n, _), v) in meshes.iter().zip(&r).skip(1) {
            // a mesh is flagged when a reading passes its mark and is worse than the bare base's
            let bad = [v[0] > 0.2 && v[0] > bare[0] + 0.02, v[1] > 0.5 && v[1] > bare[1] + 0.1, v[2] > 0.5 && v[2] > bare[2] + 0.1];
            total += 1;
            if bad.iter().any(|b| *b) {
                flagged += 1;
                println!("{k} {n}: 137 {:.3} mm, 138 {:.1} mm², 143 {:.2} mm  FLAGGED", v[0], v[1], v[2]);
            } else if std::env::var("ALL").is_ok() {
                println!("{k} {n}: 137 {:.3} mm, 138 {:.1} mm², 143 {:.2} mm", v[0], v[1], v[2]);
            }
        }
    }
    println!("{total} meshes; {flagged} flagged");
}
