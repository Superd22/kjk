//! How deep KOTOR's skin under each lower lid lies inside KOTOR's own eyeball sphere.
//!
//! KOTOR's eyeball is a shallow cap, painted skin colour round the opening, and its skin under the lower lid can lie inside the sphere
//! of that cap. A full sphere of KOTOR's size then pokes through a skin that matches KOTOR's. This reads, seen from the front, the skin
//! from the lower arch (as `kotor_white` traced it, `top_face_v4_inputs/link8/targets_w`) down to `BELOW` mm under it, over the
//! opening's width, and gives for each eye how far the skin lies inside the sphere: the most, the mean over the skin that lies inside,
//! the share of the band that lies inside, and the same over the outer half of the opening only.
//!
//! `lower_lid_inside <served viewer2 folder> [heads,comma]` prints one line per eye, then the medians.

#[path = "base_build/mesh.rs"]
#[allow(dead_code)]
mod mesh;

use base64::Engine;
use mesh::*;
use serde_json::Value;
use std::path::{Path, PathBuf};

const PX: f64 = 0.1;
const BELOW: f64 = 6.0;

fn floats(b64: &str) -> Vec<f32> {
    let b = base64::engine::general_purpose::STANDARD.decode(b64).expect("base64");
    b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect()
}

fn arr(v: &Value) -> P3 {
    [0, 1, 2].map(|k| v[k].as_f64().unwrap())
}

fn json(p: &Path) -> Value {
    serde_json::from_slice(&read_bytes(p)).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    if v.is_empty() { f64::NAN } else { v[v.len() / 2] }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let served = PathBuf::from(&args[0]);
    let data = Path::new(&std::env::var("HOME").unwrap()).join(".claude/tools/likeness-fit-data");
    let e = f64s(&data.join("sliders/input/base_eyes.bin"));
    let fr = Frame::new([[e[0], e[1], e[2]], [e[3], e[4], e[5]]]);
    let unit = norm(sub(fr.world([1.0, 0.0, 0.0]), fr.world([0.0; 3])));
    let tw = data.join("top_face_v4_inputs/link8/targets_w");
    let parts = json(&served.join("kotor_eye_tris.json"));
    let mut heads: Vec<String> = match args.get(1) {
        Some(s) => s.split(',').map(String::from).collect(),
        None => std::fs::read_dir(&tw).unwrap().filter_map(|d| d.ok()?.file_name().into_string().ok()?.strip_suffix(".json").map(String::from)).collect(),
    };
    heads.sort();
    let (mut most_all, mut share_all, mut outer_all, mut caps) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    println!("head side: most inside, mean where inside, share of the band inside | outer half: most, share");
    for h in &heads {
        let t = json(&tw.join(format!("{h}.json")));
        let head = json(&served.join("data/heads").join(format!("{h}.json")));
        let mut skin: Vec<[P3; 3]> = Vec::new();
        let mut ball: Vec<[P3; 3]> = Vec::new();
        for (mi, m) in head["kotor"]["materials"].as_array().unwrap().iter().enumerate() {
            let pos = floats(m["pos"].as_str().unwrap());
            let set = |k: &str| -> Vec<usize> { parts[h.as_str()][mi][k].as_array().map(|a| a.iter().map(|x| x.as_u64().unwrap() as usize).collect()).unwrap_or_default() };
            let (lid, bl) = (set("lid"), set("ball"));
            for (k, c) in pos.chunks_exact(9).enumerate() {
                let t = [0, 1, 2].map(|j| fr.local([c[3 * j] as f64, c[3 * j + 1] as f64, c[3 * j + 2] as f64]));
                if bl.contains(&k) {
                    ball.push(t);
                } else if !lid.contains(&k) {
                    skin.push(t);
                }
            }
        }
        for side in ["left", "right"] {
            let c = fr.local(arr(&t[side]["ball"]["centre"]));
            let r = t[side]["ball"]["radius"].as_f64().unwrap() / unit;
            let low: Vec<P3> = t[side]["lower"].as_array().unwrap().iter().map(|p| fr.local(arr(p))).collect();
            // the arch runs from the inner corner; the outer half is the half nearer its last point
            let (x0, x1) = (low[0][0], low[low.len() - 1][0]);
            let arch_y = |x: f64| -> Option<f64> {
                low.windows(2).find(|w| (w[0][0] - x) * (w[1][0] - x) <= 0.0 && w[0][0] != w[1][0]).map(|w| w[0][1] + (x - w[0][0]) / (w[1][0] - w[0][0]) * (w[1][1] - w[0][1]))
            };
            // the front-most skin on a grid over the band
            let (lo, hi) = (x0.min(x1), x0.max(x1));
            let ymin = low.iter().map(|p| p[1]).fold(f64::MAX, f64::min) - BELOW - 1.0;
            let ymax = low.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
            let (nx, ny) = (((hi - lo) / PX) as usize + 1, ((ymax - ymin) / PX) as usize + 1);
            let mut z = vec![f64::NEG_INFINITY; nx * ny];
            let mut zb = vec![f64::NEG_INFINITY; nx * ny];
            for (tri, is_ball) in skin.iter().map(|t| (t, false)).chain(ball.iter().map(|t| (t, true))) {
                if tri.iter().all(|p| norm(sub(*p, c)) > 2.0 * r + 10.0) {
                    continue;
                }
                let [a, b, cc] = *tri;
                let den = (b[1] - cc[1]) * (a[0] - cc[0]) + (cc[0] - b[0]) * (a[1] - cc[1]);
                if den.abs() < 1e-12 {
                    continue;
                }
                let bx = |f: fn(f64, f64) -> f64, k: usize| f(f(a[k], b[k]), cc[k]);
                let i0 = (((bx(f64::min, 0) - lo) / PX).floor().max(0.0)) as usize;
                let i1 = (((bx(f64::max, 0) - lo) / PX).ceil().max(0.0) as usize).min(nx - 1);
                let j0 = (((bx(f64::min, 1) - ymin) / PX).floor().max(0.0)) as usize;
                let j1 = (((bx(f64::max, 1) - ymin) / PX).ceil().max(0.0) as usize).min(ny - 1);
                for j in j0..=j1 {
                    for i in i0..=i1 {
                        let (x, y) = (lo + i as f64 * PX, ymin + j as f64 * PX);
                        let w0 = ((b[1] - cc[1]) * (x - cc[0]) + (cc[0] - b[0]) * (y - cc[1])) / den;
                        let w1 = ((cc[1] - a[1]) * (x - cc[0]) + (a[0] - cc[0]) * (y - cc[1])) / den;
                        let w2 = 1.0 - w0 - w1;
                        if w0 >= -1e-9 && w1 >= -1e-9 && w2 >= -1e-9 {
                            let zz = w0 * a[2] + w1 * b[2] + w2 * cc[2];
                            let zs = if is_ball { &mut zb } else { &mut z };
                            if zz > zs[j * nx + i] {
                                zs[j * nx + i] = zz;
                            }
                        }
                    }
                }
            }
            let (mut most, mut sum, mut n_in, mut n) = (0.0f64, 0.0, 0usize, 0usize);
            let (mut most_o, mut n_in_o, mut n_o) = (0.0f64, 0usize, 0usize);
            // where the eyeball cap is the front-most surface, and how far in front of the skin
            let (mut n_cap, mut cap_sum, mut n_cap_o) = (0usize, 0.0, 0usize);
            for i in 0..nx {
                let x = lo + i as f64 * PX;
                let Some(ya) = arch_y(x) else { continue };
                let outer = ((x - x0) / (x1 - x0)) > 0.5;
                for j in 0..ny {
                    let y = ymin + j as f64 * PX;
                    if y > ya || y < ya - BELOW || !z[j * nx + i].is_finite() {
                        continue;
                    }
                    let d = r - norm(sub([x, y, z[j * nx + i]], c));
                    if zb[j * nx + i] > z[j * nx + i] {
                        n_cap += 1;
                        cap_sum += zb[j * nx + i] - z[j * nx + i];
                        if outer {
                            n_cap_o += 1;
                        }
                    }
                    n += 1;
                    if outer {
                        n_o += 1;
                    }
                    if d > 0.0 {
                        most = most.max(d);
                        sum += d;
                        n_in += 1;
                        if outer {
                            most_o = most_o.max(d);
                            n_in_o += 1;
                        }
                    }
                }
            }
            let share = n_in as f64 / n.max(1) as f64;
            let share_o = n_in_o as f64 / n_o.max(1) as f64;
            println!(
                "{h} {side}: {most:.2} mm, {:.2} mm, {:.0}% | {most_o:.2} mm, {:.0}% (radius {r:.1}) | cap in front on {:.0}% ({:.0}% of the outer half), {:.2} mm in front",
                sum / n_in.max(1) as f64,
                100.0 * share,
                100.0 * share_o,
                100.0 * n_cap as f64 / n.max(1) as f64,
                100.0 * n_cap_o as f64 / n_o.max(1) as f64,
                cap_sum / n_cap.max(1) as f64
            );
            caps.push(n_cap_o as f64 / n_o.max(1) as f64);
            most_all.push(most);
            share_all.push(share);
            outer_all.push(most_o);
        }
    }
    println!(
        "median: most inside {:.2} mm, share {:.0}%, outer half's most {:.2} mm, cap in front on {:.0}% of the outer half",
        median(most_all),
        100.0 * median(share_all),
        median(outer_all),
        100.0 * median(caps)
    );
}
