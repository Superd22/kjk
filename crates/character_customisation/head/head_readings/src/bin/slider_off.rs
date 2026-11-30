//! A diagnosis tool: a solved set's heads rebuilt as viewer 2 builds them, with some sliders at 0, written as a new set for the
//! readings. A slider is set to 0 when its id ("feature:name") contains any of the comma list's parts; `ALL` sets every slider to 0, so
//! each head is its sex's base. `SCALE=<x>` multiplies the chosen sliders' values by x instead of setting them to 0. The new set gets
//! the set's values.json and a link to its eyeball pushes, when it has them.
//!
//! Usage: `slider_off <served folder> <set> <out set dir> <parts>`.

use head_readings::viewer2::Kit;
use std::path::{Path, PathBuf};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (root, set, out, parts) = (PathBuf::from(&args[0]), &args[1], PathBuf::from(&args[2]), &args[3]);
    let scale: f64 = std::env::var("SCALE").ok().map_or(0.0, |v| v.parse().expect("SCALE"));
    let kit = Kit::load(&root, Some(set));
    let parts: Vec<&str> = parts.split(',').collect();
    let off: Vec<bool> = kit.sliders.iter().map(|s| parts.contains(&"ALL") || parts.iter().any(|p| s.id.contains(p))).collect();
    eprintln!("{} of {} sliders changed", off.iter().filter(|x| **x).count(), off.len());
    std::fs::create_dir_all(&out).unwrap();
    let from = root.join("sets").join(set);
    std::fs::copy(from.join("values.json"), out.join("values.json")).unwrap();
    let link = out.join("eyeballs");
    if !link.exists() && from.join("eyeballs").exists() {
        std::os::unix::fs::symlink(std::fs::canonicalize(from.join("eyeballs")).unwrap(), &link).unwrap();
    }
    for name in kit.names() {
        let mut v = kit.solved(&name);
        for (k, x) in v.iter_mut().enumerate() {
            if off[k] {
                *x *= scale;
            }
        }
        let start = match kit.values["sex"][&name].as_str() {
            Some("m") => "start_m.bin",
            _ => "start_f.bin",
        };
        let s: Vec<f32> = std::fs::read(root.join("sets").join(&kit.bases).join(start)).unwrap().as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c)).collect();
        let p = head_readings::viewer2::raw(&s, &kit.sliders, &v);
        let bytes: Vec<u8> = p.iter().flat_map(|x| (*x as f32).to_le_bytes()).collect();
        std::fs::write(Path::new(&out).join(format!("{name}.bin")), bytes).unwrap();
    }
}
