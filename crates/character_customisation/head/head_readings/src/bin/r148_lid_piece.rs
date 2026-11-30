//! Reading 148, our upper lid piece (`head_eyes::lid`) against KOTOR's on each head, with `lids_common`'s measures: the outline from the
//! front, from above and from the side at rest, the outline from the front when closed, how far the lash edge stands in front of the
//! skin, and how much of the white the closed piece covers. Our head is viewer 2's set (`head_readings::viewer2::ROOT`), and our piece
//! is put in KOTOR's eye frame, so both are compared where they stand in the face.
//!
//! An eye fails a reading when the band its outline disagrees on is wider than the mark (`MARK_FRONT`, `MARK_TOP`, `MARK_SIDE`,
//! `MARK_CLOSED`, in mm), when its lash edge is more than `MARK_AHEAD` mm off KOTOR's, or when its closed piece covers `MARK_COVER` less
//! of the white than KOTOR's. A head's readings are the mean of its two eyes, and it fails when either eye fails.
//!
//! Usage:
//! - `r148_lid_piece proof <out.json>`: the readings on KOTOR's own pieces broken on purpose, to prove each one flags them: a piece
//!   pushed into a cone seen from above, a piece floating 3 mm off the eye, and a piece that does not close.
//! - `r148_lid_piece fit <values.json>`: each head's slider values (`head_eyes::lid::Shape`), solved to match KOTOR's piece. One set of
//!   values serves both eyes.
//! - `r148_lid_piece score <values.json> <out.json>`: every reading on every head with those values (or the default shape when a head has
//!   none).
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
        "ahead": [s.ahead_ours, s.ahead_kotor], "cover": [s.cover_ours, s.cover_kotor], "fails": s.fails(),
    })
}

/// One head ready to measure: KOTOR's eyes measured, and ours with their whites.
struct Head {
    name: String,
    kotor: [KotorEye; 2],
    kotor_m: [Measured; 2],
    ours: [OurEye; 2],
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
        Head { name: h.to_string(), kotor: k, kotor_m: km, ours, skin, ball, white }
    }

    fn lids(&self, s: &Shape) -> [Option<Lid>; 2] {
        [0, 1].map(|e| self.ours[e].opening.as_ref().map(|op| build(op, &self.ours[e].ball_points, s)))
    }

    fn scores(&self, s: &Shape) -> [Score; 2] {
        let lids = self.lids(s);
        [0, 1].map(|e| {
            let (open, closed) = match &lids[e] {
                Some(l) => self.ours[e].lid_in(l, &self.kotor[e].frame),
                None => (Vec::new(), Vec::new()),
            };
            let m = self.white[e].measure(&self.skin[e], &self.ball[e], &open, &closed);
            score(&m, &self.kotor_m[e])
        })
    }
}

fn heads_of(kotor: &Kotor) -> Vec<String> {
    kotor.heads()
}

/// The fit: from the shape the head's KOTOR group suggests, a coordinate search with shrinking steps over every slider.
fn fit(head: &Head) -> (Shape, f64) {
    let cost = |s: &Shape| {
        let sc = head.scores(s);
        0.5 * (sc[0].cost() + sc[1].cost())
    };
    // the start: KOTOR's lash edge says how thick and long its lashes are
    let ahead = {
        let a: Vec<f64> = head.kotor_m.iter().map(|m| m.rest.ahead_of_skin).filter(|x| x.is_finite()).collect();
        if a.is_empty() { 0.0 } else { a.iter().sum::<f64>() / a.len() as f64 }
    };
    let mut best = Shape { lash_length: (ahead + 0.5).max(0.3), lash_thickness: if ahead > 3.0 { 1.0 } else { 0.4 }, ..Shape::default() };
    let mut best_cost = cost(&best);
    let steps0 = [1.0, 1.5, 15.0, 0.4, 0.3, 0.4, 1.0];
    for round in 0..4 {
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
                let (s, c) = fit(&head);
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
        Some("score") => {
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let values = read_values(&args[1]);
            let rows = par_map(heads.len(), |i| {
                let head = Head::load(&kotor, &kit, &heads[i]);
                let s = shape_of(&values, &heads[i]);
                let lids = head.lids(&s);
                (head.scores(&s), lids.each_ref().map(|l| l.as_ref().map(|l| (l.pivot[2], l.turn_at_centre))))
            });
            report(&heads, &kotor, &rows, &PathBuf::from(&args[2]));
        }
        _ => panic!("usage: r148_lid_piece proof <out.json> | fit <values.json> | score <values.json> <out.json>"),
    }
}

type Row = ([Score; 2], [Option<(f64, f64)>; 2]);

fn report(heads: &[String], kotor: &Kotor, rows: &[Row], out: &std::path::Path) {
    println!(
        "{:22} | {:>5} {:>5} {:>5} {:>6} | {:>5} {:>5} | {:>4} {:>4} | {:>5} {:>5} | fails",
        "head", "front", "top", "side", "closed", "aheO", "aheK", "covO", "covK", "pivB", "need"
    );
    let mut all = serde_json::Map::new();
    let mut failing = Vec::new();
    let mut cols: [Vec<f64>; 4] = Default::default();
    for (h, (sc, piv)) in heads.iter().zip(rows) {
        let m = |f: &dyn Fn(&Score) -> f64| 0.5 * (f(&sc[0]) + f(&sc[1]));
        let mut fails: Vec<&str> = sc[0].fails();
        for f in sc[1].fails() {
            if !fails.contains(&f) {
                fails.push(f);
            }
        }
        let skip = kotor.is_not_learned(h);
        if !fails.is_empty() && !skip {
            failing.push(h.clone());
        }
        if !skip {
            cols[0].push(m(&|s| s.front.band_mm));
            cols[1].push(m(&|s| s.top.band_mm));
            cols[2].push(m(&|s| s.side.band_mm));
            cols[3].push(m(&|s| s.closed.band_mm));
        }
        let pv = |e: usize| piv[e].map_or((f64::NAN, f64::NAN), |p| (-p.0, p.1));
        println!(
            "{:22} | {:5.2} {:5.2} {:5.2} {:6.2} | {:5.2} {:5.2} | {:4.2} {:4.2} | {:5.1} {:5.1} | {}{}",
            h,
            m(&|s| s.front.band_mm),
            m(&|s| s.top.band_mm),
            m(&|s| s.side.band_mm),
            m(&|s| s.closed.band_mm),
            m(&|s| s.ahead_ours),
            m(&|s| s.ahead_kotor),
            m(&|s| s.cover_ours),
            m(&|s| s.cover_kotor),
            pv(0).0,
            pv(0).1,
            fails.join(","),
            if skip { " (not learned)" } else { "" }
        );
        all.insert(h.clone(), json!({ "left": score_json(&sc[0]), "right": score_json(&sc[1]), "pivot_back": [pv(0).0, pv(1).0] }));
    }
    let names = ["front", "top", "side", "closed"];
    let mut summary = serde_json::Map::new();
    for (k, n) in names.iter().enumerate() {
        let med = median(&mut cols[k].clone());
        let worst = cols[k].iter().copied().fold(0.0, f64::max);
        println!("{n:6} band: median {med:.2} mm, worst {worst:.2} mm");
        summary.insert(n.to_string(), json!({ "median": med, "worst": worst }));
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
