//! Reading 135, the pocket at the mouth corners. On our bases, the slit between the lips stays open, about 1 mm high and 2 mm deep, right
//! up to each corner of the mouth. Seen at three quarters, each corner then ends in a small dark pocket with a white tip. A real closed
//! mouth has no such hole: its lips touch at the corners. Reading 134 does not see the pocket, because no skin folds back there.
//!
//! The reading draws the skin round each corner as a depth map, seen from the front and from YAW (35) degrees to each side, with
//! pixels of PX (0.05 mm). A pocket is a narrow hole in that map. The map is closed with a square of half-width HOLE (0.75 mm): each
//! pixel takes the largest depth within the square, then the smallest of those. A hole narrower than the square fills up, and broad
//! shapes such as the lips' own curves do not change. The reading adds up the area of the pixels within NEAR (2.5 mm) of the corner, in
//! the picture, that lie more than DEEP (0.75 mm) below the closed map. A corner is the point where the lip paint's upper and lower
//! opening edges meet. A head's value is its larger corner, from the view that shows the most (mm²).
//!
//! A head is flagged when its value is over MARK (0.5 mm²). NEAR is 2.5 mm because, from the far side, the reading also sees the
//! ordinary crease between the lips 3 to 4 mm in from each corner, which every closed mouth has. The bare cleaned shared base of
//! `base_build` (commit 6921a2c2) reads 1.13 mm² at the head's right corner and 0.52 mm² at its left.
//!
//! Since 2026-12-01 the reading also reads KOTOR's own corners the same way, from the scorecard's file of KOTOR's lips, and a head is
//! flagged only when its value is over KOTOR's own by MARK, because KOTOR's corners do have folds and pockets of their own (set
//! `AGAINST_KOTOR=0` for the old absolute mark).
//!
//! Usage: `r135_corner_pocket <label=build dir> ...`, env `OUT` (json { "flagged": { label: [heads] }, "values": { label: { head: value } } }),
//! `MARK`, `NEAR`, `YAW`, `PX`, `HOLE`, `DEEP`.

#[path = "../mouth_a_common/mod.rs"]
#[allow(dead_code)]
mod common;

use common::*;
use head_readings::io;

fn env_f64(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

struct Opts {
    near: f64,
    px: f64,
    hole: f64,
    deep: f64,
}

/// Every triangle of the head mesh. The pocket's floor lies on the slit's inner skin and the mouth bag, so none is left out.
fn triangles() -> Vec<[usize; 3]> {
    io::u32s(&data().join("sliders/web/triangles.bin")).as_chunks::<3>().0.iter().map(|c| [c[0] as usize, c[1] as usize, c[2] as usize]).collect()
}

/// Running maximum (`up`) or minimum over `r` pixels to each side, along rows and then columns.
fn square(z: &[f64], w: usize, h: usize, r: usize, up: bool) -> Vec<f64> {
    let pick = |a: f64, b: f64| if up { a.max(b) } else { a.min(b) };
    let mut a = vec![0.0; z.len()];
    for y in 0..h {
        for x in 0..w {
            let (lo, hi) = (x.saturating_sub(r), (x + r).min(w - 1));
            a[y * w + x] = (lo..=hi).map(|i| z[y * w + i]).reduce(pick).unwrap();
        }
    }
    let mut b = vec![0.0; z.len()];
    for y in 0..h {
        let (lo, hi) = (y.saturating_sub(r), (y + r).min(h - 1));
        for x in 0..w {
            b[y * w + x] = (lo..=hi).map(|i| a[i * w + x]).reduce(pick).unwrap();
        }
    }
    b
}

/// The pocket's area at the corner `c` seen from `yaw` degrees (mm²).
fn pocket(p: &[P3], tris: &[[usize; 3]], c: P3, yaw: f64, o: &Opts) -> f64 {
    let (s, k) = yaw.to_radians().sin_cos();
    let turn = |q: P3| {
        let d = [q[0] - c[0], q[1] - c[1], q[2] - c[2]];
        [k * d[0] - s * d[2], d[1], s * d[0] + k * d[2]]
    };
    let half = o.near + 2.0 * o.hole + 1.0;
    let n = (2.0 * half / o.px) as usize;
    let q: Vec<P3> = p.iter().map(|&v| turn(v)).map(|v| [(v[0] + half) / o.px, (half - v[1]) / o.px, v[2]]).collect();
    let mut zb = vec![f64::NEG_INFINITY; n * n];
    let nf = n as f64;
    for t in tris {
        let (a, b, cc) = (q[t[0]], q[t[1]], q[t[2]]);
        let (xmin, xmax) = (a[0].min(b[0]).min(cc[0]), a[0].max(b[0]).max(cc[0]));
        let (ymin, ymax) = (a[1].min(b[1]).min(cc[1]), a[1].max(b[1]).max(cc[1]));
        if xmax < 0.0 || ymax < 0.0 || xmin >= nf || ymin >= nf || a[2].max(b[2]).max(cc[2]) < -15.0 {
            continue;
        }
        let den = (b[1] - cc[1]) * (a[0] - cc[0]) + (cc[0] - b[0]) * (a[1] - cc[1]);
        if den.abs() < 1e-12 {
            continue;
        }
        for y in ymin.floor().max(0.0) as usize..=(ymax.ceil().min(nf - 1.0) as usize) {
            let yy = y as f64 + 0.5;
            for x in xmin.floor().max(0.0) as usize..=(xmax.ceil().min(nf - 1.0) as usize) {
                let xx = x as f64 + 0.5;
                let w0 = ((b[1] - cc[1]) * (xx - cc[0]) + (cc[0] - b[0]) * (yy - cc[1])) / den;
                let w1 = ((cc[1] - a[1]) * (xx - cc[0]) + (a[0] - cc[0]) * (yy - cc[1])) / den;
                let w2 = 1.0 - w0 - w1;
                if w0 >= -1e-9 && w1 >= -1e-9 && w2 >= -1e-9 {
                    let z = w0 * a[2] + w1 * b[2] + w2 * cc[2];
                    let s = &mut zb[y * n + x];
                    if z > *s {
                        *s = z;
                    }
                }
            }
        }
    }
    let floor = zb.iter().copied().filter(|z| z.is_finite()).fold(f64::INFINITY, f64::min);
    let z: Vec<f64> = zb.iter().map(|&z| if z.is_finite() { z } else { floor }).collect();
    let r = (o.hole / o.px).round() as usize;
    let closed = square(&square(&z, n, n, r, true), n, n, r, false);
    let mut area = 0.0;
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = ((x as f64 + 0.5) * o.px - half, half - (y as f64 + 0.5) * o.px);
            if dx * dx + dy * dy < o.near * o.near && closed[y * n + x] - z[y * n + x] > o.deep {
                area += o.px * o.px;
            }
        }
    }
    area
}

/// KOTOR's own mouth corners of a head, from the scorecard's file of KOTOR's lips: at each half width, at the line's height there, on
/// the front-most skin of KOTOR's mesh within 1.5 mm.
fn kotor_corners(lips: &serde_json::Value, h: &str, fr: &Frame) -> Option<([P3; 2], Vec<P3>, Vec<[usize; 3]>)> {
    let k = &lips[h];
    let halves = [k["halves"][0].as_f64()?, k["halves"][1].as_f64()?];
    let (v, f) = kotor_mesh(fr, h);
    let mut out = [[0.0; 3]; 2];
    for s in 0..2 {
        let cols = k["columns"][s].as_array()?;
        let last = cols.iter().filter(|c| c["line"][1].as_f64().is_some()).max_by(|a, b| a["x"].as_f64().unwrap().total_cmp(&b["x"].as_f64().unwrap()))?;
        let (x, y) = ([1.0, -1.0][s] * halves[s], last["line"][1].as_f64()?);
        // the front-most vertex within 2.5 mm of the corner, else the nearest vertex within 6 mm
        let mut z = v.iter().filter(|p| (p[0] - x).abs() < 2.5 && (p[1] - y).abs() < 2.5).map(|p| p[2]).fold(f64::NEG_INFINITY, f64::max);
        if !z.is_finite() {
            let near = v.iter().min_by(|a, b| ((a[0] - x).powi(2) + (a[1] - y).powi(2)).total_cmp(&((b[0] - x).powi(2) + (b[1] - y).powi(2))))?;
            if (near[0] - x).powi(2) + (near[1] - y).powi(2) > 36.0 {
                return None;
            }
            z = near[2];
        }
        out[s] = [x, y, z];
    }
    Some((out, v, f))
}

fn main() {
    let mark = env_f64("MARK", 0.5);
    let yaw = env_f64("YAW", 35.0);
    let o = Opts { near: env_f64("NEAR", 2.5), px: env_f64("PX", 0.05), hole: env_f64("HOLE", 0.75), deep: env_f64("DEEP", 0.75) };
    let fr = Frame::load();
    let tris = triangles();
    let op = opening();
    let heads = heads();
    let kl = lips(&data().join("makehuman_test/mouth/mouth13/values/lips_kotor_m13.json"));
    let against_kotor = std::env::var("AGAINST_KOTOR").map(|v| v != "0").unwrap_or(true);
    // KOTOR's own value per head: its corners read the same way on its own mesh
    let kotor: std::collections::HashMap<String, f64> = heads
        .iter()
        .filter_map(|h| {
            let (c, v, f) = kotor_corners(&kl, h, &fr)?;
            let r = c.map(|corner| [-yaw, 0.0, yaw].map(|y| pocket(&v, &f, corner, y, &o)).into_iter().fold(0.0, f64::max));
            Some((h.clone(), r[0].max(r[1])))
        })
        .collect();
    let mut out = serde_json::Map::new();
    let mut flagged = serde_json::Map::new();
    for a in std::env::args().skip(1) {
        let (lab, d) = labelled(&a);
        let mut per = serde_json::Map::new();
        let (mut flags, mut names, mut vals) = (Vec::new(), Vec::new(), Vec::new());
        for h in &heads {
            let p = fr.read_dir(&d, h);
            let r = [0, 42].map(|k| [-yaw, 0.0, yaw].map(|y| pocket(&p, &tris, dot(&op.upper[k], &p), y, &o)).into_iter().fold(0.0, f64::max));
            let v = r[0].max(r[1]);
            vals.push(v);
            let Some(k) = kotor.get(h).copied() else {
                eprintln!("{h}: no KOTOR corner, not flagged");
                per.insert(h.clone(), serde_json::json!(v));
                continue;
            };
            if v > mark + if against_kotor { k } else { 0.0 } {
                flags.push(format!("{h} ({:.2} mm² at the head's right corner, {:.2} mm² at its left; KOTOR {k:.2})", r[0], r[1]));
                names.push(h.clone());
            }
            per.insert(h.clone(), serde_json::json!(v));
        }
        println!("{lab}: pocket at the mouth corners {:.2} mm² on a typical head (KOTOR {:.2}); {} heads flagged{}: {}", median(&vals), median(&kotor.values().copied().collect::<Vec<_>>()), flags.len(), if against_kotor { " beyond KOTOR's own corners" } else { "" }, flags.join(", "));
        flagged.insert(lab.clone(), serde_json::json!(names));
        out.insert(lab, serde_json::Value::Object(per));
    }
    if let Ok(path) = std::env::var("OUT") {
        std::fs::write(path, serde_json::to_string(&serde_json::json!({ "flagged": flagged, "values": out })).unwrap()).unwrap();
    }
}
