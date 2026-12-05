//! Reading 28, how sharp the brow bar is. KOTOR's brow is a hard bar: in profile, the skin comes forward over the upper lid and turns back
//! over a few millimetres at the bar. A smoothed brow spreads that turn out. It gives the same numbers as `top_browbar.py` of the MakeHuman
//! slider test, apart from its `TARGET=1` option, which needs the old chain's targets and is not used by the scorecard.
//!
//! The skin is cut by planes front to back (constant x) at SLICES mm from the middle on both sides. Each cut is read as the profile seen from
//! the side: in each 0.5 mm step of height, the frontmost point of the skin within 0.35 mm of the plane. At each height of the brow band (BAND,
//! 9 to 32 mm over the eyes' line, below the hairline less 3 mm), the turn is the angle between the chord from y - s to y and the chord from
//! y to y + s. It is positive where the profile turns back. A cut's reading is its largest turn in the band, once with s = SHARP (3) mm and
//! once with s = BROAD (10) mm. A head's reading is the median over its cuts.
//!
//! Usage: `r28_browbar <out.json> <label=full build dir> ...` (KOTOR is added as "kotor"; `HEADS=a,b` reads only those).

#[path = "../top_a_common/mod.rs"]
mod common;

use common::{
    Frame, Mesh, P3, centre, data_dir, env_f64, fixed, fmt_g, head_vertices, interp_nan_outside, interp_one, json_num, kotor_mesh, median, nanmedian,
    par_map, read_heads, round_to, sample, sources, t9_dir,
};
use head_readings::io;
use std::fmt::Write as _;

const DY: f64 = 0.5;
const ROWS: usize = 120;

struct Settings {
    slices: Vec<f64>,
    band: (f64, f64),
    sharp: f64,
    broad: f64,
    soft: f64,
}

fn env_list(name: &str, default: &str) -> Vec<f64> {
    std::env::var(name).unwrap_or_else(|_| default.to_string()).split(',').map(|x| x.trim().parse().unwrap_or_else(|_| panic!("{name} is not a list of numbers"))).collect()
}

fn grid() -> Vec<f64> {
    (0..ROWS).map(|j| -12.0 + DY * j as f64).collect()
}

/// The hairline of each head, as `hairline_y` of top_lib.py reads it.
struct Hairlines {
    median: Vec<(Vec<f64>, Vec<f64>)>,
}

impl Hairlines {
    fn load() -> Hairlines {
        let dir = t9_dir().join("hairline");
        let mut names: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned())).filter(|n| n.ends_with(".json")).collect();
        names.sort();
        let median = names.iter().map(|n| Self::read(&dir.join(n))).filter(|(x, _)| !x.is_empty()).collect();
        Hairlines { median }
    }

    fn read(path: &std::path::Path) -> (Vec<f64>, Vec<f64>) {
        let j = io::json(path);
        let col = |k: &str| j[k].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<f64>>();
        (col("x"), col("y"))
    }

    /// The height in mm over the eyes' line of head `h`'s hairline at `x` mm across.
    fn y(&self, h: &str, x: f64) -> f64 {
        let f = t9_dir().join("hairline").join(format!("{h}.json"));
        if !f.exists() {
            let ys: Vec<f64> = self.median.iter().map(|(px, py)| interp_one(x, px, py, py[0], py[py.len() - 1])).collect();
            return median(&ys);
        }
        let (px, py) = Self::read(&f);
        if px.is_empty() {
            // a bald head where no hair was found: nothing is cut
            return f64::INFINITY;
        }
        interp_one(x, &px, &py, py[0], py[py.len() - 1])
    }
}

/// The side profile z(y) of the skin points near the plane x = c: the frontmost z in each DY step of height, NaN where none.
fn profile(p: &[P3], c: f64, ys: &[f64]) -> Vec<f64> {
    let mut z = vec![f64::NAN; ROWS];
    for q in p.iter().filter(|q| (q[0] - c).abs() < 0.35 && q[2] > -10.0) {
        let k = ((q[1] - ys[0]) / DY).floor();
        if k >= 0.0 && (k as usize) < ROWS {
            let slot = &mut z[k as usize];
            *slot = if slot.is_nan() || q[2] > *slot { q[2] } else { *slot };
        }
    }
    if z.iter().filter(|v| v.is_finite()).count() > 4 { interp_nan_outside(ys, &z) } else { z }
}

/// The largest convex turn (degrees) of the profile over chords of `s` mm, at the heights of the band below `top`.
fn turns(z: &[f64], ys: &[f64], s: f64, top: f64, band: (f64, f64)) -> f64 {
    let n = (s / DY).round() as usize;
    let mut best = f64::NAN;
    for i in n..ROWS - n {
        let y = ys[i];
        if y < band.0 || y > band.1.min(top) {
            continue;
        }
        let (a, b, c) = (z[i - n], z[i], z[i + n]);
        if !(a.is_finite() && b.is_finite() && c.is_finite()) {
            continue;
        }
        let t = ((b - a).atan2(s) - (c - b).atan2(s)).to_degrees();
        if !best.is_finite() || t > best {
            best = t;
        }
    }
    best
}

/// The triangles that can meet a cut: their centre between the first and last cut, at the height of the brow band, in front.
fn near(v: &[P3], t: &[[u32; 3]], s: &Settings) -> Vec<[u32; 3]> {
    let lo = s.slices.iter().copied().fold(f64::INFINITY, f64::min) - 8.0;
    let hi = s.slices.iter().copied().fold(f64::NEG_INFINITY, f64::max) + 8.0;
    t.iter()
        .copied()
        .filter(|tri| {
            let c = centre(v, tri);
            c[0].abs() > lo && c[0].abs() < hi && c[1] > -14.0 && c[1] < 50.0 && c[2] > -12.0
        })
        .collect()
}

/// The sharp and broad turns of each cut: the right side first, then the left, each from the first slice out.
fn read(p: &[P3], h: &str, hair: &Hairlines, ys: &[f64], s: &Settings) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    for side in [1.0, -1.0] {
        for &c in &s.slices {
            let z = profile(p, side * c, ys);
            let top = hair.y(h, side * c) - 3.0;
            out.push((turns(&z, ys, s.sharp, top - s.sharp, s.band), turns(&z, ys, s.broad, top - s.broad, s.band)));
        }
    }
    out
}

struct Row {
    sharp: f64,
    broad: f64,
    cuts: Vec<(f64, f64)>,
}

fn summarise(cuts: Vec<(f64, f64)>) -> Row {
    let sharp = nanmedian(&cuts.iter().map(|c| c.0).collect::<Vec<_>>());
    let broad = nanmedian(&cuts.iter().map(|c| c.1).collect::<Vec<_>>());
    Row { sharp, broad, cuts }
}

fn cut_num(x: f64) -> String {
    if x.is_finite() { json_num(round_to(x, 2)) } else { "null".into() }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out_file = args.first().expect("usage: r28_browbar <out.json> <label=full build dir> ...");
    let srcs = sources(&args[1..]);
    let band = env_list("BAND", "9,32");
    let s = Settings { slices: env_list("SLICES", "18,24,30,36,42"), band: (band[0], band[1]), sharp: env_f64("SHARP", 3.0), broad: env_f64("BROAD", 10.0), soft: env_f64("SOFT", 10.0) };
    let frame = Frame::head();
    let meshes: Vec<(Mesh, Vec<[u32; 3]>)> = srcs
        .iter()
        .map(|(_, d)| {
            let m = Mesh::load(d);
            let skin = m.skin_tris();
            (m, skin)
        })
        .collect();
    let hair = Hairlines::load();
    let ys = grid();
    let heads = read_heads();
    let rows: Vec<Vec<Row>> = par_map(heads.len(), |i| {
        let (kv, kt) = kotor_mesh(&heads[i]);
        let mut r = vec![summarise(read(&sample(&kv, &near(&kv, &kt, &s), 0.3), &heads[i], &hair, &ys, &s))];
        for ((_, d), (_, skin)) in srcs.iter().zip(&meshes) {
            let v = head_vertices(d, &heads[i], &frame);
            r.push(summarise(read(&sample(&v, &near(&v, skin, &s), 0.3), &heads[i], &hair, &ys, &s)));
        }
        r
    });
    let labels: Vec<&str> = std::iter::once("kotor").chain(srcs.iter().map(|(l, _)| l.as_str())).collect();
    let mut json = format!(
        "{{\"slices\": [{}], \"sharp_mm\": {}, \"broad_mm\": {}, \"rows\": {{",
        s.slices.iter().map(|&x| json_num(x)).collect::<Vec<_>>().join(", "),
        json_num(s.sharp),
        json_num(s.broad)
    );
    for (h, (name, row)) in heads.iter().zip(&rows).enumerate() {
        println!("{name} {}", labels.iter().zip(row).map(|(l, r)| format!("{l}:{}/{}", fixed(r.sharp, 1), fixed(r.broad, 1))).collect::<Vec<_>>().join(" "));
        let _ = write!(json, "{}\"{name}\": {{", if h > 0 { ", " } else { "" });
        for (k, (l, r)) in labels.iter().zip(row).enumerate() {
            let cuts = r.cuts.iter().map(|c| format!("[{}, {}]", cut_num(c.0), cut_num(c.1))).collect::<Vec<_>>().join(", ");
            let _ = write!(json, "{}\"{l}\": {{\"sharp\": {}, \"broad\": {}, \"cuts\": [{cuts}]}}", if k > 0 { ", " } else { "" }, json_num(r.sharp), json_num(r.broad));
        }
        json.push('}');
    }
    json.push_str("}}");
    std::fs::write(out_file, json).unwrap_or_else(|e| panic!("{out_file}: {e}"));
    println!("\nThe brow bar's turn (degrees), median over the heads; heads softer than KOTOR by {} degrees or more", common::py_repr(s.soft));
    println!("| Build | Sharp turn (within {} mm) | Broad turn (within {} mm) | Softer than KOTOR, sharp | Sharper than KOTOR by as much |", fmt_g(2.0 * s.sharp), fmt_g(2.0 * s.broad));
    println!("|---|---|---|---|---|");
    for (k, l) in labels.iter().enumerate() {
        let sh: Vec<f64> = rows.iter().map(|r| r[k].sharp).collect();
        let br: Vec<f64> = rows.iter().map(|r| r[k].broad).collect();
        let softer = rows.iter().filter(|r| r[k].sharp < r[0].sharp - s.soft).count();
        let sharper = rows.iter().filter(|r| r[k].sharp > r[0].sharp + s.soft).count();
        println!("| {l} | {} | {} | {softer} | {sharper} |", fixed(nanmedian(&sh), 1), fixed(nanmedian(&br), 1));
    }
    let _ = data_dir();
}
