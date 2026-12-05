//! Where the lips pass through each other on a solved set: for each head, the height of the slit between the lip paint's opening edges
//! (upper minus lower, in mm of the head frame, at the 43 points from corner to corner), split into the start base's part and each
//! slider's part. The solve's heads are the start base plus each value times its movement, so the parts add up to the head.
//!
//! Usage: `slit_probe <base set dir> <solved set dir> <slider file> ...`   env HEADS (comma list), TOP (parts shown, default 8).
//! With SINGLES=<dir>, it writes instead, for each head, builds that hold its base, the head, and the head less each slider's part, for
//! other readings to read (`<dir>/<head>/index.json` names each slot). With BASES=1, it prints the slit's height on the bases. With REBUILD=<dir>,
//! it writes each head as the base set's start plus the solved set's values times the base set's sliders.

#[allow(dead_code)]
#[path = "../base_build/mesh.rs"]
mod mesh;
#[allow(dead_code)]
#[path = "../base_build/sliders.rs"]
mod sliders;

use head_paint::lips::{OPENING_LOWER, OPENING_UPPER};
use mesh::*;
use std::path::PathBuf;

fn heights(fr: &Frame, p: &[P3]) -> Vec<f64> {
    let at = |a: &head_paint::folds::Anchor| fr.local((0..3).fold([0.0; 3], |s, k| add(s, scale(p[a.vertices[k] as usize], a.weights[k] as f64))));
    OPENING_UPPER.iter().zip(OPENING_LOWER.iter()).map(|(u, l)| at(u)[1] - at(l)[1]).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (set, solved) = (PathBuf::from(&args[0]), PathBuf::from(&args[1]));
    let data = PathBuf::from(std::env::var("HOME").unwrap()).join(".claude/tools/likeness-fit-data");
    let m = Mesh::load(&data.join("sliders/input"));
    let fr = Frame::new(m.eyes);
    let top: usize = std::env::var("TOP").ok().and_then(|t| t.parse().ok()).unwrap_or(8);
    let mut sl = Vec::new();
    for f in &args[2..] {
        let own = set.join("sliders").join(f);
        let path = if own.exists() { own } else { data.join("sliders/web").join(f) };
        sl.extend(sliders::load(&sliders::read(&path), &sliders::prefix(f)));
    }
    if std::env::var("BASES").is_ok() {
        let f64s: Vec<f64> = read_bytes(&set.join("base.bin")).chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect();
        let show = |n: &str, p: &[P3]| println!("{n}: {}", heights(&fr, p)[3..40].iter().map(|g| format!("{g:.2}")).collect::<Vec<_>>().join(" "));
        if std::env::var("XS").is_ok() {
            let at = |p: &[P3], a: &head_paint::folds::Anchor| fr.local((0..3).fold([0.0; 3], |s, k| add(s, scale(p[a.vertices[k] as usize], a.weights[k] as f64))));
            for i in 22..40 {
                let (u, l) = (at(&m.base, &OPENING_UPPER[i]), at(&m.base, &OPENING_LOWER[i]));
                println!("{i}: upper {:.2} {:.2} {:.2}  lower {:.2} {:.2} {:.2}  verts {:?} {:?}", u[0], u[1], u[2], l[0], l[1], l[2], OPENING_UPPER[i].vertices, OPENING_LOWER[i].vertices);
            }
        }
        show("input", &m.base);
        show("base.bin", &points(&f64s));
        for k in ["m", "f"] {
            show(k, &points(&f32s(&set.join(format!("start_{k}.bin"))).iter().map(|&x| x as f64).collect::<Vec<_>>()));
        }
        return;
    }
    let vals = sliders::read(&solved.join("values.json"));
    let only: Option<Vec<String>> = std::env::var("HEADS").ok().map(|h| h.split(',').map(String::from).collect());
    for (h, v) in vals["values"].as_object().unwrap() {
        if only.as_ref().is_some_and(|o| !o.contains(h)) {
            continue;
        }
        let sex = vals["sex"][h].as_str().unwrap();
        let base: Vec<P3> = points(&f32s(&set.join(format!("start_{sex}.bin"))).iter().map(|&x| x as f64).collect::<Vec<_>>());
        let b = heights(&fr, &base);
        let mut parts: Vec<(String, Vec<f64>)> = Vec::new();
        let mut head = base.clone();
        for s in &sl {
            let x = v.get(&s.key).and_then(|x| x.as_f64()).unwrap_or(0.0);
            if x == 0.0 {
                continue;
            }
            let (mv, k) = if x > 0.0 { (&s.up, x) } else { (s.dn.as_ref().unwrap_or(&s.up), if s.dn.is_some() { -x } else { x }) };
            let moved: Vec<P3> = base.iter().zip(mv).map(|(p, d)| add(*p, scale(*d, k))).collect();
            head.iter_mut().zip(mv).for_each(|(p, d)| *p = add(*p, scale(*d, k)));
            parts.push((format!("{} {x:+.2}", s.key), heights(&fr, &moved).iter().zip(&b).map(|(a, c)| a - c).collect()));
        }
        if let Ok(dir) = std::env::var("REBUILD") {
            let d = PathBuf::from(dir);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join(format!("{h}.bin")), head.iter().flat_map(|q| q.iter().flat_map(|&v| (v as f32).to_le_bytes())).collect::<Vec<u8>>()).unwrap();
            continue;
        }
        if let Ok(dir) = std::env::var("SINGLES") {
            // each slider's part alone on the base, and the head less that part, one mesh per slot of 57-head builds
            let names: Vec<String> = vals["values"].as_object().unwrap().keys().cloned().collect();
            let mut meshes: Vec<(String, Vec<P3>)> = vec![("base".into(), base.clone()), ("head".into(), head.clone())];
            for s in &sl {
                let x = v.get(&s.key).and_then(|x| x.as_f64()).unwrap_or(0.0);
                if x == 0.0 {
                    continue;
                }
                let (mv, k) = if x > 0.0 { (&s.up, x) } else { (s.dn.as_ref().unwrap_or(&s.up), if s.dn.is_some() { -x } else { x }) };
                meshes.push((format!("without {} {x:+.2}", s.key), head.iter().zip(mv).map(|(p, d)| add(*p, scale(*d, -k))).collect()));
            }
            let d = PathBuf::from(dir).join(h);
            let mut index = Vec::new();
            for (b, chunk) in meshes.chunks(names.len()).enumerate() {
                let bd = d.join(format!("b{b}"));
                std::fs::create_dir_all(&bd).unwrap();
                for (i, n) in names.iter().enumerate() {
                    let p = &chunk[i.min(chunk.len() - 1)].1;
                    std::fs::write(bd.join(format!("{n}.bin")), p.iter().flat_map(|q| q.iter().flat_map(|&v| (v as f32).to_le_bytes())).collect::<Vec<u8>>()).unwrap();
                    if i < chunk.len() {
                        index.push(serde_json::json!([chunk[i].0, format!("b{b}"), n]));
                    }
                }
            }
            std::fs::write(d.join("index.json"), serde_json::to_string(&index).unwrap()).unwrap();
            continue;
        }
        let built: Vec<P3> = points(&f32s(&solved.join(format!("{h}.bin"))).iter().map(|&x| x as f64).collect::<Vec<_>>());
        let g = heights(&fr, &built);
        let sum = heights(&fr, &head);
        let i = (8..35).min_by(|&a, &c| g[a].total_cmp(&g[c])).unwrap();
        parts.sort_by(|a, c| a.1[i].total_cmp(&c.1[i]));
        let shown: Vec<String> = parts.iter().take(top).map(|(n, d)| format!("{n} {:+.2}", d[i])).collect();
        let rest: f64 = parts.iter().skip(top).map(|(_, d)| d[i]).sum();
        println!("{h}: lowest gap {:.2} mm at point {i} (sum of parts {:.2}); base {:+.2}; {}; the other {} parts {rest:+.2}", g[i], sum[i], b[i], shown.join(", "), parts.len().saturating_sub(top));
    }
}
