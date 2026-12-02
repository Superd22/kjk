//! Checks a kit that `kjk_head` wrote: the head built from the kit at the head's own values must lie on the meshes of its `head.json`.
//! It prints the farthest a vertex lies from its place there, for the skin, the eyeballs and the lash bands, and how long one build
//! takes. For the lash bands it also says whether every place is a number and every vertex's bone weights sum to 1.
//!
//! With the feature `rig`, it also builds the head with its face rig, and prints how long that takes and where each bone is placed.
//!
//! `kit_check [<kit folder>]`, by default `kjk-artifacts/designer-head`.

use std::path::PathBuf;
use std::time::Instant;

fn far(a: &[[f32; 3]], b: &[f32]) -> f32 {
    a.iter().flatten().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f32::max)
}

fn main() {
    let folder = PathBuf::from(std::env::args().nth(1).unwrap_or(head_live::FOLDER.into()));
    let kit = head_live::Kit::read(&folder).unwrap_or_else(|e| panic!("{e}"));
    let head: serde_json::Value = serde_json::from_slice(&std::fs::read(folder.join("head.json")).expect("head.json")).expect("head.json");
    let mesh = |k: usize| -> Vec<f32> { head["meshes"][k]["positions"].as_array().expect("positions").iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect() };
    let values = kit.meta.values();
    let started = Instant::now();
    let built = kit.build(&values);
    let took = started.elapsed();
    println!("{} sliders, {} skin vertices, {} eyeball vertices", values.len(), built.skin.len(), built.eyes.len());
    println!("skin: {:.4} mm from head.json at most", 1000.0 * far(&built.skin, &mesh(0)));
    println!("eyeballs: {:.4} mm from head.json at most", 1000.0 * far(&built.eyes, &mesh(1)));
    println!("one build: {:.1} ms", took.as_secs_f64() * 1000.0);
    if let Some((band, _, weights)) = &built.lash {
        let lash = head["meshes"].as_array().and_then(|m| m.iter().position(|m| m["name"] == "lash"));
        let finite = band.positions.iter().chain(&band.shut).flatten().all(|x| x.is_finite());
        let held = weights.iter().all(|w| (w.iter().sum::<f32>() - 1.0).abs() < 1e-3);
        println!(
            "lash: {} vertices, {}, weights {}, {:.4} mm from head.json at most",
            band.positions.len(),
            if finite { "all finite" } else { "NOT ALL FINITE" },
            if held { "summing to 1" } else { "NOT SUMMING TO 1" },
            lash.map_or(f32::NAN, |k| 1000.0 * far(&band.positions, &mesh(k))),
        );
    }
    #[cfg(feature = "rig")]
    {
        let rig = head_live::rig::FaceRig::read(&folder, &kit).unwrap_or_else(|e| panic!("{e}"));
        let started = Instant::now();
        let rigged = kit.build_rigged(&values, &rig);
        println!("one build with the rig: {:.1} ms, key scale {:.3}", started.elapsed().as_secs_f64() * 1000.0, rigged.key_scale);
        for (name, place) in kit.meta.bones.iter().zip(rigged.bones.iter().flatten()) {
            println!("  {name}: {:+.4} {:+.4} {:+.4}", place[0], place[1], place[2]);
        }
    }
}
