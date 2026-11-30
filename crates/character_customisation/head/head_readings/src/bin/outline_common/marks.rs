//! The two marks of the catalog's outline readings (compare_catalog/gaps/marks.py).
//!
//! "Off" is the head's own mark: the gap from its KOTOR head to the nearest other KOTOR head (at least 1 mm). "Broken" is one mark per part
//! for every head: the median, over all pairs of KOTOR's heads, of the gap between any two KOTOR heads.
#![allow(dead_code)]


use crate::npy;
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// A number, or null when there is none.
pub fn num(x: Option<f64>) -> Value {
    match x {
        Some(x) if x.is_finite() => json!(x),
        _ => Value::Null,
    }
}

/// What a reading says of one head: its gap per part (None where it could not be read), and the reasons it is off and broken.
pub struct Row {
    pub vals: BTreeMap<String, Option<f64>>,
    pub flags: Vec<String>,
    pub broken: Vec<String>,
}

/// The broken mark per part: the median of the gaps between all pairs of KOTOR's heads, None where there is none.
pub fn broken_marks(pairs: &BTreeMap<String, Vec<Option<f64>>>) -> BTreeMap<String, Option<f64>> {
    pairs
        .iter()
        .map(|(k, v)| {
            let v: Vec<f64> = v.iter().flatten().copied().collect();
            (k.clone(), if v.is_empty() { None } else { Some(npy::median(&v)) })
        })
        .collect()
}

/// The median gap per part over the heads, and how many heads are off and broken there. `label` names the part in the flags.
pub fn summary(rows: &[(&str, &Row)], keys: &[String], label: impl Fn(&str) -> String) -> BTreeMap<String, Value> {
    let mut out = BTreeMap::new();
    for k in keys {
        let name = label(k);
        let v: Vec<f64> = rows.iter().filter_map(|(_, r)| r.vals.get(k).copied().flatten()).collect();
        out.insert(name.clone(), summary_entry(rows, &name, if v.is_empty() { None } else { Some(npy::median(&v)) }));
    }
    out
}

/// One summary entry: the given median and the counts of heads whose flags and broken reasons start with `name` and a space.
pub fn summary_entry(rows: &[(&str, &Row)], name: &str, median: Option<f64>) -> Value {
    let pre = format!("{name} ");
    let off = rows.iter().filter(|(_, r)| r.flags.iter().any(|w| w.starts_with(&pre))).count();
    let broken = rows.iter().filter(|(_, r)| r.broken.iter().any(|w| w.starts_with(&pre))).count();
    json!({"median": num(median), "off": off, "broken": broken})
}

/// The two lines that end each set's printout: the broken heads and the flagged heads, with why.
pub fn report(rows: &[(&str, &Row)]) {
    let list = |pick: &dyn Fn(&Row) -> &Vec<String>| {
        let items: Vec<(&str, &Vec<String>)> = rows.iter().map(|(h, r)| (*h, pick(r))).filter(|(_, w)| !w.is_empty()).collect();
        (items.len(), items.iter().map(|(h, w)| format!("{h} ({})", w.join(", "))).collect::<Vec<_>>().join("; "))
    };
    let (n, s) = list(&|r| &r.broken);
    println!("  {n} heads broken: {s}");
    let (n, s) = list(&|r| &r.flags);
    println!("  {n} heads flagged: {s}");
}

/// The row as the JSON object the scripts write, with `extra` keys beside the gaps under `gap_key`.
pub fn row_json(r: &Row) -> (Value, Value, Value) {
    let vals: serde_json::Map<String, Value> = r.vals.iter().map(|(k, v)| (k.clone(), num(*v))).collect();
    (Value::Object(vals), json!(r.flags), json!(r.broken))
}
