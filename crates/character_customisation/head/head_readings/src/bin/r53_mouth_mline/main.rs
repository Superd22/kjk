//! The line between the lips as a person sees it from the front, and how far it bends away from a smooth curve.
//!
//! Each head is drawn from straight in front into a depth map (0.1 mm per pixel). In each column, the line is the row, within 4 mm of
//! the mouth's middle height, where the front surface steps back the most over 0.4 mm. Columns where the lips meet flat, with no step,
//! are skipped. The reading is the line's waves over the middle 2 * HALF mm: after a 3 mm running median, the summed prominence of all
//! its peaks and dips except the largest one. KOTOR's own meshes are read the same way. A head is flagged when it reads over LIMIT mm
//! and at least 0.3 mm over both the reference build (viewer 2) and its KOTOR.
//!
//! Usage: r53_mouth_mline <reference dir> <label=build dir> ...   env KLIPS (`lips dump` of KOTOR's heads), OUT (json), HEADS, HALF
//! (default 16), LIMIT (default 0.5)

#[path = "../mouth_a_common/mod.rs"]
#[allow(dead_code)]
mod common;

use common::*;
use serde_json::{json, Map, Value};
use std::path::Path;

/// scipy's `find_peaks(x, prominence=pmin)`: the prominence of each peak at least `pmin` high.
fn prominences(x: &[f64], pmin: f64) -> Vec<f64> {
    let n = x.len();
    let mut peaks = Vec::new();
    let (mut i, last) = (1, n - 1);
    while i < last {
        if x[i - 1] < x[i] {
            let mut ahead = i + 1;
            while ahead < last && x[ahead] == x[i] {
                ahead += 1;
            }
            if x[ahead] < x[i] {
                peaks.push((i + ahead - 1) / 2);
                i = ahead;
            }
        }
        i += 1;
    }
    peaks
        .into_iter()
        .map(|p| {
            let (mut left_min, mut right_min) = (x[p], x[p]);
            let mut k = p as isize;
            while k >= 0 && x[k as usize] <= x[p] {
                left_min = left_min.min(x[k as usize]);
                k -= 1;
            }
            let mut k = p;
            while k < n && x[k] <= x[p] {
                right_min = right_min.min(x[k]);
                k += 1;
            }
            x[p] - left_min.max(right_min)
        })
        .filter(|&pr| pr >= pmin)
        .collect()
}

struct Reader {
    half: f64,
}

impl Reader {
    /// The line between the lips seen from the front, per column, as (x, y) in mm.
    fn edge(&self, p: &[P3], t: &[[usize; 3]], c: P3) -> (Vec<f64>, Vec<f64>) {
        let dm = depth(p, t, c, self.half);
        let (a, b) = (((12.0 - 4.0) / PX) as usize, ((12.0 + 4.0) / PX) as usize);
        let (mut xs, mut ys) = (Vec::new(), Vec::new());
        for j in 0..dm.w {
            let x = dm.x0 + (j as f64 + 0.5) * PX;
            if (x - c[0]).abs() > self.half {
                continue;
            }
            let col: Vec<f64> = (a..b + 4).map(|r| dm.zb[r * dm.w + j]).map(|z| if z.is_finite() { z } else { f64::NAN }).collect();
            let d: Vec<f64> = (0..col.len() - 4).map(|k| col[k] - col[k + 4]).map(|v| if v.is_nan() { 50.0 } else { v }).collect();
            let mut i = 0;
            for (k, &v) in d.iter().enumerate() {
                if v > d[i] {
                    i = k;
                }
            }
            if d[i] < 0.25 {
                continue;
            }
            let lo = i.saturating_sub(8);
            let hi = (i + 9).min(d.len());
            let w: Vec<f64> = d[lo..hi].iter().map(|v| (v - 0.5 * d[i]).max(0.0)).collect();
            let moment: f64 = w.iter().enumerate().map(|(k, w)| w * k as f64).sum();
            xs.push(x - c[0]);
            ys.push(dm.y0 - ((a + lo) as f64 + moment / w.iter().sum::<f64>() + 2.5) * PX);
        }
        (xs, ys)
    }

    /// The line's waves: after a 3 mm running median, the summed prominence of every peak and dip of its height except the largest one.
    fn read(&self, p: &[P3], t: &[[usize; 3]], c: P3) -> Option<f64> {
        let (x, y) = self.edge(p, t, c);
        if (x.len() as f64) < 0.5 * 2.0 * self.half / PX {
            return None;
        }
        // numpy's arange takes its step from the difference of its first two values
        let start = -self.half;
        let delta = (start + PX) - start;
        let count = ((self.half + PX / 2.0 - start) / PX).ceil() as usize;
        let yi: Vec<f64> = (0..count).map(|i| interp(start + i as f64 * delta, &x, &y, y[0], y[y.len() - 1])).collect();
        let k = (1.5 / PX) as usize;
        let ym: Vec<f64> = (0..yi.len()).map(|i| median(&yi[i.saturating_sub(k)..(i + k + 1).min(yi.len())])).collect();
        let neg: Vec<f64> = ym.iter().map(|v| -v).collect();
        let mut pr = prominences(&ym, 0.12);
        pr.extend(prominences(&neg, 0.12));
        if pr.is_empty() {
            return Some(0.0);
        }
        Some(pr.iter().sum::<f64>() - pr.iter().copied().fold(f64::NEG_INFINITY, f64::max))
    }
}

fn num(v: Option<f64>) -> Value {
    v.map_or(Value::Null, |x| json!(x))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let half: f64 = std::env::var("HALF").map_or(16.0, |v| v.parse().unwrap());
    let limit: f64 = std::env::var("LIMIT").map_or(0.5, |v| v.parse().unwrap());
    let rd = Reader { half };
    let fr = Frame::load();
    let ft = skin_triangles();
    let op = opening();
    let all = heads();
    let hs: Vec<String> = match std::env::var("HEADS") {
        Ok(v) if !v.is_empty() => v.split(',').map(String::from).collect(),
        _ => all,
    };
    let centre = |p: &[P3]| dot(&op.mid[21], p);
    let read_build = |d: &Path| -> Vec<Option<f64>> {
        std::thread::scope(|s| {
            let jobs: Vec<_> = hs
                .iter()
                .map(|h| {
                    let (rd, fr, ft, centre) = (&rd, &fr, &ft, &centre);
                    s.spawn(move || {
                        let p = fr.read_dir(d, h);
                        let c = centre(&p);
                        rd.read(&p, ft, c)
                    })
                })
                .collect();
            jobs.into_iter().map(|j| j.join().unwrap()).collect()
        })
    };
    let reference = read_build(Path::new(&args[0]));
    let kl = lips(Path::new(&std::env::var("KLIPS").expect("env KLIPS")));
    let kotor: Vec<Option<f64>> = std::thread::scope(|s| {
        let jobs: Vec<_> = hs
            .iter()
            .map(|h| {
                let (rd, fr, kl) = (&rd, &fr, &kl);
                s.spawn(move || {
                    let l = &kl[h];
                    if l.is_null() {
                        return None;
                    }
                    let (kv, kf) = kotor_mesh(fr, h);
                    let a = l["anchor"].as_array().unwrap();
                    rd.read(&kv, &kf, [0.0, a[1].as_f64().unwrap(), a[0].as_f64().unwrap()])
                })
            })
            .collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    let med = |r: &[Option<f64>]| nan_text(format!("{:.2}", median(&r.iter().flatten().copied().collect::<Vec<_>>())));
    let by_head = |r: &[Option<f64>]| -> Value { Value::Object(hs.iter().zip(r).map(|(h, v)| (h.clone(), num(*v))).collect::<Map<_, _>>()) };
    let mut out = Map::new();
    out.insert("reference".into(), by_head(&reference));
    out.insert("kotor".into(), by_head(&kotor));
    let mut flagged = Map::new();
    println!("reference: median {}; KOTOR: median {}", med(&reference), med(&kotor));
    let mut labs = Vec::new();
    for a in &args[1..] {
        let (lab, d) = labelled(a);
        let r = read_build(&d);
        let mut bad: Vec<usize> = (0..hs.len())
            .filter(|&i| r[i].is_some_and(|v| v > limit && v > reference[i].unwrap_or(0.0) + 0.3 && v > kotor[i].unwrap_or(0.0) + 0.3))
            .collect();
        bad.sort_by(|&a, &b| r[b].partial_cmp(&r[a]).unwrap());
        let shown: Vec<String> = bad
            .iter()
            .take(14)
            .map(|&i| format!("{} {:.2} (v2 {:.2}, K {:.2})", hs[i], r[i].unwrap(), reference[i].unwrap_or(0.0), kotor[i].unwrap_or(0.0)))
            .collect();
        println!("{lab}: median {}; {} heads flagged: {}", med(&r), bad.len(), shown.join(", "));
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
