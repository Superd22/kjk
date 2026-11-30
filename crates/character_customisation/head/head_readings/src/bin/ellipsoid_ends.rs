//! The eyeballs that viewer 2 fits to the openings (head_eyes' ellipsoid), at the eye opening sliders' ends, against the head's solved
//! values. Each head is rebuilt as the page builds it with one opening slider at each end of its range, then with `MIXES` settings in
//! which every opening slider takes a random value in its range (seeded, so a run repeats). Each line gives, over both eyes, how far the
//! ellipsoid's centre moves (mm), how far its axes turn (degrees), how far the iris's centre seen from the front moves (mm; the paint is
//! laid out round the centre), the share of the opening's border left outside the white's outline, and how far behind the rim's skin
//! the white lies (90th percentile, mm). A setting is flagged when the centre or the iris moves 0.5 mm or more, the axes turn 2 degrees
//! or more, or more than 1% of the border is left uncovered.
//!
//! Usage: `ellipsoid_ends <served folder> <set> [head ...]` (all heads without names). Env `MIXES` (default 20), `ALL=1` prints every
//! setting, not only the flagged ones and each head's worst. `WRITE=<dir>` also writes each slider end's heads as a set the readings
//! take, `<dir>/<slider>_<lo|hi>/<head>.bin`, with the slider's name in lower case and spaces as underscores.

use head_eyes::ellipsoid::Ellipsoid;
use head_readings::viewer2::Kit;
use std::path::PathBuf;

type V3 = [f64; 3];

fn points(raw: &[f64]) -> Vec<V3> {
    raw.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
}

/// Both eyes' fits, with each eye's rim gap at the 90th percentile and its uncovered share (NaN for an eye with no hole).
fn fits(raw: &[f64]) -> [(Ellipsoid, f64, f64); 2] {
    let p = points(raw);
    let e = head_readings::eyeballs::ellipsoids(&p);
    let info = head_readings::eyeballs::infos(&p);
    [0, 1].map(|k| (e[k], info[k].map_or(f64::NAN, |i| i.rim_gap[1]), info[k].map_or(f64::NAN, |i| i.uncovered)))
}

/// A small seeded generator (xorshift), for the mixed settings.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (root, set) = (PathBuf::from(&args[0]), &args[1]);
    let mixes: usize = std::env::var("MIXES").ok().map_or(20, |v| v.parse().expect("MIXES"));
    let all = std::env::var("ALL").is_ok();
    let kit = Kit::load(&root, Some(set));
    let file: serde_json::Value = serde_json::from_slice(&std::fs::read(root.join("sets").join(&kit.bases).join("sliders/eyes/sliders_eye_opening.json")).expect("the bases' eye opening sliders")).unwrap();
    let range = |name: &str| -> (f64, f64) {
        let s = file["sliders"].as_array().unwrap().iter().find(|s| s["name"].as_str() == Some(name)).unwrap_or_else(|| panic!("no range for {name}"));
        (s["low"].as_f64().unwrap(), s["high"].as_f64().unwrap())
    };
    let open: Vec<(usize, String, (f64, f64))> =
        kit.sliders.iter().enumerate().filter_map(|(k, s)| s.id.strip_prefix("eye_open:").map(|n| (k, n.to_string(), range(n)))).collect();
    let mut names = kit.names();
    names.sort();
    if args.len() > 2 {
        names.retain(|n| args[2..].contains(n));
    }
    let (mut total, mut flagged) = (0, 0);
    let mut worst = [0.0f64; 4];
    for name in &names {
        let solved = kit.solved(name);
        let start = match kit.values["sex"][name].as_str() {
            Some("m") => format!("start_m.bin"),
            _ => format!("start_f.bin"),
        };
        let s: Vec<f32> = std::fs::read(root.join("sets").join(&kit.bases).join(start)).unwrap().as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c)).collect();
        let build = |v: &[f64]| head_readings::viewer2::raw(&s, &kit.sliders, v);
        let base = fits(&build(&solved));
        let mut settings: Vec<(String, Vec<f64>)> = Vec::new();
        for (k, n, (lo, hi)) in &open {
            for x in [*lo, *hi] {
                let mut v = solved.clone();
                v[*k] = x;
                settings.push((format!("{n} at {x}"), v));
            }
        }
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ name.bytes().fold(0u64, |h, b| h.wrapping_mul(31).wrapping_add(b as u64)));
        for m in 0..mixes {
            let mut v = solved.clone();
            for (k, _, (lo, hi)) in &open {
                v[*k] = lo + (hi - lo) * rng.next();
            }
            settings.push((format!("mix {m}"), v));
        }
        if let Ok(w) = std::env::var("WRITE") {
            for (k, (label, v)) in settings.iter().enumerate().filter(|(_, (l, _))| !l.starts_with("mix ")) {
                let n = label.rsplit_once(" at ").unwrap().0.to_lowercase().replace(['(', ')'], "").replace(' ', "_");
                let d = PathBuf::from(&w).join(format!("{n}_{}", if k % 2 == 0 { "lo" } else { "hi" }));
                std::fs::create_dir_all(&d).unwrap();
                let bytes: Vec<u8> = build(v).iter().flat_map(|x| (*x as f32).to_le_bytes()).collect();
                std::fs::write(d.join(format!("{name}.bin")), bytes).unwrap();
            }
        }
        let mut head_worst = (String::new(), [0.0f64; 5]);
        for (label, v) in &settings {
            let f = fits(&build(v));
            let mut r = [0.0f64; 5];
            for e in 0..2 {
                let (a, b) = (&base[e].0, &f[e].0);
                r[0] = r[0].max(1000.0 * (0..3).map(|k| (a.centre[k] - b.centre[k]).powi(2)).sum::<f64>().sqrt());
                for x in 0..3 {
                    let d: f64 = (0..3).map(|k| a.axes[x][k] * b.axes[x][k]).sum();
                    r[1] = r[1].max(d.clamp(-1.0, 1.0).acos().to_degrees());
                }
                r[2] = r[2].max(1000.0 * (a.centre[0] - b.centre[0]).hypot(a.centre[1] - b.centre[1]));
                r[3] = r[3].max(if f[e].2.is_nan() { 1.0 } else { f[e].2 });
                r[4] = r[4].max(f[e].1);
            }
            total += 1;
            let bad = r[0] >= 0.5 || r[1] >= 2.0 || r[2] >= 0.5 || r[3] > 0.01;
            if bad {
                flagged += 1;
            }
            for i in 0..4 {
                worst[i] = worst[i].max(r[i]);
            }
            if bad || all {
                println!("{name} {label}: centre {:.2} mm, axes {:.2} deg, iris {:.2} mm, uncovered {:.2}, rim gap {:.2} mm{}", r[0], r[1], r[2], r[3], r[4], if bad { "  FLAGGED" } else { "" });
            }
            if r[4] > head_worst.1[4] {
                head_worst = (label.clone(), r);
            }
        }
        let b = [base[0].1, base[1].1];
        println!("{name}: solved rim gap {:.2} / {:.2} mm; largest rim gap {:.2} mm at {}", b[0], b[1], head_worst.1[4], head_worst.0);
    }
    println!(
        "{total} settings on {} heads; {flagged} flagged. Largest: centre {:.3} mm, axes {:.3} deg, iris {:.3} mm, uncovered {:.3}",
        names.len(),
        worst[0],
        worst[1],
        worst[2],
        worst[3]
    );
}
