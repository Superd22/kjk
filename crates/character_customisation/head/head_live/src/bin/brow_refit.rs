//! Finds the brow controls (`head_paint::brows::Panel`) that give each head the brow it has, for the fits in `data/brow_fits.json`.
//!
//! `brow_refit <heads folder> <brows.json> <out.json> <head>...`
//!
//! `<brows.json>` holds each head's brow as `brow_dump` wrote it from the painted brow's sliders: the sliders, the look of the hairs,
//! the colour and both brows' middle lines with their half thickness. The controls of the hairs and of the colour are read straight
//! from the sliders (`Panel::from_brows`). The ten shape controls are then fitted to the lines. Both lines, old and new, are cut into
//! the same 33 shares of their length, and the fit lowers the sum over both brows of the squared distance between matching points and
//! twice the squared difference of their half thickness, all in millimetres. It walks each control up and down in steps that halve
//! from 8 to 0.25 while a step helps. It writes, per head, every control and the colour, with the mean distance between the lines and
//! the mean difference of thickness before and after the fit.

use head_paint::brows::{BrowHead, BrowLine, Brows, Panel};
use serde_json::{Value, json};
use std::path::PathBuf;

/// The places of the shape controls in `Panel::values`: thickness, height, arch, arch shape, arch position, slant, length, gap, tail
/// and thickest point.
const SHAPE: [usize; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 12];

/// One brow's middle line from `brow_dump`: its points and half thickness.
fn read_line(v: &Value) -> Vec<([f64; 3], f64)> {
    let points = v["points"].as_array().expect("points");
    let across = v["across"].as_array().expect("across");
    points
        .iter()
        .zip(across)
        .map(|(p, a)| {
            let xyz = p[0].as_array().expect("a point");
            ([0, 1, 2].map(|k| xyz[k].as_f64().expect("a number")), a[1].as_f64().expect("a half thickness"))
        })
        .collect()
}

/// The squared distance between two lines of the same number of points, and their squared difference of half thickness.
fn differ(old: &[([f64; 3], f64)], new: &BrowLine) -> (f64, f64) {
    let mut d = 0.0;
    let mut h = 0.0;
    for (k, (p, w)) in old.iter().enumerate() {
        let q = new.points[k].0;
        d += (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f64>();
        h += (w - new.across[k].1).powi(2);
    }
    (d / old.len() as f64, h / old.len() as f64)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = PathBuf::from(&args[0]);
    let old: Value = serde_json::from_str(&std::fs::read_to_string(&args[1]).expect("brows.json")).expect("json");
    let out = PathBuf::from(&args[2]);
    let mut report = serde_json::Map::new();
    for name in &args[3..] {
        let folder = root.join(name);
        let kit = head_live::Kit::read(&folder).unwrap_or_else(|e| panic!("{e}"));
        let world = kit.world(&kit.meta.values());
        let triangles: Vec<[u32; 3]> = kit.paint_triangles.as_chunks::<3>().0.to_vec();
        let map: Vec<usize> = kit.paint_to_head.iter().map(|&v| v as usize).collect();
        let head = BrowHead::new(&world, &triangles, &map).expect("a brow head");
        let own = &old[name];
        let values: Vec<f64> = own["values"].as_array().expect("values").iter().map(|v| v.as_f64().expect("a number")).collect();
        let look: Vec<f64> = own["look"].as_array().expect("look").iter().map(|v| v.as_f64().expect("a number")).collect();
        let mut b = Brows::DEFAULT;
        for (k, v) in values.iter().enumerate() {
            *b.field(k) = *v;
        }
        let lines = [read_line(&own["lines"][0]), read_line(&own["lines"][1])];
        let gap = {
            let (a, c) = (lines[0][0].0, lines[1][0].0);
            (0..3).map(|i| (a[i] - c[i]).powi(2)).sum::<f64>().sqrt()
        };
        let start = Panel::from_brows(&b, [look[0], look[1], look[2]], gap);
        let cost = |v: &[f64]| {
            let (brows, _) = Panel::from_values(v).brows(b.lightness, b.hue, b.chroma);
            let mut total = (0.0, 0.0);
            for (side, line) in lines.iter().enumerate() {
                let (d, h) = differ(line, &head.line(&brows, side));
                total = (total.0 + d / 2.0, total.1 + h / 2.0);
            }
            total
        };
        let score = |c: (f64, f64)| c.0 + 2.0 * c.1;
        let mut v = start.values().to_vec();
        let before = cost(&v);
        let mut best = score(before);
        let mut step = 8.0;
        while step >= 0.25 {
            let mut moved = true;
            while moved {
                moved = false;
                for &k in &SHAPE {
                    for sign in [-1.0, 1.0] {
                        let mut w = v.clone();
                        w[k] = (w[k] + sign * step).clamp(0.0, 100.0);
                        let s = score(cost(&w));
                        if s < best - 1e-9 {
                            best = s;
                            v = w;
                            moved = true;
                        }
                    }
                }
            }
            step /= 2.0;
        }
        let after = cost(&v);
        let mut fit = serde_json::Map::new();
        for (k, s) in head_paint::hair_groups::GROUP_SLIDERS.iter().filter(|s| s.brow_only).take(v.len()).enumerate() {
            fit.insert(s.id.to_string(), json!((v[k] * 10.0).round() / 10.0));
        }
        fit.insert("lightness".into(), json!(b.lightness));
        fit.insert("hue".into(), json!(b.hue));
        fit.insert("chroma".into(), json!(b.chroma));
        println!("{name}: line {:.2} mm to {:.2} mm, thickness {:.2} mm to {:.2} mm", before.0.sqrt(), after.0.sqrt(), (2.0 * before.1.sqrt()), (2.0 * after.1.sqrt()));
        report.insert(name.clone(), json!({ "fit": fit, "line_mm": [before.0.sqrt(), after.0.sqrt()], "thickness_mm": [2.0 * before.1.sqrt(), 2.0 * after.1.sqrt()] }));
    }
    std::fs::write(out, serde_json::to_string_pretty(&report).expect("json")).expect("the report");
}
