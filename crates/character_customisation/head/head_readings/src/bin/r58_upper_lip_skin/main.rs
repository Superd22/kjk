//! Reading 58, the skin over the upper lip: creases and lumps in the skin between the nose and the upper lip. This is `mouth_skin.py`.
//!
//! The region is the skin above the lip paint's upper border and below the nose zone, 28 mm each side of the middle. The reading is the RMS
//! of the angle between every two neighbouring triangles of the region, in degrees. A head is flagged when it reads over LIMIT (default 1.3)
//! times the reference build's and at least 2 degrees more.
//!
//! Usage: r58_upper_lip_skin <reference dir> <label=build dir> ...   env OUT (json { label: { head: reading } }, and "flagged"), LIMIT

mod base;

use base::*;
use std::collections::HashMap;
use std::path::Path;

struct Region {
    tris: Vec<[usize; 3]>,
    pairs: Vec<[usize; 2]>,
}

fn region(f: &Frame) -> Region {
    let r = base(f);
    let up = curve(&anchors("UPPER"), &r);
    let mut order: Vec<usize> = (0..up.len()).collect();
    order.sort_by(|&a, &b| up[a][0].partial_cmp(&up[b][0]).unwrap());
    let xs: Vec<f64> = order.iter().map(|&i| up[i][0]).collect();
    let ys: Vec<f64> = order.iter().map(|&i| up[i][1]).collect();
    // numpy's interp with nan outside the curve
    let border = |x: f64| -> f64 {
        if x < xs[0] || x > xs[xs.len() - 1] {
            return f64::NAN;
        }
        let j = xs.partition_point(|&v| v <= x);
        if j == xs.len() {
            return ys[j - 1];
        }
        let s = (ys[j] - ys[j - 1]) / (xs[j] - xs[j - 1]);
        s * (x - xs[j - 1]) + ys[j - 1]
    };
    let skin = skin();
    let nose = in_zone("nose");
    let inside: Vec<bool> = (0..VC)
        .map(|i| {
            skin[i]
                && !nose[i]
                && r[i][0].abs() < 28.0
                && r[i][1] > border(r[i][0]) + 0.3
                && r[i][2] > 5.0
                && r[i][1] < -40.0
        })
        .collect();
    let tris: Vec<[usize; 3]> = tris()
        .into_iter()
        .filter(|t| t.iter().all(|&v| inside[v]))
        .collect();
    let mut edges: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (t, tri) in tris.iter().enumerate() {
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let k = (tri[a].min(tri[b]), tri[a].max(tri[b]));
            edges.entry(k).or_default().push(t);
        }
    }
    let mut pairs: Vec<[usize; 2]> = edges
        .values()
        .filter(|v| v.len() == 2)
        .map(|v| [v[0], v[1]])
        .collect();
    pairs.sort();
    Region { tris, pairs }
}

fn read(reg: &Region, p: &[V3]) -> f64 {
    let n: Vec<V3> = reg
        .tris
        .iter()
        .map(|t| {
            let c = cross(sub(p[t[1]], p[t[0]]), sub(p[t[2]], p[t[0]]));
            let l = norm(c) + 1e-15;
            c.map(|v| v / l)
        })
        .collect();
    let mut sum = 0.0;
    for q in &reg.pairs {
        let a = dot(n[q[0]], n[q[1]]).clamp(-1.0, 1.0).acos().to_degrees();
        sum += a * a;
    }
    (sum / reg.pairs.len() as f64).sqrt()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let limit: f64 = std::env::var("LIMIT")
        .map(|v| v.parse().unwrap())
        .unwrap_or(1.3);
    let f = Frame::new();
    let reg = region(&f);
    let hs = heads();
    let reads = |dir: &str| -> Vec<f64> {
        std::thread::scope(|s| {
            let jobs: Vec<_> = hs
                .iter()
                .map(|h| s.spawn(|| read(&reg, &read_dir(&f, Path::new(dir), h))))
                .collect();
            jobs.into_iter().map(|j| j.join().unwrap()).collect()
        })
    };
    let rf = reads(&args[0]);
    let obj = |v: &[f64]| -> String {
        let items: Vec<String> = hs
            .iter()
            .zip(v)
            .map(|(h, x)| format!("\"{h}\": {x:?}"))
            .collect();
        format!("{{{}}}", items.join(", "))
    };
    let mut out = vec![format!("\"reference\": {}", obj(&rf))];
    let mut flagged = Vec::new();
    let mut sets = Vec::new();
    println!(
        "reference: {} triangles; median {:.1} degrees",
        reg.tris.len(),
        median(&rf)
    );
    for a in &args[1..] {
        let (lab, dir) = a.split_once('=').expect("label=dir");
        let r = reads(dir);
        let mut bad: Vec<usize> = (0..hs.len())
            .filter(|&i| r[i] > limit * rf[i] && r[i] > rf[i] + 2.0)
            .collect();
        bad.sort_by(|&a, &b| (-r[a] / rf[a]).partial_cmp(&(-r[b] / rf[b])).unwrap());
        let list: Vec<String> = bad
            .iter()
            .take(14)
            .map(|&i| format!("{} {:.1} ({:.1})", hs[i], r[i], rf[i]))
            .collect();
        println!(
            "{lab}: median {:.1}; {} heads flagged: {}",
            median(&r),
            bad.len(),
            list.join(", ")
        );
        let names: Vec<String> = bad.iter().map(|&i| format!("\"{}\"", hs[i])).collect();
        flagged.push(format!("\"{lab}\": [{}]", names.join(", ")));
        sets.push(format!("\"{lab}\": {}", obj(&r)));
    }
    out.push(format!("\"flagged\": {{{}}}", flagged.join(", ")));
    out.extend(sets);
    if let Ok(path) = std::env::var("OUT") {
        std::fs::write(&path, format!("{{{}}}", out.join(", ")))
            .unwrap_or_else(|e| panic!("{path}: {e}"));
    }
}
