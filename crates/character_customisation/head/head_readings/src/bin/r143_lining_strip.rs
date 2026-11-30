//! Reading 143, the lid's lining under the lower lid. When the eyeball is smaller than the lids, the lower lid stands off it, and at
//! three quarters a strip of the lid's lining shows between the lid's rim and the white (reddish in viewer 2's paint). KOTOR paints its
//! eyes and has no lining, so a head should show no more of it than the thin lid margin every good head shows.
//!
//! Each eye is drawn as a depth map of every triangle of the head and of the eyeball, with pixels of 0.1 mm, seen from the front and from
//! 35 degrees to each side (shots.mjs's three-quarter view), turned about the eyeball's centre. A pixel shows lining when its front-most
//! surface is skin that is not outer skin: a triangle with a hidden vertex or a vertex of the opening's edge or its copies, as reading
//! 138 tells outer skin. The band is the outer half of the lower lid: the columns of the outer half of the lower edge's span (by x, in the
//! turned frame), from BAND_UP (1 mm) over the lower edge down to BAND (3 mm) under it. The strip's width is the band's lining area over
//! that half's width, in mm. An eye's value is its widest over the three views, and a head's value is its wider eye.
//!
//! A head is flagged when its width is over MARK (mm).
//!
//! Usage: `r143_lining_strip <label=build dir[:push dir]> ...`, env `OUT` (json { "flagged": { label: [heads] }, "values": { label: { head:
//! mm } } }), `MARK`, `BAND`, `BAND_UP`, `LINING_BIAS` and `LINING_LOWER` (viewer 2's lining drawn behind the eyeball, `head_readings::lining`), `VIEWS=1` (prints each eye's width in every view). With a folder of pushes after the build dir,
//! the eyeball is the pushed eyeball of `head_eyes::ball` that viewer 2 draws, else the plain sphere. `DUMP=<head>:<build dir>[:<push
//! dir>]` reads that one head and prints which mesh vertices the visible lining in the band touches, per eye and view.

#[path = "mouth_a_common/mod.rs"]
#[allow(dead_code)]
mod common;

use common::*;
use head_readings::io;

const PX: f64 = 0.1;
const HALF: f64 = 22.0;
const NEAR: f64 = 26.0;
const VIEWS: [f64; 3] = [0.0, 35.0, -35.0];

fn env_f64(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn len(a: P3) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

struct Mesh {
    tris: Vec<[usize; 3]>,
    outer: Vec<bool>,
    balls: [Vec<usize>; 2],
    /// each eye's lower edge, from the inner corner to the outer
    lower: [Vec<usize>; 2],
}

fn mesh() -> Mesh {
    let lids = io::json(&data().join("lids/lid_edges.json"));
    let ids = |v: &serde_json::Value| -> Vec<usize> { v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect() };
    let eye = |k: &str| -> (Vec<usize>, Vec<usize>) {
        let e = &lids["eyes"][k];
        let edge = ids(&e["edge"]);
        let share: Vec<f64> = e["share_from_inner_corner"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        let upper: Vec<bool> = e["lid"].as_array().unwrap().iter().map(|x| x.as_str() == Some("upper")).collect();
        let mut lo: Vec<(f64, usize)> = (0..edge.len()).filter(|&i| !upper[i]).map(|i| (share[i], edge[i])).collect();
        lo.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut line = vec![e["inner_corner"].as_u64().unwrap() as usize];
        line.extend(lo.into_iter().map(|x| x.1));
        line.push(e["outer_corner"].as_u64().unwrap() as usize);
        (ids(&e["eyeball_centre_vertices"]), line)
    };
    let (bl, ll) = eye("L");
    let (br, lr) = eye("R");
    let tris: Vec<[usize; 3]> = io::u32s(&data().join("sliders/web/triangles.bin")).as_chunks::<3>().0.iter().map(|c| c.map(|v| v as usize)).collect();
    let input = data().join("sliders/input");
    let group: Vec<usize> = io::u32s(&input.join("group.bin")).iter().map(|&g| g as usize).collect();
    let hidden = io::u8s(&input.join("hidden.bin"));
    let mut on_ball = vec![false; hidden.len()];
    for k in ["L", "R"] {
        for v in ids(&lids["eyes"][k]["edge"]) {
            on_ball[group[v]] = true;
        }
        for pair in lids["eyes"][k]["edge_copies"].as_array().unwrap() {
            for v in ids(pair) {
                on_ball[group[v]] = true;
            }
        }
    }
    let outer = tris.iter().map(|t| t.iter().all(|&v| hidden[group[v]] == 0 && !on_ball[group[v]])).collect();
    Mesh { tris, outer, balls: [bl, br], lower: [ll, lr] }
}

/// A point turned by `yaw` degrees about the vertical line through c, then taken relative to c.
fn turn(q: P3, c: P3, yaw: f64) -> P3 {
    let (s, co) = yaw.to_radians().sin_cos();
    let d = sub(q, c);
    [co * d[0] + s * d[2], d[1], -s * d[0] + co * d[2]]
}

/// Draws a triangle into a depth map of n by n pixels round the origin, keeping the front-most depth and its label.
fn raster(zb: &mut [f64], lab: &mut [u8], idx: &mut [usize], n: usize, t: [P3; 3], l: u8, ti: usize) {
    let [a, b, c] = t;
    let (x0, x1) = (a[0].min(b[0]).min(c[0]), a[0].max(b[0]).max(c[0]));
    let (y0, y1) = (a[1].min(b[1]).min(c[1]), a[1].max(b[1]).max(c[1]));
    if x1 < -HALF || x0 > HALF || y1 < -HALF || y0 > HALF {
        return;
    }
    let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
    if den.abs() < 1e-12 {
        return;
    }
    let i0 = ((x0 + HALF) / PX).floor().max(0.0) as usize;
    let i1 = (((x1 + HALF) / PX).ceil() as usize).min(n - 1);
    let j0 = ((y0 + HALF) / PX).floor().max(0.0) as usize;
    let j1 = (((y1 + HALF) / PX).ceil() as usize).min(n - 1);
    for j in j0..=j1 {
        let y = -HALF + (j as f64 + 0.5) * PX;
        for i in i0..=i1 {
            let x = -HALF + (i as f64 + 0.5) * PX;
            let w0 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
            let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
            let w2 = 1.0 - w0 - w1;
            if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                let k = j * n + i;
                if z > zb[k] {
                    zb[k] = z;
                    lab[k] = l;
                    idx[k] = ti;
                }
            }
        }
    }
}

const SKIN: u8 = 1;
const LINING: u8 = 2;
const BALL: u8 = 3;

/// Each eye's strip width in each view, in mm.
fn read(m: &Mesh, p: &[P3], balls: &[Vec<[P3; 3]>; 2], band: [f64; 2], dump: Option<&std::sync::Mutex<Vec<(usize, usize, usize)>>>) -> [[f64; 3]; 2] {
    let n = (2.0 * HALF / PX) as usize;
    let mut out = [[0.0; 3]; 2];
    let bias = head_readings::lining::bias(p);
    for e in 0..2 {
        let ring = &m.balls[e];
        let k = ring.len() as f64;
        let c = ring.iter().fold([0.0; 3], |s, &v| [s[0] + p[v][0] / k, s[1] + p[v][1] / k, s[2] + p[v][2] / k]);
        for (vi, &yaw) in VIEWS.iter().enumerate() {
            let q: Vec<P3> = p.iter().map(|x| turn(*x, c, yaw)).collect();
            let bias = bias.as_deref();
            let mut zb = vec![f64::NEG_INFINITY; n * n];
            let mut lab = vec![0u8; n * n];
            let mut idx = vec![usize::MAX; n * n];
            for (ti, (t, &outer)) in m.tris.iter().zip(&m.outer).enumerate() {
                let mut tri = t.map(|v| q[v]);
                if tri.iter().any(|x| len(*x) > NEAR) {
                    continue;
                }
                if let Some(b) = bias {
                    for (k, &v) in t.iter().enumerate() {
                        tri[k][2] -= b[v];
                    }
                }
                raster(&mut zb, &mut lab, &mut idx, n, tri, if outer { SKIN } else { LINING }, ti);
            }
            for t in &balls[e] {
                raster(&mut zb, &mut lab, &mut idx, n, t.map(|x| turn(x, c, yaw)), BALL, usize::MAX);
            }
            // the lower edge in the turned frame, and the outer half of its span
            let line: Vec<[f64; 2]> = m.lower[e].iter().map(|&v| [q[v][0], q[v][1]]).collect();
            let (x_in, x_out) = (line[0][0], line[line.len() - 1][0]);
            let mid = 0.5 * (x_in + x_out);
            let (lo, hi) = (mid.min(x_out), mid.max(x_out));
            let y_at = |x: f64| -> Option<f64> {
                let mut y = None::<f64>;
                for w in line.windows(2) {
                    if (w[0][0] - x) * (w[1][0] - x) <= 0.0 && w[0][0] != w[1][0] {
                        let v = w[0][1] + (x - w[0][0]) / (w[1][0] - w[0][0]) * (w[1][1] - w[0][1]);
                        y = Some(y.map_or(v, |o: f64| o.min(v)));
                    }
                }
                y
            };
            let mut area = 0.0;
            for i in 0..n {
                let x = -HALF + (i as f64 + 0.5) * PX;
                if x < lo || x > hi {
                    continue;
                }
                let Some(yl) = y_at(x) else { continue };
                for j in 0..n {
                    let y = -HALF + (j as f64 + 0.5) * PX;
                    if y >= yl - band[0] && y <= yl + band[1] && lab[j * n + i] == LINING {
                        area += PX * PX;
                        if let Some(d) = dump {
                            d.lock().unwrap().push((e, vi, idx[j * n + i]));
                        }
                    }
                }
            }
            out[e][vi] = area / (hi - lo).max(1.0);
        }
    }
    out
}

/// Each eye's eyeball as triangles in the head frame: pushed by `file` (`head_eyes::ball`) when given, else the plain sphere.
fn eyeballs(m: &Mesh, fr: &Frame, raw: &[P3], file: Option<&std::path::Path>) -> [Vec<[P3; 3]>; 2] {
    let push = file.map(|f| head_eyes::ball::read(&std::fs::read(f).unwrap_or_else(|e| panic!("{}: {e}", f.display()))));
    let tris = head_eyes::ball::triangles();
    [0, 1].map(|e| {
        let ring: Vec<u32> = m.balls[e].iter().map(|&v| v as u32).collect();
        let k = ring.len() as f64;
        let c = ring.iter().fold([0.0; 3], |s, &v| [0, 1, 2].map(|a| s[a] + raw[v as usize][a] / k));
        let pu = push.as_ref().map_or(&[][..], |p| p[e].as_slice());
        let pts: Vec<P3> = head_eyes::ball::points(c, head_eyes::piece::eyeball_radius(raw, &ring) / 1000.0, pu).iter().map(|x| fr.local(*x)).collect();
        tris.iter().map(|t| t.map(|v| pts[v as usize])).collect()
    })
}

fn main() {
    // DUMP=<head>:<build dir>[:<push dir>] prints, per eye and view, how many band pixels each lining triangle's vertices cover
    if let Ok(spec) = std::env::var("DUMP") {
        let parts: Vec<&str> = spec.split(':').collect();
        let (h, d) = (parts[0], std::path::PathBuf::from(parts[1]));
        let fr = Frame::load();
        let m = mesh();
        let p = fr.read_dir(&d, h);
        let raw: Vec<P3> = io::f32s(&d.join(format!("{h}.bin"))).as_chunks::<3>().0.iter().map(|c| [c[0] as f64, c[1] as f64, c[2] as f64]).collect();
        let file = parts.get(2).map(|l| std::path::PathBuf::from(l).join(format!("{h}.bin")));
        let out = std::sync::Mutex::new(Vec::new());
        let r = read(&m, &p, &eyeballs(&m, &fr, &raw, file.as_deref()), [env_f64("BAND", 3.0), env_f64("BAND_UP", 1.0)], Some(&out));
        println!("{h}: {r:?}");
        let mut count: std::collections::BTreeMap<(usize, usize, usize), usize> = std::collections::BTreeMap::new();
        for (e, vi, t) in out.into_inner().unwrap() {
            for v in m.tris[t] {
                *count.entry((e, vi, v)).or_default() += 1;
            }
        }
        for ((e, vi, v), c) in count {
            if c > 20 {
                println!("eye {e} view {vi} vertex {v} px {c} at {:?}", p[v].map(|x| (x * 10.0).round() / 10.0));
            }
        }
        return;
    }
    let mark = env_f64("MARK", 0.5);
    let band = [env_f64("BAND", 3.0), env_f64("BAND_UP", 1.0)];
    let show = std::env::var("VIEWS").is_ok();
    let fr = Frame::load();
    let m = mesh();
    let (mut values, mut flagged) = (serde_json::Map::new(), serde_json::Map::new());
    for a in std::env::args().skip(1) {
        let (lab, spec) = labelled(&a);
        let spec = spec.to_string_lossy().to_string();
        let (d, pushes) = match spec.split_once(':') {
            Some((d, l)) => (std::path::PathBuf::from(d), Some(std::path::PathBuf::from(l))),
            None => (std::path::PathBuf::from(&spec), None),
        };
        let hs: Vec<String> = heads().into_iter().filter(|h| d.join(format!("{h}.bin")).exists()).collect();
        let rows: Vec<[[f64; 3]; 2]> = std::thread::scope(|s| {
            let jobs: Vec<_> = hs
                .chunks(hs.len().div_ceil(std::thread::available_parallelism().map_or(4, |n| n.get())).max(1))
                .map(|chunk| {
                    let (d, pushes, m, fr) = (&d, &pushes, &m, &fr);
                    s.spawn(move || {
                        chunk
                            .iter()
                            .map(|h| {
                                let p = fr.read_dir(d, h);
                                let raw: Vec<P3> = io::f32s(&d.join(format!("{h}.bin"))).as_chunks::<3>().0.iter().map(|c| [c[0] as f64, c[1] as f64, c[2] as f64]).collect();
                                let file = pushes.as_ref().map(|l| l.join(format!("{h}.bin")));
                                read(m, &p, &eyeballs(m, fr, &raw, file.as_deref()), band, None)
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
        });
        let (mut per, mut flags, mut names, mut vals) = (serde_json::Map::new(), Vec::new(), Vec::new(), Vec::new());
        for (h, r) in hs.iter().zip(&rows) {
            let w = r.iter().map(|v| v.iter().copied().fold(0.0, f64::max)).fold(0.0, f64::max);
            if show {
                println!("{h}: L {:.2} {:.2} {:.2}, R {:.2} {:.2} {:.2}", r[0][0], r[0][1], r[0][2], r[1][0], r[1][1], r[1][2]);
            }
            if w > mark {
                flags.push(format!("{h} ({w:.2} mm)"));
                names.push(h.clone());
            }
            vals.push(w);
            per.insert(h.clone(), serde_json::json!(w));
        }
        println!("{lab}: lining under the lower lid {:.2} mm wide on a typical head; {} heads flagged: {}", median(&vals), flags.len(), flags.join(", "));
        flagged.insert(lab.clone(), serde_json::json!(names));
        values.insert(lab, serde_json::Value::Object(per));
    }
    if let Ok(path) = std::env::var("OUT") {
        std::fs::write(path, serde_json::to_string(&serde_json::json!({ "flagged": flagged, "values": values })).unwrap()).unwrap();
    }
}
