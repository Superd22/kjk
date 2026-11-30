//! The eyeballs of a solved set fitted to the skin: the eyeball follows the lids, never the lids the eyeball.
//!
//! The solve places each eyeball at KOTOR's eyeball and sizes it to KOTOR's. The eyeball sliders (base_build's `eyes.size.skin` false)
//! move the eyeball's own 8 vertices only, so a KOTOR-sized eyeball can show through our skin. For each eye this step keeps the solved
//! size if no point of the plain eyeball shows in front of the outer skin outside the opening, as reading 138 looks
//! (`head_eyes::ball::shows`). Otherwise it moves the eyeball back, with its "Depth" slider, by the least that hides it, up to `BACK`
//! mm (8). If that is not enough, it shrinks the eyeball at `BACK` with its "Size" slider until it is hidden. With `SIZE_FIRST=1` it first
//! shrinks the eyeball round its own centre, to the largest size that hides it, and moves it back only when even the smallest size shows.
//! Shrinking round the centre keeps the opening's reach round the eyeball (reading 142), which a move back loses. It rewrites each
//! `<head>.bin` and the two values in `values.json`, so the head is still its base plus its values. eyeball_lift runs after it.
//!
//! With `CORNER_FREE=<degrees>`, the points within that angle of the outer corner do not count (`Push::corner_free`): the eyeball
//! gives way there in eyeball_lift instead (`DENT`, `CAP`). With `LOWER_FREE=1`, the points under the outer half of the lower lid do
//! not count either (`Push::lower_free`), and with `LOWER_FREE=2` those under the whole lower lid.
//!
//! With `UPPER_CLEAR=<mm>` and `SIZE_FIRST=1`, the eyeball also shrinks until every vertex of the upper lid's edge but the corners lies
//! at least that far outside it, so the upper lid piece lies behind the lid's roll.
//!
//! Usage: `eyeball_fit <set dir>`. Inputs are read under `~/.claude/tools/likeness-fit-data` (`LIKENESS_DATA` overrides it).

use head_eyes::ball::{shows, Eye, Push};
use head_eyes::piece::{build, eyeball_radius, EyeEdge, LidRig, Settings, V3};
use std::path::{Path, PathBuf};

fn data() -> PathBuf {
    std::env::var("LIKENESS_DATA").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").expect("HOME")).join(".claude/tools/likeness-fit-data"))
}

fn bytes(p: &Path) -> Vec<u8> {
    std::fs::read(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn json(p: &Path) -> serde_json::Value {
    serde_json::from_slice(&bytes(p)).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn main() {
    let set = PathBuf::from(std::env::args().nth(1).expect("usage: eyeball_fit <set dir>"));
    let back: f64 = std::env::var("BACK").ok().map_or(8.0, |s| s.parse().expect("BACK"));
    let size_first = std::env::var("SIZE_FIRST").is_ok_and(|s| s == "1");
    let upper_clear: Option<f64> = std::env::var("UPPER_CLEAR").ok().map(|s| s.parse().expect("UPPER_CLEAR"));
    let d = data();
    let lids = json(&d.join("lids/lid_edges.json"));
    let u = |v: &serde_json::Value| v.as_u64().unwrap() as u32;
    let edges: Vec<EyeEdge> = ["L", "R"]
        .iter()
        .map(|k| {
            let e = &lids["eyes"][*k];
            EyeEdge {
                edge: e["edge"].as_array().unwrap().iter().map(u).collect(),
                upper: e["lid"].as_array().unwrap().iter().map(|v| v.as_str() == Some("upper")).collect(),
                inner_corner: u(&e["inner_corner"]),
                outer_corner: u(&e["outer_corner"]),
                centre: e["eyeball_centre_vertices"].as_array().unwrap().iter().map(u).collect(),
                temple_plus_x: e["temple_is_plus_x"].as_bool().unwrap(),
            }
        })
        .collect();
    let tris: Vec<[u32; 3]> = bytes(&d.join("sliders/web/triangles.bin")).as_chunks::<12>().0.iter().map(|c| [0, 1, 2].map(|k| u32::from_le_bytes(c[4 * k..4 * k + 4].try_into().unwrap()))).collect();
    let mut values = json(&set.join("values.json"));
    let start = values["start"].as_str().expect("values.json start").to_string();
    let bases = set.parent().unwrap().join(&start);
    let base: Vec<V3> = bytes(&bases.join("base.bin")).as_chunks::<24>().0.iter().map(|c| [0, 1, 2].map(|k| f64::from_le_bytes(c[8 * k..8 * k + 8].try_into().unwrap()))).collect();
    let rig = LidRig::new(&tris, &base, &edges);
    // reading 138's head frame, as eyeball_lift builds it
    let be: Vec<f64> = bytes(&d.join("sliders/input/base_eyes.bin")).as_chunks::<8>().0.iter().map(|c| f64::from_le_bytes(*c)).collect();
    let axes = {
        let mut x = [be[0] - be[3], be[1] - be[4], be[2] - be[5]];
        let l = (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt();
        x = x.map(|v| v / l);
        let mut y = [-x[1] * x[0], 1.0 - x[1] * x[1], -x[1] * x[2]];
        let l = (y[0] * y[0] + y[1] * y[1] + y[2] * y[2]).sqrt();
        y = y.map(|v| v / l);
        let mut z = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        if z[2] < 0.0 {
            z = z.map(|v| -v);
        }
        [x, y, z]
    };
    // outer skin, as reading 138 and eyeball_lift count it
    let input = d.join("sliders/input");
    let group: Vec<usize> = bytes(&input.join("group.bin")).as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c) as usize).collect();
    let hidden_v = bytes(&input.join("hidden.bin"));
    let mut on_edge = vec![false; hidden_v.len()];
    for k in ["L", "R"] {
        for v in lids["eyes"][k]["edge"].as_array().unwrap() {
            on_edge[group[u(v) as usize]] = true;
        }
        for pair in lids["eyes"][k]["edge_copies"].as_array().unwrap() {
            for v in pair.as_array().unwrap() {
                on_edge[group[u(v) as usize]] = true;
            }
        }
    }
    let outer_tri: Vec<bool> = tris.iter().map(|t| t.iter().all(|&v| hidden_v[group[v as usize]] == 0 && !on_edge[group[v as usize]])).collect();
    let rings: Vec<Vec<u32>> = ["L", "R"]
        .iter()
        .map(|k| {
            let e = &lids["eyes"][*k];
            let share: Vec<f64> = e["share_from_inner_corner"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
            let edge: Vec<u32> = e["edge"].as_array().unwrap().iter().map(u).collect();
            let upper: Vec<bool> = e["lid"].as_array().unwrap().iter().map(|v| v.as_str() == Some("upper")).collect();
            let mut up: Vec<(f64, u32)> = (0..edge.len()).filter(|&i| upper[i]).map(|i| (share[i], edge[i])).collect();
            let mut lo: Vec<(f64, u32)> = (0..edge.len()).filter(|&i| !upper[i]).map(|i| (share[i], edge[i])).collect();
            up.sort_by(|a, b| a.0.total_cmp(&b.0));
            lo.sort_by(|a, b| b.0.total_cmp(&a.0));
            up.into_iter().chain(lo).map(|x| x.1).collect()
        })
        .collect();
    let file = json(&bases.join("sliders/eyes/sliders_eyeball.json"));
    // (value key, vertices, moves, low, high) of each eyeball slider
    let sliders: Vec<(String, Vec<usize>, Vec<V3>, f64, f64)> = file["sliders"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            let vs: Vec<usize> = s["vertices"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect();
            let mv: Vec<f64> = s["moves"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
            (format!("eyeball:{}", s["name"].as_str().unwrap()), vs, mv.as_chunks::<3>().0.to_vec(), s["low"].as_f64().unwrap(), s["high"].as_f64().unwrap())
        })
        .collect();
    let mut names: Vec<String> = std::fs::read_dir(&set).expect("set dir").filter_map(|e| e.ok()?.file_name().to_str()?.strip_suffix(".bin").map(String::from)).collect();
    names.sort();
    let mut push = Push::default();
    push.corner_free = std::env::var("CORNER_FREE").ok().map_or(0.0, |v| v.parse().expect("CORNER_FREE"));
    push.lower_free = std::env::var("LOWER_FREE").is_ok_and(|v| v == "1" || v == "2");
    push.lower_whole = std::env::var("LOWER_FREE").is_ok_and(|v| v == "2");
    let one = |h: &String, vals: &serde_json::Value| -> (Vec<V3>, Vec<(String, f64)>, String) {
        let mut head: Vec<V3> = bytes(&set.join(format!("{h}.bin"))).as_chunks::<12>().0.iter().map(|c| [0, 1, 2].map(|k| f64::from(f32::from_le_bytes(c[4 * k..4 * k + 4].try_into().unwrap())))).collect();
        let pieces = build(&rig, &head, &Settings::default());
        let mut hidden = vec![false; tris.len()];
        for p in &pieces {
            for &f in &p.hidden_faces {
                hidden[f as usize] = true;
            }
        }
        let kept: Vec<usize> = (0..tris.len()).filter(|&t| !hidden[t]).collect();
        let mut drawn: Vec<[V3; 3]> = kept.iter().map(|&t| tris[t].map(|v| head[v as usize])).collect();
        let mut outer: Vec<bool> = kept.iter().map(|&t| outer_tri[t]).collect();
        for p in &pieces {
            drawn.extend(p.triangles.iter().map(|t| t.map(|v| p.positions[v as usize].map(f64::from))));
        }
        outer.resize(drawn.len(), false);
        let mut set_values = Vec::new();
        let mut line = format!("{h}:");
        for (e, ed) in edges.iter().enumerate() {
            let side = ["left", "right"][e];
            let find = |name: &str| sliders.iter().find(|s| s.0 == format!("eyeball:{name} ({side})")).unwrap_or_else(|| panic!("the eyeball's {name} slider"));
            let (sz, dp) = (find("Size"), find("Depth"));
            let val = |k: &str| vals[k].as_f64().unwrap_or(0.0);
            let (now, dnow) = (val(&sz.0), val(&dp.0));
            // the head with the size at x and the eyeball moved back by t mm
            let at = |x: f64, t: f64| -> Vec<V3> {
                let mut g = head.clone();
                for (v, m) in sz.1.iter().zip(&sz.2) {
                    g[*v] = [0, 1, 2].map(|a| g[*v][a] + (x - now) * m[a]);
                }
                for (v, m) in dp.1.iter().zip(&dp.2) {
                    g[*v] = [0, 1, 2].map(|a| g[*v][a] - t * m[a]);
                }
                g
            };
            let opening_of = |g: &[V3]| -> Vec<V3> { rings[e].iter().map(|&v| g[v as usize]).collect() };
            let shown = |x: f64, t: f64| -> usize {
                let g = at(x, t);
                let k = ed.centre.len() as f64;
                let c = ed.centre.iter().fold([0.0; 3], |s, &v| [0, 1, 2].map(|a| s[a] + g[v as usize][a] / k));
                let opening = opening_of(&g);
                shows(&Eye { centre: c, radius: eyeball_radius(&g, &ed.centre) / 1000.0, lids: &drawn, outer: &outer, opening: &opening, axes }, &push, 3)
            };
            let r0 = eyeball_radius(&at(now, 0.0), &ed.centre);
            // a few points show whatever the eyeball's size and place: the views' folded edges, which reading 138's areas leave out.
            // So the eyeball counts as hidden when no more than 3 points above that floor show.
            let floor = shown(sz.3, back).min(shown(sz.3, 0.0));
            let shown = |x: f64, t: f64| shown(x, t).saturating_sub(floor + 3);
            // with UPPER_CLEAR, every vertex of the upper lid's edge but the corners lies at least that far outside the plain eyeball,
            // so the upper lid piece, which wraps the eyeball, lies behind the lid's roll and does not show as a band in front of it
            let upper_ok = |x: f64| -> bool {
                let Some(clear) = upper_clear else { return true };
                let g = at(x, 0.0);
                let k = ed.centre.len() as f64;
                let c = ed.centre.iter().fold([0.0; 3], |s, &v| [0, 1, 2].map(|a| s[a] + g[v as usize][a] / k));
                let r = eyeball_radius(&g, &ed.centre);
                ed.edge.iter().zip(&ed.upper).filter(|(v, up)| **up && **v != ed.inner_corner && **v != ed.outer_corner).all(|(&v, _)| {
                    1000.0 * dot(sub(g[v as usize], c), sub(g[v as usize], c)).sqrt() - r >= clear
                })
            };
            let s0 = shown(now, 0.0);
            let (mut x, mut t) = (now, 0.0);
            if size_first && (s0 > 0 || !upper_ok(now)) && shown(sz.3, 0.0) == 0 && upper_ok(sz.3) {
                // with SIZE_FIRST the eyeball shrinks round its centre, which keeps the opening's reach round the eyeball, to the
                // largest size that hides it
                let (mut lo, mut hi) = (sz.3, now);
                for _ in 0..10 {
                    let mid = 0.5 * (lo + hi);
                    if shown(mid, 0.0) == 0 && upper_ok(mid) { lo = mid } else { hi = mid }
                }
                x = lo;
            } else if s0 > 0 {
                // the least move back that hides it, to a quarter mm
                let mut found = None;
                let mut prev = 0.0;
                let mut step = 1.0_f64;
                while step <= back + 1e-9 {
                    let tt = step.min(back);
                    if shown(now, tt) == 0 {
                        let (mut lo_t, mut hi_t) = (prev, tt);
                        for _ in 0..2 {
                            let mid = 0.5 * (lo_t + hi_t);
                            if shown(now, mid) == 0 { hi_t = mid } else { lo_t = mid }
                        }
                        found = Some(hi_t);
                        break;
                    }
                    prev = tt;
                    step += 1.0;
                }
                match found {
                    Some(tt) => t = tt,
                    None => {
                        t = back;
                        let (mut lo, mut hi) = (sz.3, now);
                        if shown(lo, t) > 0 {
                            x = lo;
                        } else {
                            for _ in 0..8 {
                                let mid = 0.5 * (lo + hi);
                                if shown(mid, t) == 0 { lo = mid } else { hi = mid }
                            }
                            x = lo;
                        }
                    }
                }
            }
            let g = at(x, t);
            let r1 = eyeball_radius(&g, &ed.centre);
            head = g;
            set_values.push((sz.0.clone(), x));
            set_values.push((dp.0.clone(), dnow - t));
            line += &format!(" {} {r0:.2} -> {r1:.2} mm, {t:.2} mm back ({s0} points showed)", ["L", "R"][e]);
        }
        (head, set_values, line)
    };
    let jobs = std::thread::available_parallelism().map_or(4, |n| n.get());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let vals = values["values"].clone();
    let mut out: Vec<Option<(Vec<V3>, Vec<(String, f64)>, String)>> = vec![None; names.len()];
    let results = std::sync::Mutex::new(&mut out);
    std::thread::scope(|sc| {
        for _ in 0..jobs {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= names.len() {
                    break;
                }
                let r = one(&names[i], &vals[names[i].as_str()]);
                results.lock().unwrap()[i] = Some(r);
            });
        }
    });
    for (h, r) in names.iter().zip(out) {
        let (head, set_values, line) = r.unwrap();
        for (k, x) in set_values {
            values["values"][h.as_str()][k.as_str()] = serde_json::json!(x);
        }
        let bin: Vec<u8> = head.iter().flat_map(|p| p.iter().flat_map(|&x| (x as f32).to_le_bytes())).collect();
        std::fs::write(set.join(format!("{h}.bin")), bin).expect("head");
        println!("{line}");
    }
    std::fs::write(set.join("values.json"), serde_json::to_string(&values).unwrap()).expect("values.json");
}
