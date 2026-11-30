//! A slice through each outer eye corner, seen from above, for drawing: the horizontal plane at the height of KOTOR's painted outer
//! corner cuts our mesh and KOTOR's, and the segments are written in head-frame mm (x toward the head's left, z forward) with our
//! eyeball and KOTOR's as circles in the same plane.
//!
//! With `SLICE=<share>`, the plane is instead the vertical one, seen from the temple side, through the point of the lower arch at that
//! share of its length from the inner corner, and the segments are (z, y).
//!
//! Usage: `corner_slice <out.json> <set dir> <head> [<head> ...]`. Each of our segments carries 1 when both ends are skin.

#[path = "../top_a_common/mod.rs"]
mod common;

use common::{Frame, P3, data_dir, input_dir, kotor_mesh};
use head_readings::io;
use serde_json::json;
use std::path::PathBuf;

fn norm(a: P3) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

/// The segment where the plane `q[axis] = at` cuts the triangle, in the plane's two other coordinates (`keep`), if it does.
fn cut(t: [P3; 3], axis: usize, at: f64, keep: [usize; 2]) -> Option<([f64; 2], [f64; 2])> {
    let mut pts = Vec::new();
    for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
        if (a[axis] - at) * (b[axis] - at) < 0.0 {
            let s = (at - a[axis]) / (b[axis] - a[axis]);
            pts.push(keep.map(|k| a[k] + s * (b[k] - a[k])));
        }
    }
    (pts.len() == 2).then(|| (pts[0], pts[1]))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let set = PathBuf::from(&args[1]);
    let frame = Frame::head();
    let lids = io::json(&data_dir().join("lids/lid_edges.json"));
    let skin: Vec<bool> = io::u8s(&input_dir().join("skin.bin")).iter().map(|&b| b != 0).collect();
    let tris: Vec<[u32; 3]> = io::u32s(&input_dir().join("tris.bin")).as_chunks::<3>().0.to_vec();
    let w = |q: &serde_json::Value| [q[0].as_f64().unwrap(), q[1].as_f64().unwrap(), q[2].as_f64().unwrap()];
    let mut out = serde_json::Map::new();
    for h in &args[2..] {
        let b = io::json(&data_dir().join(format!("top_face_v4_inputs/link8/kballs_rim/{h}.json")));
        let o = io::json(&data_dir().join(format!("top_face_v4_inputs/link8/targets_w/{h}.json")));
        let (kv, kt) = kotor_mesh(h);
        let raw: Vec<P3> = io::f32s(&set.join(format!("{h}.bin"))).as_chunks::<3>().0.iter().map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
        let v: Vec<P3> = raw.iter().map(|q| frame.local(*q)).collect();
        let mut eyes = serde_json::Map::new();
        for side in ["left", "right"] {
            let upper: Vec<P3> = o[side]["upper"].as_array().unwrap().iter().map(|q| frame.local(w(q))).collect();
            let corner = *upper.last().unwrap();
            let kb = b.as_array().unwrap().iter().min_by(|a, c| norm(sub(frame.local(w(&a["centre"])), corner)).total_cmp(&norm(sub(frame.local(w(&c["centre"])), corner)))).unwrap();
            let k = frame.local(w(&kb["centre"]));
            let rk = kb["scale"].as_f64().unwrap() * 12.3;
            let key = if k[0] > 0.0 { "L" } else { "R" };
            let ring: Vec<u32> = lids["eyes"][key]["eyeball_centre_vertices"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
            let n = ring.len() as f64;
            let cw = ring.iter().fold([0.0; 3], |s, &i| [0, 1, 2].map(|a| s[a] + raw[i as usize][a] / n));
            let rmm = head_eyes::piece::eyeball_radius(&raw, &ring);
            let c = frame.local(cw);
            let lower: Vec<P3> = o[side]["lower"].as_array().unwrap().iter().map(|q| frame.local(w(q))).collect();
            let share: Option<f64> = std::env::var("SLICE").ok().map(|v| v.parse().expect("SLICE"));
            let (axis, keep, mark) = match share {
                None => (1, [0, 2], corner),
                Some(f) => (0, [2, 1], lower[((lower.len() - 1) as f64 * f).round() as usize]),
            };
            let at = mark[axis];
            let near = |q: &P3| (q[0] - mark[0]).abs() < 40.0 && (q[2] - mark[2]).abs() < 40.0 && (q[1] - mark[1]).abs() < 40.0;
            let circle = |b: P3, r: f64| -> Vec<f64> { let d = b[axis] - at; if d.abs() < r { vec![b[keep[0]], b[keep[1]], (r * r - d * d).sqrt()] } else { vec![] } };
            let ours: Vec<_> = tris
                .iter()
                .filter(|t| t.iter().any(|&i| near(&v[i as usize])))
                .filter_map(|t| cut(t.map(|i| v[i as usize]), axis, at, keep).map(|(a, bb)| json!([a, bb, u8::from(t.iter().all(|&i| skin[i as usize]))])))
                .collect();
            let theirs: Vec<_> = kt.iter().map(|t| t.map(|i| kv[i as usize])).filter(|t| t.iter().any(near)).filter_map(|t| cut(t, axis, at, keep).map(|(a, bb)| json!([a, bb]))).collect();
            let edge: Vec<_> = lids["eyes"][key]["edge"].as_array().unwrap().iter().map(|e| v[e.as_u64().unwrap() as usize]).map(|q| json!([q[0], q[1], q[2]])).collect();
            eyes.insert(
                side.into(),
                json!({ "corner": [mark[keep[0]], mark[keep[1]]], "ours": ours, "kotor": theirs, "ball": circle(c, rmm), "kball": circle(k, rk), "edge": edge }),
            );
        }
        out.insert(h.clone(), serde_json::Value::Object(eyes));
    }
    std::fs::write(&args[0], serde_json::to_string(&out).unwrap()).expect("out file");
}

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
