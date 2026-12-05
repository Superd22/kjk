//! Pursed lips: the lips standing out from corners and skin beside them that fall back too far.
//!
//! Each head is drawn from straight in front into a depth map. Across the mouth at the height of the line between the lips (the
//! front-most surface within 1.5 mm above and below it), the reading is how far the surface falls back from the middle to each corner
//! and to 20% of the half width beyond it, averaged over the two sides and the two places, in mm. The half width is the head's own: the
//! lip measure's mouth width on KOTOR, the lip paint's opening on ours. KOTOR's own meshes are read the same way. A head is flagged when
//! its reading is more than LIMIT mm deeper than its KOTOR's, and at least 1 mm deeper than the reference build's (viewer 2) excess.
//!
//! Usage: r54_mouth_purse <KOTOR lips dump> <reference dir> <label=build dir> ...   env OUT, LIMIT (default 2), HALF (default 36)

#[path = "../mouth_a_common/mod.rs"]
#[allow(dead_code)]
mod common;

use common::*;
use serde_json::{json, Map, Value};
use std::path::Path;

fn read(half: f64, p: &[P3], t: &[[usize; 3]], c: P3, width: f64) -> Option<f64> {
    let dm = depth(p, t, c, half);
    let row = ((dm.y0 - c[1]) / PX) as usize;
    let band = &dm.zb[(row - 15) * dm.w..(row + 16) * dm.w];
    let prof: Vec<f64> = (0..dm.w)
        .map(|j| {
            let mut best = f64::NAN;
            for r in 0..31 {
                let z = band[r * dm.w + j];
                if z.is_finite() && (best.is_nan() || z > best) {
                    best = z;
                }
            }
            best
        })
        .collect();
    if prof.iter().all(|v| v.is_nan()) {
        return None;
    }
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    for (j, &v) in prof.iter().enumerate() {
        if v.is_finite() {
            xs.push(dm.x0 + (j as f64 + 0.5) * PX - c[0]);
            ys.push(v);
        }
    }
    let at = |x: f64| interp(x, &xs, &ys, f64::NAN, f64::NAN);
    let mid = at(0.0);
    let mut v = Vec::new();
    for f in [1.0, 1.2] {
        for s in [1.0, -1.0] {
            v.push(mid - at(s * f * width / 2.0));
        }
    }
    let ok: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    if ok.len() >= 2 { Some(ok.iter().sum::<f64>() / ok.len() as f64) } else { None }
}

fn num(v: Option<f64>) -> Value {
    v.map_or(Value::Null, |x| json!(x))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let half: f64 = std::env::var("HALF").map_or(36.0, |v| v.parse().unwrap());
    let limit: f64 = std::env::var("LIMIT").map_or(2.0, |v| v.parse().unwrap());
    let fr = Frame::load();
    let ft = skin_triangles();
    let op = opening();
    let hs = heads();
    let kl = lips(Path::new(&args[0]));

    let ours = |p: &[P3]| {
        let c = dot(&op.mid[21], p);
        let (a, b) = (dot(&op.mid[0], p), dot(&op.mid[42], p));
        let width = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
        read(half, p, &ft, c, width)
    };
    let read_build = |d: &Path| -> Vec<Option<f64>> {
        std::thread::scope(|s| {
            let jobs: Vec<_> = hs
                .iter()
                .map(|h| {
                    let (fr, ours) = (&fr, &ours);
                    s.spawn(move || ours(&fr.read_dir(d, h)))
                })
                .collect();
            jobs.into_iter().map(|j| j.join().unwrap()).collect()
        })
    };
    let kotor: Vec<Option<f64>> = std::thread::scope(|s| {
        let jobs: Vec<_> = hs
            .iter()
            .map(|h| {
                let (fr, kl) = (&fr, &kl);
                s.spawn(move || {
                    let l = &kl[h];
                    let width = l["proportions"][0].as_f64().filter(|w| !w.is_nan())?;
                    let (kv, kf) = kotor_mesh(fr, h);
                    let a = l["anchor"].as_array().unwrap();
                    read(half, &kv, &kf, [0.0, a[1].as_f64().unwrap(), a[0].as_f64().unwrap()], width)
                })
            })
            .collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    let reference = read_build(Path::new(&args[1]));

    let by_head = |r: &[Option<f64>]| -> Value { Value::Object(hs.iter().zip(r).map(|(h, v)| (h.clone(), num(*v))).collect::<Map<_, _>>()) };
    let excess = |r: &[Option<f64>], i: usize| -> Option<f64> { Some(r[i]? - kotor[i]?) };
    let med = |r: &[Option<f64>]| {
        let v: Vec<f64> = (0..hs.len()).filter_map(|i| excess(r, i)).collect();
        median(&v)
    };
    let mut out = Map::new();
    out.insert("kotor".into(), by_head(&kotor));
    out.insert("reference".into(), by_head(&reference));
    let mut flagged = Map::new();
    println!("reference: depth over KOTOR's {} mm on a typical head", nan_text(format!("{:+.2}", med(&reference))));
    let mut labs = Vec::new();
    for a in &args[2..] {
        let (lab, d) = labelled(a);
        let r = read_build(&d);
        let mut bad: Vec<usize> =
            (0..hs.len()).filter(|&i| excess(&r, i).is_some_and(|e| e > limit && e > excess(&reference, i).unwrap_or(0.0) + 1.0)).collect();
        bad.sort_by(|&a, &b| excess(&r, b).partial_cmp(&excess(&r, a)).unwrap());
        let shown: Vec<String> = bad
            .iter()
            .take(14)
            .map(|&i| format!("{} {:+.1} (ref {:+.1})", hs[i], excess(&r, i).unwrap(), excess(&reference, i).unwrap_or(0.0)))
            .collect();
        println!("{lab}: depth over KOTOR's {} mm on a typical head; {} heads flagged: {}", nan_text(format!("{:+.2}", med(&r))), bad.len(), shown.join(", "));
        flagged.insert(lab.clone(), json!(bad.iter().map(|&i| &hs[i]).collect::<Vec<_>>()));
        labs.push((lab, by_head(&r)));
    }
    out.insert("flagged".into(), Value::Object(flagged));
    for (lab, v) in labs {
        out.insert(lab, v);
    }
    if let Ok(path) = std::env::var("OUT") {
        std::fs::write(path, serde_json::to_string(&Value::Object(out)).unwrap()).unwrap();
    }
}
