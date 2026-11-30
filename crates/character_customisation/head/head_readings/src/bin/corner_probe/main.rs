//! A probe of what stops the outer corner of our eye opening short of KOTOR's (reading 142), per head and eye.
//!
//! For each eye it compares our eyeball (centre, radius) with KOTOR's (link 8), and reads where KOTOR's painted outer corner lies
//! against our eyeball. It runs reading 142's open test on KOTOR's own skin round KOTOR's eyeball too, so that KOTOR's corner as the
//! skin leaves it open can be told from KOTOR's painted corner. Along the horizontal sweep at the height of KOTOR's corner, it gives
//! how far the skin stands off each eyeball, ours and KOTOR's.
//!
//! Usage: `corner_probe <out.json> <set dir> <push dir>`.

#[path = "../top_a_common/mod.rs"]
mod common;

use common::{Frame, P3, data_dir, input_dir, kotor_mesh, median, par_map, read_heads};
use head_readings::io;
use std::fmt::Write as _;
use std::path::PathBuf;

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add(a: P3, b: P3, s: f64) -> P3 {
    [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]]
}

fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn norm(a: P3) -> f64 {
    dot(a, a).sqrt()
}

fn unit(a: P3) -> P3 {
    let l = norm(a);
    [a[0] / l, a[1] / l, a[2] / l]
}

/// The distance along unit `d` from `o` at which the ray meets the triangle (Möller-Trumbore), if it does.
fn hit(o: P3, d: P3, t: &[P3; 3]) -> Option<f64> {
    let (e1, e2) = (sub(t[1], t[0]), sub(t[2], t[0]));
    let p = cross(d, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-12 {
        return None;
    }
    let s = sub(o, t[0]);
    let u = dot(s, p) / det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross(s, e1);
    let v = dot(d, q) / det;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let k = dot(e2, q) / det;
    (k > 1e-6).then_some(k)
}

/// The nearest skin along the ray from the centre `c` in direction `d`, beyond `from` mm.
fn first(near: &[[P3; 3]], c: P3, d: P3, from: f64) -> Option<f64> {
    near.iter().filter_map(|t| hit(c, d, t)).filter(|&k| k > from).min_by(f64::total_cmp)
}

fn back_angle(p: P3, c: P3, out: f64) -> f64 {
    (out * (p[0] - c[0])).atan2(p[2] - c[2]).to_degrees()
}

/// Reading 142's corner: the furthest back open point of the eyeball that joins its front through open points, with the point.
fn open_corner(near: &[[P3; 3]], ball: &[P3], c: P3, reach: f64) -> Option<(f64, P3)> {
    use head_eyes::ball::{COLUMNS, FRONT_RINGS};
    let out = c[0].signum();
    let open = |i: usize, j: usize| -> bool {
        let p = ball[i * COLUMNS + j];
        let d = unit(sub(p, c));
        !near.iter().any(|t| hit(p, d, t).is_some_and(|k| k < reach))
    };
    let mut seen = vec![false; FRONT_RINGS * COLUMNS];
    let mut stack: Vec<(usize, usize)> = (0..COLUMNS).map(|j| (0, j)).filter(|&(i, j)| open(i, j)).collect();
    if stack.is_empty() {
        return None;
    }
    for &(i, j) in &stack {
        seen[i * COLUMNS + j] = true;
    }
    let mut best: Option<(f64, P3)> = None;
    while let Some((i, j)) = stack.pop() {
        let p = ball[i * COLUMNS + j];
        let q = sub(p, c);
        if out * q[0] >= q[1].abs() {
            let a = back_angle(p, c, out);
            if best.is_none_or(|(b, _)| a > b) {
                best = Some((a, p));
            }
        }
        let mut next = vec![(i, (j + 1) % COLUMNS), (i, (j + COLUMNS - 1) % COLUMNS), (i + 1, j)];
        if i > 0 {
            next.push((i - 1, j));
        }
        for (a, b) in next {
            if a < FRONT_RINGS && !seen[a * COLUMNS + b] {
                seen[a * COLUMNS + b] = true;
                if open(a, b) {
                    stack.push((a, b));
                }
            }
        }
    }
    best
}

/// The skin's stand-off from a sphere of radius `r` round `c`, along the horizontal sweep at elevation `el` (degrees), for back angles
/// 40 to 100 degrees in steps of 4. `None` where no skin lies within 15 mm.
fn sweep(near: &[[P3; 3]], c: P3, r: f64, el: f64, out: f64) -> Vec<Option<f64>> {
    (0..16)
        .map(|n| {
            let a = (40.0 + 4.0 * n as f64).to_radians();
            let e = el.to_radians();
            let d = [out * a.sin() * e.cos(), e.sin(), a.cos() * e.cos()];
            near.iter().filter_map(|t| hit(c, d, t)).filter(|&k| k < r + 20.0).max_by(f64::total_cmp).map(|k| k - r)
        })
        .collect()
}

fn f(x: f64) -> String {
    format!("{x:.2}")
}

fn fo(x: Option<f64>) -> String {
    x.map_or("null".to_string(), f)
}

fn p3(p: P3) -> String {
    format!("[{}, {}, {}]", f(p[0]), f(p[1]), f(p[2]))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out_file = &args[0];
    let set = PathBuf::from(&args[1]);
    let pushes = PathBuf::from(&args[2]);
    let reach = 15.0;
    let frame = Frame::head();
    let lids = io::json(&data_dir().join("lids/lid_edges.json"));
    let skin: Vec<bool> = io::u8s(&input_dir().join("skin.bin")).iter().map(|&b| b != 0).collect();
    let tris: Vec<[u32; 3]> = io::u32s(&input_dir().join("tris.bin")).as_chunks::<3>().0.iter().copied().filter(|t| t.iter().all(|&i| skin[i as usize])).collect();
    let heads = read_heads();
    let rows: Vec<String> = par_map(heads.len(), |hi| {
        let h = &heads[hi];
        let bp = data_dir().join(format!("top_face_v4_inputs/link8/kballs_rim/{h}.json"));
        let op = data_dir().join(std::env::var("KOTOR_OUTLINES").unwrap_or_else(|_| "top_face_v4_inputs/link8/targets_w".into())).join(format!("{h}.json"));
        if !bp.exists() || !op.exists() {
            return format!("\"{h}\": null");
        }
        let (b, o) = (io::json(&bp), io::json(&op));
        let w = |q: &serde_json::Value| [q[0].as_f64().unwrap(), q[1].as_f64().unwrap(), q[2].as_f64().unwrap()];
        let (kv, kt) = kotor_mesh(h);
        let raw: Vec<P3> = io::f32s(&set.join(format!("{h}.bin"))).as_chunks::<3>().0.iter().map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
        let v: Vec<P3> = raw.iter().map(|q| frame.local(*q)).collect();
        let pf = pushes.join(format!("{h}.bin"));
        let push = if pf.exists() { head_eyes::ball::read(&std::fs::read(pf).unwrap()) } else { [Vec::new(), Vec::new()] };
        let mut eyes = Vec::new();
        for side in ["left", "right"] {
            let upper: Vec<P3> = o[side]["upper"].as_array().unwrap().iter().map(|q| frame.local(w(q))).collect();
            let lower: Vec<P3> = o[side]["lower"].as_array().unwrap().iter().map(|q| frame.local(w(q))).collect();
            let corner = *upper.last().unwrap();
            let kb = b.as_array().unwrap().iter().min_by(|a, c| norm(sub(frame.local(w(&a["centre"])), corner)).total_cmp(&norm(sub(frame.local(w(&c["centre"])), corner)))).unwrap();
            let kw = w(&kb["centre"]);
            let k = frame.local(kw);
            let rk = kb["scale"].as_f64().unwrap() * 12.3;
            let out = k[0].signum();
            // our eye on the same side
            let (key, e) = if k[0] > 0.0 { ("L", 0) } else { ("R", 1) };
            let ring: Vec<u32> = lids["eyes"][key]["eyeball_centre_vertices"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
            let n = ring.len() as f64;
            let cw = ring.iter().fold([0.0; 3], |s, &i| [0, 1, 2].map(|a| s[a] + raw[i as usize][a] / n));
            let rmm = head_eyes::piece::eyeball_radius(&raw, &ring);
            let c = frame.local(cw);
            if out != c[0].signum() {
                eprintln!("{h}: sides disagree");
            }
            let ours_near: Vec<[P3; 3]> =
                tris.iter().map(|t| t.map(|i| v[i as usize])).filter(|t| t.iter().any(|q| norm(sub(*q, c)) < 30.0)).collect();
            let k_near: Vec<[P3; 3]> = kt.iter().map(|t| t.map(|i| kv[i as usize])).filter(|t| t.iter().any(|q| norm(sub(*q, k)) < 30.0)).collect();
            let ball: Vec<P3> = head_eyes::ball::points(cw, rmm / 1000.0, &push[e]).iter().map(|q| frame.local(*q)).collect();
            let plain: Vec<P3> = head_eyes::ball::points(cw, rmm / 1000.0, &[]).iter().map(|q| frame.local(*q)).collect();
            let kball: Vec<P3> = head_eyes::ball::points(kw, rk / 1000.0, &[]).iter().map(|q| frame.local(*q)).collect();
            let ours = open_corner(&ours_near, &ball, c, reach);
            let ours_plain = open_corner(&ours_near, &plain, c, reach);
            let kopen = open_corner(&k_near, &kball, k, reach);
            // the painted outline's furthest back point, around KOTOR's centre and around ours
            let kpaint_max = upper.iter().chain(&lower).map(|p| back_angle(*p, k, out)).fold(f64::NEG_INFINITY, f64::max);
            let dk = unit(sub(corner, k));
            let el = dk[1].asin().to_degrees();
            let dc = unit(sub(corner, c));
            let elc = dc[1].asin().to_degrees();
            // the front-most skin, seen straight from the front, at the corner's height, from KOTOR's corner out toward the temple
            let front = |near: &[[P3; 3]], x: f64| -> Option<f64> {
                let o = [x, corner[1], 80.0];
                near.iter().filter_map(|t| hit(o, [0.0, 0.0, -1.0], t)).min_by(f64::total_cmp).map(|k| 80.0 - k)
            };
            let all_near: Vec<[P3; 3]> = io::u32s(&input_dir().join("tris.bin")).as_chunks::<3>().0.iter().map(|t| t.map(|i| v[i as usize])).filter(|t| t.iter().all(|q| norm(sub(*q, c)) < 35.0)).collect();
            let offs = [-4.0, -2.0, 0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 10.0];
            let depth_o: Vec<Option<f64>> = offs.iter().map(|&dx| front(&all_near, corner[0] + out * dx)).collect();
            let depth_k: Vec<Option<f64>> = offs.iter().map(|&dx| front(&k_near, corner[0] + out * dx)).collect();
            let s = |x: Vec<Option<f64>>| format!("[{}]", x.iter().map(|y| fo(*y)).collect::<Vec<_>>().join(", "));
            eyes.push(format!(
                "\"{side}\": {{\"k_centre\": {}, \"k_r\": {}, \"c\": {}, \"r\": {}, \"k_corner\": {}, \"k_paint\": {}, \"k_paint_max\": {}, \"k_corner_r\": {}, \
                 \"k_open\": {}, \"k_open_pt\": {}, \"k_corner_from_c\": {}, \"k_corner_off_c\": {}, \"ours\": {}, \"ours_pt\": {}, \"ours_plain\": {}, \
                 \"k_standoff_at_corner\": {}, \"ours_standoff_at_kcorner\": {}, \"el_k\": {}, \"el_c\": {}, \"sweep_k\": {}, \"sweep_ours\": {}, \"depth_o\": {}, \"depth_k\": {}}}",
                p3(k),
                f(rk),
                p3(c),
                f(rmm),
                p3(corner),
                f(back_angle(corner, k, out)),
                f(kpaint_max),
                f(norm(sub(corner, k)) / rk),
                fo(kopen.map(|x| x.0)),
                kopen.map_or("null".into(), |x| p3(x.1)),
                f(back_angle(corner, c, out)),
                f(norm(sub(corner, c)) - rmm),
                fo(ours.map(|x| x.0)),
                ours.map_or("null".into(), |x| p3(x.1)),
                fo(ours_plain.map(|x| x.0)),
                fo(first(&k_near, k, dk, 0.0).map(|x| x - rk)),
                fo(first(&ours_near, c, dc, 0.0).map(|x| x - rmm)),
                f(el),
                f(elc),
                s(sweep(&k_near, k, rk, el, out)),
                s(sweep(&ours_near, c, rmm, elc, out)),
                s(depth_o),
                s(depth_k),
            ));
            // the edge near the outer corner: share, back angle, elevation and stand-off off our eyeball
            let ed = &lids["eyes"][key];
            let edge: Vec<String> = ed["edge"].as_array().unwrap().iter().zip(ed["share_from_inner_corner"].as_array().unwrap()).zip(ed["lid"].as_array().unwrap())
                .filter(|((_, s), _)| s.as_f64().unwrap() >= 0.8)
                .map(|((i, s), l)| {
                    let q = v[i.as_u64().unwrap() as usize];
                    let d = unit(sub(q, c));
                    format!("[\"{}\", {}, {}, {}, {}]", l.as_str().unwrap(), f(s.as_f64().unwrap()), f(back_angle(q, c, out)), f(d[1].asin().to_degrees()), f(norm(sub(q, c)) - rmm))
                })
                .collect();
            let _ = add(c, c, 0.0);
            if let Ok(dir) = std::env::var("SLICES") {
                // horizontal slices (constant y) through the corner's height and 2 mm above and below: segments of our skin, our edge
                // triangles and KOTOR's skin, in x and z
                let all: Vec<[u32; 3]> = io::u32s(&input_dir().join("tris.bin")).as_chunks::<3>().0.to_vec();
                let cut = |t: [P3; 3], y: f64| -> Option<[f64; 4]> {
                    let mut pts = Vec::new();
                    for a in 0..3 {
                        let (p, q) = (t[a], t[(a + 1) % 3]);
                        if (p[1] - y) * (q[1] - y) < 0.0 {
                            let s = (y - p[1]) / (q[1] - p[1]);
                            pts.push([p[0] + s * (q[0] - p[0]), p[2] + s * (q[2] - p[2])]);
                        }
                    }
                    (pts.len() == 2).then(|| [pts[0][0], pts[0][1], pts[1][0], pts[1][1]])
                };
                let mut js = format!("{{\"c\": {}, \"r\": {}, \"k\": {}, \"kr\": {}, \"corner\": {}, \"slices\": [", p3(c), f(rmm), p3(k), f(rk), p3(corner));
                for (n, dy) in [-2.0, 0.0, 2.0].iter().enumerate() {
                    let y = corner[1] + dy;
                    let seg = |tt: &mut dyn Iterator<Item = [P3; 3]>| tt.filter(|t| t.iter().any(|q| norm(sub(*q, c)) < 35.0)).filter_map(|t| cut(t, y)).map(|s| format!("[{:.2},{:.2},{:.2},{:.2}]", s[0], s[1], s[2], s[3])).collect::<Vec<_>>().join(",");
                    let sk = seg(&mut all.iter().filter(|t| t.iter().all(|&i| skin[i as usize])).map(|t| t.map(|i| v[i as usize])));
                    let ns = seg(&mut all.iter().filter(|t| !t.iter().all(|&i| skin[i as usize]) && t.iter().all(|&i| (i as usize) < 4734)).map(|t| t.map(|i| v[i as usize])));
                    let ko = seg(&mut kt.iter().map(|t| t.map(|i| kv[i as usize])));
                    let _ = write!(js, "{}{{\"dy\": {dy}, \"ours\": [{sk}], \"ours_other\": [{ns}], \"kotor\": [{ko}]}}", if n > 0 { "," } else { "" });
                }
                js.push_str("]}");
                std::fs::write(format!("{dir}/{h}_{side}.json"), js).unwrap();
            }
            if std::env::var("NEAR").is_ok_and(|x| x == *h) {
                let oc = v[ed["outer_corner"].as_u64().unwrap() as usize];
                let edge_set: std::collections::HashSet<u64> = ed["edge"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect();
                let mut l: Vec<(usize, P3)> = (0..4734).filter(|&i| norm(sub(v[i], oc)) < 8.0 && !edge_set.contains(&(i as u64))).map(|i| (i, sub(v[i], oc))).collect();
                l.sort_by(|a, b| a.1[1].total_cmp(&b.1[1]));
                for (i, d) in l {
                    let q = v[i];
                    eprintln!("{h} {side} v{i}{} d=({:.1},{:.1},{:.1}) back {:.0} standoff {:.1}", if skin[i] { "" } else { "*" }, out * d[0], d[1], d[2], back_angle(q, c, out), norm(sub(q, c)) - rmm);
                }
            }
            if std::env::var("RINGS").is_ok_and(|x| x == *h) {
                let oc = ed["outer_corner"].as_u64().unwrap() as u32;
                let mut nb: std::collections::HashMap<u32, Vec<u32>> = Default::default();
                let all: Vec<[u32; 3]> = io::u32s(&input_dir().join("tris.bin")).as_chunks::<3>().0.to_vec();
                for t in &all {
                    for a in 0..3 {
                        nb.entry(t[a]).or_default().push(t[(a + 1) % 3]);
                        nb.entry(t[a]).or_default().push(t[(a + 2) % 3]);
                    }
                }
                let mut ring = vec![oc];
                let mut seen: std::collections::HashSet<u32> = ring.iter().copied().collect();
                for r in 0..5 {
                    let mut line = String::new();
                    let mut sorted = ring.clone();
                    sorted.sort_by(|a, b| { let (qa, qb) = (v[*a as usize], v[*b as usize]); unit(sub(qa, c))[1].total_cmp(&unit(sub(qb, c))[1]) });
                    for &i in &sorted {
                        let q = v[i as usize];
                        let d = unit(sub(q, c));
                        let _ = write!(line, " {i}{}:(", if skin[i as usize] { "" } else { "*" });
                        let _ = write!(line, "{:.0},{:.0},{:.1})", back_angle(q, c, out), d[1].asin().to_degrees(), norm(sub(q, c)) - rmm);
                    }
                    eprintln!("{h} {side} ring {r}:{line}");
                    let mut next = Vec::new();
                    for &i in &ring {
                        for &j in nb.get(&i).map_or(&[][..], |x| x.as_slice()) {
                            if seen.insert(j) {
                                next.push(j);
                            }
                        }
                    }
                    ring = next;
                }
            }
            if std::env::var("DEBUG").is_ok_and(|x| x == *h) {
                for el in [4.0, 0.0, -4.0] {
                    for a in (50..80).step_by(2) {
                        let (ar, er) = ((a as f64).to_radians(), f64::to_radians(el));
                        let d = [out * ar.sin() * er.cos(), er.sin(), ar.cos() * er.cos()];
                        let p = add(c, d, rmm);
                        let mut best: Option<(f64, usize)> = None;
                        for (ti, t) in tris.iter().enumerate() {
                            let tv = t.map(|i| v[i as usize]);
                            if let Some(k) = hit(p, d, &tv) && best.is_none_or(|(b, _)| k < b) {
                                best = Some((k, ti));
                            }
                        }
                        let info = best.map(|(k, ti)| format!("{k:.2} mm, tri {:?} at {:?}", tris[ti], add(p, d, k).map(|x| (x * 10.0).round() / 10.0)));
                        eprintln!("{h} {side} el {el} back {a}: {info:?}");
                    }
                }
            }
            eyes.last_mut().unwrap().pop();
            eyes.last_mut().unwrap().push_str(&format!(", \"edge\": [{}]}}", edge.join(", ")));
        }
        format!("\"{h}\": {{{}}}", eyes.join(", "))
    });
    let mut json = String::from("{");
    let _ = write!(json, "{}", rows.join(", "));
    json.push('}');
    std::fs::write(out_file, json).unwrap();
    let _ = median(&[1.0]);
}
