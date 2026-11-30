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
//!
//! Usage: `eye_targets_refit <bases dir> <solved set dir> <out eye_targets.json>`. Prints how far the edge targets moved.

#[path = "base_build/mesh.rs"]
#[allow(dead_code)]
mod mesh;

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
    let tuck: Option<f64> = std::env::var("TUCK").ok().map(|v| v.parse().expect("TUCK"));
    let tris: Vec<[usize; 3]> = read_bytes(&data.join("sliders/web/triangles.bin")).as_chunks::<12>().0.iter().map(|c| [0, 1, 2].map(|k| u32::from_le_bytes(c[4 * k..4 * k + 4].try_into().unwrap()) as usize)).collect();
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
    if let Some(from) = tuck {
        for k in ["L", "R"] {
            let e = &lids["eyes"][k];
            let share: Vec<f64> = e["share_from_inner_corner"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
            for (i, v) in ids(&e["edge"]).into_iter().enumerate() {
                if e["lid"][i].as_str() != Some("lower") || share[i] < from {
                    continue;
                }
                let mut nb: Vec<usize> = tris.iter().filter(|t| t.iter().any(|&u| group[u] == group[v])).flatten().copied().filter(|&u| hidden[group[u]] == 0 && !on_edge[group[u]]).collect();
                nb.sort_unstable();
                nb.dedup_by_key(|u| group[*u]);
                if !nb.is_empty() {
                    rim.insert(v, nb);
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
                } else if let Some(nb) = rim.get(&v).filter(|_| edge.contains(&v)) {
                    total += 1;
                    let r = scale(nb.iter().fold([0.0; 3], |s, &u| add(s, fr.local(raw[u]))), 1.0 / nb.len() as f64);
                    let d = sub(r, cfl);
                    let to = add(cfl, scale(d, (radius + stand.unwrap_or(0.3)) / norm(d)));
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
    }
    moved.sort_by(f64::total_cmp);
    let pick = |s: f64| moved.get(((moved.len() as f64 - 1.0) * s) as usize).copied().unwrap_or(f64::NAN);
    println!("{total} edge targets: {} moved back by {:.2} mm at the median, {:.2} at the 90th percentile; {kept} kept", moved.len(), pick(0.5), pick(0.9));
    std::fs::write(&out, serde_json::to_string(&all).unwrap()).expect("out");
}
