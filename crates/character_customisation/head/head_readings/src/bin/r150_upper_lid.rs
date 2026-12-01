//! Reading 150, the upper lid generated from nine sliders (`head_eyes::upper_lid`): its pictures at each slider's ends, and the
//! check that no slider combination breaks it.
//!
//! Usage:
//! - `r150_upper_lid demo <out dir> <head>`: one sheet per slider on our head, the slider at its lowest value, its middle and its
//!   highest with the others as on a new head. Across each sheet: the lid alone from above, from the front, from the temple's side
//!   and from three quarters, then on the face with the eye open from the front, from three quarters and from above, then closed from
//!   the front and from three quarters. `new.png` is the lid of a new head.
//! - `r150_upper_lid at <out.png> <head> <value> ...`: one row of pictures of the lid with the given slider values, and its check on
//!   both eyes. Env `WHERE` prints where each fault lies.
//! - `r150_upper_lid stress <head> ...` or `stress all`: on each head, every combination of the nine sliders at their lowest and highest values, and
//!   env `SETTINGS` (2000) random settings, each checked as `check` describes.
//!
//! The check of one lid counts three faults. A crossing is a pair of its triangles that cut through each other. A fold is a triangle of the body's outer surface that is
//! turned over seen from the front: the surface lies over itself there. A point in the eyeball is a point of the body or
//! of the lashes, between the eye's corners, that lies inside the eyeball at rest or at any of 12 steps of the closing turn.

#[path = "lids_common/mod.rs"]
mod common;

use common::*;
use head_eyes::upper_lid::{Built, COUNT, Eye, PART_BODY, PART_LASH, SLIDERS, Sliders, build};
use std::path::PathBuf;

fn par_map<T: Send>(n: usize, job: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let slots: Vec<std::sync::Mutex<Option<T>>> = (0..n).map(|_| std::sync::Mutex::new(None)).collect();
    let threads = std::thread::available_parallelism().map_or(4, |c| c.get()).min(n.max(1));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= n {
                        break;
                    }
                    *slots[i].lock().unwrap() = Some(job(i));
                }
            });
        }
    });
    slots.into_iter().map(|m| m.into_inner().unwrap().unwrap()).collect()
}

fn our_eye(o: &OurEye) -> Option<Eye> {
    Eye::read(o.opening.as_ref()?, &o.skin, o.radii)
}

fn tris_of(b: &Built, closed: bool) -> Vec<Tri> {
    let lid = b.lid();
    let ps = if closed { lid.turned(lid.closed_turn) } else { lid.positions };
    b.triangles.iter().map(|t| t.map(|i| ps[i as usize])).collect()
}

const BODY: [f64; 3] = [176.0, 120.0, 150.0];
const LASH: [f64; 3] = [70.0, 45.0, 60.0];

fn paints(b: &Built, closed: bool) -> Vec<Paint> {
    tris_of(b, closed)
        .iter()
        .zip(&b.triangles)
        .map(|(t, ix)| Paint { t: *t, uv: [[0.0; 2]; 3], tex: None, colour: if b.parts[ix[0] as usize] == PART_BODY { BODY } else { LASH } })
        .collect()
}

fn flat(tris: &[Tri], colour: [f64; 3]) -> Vec<Paint> {
    tris.iter().map(|t| Paint { t: *t, uv: [[0.0; 2]; 3], tex: None, colour }).collect()
}

const PIC: u32 = 300;
/// Each column of a sheet: the camera's turn toward the temple and its look down, in degrees, and what is drawn (0 the lid alone, 1 on
/// the face with the eye open, 2 on the face closed).
const VIEWS: [(f64, f64, u8); 9] = [(0.0, 90.0, 0), (0.0, 0.0, 0), (90.0, 0.0, 0), (35.0, 20.0, 0), (0.0, 0.0, 1), (35.0, 20.0, 1), (0.0, 50.0, 1), (0.0, 0.0, 2), (35.0, 20.0, 2)];

fn row(o: &OurEye, b: &Built) -> image::RgbImage {
    let mut img = image::RgbImage::new(PIC * VIEWS.len() as u32, PIC);
    for (c, &(yaw, pitch, kind)) in VIEWS.iter().enumerate() {
        let mut all = paints(b, kind == 2);
        if kind > 0 {
            all.extend(flat(&o.skin_wide, [205.0, 170.0, 150.0]));
            all.extend(flat(&o.ball, [235.0, 235.0, 235.0]));
        }
        let cam = Camera { yaw, pitch, centre: [2.0, 2.0, 8.0], half: if kind == 0 { 22.0 } else { 17.0 }, near: 200.0 };
        image::imageops::overlay(&mut img, &render(&all, &[], cam, PIC), (c as u32 * PIC) as i64, 0);
    }
    img
}

type Key = [i64; 3];
fn key(p: P3) -> Key {
    p.map(|x| (x * 1e4).round() as i64)
}

/// Whether the segment from `a` to `b` passes through the inside of triangle `t`.
fn pierces(a: P3, b: P3, t: &Tri) -> bool {
    const EPS: f64 = 1e-6;
    let (e1, e2, d) = (sub(t[1], t[0]), sub(t[2], t[0]), sub(b, a));
    let h = cross(d, e2);
    let det = dot(e1, h);
    if det.abs() < 1e-12 {
        return false;
    }
    let s = sub(a, t[0]);
    let u = dot(s, h) / det;
    let q = cross(s, e1);
    let v = dot(d, q) / det;
    let w = dot(e2, q) / det;
    u > EPS && v > EPS && u + v < 1.0 - EPS && w > EPS && w < 1.0 - EPS
}

#[derive(Clone, Copy, Debug, Default)]
struct Check {
    crossings: usize,
    folds: usize,
    in_ball: usize,
    in_ball_mm: f64,
    triangles: usize,
}

impl Check {
    fn clean(&self) -> bool {
        self.crossings == 0 && self.folds == 0 && self.in_ball == 0
    }
}

fn check(eye: &Eye, b: &Built) -> Check {
    let tris = tris_of(b, false);
    let mut out = Check { triangles: tris.len(), ..Check::default() };
    if b.positions.iter().flatten().any(|x| !x.is_finite()) {
        out.crossings = usize::MAX;
        return out;
    }
    const CELL: f64 = 2.0;
    let mut cells: std::collections::HashMap<Key, Vec<u32>> = std::collections::HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        let lo = [0, 1, 2].map(|k| (t.iter().map(|p| p[k]).fold(f64::MAX, f64::min) / CELL).floor() as i64);
        let hi = [0, 1, 2].map(|k| (t.iter().map(|p| p[k]).fold(f64::MIN, f64::max) / CELL).floor() as i64);
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    cells.entry([x, y, z]).or_default().push(i as u32);
                }
            }
        }
    }
    let keys: Vec<[Key; 3]> = tris.iter().map(|t| t.map(key)).collect();
    let mut seen = std::collections::HashSet::new();
    for list in cells.values() {
        for (n, &i) in list.iter().enumerate() {
            for &j in &list[n + 1..] {
                let (i, j) = (i.min(j) as usize, i.max(j) as usize);
                if keys[i].iter().any(|k| keys[j].contains(k)) || !seen.insert((i, j)) {
                    continue;
                }
                let (a, c) = (&tris[i], &tris[j]);
                if (0..3).any(|e| pierces(a[e], a[(e + 1) % 3], c) || pierces(c[e], c[(e + 1) % 3], a)) {
                    out.crossings += 1;
                    if std::env::var("WHERE").is_ok() {
                        let m = |t: &Tri| [0, 1, 2].map(|k| ((t[0][k] + t[1][k] + t[2][k]) / 3.0 * 10.0).round() / 10.0);
                        eprintln!("cross part {} at {:?} with part {} at {:?}", b.parts[b.triangles[i][0] as usize], m(a), b.parts[b.triangles[j][0] as usize], m(c));
                        if std::env::var("WHERE").as_deref() == Ok("2") {
                            eprintln!("   {:.2?}\n   {:.2?}", a, c);
                        }
                    }
                }
            }
        }
    }
    // the body's outer surface seen from the front: every triangle keeps one sense
    let sense = |q: &Tri| (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[1][1] - q[0][1]) * (q[2][0] - q[0][0]);
    let body: Vec<f64> = tris.iter().zip(&b.triangles).filter(|(_, ix)| b.parts[ix[0] as usize] == PART_BODY).map(|(t, _)| sense(t)).collect();
    let most = body.iter().filter(|s| **s > 0.0).count() * 2 >= body.len();
    out.folds = body.iter().filter(|s| (**s > 0.0) != most && s.abs() > 1e-12).count();
    let mean = (eye.radii[0] + eye.radii[1] + eye.radii[2]) / 3.0;
    for (p, part) in b.positions.iter().zip(&b.parts) {
        if (*part != PART_BODY && *part != PART_LASH) || p[0] < eye.x_in + 1.0 || p[0] > eye.x_out - 1.0 {
            continue;
        }
        let least = (0..=12).map(|k| eye.radii_out(head_eyes::lid::turn(*p, b.pivot, b.closed_turn * k as f64 / 12.0))).fold(f64::MAX, f64::min);
        if least < 1.0 - 1e-3 {
            out.in_ball += 1;
            out.in_ball_mm = out.in_ball_mm.max((1.0 - least) * mean);
        }
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let kotor = Kotor::load();
    let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
    match args.first().map(String::as_str) {
        Some("demo") => {
            let out = PathBuf::from(&args[1]);
            std::fs::create_dir_all(&out).unwrap();
            let o = &our_eyes(&kit, &args[2], &kotor.frame)[0];
            let eye = our_eye(o).expect("no opening");
            let new = Sliders::default();
            let b = build(&eye, &new);
            row(o, &b).save(out.join("new.png")).unwrap();
            println!("new head: {} triangles, hinge {:.1} mm up and {:.1} mm forward of the eyeball's centre, {:?}", b.triangles.len(), b.pivot[1], b.pivot[2], check(&eye, &b));
            for k in 0..COUNT {
                let (_, _, low, high, _) = SLIDERS[k];
                let mut sheet = image::RgbImage::new(PIC * VIEWS.len() as u32, PIC * 3);
                for (r, v) in [low, (low + high) / 2.0, high].iter().enumerate() {
                    let mut values = new.values();
                    values[k] = *v;
                    let b = build(&eye, &Sliders::from_values(&values));
                    image::imageops::overlay(&mut sheet, &row(o, &b), 0, (r as u32 * PIC) as i64);
                    println!("{} at {v}: {} triangles, {:?}", SLIDERS[k].0, b.triangles.len(), check(&eye, &b));
                }
                let name = SLIDERS[k].0.to_lowercase().replace(", ", "_").replace(' ', "_");
                sheet.save(out.join(format!("{}_{name}.png", k + 1))).unwrap();
            }
        }
        Some("stress") => {
            let random: usize = std::env::var("SETTINGS").ok().and_then(|v| v.parse().ok()).unwrap_or(2000);
            let heads = if args[1] == "all" { kotor.heads() } else { args[1..].to_vec() };
            for h in &heads {
                let Ok(o) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| our_eyes(&kit, h, &kotor.frame))) else {
                    println!("{h}: not a head of this kit");
                    continue;
                };
                for (e, o) in o.iter().enumerate() {
                    let Some(eye) = our_eye(o) else {
                        println!("{h} eye {e}: no opening");
                        continue;
                    };
                    let mut seed = 0x9e3779b97f4a7c15u64 ^ (e as u64);
                    let mut settings: Vec<[f64; COUNT]> = (0..1usize << COUNT).map(|m| std::array::from_fn(|k| if m >> k & 1 == 1 { SLIDERS[k].3 } else { SLIDERS[k].2 })).collect();
                    for _ in 0..random {
                        settings.push(std::array::from_fn(|k| {
                            seed ^= seed << 13;
                            seed ^= seed >> 7;
                            seed ^= seed << 17;
                            SLIDERS[k].2 + (SLIDERS[k].3 - SLIDERS[k].2) * ((seed >> 11) as f64 / (1u64 << 53) as f64)
                        }));
                    }
                    let t0 = std::time::Instant::now();
                    let built: Vec<Built> = settings.iter().map(|v| build(&eye, &Sliders::from_values(v))).collect();
                    let per = t0.elapsed().as_secs_f64() * 1000.0 / settings.len() as f64;
                    let checks = par_map(settings.len(), |i| check(&eye, &built[i]));
                    let bad: Vec<usize> = (0..settings.len()).filter(|&i| !checks[i].clean()).collect();
                    let sizes = checks.iter().map(|c| c.triangles);
                    println!(
                        "{h} eye {e}: {} settings, {} with a fault ({} crossings, {} folds, {} points in the eyeball, deepest {:.2} mm), {} to {} triangles, {per:.2} ms a build",
                        settings.len(),
                        bad.len(),
                        checks.iter().map(|c| c.crossings).sum::<usize>(),
                        checks.iter().map(|c| c.folds).sum::<usize>(),
                        checks.iter().map(|c| c.in_ball).sum::<usize>(),
                        checks.iter().map(|c| c.in_ball_mm).fold(0.0, f64::max),
                        sizes.clone().min().unwrap(),
                        sizes.max().unwrap()
                    );
                    let worst = bad.iter().copied().filter(|&i| checks[i].crossings > 0).take(3);
                    for i in bad.iter().copied().take(2).chain(worst) {
                        println!("  {:?} {:?}", settings[i].map(|x| (x * 10.0).round() / 10.0), checks[i]);
                    }
                }
            }
        }
        Some("at") => {
            let out = PathBuf::from(&args[1]);
            let values: Vec<f64> = args[3..].iter().map(|v| v.parse().unwrap()).collect();
            for (e, o) in our_eyes(&kit, &args[2], &kotor.frame).iter().enumerate() {
                let eye = our_eye(o).expect("no opening");
                let b = build(&eye, &Sliders::from_values(&values));
                println!("eye {e}: corners {:.1} {:.1}, radii {:.1?}, hinge {:.1} up {:.1} forward, {:?}", eye.x_in, eye.x_out, eye.radii, b.pivot[1], b.pivot[2], check(&eye, &b));
                if e == 0 {
                    for g in eye.guide().iter().step_by(8) {
                        println!("  guide x {:6.1} y {:5.1} z {:5.1}, turn {:5.1} deg", g[0], g[1], g[2], g[0].atan2(g[2]).to_degrees());
                    }
                    row(o, &b).save(&out).unwrap();
                }
            }
        }
        _ => panic!("usage: r150_upper_lid demo <out dir> <head> | stress <head> ..."),
    }
}
