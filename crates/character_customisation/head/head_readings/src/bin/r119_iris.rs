//! Reading 119, the iris in its eye opening (`makehuman_test/iris_table.py`, which turns the page reads of `iris_read.mjs` into the table).
//!
//! Usage: `r119_iris <reading.json> [<label>=<reading.json> ...]`. KOTOR is taken from the first file, which is labelled `live`.
//! Env `OUT`: a json of the broken heads per label, each with what the reading says of it.
//!
//! A head's value is the mean of its two eyes' `across`, the iris centre's offset from the middle of the opening as a share of the
//! opening's width (positive toward the nose). KOTOR's own eye is left out when its opening is 1.4 times as tall as the other eye's.
//! Kreia (`p_kreiah`) is left out, because her eyes are blind and have no iris to read.

use head_readings::io;
use serde::Serialize;
use serde_json::{Map, Value};
use std::path::Path;

const BROKEN: f64 = 0.06;

fn eye<'a>(v: &'a Value, side: &str) -> Option<&'a Value> {
    v.get(side).filter(|e| !e.is_null())
}

fn num(e: &Value, key: &str) -> f64 {
    e[key].as_f64().unwrap_or(f64::NAN)
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        f64::NAN
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}

fn kotor_value(k: &Value) -> f64 {
    let mut ok = Vec::new();
    for (s, o) in [("L", "R"), ("R", "L")] {
        if let Some(e) = eye(k, s) {
            let other_taller = eye(k, o).is_some_and(|other| num(e, "height") > 1.4 * num(other, "height"));
            if !other_taller {
                ok.push(num(e, "across"));
            }
        }
    }
    mean(&ok)
}

fn ours_value(o: &Value) -> f64 {
    let v: Vec<f64> = ["L", "R"].iter().filter_map(|s| eye(o, s)).map(|e| num(e, "across")).collect();
    mean(&v)
}

/// Python's `f"{x:+.3f}"`, which writes `+nan` for a missing value.
fn signed3(x: f64) -> String {
    if x.is_nan() {
        "+nan".into()
    } else {
        format!("{x:+.3}")
    }
}

fn signed3_width(x: f64, width: usize) -> String {
    format!("{:>width$}", signed3(x))
}

fn median_sorted(s: &[f64]) -> f64 {
    let n = s.len();
    if n == 0 {
        f64::NAN
    } else if n % 2 == 1 {
        s[n / 2]
    } else {
        (s[n / 2 - 1] + s[n / 2]) / 2.0
    }
}

/// numpy's linear-interpolation percentile of values that are already sorted.
fn percentile_sorted(s: &[f64], q: f64) -> f64 {
    if s.is_empty() {
        return f64::NAN;
    }
    let pos = (s.len() - 1) as f64 * q / 100.0;
    let lo = pos.floor() as usize;
    let hi = (lo + 1).min(s.len() - 1);
    let t = pos - lo as f64;
    s[lo] + (s[hi] - s[lo]) * t
}

fn sorted_without_nan(v: impl Iterator<Item = f64>) -> Vec<f64> {
    let mut s: Vec<f64> = v.filter(|x| !x.is_nan()).collect();
    s.sort_by(f64::total_cmp);
    s
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let first = io::json(Path::new(&args[0]));
    let mut sets: Vec<(String, Value)> = vec![("live".into(), first.clone())];
    for a in &args[1..] {
        let (label, path) = a.split_once('=').unwrap_or_else(|| panic!("{a}: expected label=file"));
        sets.push((label.into(), io::json(Path::new(path))));
    }
    // The json objects are read in sorted key order, which is the order the Python script reads them in (its files are written sorted).
    let heads: Vec<&String> = first.as_object().expect("a json object of heads").keys().filter(|h| *h != "p_kreiah").collect();
    let k: Vec<f64> = heads.iter().map(|h| kotor_value(&first[h.as_str()]["kotor"])).collect();
    let kv = sorted_without_nan(k.iter().copied());
    let (kmin, kmax) = (kv[0], kv[kv.len() - 1]);
    let (lo, hi) = (kmin - 0.01, kmax + 0.01);
    println!(
        "KOTOR across {} heads: median {}, range {} to {}. Off outside {} to {}. Broken beyond {BROKEN} from the head's own KOTOR.",
        kv.len(),
        signed3(median_sorted(&kv)),
        signed3(kmin),
        signed3(kmax),
        signed3(lo),
        signed3(hi)
    );
    let mut header = format!("{:22} {:>7} ", "head", "KOTOR");
    header += &sets.iter().map(|(l, _)| format!("{l:>16}")).collect::<Vec<_>>().join(" ");
    println!("{header}");
    let mut flags: Vec<Vec<(String, String)>> = vec![Vec::new(); sets.len()];
    for (i, h) in heads.iter().enumerate() {
        let mut cells = Vec::new();
        for (li, (_, s)) in sets.iter().enumerate() {
            let v = ours_value(&s[h.as_str()]["ours"]);
            let mark = if (v - k[i]).abs() > BROKEN {
                "BROKEN"
            } else if !(lo <= v && v <= hi) {
                "off"
            } else {
                ""
            };
            if mark == "BROKEN" {
                flags[li].push((
                    h.to_string(),
                    format!("iris {} of the opening's width toward the nose against KOTOR's {}", signed3(v), signed3(k[i])),
                ));
            }
            cells.push(format!("{:>16}", format!("{} {mark:>6}", signed3(v))));
        }
        println!("{h:22} {} {}", signed3_width(k[i], 7), cells.join(" "));
    }
    for (li, (label, s)) in sets.iter().enumerate() {
        let d: Vec<f64> = heads.iter().enumerate().map(|(i, h)| ours_value(&s[h.as_str()]["ours"]) - k[i]).collect();
        let signed = sorted_without_nan(d.iter().copied());
        let absolute = sorted_without_nan(d.iter().map(|x| x.abs()));
        let broken = if flags[li].is_empty() {
            "none".to_string()
        } else {
            flags[li].iter().map(|(h, _)| h.as_str()).collect::<Vec<_>>().join(", ")
        };
        println!(
            "{label}: ours minus KOTOR median {}, 90% within {:.3}, largest {:.3}; broken: {broken}",
            signed3(median_sorted(&signed)),
            percentile_sorted(&absolute, 90.0),
            absolute.last().copied().unwrap_or(f64::NAN)
        );
    }
    if let Some(out) = std::env::var("OUT").ok().filter(|o| !o.is_empty()) {
        let mut all = Map::new();
        for ((label, _), f) in sets.iter().zip(&flags) {
            let mut m = Map::new();
            for (h, why) in f {
                m.insert(h.clone(), Value::String(why.clone()));
            }
            all.insert(label.clone(), Value::Object(m));
        }
        let mut buf = Vec::new();
        let fmt = serde_json::ser::PrettyFormatter::with_indent(b" ");
        let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
        Value::Object(all).serialize(&mut ser).expect("serialise");
        std::fs::write(&out, buf).unwrap_or_else(|e| panic!("{out}: {e}"));
    }
}
