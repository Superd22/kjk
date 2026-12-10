//! The eye targets of a set of bases, moved onto the eyeballs that eyeball_fit gave a solved set, for a second solve.
//!
//! The solve sizes each eyeball to KOTOR's and lays the opening's edge on it. Then eyeball_fit shrinks the eyeballs that show through
//! the skin, and the edge is left standing in front of the smaller eyeball, with the lid's lining bare between them (reading 143). Here
//! each head's eyeball targets go to the fitted eyeball, and each edge target moves straight back, seen from
//! the front, until it lies as far from the fitted eyeball's centre, in shares of the radius, as it lay from the solved one's. The opening
//! keeps its outline seen from the front. A target that cannot get there without moving sideways stays where it is. The other targets
//! (the corner rule's) do not move. With `KEEP_CENTRE=1`, the eyeball keeps the solved centre and only takes the fitted size, and the
//! edge targets are measured from the solved centre: this ignores the fit's moves back, and it read better on reading 141 (q63s). With `STAND_MM=<mm>`, each edge target goes instead to that far outside the fitted eyeball (in
//! head-frame mm, with base_build's radius), when it lies further out. With `TUCK=<share>`, each edge target of the lower lid from that
//! share of the way from the inner corner on goes instead onto the line from the fitted eyeball's centre to the mean of its outer skin
//! neighbours (the lid's rim), at the fitted radius plus `STAND_MM` (0.3 if unset): the lid's margin then runs straight in from the rim
//! to the eyeball and hides behind the rim from the side views, where it otherwise reaches further round the eyeball than the rim.
//! With `TUCK_UPPER=1`, every edge target of the upper lid goes there too, so the upper lid's lining no longer runs far up the eyeball
//! behind the rim, where the paint's lash line and liner, painted along the edge, showed on the rim's underside at three quarters.
//! Without `TUCK`, only the upper lid is tucked. `TUCK_UPPER_TO=<share>` tucks the upper lid only up to that share of the way from
//! the inner corner (for `TUCK_RIM` too), so the outer corner keeps its place. `TUCK_UPPER_SHARE=<share>` moves each upper target only that share of the way
//! to its tucked place, since the solve follows the edge and a full tuck makes the openings too short (reading 136). With `TUCK_RIM=1`
//! (in place of `TUCK_UPPER`), each upper edge target but the corners goes instead onto the fitted eyeball straight behind the lid's
//! rim, seen from the eyeball's centre: the rim is the lowest vertex, round the left to right axis, of the first 8 rings of the lid
//! piece's path out from that edge vertex. The pocket behind the rim (reading 144) then closes without moving the rim.
//! With `RIM_HOLD=<weight>` as well, each of those rim vertices gets a target of that weight at its place in the solved set, so the
//! solve keeps the visible upper lid where it was while the edge moves behind it (the edge pulled the lid down, reading 136). With
//! `TUCK_POCKET_MM=<mm>` in place of `TUCK_UPPER_SHARE`, each upper target moves only as far toward its tucked place as brings its
//! pocket down to that depth, so paths with no deep pocket keep their edge. The solve follows only part of a tuck, so `TUCK_GAIN`
//! (1 if unset) multiplies that move. Only the rims of the paths that are not tucked are then held. With `TUCK` too, the outer skin neighbours of each tucked lower edge vertex (the lower lid's rim) are held the same way.
//!
//! Usage: `eye_targets_refit <bases dir> <solved set dir> <out eye_targets.json>`. Prints how far the edge targets moved.

#[path = "base_build/mesh.rs"]
#[allow(dead_code)]
mod mesh;

use head_eyes::piece::{EyeEdge, LidRig};
use mesh::*;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn json_file(p: &Path) -> Value {
    serde_json::from_slice(&read_bytes(p)).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (bases, set, out) = (PathBuf::from(&args[0]), PathBuf::from(&args[1]), PathBuf::from(&args[2]));
    let data = Path::new(&std::env::var("HOME").unwrap()).join(".claude/tools/likeness-fit-data");
    let e = f64s(&data.join("sliders/input/base_eyes.bin"));
    let fr = Frame::new([[e[0], e[1], e[2]], [e[3], e[4], e[5]]]);
    let lids = json_file(&data.join("lids/lid_edges.json"));
    let ids = |v: &Value| -> Vec<usize> { v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect() };
    let rings: Vec<Vec<usize>> = ["L", "R"].iter().map(|k| ids(&lids["eyes"][*k]["eyeball_centre_vertices"])).collect();
    let edges: Vec<Vec<usize>> = ["L", "R"].iter().map(|k| ids(&lids["eyes"][*k]["edge"])).collect();
    let keep_centre = std::env::var("KEEP_CENTRE").is_ok_and(|v| v == "1");
    let stand: Option<f64> = std::env::var("STAND_MM").ok().map(|v| v.parse().expect("STAND_MM"));
    let tuck_upper = std::env::var("TUCK_UPPER").is_ok_and(|v| v == "1");
    let tuck_share: f64 = std::env::var("TUCK_UPPER_SHARE").ok().map_or(1.0, |v| v.parse().expect("TUCK_UPPER_SHARE"));
    let tuck_upper_to: f64 = std::env::var("TUCK_UPPER_TO").ok().map_or(1.0, |v| v.parse().expect("TUCK_UPPER_TO"));
    let tuck: Option<f64> = std::env::var("TUCK").ok().map(|v| v.parse().expect("TUCK")).or(tuck_upper.then_some(2.0));
    let tris: Vec<[usize; 3]> = read_bytes(&data.join("sliders/web/triangles.bin")).as_chunks::<12>().0.iter().map(|c| [0, 1, 2].map(|k| u32::from_le_bytes(c[4 * k..4 * k + 4].try_into().unwrap()) as usize)).collect();
    // with TUCK_RIM=1, each upper edge vertex's path out over the lid (the lid piece's rig, on the bases' own base head)
    let tuck_rim = std::env::var("TUCK_RIM").is_ok_and(|v| v == "1");
    let pocket_mm: Option<f64> = std::env::var("TUCK_POCKET_MM").ok().map(|v| v.parse().expect("TUCK_POCKET_MM"));
    let tuck_gain: f64 = std::env::var("TUCK_GAIN").ok().map_or(1.0, |v| v.parse().expect("TUCK_GAIN"));
    let rim_hold: Option<f64> = std::env::var("RIM_HOLD").ok().map(|v| v.parse().expect("RIM_HOLD"));
    let mut path_of: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
    if tuck_rim {
        let u = |v: &Value| v.as_u64().unwrap() as u32;
        let eyes: Vec<EyeEdge> = ["L", "R"]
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
        let base: Vec<P3> = f64s(&bases.join("base.bin")).as_chunks::<3>().0.to_vec();
        let t32: Vec<[u32; 3]> = tris.iter().map(|t| t.map(|v| v as u32)).collect();
        let rig = LidRig::new(&t32, &base, &eyes);
        for eye in &rig.eyes {
            let n = eye.upper.len();
            // the corners keep their place
            let last = ((n as f64 - 1.0) * tuck_upper_to).round() as usize;
            for p in &eye.upper[1..last.clamp(1, n - 1)] {
                path_of.insert(p[0] as usize, p.iter().map(|&v| v as usize).collect());
            }
        }
    }
    let input = data.join("sliders/input");
    let group: Vec<usize> = read_bytes(&input.join("group.bin")).as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c) as usize).collect();
    let hidden = read_bytes(&input.join("hidden.bin"));
    let mut on_edge = vec![false; hidden.len()];
    for k in ["L", "R"] {
        for v in ids(&lids["eyes"][k]["edge"]) {
            on_edge[group[v]] = true;
        }
        for pair in lids["eyes"][k]["edge_copies"].as_array().unwrap() {
            for v in ids(pair) {
                on_edge[group[v]] = true;
            }
        }
    }
    // each lower edge vertex past the tuck share, with its outer skin neighbours
    let mut rim: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
    let mut upper_edge: std::collections::HashMap<usize, bool> = std::collections::HashMap::new();
    if let Some(from) = tuck {
        for k in ["L", "R"] {
            let e = &lids["eyes"][k];
            let share: Vec<f64> = e["share_from_inner_corner"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
            for (i, v) in ids(&e["edge"]).into_iter().enumerate() {
                let upper = e["lid"][i].as_str() != Some("lower");
                if upper && (!tuck_upper || share[i] > tuck_upper_to) || !upper && share[i] < from {
                    continue;
                }
                let mut nb: Vec<usize> = tris.iter().filter(|t| t.iter().any(|&u| group[u] == group[v])).flatten().copied().filter(|&u| hidden[group[u]] == 0 && !on_edge[group[u]]).collect();
                nb.sort_unstable();
                nb.dedup_by_key(|u| group[*u]);
                if !nb.is_empty() {
                    rim.insert(v, nb);
                    upper_edge.insert(v, upper);
                }
            }
        }
    }
    let mut all = json_file(&bases.join("eye_targets.json"));
    let (mut moved, mut kept, mut total) = (Vec::new(), 0, 0);
    for (h, list) in all.as_object_mut().unwrap() {
        let f = set.join(format!("{h}.bin"));
        if !f.exists() {
            continue;
        }
        let raw: Vec<P3> = read_bytes(&f).as_chunks::<12>().0.iter().map(|c| [0, 1, 2].map(|k| f64::from(f32::from_le_bytes(c[4 * k..4 * k + 4].try_into().unwrap())))).collect();
        let list = list.as_array_mut().unwrap();
        let mut held: Vec<Value> = Vec::new();
        let point = |t: &Value| -> P3 { [1, 2, 3].map(|k| t[k].as_f64().unwrap()) };
        for (ring, edge) in rings.iter().zip(&edges) {
            let mean = |pts: &[P3]| scale(pts.iter().fold([0.0; 3], |s, q| add(s, *q)), 1.0 / pts.len() as f64);
            let rms = |pts: &[P3], c: P3| (pts.iter().map(|q| norm(sub(*q, c)).powi(2)).sum::<f64>() / pts.len() as f64).sqrt();
            let solved: Vec<P3> = list.iter().filter(|t| ring.contains(&(t[0].as_u64().unwrap() as usize))).map(point).collect();
            if solved.len() != ring.len() {
                continue;
            }
            let fitted: Vec<P3> = ring.iter().map(|&v| raw[v]).collect();
            let (cs, cf) = (mean(&solved), mean(&fitted));
            let k = rms(&fitted, cf) / rms(&solved, cs);
            let cfl = if keep_centre { fr.local(cs) } else { fr.local(cf) };
            let radius = 12.3 / 6.907 * rms(&fitted.iter().map(|q| fr.local(*q)).collect::<Vec<_>>(), cfl);
            for t in list.iter_mut() {
                let v = t[0].as_u64().unwrap() as usize;
                let p = point(t);
                let np = if ring.contains(&v) {
                    if keep_centre { add(cs, scale(sub(p, cs), k)) } else { raw[v] }
                } else if let Some(path) = path_of.get(&v).filter(|_| edge.contains(&v)) {
                    // the rim: the path's vertex lowest round the left to right axis through the eyeball's centre, in its first 8 rings;
                    // the target goes onto the fitted eyeball straight behind it, seen from the centre
                    total += 1;
                    let beta = |q: P3| { let d = sub(fr.local(q), cfl); d[1].atan2(d[2]) };
                    let ri = path.iter().take(9).copied().min_by(|a, b| beta(raw[*a]).total_cmp(&beta(raw[*b]))).unwrap();
                    let r = raw[ri];
                    let d = sub(fr.local(r), cfl);
                    let mut to = add(cfl, scale(d, (radius + stand.unwrap_or(0.3)) / norm(d)));
                    let share = match pocket_mm {
                        // only as far as brings the pocket (reading 144: the angle from the rim up to the edge times the rim's distance from the axis) to the limit
                        Some(lim) => {
                            let (b0, bm, rm) = (beta(p), beta(r), d[1].hypot(d[2]));
                            if (b0 - bm) * rm <= lim { 0.0 } else { (tuck_gain * ((b0 - bm) * rm - lim) / ((b0 - bm) * rm)).clamp(0.0, 1.0) }
                        }
                        None => tuck_share,
                    };
                    // with TUCK_POCKET_MM, only the rims of the paths that need no tuck are held, since a held rim fights a deep tuck
                    if let Some(w) = rim_hold.filter(|_| (pocket_mm.is_none() || share == 0.0) && !held.iter().any(|t| t[0].as_u64() == Some(ri as u64))) {
                        held.push(serde_json::json!([ri, r[0], r[1], r[2], w]));
                    }
                    to = add(fr.local(p), scale(sub(to, fr.local(p)), share));
                    moved.push(norm(sub(to, fr.local(p))));
                    fr.world(to)
                } else if let Some(nb) = rim.get(&v).filter(|_| edge.contains(&v)) {
                    total += 1;
                    let r = scale(nb.iter().fold([0.0; 3], |s, &u| add(s, fr.local(raw[u]))), 1.0 / nb.len() as f64);
                    if let Some(w) = rim_hold.filter(|_| !upper_edge[&v]) {
                        for &u in nb {
                            if !held.iter().any(|t| t[0].as_u64() == Some(u as u64)) {
                                held.push(serde_json::json!([u, raw[u][0], raw[u][1], raw[u][2], w]));
                            }
                        }
                    }
                    let d = sub(r, cfl);
                    let mut to = add(cfl, scale(d, (radius + stand.unwrap_or(0.3)) / norm(d)));
                    if upper_edge[&v] {
                        to = add(fr.local(p), scale(sub(to, fr.local(p)), tuck_share));
                    }
                    moved.push(norm(sub(to, fr.local(p))));
                    fr.world(to)
                } else if edge.contains(&v) {
                    total += 1;
                    let q = sub(fr.local(p), cfl);
                    // seen from the front the target keeps (x, y); its distance from the centre goes from d to d * k
                    let want = match stand {
                        Some(st) => (radius + st).min(norm(q) * k).max(0.0),
                        None => norm(q) * k,
                    };
                    let side = q[0] * q[0] + q[1] * q[1];
                    if want * want <= side || q[2] <= 0.0 {
                        kept += 1;
                        continue;
                    }
                    let z = (want * want - side).sqrt();
                    moved.push(q[2] - z);
                    fr.world(add(cfl, [q[0], q[1], z]))
                } else {
                    continue;
                };
                for a in 0..3 {
                    t[a + 1] = serde_json::json!(np[a]);
                }
            }
        }
        list.retain(|t| !held.iter().any(|h| h[0] == t[0]));
        list.extend(held);
    }
    moved.sort_by(f64::total_cmp);
    let pick = |s: f64| moved.get(((moved.len() as f64 - 1.0) * s) as usize).copied().unwrap_or(f64::NAN);
    println!("{total} edge targets: {} moved back by {:.2} mm at the median, {:.2} at the 90th percentile; {kept} kept", moved.len(), pick(0.5), pick(0.9));
    std::fs::write(&out, serde_json::to_string(&all).unwrap()).expect("out");
}
