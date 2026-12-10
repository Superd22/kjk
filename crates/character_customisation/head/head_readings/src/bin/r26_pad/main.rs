//! Reading 26, the pad under the lower lid: a faint soft pad that stands out under the lower lid. It gives the same numbers as `top_pad.py` of
//! the MakeHuman slider test.
//!
//! It reads the vertical slices of reading 25 (20 to 44 mm from the middle, every 2 mm, both sides), as the profile seen from the side every
//! 0.5 mm of height. In the band from LOW (14) mm to HIGH (7) mm under the eyes' line, each slice gives two readings:
//! - the bump: how far the skin stands in front of the chord between the points WIDTH (4) mm above and below it, at its largest in the band;
//! - the forward: how far the skin stands in front of KOTOR's at the same height, as the median over the band.
//!
//! A head's value is the median over its slices. Usage: `r26_pad <out.json> <label=full build dir> ...` (KOTOR is added as "kotor"; `HEADS=a,b`
//! reads only those). It prints the median over the heads and how many heads have a bump over KOTOR's by more than MARGIN (0.3) mm.

#[path = "../top_a_common/mod.rs"]
mod common;

use common::{
    Frame, Mesh, P3, centre, env_f64, fixed, head_vertices, interp_nan_outside, json_opt, kotor_mesh, median, nanmedian, par_map, py_repr, read_heads,
    round_to, sample, sources,
};
use std::fmt::Write as _;

const ROWS: usize = 49;

struct Settings {
    low: f64,
    high: f64,
    width: f64,
}

fn xs() -> Vec<f64> {
    [1.0, -1.0].iter().flat_map(|s| (20..45).step_by(2).map(move |x| s * f64::from(x))).collect()
}

fn grid() -> Vec<f64> {
    (0..ROWS).map(|j| -24.0 + 0.5 * j as f64).collect()
}

/// The side profile of the skin points on each slice, every 0.5 mm of height, NaN where the skin is missing.
fn profiles(p: &[P3], xs: &[f64], ys: &[f64]) -> Vec<Vec<f64>> {
    xs.iter()
        .map(|&x| {
            let mut z = vec![f64::NEG_INFINITY; ROWS];
            for q in p.iter().filter(|q| (q[0] - x).abs() < 0.4 && q[2] > 0.0) {
                for (j, zj) in z.iter_mut().enumerate() {
                    if (q[1] - ys[j]).abs() < 0.25 && q[2] > *zj {
                        *zj = q[2];
                    }
                }
            }
            for v in &mut z {
                if !v.is_finite() {
                    *v = f64::NAN;
                }
            }
            if z.iter().filter(|v| v.is_finite()).count() > 4 { interp_nan_outside(ys, &z) } else { z }
        })
        .collect()
}

/// A head's bump and forward, as the medians over the slices.
fn readings(z: &[Vec<f64>], k: Option<&[Vec<f64>]>, ys: &[f64], s: &Settings) -> (Option<f64>, Option<f64>) {
    let n = (s.width / 0.5).round() as usize;
    let band: Vec<usize> = (0..ROWS).filter(|&j| ys[j] >= -s.low && ys[j] <= -s.high).collect();
    let (mut bumps, mut fwd) = (Vec::new(), Vec::new());
    for (i, z) in z.iter().enumerate() {
        let b: Vec<f64> = band.iter().map(|&j| if j >= n && j < ROWS - n { z[j] - 0.5 * (z[j - n] + z[j + n]) } else { f64::NAN }).collect();
        if b.iter().any(|v| v.is_finite()) {
            bumps.push(round_to(b.iter().copied().filter(|v| !v.is_nan()).fold(f64::NEG_INFINITY, f64::max), 3));
        }
        if let Some(k) = k {
            let d: Vec<f64> = band.iter().map(|&j| z[j] - k[i][j]).collect();
            if d.iter().any(|v| v.is_finite()) {
                fwd.push(round_to(nanmedian(&d), 3));
            }
        }
    }
    ((!bumps.is_empty()).then(|| median(&bumps)), (!fwd.is_empty()).then(|| median(&fwd)))
}

/// The triangles around the lower lid and the cheek under it.
fn near(v: &[P3], t: &[[u32; 3]]) -> Vec<[u32; 3]> {
    t.iter()
        .copied()
        .filter(|tri| {
            let c = centre(v, tri);
            c[0].abs() > 14.0 && c[0].abs() < 50.0 && c[1] > -30.0 && c[1] < 6.0 && c[2] > -5.0
        })
        .collect()
}

type Pair = (Option<f64>, Option<f64>);

fn pair_text(p: Pair) -> String {
    format!("{}/{}", p.0.map_or("None".into(), py_repr), p.1.map_or("None".into(), py_repr))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out_file = args.first().expect("usage: r26_pad <out.json> <label=full build dir> ...");
    let srcs = sources(&args[1..]);
    let margin = env_f64("MARGIN", 0.3);
    let settings = Settings { low: env_f64("LOW", 14.0), high: env_f64("HIGH", 7.0), width: env_f64("WIDTH", 4.0) };
    let frame = Frame::head();
    let meshes: Vec<(Mesh, Vec<[u32; 3]>)> = srcs
        .iter()
        .map(|(_, d)| {
            let m = Mesh::load(d);
            let skin = m.skin_tris();
            (m, skin)
        })
        .collect();
    let heads = read_heads();
    let (xs, ys) = (xs(), grid());
    let rows: Vec<Vec<Pair>> = par_map(heads.len(), |i| {
        let (kv, kt) = kotor_mesh(&heads[i]);
        let k = profiles(&sample(&kv, &near(&kv, &kt), 0.3), &xs, &ys);
        let mut r = vec![readings(&k, Some(&k), &ys, &settings)];
        for ((_, d), (_, skin)) in srcs.iter().zip(&meshes) {
            let v = head_vertices(d, &heads[i], &frame);
            r.push(readings(&profiles(&sample(&v, &near(&v, skin), 0.3), &xs, &ys), Some(&k), &ys, &settings));
        }
        r
    });
    let labels: Vec<&str> = std::iter::once("kotor").chain(srcs.iter().map(|(l, _)| l.as_str())).collect();
    let mut json = String::from("{");
    for (h, (name, row)) in heads.iter().zip(&rows).enumerate() {
        println!("{name} {}", labels.iter().zip(row).map(|(l, p)| format!("{l}:{}", pair_text(*p))).collect::<Vec<_>>().join(" "));
        if h > 0 {
            json.push_str(", ");
        }
        let _ = write!(json, "\"{name}\": {{");
        for (k, (l, p)) in labels.iter().zip(row).enumerate() {
            let _ = write!(json, "{}\"{l}\": [{}, {}]", if k > 0 { ", " } else { "" }, json_opt(p.0), json_opt(p.1));
        }
        json.push('}');
    }
    json.push('}');
    std::fs::write(out_file, json).unwrap_or_else(|e| panic!("{out_file}: {e}"));
    println!("\n| Build | Bump under the lower lid, mm (median of heads) | Forward of KOTOR, mm | Heads with a bump over KOTOR's by more than {margin} mm |");
    println!("|---|---|---|---|");
    for (k, l) in labels.iter().enumerate() {
        let b: Vec<f64> = rows.iter().filter_map(|r| r[k].0).collect();
        let f: Vec<f64> = rows.iter().filter_map(|r| r[k].1).collect();
        let n = rows.iter().filter(|r| matches!((r[k].0, r[0].0), (Some(a), Some(b)) if a > b + margin)).count();
        println!("| {l} | {} | {} | {} |", fixed(median(&b), 2), fixed(median(&f), 2), if k == 0 { String::new() } else { n.to_string() });
    }
}
