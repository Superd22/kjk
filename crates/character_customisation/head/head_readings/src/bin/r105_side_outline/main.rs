//! Reading 105, the side outline from the forehead to the neck and the face's place from front to back and up and down.
//!
//! The Rust port of compare_catalog/gaps/side_outline.py (with face_place.profile and marks.py). It takes the same arguments and writes the same
//! output file and printout. The outline is the middle profile: the front-most skin at each height, every 0.5 mm, over a band 2.5 mm each side
//! of the middle, from 200 mm under the eyes to 120 mm over them, read on KOTOR's own mesh and on the build of our head. The parts are cut at
//! KOTOR's own landmarks. The reading gives, per head, the shift (up, forward) that lays our outline best on KOTOR's, and the mean depth gap
//! per part with and without that shift.
//!
//! Usage: r105_side_outline <label=build dir> ...   env OUT (json), CATALOG_HEADS (a few heads), PROOF=1 (prints the proof on KOTOR),
//! KOTOR_CACHE (another file for KOTOR's profiles and marks, which are computed and written when the file is missing).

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

const PARTS: [&str; 6] = ["forehead", "brow and top of the nose", "nose", "mouth", "chin", "front of the neck"];
const PLACE_MM: f64 = 3.0;
const BAND: f64 = 2.5;

type Parts = BTreeMap<String, (f64, f64)>;
type Gaps = BTreeMap<String, Option<f64>>;

/// The heights of the profile, every 0.5 mm from 200 mm under the eyes up to (not including) 120 mm over them.
fn heights() -> Vec<f64> {
    (0..640).map(|i| -200.0 + i as f64 * 0.5).collect()
}

/// The middle profile of a mesh as a depth per height (NaN where there is no skin): the front-most skin at each height, over a band BAND mm
/// each side of the middle, read on points sampled over the triangles about 0.3 mm apart.
fn profile(v: &[V3], f: &[[usize; 3]], dx: f64, top: f64, bottom: f64, zmin: f64) -> Vec<f64> {
    let n = ((top - bottom) / 0.5).ceil() as usize;
    let mut z = vec![f64::NAN; n];
    let v: Vec<V3> = v.iter().map(|p| [p[0] - dx, p[1], p[2]]).collect();
    for t in f {
        let (a, b, c) = (v[t[0]], v[t[1]], v[t[2]]);
        let near = a[0].abs().min(b[0].abs()).min(c[0].abs()) < BAND + 10.0 && a[2].max(b[2]).max(c[2]) > zmin;
        if !near {
            continue;
        }
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cross = [ab[1] * ac[2] - ab[2] * ac[1], ab[2] * ac[0] - ab[0] * ac[2], ab[0] * ac[1] - ab[1] * ac[0]];
        let area = npy::norm3(cross);
        let k = ((area / 2.0).sqrt() / 0.3).ceil() as usize + 1;
        let kf = k as f64;
        for w in 0..=k {
            let wf = w as f64 / kf;
            for u in 0..=(k - w) {
                let uf = u as f64 / kf;
                let p = [0, 1, 2].map(|i| (a[i] + uf * ab[i]) + wf * ac[i]);
                if p[0].abs() < BAND && p[2] > zmin {
                    let i = ((p[1] - bottom) / 0.5).round_ties_even();
                    if i >= 0.0 && (i as usize) < n {
                        let slot = &mut z[i as usize];
                        *slot = slot.max(p[2]);
                    }
                }
            }
        }
    }
    z
}

fn prof(v: &[V3], f: &[[usize; 3]], dx: f64) -> Vec<f64> {
    profile(v, f, dx, 120.0, -200.0, -120.0)
}

type Landmarks = BTreeMap<String, Option<V3>>;

fn landmark_height(l: &Landmarks, name: &str) -> Option<f64> {
    l.get(name).copied().flatten().map(|p| p[1])
}

/// The heights of the parts, cut at KOTOR's own landmarks.
fn parts(l: &Landmarks, ys: &[f64], zk: &[f64]) -> Parts {
    let g = |n: &str| landmark_height(l, n);
    let eyes = g("eyes").expect("landmark eyes");
    let lip = g("lip line").expect("landmark lip line");
    let brow = g("brow").unwrap_or(eyes + 18.0);
    let nb = g("nose base").expect("landmark nose base");
    let cb = g("chin bottom").unwrap_or(lip - 45.0);
    let fold = g("chin fold").unwrap_or(lip - 12.0);
    let low = ys.iter().zip(zk).filter(|(_, z)| !z.is_nan()).map(|(y, _)| *y).fold(f64::INFINITY, f64::min);
    [
        ("forehead", (brow + 5.0, brow + 45.0)),
        ("brow and top of the nose", (eyes, brow + 5.0)),
        ("nose", (nb, eyes)),
        ("mouth", (fold, nb)),
        ("chin", (cb, fold)),
        ("front of the neck", (low + 5.0, cb - 8.0)),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect()
}

/// Our profile moved up by dy mm, read at the same heights.
fn shifted(z: &[f64], dy: f64) -> Vec<f64> {
    let k = (dy / 0.5).round_ties_even() as i64;
    let n = z.len() as i64;
    let mut out = vec![f64::NAN; z.len()];
    for i in 0..n {
        let j = i - k;
        if (0..n).contains(&j) {
            out[i as usize] = z[j as usize];
        }
    }
    out
}

/// The (gap, up, forward) shift that lays zo best on zk between heights lo and hi, and the gap left. The gap is infinite when no shift reads.
fn place(ys: &[f64], zk: &[f64], zo: &[f64], lo: f64, hi: f64) -> (f64, f64, f64) {
    let m: Vec<bool> = ys.iter().map(|&y| y >= lo && y <= hi).collect();
    let msum = m.iter().filter(|&&b| b).count();
    let mut best = (f64::INFINITY, 0.0, 0.0);
    for s in 0..81 {
        let dy = -20.0 + s as f64 * 0.5;
        let sh = shifted(zo, dy);
        let d: Vec<f64> = (0..ys.len()).filter(|&i| m[i]).map(|i| zk[i] - sh[i]).filter(|x| !x.is_nan()).collect();
        if (d.len() as f64) < 0.6 * msum as f64 || d.is_empty() {
            continue;
        }
        let dz = npy::median(&d);
        let dev: Vec<f64> = d.iter().map(|x| (x - dz).abs()).collect();
        let gap = npy::mean(&dev);
        if gap < best.0 {
            best = (gap, dy, dz);
        }
    }
    best
}

/// The mean depth gap per part after moving zo up by dy and forward by dz, None where fewer than six heights read.
fn gaps(ys: &[f64], zk: &[f64], zo: &[f64], p: &Parts, dy: f64, dz: f64) -> Gaps {
    let z2: Vec<f64> = shifted(zo, dy).into_iter().map(|x| x + dz).collect();
    p.iter()
        .map(|(n, &(lo, hi))| {
            let d: Vec<f64> = (0..ys.len())
                .filter(|&i| ys[i] >= lo && ys[i] <= hi && !zk[i].is_nan() && !z2[i].is_nan())
                .map(|i| (zk[i] - z2[i]).abs())
                .collect();
            (n.clone(), (d.len() >= 6).then(|| npy::mean(&d)))
        })
        .collect()
}

/// KOTOR's profile of one head with its parts, landmarks and noise, and (once all heads are read) its nearest other head and its marks.
struct Kotor {
    z: Vec<f64>,
    parts: Parts,
    l: Value,
    lm: Landmarks,
    noise: Gaps,
    pairs: BTreeMap<String, Vec<Option<f64>>>,
    nearest: String,
    nearest_shift: [f64; 2],
    raw: Gaps,
    mark: Gaps,
}

fn landmarks_of(l: &Value) -> Landmarks {
    l.as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_array().map(|a| [a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a[2].as_f64().unwrap()]))).collect()
}

fn gaps_of(v: &Value) -> Gaps {
    v.as_object().unwrap().iter().map(|(k, x)| (k.clone(), x.as_f64())).collect()
}

fn gaps_json(g: &Gaps) -> Value {
    Value::Object(g.iter().map(|(k, v)| (k.clone(), num(*v))).collect())
}

impl Kotor {
    fn from_json(v: &Value) -> Kotor {
        Kotor {
            z: v["z"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect(),
            parts: v["parts"].as_object().unwrap().iter().map(|(k, p)| (k.clone(), (p[0].as_f64().unwrap(), p[1].as_f64().unwrap()))).collect(),
            l: v["L"].clone(),
            lm: landmarks_of(&v["L"]),
            noise: gaps_of(&v["noise"]),
            pairs: v["pairs"].as_object().unwrap().iter().map(|(k, l)| (k.clone(), l.as_array().unwrap().iter().map(|x| x.as_f64()).collect())).collect(),
            nearest: v["nearest"].as_str().unwrap().to_string(),
            nearest_shift: [v["nearest shift"][0].as_f64().unwrap(), v["nearest shift"][1].as_f64().unwrap()],
            raw: gaps_of(&v["raw"]),
            mark: gaps_of(&v["mark"]),
        }
    }

    fn to_json(&self) -> Value {
        json!({
            "z": self.z.iter().map(|&x| num(Some(x))).collect::<Vec<_>>(),
            "parts": self.parts.iter().map(|(k, p)| (k.clone(), json!([p.0, p.1]))).collect::<serde_json::Map<_, _>>(),
            "L": self.l,
            "noise": gaps_json(&self.noise),
            "pairs": self.pairs.iter().map(|(k, l)| (k.clone(), Value::Array(l.iter().map(|x| num(*x)).collect()))).collect::<serde_json::Map<_, _>>(),
            "nearest": self.nearest,
            "nearest shift": self.nearest_shift,
            "raw": gaps_json(&self.raw),
            "mark": gaps_json(&self.mark),
        })
    }

    /// The height range of the face's place: from the chin's bottom (or 45 mm under the lip line) to the eyes.
    fn place_range(&self) -> (f64, f64) {
        place_range(&self.lm)
    }
}

fn place_range(l: &Landmarks) -> (f64, f64) {
    let lo = landmark_height(l, "chin bottom").unwrap_or_else(|| landmark_height(l, "lip line").unwrap() - 45.0);
    (lo, landmark_height(l, "eyes").unwrap())
}

/// KOTOR's profiles and nearest-head marks, from the cache file or, when it does not exist, computed from KOTOR's meshes and written.
fn kotor_side(f: &Frame) -> Vec<(String, Kotor)> {
    let path = data::cache_path("side_outline_kotor.json");
    let all: Vec<String> = head_readings::io::json(&data::web_dir().join("heads.json")).as_array().unwrap().iter().map(|h| h["name"].as_str().unwrap().to_string()).collect();
    if let Some(cached) = data::read_cache(&path) {
        let obj = cached.as_object().unwrap();
        return obj.iter().map(|(h, v)| (h.clone(), Kotor::from_json(v))).collect();
    }
    let ys = heights();
    let mut ks: Vec<(String, Kotor)> = npy::par_map(&all, |h| {
        let (kv, kf) = data::kotor_mesh(f, h);
        let cat = data::catalog_dir().join("_kotor").join(format!("{h}.json"));
        let lj = head_readings::io::json(&cat);
        let zk = prof(&kv, &kf, 0.0);
        let za = prof(&kv, &kf, 1.5);
        let zb = prof(&kv, &kf, -1.5);
        let lm = landmarks_of(&lj["mm"]);
        let mut p = parts(&lm, &ys, &zk);
        let bald = match &lj["bald"] {
            Value::Null | Value::Bool(false) => false,
            Value::Object(o) => !o.is_empty(),
            Value::Array(a) => !a.is_empty(),
            _ => true,
        };
        if bald {
            p.remove("forehead");
        }
        let noise = gaps(&ys, &za, &zb, &p, 0.0, 0.0);
        eprintln!("profile {h}");
        (h.clone(), Kotor { z: zk, parts: p, l: lj["mm"].clone(), lm, noise, pairs: BTreeMap::new(), nearest: String::new(), nearest_shift: [0.0; 2], raw: Gaps::new(), mark: Gaps::new() })
    });
    let zs: Vec<Vec<f64>> = ks.iter().map(|(_, k)| k.z.clone()).collect();
    let done = npy::par_map(&(0..ks.len()).collect::<Vec<_>>(), |&i| {
        let k = &ks[i].1;
        let (lo, hi) = k.place_range();
        let mut best: Option<(f64, usize, f64, f64)> = None;
        let mut pairs: BTreeMap<String, Vec<Option<f64>>> = BTreeMap::new();
        for o in 0..ks.len() {
            if o == i {
                continue;
            }
            let (gap, dy, dz) = place(&ys, &zs[i], &zs[o], lo - 40.0, hi + 40.0);
            for (n, x) in gaps(&ys, &zs[i], &zs[o], &k.parts, dy, dz) {
                pairs.entry(n).or_default().push(x);
            }
            if best.is_none_or(|b| gap < b.0) {
                best = Some((gap, o, dy, dz));
            }
        }
        let (_, o, dy, dz) = best.expect("at least two heads");
        let raw = gaps(&ys, &zs[i], &zs[o], &k.parts, dy, dz);
        let mark: Gaps = raw.iter().map(|(n, g)| (n.clone(), g.map(|g| g.max(1.0)))).collect();
        (pairs, ks[o].0.clone(), [dy, dz], raw, mark)
    });
    for ((_, k), (pairs, nearest, shift, raw, mark)) in ks.iter_mut().zip(done) {
        k.pairs = pairs;
        k.nearest = nearest;
        k.nearest_shift = shift;
        k.raw = raw;
        k.mark = mark;
    }
    let json = Value::Object(ks.iter().map(|(h, k)| (h.clone(), k.to_json())).collect());
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    std::fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
    ks
}

fn median_of(v: &[f64]) -> f64 {
    npy::median(v)
}

fn main() {
    let f = Frame::load();
    let ks = kotor_side(&f);
    let ys = heights();
    let skin = data::skin_tris();
    let names = data::heads();
    let k_of = |h: &str| &ks.iter().find(|(n, _)| n == h).unwrap_or_else(|| panic!("{h} is not in KOTOR's cache")).1;
    let proof = std::env::var("PROOF").is_ok_and(|s| !s.is_empty());
    if proof {
        println!("KOTOR's own noise (one side of the middle against the other) and the mark (nearest other KOTOR head), median mm per part:");
        for n in PARTS {
            let nz: Vec<f64> = names.iter().filter_map(|h| k_of(h).noise.get(n).copied().flatten()).collect();
            let mk: Vec<f64> = names.iter().filter_map(|h| k_of(h).mark.get(n).copied().flatten()).collect();
            println!("  {:<26} noise {:.2}   mark {:.2}", n, median_of(&nz), median_of(&mk));
        }
    }
    let all_pairs: BTreeMap<String, Vec<Option<f64>>> = PARTS
        .iter()
        .map(|&n| (n.to_string(), ks.iter().flat_map(|(_, k)| k.pairs.get(n).cloned().unwrap_or_else(Vec::new)).collect()))
        .collect();
    let br = marks::broken_marks(&all_pairs);
    // The place's broken mark is 5 mm (the skull work's rule). KOTOR's spread does not fit here: the shift between two different KOTOR heads is
    // 6.5 mm up or down at its 90th percentile, which would pass male A6's face sitting 6 mm low in viewer 2.
    let (br_up, br_fw) = (5.0, 5.0);
    if proof {
        let each: Vec<String> = PARTS.iter().filter_map(|n| br[*n].filter(|&b| b != 0.0).map(|b| format!("{n} {b:.2} mm"))).collect();
        println!("broken marks: face up or down {br_up:.1} mm, back or forward {br_fw:.1} mm; {}", each.join(", "));
    }
    let mut out = serde_json::Map::new();
    out.insert("kotor_mark".into(), Value::Object(names.iter().map(|h| (h.clone(), gaps_json(&k_of(h).mark))).collect()));
    let mut bm: serde_json::Map<String, Value> = br.iter().map(|(k, v)| (k.clone(), num(*v))).collect();
    bm.insert("face up or down".into(), json!(br_up));
    bm.insert("face back or forward".into(), json!(br_fw));
    out.insert("broken_mark".into(), Value::Object(bm));
    for arg in std::env::args().skip(1) {
        let (lab, d) = arg.split_once('=').expect("label=build dir");
        let dir = PathBuf::from(d);
        let mut rows: Vec<(&str, Row)> = Vec::new();
        let mut extra: Vec<(f64, f64, f64, Gaps, Gaps)> = Vec::new();
        let ours: Vec<Vec<f64>> = npy::par_map(&names, |h| prof(&data::read_dir(&f, &dir, h), &skin, 0.0));
        for (hi, h) in names.iter().enumerate() {
            let k = k_of(h);
            let (lo, hi_) = k.place_range();
            let zo = &ours[hi];
            let (gap, dy, dz) = place(&ys, &k.z, zo, lo, hi_);
            let in_place = gaps(&ys, &k.z, zo, &k.parts, 0.0, 0.0);
            let shape = gaps(&ys, &k.z, zo, &k.parts, dy, dz);
            let mut why = Vec::new();
            if dy.abs() > PLACE_MM {
                why.push(format!("face {:.1} mm {}", dy.abs(), if dy > 0.0 { "lower" } else { "higher" }));
            }
            if dz.abs() > PLACE_MM {
                why.push(format!("face {:.1} mm {}", dz.abs(), if dz > 0.0 { "further back" } else { "further forward" }));
            }
            for n in PARTS {
                if let (Some(g), Some(m)) = (shape.get(n).copied().flatten(), k.mark.get(n).copied().flatten())
                    && g > m {
                        why.push(format!("{n} {g:.1} mm (mark {m:.1})"));
                    }
            }
            let mut bad = Vec::new();
            if dy.abs() > br_up {
                bad.push(format!("face {:.1} mm {} (broken mark {br_up:.1})", dy.abs(), if dy > 0.0 { "lower" } else { "higher" }));
            }
            if dz.abs() > br_fw {
                bad.push(format!("face {:.1} mm {} (broken mark {br_fw:.1})", dz.abs(), if dz > 0.0 { "further back" } else { "further forward" }));
            }
            for n in PARTS {
                if let (Some(g), Some(b)) = (shape.get(n).copied().flatten(), br.get(n).copied().flatten())
                    && b != 0.0 && g > b {
                        bad.push(format!("{n} {g:.1} mm (broken mark {b:.1})"));
                    }
            }
            extra.push((-dy, -dz, gap, in_place, shape.clone()));
            rows.push((h.as_str(), Row { vals: shape, flags: why, broken: bad }));
        }
        let keys: Vec<String> = PARTS.iter().map(|s| s.to_string()).collect();
        let row_refs: Vec<(&str, &Row)> = rows.iter().map(|(h, r)| (*h, r)).collect();
        let mut summary = marks::summary(&row_refs, &keys, |k| k.to_string());
        let ups: Vec<f64> = extra.iter().map(|e| e.0).collect();
        let fws: Vec<f64> = extra.iter().map(|e| e.1).collect();
        let abs_up: Vec<f64> = ups.iter().map(|x| x.abs()).collect();
        summary.insert("face".into(), marks::summary_entry(&row_refs, "face", Some(median_of(&abs_up))));
        let mut lab_rows = serde_json::Map::new();
        for ((h, r), e) in rows.iter().zip(&extra) {
            let (_, flags, broken) = marks::row_json(r);
            lab_rows.insert(
                h.to_string(),
                json!({"up": e.0, "forward": e.1, "place gap": num(Some(e.2)), "in place": gaps_json(&e.3), "shape": gaps_json(&e.4), "flags": flags, "broken": broken}),
            );
        }
        out.insert(lab.to_string(), Value::Object(lab_rows));
        out.insert(format!("{lab}/summary"), Value::Object(summary.into_iter().collect()));
        let fmin = |v: &[f64]| v.iter().copied().fold(f64::INFINITY, f64::min);
        let fmax = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        println!(
            "{lab}: face up {:+.1} mm (from {:+.1} to {:+.1}), forward {:+.1} mm (from {:+.1} to {:+.1}), medians",
            median_of(&ups),
            fmin(&ups),
            fmax(&ups),
            median_of(&fws),
            fmin(&fws),
            fmax(&fws)
        );
        for n in PARTS {
            let v: Vec<f64> = rows.iter().filter_map(|(_, r)| r.vals.get(n).copied().flatten()).collect();
            let over = rows.iter().filter(|(_, r)| r.flags.iter().any(|w| w.starts_with(&format!("{n} ")))).count();
            println!("  {:<26} shape gap median {:.2} mm, {over} heads over their mark", n, median_of(&v));
        }
        marks::report(&row_refs);
    }
    if let Ok(path) = std::env::var("OUT")
        && !path.is_empty() {
            std::fs::write(path, serde_json::to_vec(&Value::Object(out)).unwrap()).unwrap();
        }
}
