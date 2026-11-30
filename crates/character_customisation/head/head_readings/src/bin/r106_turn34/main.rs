//! Reading 106, the head's outline seen from three quarters and the skull's turn from its side into its back.
//!
//! The Rust port of compare_catalog/gaps/turn34.py (with the loaders of makehuman_test/skull_lib.py and marks.py). The skin is sampled every 1 mm,
//! turned so that the camera looks at the head from 45 degrees off the front, from the head's left and from its right, in the world's orientation,
//! and projected on the picture's plane. From a centre 70 mm behind the eyes and 20 mm over them, the outermost point in each 2-degree bin of
//! angle is the outline's radius there. The outline is compared with KOTOR's per part ("top", "turn to the back", "nape" and "face side").
//!
//! Usage: r106_turn34 <label=build dir> ...   env OUT (json), CATALOG_HEADS (a few heads), PROOF=1 (prints the proof on KOTOR), KOTOR_CACHE
//! (another file for KOTOR's outlines and marks, which are computed and written when the file is missing).

#[path = "../outline_common/data.rs"]
mod data;
#[path = "../outline_common/marks.rs"]
mod marks;
#[path = "../outline_common/npy.rs"]
mod npy;

use data::{Frame, V3};
use marks::{num, Row};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;

const STEP: f64 = 2.0;
const BINS: usize = 151;
const CENTRE: V3 = [0.0, 20.0, -70.0];
const VIEWS: [(&str, f64); 2] = [("left", 45.0), ("right", -45.0)];
const PARTS: [(&str, f64, f64); 4] = [("top", -30.0, 30.0), ("turn to the back", 30.0, 100.0), ("nape", 100.0, 151.0), ("face side", -151.0, -30.0)];
const FILL_MM: f64 = 4.0;

fn angle(i: usize) -> f64 {
    -150.0 + STEP * i as f64
}

/// The outline of one view: the radius per angle (NaN where there is none) and whether each outermost point lies on a filled skull.
#[derive(Clone)]
struct Outline {
    r: Vec<f64>,
    filled: Vec<bool>,
}

/// The two views of one mesh, the left one first.
type Read = [Outline; 2];

#[derive(Clone, Copy)]
struct Best {
    r: f64,
    filled: bool,
    x: f64,
    y: f64,
}

/// The outlines of a mesh from the head's left and right, in the world's orientation. `filled` marks the vertices that lie on a filled skull.
fn read(f: &Frame, v: &[V3], t: &[[usize; 3]], filled: Option<&[bool]>) -> Read {
    let cams: Vec<(V3, f64)> = VIEWS
        .iter()
        .map(|&(_, yaw)| {
            let a = yaw.to_radians();
            let right = [a.cos(), 0.0, -a.sin()];
            let back = if right[0] * 0.0 + right[1] * 0.0 + -right[2] < 0.0 { -1.0 } else { 1.0 };
            (right, back)
        })
        .collect();
    let mut best: Vec<Vec<Option<Best>>> = vec![vec![None; BINS]; 2];
    data::for_each_sample(v, t, 1.0, |k, p0| {
        let p = f.to_world_orientation(p0);
        // only skin above 110 mm under the eyes counts
        if p[1] <= -110.0 {
            return;
        }
        let fl = filled.is_some_and(|fl| t[k].iter().any(|&i| fl[i]));
        let d = [p[0] - CENTRE[0], p[1] - CENTRE[1], p[2] - CENTRE[2]];
        for (vi, (right, back)) in cams.iter().enumerate() {
            // the angle grows toward the back of the head: the back lies on the picture's right when the camera is on the head's right side
            let u = (d[0] * right[0] + d[1] * right[1]) + d[2] * right[2];
            let w = d[1];
            let ang = (back * u).atan2(w).to_degrees();
            let r = u.hypot(w);
            let c = ((ang - angle(0)) / STEP).floor() as i64;
            for i in (c - 1)..=(c + 2) {
                if !(0..BINS as i64).contains(&i) || (ang - angle(i as usize)).abs() > STEP / 2.0 {
                    continue;
                }
                let slot = &mut best[vi][i as usize];
                if slot.is_none_or(|b| r > b.r) {
                    *slot = Some(Best { r, filled: fl, x: p[0], y: p[1] });
                }
            }
        }
    });
    let one = |b: &Vec<Option<Best>>| {
        let mut o = Outline { r: vec![f64::NAN; BINS], filled: vec![false; BINS] };
        for (i, s) in b.iter().enumerate() {
            if let Some(s) = s {
                // the ears are kept out: angles whose outermost point lies at the ears' heights and more than 45 mm off the middle are not read
                if s.y > -50.0 && s.y < 25.0 && s.x.abs() > 45.0 {
                    continue;
                }
                o.r[i] = s.r;
                o.filled[i] = s.filled;
            }
        }
        o
    };
    [one(&best[0]), one(&best[1])]
}

/// The gap of a part: the mean |a's radius - b's radius| over its angles, where a filled point of `fill` reads with 4 mm of allowance.
fn gap_of(a: &Outline, b: &Outline, part: usize, fill: Option<&Outline>) -> Option<f64> {
    let (_, lo, hi) = PARTS[part];
    let d: Vec<f64> = (0..BINS)
        .filter(|&i| angle(i) >= lo && angle(i) < hi)
        .map(|i| {
            let d = (a.r[i] - b.r[i]).abs();
            match fill {
                Some(fo) if fo.filled[i] && !d.is_nan() => (d - FILL_MM).max(0.0),
                _ => d,
            }
        })
        .filter(|x| !x.is_nan())
        .collect();
    (d.len() >= 5).then(|| npy::mean(&d))
}

fn gap(a: &Read, b: &Read, view: usize, part: usize, fill: Option<&Read>) -> Option<f64> {
    gap_of(&a[view], &b[view], part, fill.map(|f| &f[view]))
}

fn key(view: usize, part: usize) -> String {
    format!("{}/{}", VIEWS[view].0, PARTS[part].0)
}

/// KOTOR's outlines and what is read from them: its marks, its noise (the left view against the right view), the nearest-head gaps and
/// every gap between two KOTOR heads.
struct Kotor {
    outlines: Vec<(String, Read)>,
    marks: BTreeMap<String, BTreeMap<String, Option<f64>>>,
    noise: BTreeMap<String, BTreeMap<String, Option<f64>>>,
    raw: BTreeMap<String, BTreeMap<String, Option<f64>>>,
    pairs: BTreeMap<String, Vec<Option<f64>>>,
}

fn nums_json(v: &[f64]) -> Value {
    Value::Array(v.iter().map(|&x| num(Some(x))).collect())
}

fn outline_json(o: &Outline) -> Value {
    json!({"r": nums_json(&o.r), "filled": o.filled})
}

fn outline_from(v: &Value) -> Outline {
    Outline { r: v["r"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect(), filled: v["filled"].as_array().unwrap().iter().map(|x| x.as_bool().unwrap()).collect() }
}

fn table_of(v: &Value) -> BTreeMap<String, BTreeMap<String, Option<f64>>> {
    v.as_object().unwrap().iter().map(|(h, m)| (h.clone(), m.as_object().unwrap().iter().map(|(k, x)| (k.clone(), x.as_f64())).collect())).collect()
}

fn table_json(t: &BTreeMap<String, BTreeMap<String, Option<f64>>>) -> Value {
    Value::Object(t.iter().map(|(h, m)| (h.clone(), Value::Object(m.iter().map(|(k, x)| (k.clone(), num(*x))).collect()))).collect())
}

fn kotor_side(f: &Frame, names: &[String]) -> Kotor {
    let path = data::cache_path("turn34_kotor.json");
    if let Some(c) = data::read_cache(&path) {
        return Kotor {
            outlines: c["outlines"].as_object().unwrap().iter().map(|(h, o)| (h.clone(), [outline_from(&o["left"]), outline_from(&o["right"])])).collect(),
            marks: table_of(&c["marks"]),
            noise: table_of(&c["noise"]),
            raw: table_of(&c["raw"]),
            pairs: c["pairs"].as_object().unwrap().iter().map(|(k, l)| (k.clone(), l.as_array().unwrap().iter().map(|x| x.as_f64()).collect())).collect(),
        };
    }
    let merged = data::Merged::load();
    let dirs = data::bald_dirs();
    let visible = merged.visible_tris(&merged.hidden);
    let outlines: Vec<Read> = npy::par_map(names, |h| match data::bald(&dirs, h) {
        Some(b) => {
            let not_real: Vec<bool> = b.real.iter().map(|r| !r).collect();
            read(f, &b.reference, &visible, Some(&not_real))
        }
        None => {
            let (v, t) = data::kotor_raw(h);
            read(f, &v, &t, None)
        }
    });
    let (mut marks, mut noise, mut raw) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    let mut pairs: BTreeMap<String, Vec<Option<f64>>> = BTreeMap::new();
    for (hi, h) in names.iter().enumerate() {
        let (mut m, mut r) = (BTreeMap::new(), BTreeMap::new());
        for vw in 0..2 {
            for pt in 0..PARTS.len() {
                let g: Vec<f64> = (0..names.len()).filter(|&o| o != hi).filter_map(|o| gap(&outlines[hi], &outlines[o], vw, pt, None)).collect();
                let lowest = g.iter().copied().reduce(f64::min);
                r.insert(key(vw, pt), lowest);
                pairs.entry(key(vw, pt)).or_default().extend(g.iter().map(|&x| Some(x)));
                m.insert(key(vw, pt), lowest.map(|x| x.max(1.0)));
            }
        }
        // the left view against the right view: the same angles, read on the other side
        let n = (0..PARTS.len()).map(|pt| (PARTS[pt].0.to_string(), gap_of(&outlines[hi][0], &outlines[hi][1], pt, None))).collect();
        marks.insert(h.clone(), m);
        raw.insert(h.clone(), r);
        noise.insert(h.clone(), n);
    }
    let k = Kotor { outlines: names.iter().cloned().zip(outlines).collect(), marks, noise, raw, pairs };
    let json = json!({
        "outlines": Value::Object(k.outlines.iter().map(|(h, o)| (h.clone(), json!({"left": outline_json(&o[0]), "right": outline_json(&o[1])}))).collect()),
        "marks": table_json(&k.marks),
        "noise": table_json(&k.noise),
        "raw": table_json(&k.raw),
        "pairs": Value::Object(k.pairs.iter().map(|(p, l)| (p.clone(), Value::Array(l.iter().map(|x| num(*x)).collect()))).collect()),
    });
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    std::fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
    k
}

fn main() {
    let f = Frame::load();
    let names = data::heads();
    let k = kotor_side(&f, &names);
    let ko = |h: &str| &k.outlines.iter().find(|(n, _)| n == h).unwrap_or_else(|| panic!("{h} is not in KOTOR's cache")).1;
    let mk = |h: &str, key: &str| k.marks.get(h).and_then(|m| m.get(key)).copied().flatten().filter(|&x| x != 0.0);
    let br = marks::broken_marks(&k.pairs);
    let br_of = |key: &str| br.get(key).copied().flatten().filter(|&x| x != 0.0);
    if std::env::var("PROOF").is_ok_and(|s| !s.is_empty()) {
        println!("KOTOR's noise (left against right) and its mark (nearest other KOTOR head), median mm:");
        for (pt, (name, _, _)) in PARTS.iter().enumerate() {
            let nz: Vec<f64> = names.iter().filter_map(|h| k.noise[h].get(*name).copied().flatten()).collect();
            let m: Vec<f64> = names.iter().filter_map(|h| k.marks[h].get(&key(0, pt)).copied().flatten()).collect();
            println!("  {:<18} noise {:.2}   mark {:.2}", name, npy::median(&nz), npy::median(&m));
        }
    }
    let merged = data::Merged::load();
    let visible = merged.visible_tris(&merged.hidden);
    let keys: Vec<String> = (0..2).flat_map(|vw| (0..PARTS.len()).map(move |pt| key(vw, pt))).collect();
    let mut out = serde_json::Map::new();
    for arg in std::env::args().skip(1) {
        let (lab, d) = arg.split_once('=').expect("label=build dir");
        let dir = PathBuf::from(d);
        let built: Vec<Read> = npy::par_map(&names, |h| read(&f, &merged.build(&f, &dir, h), &visible, None));
        let mut rows: Vec<(&str, Row)> = Vec::new();
        let mut own = 0;
        for (hi, h) in names.iter().enumerate() {
            let mut vals = BTreeMap::new();
            for vw in 0..2 {
                for pt in 0..PARTS.len() {
                    vals.insert(key(vw, pt), gap(&built[hi], ko(h), vw, pt, Some(ko(h))));
                }
            }
            let mut why = Vec::new();
            let mut bad = Vec::new();
            for kk in &keys {
                if let Some(g) = vals[kk]
                    && let Some(m) = mk(h, kk)
                        && g > m {
                            why.push(format!("{kk} {g:.1} mm (mark {m:.1})"));
                        }
            }
            for kk in &keys {
                if let Some(g) = vals[kk]
                    && let Some(b) = br_of(kk)
                        && g > b {
                            bad.push(format!("{kk} {g:.1} mm (broken mark {b:.1})"));
                        }
            }
            // identity: is our outline nearest its own KOTOR head over every view and part?
            let tot = |o: &str| {
                let v: Vec<f64> = (0..2)
                    .flat_map(|vw| (0..PARTS.len()).map(move |pt| (vw, pt)))
                    .map(|(vw, pt)| gap(&built[hi], ko(o), vw, pt, None).filter(|&g| g != 0.0).unwrap_or(f64::NAN))
                    .map(|g| if g.is_nan() { 0.0 } else { g })
                    .collect();
                npy::sum(&v)
            };
            let mut nearest = (f64::INFINITY, "");
            for o in &names {
                let t = tot(o);
                if nearest.1.is_empty() || t < nearest.0 {
                    nearest = (t, o);
                }
            }
            own += usize::from(nearest.1 == h);
            rows.push((h.as_str(), Row { vals, flags: why, broken: bad }));
        }
        let row_refs: Vec<(&str, &Row)> = rows.iter().map(|(h, r)| (*h, r)).collect();
        let lab_rows: serde_json::Map<String, Value> = rows
            .iter()
            .map(|(h, r)| {
                let (gaps, flags, broken) = marks::row_json(r);
                (h.to_string(), json!({"gap": gaps, "flags": flags, "broken": broken}))
            })
            .collect();
        out.insert(lab.to_string(), Value::Object(lab_rows));
        out.insert(format!("{lab}/summary"), Value::Object(marks::summary(&row_refs, &keys, |k| k.to_string()).into_iter().collect()));
        println!("{lab}: our outline is nearest its own KOTOR head on {own} of {} heads", names.len());
        for (pt, (name, _, _)) in PARTS.iter().enumerate() {
            let v: Vec<f64> = rows.iter().flat_map(|(_, r)| (0..2).filter_map(|vw| r.vals[&key(vw, pt)])).collect();
            let n = rows.iter().filter(|(_, r)| r.flags.iter().any(|w| w.contains(&format!("/{name} ")))).count();
            println!("  {:<18} gap median {:.2} mm, {n} heads over their mark on some view", name, npy::median(&v));
        }
        marks::report(&row_refs);
    }
    if let Ok(path) = std::env::var("OUT")
        && !path.is_empty() {
            std::fs::write(path, serde_json::to_vec(&Value::Object(out)).unwrap()).unwrap();
        }
}
