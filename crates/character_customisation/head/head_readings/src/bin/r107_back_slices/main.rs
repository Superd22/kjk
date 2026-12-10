//! Reading 107, the back of the head seen from above, at the ears' height and below, in level slices.
//!
//! The Rust port of compare_catalog/gaps/back_slices.py (with the loaders of makehuman_test/skull_lib.py and marks.py). The skin is sampled every
//! 1 mm, in the world's orientation. At each of seven heights, the points within 1.5 mm of it are projected on the level plane. From a centre
//! 70 mm behind the eyes, the outermost point in each 3-degree bin of angle is the outline's radius there. Angles run from straight ahead (0)
//! round the side (90) to straight behind (180), on each side. The slices are compared with KOTOR's per part ("behind the ear" and "back").
//!
//! Usage: r107_back_slices <label=build dir> ...   env OUT (json), CATALOG_HEADS (a few heads), PROOF=1 (prints the proof on KOTOR),
//! KOTOR_CACHE (another file for KOTOR's slices and marks, which are computed and written when the file is missing).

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

const HEIGHTS: [i32; 7] = [20, 0, -20, -40, -60, -85, -105];
const STEP: f64 = 3.0;
const BINS: usize = 61;
const CZ: f64 = -70.0;
const PARTS: [(&str, f64, f64); 2] = [("behind the ear", 75.0, 125.0), ("back", 125.0, 181.0)];
const FILL_MM: f64 = 4.0;
const SIDES: [&str; 2] = ["left", "right"];

fn angle(i: usize) -> f64 {
    STEP * i as f64
}

/// The outline of one slice and side: the radius per angle (NaN where there is none) and whether each outermost point lies on filled skin.
#[derive(Clone)]
struct Slice {
    r: Vec<f64>,
    filled: Vec<bool>,
}

/// The slices of one mesh: per height, the left side and the right side.
type Read = Vec<[Slice; 2]>;

/// The radius and filled flag of the outermost point so far in a bin, None before any point.
type Best = Option<(f64, bool)>;

/// The slices of a mesh in the world's orientation. `filled` marks the vertices that lie on filled skin.
fn read(f: &Frame, v: &[V3], t: &[[usize; 3]], filled: Option<&[bool]>) -> Read {
    // the best (radius, filled) per height, side and bin
    let mut best: Vec<[Vec<Best>; 2]> = vec![[vec![None; BINS], vec![None; BINS]]; HEIGHTS.len()];
    data::for_each_sample(v, t, 1.0, |k, p0| {
        let p = f.to_world_orientation(p0);
        for (hi, &y) in HEIGHTS.iter().enumerate() {
            if (p[1] - y as f64).abs() > 1.5 {
                continue;
            }
            let side = if p[0] > 0.0 {
                0
            } else if p[0] < 0.0 {
                1
            } else {
                continue;
            };
            let (x, z) = (p[0], p[2] - CZ);
            let ang = x.abs().atan2(z).to_degrees();
            let r = x.hypot(z);
            let fl = filled.is_some_and(|fl| t[k].iter().any(|&i| fl[i]));
            let c = (ang / STEP).floor() as i64;
            for i in (c - 1)..=(c + 2) {
                if !(0..BINS as i64).contains(&i) || (ang - angle(i as usize)).abs() > STEP / 2.0 {
                    continue;
                }
                let slot = &mut best[hi][side][i as usize];
                if slot.is_none_or(|b| r > b.0) {
                    *slot = Some((r, fl));
                }
            }
        }
    });
    best.iter()
        .map(|sides| {
            [0, 1].map(|s| {
                let mut o = Slice { r: vec![f64::NAN; BINS], filled: vec![false; BINS] };
                for (i, b) in sides[s].iter().enumerate() {
                    if let Some((r, fl)) = b {
                        o.r[i] = *r;
                        o.filled[i] = *fl;
                    }
                }
                o
            })
        })
        .collect()
}

/// The gap of a part at a height: the mean |a's radius - b's radius| over both sides, where a filled point of `fill` reads with 4 mm of allowance.
/// None when fewer than five angles read.
fn gap_sides(a: &Read, b: &Read, hi: usize, part: usize, fill: Option<&Read>, sides: &[usize]) -> Option<f64> {
    let (_, lo, up) = PARTS[part];
    let mut d = Vec::new();
    for &s in sides {
        for i in 0..BINS {
            if !(angle(i) >= lo && angle(i) < up) {
                continue;
            }
            let x = (a[hi][s].r[i] - b[hi][s].r[i]).abs();
            d.push(match fill {
                Some(fo) if fo[hi][s].filled[i] && !x.is_nan() => (x - FILL_MM).max(0.0),
                _ => x,
            });
        }
    }
    d.retain(|x| !x.is_nan());
    (d.len() >= 5).then(|| npy::mean(&d))
}

fn gap(a: &Read, b: &Read, hi: usize, part: usize, fill: Option<&Read>) -> Option<f64> {
    gap_sides(a, b, hi, part, fill, &[0, 1])
}

fn key(hi: usize, part: usize) -> String {
    format!("{}/{}", HEIGHTS[hi], PARTS[part].0)
}

/// KOTOR's slices and what is read from them.
struct Kotor {
    slices: Vec<(String, Read)>,
    marks: BTreeMap<String, BTreeMap<String, Option<f64>>>,
    noise: BTreeMap<String, BTreeMap<String, Option<f64>>>,
    raw: BTreeMap<String, BTreeMap<String, Option<f64>>>,
    pairs: BTreeMap<String, Vec<Option<f64>>>,
}

fn slice_json(o: &Slice) -> Value {
    json!({"r": o.r.iter().map(|&x| num(Some(x))).collect::<Vec<_>>(), "filled": o.filled})
}

fn slice_from(v: &Value) -> Slice {
    Slice { r: v["r"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect(), filled: v["filled"].as_array().unwrap().iter().map(|x| x.as_bool().unwrap()).collect() }
}

fn table_of(v: &Value) -> BTreeMap<String, BTreeMap<String, Option<f64>>> {
    v.as_object().unwrap().iter().map(|(h, m)| (h.clone(), m.as_object().unwrap().iter().map(|(k, x)| (k.clone(), x.as_f64())).collect())).collect()
}

fn table_json(t: &BTreeMap<String, BTreeMap<String, Option<f64>>>) -> Value {
    Value::Object(t.iter().map(|(h, m)| (h.clone(), Value::Object(m.iter().map(|(k, x)| (k.clone(), num(*x))).collect()))).collect())
}

fn kotor_side(f: &Frame, names: &[String]) -> Kotor {
    let path = data::cache_path("back_slices_kotor.json");
    if let Some(c) = data::read_cache(&path) {
        let slices = c["slices"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(h, o)| (h.clone(), HEIGHTS.iter().map(|y| SIDES.map(|s| slice_from(&o[format!("{y}/{s}")]))).collect()))
            .collect();
        return Kotor {
            slices,
            marks: table_of(&c["marks"]),
            noise: table_of(&c["noise"]),
            raw: table_of(&c["raw"]),
            pairs: c["pairs"].as_object().unwrap().iter().map(|(k, l)| (k.clone(), l.as_array().unwrap().iter().map(|x| x.as_f64()).collect())).collect(),
        };
    }
    let merged = data::Merged::load();
    let dirs = data::bald_dirs();
    let visible = merged.visible_tris(&merged.hidden);
    let reads: Vec<Read> = npy::par_map(names, |h| {
        let b = data::bald(&dirs, h).unwrap_or_else(|| panic!("no reference for {h}"));
        let not_real: Vec<bool> = b.real.iter().map(|r| !r).collect();
        read(f, &b.reference, &visible, Some(&not_real))
    });
    let (mut marks, mut noise, mut raw) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    let mut pairs: BTreeMap<String, Vec<Option<f64>>> = BTreeMap::new();
    for (i, h) in names.iter().enumerate() {
        let (mut m, mut n, mut r) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
        for hi in 0..HEIGHTS.len() {
            for (pt, part) in PARTS.iter().enumerate() {
                let g: Vec<f64> = (0..names.len()).filter(|&o| o != i).filter_map(|o| gap(&reads[i], &reads[o], hi, pt, None)).collect();
                let lowest = g.iter().copied().reduce(f64::min);
                r.insert(key(hi, pt), lowest);
                pairs.entry(key(hi, pt)).or_default().extend(g.iter().map(|&x| Some(x)));
                m.insert(key(hi, pt), lowest.map(|x| x.max(1.0)));
                // the left side against the right side
                let (lo, up) = (part.1, part.2);
                let mut dd: Vec<f64> = (0..BINS).filter(|&b| angle(b) >= lo && angle(b) < up).map(|b| (reads[i][hi][0].r[b] - reads[i][hi][1].r[b]).abs()).collect();
                dd.retain(|x| !x.is_nan());
                n.insert(key(hi, pt), (dd.len() >= 5).then(|| npy::mean(&dd)));
            }
        }
        marks.insert(h.clone(), m);
        noise.insert(h.clone(), n);
        raw.insert(h.clone(), r);
    }
    let k = Kotor { slices: names.iter().cloned().zip(reads).collect(), marks, noise, raw, pairs };
    let json = json!({
        "slices": Value::Object(k.slices.iter().map(|(h, o)| {
            let one: serde_json::Map<String, Value> = HEIGHTS.iter().enumerate().flat_map(|(hi, y)| SIDES.iter().enumerate().map(move |(s, side)| (hi, *y, s, *side))).map(|(hi, y, s, side)| (format!("{y}/{side}"), slice_json(&o[hi][s]))).collect();
            (h.clone(), Value::Object(one))
        }).collect()),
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
    let ks = |h: &str| &k.slices.iter().find(|(n, _)| n == h).unwrap_or_else(|| panic!("{h} is not in KOTOR's cache")).1;
    let mk = |h: &str, key: &str| k.marks.get(h).and_then(|m| m.get(key)).copied().flatten().filter(|&x| x != 0.0);
    let br = marks::broken_marks(&k.pairs);
    let br_of = |key: &str| br.get(key).copied().flatten().filter(|&x| x != 0.0);
    let label = |kk: &str| {
        let (y, pt) = kk.split_once('/').unwrap();
        format!("{pt} at {y} mm")
    };
    // "behind the ear" is read only at -60 and -85 mm
    let keys: Vec<String> = HEIGHTS
        .iter()
        .enumerate()
        .flat_map(|(hi, &y)| (0..PARTS.len()).filter(move |&pt| PARTS[pt].0 == "back" || y == -60 || y == -85).map(move |pt| key(hi, pt)))
        .collect();
    let index_of = |kk: &str| {
        let (y, pt) = kk.split_once('/').unwrap();
        (HEIGHTS.iter().position(|h| h.to_string() == y).unwrap(), PARTS.iter().position(|p| p.0 == pt).unwrap())
    };
    if std::env::var("PROOF").is_ok_and(|s| !s.is_empty()) {
        println!("KOTOR's noise (left side against right side) and its mark (nearest other KOTOR head), median mm:");
        for kk in &keys {
            let nz: Vec<f64> = names.iter().filter_map(|h| k.noise[h].get(kk).copied().flatten()).collect();
            let m: Vec<f64> = names.iter().filter_map(|h| k.marks[h].get(kk).copied().flatten()).collect();
            println!("  {:<24} noise {:.2}   mark {:.2}", kk, npy::median(&nz), npy::median(&m));
        }
    }
    let merged = data::Merged::load();
    let hidden = merged.hidden_with_flaps();
    let visible = merged.visible_tris(&hidden);
    let mut out = serde_json::Map::new();
    for arg in std::env::args().skip(1) {
        let (lab, d) = arg.split_once('=').expect("label=build dir");
        let dir = PathBuf::from(d);
        let built: Vec<Read> = npy::par_map(&names, |h| read(&f, &merged.build(&f, &dir, h), &visible, None));
        let mut rows: Vec<(&str, Row)> = Vec::new();
        for (i, h) in names.iter().enumerate() {
            let vals: BTreeMap<String, Option<f64>> = keys
                .iter()
                .map(|kk| {
                    let (hi, pt) = index_of(kk);
                    (kk.clone(), gap(&built[i], ks(h), hi, pt, Some(ks(h))))
                })
                .collect();
            let mut why = Vec::new();
            let mut bad = Vec::new();
            for kk in &keys {
                if let Some(g) = vals[kk]
                    && let Some(m) = mk(h, kk)
                        && g > m {
                            why.push(format!("{} {g:.1} mm (mark {m:.1})", label(kk)));
                        }
            }
            for kk in &keys {
                if let Some(g) = vals[kk]
                    && let Some(b) = br_of(kk)
                        && g > b {
                            bad.push(format!("{} {g:.1} mm (broken mark {b:.1})", label(kk)));
                        }
            }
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
        out.insert(format!("{lab}/summary"), Value::Object(marks::summary(&row_refs, &keys, label).into_iter().collect()));
        println!("{lab}:");
        for kk in &keys {
            let v: Vec<f64> = rows.iter().filter_map(|(_, r)| r.vals[kk]).collect();
            let over = rows.iter().filter(|(h, r)| r.vals[kk].is_some_and(|g| g != 0.0) && mk(h, kk).is_some() && r.vals[kk].unwrap() > mk(h, kk).unwrap()).count();
            println!("  {:<24} gap median {:.2} mm, {over} heads over their mark", kk, npy::median(&v));
        }
        marks::report(&row_refs);
    }
    if let Ok(path) = std::env::var("OUT")
        && !path.is_empty() {
            std::fs::write(path, serde_json::to_vec(&Value::Object(out)).unwrap()).unwrap();
        }
}
