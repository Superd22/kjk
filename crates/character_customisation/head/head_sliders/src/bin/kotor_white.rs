//! KOTOR's eye openings, traced from the white of the eye that shows.
//!
//! Link 8's outlines (`top_face_v4_inputs/link8/targets_c`) were read where a fitted sphere stood in front of KOTOR's skin, seen from the
//! front, then averaged into 72 bins round the opening's middle, smoothed over about 2 mm and moved onto the sphere. Each step moves the
//! line off the edge of the white that KOTOR's own eyeball shows. This command reads the white straight from KOTOR's meshes as viewer 2
//! draws them (`viewer2/data/heads/<head>.json`): the place, seen from the front, where KOTOR's eyeball triangles stand in front of its
//! skin. The skin is the face: the connected piece of the mesh with the most triangles round the eye, without KOTOR's 3D eyelid pieces
//! (`kotor_eye_tris.json`). Hair, lash cards and other pieces do not hide the eyeball, as the lash strip is hidden in every comparison.
//! The eyeball is its triangles that lie on its sphere. Gaps in the white narrower than 1.2 mm close, and slivers narrower than 0.3 mm
//! go. Its outline is traced pixel by pixel at `PX` mm, smoothed
//! over `SIGMA` mm along the line to take out the pixel steps, and each point takes the eyeball's depth there, so the outline lies on
//! KOTOR's eyeball. It is split into the upper and the lower arch at its innermost and outermost points.
//!
//! `kotor_white <served viewer2 folder> <out dir> [--sphere]` writes `<out dir>/<head>.json` in link 8's format ({ "left": { "upper",
//! "lower", "ball" }, "right": ... }, each arch 161 points from the inner corner, metres in the kit's frame; "ball" is KOTOR's eyeball's
//! sphere fitted to its triangles, { "centre", "radius" } in metres). With `--sphere`, the eyeball is link 8's
//! fitted sphere (`kballs_rim`, through link 8's outline) instead of KOTOR's eyeball mesh, to show what the sphere alone changes.

#[path = "base_build/mesh.rs"]
#[allow(dead_code)]
mod mesh;

use base64::Engine;
use mesh::*;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const PX: f64 = 0.04;
const HALF: f64 = 22.0;
const SIGMA: f64 = 0.15;
const SAMPLES: usize = 161;
/// On a head whose extra pieces are its lid, a piece hides the eyeball only within this many mm in front of it, and the white's
/// opening radius is LID_OPEN.
const NEAR: f64 = 4.0;
const LID_OPEN: f64 = 0.4;
/// The closing and opening radii of the white, in mm.
const CLOSE: f64 = 0.6;
const OPEN: f64 = 0.15;

/// The mask grown by a disc of radius r pixels (separable square passes are not round, so the disc is walked row by row).
fn dilate(m: &[bool], n: usize, r: i64) -> Vec<bool> {
    let mut out = vec![false; n * n];
    let span: Vec<i64> = (-r..=r).map(|dy| ((r * r - dy * dy) as f64).sqrt().floor() as i64).collect();
    for j in 0..n as i64 {
        for i in 0..n as i64 {
            if !m[(j * n as i64 + i) as usize] {
                continue;
            }
            for (k, dy) in (-r..=r).enumerate() {
                let y = j + dy;
                if y < 0 || y >= n as i64 {
                    continue;
                }
                let w = span[k];
                for x in (i - w).max(0)..=(i + w).min(n as i64 - 1) {
                    out[(y * n as i64 + x) as usize] = true;
                }
            }
        }
    }
    out
}

fn erode(m: &[bool], n: usize, r: i64) -> Vec<bool> {
    let inv: Vec<bool> = m.iter().map(|x| !x).collect();
    dilate(&inv, n, r).iter().map(|x| !x).collect()
}

fn floats(b64: &str) -> Vec<f32> {
    let b = base64::engine::general_purpose::STANDARD.decode(b64).expect("base64");
    b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect()
}

/// A depth map seen from the front (largest z in front), over x and y in [-HALF, HALF] round the origin.
struct Depth {
    n: usize,
    z: Vec<f64>,
}

impl Depth {
    fn new() -> Depth {
        let n = (2.0 * HALF / PX) as usize;
        Depth { n, z: vec![f64::NEG_INFINITY; n * n] }
    }

    fn at(&self, i: usize, j: usize) -> f64 {
        self.z[j * self.n + i]
    }

    /// The pixel's centre: column i from the left (x), row j from the top (y down).
    fn xy(&self, i: f64, j: f64) -> [f64; 2] {
        [-HALF + (i + 0.5) * PX, HALF - (j + 0.5) * PX]
    }

    fn tri(&mut self, t: [P3; 3]) {
        let col = |x: f64| (x + HALF) / PX - 0.5;
        let row = |y: f64| (HALF - y) / PX - 0.5;
        let (x0, x1) = (t.iter().map(|p| col(p[0])).fold(f64::MAX, f64::min), t.iter().map(|p| col(p[0])).fold(f64::MIN, f64::max));
        let (y0, y1) = (t.iter().map(|p| row(p[1])).fold(f64::MAX, f64::min), t.iter().map(|p| row(p[1])).fold(f64::MIN, f64::max));
        if x1 < 0.0 || y1 < 0.0 || x0 > self.n as f64 || y0 > self.n as f64 {
            return;
        }
        let [a, b, c] = t;
        let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if den.abs() < 1e-12 {
            return;
        }
        for j in (y0.ceil().max(0.0) as usize)..=(y1.floor().min(self.n as f64 - 1.0) as usize) {
            for i in (x0.ceil().max(0.0) as usize)..=(x1.floor().min(self.n as f64 - 1.0) as usize) {
                let [x, y] = self.xy(i as f64, j as f64);
                let w0 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
                let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
                let w2 = 1.0 - w0 - w1;
                if w0 >= -1e-9 && w1 >= -1e-9 && w2 >= -1e-9 {
                    let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                    let k = j * self.n + i;
                    if z > self.z[k] {
                        self.z[k] = z;
                    }
                }
            }
        }
    }
}

/// The outer boundary of the component of `mask` holding pixel `start`, as pixels in order (Moore neighbour tracing).
fn boundary(mask: &[bool], n: usize, start: usize) -> Vec<(usize, usize)> {
    // the component, then its topmost-leftmost pixel
    let mut comp = vec![false; n * n];
    let mut stack = vec![start];
    comp[start] = true;
    while let Some(k) = stack.pop() {
        let (i, j) = (k % n, k / n);
        for (di, dj) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
            let (a, b) = (i as i64 + di, j as i64 + dj);
            if a < 0 || b < 0 || a >= n as i64 || b >= n as i64 {
                continue;
            }
            let q = b as usize * n + a as usize;
            if mask[q] && !comp[q] {
                comp[q] = true;
                stack.push(q);
            }
        }
    }
    let first = comp.iter().position(|&c| c).unwrap();
    let inside = |i: i64, j: i64| i >= 0 && j >= 0 && i < n as i64 && j < n as i64 && comp[j as usize * n + i as usize];
    // the 8 neighbours clockwise from west (y down)
    let dirs: [(i64, i64); 8] = [(-1, 0), (-1, -1), (0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1)];
    let s = ((first % n) as i64, (first / n) as i64);
    let mut out = vec![(s.0 as usize, s.1 as usize)];
    let (mut p, mut back) = (s, 0usize);
    loop {
        let mut found = None;
        for k in 0..8 {
            let d = (back + 1 + k) % 8;
            let q = (p.0 + dirs[d].0, p.1 + dirs[d].1);
            if inside(q.0, q.1) {
                found = Some((q, d));
                break;
            }
        }
        let Some((q, d)) = found else { break };
        // the next search starts from the neighbour before q, seen from q
        back = (d + 4) % 8;
        back = (back + 1) % 8;
        p = q;
        if p == s && out.len() > 2 {
            break;
        }
        out.push((p.0 as usize, p.1 as usize));
        if out.len() > 8 * n * n {
            break;
        }
    }
    out
}

fn resample(a: &[P3], n: usize) -> Vec<P3> {
    let mut s = vec![0.0];
    for w in a.windows(2) {
        s.push(s.last().unwrap() + norm(sub(w[1], w[0])));
    }
    let total = *s.last().unwrap();
    (0..n)
        .map(|k| {
            let t = total * k as f64 / (n - 1) as f64;
            let i = s.partition_point(|&x| x < t).clamp(1, a.len() - 1);
            let f = if s[i] > s[i - 1] { ((t - s[i - 1]) / (s[i] - s[i - 1])).clamp(0.0, 1.0) } else { 0.0 };
            add(a[i - 1], scale(sub(a[i], a[i - 1]), f))
        })
        .collect()
}

fn arr(v: &Value) -> P3 {
    [v[0].as_f64().unwrap(), v[1].as_f64().unwrap(), v[2].as_f64().unwrap()]
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let served = PathBuf::from(&args[0]);
    let out = PathBuf::from(&args[1]);
    let use_sphere = args.iter().any(|a| a == "--sphere");
    std::fs::create_dir_all(&out).unwrap();
    let data = std::env::var("LIKENESS_DATA").map(PathBuf::from).unwrap_or_else(|_| Path::new(&std::env::var("HOME").unwrap()).join(".claude/tools/likeness-fit-data"));
    let e = f64s(&data.join("sliders/input/base_eyes.bin"));
    let fr = Frame::new([[e[0], e[1], e[2]], [e[3], e[4], e[5]]]);
    let link8 = data.join("top_face_v4_inputs/link8");
    let parts: Value = serde_json::from_slice(&read_bytes(&served.join("kotor_eye_tris.json"))).unwrap();
    let exceptions: Value = serde_json::from_slice(&read_bytes(&link8.join("eye_exceptions.json"))).unwrap();
    let mut heads: Vec<String> = std::fs::read_dir(link8.join("kballs_rim")).unwrap().filter_map(|d| d.ok()?.file_name().into_string().ok()?.strip_suffix(".json").map(String::from)).collect();
    heads.sort();
    for h in &heads {
        let balls: Value = serde_json::from_slice(&read_bytes(&link8.join("kballs_rim").join(format!("{h}.json")))).unwrap();
        let old: Value = serde_json::from_slice(&read_bytes(&link8.join("targets_c").join(format!("{h}.json")))).unwrap();
        let head: Value = serde_json::from_slice(&read_bytes(&served.join("data/heads").join(format!("{h}.json")))).unwrap();
        let mats = head["kotor"]["materials"].as_array().unwrap();
        // every triangle, head-frame mm, and whether it is skin, eyeball or a lid piece
        let mut skin: Vec<[P3; 3]> = Vec::new();
        let mut ball: Vec<[P3; 3]> = Vec::new();
        let mut lids: Vec<[P3; 3]> = Vec::new();
        for (mi, m) in mats.iter().enumerate() {
            let pos = floats(m["pos"].as_str().unwrap());
            let set = |k: &str| -> Vec<usize> { parts[h.as_str()][mi][k].as_array().map(|a| a.iter().map(|x| x.as_u64().unwrap() as usize).collect()).unwrap_or_else(Vec::new) };
            let (lid, bl) = (set("lid"), set("ball"));
            for (t, c) in pos.chunks_exact(9).enumerate() {
                let tri = [0, 1, 2].map(|k| fr.local([c[3 * k] as f64, c[3 * k + 1] as f64, c[3 * k + 2] as f64]));
                if bl.contains(&t) {
                    ball.push(tri);
                } else if lid.contains(&t) {
                    lids.push(tri);
                } else {
                    skin.push(tri);
                }
            }
        }
        // the skin's connected pieces: KOTOR's hair and its other pieces share the head's mesh, and a strand of hair in front of the eye
        // is not skin. Triangles join where they share a corner's place.
        let piece: Vec<usize> = {
            let key = |p: P3| p.map(|x| (x * 1e3).round() as i64);
            let mut id = std::collections::HashMap::new();
            let corners: Vec<[usize; 3]> = skin.iter().map(|t| t.map(|p| { let n = id.len(); *id.entry(key(p)).or_insert(n) })).collect();
            let mut up: Vec<usize> = (0..id.len()).collect();
            fn find(up: &mut [usize], mut a: usize) -> usize {
                while up[a] != a {
                    up[a] = up[up[a]];
                    a = up[a];
                }
                a
            }
            for c in &corners {
                for k in 1..3 {
                    let (a, b) = (find(&mut up, c[0]), find(&mut up, c[k]));
                    up[a] = b;
                }
            }
            corners.iter().map(|c| find(&mut up, c[0])).collect()
        };
        let mut res = serde_json::Map::new();
        for side in ["left", "right"] {
            let mx = if side == "left" { 1.0 } else { -1.0 };
            let kb = balls.as_array().unwrap().iter().find(|b| (b["centre"][0].as_f64().unwrap() > 0.0) == (mx > 0.0)).unwrap();
            let centre = fr.local(arr(&kb["centre"]));
            // the eye's own frame for the picture: x toward the temple, origin at the eyeball's centre
            let to = |p: P3| [(p[0] - centre[0]) * mx, p[1] - centre[1], p[2] - centre[2]];
            let back = |q: P3| fr.world([q[0] * mx + centre[0], q[1] + centre[1], q[2] + centre[2]]);
            let radius = {
                let o: Vec<P3> = ["upper", "lower"].iter().flat_map(|l| old[side][*l].as_array().unwrap().iter().map(|p| to(fr.local(arr(p))))).collect();
                o.iter().map(|p| norm(*p)).sum::<f64>() / o.len() as f64
            };
            // the face is the piece with the most triangles within 30 mm of the eyeball's centre
            let face = {
                let mut count = std::collections::BTreeMap::new();
                for (t, pc) in skin.iter().zip(&piece) {
                    if norm(sub(scale(add(add(t[0], t[1]), t[2]), 1.0 / 3.0), centre)) < 30.0 {
                        *count.entry(*pc).or_insert(0usize) += 1;
                    }
                }
                *count.iter().max_by_key(|(p, n)| (**n, std::cmp::Reverse(**p))).unwrap().0
            };
            // only the face hides the eyeball: hair, lash cards and the other pieces do not, as the lash strip is hidden in every
            // comparison. On a head listed in eye_exceptions.json's lid_pieces (Keanu), its other pieces and its 3D eyelid within NEAR mm
            // in front of the eyeball are its lid and hide it too. Its gaps are not closed, and a wider opening (LID_OPEN) cuts the
            // thin joins round the ends of the lid piece, so the white under the piece is the opening.
            let lid_pieces = exceptions["lid_pieces"].get(h.as_str()).is_some();
            let mut sk = Depth::new();
            let mut oc = Depth::new();
            for (t, pc) in skin.iter().zip(&piece) {
                if *pc == face {
                    sk.tri(t.map(to));
                } else if lid_pieces {
                    oc.tri(t.map(to));
                }
            }
            if lid_pieces {
                for t in &lids {
                    oc.tri(t.map(to));
                }
            }

            let mut bz = Depth::new();
            let mut ball_sphere = (centre, radius);
            if use_sphere {
                let n = bz.n;
                for j in 0..n {
                    for i in 0..n {
                        let [x, y] = bz.xy(i as f64, j as f64);
                        let r2 = radius * radius - x * x - y * y;
                        if r2 > 0.0 {
                            bz.z[j * n + i] = r2.sqrt();
                        }
                    }
                }
            } else {
                // KOTOR's eyeball's own sphere, fitted to its corners (it is only a front cap), then again without the corners far off it
                let pts: Vec<P3> = ball.iter().filter(|t| (t[0][0] > 0.0) == (mx > 0.0)).flat_map(|t| t.iter().copied()).collect();
                let fit = |pts: &[&P3]| -> (P3, f64) {
                    // |p|^2 = 2 c . p + k, least squares
                    let mut a = nalgebra::Matrix4::<f64>::zeros();
                    let mut b = nalgebra::Vector4::<f64>::zeros();
                    for p in pts {
                        let row = nalgebra::Vector4::new(2.0 * p[0], 2.0 * p[1], 2.0 * p[2], 1.0);
                        a += row * row.transpose();
                        b += row * dot(**p, **p);
                    }
                    let x = a.try_inverse().expect("eyeball sphere") * b;
                    let c = [x[0], x[1], x[2]];
                    (c, (x[3] + dot(c, c)).sqrt())
                };
                let (c0, r0) = fit(&pts.iter().collect::<Vec<_>>());
                let (bc, br) = fit(&pts.iter().filter(|p| (norm(sub(**p, c0)) - r0).abs() < 0.2 * r0).collect::<Vec<_>>());
                ball_sphere = (bc, br);
                for t in &ball {
                    let c = scale(add(add(t[0], t[1]), t[2]), 1.0 / 3.0);
                    // only the triangles on the eyeball's sphere: Female C2 has one that runs down the cheek, and Meetra has plates above
                    // the eyes in the eyeball's material
                    if (c[0] > 0.0) == (mx > 0.0) && t.iter().all(|p| (norm(sub(*p, bc)) - br).abs() < 0.2 * br) {
                        bz.tri(t.map(to));
                    }
                }
            }
            let n = sk.n;
            let raw: Vec<bool> = (0..n * n).map(|k| bz.z[k].is_finite() && bz.z[k] > sk.z[k] && !(oc.z[k] > bz.z[k] && oc.z[k] - bz.z[k] < NEAR)).collect();
            // gaps narrower than twice CLOSE inside the white close, then slivers narrower than twice OPEN go
            let r = |mm: f64| (mm / PX).round() as i64;
            let mask = if lid_pieces { raw.clone() } else { erode(&dilate(&raw, n, r(CLOSE)), n, r(CLOSE)) };
            let open = if lid_pieces { LID_OPEN } else { OPEN };
            let mask = dilate(&erode(&mask, n, r(open)), n, r(open));
            let mask: Vec<bool> = mask.iter().zip(&bz.z).map(|(m, z)| *m && z.is_finite()).collect();
            // the component nearest the middle of the old outline, seen from the front
            let mid = {
                let o: Vec<P3> = ["upper", "lower"].iter().flat_map(|l| old[side][*l].as_array().unwrap().iter().map(|p| to(fr.local(arr(p))))).collect();
                let s = o.iter().fold([0.0; 3], |a, b| add(a, *b));
                scale(s, 1.0 / o.len() as f64)
            };
            let (ci, cj) = (((mid[0] + HALF) / PX - 0.5) as i64, ((HALF - mid[1]) / PX - 0.5) as i64);
            let start = (0..n * n).filter(|&k| mask[k]).min_by_key(|&k| {
                let (i, j) = ((k % n) as i64, (k / n) as i64);
                (i - ci).pow(2) + (j - cj).pow(2)
            });
            let Some(start) = start else {
                eprintln!("{h} {side}: no white");
                continue;
            };
            let px = boundary(&mask, n, start);
            // smoothed along the line, closed
            let m = px.len();
            let k = (3.0 * SIGMA / PX).ceil() as i64;
            let w: Vec<f64> = (-k..=k).map(|d| (-(d as f64 * PX).powi(2) / (2.0 * SIGMA * SIGMA)).exp()).collect();
            let ws: f64 = w.iter().sum();
            let line: Vec<P3> = (0..m)
                .map(|a| {
                    let mut s = [0.0; 2];
                    for (o, wt) in (-k..=k).zip(&w) {
                        let (i, j) = px[((a as i64 + o).rem_euclid(m as i64)) as usize];
                        let q = bz.xy(i as f64, j as f64);
                        s[0] += wt * q[0];
                        s[1] += wt * q[1];
                    }
                    // on KOTOR's eyeball's sphere, seen from the front (its triangles are coarse facets); past the sphere's outline,
                    // the eyeball's own depth
                    let (x, y) = (s[0] / ws, s[1] / ws);
                    let (bc, br) = ball_sphere;
                    let (lc, (i, j)) = (to(bc), px[a]);
                    let r2 = br * br - (x - lc[0]).powi(2) - (y - lc[1]).powi(2);
                    [x, y, if r2 > 0.0 { lc[2] + r2.sqrt() } else { bz.at(i, j) }]
                })
                .collect();
            let inner = (0..m).min_by(|&a, &b| line[a][0].total_cmp(&line[b][0])).unwrap();
            let outer = (0..m).max_by(|&a, &b| line[a][0].total_cmp(&line[b][0])).unwrap();
            let walk = |from: usize, to: usize, step: i64| -> Vec<P3> {
                let mut v = Vec::new();
                let mut a = from as i64;
                loop {
                    v.push(line[a.rem_euclid(m as i64) as usize]);
                    if a.rem_euclid(m as i64) as usize == to {
                        break;
                    }
                    a += step;
                }
                v
            };
            let (a1, a2) = (walk(inner, outer, 1), walk(inner, outer, -1));
            let mean_y = |v: &[P3]| v.iter().map(|p| p[1]).sum::<f64>() / v.len() as f64;
            let (up, lo) = if mean_y(&a1) > mean_y(&a2) { (a1, a2) } else { (a2, a1) };
            // how far link 8's outline lies from this one, seen from the front, in head-frame mm (mean and largest)
            {
                let flat = |v: &[P3]| -> Vec<P3> { v.iter().map(|p| [p[0], p[1], 0.0]).collect() };
                let o: Vec<Vec<P3>> = ["upper", "lower"].iter().map(|l| flat(&old[side][*l].as_array().unwrap().iter().map(|p| to(fr.local(arr(p)))).collect::<Vec<_>>())).collect();
                let nw = [flat(&resample(&up, SAMPLES)), flat(&resample(&lo, SAMPLES))];
                let (mut s, mut c, mut mxd) = (0.0, 0.0, 0.0f64);
                for k in 0..2 {
                    for (x, y) in [(&o[k], &nw[k]), (&nw[k], &o[k])] {
                        for p in x {
                            let d = y.windows(2).map(|w| {
                                let e = sub(w[1], w[0]);
                                let t = (dot(sub(*p, w[0]), e) / dot(e, e).max(1e-30)).clamp(0.0, 1.0);
                                norm(sub(*p, add(w[0], scale(e, t))))
                            }).fold(f64::MAX, f64::min);
                            s += d;
                            c += 1.0;
                            mxd = mxd.max(d);
                        }
                    }
                }
                println!("{h} {side} {:.3} {:.3}", s / c, mxd);
            }
            let pack = |v: Vec<P3>| -> Vec<Vec<f64>> { resample(&v, SAMPLES).into_iter().map(|q| back(q).to_vec()).collect() };
            // KOTOR's eyeball's sphere, metres in the kit's frame (the radius scaled back from head-frame mm)
            let (bc, br) = ball_sphere;
            let unit = norm(sub(fr.world([1.0, 0.0, 0.0]), fr.world([0.0; 3])));
            res.insert(side.into(), json!({ "upper": pack(up), "lower": pack(lo), "ball": { "centre": fr.world(bc), "radius": br * unit } }));
        }
        std::fs::write(out.join(format!("{h}.json")), serde_json::to_vec(&Value::Object(res)).unwrap()).unwrap();
    }
    println!("wrote {} heads to {}", heads.len(), out.display());
}
