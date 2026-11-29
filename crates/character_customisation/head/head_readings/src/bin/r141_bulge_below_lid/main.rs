//! Reading 141, the bulge under the lower lid: how far the skin under each lower lid stands forward of the straight line from the lid's
//! edge to the cheek, seen in profile, against KOTOR's.
//!
//! Readings 25 and 139 look for a trough, a place lower than the skin above and below it. Under KOTOR's lower lids, the skin falls back
//! from the cheek toward the eye, and the lid's own edge stands a little forward of the skin just under it. So KOTOR's heads read a
//! trough just under the edge, as deep as or deeper than a head with a bag. A bag is the other way round: the skin under the lid comes
//! forward of the line from the lid's edge to the cheek, as a rounded ridge with a soft groove under it.
//!
//! The skin is read on vertical slices every 2 mm, from 20 to 46 mm from the middle, on both sides, and only where the slice crosses the
//! middle 60% of the eye's opening. Near the corners the lid's edge turns up, and the line to the cheek no longer runs under the lid. On
//! each slice, the profile is the front-most point of the skin every 0.5 mm. The lid's edge is the top of the profile under the opening.
//! On our heads it is the last row of skin, going up from the cheek, before the eyeball shows in front of the skin (as reading 136
//! reads the white, the pushed eyeball when the set's push dir is given). On KOTOR's heads, which paint their eyes, it is the row of the
//! lower arch as `kotor_white` traces it from KOTOR's eyeball (`top_face_v4_inputs/link8/targets_w`, `KOTOR_OUTLINES` overrides it). The cheek is
//! the profile REACH (12 mm) under the edge. The slice's bulge is the most that the profile stands forward of the straight line between
//! the two, in mm, and 0 when it stays behind it. A head's value is the mean over its slices.
//!
//! A head is flagged when its value is larger than KOTOR's by more than MARGIN (0.3 mm).
//!
//! Usage: `r141_bulge_below_lid <out.json> <label=set dir[:push dir]> ...`, where the set dir holds `<head>.bin` (4,750 float32
//! positions in metres) and the push dir the eyeball pushes of `head_eyes::ball`, as readings 136 and 138 take them. KOTOR is added as
//! "kotor". `SLICES=1` prints every slice.

#[path = "../top_a_common/mod.rs"]
mod common;

use common::{Frame, P3, corners, data_dir, env_f64, fixed, input_dir, json_opt, kotor_mesh, median, par_map, read_heads, sample, sources};
use head_readings::io;
use std::fmt::Write as _;
use std::path::PathBuf;

const ROW: f64 = 0.5;
/// How far in front of the skin the eyeball must lie to show, in mm (reading 136's).
const EYE_IN_FRONT: f64 = 0.05;
const TOP: f64 = 4.0;
const BOTTOM: f64 = -34.0;
/// The share of the opening's width, from its inner side, that the slices cover. Near the corners the lid's edge turns up and the line
/// to the cheek no longer runs under the lid.
const MIDDLE: [f64; 2] = [0.2, 0.8];

fn xs() -> Vec<f64> {
    [1.0, -1.0].iter().flat_map(|s| (20..47).step_by(2).map(move |x| s * f64::from(x))).collect()
}

fn patch(v: &[P3], t: &[[u32; 3]]) -> Vec<[u32; 3]> {
    t.iter()
        .copied()
        .filter(|tri| {
            let c = corners(v, tri);
            let lo = |k: usize| c[0][k].min(c[1][k]).min(c[2][k]);
            let hi = |k: usize| c[0][k].max(c[1][k]).max(c[2][k]);
            hi(0) > -48.0 && lo(0) < 48.0 && lo(0).abs().max(hi(0).abs()) > 18.0 && hi(1) > BOTTOM - 2.0 && lo(1) < TOP + 2.0 && hi(2) > -2.0
        })
        .collect()
}

/// The front-most z on each row of the slice at x, from BOTTOM up to TOP (none where the slice has nothing), and whether the eyeball
/// is the front-most there.
fn profile(p: &[P3], ball: &[P3], x: f64) -> (Vec<Option<f64>>, Vec<bool>) {
    let rows = ((TOP - BOTTOM) / ROW).round() as usize + 1;
    let mut z = vec![None::<f64>; rows];
    let mut eye = vec![false; rows];
    for (k, q) in p.iter().map(|q| (false, q)).chain(ball.iter().map(|q| (true, q))).filter(|(_, q)| (q[0] - x).abs() < 0.3 && q[2] > 0.0) {
        let j = ((q[1] - BOTTOM) / ROW).round();
        if j >= 0.0 && (j as usize) < rows {
            let j = j as usize;
            // the eyeball shows only where it lies EYE_IN_FRONT in front of the skin
            let lead = if k { q[2] - EYE_IN_FRONT } else { q[2] };
            if z[j].is_none_or(|o| lead > o) {
                z[j] = Some(lead);
                eye[j] = k;
            }
        }
    }
    (z, eye)
}

/// The bulge of one slice: the most the profile stands forward of the line from the edge's row down to the cheek, REACH under it.
fn bulge(z: &[Option<f64>], edge: usize, reach: f64) -> Option<f64> {
    let k = (reach / ROW).round() as usize;
    if edge < k {
        return None;
    }
    let (ze, zc) = (z[edge]?, z[edge - k]?);
    let mut most = 0.0f64;
    for j in edge - k..=edge {
        let t = (edge - j) as f64 / k as f64;
        let line = ze + (zc - ze) * t;
        most = most.max(z[j]? - line);
    }
    Some(most)
}

/// Our edge on a slice: going up from the cheek, the last row of skin before the eyeball shows.
fn our_edge(z: &[Option<f64>], eye: &[bool], from: usize) -> Option<usize> {
    let mut j = from;
    z[j]?;
    while j + 1 < z.len() && z[j + 1].is_some() && !eye[j + 1] {
        j += 1;
    }
    (j + 1 < z.len() && eye[j + 1]).then_some(j)
}

/// The x span and lower arch of each eye's opening, as (x, y) points, +x eye first. For ours, the opening's edge ring; for KOTOR, its
/// painted lower arch.
type Arch = [Vec<[f64; 2]>; 2];

fn lid_at(line: &[[f64; 2]], x: f64) -> Option<f64> {
    let mut y = None::<f64>;
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        if (a[0] - x) * (b[0] - x) <= 0.0 && a[0] != b[0] {
            let v = a[1] + (x - a[0]) / (b[0] - a[0]) * (b[1] - a[1]);
            y = Some(y.map_or(v, |o| o.min(v)));
        }
    }
    y
}

fn ids(v: &serde_json::Value) -> Vec<usize> {
    v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect()
}

fn our_arches(v: &[P3], lids: &serde_json::Value) -> Arch {
    let mut out = [Vec::new(), Vec::new()];
    for k in ["L", "R"] {
        let e = &lids["eyes"][k];
        let edge = ids(&e["edge"]);
        let share: Vec<f64> = e["share_from_inner_corner"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        let mut low: Vec<(f64, usize)> = (0..edge.len()).filter(|&i| e["lid"][i].as_str() == Some("lower")).map(|i| (share[i], edge[i])).collect();
        low.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut line = vec![e["inner_corner"].as_u64().unwrap() as usize];
        line.extend(low.into_iter().map(|x| x.1));
        line.push(e["outer_corner"].as_u64().unwrap() as usize);
        let pts: Vec<[f64; 2]> = line.into_iter().map(|i| [v[i][0], v[i][1]]).collect();
        let k = usize::from(pts[0][0] < 0.0);
        out[k] = pts;
    }
    out
}

fn kotor_arches(h: &str, frame: &Frame) -> Option<Arch> {
    let path = data_dir().join(std::env::var("KOTOR_OUTLINES").unwrap_or_else(|_| "top_face_v4_inputs/link8/targets_w".into())).join(format!("{h}.json"));
    if !path.exists() {
        return None;
    }
    let o = io::json(&path);
    let mut out = [Vec::new(), Vec::new()];
    for side in ["left", "right"] {
        let pts: Vec<[f64; 2]> = o[side]["lower"]
            .as_array()
            .unwrap()
            .iter()
            .map(|q| {
                let l = frame.local([q[0].as_f64().unwrap(), q[1].as_f64().unwrap(), q[2].as_f64().unwrap()]);
                [l[0], l[1]]
            })
            .collect();
        let k = usize::from(pts[0][0] < 0.0);
        out[k] = pts;
    }
    Some(out)
}

/// Each slice's x and bulge. `kotor` reads the edge's row from the arch; ours finds it going up from under the arch.
fn slices(p: &[P3], ball: &[P3], arch: &Arch, kotor: bool, reach: f64) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    for x in xs() {
        let line = &arch[usize::from(x < 0.0)];
        let (lo, hi) = line.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[0]), b.max(p[0])));
        let t = (x - lo) / (hi - lo);
        if !(MIDDLE[0]..=MIDDLE[1]).contains(&t) {
            continue;
        }
        let Some(y) = lid_at(line, x) else { continue };
        let (z, eye) = profile(p, ball, x);
        let start = ((y - BOTTOM) / ROW).floor() as usize;
        let edge = if kotor {
            (0..=start.min(z.len() - 1)).rev().find(|&j| z[j].is_some())
        } else {
            our_edge(&z, &eye, ((y - 3.0 - BOTTOM) / ROW).floor() as usize)
        };
        if let Some(b) = edge.and_then(|e| bulge(&z, e, reach)) {
            out.push((x, b));
        }
    }
    out
}

/// Points over both eyeballs as viewer 2 draws them, in the head frame: pushed by `<push dir>/<head>.bin` when given, else the plain
/// sphere round each eye's 8 ring vertices.
fn eyeballs(raw: &[P3], lids: &serde_json::Value, frame: &Frame, push: Option<PathBuf>) -> Vec<P3> {
    let push = push.map(|f| head_eyes::ball::read(&std::fs::read(&f).unwrap_or_else(|e| panic!("{}: {e}", f.display()))));
    let bt = head_eyes::ball::triangles();
    let mut out = Vec::new();
    for (key, e) in [("L", 0), ("R", 1)] {
        let ring: Vec<u32> = lids["eyes"][key]["eyeball_centre_vertices"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
        let k = ring.len() as f64;
        let c = ring.iter().fold([0.0; 3], |s, &v| [0, 1, 2].map(|a| s[a] + raw[v as usize][a] / k));
        let pu = push.as_ref().map_or(&[][..], |p| p[e].as_slice());
        let pts: Vec<P3> = head_eyes::ball::points(c, head_eyes::piece::eyeball_radius(raw, &ring) / 1000.0, pu).iter().map(|q| frame.local(*q)).collect();
        out.extend(sample(&pts, &bt, 0.25));
    }
    out
}

fn mean(v: &[(f64, f64)]) -> Option<f64> {
    (!v.is_empty()).then(|| v.iter().map(|s| s.1).sum::<f64>() / v.len() as f64)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out_file = args.first().expect("usage: r141_bulge_below_lid <out.json> <label=full build dir> ...");
    let srcs = sources(&args[1..]);
    let margin = env_f64("MARGIN", 0.3);
    let reach = env_f64("REACH", 12.0);
    let show = std::env::var("SLICES").is_ok();
    let frame = Frame::head();
    let lids = io::json(&data_dir().join("lids/lid_edges.json"));
    let skin: Vec<bool> = io::u8s(&input_dir().join("skin.bin")).iter().map(|&b| b != 0).collect();
    let tris: Vec<[u32; 3]> = io::u32s(&input_dir().join("tris.bin")).as_chunks::<3>().0.iter().copied().filter(|t| t.iter().all(|&i| skin[i as usize])).collect();
    let heads = read_heads();
    let rows: Vec<Vec<Vec<(f64, f64)>>> = par_map(heads.len(), |i| {
        let Some(ka) = kotor_arches(&heads[i], &frame) else {
            return vec![Vec::new(); srcs.len() + 1];
        };
        let (kv, kt) = kotor_mesh(&heads[i]);
        let mut r = vec![slices(&sample(&kv, &patch(&kv, &kt), 0.25), &[], &ka, true, reach)];
        for (_, d) in &srcs {
            let (dir, pushes) = match d.to_str().unwrap().split_once(':') {
                Some((a, b)) => (PathBuf::from(a), Some(PathBuf::from(b))),
                None => (d.clone(), None),
            };
            let raw: Vec<P3> = io::f32s(&dir.join(format!("{}.bin", heads[i]))).as_chunks::<3>().0.iter().map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
            let v: Vec<P3> = raw.iter().map(|q| frame.local(*q)).collect();
            let ball = eyeballs(&raw, &lids, &frame, pushes.as_ref().map(|l| l.join(format!("{}.bin", heads[i]))));
            r.push(slices(&sample(&v, &patch(&v, &tris), 0.25), &ball, &our_arches(&v, &lids), false, reach));
        }
        r
    });
    let labels: Vec<&str> = std::iter::once("kotor").chain(srcs.iter().map(|(l, _)| l.as_str())).collect();
    let mut json = String::from("{");
    for (h, (name, row)) in heads.iter().zip(&rows).enumerate() {
        if h > 0 {
            json.push_str(", ");
        }
        let _ = write!(json, "\"{name}\": {{");
        for (k, (l, v)) in labels.iter().zip(row).enumerate() {
            let sl: Vec<String> = v.iter().map(|s| format!("[{}, {:.3}]", s.0, s.1)).collect();
            let _ = write!(json, "{}\"{l}\": {}, \"{l}_slices\": [{}]", if k > 0 { ", " } else { "" }, json_opt(mean(v)), sl.join(", "));
        }
        json.push('}');
        if show {
            for (l, v) in labels.iter().zip(row) {
                let sl: Vec<String> = v.iter().map(|s| format!("{}:{:.2}", s.0, s.1)).collect();
                println!("{name} {l}: {}", sl.join(" "));
            }
        }
    }
    json.push('}');
    std::fs::write(out_file, json).unwrap_or_else(|e| panic!("{out_file}: {e}"));
    for (k, l) in labels.iter().enumerate() {
        let v: Vec<f64> = rows.iter().filter_map(|r| mean(&r[k])).collect();
        if k == 0 {
            println!("{l}: bulge under the lower lid {} mm on a typical head", fixed(median(&v), 2));
            continue;
        }
        let flags: Vec<String> = heads
            .iter()
            .zip(&rows)
            .filter_map(|(h, r)| match (mean(&r[k]), mean(&r[0])) {
                (Some(a), Some(b)) if a > b + margin => Some(format!("{h} ({a:.2} mm against KOTOR's {b:.2})")),
                _ => None,
            })
            .collect();
        println!("{l}: bulge under the lower lid {} mm on a typical head; {} heads flagged: {}", fixed(median(&v), 2), flags.len(), flags.join(", "));
    }
}
