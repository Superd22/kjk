//! Reading 138, the eyeball through the skin. When the skin round an eye lies inside our eyeball, the white of the eyeball pokes out
//! through it: as a tail beside the outer corner, or as a bulge through the lower lid.
//!
//! Our eyeball is a sphere, as the viewer draws it. Its centre is the mean of the 8 vertices that hold it (`lids/lid_edges.json`), and
//! its radius is 12.3 mm on the kit's base, scaled by the spread of those 8 vertices (`head_eyes::piece::eyeball_radius`). The reading
//! draws each eye as a depth map of every triangle of the head, with pixels of 0.1 mm, seen from the front and from 35 degrees to each side, turned about the eyeball's
//! centre. A pixel shows the eyeball through the skin when the eyeball's front lies more than DEPTH (0.1 mm) in front of the front-most
//! skin, that skin is outer skin facing the camera within 22 mm of the eyeball's centre, and the pixel lies outside the opening: the polygon of the opening's edge, grown by EDGE (0.3 mm). Inside the opening the
//! eyeball is meant to show. The eyeball's point at the pixel must also lie under the skin: the line from the eyeball's centre out
//! through it meets skin more than DEPTH inside the eyeball. Seen at 35 degrees, the edge's polygon folds over itself where the opening
//! wraps round the eyeball, and the far side of the eyeball shows past it with only the socket behind (7 to 9 mm deeper). That part of
//! the eyeball lies in the opening, and close-ups show no white through the skin there (22 heads flagged on 2026-11-29 without the
//! check, 5 with it: the eyeball through the lower lid on Admiral's head and Keanu's head, none on Male A4 or Male W). Seen at an angle, the eyeball also shows through the opening past the edge's polygon, where the lids'
//! lining lies behind it. Outer skin has no hidden vertex and no vertex of the opening's edge or of its copies (`edge_copies`), which
//! lie on the eyeball by design, so the lining does not count. A head's value is the largest such area over the three views, added over both eyes (mm²). It also gives
//! the deepest pixel (mm).
//!
//! A head is flagged when its area is over MARK (0.5 mm²).
//!
//! With a folder of pushes after the build dir (`label=build dir:push dir`), the eyeball is the pushed eyeball of `head_eyes::ball`
//! that viewer 2 draws, read from `<push dir>/<head>.bin`, drawn like the skin.
//!
//! Usage: `r138_eye_inside <label=build dir[:push dir]> ...`, env `OUT` (json { "flagged": { label: [heads] }, "values": { label: { head: area } },
//! "depth": { label: { head: mm } } }), `MARK`, `DEPTH`, `EDGE`, `DUMP` (a folder for each flagged head's pixels, as lines of eye, view,
//! x, y and depth in the turned frame).

#[path = "mouth_a_common/mod.rs"]
#[allow(dead_code)]
mod common;

use common::*;
use head_readings::io;

const BALL_MM: f64 = 12.3;
const RING_MM: f64 = 6.907;
const PX: f64 = 0.1;
const HALF: f64 = 22.0;
const NEAR: f64 = 22.0;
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
    /// whether a triangle is outer skin: no hidden vertex, and no vertex of the opening's edge or its copies, which lie on the eyeball
    outer: Vec<bool>,
    /// whether a triangle has no hidden vertex: the skin that may cover the eyeball, the opening's edge included
    seen: Vec<bool>,
    balls: [Vec<usize>; 2],
    edges: [Vec<usize>; 2],
}

fn mesh() -> Mesh {
    let lids = io::json(&data().join("lids/lid_edges.json"));
    let ids = |v: &serde_json::Value| -> Vec<usize> { v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect() };
    let eye = |k: &str| -> (Vec<usize>, Vec<usize>) {
        let e = &lids["eyes"][k];
        let edge = ids(&e["edge"]);
        let share: Vec<f64> = e["share_from_inner_corner"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        let lid: Vec<bool> = e["lid"].as_array().unwrap().iter().map(|x| x.as_str() == Some("upper")).collect();
        // the polygon: the upper lid from the inner corner to the outer, then the lower lid back
        let mut up: Vec<(f64, usize)> = (0..edge.len()).filter(|&i| lid[i]).map(|i| (share[i], edge[i])).collect();
        let mut lo: Vec<(f64, usize)> = (0..edge.len()).filter(|&i| !lid[i]).map(|i| (share[i], edge[i])).collect();
        up.sort_by(|a, b| a.0.total_cmp(&b.0));
        lo.sort_by(|a, b| b.0.total_cmp(&a.0));
        (ids(&e["eyeball_centre_vertices"]), up.into_iter().chain(lo).map(|x| x.1).collect())
    };
    let (bl, el) = eye("L");
    let (br, er) = eye("R");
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
    let seen = tris.iter().map(|t| t.iter().all(|&v| hidden[group[v]] == 0)).collect();
    Mesh { tris, outer, seen, balls: [bl, br], edges: [el, er] }
}

/// A point turned by `yaw` degrees about the vertical line through c, then taken relative to c.
fn turn(q: P3, c: P3, yaw: f64) -> P3 {
    let (s, co) = yaw.to_radians().sin_cos();
    let d = sub(q, c);
    [co * d[0] + s * d[2], d[1], -s * d[0] + co * d[2]]
}

fn inside(poly: &[[f64; 2]], x: f64, y: f64) -> bool {
    let mut odd = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a[1] > y) != (b[1] > y) && x < a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            odd = !odd;
        }
    }
    odd
}

fn near_line(poly: &[[f64; 2]], x: f64, y: f64, r: f64) -> bool {
    (0..poly.len()).any(|i| {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let t = (((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
        (x - a[0] - t * dx).hypot(y - a[1] - t * dy) < r
    })
}

/// Per eye and view, the pixels where the eyeball shows through the skin: (eye, view, x, y, depth in mm). `balls` holds each eye's
/// pushed eyeball as triangles in the head frame (`head_eyes::ball`), or is None for the plain spheres.
fn read(m: &Mesh, p: &[P3], depth: f64, edge: f64, balls: &Option<[Vec<[P3; 3]>; 2]>) -> Vec<(usize, usize, f64, f64, f64)> {
    let n = (2.0 * HALF / PX) as usize;
    let mut out = Vec::new();
    for (e, ring) in m.balls.iter().enumerate() {
        let k = ring.len() as f64;
        let c = ring.iter().fold([0.0; 3], |s, &v| [s[0] + p[v][0] / k, s[1] + p[v][1] / k, s[2] + p[v][2] / k]);
        let spread = (ring.iter().map(|&v| len(sub(p[v], c)).powi(2)).sum::<f64>() / k).sqrt();
        // the ring's spread in head-frame mm against its 6.907 mm in kit mm: the frame's scale cancels out
        let r = BALL_MM * spread / RING_MM;
        for (vi, &yaw) in VIEWS.iter().enumerate() {
            let q: Vec<P3> = p.iter().map(|x| turn(*x, c, yaw)).collect();
            let poly: Vec<[f64; 2]> = m.edges[e].iter().map(|&v| [q[v][0], q[v][1]]).collect();
            let mut zb = vec![f64::NEG_INFINITY; n * n];
            let mut facing = vec![false; n * n];
                        for (t, &outer) in m.tris.iter().zip(&m.outer) {
                let (a, b, cc) = (q[t[0]], q[t[1]], q[t[2]]);
                // the skin that counts: outer skin facing the camera, near this eye
                let faces = outer
                    && (b[0] - a[0]) * (cc[1] - a[1]) - (b[1] - a[1]) * (cc[0] - a[0]) > 0.0
                    && [a, b, cc].iter().all(|x| len(*x) < NEAR);
                let x0 = a[0].min(b[0]).min(cc[0]);
                let x1 = a[0].max(b[0]).max(cc[0]);
                let y0 = a[1].min(b[1]).min(cc[1]);
                let y1 = a[1].max(b[1]).max(cc[1]);
                if x1 < -HALF || x0 > HALF || y1 < -HALF || y0 > HALF {
                    continue;
                }
                let den = (b[1] - cc[1]) * (a[0] - cc[0]) + (cc[0] - b[0]) * (a[1] - cc[1]);
                if den.abs() < 1e-12 {
                    continue;
                }
                let i0 = (((x0 + HALF) / PX).floor().max(0.0)) as usize;
                let i1 = (((x1 + HALF) / PX).ceil() as usize).min(n - 1);
                let j0 = (((y0 + HALF) / PX).floor().max(0.0)) as usize;
                let j1 = (((y1 + HALF) / PX).ceil() as usize).min(n - 1);
                for j in j0..=j1 {
                    let y = -HALF + (j as f64 + 0.5) * PX;
                    for i in i0..=i1 {
                        let x = -HALF + (i as f64 + 0.5) * PX;
                        let w0 = ((b[1] - cc[1]) * (x - cc[0]) + (cc[0] - b[0]) * (y - cc[1])) / den;
                        let w1 = ((cc[1] - a[1]) * (x - cc[0]) + (a[0] - cc[0]) * (y - cc[1])) / den;
                        let w2 = 1.0 - w0 - w1;
                        if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                            let z = w0 * a[2] + w1 * b[2] + w2 * cc[2];
                            let o = &mut zb[j * n + i];
                            if z > *o {
                                *o = z;
                                facing[j * n + i] = faces;
                            }
                        }
                    }
                }
            }
            // the pushed eyeball's front, drawn like the skin
            let pushed = balls.as_ref().map(|b| {
                let mut f = vec![f64::NEG_INFINITY; n * n];
                for t in &b[e] {
                    raster(&mut f, n, turn(t[0], c, yaw), turn(t[1], c, yaw), turn(t[2], c, yaw));
                }
                f
            });
            for j in 0..n {
                let y = -HALF + (j as f64 + 0.5) * PX;
                for i in 0..n {
                    let x = -HALF + (i as f64 + 0.5) * PX;
                    let d2 = x * x + y * y;
                    let s = zb[j * n + i];
                    let front = match &pushed {
                        Some(f) => f[j * n + i],
                        None if d2 < r * r => (r * r - d2).sqrt(),
                        None => f64::NEG_INFINITY,
                    };
                    if !front.is_finite() || !s.is_finite() {
                        continue;
                    }
                    if facing[j * n + i] && front - s > depth && !inside(&poly, x, y) && !near_line(&poly, x, y, edge)
                        && covered(m, &q, [x, y, front], depth)
                    {
                        out.push((e, vi, x, y, front - s));
                    }
                }
            }
        }
    }
    out
}

/// Whether the eyeball's point b (relative to the eyeball's centre) lies under the skin: the line from the centre out through b meets
/// skin with no hidden vertex more than `depth` inside b. Where it meets none, b lies in the opening, which is meant to show even when
/// a view at an angle sees it past the edge's polygon.
fn covered(m: &Mesh, q: &[P3], b: P3, depth: f64) -> bool {
    let lb = len(b);
    let d = [b[0] / lb, b[1] / lb, b[2] / lb];
    m.tris.iter().zip(&m.seen).any(|(t, &seen)| {
        if !seen {
            return false;
        }
        let (a, e1, e2) = (q[t[0]], sub(q[t[1]], q[t[0]]), sub(q[t[2]], q[t[0]]));
        if len(a) > NEAR {
            return false;
        }
        let pv = [d[1] * e2[2] - d[2] * e2[1], d[2] * e2[0] - d[0] * e2[2], d[0] * e2[1] - d[1] * e2[0]];
        let det = e1[0] * pv[0] + e1[1] * pv[1] + e1[2] * pv[2];
        if det.abs() < 1e-12 {
            return false;
        }
        let tv = [-a[0], -a[1], -a[2]];
        let u = (tv[0] * pv[0] + tv[1] * pv[1] + tv[2] * pv[2]) / det;
        if !(0.0..=1.0).contains(&u) {
            return false;
        }
        let qv = [tv[1] * e1[2] - tv[2] * e1[1], tv[2] * e1[0] - tv[0] * e1[2], tv[0] * e1[1] - tv[1] * e1[0]];
        let v = (d[0] * qv[0] + d[1] * qv[1] + d[2] * qv[2]) / det;
        if v < 0.0 || u + v > 1.0 {
            return false;
        }
        let at = (e2[0] * qv[0] + e2[1] * qv[1] + e2[2] * qv[2]) / det;
        at > 0.0 && at < lb - depth
    })
}

/// Draws a triangle into a depth map of n by n pixels round the origin, keeping the front-most depth.
fn raster(zb: &mut [f64], n: usize, a: P3, b: P3, c: P3) {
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
                let o = &mut zb[j * n + i];
                *o = o.max(w0 * a[2] + w1 * b[2] + w2 * c[2]);
            }
        }
    }
}

/// Each eye's pushed eyeball as triangles in the head frame, from a head in metres and its file of pushes.
fn pushed_balls(m: &Mesh, fr: &Frame, raw: &[P3], file: &std::path::Path) -> [Vec<[P3; 3]>; 2] {
    let push = head_eyes::ball::read(&std::fs::read(file).unwrap_or_else(|e| panic!("{}: {e}", file.display())));
    let tris = head_eyes::ball::triangles();
    [0, 1].map(|e| {
        let ring: Vec<u32> = m.balls[e].iter().map(|&v| v as u32).collect();
        let k = ring.len() as f64;
        let c = ring.iter().fold([0.0; 3], |s, &v| [0, 1, 2].map(|a| s[a] + raw[v as usize][a] / k));
        let pts: Vec<P3> = head_eyes::ball::points(c, head_eyes::piece::eyeball_radius(raw, &ring) / 1000.0, &push[e]).iter().map(|x| fr.local(*x)).collect();
        tris.iter().map(|t| t.map(|v| pts[v as usize])).collect()
    })
}

fn main() {
    let mark = env_f64("MARK", 0.5);
    let depth = env_f64("DEPTH", 0.1);
    let edge = env_f64("EDGE", 0.3);
    let fr = Frame::load();
    let m = mesh();
    let (mut values, mut deepest, mut flagged) = (serde_json::Map::new(), serde_json::Map::new(), serde_json::Map::new());
    for a in std::env::args().skip(1) {
        let (lab, spec) = labelled(&a);
        let spec = spec.to_string_lossy().to_string();
        let (d, pushes) = match spec.split_once(':') {
            Some((d, l)) => (std::path::PathBuf::from(d), Some(std::path::PathBuf::from(l))),
            None => (std::path::PathBuf::from(&spec), None),
        };
        let (mut per, mut deep, mut flags, mut names, mut vals) = (serde_json::Map::new(), serde_json::Map::new(), Vec::new(), Vec::new(), Vec::new());
        for h in heads() {
            if !d.join(format!("{h}.bin")).exists() {
                continue;
            }
            let p = fr.read_dir(&d, &h);
            let balls = pushes.as_ref().map(|l| {
                let raw: Vec<P3> = io::f32s(&d.join(format!("{h}.bin"))).as_chunks::<3>().0.iter().map(|c| [c[0] as f64, c[1] as f64, c[2] as f64]).collect();
                pushed_balls(&m, &fr, &raw, &l.join(format!("{h}.bin")))
            });
            let hits = read(&m, &p, depth, edge, &balls);
            let mut per_view = [[0.0f64; 3]; 2];
            for x in &hits {
                per_view[x.0][x.1] += PX * PX;
            }
            let area: f64 = per_view.iter().map(|v| v.iter().copied().fold(0.0, f64::max)).sum();
            let most = hits.iter().map(|x| x.4).fold(0.0, f64::max);
            if area > mark {
                flags.push(format!("{h} ({area:.1} mm², {most:.2} mm deep)"));
                names.push(h.clone());
                if let Ok(dir) = std::env::var("DUMP") {
                    let t: String = hits.iter().map(|(e, v, x, y, d)| format!("{e} {v} {x} {y} {d}\n")).collect();
                    std::fs::write(format!("{dir}/{lab}_{h}.txt"), t).unwrap();
                }
            }
            vals.push(area);
            per.insert(h.clone(), serde_json::json!(area));
            deep.insert(h.clone(), serde_json::json!(most));
        }
        println!("{lab}: skin inside the eyeball {:.2} mm² on a typical head; {} heads flagged: {}", median(&vals), flags.len(), flags.join(", "));
        flagged.insert(lab.clone(), serde_json::json!(names));
        values.insert(lab.clone(), serde_json::Value::Object(per));
        deepest.insert(lab, serde_json::Value::Object(deep));
    }
    if let Ok(path) = std::env::var("OUT") {
        let all = serde_json::json!({ "flagged": flagged, "values": values, "depth": deepest });
        std::fs::write(path, serde_json::to_string(&all).unwrap()).unwrap();
    }
}
