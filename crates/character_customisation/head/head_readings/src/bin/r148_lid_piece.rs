//! Reading 148, our upper lid piece (`head_eyes::lid`) against KOTOR's on each head, with `lids_common`'s measures: the outline from the
//! front, from above and from the side at rest, the outline from the front when closed, how far the lash edge stands in front of the
//! skin, and how much of the white the closed piece covers. Our head is viewer 2's set (`head_readings::viewer2::ROOT`), and our piece
//! is put in KOTOR's eye frame, so both are compared where they stand in the face.
//!
//! An eye fails a reading when the band its outline at rest disagrees on is wider than the mark (`MARK_FRONT`, `MARK_TOP`, `MARK_SIDE`,
//! in mm), when its front edge seen from above lies more than `MARK_EDGE` mm from KOTOR's on average, when its lash edge is more than `MARK_AHEAD` mm off KOTOR's, or when its closed piece covers `MARK_COVER` less
//! of the white than KOTOR's. A head's readings are the mean of its two eyes, and it fails when either eye fails.
//!
//! Usage:
//! - `r148_lid_piece proof <out.json>`: the readings on KOTOR's own pieces broken on purpose, to prove each one flags them: a piece
//!   pushed into a cone seen from above, a piece floating 3 mm off the eye, and a piece that does not close.
//! - `r148_lid_piece fit <values.json>`: each head's slider values (`head_eyes::lid::Shape`), solved to match KOTOR's piece. One set of
//!   values serves both eyes.
//! - `r148_lid_piece fit_reach <values.json> <out values.json>`: each head's two reaches past the corners, solved against the outlines
//!   from the front and from above, with the other sliders kept.
//! - `r148_lid_piece score <values.json> <out.json>`: every reading on every head with those values (or the default shape when a head has
//!   none). Each outline's band is printed with, in brackets, the band of KOTOR's own piece put on our head: what our skin and eyeball
//!   alone change, which no piece can remove.
//!
//! - `r148_lid_piece pictures <values.json> <out dir> <head> ...`: `<head>.png`, the eye on the character's left. Rows: KOTOR open,
//!   ours open, KOTOR closed, ours closed. Columns: front, from above (50 degrees down), from the temple's side (cut 12 mm toward the
//!   temple, so hair and the temple do not hide it), three quarters, and a slice through the eye's middle seen from the temple (skin
//!   grey, eyeball blue, piece red, KOTOR's piece dashed in green in our rows). KOTOR has its textures; ours is clay, with the piece in
//!   purple and its lash tip darker.
//!
//! - `r148_lid_piece outlines <values.json> <out dir> <head> ...`: `<head>.png`, the outlines of the eye on the character's left: front,
//!   from above, from the side and front closed. Top row, ours in red against KOTOR's in blue; bottom row, KOTOR's piece on our head in
//!   red against KOTOR's in blue. Grey where both, on a 5 mm grid.
//! - `r148_lid_piece slices <values.json> <out dir> <head> ...`: `<head>.png`, slices of the eye on the character's left seen from the
//!   temple, 5 mm toward the nose, through the eyeball's centre and 5 mm toward the temple, 16 mm wide round the lash edge: KOTOR's skin
//!   light grey, ours dark grey, KOTOR's eyeball blue, KOTOR's piece red and ours green, on a 5 mm grid.
//!
//! Env `HEADS` (a comma list).

#[path = "lids_common/mod.rs"]
mod common;

use common::*;
use head_eyes::lid::{Lid, SLIDERS, Shape, build};
use serde_json::{Value, json};
use std::path::PathBuf;

fn par_map<T: Send>(n: usize, job: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let slots: Vec<std::sync::Mutex<Option<T>>> = (0..n).map(|_| std::sync::Mutex::new(None)).collect();
    let threads = std::thread::available_parallelism().map_or(4, |c| c.get()).min(n.max(1));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= n {
                        break;
                    }
                    *slots[i].lock().unwrap() = Some(job(i));
                }
            });
        }
    });
    slots.into_iter().map(|m| m.into_inner().unwrap().unwrap()).collect()
}

fn score_json(s: &Score) -> Value {
    json!({
        "front_band": s.front.band_mm, "front_iou": s.front.iou, "front_area": [s.front.area_a, s.front.area_b],
        "top_band": s.top.band_mm, "side_band": s.side.band_mm, "closed_band": s.closed.band_mm, "edge_mm": s.edge_mm,
        "ahead": [s.ahead_ours, s.ahead_kotor], "cover": [s.cover_ours, s.cover_kotor],
    })
}

/// One head ready to measure: KOTOR's eyes measured, and ours with their whites.
struct Head {

    kotor: [KotorEye; 2],
    kotor_m: [Measured; 2],
    ours: [OurEye; 2],
    /// KOTOR's piece on our head, and how it scores against KOTOR's on KOTOR's head.
    on_ours: [Measured; 2],
    base: [Score; 2],
    /// Our skin and eyeball moved into KOTOR's eye frame, and the white they leave.
    skin: [Vec<Tri>; 2],
    ball: [Vec<Tri>; 2],
    white: [White; 2],
}

impl Head {
    fn load(kotor: &Kotor, kit: &head_readings::viewer2::Kit, h: &str) -> Head {
        let k = kotor.eyes(h);
        let km = k.each_ref().map(|e| measure(&e.skin, &e.ball, &e.lid, &e.lid_closed));
        let ours = our_eyes(kit, h, &kotor.frame);
        let skin = [0, 1].map(|e| ours[e].moved(&ours[e].skin, &k[e].frame));
        let ball = [0, 1].map(|e| ours[e].moved(&ours[e].ball, &k[e].frame));
        let white = [0, 1].map(|e| White::new(&skin[e], &ball[e]));
        let on_ours = [0, 1].map(|e| white[e].measure(&skin[e], &ball[e], &k[e].lid, &k[e].lid_closed));
        let base = [0, 1].map(|e| score(&on_ours[e], &km[e]));
        Head { on_ours, base, kotor: k, kotor_m: km, ours, skin, ball, white }
    }

    fn lids(&self, s: &Shape) -> [Option<Lid>; 2] {
        [0, 1].map(|e| self.ours[e].opening.as_ref().map(|op| build(op, s)))
    }

    /// Our piece's scores per eye: against KOTOR's piece on KOTOR's head, and against KOTOR's piece on our head.
    fn scores(&self, s: &Shape) -> [(Score, Score); 2] {
        let lids = self.lids(s);
        [0, 1].map(|e| {
            let (open, closed) = match &lids[e] {
                Some(l) => self.ours[e].lid_in(l, &self.kotor[e].frame),
                None => (Vec::new(), Vec::new()),
            };
            let m = self.white[e].measure(&self.skin[e], &self.ball[e], &open, &closed);
            (score(&m, &self.kotor_m[e]), score(&m, &self.on_ours[e]))
        })
    }
}

fn heads_of(kotor: &Kotor) -> Vec<String> {
    kotor.heads()
}

/// The fit: from the better of the head's earlier values and the shape its KOTOR lash edge suggests, a coordinate search with shrinking steps over every slider.
fn fit(head: &Head, start: Option<Shape>) -> (Shape, f64) {
    // the outlines and the cover against KOTOR's piece on KOTOR's head, the lash edge against KOTOR's piece on our head
    let cost = |s: &Shape| {
        let a = |x: f64| if x.is_nan() { 0.0 } else { x };
        let sc = head.scores(s);
        sc.iter().map(|(abs, rel)| abs.cost() - 0.5 * (a(abs.ahead_ours) - a(abs.ahead_kotor)).abs() + 0.5 * (a(rel.ahead_ours) - a(rel.ahead_kotor)).abs()).sum::<f64>() / 2.0
    };
    // the start: KOTOR's lash edge says how thick and long its lashes are
    let ahead = {
        let a: Vec<f64> = head.kotor_m.iter().map(|m| m.rest.ahead_of_rim).filter(|x| x.is_finite()).collect();
        if a.is_empty() { 0.0 } else { a.iter().sum::<f64>() / a.len() as f64 }
    };
    let guess = Shape { lash_reach: [ahead.max(0.3); 3], ..Shape::default() };
    let (mut best, mut best_cost) = (guess, cost(&guess));
    if let Some(s) = start {
        let c = cost(&s);
        if c < best_cost {
            (best, best_cost) = (s, c);
        }
    }
    let steps0 = [1.0; SLIDERS.len()];
    for round in 0..5 {
        let shrink = 0.5f64.powi(round);
        for k in 0..SLIDERS.len() {
            for dir in [1.0, -1.0] {
                loop {
                    let mut v = best.values();
                    v[k] += dir * steps0[k] * shrink;
                    let s = Shape::from_values(&v);
                    if s == best {
                        break;
                    }
                    let c = cost(&s);
                    if c < best_cost - 1e-4 {
                        best = s;
                        best_cost = c;
                    } else {
                        break;
                    }
                }
            }
        }
    }
    (best, best_cost)
}

fn read_values(path: &str) -> Value {
    std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(json!({}))
}

fn shape_of(values: &Value, h: &str) -> Shape {
    match values["heads"][h].as_array() {
        Some(a) => Shape::from_values(&a.iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>()),
        None => Shape::default(),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let kotor = Kotor::load();
    let heads = heads_of(&kotor);
    match args.first().map(String::as_str) {
        Some("proof") => proof(&kotor, &heads, &args[1]),
        Some("fit") => {
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let mut out = read_values(&args[1]);
            let fits = par_map(heads.len(), |i| {
                let head = Head::load(&kotor, &kit, &heads[i]);
                let start = out["heads"][&heads[i]].is_array().then(|| shape_of(&out, &heads[i]));
                let (s, c) = fit(&head, start);
                eprintln!("{:22} cost {c:.2} {:?}", heads[i], s.values().map(|x| (x * 100.0).round() / 100.0));
                (s, c)
            });
            if !out["heads"].is_object() {
                out = json!({ "sliders": SLIDERS.iter().map(|s| s.0).collect::<Vec<_>>(), "heads": {} });
            }
            for (h, (s, _)) in heads.iter().zip(&fits) {
                out["heads"][h] = json!(s.values());
            }
            std::fs::write(&args[1], serde_json::to_vec_pretty(&out).unwrap()).unwrap();
        }
        Some("fit_reach") => {
            // only the reaches past the corners, against the outlines from the front and from above; the section stays the cut's
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let mut out = read_values(&args[1]);
            let fits = par_map(heads.len(), |i| {
                let h = &heads[i];
                if !out["heads"][h].is_array() {
                    return None;
                }
                let head = Head::load(&kotor, &kit, h);
                let cost = |s: &Shape| head.scores(s).iter().map(|(a, _)| a.front.band_mm + a.top.band_mm).sum::<f64>() / 2.0;
                let mut best = shape_of(&out, h);
                let mut best_cost = cost(&best);
                for _ in 0..2 {
                    for (k, top) in [(25usize, 10.0), (24, 4.0)] {
                        for step in 0..=(top * 2.0) as usize {
                            let mut v = best.values();
                            v[k] = step as f64 * 0.5;
                            let s = Shape::from_values(&v);
                            let c = cost(&s);
                            if c < best_cost - 1e-4 {
                                (best, best_cost) = (s, c);
                            }
                        }
                    }
                }
                eprintln!("{h:22} reach inner {:.1} outer {:.1}, cost {best_cost:.2}", best.reach, best.reach_outer);
                Some(best)
            });
            for (h, f) in heads.iter().zip(&fits) {
                if let Some(s) = f {
                    out["heads"][h] = json!(s.values());
                }
            }
            out["sliders"] = json!(SLIDERS.iter().map(|s| s.0).collect::<Vec<_>>());
            std::fs::write(&args[2], serde_json::to_vec_pretty(&out).unwrap()).unwrap();
        }
        Some("score") => {
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let values = read_values(&args[1]);
            let rows = par_map(heads.len(), |i| {
                let head = Head::load(&kotor, &kit, &heads[i]);
                let s = shape_of(&values, &heads[i]);
                let lids = head.lids(&s);
                (head.scores(&s), head.base.clone(), lids.each_ref().map(|l| l.as_ref().map(|l| (l.pivot[2], l.closed_turn))))
            });
            report(&heads, &kotor, &rows, &PathBuf::from(&args[2]));
        }
        Some("slices") => {
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let values = read_values(&args[1]);
            let out = PathBuf::from(&args[2]);
            std::fs::create_dir_all(&out).unwrap();
            let picked: Vec<String> = args[3..].to_vec();
            par_map(picked.len(), |i| {
                let h = &picked[i];
                let head = Head::load(&kotor, &kit, h);
                let lid = head.lids(&shape_of(&values, h))[0].clone();
                let (open, _) = lid.as_ref().map_or((Vec::new(), Vec::new()), |l| head.ours[0].lid_in(l, &head.kotor[0].frame));
                let e = &head.kotor[0];
                let mut sheet = image::RgbImage::new(3 * PIC, PIC);
                for (k, x) in [-5.0, 0.0, 5.0].into_iter().enumerate() {
                    let parts = [
                        (section(&e.skin, x), [190, 190, 190]),
                        (section(&head.skin[0], x), [90, 90, 90]),
                        (section(&e.ball, x), [140, 170, 240]),
                        (section(&e.lid, x), [230, 60, 60]),
                        (section(&open, x), [40, 150, 60]),
                    ];
                    image::imageops::overlay(&mut sheet, &section_picture(&parts, [14.0, 4.0], 8.0, PIC), (k as u32 * PIC) as i64, 0);
                }
                sheet.save(out.join(format!("{h}.png"))).unwrap();
            });
        }
        Some("outlines") => {
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let values = read_values(&args[1]);
            let out = PathBuf::from(&args[2]);
            std::fs::create_dir_all(&out).unwrap();
            let picked: Vec<String> = args[3..].to_vec();
            par_map(picked.len(), |i| {
                let h = &picked[i];
                let head = Head::load(&kotor, &kit, h);
                let lid = head.lids(&shape_of(&values, h))[0].clone();
                let (open, closed) = lid.as_ref().map_or((Vec::new(), Vec::new()), |l| head.ours[0].lid_in(l, &head.kotor[0].frame));
                let m = head.white[0].measure(&head.skin[0], &head.ball[0], &open, &closed);
                let (k, b) = (&head.kotor_m[0], &head.on_ours[0]);
                let mut sheet = image::RgbImage::new(4 * PIC, 2 * PIC);
                let tiles = [
                    (&m.open.front, &k.open.front, [0.0, 4.0]),
                    (&m.open.top, &k.open.top, [0.0, 4.0]),
                    (&m.open.side, &k.open.side, [4.0, 4.0]),
                    (&m.closed.front, &k.closed.front, [0.0, 0.0]),
                ];
                for (c, (a, kk, centre)) in tiles.iter().enumerate() {
                    image::imageops::overlay(&mut sheet, &picture(a, kk, *centre, 14.0, PIC), (c as u32 * PIC) as i64, 0);
                }
                let tiles = [(&b.open.front, &k.open.front, [0.0, 4.0]), (&b.open.top, &k.open.top, [0.0, 4.0]), (&b.open.side, &k.open.side, [4.0, 4.0]), (&b.closed.front, &k.closed.front, [0.0, 0.0])];
                for (c, (a, kk, centre)) in tiles.iter().enumerate() {
                    image::imageops::overlay(&mut sheet, &picture(a, kk, *centre, 14.0, PIC), (c as u32 * PIC) as i64, PIC as i64);
                }
                sheet.save(out.join(format!("{h}.png"))).unwrap();
            });
        }
        Some("pictures") => {
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let values = read_values(&args[1]);
            let out = PathBuf::from(&args[2]);
            std::fs::create_dir_all(&out).unwrap();
            let picked: Vec<String> = args[3..].to_vec();
            par_map(picked.len(), |i| pictures(&kotor, &kit, &picked[i], &shape_of(&values, &picked[i]), &out));
        }
        _ => panic!("usage: r148_lid_piece proof <out.json> | fit <values.json> | score <values.json> <out.json> | pictures <values.json> <out dir> <head> ..."),
    }
}

type Row = ([(Score, Score); 2], [Score; 2], [Option<(f64, f64)>; 2]);

fn report(heads: &[String], kotor: &Kotor, rows: &[Row], out: &std::path::Path) {
    println!(
        "{:22} | {:>11} {:>11} {:>11} {:>11} | {:>5} {:>5} {:>5} | {:>4} {:>4} | {:>5} | fails",
        "head", "front", "top", "side", "edge", "aheO", "aheKo", "aheK", "covO", "covK", "pivB"
    );
    let mut all = serde_json::Map::new();
    let mut failing = Vec::new();
    let mut cols: [Vec<f64>; 8] = Default::default();
    for (h, (sc, base, piv)) in heads.iter().zip(rows) {
        let m = |f: &dyn Fn(&Score) -> f64| 0.5 * (f(&sc[0].0) + f(&sc[1].0));
        let r = |f: &dyn Fn(&Score) -> f64| 0.5 * (f(&sc[0].1) + f(&sc[1].1));
        let b = |f: &dyn Fn(&Score) -> f64| 0.5 * (f(&base[0]) + f(&base[1]));
        let mut fails: Vec<&str> = Vec::new();
        for e in 0..2 {
            for f in fails_against(&sc[e].0, &sc[e].1, &base[e]) {
                if !fails.contains(&f) {
                    fails.push(f);
                }
            }
        }
        let skip = kotor.is_not_learned(h);
        if !fails.is_empty() && !skip {
            failing.push(h.clone());
        }
        let getters: [&dyn Fn(&Score) -> f64; 4] = [&|s| s.front.band_mm, &|s| s.top.band_mm, &|s| s.side.band_mm, &|s| s.edge_mm];
        if !skip {
            for (k, g) in getters.iter().enumerate() {
                cols[k].push(m(g));
                cols[4 + k].push(b(g));
            }
        }
        let cell = |g: &dyn Fn(&Score) -> f64| format!("{:4.2} ({:4.2})", m(g), b(g));
        let pv = |e: usize| piv[e].map_or(f64::NAN, |p| -p.0);
        println!(
            "{:22} | {} {} {} {} | {:5.2} {:5.2} {:5.2} | {:4.2} {:4.2} | {:5.1} | {}{}",
            h,
            cell(getters[0]),
            cell(getters[1]),
            cell(getters[2]),
            cell(getters[3]),
            m(&|s| s.ahead_ours),
            r(&|s| s.ahead_kotor),
            m(&|s| s.ahead_kotor),
            m(&|s| s.cover_ours),
            m(&|s| s.cover_kotor),
            pv(0),
            fails.join(","),
            if skip { " (not learned)" } else { "" }
        );
        all.insert(
            h.clone(),
            json!({
                "left": score_json(&sc[0].0), "right": score_json(&sc[1].0),
                "left_on_kotor_on_ours": score_json(&sc[0].1), "right_on_kotor_on_ours": score_json(&sc[1].1),
                "kotor_on_ours": [score_json(&base[0]), score_json(&base[1])],
                "fails": fails, "pivot_back": [pv(0), pv(1)],
            }),
        );
    }
    let names = ["front", "top", "side", "edge"];
    let mut summary = serde_json::Map::new();
    for (k, n) in names.iter().enumerate() {
        let med = median(&mut cols[k].clone());
        let worst = cols[k].iter().copied().fold(0.0, f64::max);
        let base = median(&mut cols[4 + k].clone());
        println!("{n:6}: median {med:.2} mm, worst {worst:.2} mm; KOTOR's own piece on our head: median {base:.2} mm");
        summary.insert(n.to_string(), json!({ "median": med, "worst": worst, "kotor_on_ours_median": base }));
    }
    println!("{} heads fail: {}", failing.len(), failing.join(" "));
    write_json(out, &json!({ "heads": all, "summary": summary, "failing": failing }));
}

/// The proof: KOTOR's own pieces against broken copies of themselves.
fn proof(kotor: &Kotor, heads: &[String], out: &str) {
    let cases = ["same", "cone", "float", "no close"];
    let rows = par_map(heads.len(), |i| {
        let k = kotor.eyes(&heads[i]);
        let mut res = Vec::new();
        for e in &k {
            let w = White::new(&e.skin, &e.ball);
            let base = w.measure(&e.skin, &e.ball, &e.lid, &e.lid_closed);
            let cone = |t: &Tri| t.map(|p| [p[0], p[1], p[2] + 4.0 * (1.0 - (p[0] / 9.0).abs()).max(0.0)]);
            let float = |t: &Tri| t.map(|p| [p[0], p[1], p[2] + 3.0]);
            let per_case: Vec<Score> = cases
                .iter()
                .map(|c| {
                    let (open, closed): (Vec<Tri>, Vec<Tri>) = match *c {
                        "same" => (e.lid.clone(), e.lid_closed.clone()),
                        "cone" => (e.lid.iter().map(cone).collect(), e.lid_closed.iter().map(cone).collect()),
                        "float" => (e.lid.iter().map(float).collect(), e.lid_closed.iter().map(float).collect()),
                        _ => (e.lid.clone(), e.lid.clone()),
                    };
                    score(&w.measure(&e.skin, &e.ball, &open, &closed), &base)
                })
                .collect();
            res.push(per_case);
        }
        res
    });
    let mut summary = serde_json::Map::new();
    for (ci, c) in cases.iter().enumerate() {
        let (mut flagged, mut counted) = (0, 0);
        let mut by: std::collections::BTreeMap<&str, usize> = Default::default();
        let mut bands: [Vec<f64>; 4] = Default::default();
        for (hi, r) in rows.iter().enumerate() {
            // a head with no lid seen from the front cannot show a broken one
            let seen = kotor.eyes(&heads[hi]).iter().any(|e| !e.lid.is_empty());
            if !seen || kotor.is_not_learned(&heads[hi]) {
                continue;
            }
            counted += 1;
            let mut any = false;
            for eye in r {
                let s = &eye[ci];
                bands[0].push(s.front.band_mm);
                bands[1].push(s.top.band_mm);
                bands[2].push(s.side.band_mm);
                bands[3].push(s.edge_mm);
                for f in s.fails() {
                    *by.entry(f).or_default() += 1;
                    any = true;
                }
            }
            if any {
                flagged += 1;
            } else if std::env::var("PROOF_MISSES").is_ok() {
                let s = &r[0][ci];
                eprintln!("  {c} missed on {}: front {:.2} top {:.2} side {:.2} edge {:.2} ahead {:.2} vs {:.2}", heads[hi], s.front.band_mm, s.top.band_mm, s.side.band_mm, s.edge_mm, s.ahead_ours, s.ahead_kotor);
            }
        }
        let meds: Vec<f64> = bands.iter_mut().map(|b| median(b)).collect();
        println!(
            "{c:9}: flagged {flagged} of {counted} heads; median bands front {:.2} top {:.2} side {:.2}, edge from above {:.2}; eyes flagged by {:?}",
            meds[0], meds[1], meds[2], meds[3], by
        );
        summary.insert(c.to_string(), json!({ "flagged": flagged, "heads": counted, "bands": meds, "by": by }));
    }
    write_json(&PathBuf::from(out), &json!(summary));
}

const PIC: u32 = 320;

fn pictures(kotor: &Kotor, kit: &head_readings::viewer2::Kit, h: &str, s: &Shape, out: &std::path::Path) {
    let head = Head::load(kotor, kit, h);
    let e = &head.kotor[0];
    let paint = kotor.paint(h);
    let lid = head.lids(s)[0].clone();
    let views = [(0.0, 0.0, 60.0), (0.0, 50.0, 60.0), (90.0, 0.0, 12.0), (35.0, 10.0, 60.0)];
    let mut sheet = image::RgbImage::from_pixel(PIC * (views.len() as u32 + 1), 4 * PIC, image::Rgb([255, 255, 255]));
    let flat = |tris: &[Tri], colour: [f64; 3]| -> Vec<Paint> { tris.iter().map(|t| Paint { t: *t, uv: [[0.0; 2]; 3], tex: None, colour }).collect() };
    for (row, closed) in [false, true].into_iter().enumerate() {
        // KOTOR, textured, hair off
        let ktris: Vec<Paint> = paint
            .tris
            .iter()
            .enumerate()
            .filter(|(k, _)| paint.face[*k] || paint.lid[*k] || paint.ball[*k])
            .map(|(k, p)| {
                let mut q = p.clone();
                let mid = scale(add(add(p.t[0], p.t[1]), p.t[2]), 1.0 / 3.0);
                if closed && paint.lid[k] && mid[0] * e.frame.mx > 0.0 {
                    let (c, a, deg) = e.turn_head;
                    q.t = p.t.map(|v| turn(v, c, a, deg));
                }
                q.t = q.t.map(|v| e.frame.to(v));
                q
            })
            .collect();
        // ours, clay
        let (open_l, closed_l) = lid.as_ref().map_or((Vec::new(), Vec::new()), |l| head.ours[0].lid_in(l, &e.frame));
        let mut otris = flat(&head.skin[0], [205.0, 170.0, 150.0]);
        if std::env::var("SKIN_ONLY").is_err() {
            // the eyeball's front half: its back would show as a long cone where the side view cuts the skin away
            let front: Vec<Tri> = head.ours[0].ball.iter().filter(|t| t.iter().all(|p| p[2] > -2.0)).copied().collect();
            otris.extend(flat(&head.ours[0].moved(&front, &e.frame), [235.0, 235.0, 235.0]));
            otris.extend(flat(if closed { &closed_l } else { &open_l }, [120.0, 70.0, 130.0]));
        }
        for (k, &(yaw, pitch, near)) in views.iter().enumerate() {
            let cam = Camera { yaw, pitch, centre: [0.0, 2.0, 6.0], half: 16.0, near };
            let a = render(&ktris, &paint.textures, cam, PIC);
            let b = render(&otris, &[], cam, PIC);
            image::imageops::overlay(&mut sheet, &a, (k as u32 * PIC) as i64, (2 * row as u32 * PIC) as i64);
            image::imageops::overlay(&mut sheet, &b, (k as u32 * PIC) as i64, ((2 * row as u32 + 1) * PIC) as i64);
        }
        let kl = if closed { &e.lid_closed } else { &e.lid };
        let ol = if closed { &closed_l } else { &open_l };
        let kpic = section_picture(&[(section(&e.skin, 0.0), [120, 120, 120]), (section(&e.ball, 0.0), [60, 110, 230]), (section(kl, 0.0), [220, 40, 40])], [8.0, 2.0], 14.0, PIC);
        let opic = section_picture(
            &[(section(&head.skin[0], 0.0), [120, 120, 120]), (section(&head.ball[0], 0.0), [60, 110, 230]), (section(kl, 0.0), [150, 220, 150]), (section(ol, 0.0), [220, 40, 40])],
            [8.0, 2.0],
            14.0,
            PIC,
        );
        image::imageops::overlay(&mut sheet, &kpic, (views.len() as u32 * PIC) as i64, (2 * row as u32 * PIC) as i64);
        image::imageops::overlay(&mut sheet, &opic, (views.len() as u32 * PIC) as i64, ((2 * row as u32 + 1) * PIC) as i64);
    }
    sheet.save(out.join(format!("{h}.png"))).unwrap();
}
