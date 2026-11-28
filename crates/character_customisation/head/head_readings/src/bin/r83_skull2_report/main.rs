//! Reading 83, second step: the tables and the failing parts of every build's silhouettes against its KOTOR head.
//!
//! The Rust port of makehuman_test/skull2_report.py (mh-skull-2). It prints the same text and writes the same JSON (env CSV) as the Python
//! script. The gap of a part is the mean |our radius - KOTOR's| over its angles, leaving out angles whose KOTOR point lies on a bald reference's
//! filled skull. The mark of a part for one head is the gap from that KOTOR head to its nearest other KOTOR head on the same view: a build
//! fails a part when it looks more like another head than its own there. The shape reading of a part is how far the curvature lies outside
//! the range of the 36 KOTOR heads whose skull shows (1/m, mean over the part's angles). KOTOR's own heads are read against the other 35, and
//! the mark is the largest of those 36 readings.
//!
//! Usage: r83_skull2_report <q_kotor.json> name=<q_build.json> ...   (env PROOF=1 prints the proofs, HEADS=a,b prints those heads, CSV=<out> saves
//! the per-head rows)

#[path = "../skull_outline_common/data.rs"]
mod data;
#[path = "../skull_outline_common/geom.rs"]
mod geom;
#[path = "../skull_outline_common/json.rs"]
mod json;
#[path = "../skull_outline_common/m83.rs"]
mod m83;
#[path = "../skull_outline_common/npy.rs"]
mod npy;

use json::J;
use m83::{PROPS, VIEWS};
use std::collections::HashMap;
use std::path::PathBuf;

struct ViewData {
    r: Vec<f64>,
    filled: Vec<bool>,
    curv: Vec<f64>,
}

struct Head {
    props: Vec<f64>,
    views: Vec<ViewData>,
}

fn load(path: &str) -> HashMap<String, Head> {
    let d = json::load(&PathBuf::from(path));
    d.as_object()
        .unwrap()
        .iter()
        .map(|(h, x)| {
            let props = PROPS.iter().map(|p| json::f(&x["props"][p])).collect();
            let views = VIEWS
                .iter()
                .map(|v| ViewData { r: json::floats(&x[v.name]["r"]), filled: json::bools(&x[v.name]["filled"]), curv: json::floats(&x[v.name]["curv"]) })
                .collect();
            (h.clone(), Head { props, views })
        })
        .collect()
}

/// A number formatted as Python's `f"{x:{width}.{prec}f}"`, or with a sign `{x:+{width}.{prec}f}`.
fn pf(x: f64, width: usize, prec: usize, sign: bool) -> String {
    let s = if x.is_nan() {
        if sign { "+nan".to_string() } else { "nan".to_string() }
    } else if sign {
        format!("{x:+.prec$}")
    } else {
        format!("{x:.prec$}")
    };
    format!("{s:>width$}")
}

/// The parts of every view in order, as (view index, part index).
fn parts() -> Vec<(usize, usize)> {
    VIEWS.iter().enumerate().flat_map(|(vi, v)| (0..v.parts.len()).map(move |pi| (vi, pi))).collect()
}

fn key(vi: usize, pi: usize) -> String {
    format!("{}/{}", VIEWS[vi].name, VIEWS[vi].parts[pi].0)
}

fn part_mask(vi: usize, pi: usize) -> Vec<bool> {
    let v = &VIEWS[vi];
    let (_, lo, hi) = v.parts[pi];
    (0..v.count)
        .map(|i| {
            let a = if v.signed { v.angle(i) } else { v.angle(i).abs() };
            a >= lo && a < hi
        })
        .collect()
}

/// The gap of a part: the mean difference of the radii of b and k over the angles that are not filled on k.
fn gap(b: &Head, k: &Head, vi: usize, pi: usize, mask: &[bool], signed: bool) -> f64 {
    let sel: Vec<f64> = (0..mask.len())
        .filter(|&i| mask[i] && !k.views[vi].filled[i])
        .map(|i| b.views[vi].r[i] - k.views[vi].r[i])
        .filter(|d| d.is_finite())
        .map(|d| if signed { d } else { d.abs() })
        .collect();
    let _ = pi;
    if sel.is_empty() {
        f64::NAN
    } else {
        npy::mean(&sel)
    }
}

fn np_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

fn median(a: &[f64]) -> f64 {
    npy::nanmedian(a)
}

/// A head's rows of one build: per part its readings, then each proportion's difference from KOTOR's and whether it fails.
type HeadRows = (Vec<Rows>, Vec<f64>, Vec<bool>);

struct Rows {
    gap: f64,
    signed: f64,
    fail: bool,
    shape: f64,
    shape_fail: bool,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: r83_skull2_report <q_kotor.json> name=<q_build.json> ...");
        std::process::exit(2);
    }
    let k = load(&args[0]);
    let builds: Vec<(String, HashMap<String, Head>)> = args[1..]
        .iter()
        .map(|a| {
            let (n, p) = a.split_once('=').unwrap();
            (n.to_string(), load(p))
        })
        .collect();
    let mut hs: Vec<String> = k.keys().cloned().collect();
    hs.sort();
    let haired = data::haired();
    let real: Vec<String> = hs.iter().filter(|h| !haired.contains(h)).cloned().collect();
    let all_parts = parts();
    let masks: Vec<Vec<bool>> = all_parts.iter().map(|&(vi, pi)| part_mask(vi, pi)).collect();

    // the nearest other KOTOR head by the whole silhouette (all the views)
    let whole = |b: &Head, kk: &Head| -> f64 { npy::nanmean(&all_parts.iter().enumerate().map(|(n, &(vi, pi))| gap(b, kk, vi, pi, &masks[n], false)).collect::<Vec<_>>()) };
    let near: HashMap<String, String> = hs
        .iter()
        .map(|h| {
            let mut best: Option<(&String, f64)> = None;
            for o in hs.iter().filter(|o| *o != h) {
                let w = whole(&k[o], &k[h]);
                if best.is_none_or(|b| w < b.1) {
                    best = Some((o, w));
                }
            }
            (h.clone(), best.unwrap().0.clone())
        })
        .collect();
    let mark: HashMap<&String, Vec<f64>> = hs
        .iter()
        .map(|h| (h, all_parts.iter().enumerate().map(|(n, &(vi, pi))| gap(&k[&near[h]], &k[h], vi, pi, &masks[n], false)).collect()))
        .collect();

    // curvature ranges of the real skulls, with each real head left out of its own
    let range = |vi: usize, leave: Option<&String>| -> (Vec<f64>, Vec<f64>) {
        let n = VIEWS[vi].count;
        let rows: Vec<&Vec<f64>> = real.iter().filter(|h| Some(*h) != leave).map(|h| &k[h].views[vi].curv).collect();
        let col = |i: usize| -> Vec<f64> { rows.iter().map(|r| r[i]).filter(|x| !x.is_nan()).collect() };
        let lo = (0..n).map(|i| col(i).into_iter().fold(f64::NAN, |a, b| if a.is_nan() || b < a { b } else { a })).collect();
        let hi = (0..n).map(|i| col(i).into_iter().fold(f64::NAN, |a, b| if a.is_nan() || b > a { b } else { a })).collect();
        (lo, hi)
    };
    let out_of_range = |c: &[f64], vi: usize, n: usize, lohi: &(Vec<f64>, Vec<f64>)| -> f64 {
        let o: Vec<f64> = (0..c.len()).map(|i| np_max(lohi.0[i] - c[i], 0.0) + np_max(c[i] - lohi.1[i], 0.0)).collect();
        let sel: Vec<f64> = (0..o.len()).filter(|&i| masks[n][i] && o[i].is_finite()).map(|i| o[i]).collect();
        let _ = vi;
        if sel.is_empty() {
            f64::NAN
        } else {
            npy::mean(&sel) * 1000.0
        }
    };
    let all_range: Vec<(Vec<f64>, Vec<f64>)> = (0..VIEWS.len()).map(|vi| range(vi, None)).collect();
    let pmark: HashMap<&String, Vec<f64>> = hs.iter().map(|h| (h, (0..PROPS.len()).map(|x| (k[&near[h]].props[x] - k[h].props[x]).abs()).collect())).collect();
    let shape_mark: Vec<f64> = all_parts
        .iter()
        .enumerate()
        .map(|(n, &(vi, _))| {
            let mut best: Option<f64> = None;
            for h in &real {
                let x = out_of_range(&k[h].views[vi].curv, vi, n, &range(vi, Some(h)));
                // Python's max() keeps the first value and never replaces a NaN
                if best.is_none_or(|b| x > b) {
                    best = Some(x);
                }
            }
            best.unwrap()
        })
        .collect();

    let head_rows = |b: &HashMap<String, Head>| -> HashMap<String, HeadRows> {
        hs.iter()
            .map(|h| {
                let rows: Vec<Rows> = all_parts
                    .iter()
                    .enumerate()
                    .map(|(n, &(vi, pi))| {
                        let g = gap(&b[h], &k[h], vi, pi, &masks[n], false);
                        let shape = out_of_range(&b[h].views[vi].curv, vi, n, &all_range[vi]);
                        Rows { gap: g, signed: gap(&b[h], &k[h], vi, pi, &masks[n], true), fail: g > mark[h][n], shape, shape_fail: shape > shape_mark[n] }
                    })
                    .collect();
                let props: Vec<f64> = (0..PROPS.len()).map(|x| b[h].props[x] - k[h].props[x]).collect();
                let pfail: Vec<bool> = (0..PROPS.len()).map(|x| props[x].abs() > pmark[h][x]).collect();
                (h.clone(), (rows, props, pfail))
            })
            .collect()
    };

    if std::env::var("PROOF").as_deref() == Ok("1") {
        println!("Nearest other KOTOR head, median gap per part (mm), and the shape mark (1/m, the largest leave-one-out reading of the 36):");
        for (n, &(vi, pi)) in all_parts.iter().enumerate() {
            let kk = key(vi, pi);
            let g: Vec<f64> = hs.iter().map(|h| mark[h][n]).collect();
            println!("  {kk:28} nearest-pair gap median {}  shape mark {}", pf(median(&g), 5, 2, false), pf(shape_mark[n], 5, 2, false));
        }
        for (nm, b) in &builds {
            let mut own = 0;
            for h in &hs {
                let mut best: Option<(&String, f64)> = None;
                for o in &hs {
                    let w = whole(&b[h], &k[o]);
                    if best.is_none_or(|x| w < x.1) {
                        best = Some((o, w));
                    }
                }
                if best.unwrap().0 == h {
                    own += 1;
                }
            }
            println!("  {nm}: finds its own KOTOR silhouette nearest on {own} of {}", hs.len());
        }
    }

    let rows: Vec<(String, HashMap<String, HeadRows>)> = builds.iter().map(|(nm, b)| (nm.clone(), head_rows(b))).collect();
    println!("\nMedian over the 57 heads: gap mm (signed mm) [heads failing the outline mark] {{heads failing the shape mark}}");
    println!("{:28}{}", "part", builds.iter().map(|(nm, _)| format!("{nm:>34}")).collect::<String>());
    for (n, &(vi, pi)) in all_parts.iter().enumerate() {
        let mut line = format!("{:28}", key(vi, pi));
        for (_, rr) in &rows {
            let g: Vec<f64> = hs.iter().map(|h| rr[h].0[n].gap).collect();
            let s: Vec<f64> = hs.iter().map(|h| rr[h].0[n].signed).collect();
            let nf = hs.iter().filter(|h| rr[*h].0[n].fail).count();
            let ns = hs.iter().filter(|h| rr[*h].0[n].shape_fail).count();
            line += &format!("   {} ({}) [{nf:2}] {{{ns:2}}}", pf(median(&g), 5, 2, false), pf(median(&s), 5, 2, true));
        }
        println!("{line}");
    }
    println!("\nProportions, median of ours minus KOTOR's (mm or share) on the 36 heads whose skull shows, [heads of 57 failing: further from");
    println!("their own KOTOR head than its nearest other KOTOR head is]:");
    for (x, xn) in PROPS.iter().enumerate() {
        let mut line = format!("  {xn:18}");
        for ((nm, _), (_, rr)) in builds.iter().zip(&rows) {
            let v: Vec<f64> = real.iter().map(|h| rr[h].1[x]).collect();
            let nf = hs.iter().filter(|h| rr[*h].2[x]).count();
            line += &format!("   {nm} {} [{nf:2}]", pf(median(&v), 7, 3, true));
        }
        println!("{line}");
    }
    for h in std::env::var("HEADS").unwrap_or_else(|_| String::new()).split(',') {
        if h.is_empty() {
            continue;
        }
        println!("\n{h} (nearest other KOTOR head {}):", near[h]);
        for (n, &(vi, pi)) in all_parts.iter().enumerate() {
            let mut line = format!("  {:28} mark {}", key(vi, pi), pf(mark[&h.to_string()][n], 5, 2, false));
            for (nm, rr) in &rows {
                let r = &rr[h].0[n];
                line += &format!(
                    "   {nm} {} ({}){} shape {}{}",
                    pf(r.gap, 5, 2, false),
                    pf(r.signed, 5, 2, true),
                    if r.fail { "*" } else { " " },
                    pf(r.shape, 5, 2, false),
                    if r.shape_fail { "*" } else { " " }
                );
            }
            println!("{line}");
        }
        let mut line = String::from("  props ");
        let cells: Vec<String> = PROPS
            .iter()
            .enumerate()
            .map(|(x, xn)| format!("{xn} {}", rows.iter().map(|(_, rr)| pf(rr[h].1[x], 0, 1, true)).collect::<Vec<_>>().join("/")))
            .collect();
        line += &cells.join("  ");
        println!("{line}");
    }
    if let Ok(path) = std::env::var("CSV") {
        let rows_j: Vec<(String, J)> = rows
            .iter()
            .map(|(nm, rr)| {
                let heads_j: Vec<(String, J)> = hs
                    .iter()
                    .map(|h| {
                        let (rs, props, pfail) = &rr[h];
                        let mut items: Vec<(String, J)> = all_parts
                            .iter()
                            .enumerate()
                            .map(|(n, &(vi, pi))| {
                                let r = &rs[n];
                                (
                                    key(vi, pi),
                                    J::obj(vec![
                                        ("gap", J::Num(r.gap)),
                                        ("signed", J::Num(r.signed)),
                                        ("fail", J::Bool(r.fail)),
                                        ("shape", J::Num(r.shape)),
                                        ("shape_fail", J::Bool(r.shape_fail)),
                                    ]),
                                )
                            })
                            .collect();
                        items.push(("props".into(), J::obj(PROPS.iter().zip(props).map(|(x, v)| (*x, J::Num(*v))).collect())));
                        items.push(("props_fail".into(), J::obj(PROPS.iter().zip(pfail).map(|(x, v)| (*x, J::Bool(*v))).collect())));
                        (h.clone(), J::Obj(items))
                    })
                    .collect();
                (nm.clone(), J::Obj(heads_j))
            })
            .collect();
        let mark_j: Vec<(String, J)> = hs.iter().map(|h| (h.clone(), J::Obj(all_parts.iter().enumerate().map(|(n, &(vi, pi))| (key(vi, pi), J::Num(mark[h][n]))).collect()))).collect();
        let shape_j: Vec<(String, J)> = all_parts.iter().enumerate().map(|(n, &(vi, pi))| (key(vi, pi), J::Num(shape_mark[n]))).collect();
        J::obj(vec![("rows", J::Obj(rows_j)), ("mark", J::Obj(mark_j)), ("shape_mark", J::Obj(shape_j))]).save(&PathBuf::from(path));
    }
}
