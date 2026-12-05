//! Reading 55, the lower lip in profile (`makehuman_test/mouth_lowlip.py`).
//!
//! Usage: `r55_lowlip_profile <KOTOR lips dump> <label=build dir> ...`, env `OUT` (json), `HEADS` (comma separated) and `LIMIT` (3.0).

#[path = "../lowlip_common/mod.rs"]
mod common;

use common::stats::{fixed, median, signed};
use common::{Frame, J, Opening, V3, par_map};
use head_readings::io;
use std::collections::HashMap;
use std::path::PathBuf;

const KEYS: [&str; 6] = ["set back", "height", "round", "slope", "depth", "curve"];
const XS: [(f64, &str); 3] = [(0.0, "0.0"), (10.0, "10.0"), (-10.0, "-10.0")];

type Values = [f64; 6];

/// The middle's measures, and the mean of the two sides 10 mm out when one of them reads.
struct Summary {
    mid: Option<Values>,
    out: Option<Values>,
}

/// KOTOR's lips of each head from the dump file: per side (side 0 is +x), the x and the line between the lips' height of every column.
struct Lips(HashMap<String, [Vec<(f64, f64)>; 2]>);

impl Lips {
    fn load(path: &std::path::Path) -> Lips {
        let all = io::json(path);
        let mut heads = HashMap::new();
        for (name, l) in all.as_object().expect("lips") {
            let Some(cols) = l.get("columns").and_then(|c| c.as_array()) else {
                continue;
            };
            let side = |s: usize| -> Vec<(f64, f64)> {
                cols[s]
                    .as_array()
                    .expect("side")
                    .iter()
                    .map(|c| {
                        (
                            c["x"].as_f64().expect("x"),
                            c["line"][1].as_f64().expect("line"),
                        )
                    })
                    .collect()
            };
            heads.insert(name.clone(), [side(0), side(1)]);
        }
        Lips(heads)
    }

    fn has(&self, head: &str) -> bool {
        self.0.contains_key(head)
    }

    /// The height of KOTOR's line between the lips at x: the column nearest to it on x's side.
    fn line(&self, head: &str, x: f64) -> f64 {
        let cols = &self.0[head][if x >= 0.0 { 0 } else { 1 }];
        let mut best = 0;
        for (i, c) in cols.iter().enumerate() {
            if (c.0 - x).abs() < (cols[best].0 - x).abs() {
                best = i;
            }
        }
        cols[best].1
    }
}

fn values(m: common::Measure) -> Values {
    [m.set_back, m.height, m.round, m.slope, m.depth, m.curve]
}

/// The measures at the middle and 10 mm out to each side, on a mesh. `line` gives the height of the line between the lips at an x.
fn read_head(v: &[V3], f: &[[u32; 3]], line: impl Fn(f64) -> f64) -> Summary {
    let at: Vec<Option<Values>> = XS
        .iter()
        .map(|&(x, _)| {
            common::measure(&common::profile(v, f, x), line(x))
                .expect("ValueError: a profile with no skin in a landmark's window")
                .map(values)
        })
        .collect();
    let sides: Vec<Values> = at[1..].iter().flatten().copied().collect();
    let out = (!sides.is_empty()).then(|| {
        let mut m = [0.0; 6];
        for (k, slot) in m.iter_mut().enumerate() {
            let col: Vec<f64> = sides.iter().map(|s| s[k]).collect();
            *slot = common::stats::mean(&col);
        }
        m
    });
    Summary { mid: at[0], out }
}

/// How unlike KOTOR's (b) a lower lip in profile (a) is: a fold 2 mm too shallow, a drop 10 degrees too steep, a lip 3 mm too tall and
/// a lip set 3 mm too far forward or back against the upper lip each count 1.
fn score(a: &Values, b: &Values) -> f64 {
    (b[4] - a[4]).max(0.0) / 2.0
        + (b[3] - a[3]).max(0.0) / 10.0
        + (a[1] - b[1]).max(0.0) / 3.0
        + (a[0] - b[0]).abs() / 3.0
}

fn flags(o: &Summary, k: Option<&Summary>, limit: f64) -> Vec<String> {
    let mut bad = Vec::new();
    let Some(k) = k else { return bad };
    for (name, a, b) in [("mid", &o.mid, &k.mid), ("out", &o.out, &k.out)] {
        let (Some(a), Some(b)) = (a, b) else { continue };
        let s = score(a, b);
        if s > limit {
            bad.push(format!(
                "{name} {}: fold {} mm, drop {} deg, lip {} mm tall, set back {} mm",
                fixed(s, 1),
                signed(a[4] - b[4], 1),
                signed(a[3] - b[3], 0),
                signed(a[1] - b[1], 1),
                signed(a[0] - b[0], 1),
            ));
        }
    }
    bad
}

/// The median over the heads of one key, at the middle or 10 mm out. With `rel`, ours minus KOTOR's, over the heads both read.
fn med(r: &[Option<Summary>], kot: &[Option<Summary>], mid: bool, key: usize, rel: bool) -> f64 {
    let pick = |s: &Summary| if mid { s.mid } else { s.out };
    let v: Vec<f64> = r
        .iter()
        .zip(kot)
        .filter_map(|(r, k)| {
            let a = pick(r.as_ref()?)?;
            if rel {
                Some(a[key] - pick(k.as_ref()?)?[key])
            } else {
                Some(a[key])
            }
        })
        .collect();
    median(&v)
}

fn values_json(v: &Option<Values>) -> J {
    match v {
        None => J::Null,
        Some(v) => J::obj(KEYS.iter().zip(v).map(|(k, x)| (*k, J::Num(*x))).collect()),
    }
}

fn summary_json(s: &Option<Summary>) -> J {
    match s {
        None => J::Null,
        Some(s) => J::obj(vec![
            ("mid", values_json(&s.mid)),
            ("out", values_json(&s.out)),
        ]),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let limit: f64 = std::env::var("LIMIT").map_or(3.0, |s| s.parse().expect("LIMIT"));
    let hs: Vec<String> = match std::env::var("HEADS") {
        Ok(h) if !h.is_empty() => h.split(',').map(String::from).collect(),
        _ => common::heads(),
    };
    let frame = Frame::load();
    let lips = Lips::load(&PathBuf::from(&args[0]));
    let opening = Opening::load();
    let skin = common::skin_triangles();

    let kot: Vec<Option<Summary>> = par_map(&hs, |h| {
        if !lips.has(h) {
            return None;
        }
        let (kv, kf) = common::kotor_mesh(&frame, h);
        Some(read_head(&kv, &kf, |x| lips.line(h, x)))
    });
    let fmt_med = |r: &[Option<Summary>], rel: bool, signed_out: bool| -> String {
        KEYS.iter()
            .enumerate()
            .map(|(k, name)| {
                let (a, b) = (med(r, &kot, true, k, rel), med(r, &kot, false, k, rel));
                if signed_out {
                    format!("{name} {}/{}", signed(a, 1), signed(b, 1))
                } else {
                    format!("{name} {}/{}", fixed(a, 1), fixed(b, 1))
                }
            })
            .collect::<Vec<_>>()
            .join("  ")
    };
    println!("KOTOR, median: {}", fmt_med(&kot, false, false));

    let mut flagged: Vec<(String, J)> = Vec::new();
    let mut labelled: Vec<(String, J)> = Vec::new();
    for a in &args[1..] {
        let (lab, d) = a.split_once('=').expect("label=build dir");
        let dir = PathBuf::from(d);
        let r: Vec<Option<Summary>> = par_map(&hs, |h| {
            let p = common::read_dir(&frame, &dir, h);
            Some(read_head(&p, &skin, |x| opening.line(&p, x)))
        });
        let mut bad: Vec<(&String, Vec<String>)> = hs
            .iter()
            .zip(r.iter().zip(&kot))
            .map(|(h, (r, k))| (h, flags(r.as_ref().expect("read"), k.as_ref(), limit)))
            .filter(|(_, b)| !b.is_empty())
            .collect();
        let mut names: Vec<String> = bad.iter().map(|(h, _)| (*h).clone()).collect();
        names.sort();
        flagged.push((lab.to_string(), J::strs(&names)));
        println!(
            "{lab}, ours minus KOTOR, median (middle / 10 mm out): {}",
            fmt_med(&r, true, true)
        );
        bad.sort_by(|a, b| a.0.cmp(b.0));
        bad.sort_by_key(|(_, b)| std::cmp::Reverse(b.len()));
        let list: Vec<String> = bad
            .iter()
            .take(16)
            .map(|(h, b)| format!("{h} ({})", b.join(", ")))
            .collect();
        println!("  {} heads flagged: {}", bad.len(), list.join("; "));
        labelled.push((
            lab.to_string(),
            J::obj(
                hs.iter()
                    .zip(&r)
                    .map(|(h, s)| (h.clone(), summary_json(s)))
                    .collect(),
            ),
        ));
    }
    if let Ok(path) = std::env::var("OUT")
        && !path.is_empty()
    {
        let mut top = vec![
            (
                "kotor".to_string(),
                J::obj(
                    hs.iter()
                        .zip(&kot)
                        .map(|(h, s)| (h.clone(), summary_json(s)))
                        .collect(),
                ),
            ),
            ("flagged".to_string(), J::Obj(flagged)),
        ];
        top.extend(labelled);
        std::fs::write(&path, J::Obj(top).render()).unwrap_or_else(|e| panic!("{path}: {e}"));
    }
}
