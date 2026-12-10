//! Reading 125, the bend of the lower cheek from the front: hollow or bulging. It gives the same numbers as `compare_catalog/gaps/cheek_bend.py`.
//!
//! The front outline per side is the widest reach at each height every 1 mm, sampled every 1 mm in the world's orientation, over the skin in
//! front of the ear's centre (and, at the ear's heights, 30 mm or more in front of it). Both heads are read without ears. The stretch is found
//! on KOTOR's outline of the head, and our head is read over the same heights. It runs from the cheekbone (the widest point between 5 and 45 mm
//! under the eyes) down to the jaw's corner (where the outline bends most toward the middle between 15 mm under the line between the lips and
//! 5 mm over the chin's bottom). The bend is the signed distance of the outline from the straight chord between those two points, square to
//! the chord, as a share of the chord's length. Positive bulges outward and negative is hollow. "sag" is its mean over the stretch, "peak" its
//! largest value by size, and "at" where along the stretch the peak sits (0 at the cheekbone, 1 at the jaw's corner). The same stretch is also
//! given from three quarters, for the report only.
//!
//! A side is flagged when its sag has the other sign than its KOTOR head's on the same side while KOTOR's sag is beyond KOTOR's own left-right
//! noise (the median), or when the sag gap is over KOTOR's 90th percentile of that noise.
//!
//! Usage: `r125_cheek_bend <label=build dir> ...`, with the env `OUT` (json) and `PROOF=1`.
//! KOTOR's bends are cached in `<catalog>/_kotor/cheek_bend_kotor.json`.

#[path = "../cheeks_common/mod.rs"]
mod common;

use common::*;
use serde_json::Value;
use std::path::Path;

const NY: usize = 141;
const Y0: f64 = -130.0;
const EAR_BELOW: f64 = 38.0;
const SIDES: [&str; 2] = ["left", "right"];

fn y_at(i: usize) -> f64 {
    Y0 + i as f64
}

struct Landmarks {
    eyes: f64,
    line: f64,
    chin_bottom: f64,
    ear_z: f64,
    ear_y: f64,
}

fn landmarks(h: &str) -> Landmarks {
    let line = landmark(h, "lip line").expect("lip line")[1];
    Landmarks {
        eyes: landmark(h, "eyes").expect("eyes")[1],
        line,
        chin_bottom: landmark(h, "chin bottom").map_or(line - 45.0, |c| c[1]),
        ear_z: landmark(h, "ear").expect("ear")[2],
        ear_y: landmark(h, "ear").expect("ear")[1],
    }
}

/// Per side, the outline's reach at each height: straight from the front, or from a camera turned `yaw` degrees toward that side, where the
/// reach is measured across the picture toward the far cheek.
fn outline(p: &[P3], l: &Landmarks, yaw: f64) -> [Vec<f64>; 2] {
    // at the ear's heights the outline stops 30 mm in front of the ear's centre, so the ear's root does not stand in for the cheekbone;
    // under the ear's bottom it reaches the ear's centre, where the jaw's corner lies
    let q: Vec<&P3> = p.iter().filter(|q| q[2] > l.ear_z + 30.0 || (q[1] < l.ear_y - EAR_BELOW && q[2] > l.ear_z)).collect();
    let mut out = [vec![f64::NEG_INFINITY; NY], vec![f64::NEG_INFINITY; NY]];
    for (s, sg) in [1.0, -1.0].into_iter().enumerate() {
        let a = yaw.to_radians() * -sg;
        for q in &q {
            let k = (q[1] - Y0).round_ties_even();
            if !(k >= 0.0 && k < NY as f64) {
                continue;
            }
            let x = if yaw != 0.0 { q[0] * a.cos() + q[2] * a.sin() } else { q[0] };
            let k = k as usize;
            out[s][k] = out[s][k].max(sg * x);
        }
        for r in &mut out[s] {
            if !r.is_finite() {
                *r = f64::NAN;
            }
        }
    }
    out
}

/// The cheekbone's widest point and the jaw's corner on one side's outline: two indices of the heights.
fn stretch(w: &[f64], l: &Landmarks) -> Option<(usize, usize)> {
    let cand: Vec<usize> = (0..NY).filter(|&i| y_at(i) <= l.eyes - 5.0 && y_at(i) >= l.eyes - 45.0 && !w[i].is_nan()).collect();
    let mut i0 = *cand.first()?;
    for &i in &cand {
        if w[i] > w[i0] {
            i0 = i;
        }
    }
    let mut best: Option<(f64, usize)> = None;
    for i in 8..NY - 8 {
        let y = y_at(i);
        if !(l.chin_bottom + 5.0 <= y && y <= l.line - 15.0) || w[i - 8].is_nan() || w[i].is_nan() || w[i + 8].is_nan() {
            continue;
        }
        let bend = (w[i] - w[i - 8]) / 8.0 - (w[i + 8] - w[i]) / 8.0;
        if best.is_none_or(|b| bend > b.0) {
            best = Some((bend, i));
        }
    }
    Some((i0, best?.1))
}

struct Bend {
    sag: f64,
    peak: f64,
    at: f64,
    cheekbone: [f64; 2],
    jaw_corner: [f64; 2],
}

/// The outline's signed distance from the chord between heights `i1` (low) and `i0` (high), as a share of the chord's length.
fn bend(w: &[f64], i0: usize, i1: usize) -> Option<Bend> {
    if i1 > i0 {
        return None;
    }
    let (p0, p1) = ([w[i0], y_at(i0)], [w[i1], y_at(i1)]);
    let c = [p0[0] - p1[0], p0[1] - p1[1]];
    let len = (c[0] * c[0] + c[1] * c[1]).sqrt();
    let mut n = [c[1] / len, -c[0] / len];
    if n[0] < 0.0 {
        n = [-n[0], -n[1]];
    }
    let m = i0 - i1 + 1;
    let (mut d, mut t) = (Vec::new(), Vec::new());
    for (j, i) in (i1..=i0).enumerate() {
        if w[i].is_nan() {
            continue;
        }
        d.push(((w[i] - p1[0]) * n[0] + (y_at(i) - p1[1]) * n[1]) / len);
        t.push(if j == m - 1 { 1.0 } else { j as f64 * (1.0 / (m - 1) as f64) });
    }
    if d.len() < 5 {
        return None;
    }
    t.reverse();
    let mut k = 0;
    for (j, x) in d.iter().enumerate() {
        if x.abs() > d[k].abs() {
            k = j;
        }
    }
    Some(Bend { sag: mean(&d), peak: d[k], at: t[k], cheekbone: p0, jaw_corner: p1 })
}

/// One side's reading: its bend from the front, the heights of its stretch, and its bend from three quarters over the same heights.
struct Side {
    bend: Bend,
    i: (usize, usize),
    three: Option<Bend>,
}

fn bend_json(b: &Bend) -> Vec<(&'static str, J)> {
    vec![
        ("sag", J::Num(b.sag)),
        ("peak", J::Num(b.peak)),
        ("at", J::Num(b.at)),
        ("cheekbone", J::nums(&b.cheekbone)),
        ("jaw corner", J::nums(&b.jaw_corner)),
    ]
}

fn side_json(s: &Option<Side>) -> J {
    let Some(s) = s else { return J::Null };
    let mut items = bend_json(&s.bend);
    items.push(("i", J::Arr(vec![J::Int(s.i.0 as i64), J::Int(s.i.1 as i64)])));
    items.push(("three quarters", s.three.as_ref().map_or(J::Null, |t| J::obj(bend_json(t)))));
    J::obj(items)
}

fn parse_bend(v: &Value) -> Bend {
    let pair = |k: &str| [v[k][0].as_f64().unwrap(), v[k][1].as_f64().unwrap()];
    Bend { sag: v["sag"].as_f64().unwrap(), peak: v["peak"].as_f64().unwrap(), at: v["at"].as_f64().unwrap(), cheekbone: pair("cheekbone"), jaw_corner: pair("jaw corner") }
}

fn parse_side(v: &Value) -> Option<Side> {
    if v.is_null() {
        return None;
    }
    let i = (v["i"][0].as_u64().unwrap() as usize, v["i"][1].as_u64().unwrap() as usize);
    Some(Side { bend: parse_bend(v), i, three: (!v["three quarters"].is_null()).then(|| parse_bend(&v["three quarters"])) })
}

/// The bend per side from the front, and from three quarters at the same heights. `reference` is KOTOR's reading of the head, whose
/// stretch (cheekbone and jaw corner heights) is used, so both heads are read over the same anatomy.
struct Reading {
    sides: [Option<Side>; 2],
    outline: [Vec<f64>; 2],
}

fn read(p: &[P3], h: &str, reference: Option<&[Option<Side>; 2]>) -> Reading {
    let l = landmarks(h);
    let o = outline(p, &l, 0.0);
    let t = outline(p, &l, 45.0);
    let sides = std::array::from_fn(|s| {
        let st = reference.and_then(|r| r[s].as_ref()).map(|b| b.i).or_else(|| stretch(&o[s], &l))?;
        let b = bend(&o[s], st.0, st.1)?;
        Some(Side { bend: b, i: st, three: bend(&t[s], st.0, st.1) })
    });
    Reading { sides, outline: o }
}

/// Our points or KOTOR's, sampled every 1 mm in the world's orientation.
fn points(shared: &Shared, v: &[P3], t: &Tris) -> Vec<P3> {
    sample(v, t, 1.0).into_iter().map(|p| shared.frame.world(p)).collect()
}

struct KotorSide {
    sides: Vec<[Option<Side>; 2]>,
    json: J,
    noise_median: f64,
    noise_p90: f64,
}

fn kotor_side(shared: &Shared, names: &[String]) -> KotorSide {
    let f = catalog_dir().join("_kotor/cheek_bend_kotor.json");
    if f.exists() {
        let d = json_lenient(&f);
        let sides = names.iter().map(|h| [parse_side(&d["bends"][h]["left"]), parse_side(&d["bends"][h]["right"])]).collect();
        return KotorSide { sides, json: J::from_value(&d["bends"]), noise_median: d["noise median"].as_f64().unwrap(), noise_p90: d["noise p90"].as_f64().unwrap() };
    }
    let t = shared.visible(&shared.hidden);
    let k: Vec<Reading> = par_map(names.len(), |i| {
        let (r, _) = shared.bald(&names[i]).unwrap_or_else(|| panic!("{} has no bald reference", names[i]));
        read(&points(shared, &r, &t), &names[i], None)
    });
    let noise: Vec<f64> = k.iter().filter_map(|r| Some((r.sides[0].as_ref()?.bend.sag - r.sides[1].as_ref()?.bend.sag).abs())).collect();
    let json = J::Obj(
        names
            .iter()
            .zip(&k)
            .map(|(h, r)| {
                (h.clone(), J::obj(vec![("left", side_json(&r.sides[0])), ("right", side_json(&r.sides[1])), ("outline", J::obj(vec![("left", J::nums_nan_null(&r.outline[0])), ("right", J::nums_nan_null(&r.outline[1]))]))]))
            })
            .collect(),
    );
    let ks = KotorSide { sides: Vec::new(), json, noise_median: median(&noise), noise_p90: percentile(&noise, 90.0) };
    let mut file = String::from("{\"bends\": ");
    ks.json.write(&mut file);
    file += &format!(", \"noise median\": {}, \"noise p90\": {}}}", py_repr(ks.noise_median), py_repr(ks.noise_p90));
    std::fs::write(&f, file).unwrap();
    let sides = k.into_iter().map(|r| r.sides).collect();
    KotorSide { sides, ..ks }
}

fn sign(x: f64) -> i32 {
    if x > 0.0 { 1 } else if x < 0.0 { -1 } else { 0 }
}

fn shape(x: f64) -> &'static str {
    if x > 0.0 { "bulging" } else { "hollow" }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let names = heads();
    let shared = Shared::load();
    let k = kotor_side(&shared, &names);
    let (nm, n90) = (k.noise_median, k.noise_p90);
    if std::env::var("PROOF").is_ok_and(|v| !v.is_empty()) {
        let both: Vec<&[Option<Side>; 2]> = k.sides.iter().filter(|s| s[0].is_some() && s[1].is_some()).collect();
        let sag = |s: &Option<Side>| s.as_ref().unwrap().bend.sag;
        let same = both.iter().filter(|s| sign(sag(&s[0])) == sign(sag(&s[1]))).count();
        let firm: Vec<_> = both.iter().filter(|s| sag(&s[0]).abs() > nm && sag(&s[1]).abs() > nm).collect();
        let same_firm = firm.iter().filter(|s| sign(sag(&s[0])) == sign(sag(&s[1]))).count();
        let sags: Vec<f64> = both.iter().flat_map(|s| [sag(&s[0]), sag(&s[1])]).collect();
        println!(
            "KOTOR: sag median {}, from {} to {}; hollow on {} of {} sides",
            signed(median(&sags), 4),
            signed(sags.iter().copied().fold(f64::INFINITY, f64::min), 4),
            signed(sags.iter().copied().fold(f64::NEG_INFINITY, f64::max), 4),
            sags.iter().filter(|&&x| x < 0.0).count(),
            sags.len()
        );
        println!(
            "KOTOR left against right: same sign on {same} of {} heads, {same_firm} of {} where both sides are beyond the noise; |left - right| median {}, 90th percentile {}",
            both.len(),
            firm.len(),
            fixed(nm, 4),
            fixed(n90, 4)
        );
    }
    let mut out = vec![("kotor".to_string(), k.json), ("noise median".to_string(), J::Num(nm)), ("noise p90".to_string(), J::Num(n90))];
    let ks = k.sides;
    for (lab, dir) in sources(&args) {
        let hid = shared.hidden_without_flaps();
        let t = shared.visible(&hid);
        let o: Vec<Reading> = par_map(names.len(), |i| read(&points(&shared, &shared.build(&dir, &names[i]), &t), &names[i], Some(&ks[i])));
        let mut flags: Vec<(String, Vec<String>)> = Vec::new();
        let mut rows = Vec::new();
        for (i, h) in names.iter().enumerate() {
            let mut why = Vec::new();
            for s in 0..2 {
                let (Some(os), Some(kk)) = (&o[i].sides[s], &ks[i][s]) else { continue };
                let (so, sk) = (os.bend.sag, kk.bend.sag);
                if sign(so) != sign(sk) && sk.abs() > nm {
                    why.push(format!("{} cheek {} ({}) where KOTOR's is {} ({})", SIDES[s], shape(so), signed(so, 3), shape(sk), signed(sk, 3)));
                } else if (so - sk).abs() > n90 {
                    why.push(format!("{} cheek sag {} against KOTOR's {} (mark {})", SIDES[s], signed(so, 3), signed(sk, 3), fixed(n90, 3)));
                }
            }
            if !why.is_empty() {
                flags.push((h.clone(), why.clone()));
            }
            rows.push(why);
        }
        let head_json = J::Obj(
            names
                .iter()
                .zip(&rows)
                .enumerate()
                .map(|(i, (h, why))| (h.clone(), J::obj(vec![("flags", J::strs(why)), ("broken", J::strs(why)), ("left", side_json(&o[i].sides[0])), ("right", side_json(&o[i].sides[1]))])))
                .collect(),
        );
        let sags: Vec<f64> = o.iter().flat_map(|r| r.sides.iter().flatten().map(|s| s.bend.sag)).collect();
        println!("{lab}: sag median {}; bulging on {} of {} sides", signed(median(&sags), 4), sags.iter().filter(|&&x| x > 0.0).count(), sags.len());
        println!("  {} heads flagged: {}", flags.len(), flags.iter().map(|(h, w)| format!("{h} ({})", w.join(", "))).collect::<Vec<_>>().join("; "));
        out.push((lab.clone(), head_json));
        out.push((format!("{lab}/flags"), J::Obj(flags.iter().map(|(h, w)| (h.clone(), J::strs(w))).collect())));
    }
    if let Some(path) = std::env::var("OUT").ok().filter(|p| !p.is_empty()) {
        J::Obj(out).save(Path::new(&path));
    }
}
