//! The eyeballs of a solved set pushed forward to meet the lids (`head_eyes::ball`).
//!
//! On the heads built from the sliders, the lids stand off the plain eyeball: the lower lid's margin and the corners float up to a few
//! mm in front of the white, with a shadowed ledge between them. For each head and eye, this step pushes the front of the eyeball
//! forward until it lies just behind the lids, and lets the push fall smoothly across the opening (`ball::fit` with its default
//! settings). Every point moves straight forward, so the eye's paint, which viewer 2 maps by each point's place seen from the front,
//! stays where it was seen from the front, and the iris keeps its shape. No point may show in front of the outer skin outside the
//! opening, from the front or from 35 degrees to either side, as reading 138 looks. The skin, the upper lid piece and the opening do
//! not move.
//! Viewer 2 draws each eyeball with the pushes of its head.
//!
//! With `DENT=<mm>` and `DENT_VIEWS=1`, a point of the plain eyeball that shows through the skin seen from reading 138's views moves
//! back by up to that many mm (of the 12.3 mm eyeball) instead of staying still (`Push::dent`). `CAP=<mm per mm>`
//! makes the eyeball a cap: outside the opening's edge it slopes back behind the skin (`Push::cap`). `BURY=1` moves back every point
//! that lies outside outer skin along its line from the centre, inside the opening's edge too (`Push::bury`). `REACH=<mm>` and
//! `UNDER=<mm>,<mm>` set `Push::reach` and `Push::under`. `SMOOTH=<rounds>` sets `Push::smooth`.
//!
//! Usage: `eyeball_lift <set dir> [<out dir>]`. The set dir holds one `<head>.bin` per head (4,750 float32 positions in metres) and
//! `values.json`, whose `start` names the bases (a sibling folder) whose `base.bin` the upper lid piece is rigged on, as in viewer 2.
//! The out dir, `<set dir>/eyeballs` by default, gets one `<head>.bin` of pushes per head and `report.json`. Inputs are read under
//! `~/.claude/tools/likeness-fit-data` (`LIKENESS_DATA` overrides it).

use head_eyes::ball::{fit, write, Eye, Push};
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

fn input_dir(d: &Path) -> PathBuf {
    d.join("sliders/input")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let set = PathBuf::from(args.first().expect("usage: eyeball_lift <set dir> [<out dir>]"));
    let out = args.get(1).map(PathBuf::from).unwrap_or_else(|| set.join("eyeballs"));
    std::fs::create_dir_all(&out).expect("out dir");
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
    let start = json(&set.join("values.json"))["start"].as_str().expect("values.json start").to_string();
    let base: Vec<V3> = bytes(&set.parent().unwrap().join(&start).join("base.bin")).as_chunks::<24>().0.iter().map(|c| [0, 1, 2].map(|k| f64::from_le_bytes(c[8 * k..8 * k + 8].try_into().unwrap()))).collect();
    let rig = LidRig::new(&tris, &base, &edges);
    // reading 138's head frame: x from the right eye to the left eye of the shared base, y up across it, z forward
    let be: Vec<f64> = bytes(&input_dir(&d).join("base_eyes.bin")).as_chunks::<8>().0.iter().map(|c| f64::from_le_bytes(*c)).collect();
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
    // outer skin, as reading 138 counts it: no hidden vertex, and no vertex on the opening's edge or its copies
    let input = input_dir(&d);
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
    // each opening's edge in order: the upper lid from the inner corner to the outer, then the lower lid back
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
    let mut names: Vec<String> = std::fs::read_dir(&set).expect("set dir").filter_map(|e| e.ok()?.file_name().to_str()?.strip_suffix(".bin").map(String::from)).collect();
    names.sort();
    let s = Push { dent: std::env::var("DENT").ok().map_or(0.0, |v| v.parse().expect("DENT")), dent_views: std::env::var("DENT_VIEWS").is_ok_and(|v| v == "1"), cap: std::env::var("CAP").ok().map_or(0.0, |v| v.parse().expect("CAP")), bury: std::env::var("BURY").is_ok_and(|v| v == "1"), ..Push::default() };
    let mut s = s;
    if let Ok(v) = std::env::var("SMOOTH") {
        s.smooth = v.parse().expect("SMOOTH");
    }
    if let Ok(v) = std::env::var("REACH") {
        s.reach = v.parse().expect("REACH");
    }
    if let Ok(v) = std::env::var("UNDER") {
        let u: Vec<f64> = v.split(',').map(|x| x.parse().expect("UNDER")).collect();
        s.under = [u[0], u[1]];
    }
    let mut report = serde_json::Map::new();
    for h in &names {
        let head: Vec<V3> = bytes(&set.join(format!("{h}.bin"))).as_chunks::<12>().0.iter().map(|c| [0, 1, 2].map(|k| f64::from(f32::from_le_bytes(c[4 * k..4 * k + 4].try_into().unwrap())))).collect();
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
        let mut pushes = Vec::new();
        let mut per = serde_json::Map::new();
        for (e, ed) in edges.iter().enumerate() {
            let k = ed.centre.len() as f64;
            let c = ed.centre.iter().fold([0.0; 3], |s, &v| [0, 1, 2].map(|a| s[a] + head[v as usize][a] / k));
            let r = eyeball_radius(&head, &ed.centre) / 1000.0;
            let opening: Vec<V3> = rings[e].iter().map(|&v| head[v as usize]).collect();
            let (p, info) = fit(&Eye { centre: c, radius: r, lids: &drawn, outer: &outer, opening: &opening, axes }, &s);
            per.insert(["L", "R"][e].into(), serde_json::json!({ "most_mm": info.most, "dent_mm": info.least, "most_in_opening_mm": info.most_open, "mean_in_opening_mm": info.mean_open }));
            pushes.push(p);
        }
        let pushes: [_; 2] = pushes.try_into().unwrap();
        std::fs::write(out.join(format!("{h}.bin")), write(&pushes)).expect("push file");
        report.insert(h.clone(), serde_json::Value::Object(per));
        println!("{h}");
    }
    let note = format!("The eyeball pushes of the set {}, written by head_sliders' eyeball_lift with head_eyes' ball::Push defaults.", set.display());
    std::fs::write(out.join("report.json"), serde_json::to_string_pretty(&serde_json::json!({ "note": note, "heads": report })).unwrap()).expect("report");
}
