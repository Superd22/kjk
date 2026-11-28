//! Reading 109, the neck from the side: how much thicker or thinner our neck is than KOTOR's seen from the side. It gives the same numbers as
//! `compare_catalog/gaps/jaw_neck.py`.
//!
//! Both heads are read without ears: KOTOR's reference with the ear area closed (or its bald reference), and our build with the ear flaps hidden.
//! The skin is sampled every 1 mm in the world's orientation. At 100 and 110 mm under the eyes, the depth of the neck is the distance from the
//! front-most skin (in front of 40 mm behind the eyes) to the back-most (behind 60 mm behind the eyes) within 5 mm of the middle. A head is
//! flagged when the mean depth gap from its KOTOR head is over the gap from that KOTOR head to its nearest other KOTOR head (at least 1 mm).
//! The reading also gives the outline from the front, the jaw's corner and the neck from the front, which are printed and not flagged.
//!
//! Usage: `r109_jaw_neck <label=build dir> ...`, with the env `OUT` (json), `PROOF=1` and `CORNER=1`.
//! KOTOR's outlines and marks are cached in `<catalog>/_kotor/jaw_neck_kotor.json`.

#[path = "../cheeks_common/mod.rs"]
mod common;

use common::*;
use serde_json::Value;
use std::path::Path;

const NY: usize = 126;
const Y0: f64 = -125.0;
const NECK_YS: [f64; 2] = [-100.0, -110.0];
const PLACE_MM: f64 = 3.0;
const PARTS: [&str; 3] = ["jaw from the front", "neck from the front", "neck from the side"];

fn ys() -> Vec<f64> {
    (0..NY).map(|i| Y0 + i as f64).collect()
}

#[derive(Clone)]
struct Outline {
    left: Vec<f64>,
    right: Vec<f64>,
    depth: [Option<f64>; 2],
}

#[derive(Clone, Copy)]
struct Corner {
    height: f64,
    width: f64,
    angle: f64,
}

fn read(shared: &Shared, v: &[P3], t: &Tris) -> Outline {
    let pts: Vec<P3> = sample(v, t, 1.0).into_iter().map(|p| shared.frame.world(p)).collect();
    let (mut left, mut right) = (vec![f64::NAN; NY], vec![f64::NAN; NY]);
    for p in &pts {
        let k = (p[1] - Y0).round_ties_even();
        if k >= 0.0 && k < NY as f64 {
            let k = k as usize;
            left[k] = left[k].max(p[0]);
            right[k] = right[k].max(-p[0]);
        }
    }
    let mut depth = [None, None];
    for (slot, &y) in NECK_YS.iter().enumerate() {
        let (mut front, mut back) = ((0usize, f64::NEG_INFINITY), (0usize, f64::INFINITY));
        for p in &pts {
            if (p[1] - y).abs() <= 1.0 && p[0].abs() < 5.0 {
                if p[2] > -40.0 {
                    front = (front.0 + 1, front.1.max(p[2]));
                }
                if p[2] < -60.0 {
                    back = (back.0 + 1, back.1.min(p[2]));
                }
            }
        }
        if front.0 > 3 && back.0 > 3 {
            depth[slot] = Some(front.1 - back.1);
        }
    }
    Outline { left, right, depth }
}

/// The jaw's corner on a half-width outline: its height, its half-width and the angle there (degrees).
fn corner(w: &[f64]) -> Option<Corner> {
    let y = ys();
    let mut best: Option<(f64, f64, f64, f64)> = None;
    for i in 0..NY {
        if !(-117.0 <= y[i] && y[i] <= -60.0) || i < 8 || i + 8 >= NY {
            continue;
        }
        let (a, b, c) = (w[i - 8], w[i], w[i + 8]);
        if a.is_nan() || b.is_nan() || c.is_nan() {
            continue;
        }
        let (up, down) = ((c - b) / 8.0, (b - a) / 8.0);
        let bend = down - up;
        if best.is_none_or(|x| bend > x.0) {
            best = Some((bend, y[i], b, 180.0 - (down.atan() - up.atan()).abs().to_degrees()));
        }
    }
    best.map(|b| Corner { height: b.1, width: b.2, angle: b.3 })
}

/// The mean of the two sides' reach at each height, ignoring a side that has none (`numpy.nanmean`).
fn half(o: &Outline) -> Vec<f64> {
    o.left
        .iter()
        .zip(&o.right)
        .map(|(&l, &r)| match (l.is_nan(), r.is_nan()) {
            (false, false) => (l + r) / 2.0,
            (false, true) => l,
            (true, false) => r,
            (true, true) => f64::NAN,
        })
        .collect()
}

fn mgap(a: &[f64], b: &[f64], lo: f64, hi: f64) -> Option<f64> {
    let y = ys();
    let d: Vec<f64> = (0..NY).filter(|&i| y[i] >= lo && y[i] <= hi).map(|i| (a[i] - b[i]).abs()).filter(|x| !x.is_nan()).collect();
    (d.len() >= 5).then(|| mean(&d))
}

fn dgap(a: &[Option<f64>; 2], b: &[Option<f64>; 2]) -> Option<f64> {
    let d: Vec<f64> = a.iter().zip(b).filter_map(|(x, y)| Some((x.as_ref()? - y.as_ref()?).abs())).collect();
    (!d.is_empty()).then(|| mean(&d))
}

/// The two windows of a head: the jaw's (the line between the lips down to 117 mm under the eyes) and the neck's.
fn windows(h: &str, kc: &Corner) -> ((f64, f64), (f64, f64)) {
    let line = landmark(h, "lip line").expect("lip line")[1];
    ((-117.0, line), (Y0, kc.height - 10.0))
}

struct KotorSide {
    outlines: Vec<Outline>,
    corners: Vec<Corner>,
    marks: Vec<[Option<f64>; 3]>,
    noise: Vec<[Option<f64>; 2]>,
    pairs: Vec<Option<f64>>,
    angle_mark: f64,
}

fn outline_json(o: &Outline) -> J {
    J::obj(vec![("left", J::nums(&o.left)), ("right", J::nums(&o.right)), ("depth", J::Arr(o.depth.iter().map(|&d| J::opt(d)).collect()))])
}

fn kotor_side(shared: &Shared, names: &[String]) -> KotorSide {
    let f = catalog_dir().join("_kotor/jaw_neck_kotor.json");
    if f.exists() {
        return load_cache(&f, names);
    }
    let k: Vec<Outline> = par_map(names.len(), |i| {
        let (r, _) = shared.bald(&names[i]).unwrap_or_else(|| panic!("{} has no bald reference", names[i]));
        read(shared, &r, &shared.visible(&shared.hidden))
    });
    let w: Vec<Vec<f64>> = k.iter().map(half).collect();
    let c: Vec<Corner> = w.iter().map(|w| corner(w).expect("a corner")).collect();
    let n = names.len();
    let (mut marks, mut noise, mut raw, mut pairs) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for h in 0..n {
        let (jaw, neck) = windows(&names[h], &c[h]);
        let others: Vec<usize> = (0..n).filter(|&o| o != h).collect();
        let near = |f: &dyn Fn(usize) -> Option<f64>| {
            let v: Vec<f64> = others.iter().filter_map(|&o| f(o)).collect();
            v.iter().copied().reduce(f64::min)
        };
        let g = |f: &dyn Fn(usize) -> Option<f64>| near(f).map(|m| m.max(1.0));
        raw.push(near(&|o| dgap(&k[h].depth, &k[o].depth)));
        pairs.extend(others.iter().map(|&o| dgap(&k[h].depth, &k[o].depth)));
        marks.push([g(&|o| mgap(&w[h], &w[o], jaw.0, jaw.1)), g(&|o| mgap(&w[h], &w[o], neck.0, neck.1)), g(&|o| dgap(&k[h].depth, &k[o].depth))]);
        noise.push([mgap(&k[h].left, &k[h].right, jaw.0, jaw.1), mgap(&k[h].left, &k[h].right, neck.0, neck.1)]);
    }
    let mut angs = Vec::new();
    for a in 0..n {
        for b in 0..n {
            if names[a] < names[b] {
                angs.push((c[a].angle - c[b].angle).abs());
            }
        }
    }
    let angle_mark = median(&angs).max(10.0);
    let ks = KotorSide { outlines: k, corners: c, marks, noise, pairs, angle_mark };
    let corner_json = |c: &Corner| J::obj(vec![("height", J::Num(c.height)), ("width", J::Num(c.width)), ("angle", J::Num(c.angle))]);
    let by_head = |f: &dyn Fn(usize) -> J| J::Obj(names.iter().enumerate().map(|(i, h)| (h.clone(), f(i))).collect());
    J::obj(vec![
        ("outlines", by_head(&|i| outline_json(&ks.outlines[i]))),
        ("corners", by_head(&|i| corner_json(&ks.corners[i]))),
        ("marks", by_head(&|i| J::obj(PARTS.iter().zip(&ks.marks[i]).map(|(p, m)| (*p, J::opt(*m))).collect()))),
        ("noise", by_head(&|i| J::obj(vec![(PARTS[0], J::opt(ks.noise[i][0])), (PARTS[1], J::opt(ks.noise[i][1]))]))),
        ("raw", by_head(&|i| J::obj(vec![(PARTS[2], J::opt(raw[i]))]))),
        ("pairs", J::obj(vec![(PARTS[2], J::Arr(ks.pairs.iter().map(|&p| J::opt(p)).collect()))])),
        ("angle_mark", J::Num(ks.angle_mark)),
    ])
    .save(&f);
    ks
}

fn load_cache(f: &Path, names: &[String]) -> KotorSide {
    let d = json_lenient(f);
    let get = |key: &str, h: &str| d[key][h].clone();
    let outlines = names
        .iter()
        .map(|h| {
            let o = get("outlines", h);
            let dp = o["depth"].as_array().unwrap();
            Outline { left: nan_list(&o["left"]), right: nan_list(&o["right"]), depth: [dp[0].as_f64(), dp[1].as_f64()] }
        })
        .collect();
    let corners = names.iter().map(|h| Corner { height: get("corners", h)["height"].as_f64().unwrap(), width: get("corners", h)["width"].as_f64().unwrap(), angle: get("corners", h)["angle"].as_f64().unwrap() }).collect();
    let marks = names.iter().map(|h| PARTS.map(|p| get("marks", h)[p].as_f64())).collect();
    let noise = names.iter().map(|h| [get("noise", h)[PARTS[0]].as_f64(), get("noise", h)[PARTS[1]].as_f64()]).collect();
    let pairs = d["pairs"][PARTS[2]].as_array().unwrap().iter().map(Value::as_f64).collect();
    KotorSide { outlines, corners, marks, noise, pairs, angle_mark: d["angle_mark"].as_f64().unwrap() }
}

struct Row {
    jaw: Option<f64>,
    neck_front: Option<f64>,
    neck_side: Option<f64>,
    corner: Option<Corner>,
    neck_depth: [Option<f64>; 2],
    corner_gap: Option<[f64; 3]>,
    flags: Vec<String>,
    broken: Vec<String>,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let names = heads();
    let shared = Shared::load();
    let k = kotor_side(&shared, &names);
    let br = broken_marks(&[(PARTS[2].to_string(), k.pairs.clone())]);
    let br = br[PARTS[2]];
    let ix = |h: &str| names.iter().position(|n| n == h).unwrap();
    let proof = std::env::var("PROOF").is_ok_and(|v| !v.is_empty());
    let with_corner = std::env::var("CORNER").is_ok_and(|v| !v.is_empty());
    if proof {
        println!("KOTOR's noise (reach to the left against reach to the right) and its mark (nearest other KOTOR head), median mm:");
        for (j, p) in PARTS[..2].iter().enumerate() {
            let nz: Vec<f64> = k.noise.iter().filter_map(|n| n[j]).collect();
            let mk: Vec<f64> = k.marks.iter().filter_map(|m| m[j]).collect();
            println!("  {p:22} noise {:.2}   mark {:.2}", median(&nz), median(&mk));
        }
        println!("  neck from the side     mark {:.2}", median(&k.marks.iter().filter_map(|m| m[2]).collect::<Vec<_>>()));
        let stat = |f: &dyn Fn(&Corner) -> f64| {
            let v: Vec<f64> = k.corners.iter().map(f).collect();
            (median(&v), v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(f64::NEG_INFINITY, f64::max))
        };
        let (h, w, a) = (stat(&|c| c.height), stat(&|c| c.width), stat(&|c| c.angle));
        println!(
            "  KOTOR's jaw corner: height {:.0} mm ({:.0} to {:.0}), half-width {:.0} mm ({:.0} to {:.0}), angle {:.0} degrees ({:.0} to {:.0}); angle mark {:.0}",
            h.0, h.1, h.2, w.0, w.1, w.2, a.0, a.1, a.2, k.angle_mark
        );
    }
    let mut out = Vec::new();
    for (lab, dir) in sources(&args) {
        let hid = shared.hidden_without_flaps();
        let t = shared.visible(&hid);
        let b: Vec<Outline> = par_map(names.len(), |i| read(&shared, &shared.build(&dir, &names[i]), &t));
        let mut rows = Vec::new();
        for (i, h) in names.iter().enumerate() {
            let (wk, wo) = (half(&k.outlines[i]), half(&b[i]));
            let co = corner(&wo);
            let (jaw, neck) = windows(h, &k.corners[i]);
            let neck_side = dgap(&b[i].depth, &k.outlines[i].depth);
            let neck_depth: [Option<f64>; 2] = std::array::from_fn(|j| Some(b[i].depth[j]? - k.outlines[i].depth[j]?));
            let mut r = Row {
                jaw: mgap(&wo, &wk, jaw.0, jaw.1),
                neck_front: mgap(&wo, &wk, neck.0, neck.1),
                neck_side,
                corner: co,
                neck_depth,
                corner_gap: None,
                flags: Vec::new(),
                broken: Vec::new(),
            };
            let mut why = Vec::new();
            if let (Some(g), Some(m)) = (r.neck_side, k.marks[i][2])
                && g > m
            {
                why.push(format!("{} {} mm (mark {})", PARTS[2], fixed(g, 1), fixed(m, 1)));
            }
            if let (Some(co), true) = (co, with_corner) {
                let kc = &k.corners[i];
                let (dh, dw, da) = (co.height - kc.height, co.width - kc.width, co.angle - kc.angle);
                r.corner_gap = Some([dh, dw, da]);
                if dh.abs() > PLACE_MM {
                    why.push(format!("jaw corner {:.0} mm {}", dh.abs(), if dh > 0.0 { "higher" } else { "lower" }));
                }
                if dw.abs() > PLACE_MM {
                    why.push(format!("jaw corner {:.0} mm {} each side", dw.abs(), if dw > 0.0 { "wider" } else { "narrower" }));
                }
                if da.abs() > k.angle_mark {
                    why.push(format!("jaw corner {:.0} degrees {}", da.abs(), if da > 0.0 { "more open" } else { "sharper" }));
                }
            }
            let nd = some(&r.neck_depth);
            let way = if nd.is_empty() { None } else { Some(if mean(&nd) > 0.0 { "thicker" } else { "thinner" }) };
            if let (Some(w), Some(j)) = (way, why.iter().position(|w| w.starts_with(PARTS[2]))) {
                why[j] += &format!(", ours {w}");
            }
            if let (Some(g), Some(bm)) = (r.neck_side, br)
                && g > bm
            {
                r.broken.push(format!("{} {} mm (broken mark {})", PARTS[2], fixed(g, 1), fixed(bm, 1)) + &way.map_or(String::new(), |w| format!(", ours {w}")));
            }
            r.flags = why;
            rows.push(r);
        }
        let flags: Vec<(String, Vec<String>)> = names.iter().zip(&rows).filter(|(_, r)| !r.flags.is_empty()).map(|(h, r)| (h.clone(), r.flags.clone())).collect();
        let broken: Vec<(String, Vec<String>)> = names.iter().zip(&rows).filter(|(_, r)| !r.broken.is_empty()).map(|(h, r)| (h.clone(), r.broken.clone())).collect();
        let _ = ix;
        let corner_json = |c: &Option<Corner>| c.map_or(J::Null, |c| J::obj(vec![("height", J::Num(c.height)), ("width", J::Num(c.width)), ("angle", J::Num(c.angle))]));
        let heads_json = J::Obj(
            names
                .iter()
                .zip(&rows)
                .map(|(h, r)| {
                    let mut items = vec![
                        ("gap_parts", J::obj(vec![(PARTS[2], J::opt(r.neck_side))])),
                        (PARTS[0], J::opt(r.jaw)),
                        (PARTS[1], J::opt(r.neck_front)),
                        (PARTS[2], J::opt(r.neck_side)),
                        ("corner", corner_json(&r.corner)),
                        ("neck depth", J::Arr(r.neck_depth.iter().map(|&d| J::opt(d)).collect())),
                    ];
                    if let Some(g) = r.corner_gap {
                        items.push(("corner gap", J::obj(vec![("height", J::Num(g[0])), ("width", J::Num(g[1])), ("angle", J::Num(g[2]))])));
                    }
                    items.push(("flags", J::strs(&r.flags)));
                    items.push(("broken", J::strs(&r.broken)));
                    (h.clone(), J::obj(items))
                })
                .collect(),
        );
        let gaps: Vec<f64> = rows.iter().filter_map(|r| r.neck_side).collect();
        let sum = PartSummary {
            median: (!gaps.is_empty()).then(|| median(&gaps)),
            off: count_named(&rows.iter().map(|r| &r.flags).collect::<Vec<_>>(), PARTS[2]),
            broken: count_named(&rows.iter().map(|r| &r.broken).collect::<Vec<_>>(), PARTS[2]),
        };
        out.push((lab.clone(), heads_json));
        out.push((format!("{lab}/summary"), summary_json(&[(PARTS[2], sum)])));
        println!("{lab}:");
        for (j, p) in PARTS.iter().enumerate() {
            let v: Vec<f64> = rows.iter().filter_map(|r| [r.jaw, r.neck_front, r.neck_side][j]).collect();
            let n = rows.iter().filter(|r| r.flags.iter().any(|w| w.starts_with(p))).count();
            println!("  {p:22} gap median {} mm, {n} heads over their mark", fixed(median(&v), 2));
        }
        let cg: Vec<[f64; 3]> = rows.iter().filter_map(|r| r.corner_gap).collect();
        let med = |j: usize| median(&cg.iter().map(|c| c[j]).collect::<Vec<_>>());
        println!(
            "  jaw corner, ours minus KOTOR's, medians: height {} mm, half-width {} mm, angle {} degrees",
            signed(med(0), 1),
            signed(med(1), 1),
            signed(med(2), 0)
        );
        report(&flags, &broken);
    }
    if let Some(path) = std::env::var("OUT").ok().filter(|p| !p.is_empty()) {
        J::Obj(out).save(Path::new(&path));
    }
}
