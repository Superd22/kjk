//! Reading 149, the upper lid piece cut from the temple's side: KOTOR's piece against ours, at stations along the lid.
//!
//! Usage:
//! - `r149_lid_cut look <out dir> <head> ...`: `<head>.png`, KOTOR's eye on the character's left cut at five stations along the
//!   opening (skin grey, eyeball blue, lid piece red, closed piece orange), on a 1 mm grid.
//!
//! - `r149_lid_cut extract <points.json> <values.json>`: KOTOR's cut on every head as the section's four points at each station,
//!   fitted to the cut, and each head's slider values from them (both eyes averaged).
//! - `r149_lid_cut refine <values.json> <out values.json>`: each head's section sliders moved to fit KOTOR's cut at every station of
//!   both eyes at once, starting from `extract`'s values.
//! - `r149_lid_cut export <values.json> <out.js> [<head> ...]`: each head's two pieces, open, with their hinge and closing turn, in
//!   viewer 2's frame (metres), as a script that sets `window.WEDGE`, for a test copy of viewer 2.
//! - `r149_lid_cut upper_demo <out dir>`: Bastila's lid from the sliders set by hand, next to the wedge read off her KOTOR corners,
//!   open and closed (`open.png`, `closed.png`).
//! - `r149_lid_cut upper_fit <out dir> <head> ...`: the slider lid searched per head against what shows of KOTOR's, with a sheet per head
//!   and the values in `values.json`.
//! - `r149_lid_cut export_upper <values.json> <out.js>`: as `export`, for the slider lids in `upper_fit`'s values.json.
//! - `r149_lid_cut edges <head> ...` and `parts <head> ...`: KOTOR's opening edges every 2 mm, and the connected parts of KOTOR's
//!   eyeball and skin near the eye, to find a broken opening.
//! - `r149_lid_cut cut <values.json> <out.json>`: the cut reading on every head (the module's description below), at `READ_AT`: the
//!   stations the sliders are fitted at and one near each end.
//!
//! The cut reading. At each station along the opening, both pieces are cut by the plane across the eye, in each eye's own frame. Each
//! cut is moved so that its own opening's upper edge at that station (the white's top edge seen from the front, with no piece) is the
//! origin: our piece is fitted to our opening, so what is compared is the piece's shape round the opening, not where the opening sits.
//! Only the part of each cut that a person can see counts: outside its own eyeball, at most `BACK` mm behind the opening's edge and
//! `WINDOW` mm above or below it. The cut's lines are sampled every 0.1 mm. The reading at a station is:
//! - the cut's miss: the mean distance from each sampled point of one cut to the other cut, taken both ways, and the larger of the two;
//! - the lash tip's miss: the distance between the cuts' front-most points;
//! - the front face's height: how far the piece rises above its lash tip within 1.5 mm behind it, ours and KOTOR's.
//!
//! With env `FACE`, the cut reading and the pictures put both cuts where they stand in the face: ours is read round the place of
//! KOTOR's opening's edge, not round our own, and both are cut by KOTOR's eyeball.
//!
//! Env `HEADS` (a comma list).

#[path = "lids_common/mod.rs"]
mod common;

use common::*;
use head_eyes::lid::{Shape, build};
use serde_json::json;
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

/// Each eye's stations, and KOTOR's own left eye against its right per station (the head's noise).
type Row = ([Option<[Station; NR]>; 2], [f64; NR]);

/// How much more than the head's own left and right difference a station may miss and still pass, in mm.
const SLACK: f64 = 0.3;

fn noise_of(k: &[KotorEye; 2]) -> [f64; NR] {
    let (Some(a), Some(b)) = (kotor_opening(&k[0]), kotor_opening(&k[1])) else {
        return [0.0; NR];
    };
    READ_AT.map(|t| cuts(&k[0], &a, &Other::Kotor(&k[1]), &b, &k[1].lid, t).map(|(x, y)| station(&x, &y).miss).unwrap_or(0.0)).map(|x| if x.is_finite() { x } else { 0.0 })
}

/// Prints each head's miss per station (the mean of its eyes) and writes every number.
fn report(kotor: &Kotor, heads: &[String], rows: &[Row], out: &str) {
    println!("{:22} | {:>27} | {:>27} | {:>11} | fails", "head", "cut miss per station (mm)", "lash tip miss per station", "face O / K");
    let mut all = serde_json::Map::new();
    let mut per: [Vec<f64>; NR] = Default::default();
    let mut failing = Vec::new();
    for (h, (r, noise)) in heads.iter().zip(rows) {
        let eyes: Vec<&[Station; NR]> = r.iter().flatten().collect();
        if eyes.is_empty() {
            println!("{h:22} | no opening");
            continue;
        }
        let m = |k: usize, f: &dyn Fn(&Station) -> f64| eyes.iter().map(|e| f(&e[k])).sum::<f64>() / eyes.len() as f64;
        let miss: Vec<f64> = (0..NR).map(|k| m(k, &|s| s.miss)).collect();
        let tips: Vec<f64> = (0..NR).map(|k| m(k, &|s| s.tip)).collect();
        let skip = kotor.is_not_learned(h) || eyes.iter().all(|e| e.iter().all(|s| s.tip.is_infinite()));
        let fails: Vec<usize> = (0..NR).filter(|&k| eyes.iter().any(|e| e[k].miss > MARK_CUT.max(noise[k] + SLACK))).collect();
        if !skip {
            for k in 0..NR {
                per[k].push(miss[k]);
            }
            if !fails.is_empty() {
                failing.push(h.clone());
            }
        }
        let f = |v: &[f64]| v.iter().map(|x| format!("{x:5.2}")).collect::<Vec<_>>().join(" ");
        println!(
            "{h:22} | {} | {} | {:4.1} {:4.1} | {}{}",
            f(&miss),
            f(&tips),
            m(2, &|s| s.face_ours),
            m(2, &|s| s.face_kotor),
            fails.iter().map(|k| READ_AT[*k].to_string()).collect::<Vec<_>>().join(","),
            if skip { " (not learned)" } else { "" }
        );
        all.insert(
            h.clone(),
            json!({
                "eyes": r.iter().map(|e| e.map(|st| st.iter().map(|s| json!({"miss": s.miss, "tip": s.tip, "face": [s.face_ours, s.face_kotor]})).collect::<Vec<_>>())).collect::<Vec<_>>(),
                "noise": noise, "fails_at": fails.iter().map(|k| READ_AT[*k]).collect::<Vec<_>>(),
            }),
        );
    }
    let mut summary = Vec::new();
    for k in 0..NR {
        let med = median(&mut per[k].clone());
        let worst = per[k].iter().copied().fold(0.0, f64::max);
        println!("station {:4.2}: median miss {med:.2} mm, worst {worst:.2} mm", READ_AT[k]);
        summary.push(json!({"station": READ_AT[k], "median": med, "worst": worst}));
    }
    println!("{} heads fail: {}", failing.len(), failing.join(" "));
    write_json(&PathBuf::from(out), &json!({"heads": all, "summary": summary, "failing": failing}));
}

/// The stations along the opening, from the inner corner (0) to the outer one (1).
const STATIONS: [f64; 5] = [0.15, 0.3, 0.5, 0.7, 0.85];
const PIC: u32 = 420;
/// The stations the cut reading uses.
const CUT_AT: [f64; 5] = [0.2, 0.35, 0.5, 0.65, 0.8];
/// The stations the cut reading reads, near both ends too.
const NR: usize = 7;
const READ_AT: [f64; NR] = [0.05, 0.2, 0.35, 0.5, 0.65, 0.8, 0.95];
/// The window of a cut that counts, round the opening's edge, in mm.
const BACK: f64 = 6.0;
const WINDOW: f64 = 8.0;
/// A station fails when its cut misses by more than this, in mm.
const MARK_CUT: f64 = 0.6;

/// The opening's upper edge at `x`: the white's top edge with no piece, in (z, y).
fn arch_at(op: &head_eyes::lid::Opening, x: f64) -> Option<[f64; 2]> {
    let i = op.upper.iter().position(|p| p[0] >= x)?;
    let p = op.upper[i];
    Some([p[2], p[1]])
}

/// Whether a point (z, y) lies inside the closed outline the segments make (even-odd).
fn inside(segs: &[[[f64; 2]; 2]], p: [f64; 2]) -> bool {
    let mut odd = false;
    for s in segs {
        let (a, b) = (s[0], s[1]);
        if (a[1] > p[1]) != (b[1] > p[1]) {
            let z = a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if z > p[0] {
                odd = !odd;
            }
        }
    }
    odd
}

/// The visible part of a cut, sampled every 0.1 mm, round the opening's edge `arch`: outside the eyeball's cut `ball`.
fn visible(lid: &[[[f64; 2]; 2]], ball: &[[[f64; 2]; 2]], arch: [f64; 2]) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for s in lid {
        let (a, b) = (s[0], s[1]);
        let n = ((b[0] - a[0]).hypot(b[1] - a[1]) / 0.1).ceil().max(1.0) as usize;
        for k in 0..=n {
            let t = k as f64 / n as f64;
            let p = [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
            let q = [p[0] - arch[0], p[1] - arch[1]];
            if q[0] < -BACK || q[1].abs() > WINDOW || inside(ball, p) {
                continue;
            }
            out.push(q);
        }
    }
    out
}

/// The mean distance from each point of `a` to the nearest of `b`.
fn mean_to(a: &[[f64; 2]], b: &[[f64; 2]]) -> f64 {
    if a.is_empty() {
        return 0.0;
    }
    if b.is_empty() {
        return f64::INFINITY;
    }
    a.iter().map(|p| b.iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, f64::min)).sum::<f64>() / a.len() as f64
}

/// One station's reading.
#[derive(Clone, Copy, Debug, Default)]
struct Station {
    miss: f64,
    tip: f64,
    face_ours: f64,
    face_kotor: f64,
}

fn tip(v: &[[f64; 2]]) -> Option<[f64; 2]> {
    v.iter().copied().max_by(|a, b| a[0].total_cmp(&b[0]))
}

fn face(v: &[[f64; 2]]) -> f64 {
    let Some(t) = tip(v) else { return 0.0 };
    v.iter().filter(|p| p[0] > t[0] - 1.5).map(|p| p[1] - t[1]).fold(0.0, f64::max)
}

fn station(ours: &[[f64; 2]], kotor: &[[f64; 2]]) -> Station {
    let miss = if kotor.is_empty() && ours.is_empty() { 0.0 } else { mean_to(ours, kotor).max(mean_to(kotor, ours)) };
    let tip = match (tip(ours), tip(kotor)) {
        (Some(a), Some(b)) => (a[0] - b[0]).hypot(a[1] - b[1]),
        (None, None) => 0.0,
        _ => f64::INFINITY,
    };
    Station { miss, tip, face_ours: face(ours), face_kotor: face(kotor) }
}

/// One eye's cut on both sides at a station `t`: KOTOR's and ours, each visible and round its own opening's edge. None when either
/// side shows no opening.
fn cuts(k: &KotorEye, ko: &head_eyes::lid::Opening, o: &Other, oo: &head_eyes::lid::Opening, lid: &[Tri], t: f64) -> Option<(Vec<[f64; 2]>, Vec<[f64; 2]>)> {
    let xk = ko.upper[0][0] + t * (ko.upper[ko.upper.len() - 1][0] - ko.upper[0][0]);
    let xo = oo.upper[0][0] + t * (oo.upper[oo.upper.len() - 1][0] - oo.upper[0][0]);
    // off any vertex exactly on the plane, which the cut would miss
    let (xk, xo) = (xk + 1.3e-4, xo + 1.3e-4);
    let (ak, ao) = (arch_at(ko, xk)?, arch_at(oo, xo)?);
    // in the face, ours is read round the place of KOTOR's edge in our frame
    let ao = match (o, std::env::var("FACE").is_ok()) {
        (Other::Ours(e), true) => [ak[0] + k.frame.c[2] - e.frame.c[2], ak[1] + k.frame.c[1] - e.frame.c[1]],
        _ => ao,
    };
    let kv = visible(&section(&k.lid, xk), &section(&k.ball, xk), ak);
    // in the face, both pieces are cut by KOTOR's eyeball, so that where our eyeball sits does not count
    let ov = match (o, std::env::var("FACE").is_ok()) {
        (Other::Ours(e), true) => {
            let d = [e.frame.c[2] - k.frame.c[2], e.frame.c[1] - k.frame.c[1]];
            let moved: Vec<[[f64; 2]; 2]> = section(lid, xo).into_iter().map(|g| g.map(|p| [p[0] + d[0], p[1] + d[1]])).collect();
            visible(&moved, &section(&k.ball, xk), ak)
        }
        _ => visible(&section(lid, xo), &section(o_ball(o), xo), ao),
    };
    Some((ov, kv))
}

/// The eyeball of the other side: ours, or KOTOR's own other eye for the noise.
enum Other<'a> {
    Ours(&'a OurEye),
    Kotor(&'a KotorEye),
}

fn o_ball<'a>(o: &'a Other<'a>) -> &'a [Tri] {
    match o {
        Other::Ours(e) => &e.ball,
        Other::Kotor(e) => &e.ball,
    }
}

/// The opening's corners across the eye (x of the inner and outer corner), read from the white with no piece.
fn corners(skin: &[Tri], ball: &[Tri]) -> Option<(f64, f64)> {
    let op = head_eyes::lid::opening(skin, ball)?;
    Some((op.upper.first()?[0], op.upper.last()?[0]))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let kotor = Kotor::load();
    match args.first().map(String::as_str) {
        Some("look") => {
            let out = PathBuf::from(&args[1]);
            std::fs::create_dir_all(&out).unwrap();
            let picked = &args[2..];
            let mut all = image::RgbImage::from_pixel(STATIONS.len() as u32 * PIC, picked.len() as u32 * PIC, image::Rgb([255, 255, 255]));
            for (row, h) in picked.iter().enumerate() {
                let e = &kotor.eyes(h)[0];
                let Some((a, b)) = corners(&e.skin, &e.ball) else {
                    eprintln!("{h}: no opening");
                    continue;
                };
                let mut sheet = image::RgbImage::new(STATIONS.len() as u32 * PIC, PIC);
                for (k, t) in STATIONS.iter().enumerate() {
                    let x = a + (b - a) * t;
                    let parts = [
                        (section(&e.skin, x), [150, 150, 150]),
                        (section(&e.ball, x), [60, 110, 230]),
                        (section(&e.lid_closed, x), [240, 170, 60]),
                        (section(&e.lid, x), [220, 40, 40]),
                    ];
                    let mut pic = section_picture(&parts, [10.0, 2.0], 14.0, PIC);
                    // the pivot, and a 1 mm grid
                    for v in 0..PIC {
                        for u in 0..PIC {
                            let s = PIC as f64 / 28.0;
                            let (z, y) = (-4.0 + (u as f64 + 0.5) / s, 16.0 - (v as f64 + 0.5) / s);
                            if (z.rem_euclid(1.0) < 0.5 / s || y.rem_euclid(1.0) < 0.5 / s) && pic.get_pixel(u, v).0 == [255, 255, 255] {
                                pic.put_pixel(u, v, image::Rgb([242, 242, 242]));
                            }
                            if (z - e.pivot[2]).hypot(y - e.pivot[1]) < 0.25 {
                                pic.put_pixel(u, v, image::Rgb([0, 0, 0]));
                            }
                        }
                    }
                    image::imageops::overlay(&mut sheet, &pic, (k as u32 * PIC) as i64, 0);
                }
                sheet.save(out.join(format!("{h}.png"))).unwrap();
                image::imageops::overlay(&mut all, &sheet, 0, (row as u32 * PIC) as i64);
                println!("{h}: corners {a:.1} {b:.1}, pivot {:.1} {:.1} {:.1}, radius {:.1}", e.pivot[0], e.pivot[1], e.pivot[2], e.radius);
            }
            all.save(out.join("all.png")).unwrap();
        }
        Some("cut") => {
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let values: serde_json::Value = std::fs::read(&args[1]).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(serde_json::json!({}));
            let heads = kotor.heads();
            let rows = par_map(heads.len(), |i| {
                let h = &heads[i];
                let s = shape_of(&values, h);
                let k = kotor.eyes(h);
                let o = our_eyes(&kit, h, &kotor.frame);
                let st = [0, 1].map(|e| {
                    let (Some(ko), Some(oo)) = (kotor_opening(&k[e]), o[e].opening.as_ref()) else { return None };
                    let lid = build(oo, &s);
                    let tris: Vec<Tri> = lid.triangles.iter().map(|t| t.map(|i| lid.positions[i as usize])).collect();
                    Some(READ_AT.map(|t| cuts(&k[e], &ko, &Other::Ours(&o[e]), oo, &tris, t).map(|(a, b)| station(&a, &b)).unwrap_or_default()))
                });
                (st, noise_of(&k))
            });
            report(&kotor, &heads, &rows, &args[2]);
        }
        Some("sit_kotor") => {
            // how KOTOR's pieces sit against their own openings, on every head: per station the open hang below the upper edge, where the
            // closed piece's lowest point lands against the lower edge, and the opening's height
            let heads = kotor.heads();
            let rows = par_map(heads.len(), |i| {
                let k = &kotor.eyes(&heads[i])[0];
                let op = kotor_opening(&k)?;
                let (dopen, dclosed) = (Depth::scene(&k.skin, &k.ball, &k.lid), Depth::scene(&k.skin, &k.ball, &k.lid_closed));
                let n = dopen.n;
                Some([0.2, 0.35, 0.5, 0.65, 0.8].map(|t| {
                    let i = (t * (op.upper.len() - 1) as f64).round() as usize;
                    let (up, lo) = (op.upper[i], op.lower[i]);
                    let col = ((up[0] + HALF) / PX).floor() as usize;
                    let low = |d: &Depth| (0..n).rev().find(|&j| d.label[j * n + col] == LID && d.xy(col, j)[1] < up[1] + 4.0 && d.xy(col, j)[1] > lo[1] - 6.0).map_or(f64::NAN, |j| d.xy(col, j)[1]);
                    [low(&dopen) - up[1], low(&dclosed) - lo[1], up[1] - lo[1]]
                }))
            });
            for (h, r) in heads.iter().zip(&rows) {
                if let Some(r) = r {
                    println!("{h:22} {}", r.iter().map(|c| format!("{:5.1} {:5.1} {:4.1}", c[0], c[1], c[2])).collect::<Vec<_>>().join(" | "));
                }
            }
        }
        Some("lids") => {
            // the two-part lid with given values (or Bastila's set by hand) on each head named: a sheet per head, the hinge solved
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let out = PathBuf::from(&args[1]);
            std::fs::create_dir_all(&out).unwrap();
            let picked: Vec<String> = args[2..].to_vec();
            let rows = par_map(picked.len(), |i| {
                let h = &picked[i];
                let k = &kotor.eyes(h)[0];
                let o = &our_eyes(&kit, h, &kotor.frame)[0];
                let ko = kotor_opening(&k).unwrap();
                let oo = o.opening.as_ref().unwrap();
                let s = bastila_lids();
                let make = |op: &head_eyes::lid::Opening, hh: f64, hd: f64| head_eyes::lid::build_lids(op, &head_eyes::lid::Lids { hinge_height: hh, hinge_depth: hd, ..s });
                let start = [k.pivot[1] + k.frame.c[1] - o.frame.c[1], k.pivot[2] + k.frame.c[2] - o.frame.c[2]];
                let (hinge, b, a) = solve_hinge_of(k, &ko, o, oo, &make, start);
                sheet_of(k, &ko, o, oo, &make, hinge, &out.join(format!("{h}.png")));
                format!("{h:16} closed landing and depth against KOTOR's {b:.2} -> {a:.2} mm")
            });
            for r in rows {
                println!("{r}");
            }
        }
        Some("zero_to") => {
            // the zero lid on our head, then the shell fitted to KOTOR's piece reached from it a group of values at a time; a sheet
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let out = PathBuf::from(&args[1]);
            std::fs::create_dir_all(&out).unwrap();
            let h = args.get(2).map_or("p_bastilah", |s| s.as_str());
            let k = &kotor.eyes(h)[0];
            let o = &our_eyes(&kit, h, &kotor.frame)[0];
            let ko = kotor_opening(&k).unwrap();
            let oo = o.opening.as_ref().unwrap();
            let zero = head_eyes::lid::Shell::zero();
            let (fitted, miss) = fit_shell(k, &ko, &zero);
            println!("{h}: shell against KOTOR's piece on KOTOR's head {miss:.2} mm");
            println!("{fitted:?}");
            // the hinge solved for the fitted shell on our head, kept for every step
            let mut w0 = fitted.wedge(oo);
            w0.hinge_height = k.pivot[1] + k.frame.c[1] - o.frame.c[1];
            w0.hinge_depth = k.pivot[2] + k.frame.c[2] - o.frame.c[2];
            let (w1, b, a, _, _) = solve_hinge(k, &ko, o, oo, &w0);
            println!("hinge solved: closed landing and depth against KOTOR's {b:.2} -> {a:.2} mm");
            // the steps: zero, then the lid's body, then the lashes, then the ends
            let mut steps: Vec<(&str, head_eyes::lid::Shell)> = vec![("zero", zero)];
            let mut s1 = zero;
            s1.places = fitted.places;
            for st in 0..3 {
                for p in [0usize, 1, 2, 4] {
                    s1.points[st][p] = fitted.points[st][p];
                }
                s1.points[st][3] = s1.points[st][2];
            }
            steps.push(("body", s1));
            let mut s2 = s1;
            for st in 0..3 {
                s2.points[st][3] = fitted.points[st][3];
            }
            steps.push(("lashes", s2));
            steps.push(("ends", fitted));
            let flat = |tris: &[Tri], colour: [f64; 3]| -> Vec<Paint> { tris.iter().map(|t| Paint { t: *t, uv: [[0.0; 2]; 3], tex: None, colour }).collect() };
            let pic = 300u32;
            let cols: [(f64, f64, u8); 6] = [(0.0, 90.0, 0), (0.0, 50.0, 0), (0.0, 0.0, 1), (35.0, 20.0, 1), (0.0, 0.0, 2), (35.0, 20.0, 2)];
            let mut img = image::RgbImage::from_pixel(pic * cols.len() as u32, pic * (steps.len() as u32 + 1), image::Rgb([255, 255, 255]));
            let mut rows: Vec<(Vec<Tri>, Vec<Tri>, bool)> = vec![(k.lid.clone(), k.lid_closed.clone(), false)];
            for (_, sh) in &steps {
                let mut w = sh.wedge(oo);
                w.hinge_height = w1.hinge_height;
                w.hinge_depth = w1.hinge_depth;
                let lid = head_eyes::lid::build_wedge(oo, &w);
                let tris = |ps: &[P3]| -> Vec<Tri> { lid.triangles.iter().map(|t| t.map(|i| ps[i as usize])).collect() };
                rows.push((tris(&lid.positions), tris(&lid.turned(lid.closed_turn)), true));
            }
            for (r, (open, closed, ours)) in rows.iter().enumerate() {
                let (skin, ball) = if *ours { (&o.skin_wide, &o.ball) } else { (&k.skin_wide, &k.ball) };
                let colour = if *ours { [150.0, 80.0, 170.0] } else { [220.0, 60.0, 60.0] };
                for (c, &(yaw, pitch, kind)) in cols.iter().enumerate() {
                    let mut all = flat(if kind == 2 { closed } else { open }, colour);
                    if kind > 0 {
                        all.extend(flat(skin, [205.0, 170.0, 150.0]));
                        all.extend(flat(ball, [235.0, 235.0, 235.0]));
                    }
                    let cam = Camera { yaw, pitch, centre: [2.0, 2.0, 8.0], half: if kind == 0 { 22.0 } else { 17.0 }, near: 200.0 };
                    image::imageops::overlay(&mut img, &render(&all, &[], cam, pic), (c as u32 * pic) as i64, (r as u32 * pic) as i64);
                }
            }
            img.save(out.join(format!("{h}.png"))).unwrap();
        }
        Some("wedges") => {
            // the wedge fitted to KOTOR's piece on each head named, from Bastila's, then put on our head with its hinge solved; a sheet per
            // head and the numbers
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let out = PathBuf::from(&args[1]);
            std::fs::create_dir_all(&out).unwrap();
            let picked: Vec<String> = args[2..].to_vec();
            let start = bastila_wedge(&kotor.eyes("p_bastilah")[0], &our_eyes(&kit, "p_bastilah", &kotor.frame)[0]);
            let rows = par_map(picked.len(), |i| {
                let h = &picked[i];
                let k = &kotor.eyes(h)[0];
                let o = &our_eyes(&kit, h, &kotor.frame)[0];
                let ko = kotor_opening(&k).unwrap();
                let oo = o.opening.as_ref().unwrap();
                let (fitted, fit_miss) = fit_wedge(k, &ko, &start);
                // the hinge where KOTOR's stands round our eyeball's centre, then solved against KOTOR's closed piece
                let mut w0 = fitted;
                w0.hinge_height = k.pivot[1] + k.frame.c[1] - o.frame.c[1];
                w0.hinge_depth = k.pivot[2] + k.frame.c[2] - o.frame.c[2];
                let (w1, sit_before, sit_after, target, ours) = solve_hinge(k, &ko, o, oo, &w0);
                sheet(k, &ko, o, oo, &w1, &out.join(format!("{h}.png")));
                (h.clone(), fit_miss, sit_before, sit_after, target, ours)
            });
            for (h, fit_miss, b, a, target, ours) in &rows {
                println!("{h:16} shape against KOTOR's on KOTOR's head {fit_miss:.2} mm; closed landing and depth against KOTOR's {b:.2} -> {a:.2} mm");
                let show = |name: &str, r: &[[f64; 3]; 5]| println!("    {name:6} {}", r.iter().map(|c| format!("{:5.1} {:5.1} {:5.1}", c[0], c[1], c[2])).collect::<Vec<_>>().join(" | "));
                show("KOTOR", target);
                show("ours", ours);
            }
        }
        Some("sit") => {
            // how the piece sits against its own opening, KOTOR's on KOTOR's head and our wedge on ours, before and after the hinge is
            // solved so that the closed piece lands against our lower edge as KOTOR's does against its own; pictures of both
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let out = PathBuf::from(&args[1]);
            std::fs::create_dir_all(&out).unwrap();
            let h = args.get(2).map_or("p_bastilah", |s| s.as_str());
            let k = &kotor.eyes(h)[0];
            let o = &our_eyes(&kit, h, &kotor.frame)[0];
            let ko = kotor_opening(&k).unwrap();
            let oo = o.opening.as_ref().unwrap();
            let target = relations(&k.skin, &k.ball, &k.lid, &k.lid_closed, &ko);
            let w0 = bastila_wedge(k, o);
            // the closed piece turned about the hinge line tilted by `tilt` degrees about the vertical (the outer end swinging further
            // forward when positive)
            let closed_of = |lid: &head_eyes::lid::Lid, tilt: f64| -> Vec<P3> {
                let (sy, cy) = tilt.to_radians().sin_cos();
                let axis = [cy, 0.0, -sy];
                lid.positions.iter().map(|&p| turn(p, lid.pivot, axis, lid.closed_turn)).collect()
            };
            let of_t = |w: &head_eyes::lid::Wedge, tilt: f64| {
                let lid = head_eyes::lid::build_wedge(oo, w);
                let tris = |ps: &[P3]| -> Vec<Tri> { lid.triangles.iter().map(|t| t.map(|i| ps[i as usize])).collect() };
                relations(&o.skin, &o.ball, &tris(&lid.positions), &tris(&closed_of(&lid, tilt)), oo)
            };
            let of = |w: &head_eyes::lid::Wedge| of_t(w, 0.0);
            // the miss of the closed piece's landing and depth against KOTOR's, in mm; a station where either does not show counts 3 mm
            let miss = |r: &[[f64; 3]; 5]| -> f64 {
                (0..5).map(|i| (1..3).map(|c| { let d = r[i][c] - target[i][c]; if d.is_finite() { d.abs() } else { 3.0 } }).sum::<f64>()).sum::<f64>() / 10.0
            };
            let mut best = (w0, miss(&of(&w0)));
            for step in [2.0, 1.0, 0.5, 0.25] {
                loop {
                    let mut moved = false;
                    for (dh, dd) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                        let mut w = best.0;
                        w.hinge_height += dh * step;
                        w.hinge_depth += dd * step;
                        let m = miss(&of(&w));
                        if m < best.1 - 1e-3 {
                            best = (w, m);
                            moved = true;
                        }
                    }
                    if !moved {
                        break;
                    }
                }
            }
            let w1 = best.0;
            // the same with the hinge line's tilt as a third setting
            let mut best3 = (w1, 0.0, best.1);
            for step in [8.0f64, 4.0, 2.0, 1.0, 0.5, 0.25] {
                loop {
                    let mut moved = false;
                    for (dh, dd, dt) in [(1.0, 0.0, 0.0), (-1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, -1.0, 0.0), (0.0, 0.0, 1.0), (0.0, 0.0, -1.0)] {
                        let mut w = best3.0;
                        w.hinge_height += dh * step.min(2.0);
                        w.hinge_depth += dd * step.min(2.0);
                        let tilt = best3.1 + dt * step * 2.0;
                        let m = miss(&of_t(&w, tilt));
                        if m < best3.2 - 1e-3 {
                            best3 = (w, tilt, m);
                            moved = true;
                        }
                    }
                    if !moved {
                        break;
                    }
                }
            }
            println!("{h}: per station from inner to outer, open hang below the upper edge, closed lowest point against the lower edge, closed front against the lower lid's skin (mm)");
            let show = |name: &str, r: &[[f64; 3]; 5]| println!("{name:22} {}", r.iter().map(|c| format!("{:5.1} {:5.1} {:5.1}", c[0], c[1], c[2])).collect::<Vec<_>>().join(" | "));
            show("KOTOR", &target);
            show("ours, KOTOR's hinge", &of(&w0));
            show("ours, solved hinge", &of(&w1));
            show("ours, solved and tilted", &of_t(&best3.0, best3.1));
            // the opening itself: how far the skin just below the lower edge stands in front of the upper edge, and the opening's height
            for (name, skin, ball, op) in [("KOTOR", &k.skin, &k.ball, &ko), ("ours", &o.skin, &o.ball, oo)] {
                let bare = Depth::scene(skin, ball, &[]);
                let n = bare.n;
                let cells: Vec<String> = [0.2, 0.35, 0.5, 0.65, 0.8]
                    .iter()
                    .map(|t| {
                        let i = (t * (op.upper.len() - 1) as f64).round() as usize;
                        let (up, lo) = (op.upper[i], op.lower[i]);
                        let col = ((up[0] + HALF) / PX).floor() as usize;
                        let jl = ((HALF - lo[1]) / PX).floor() as usize;
                        let skin_z = (jl..(jl + (2.0 / PX) as usize).min(n)).map(|jj| bare.z[jj * n + col]).find(|z| z.is_finite()).unwrap_or(f64::NAN);
                        format!("lower lid {:5.1} in front, height {:4.1}", skin_z - up[2], up[1] - lo[1])
                    })
                    .collect();
                println!("{name:6} opening: {}", cells.join(" | "));
            }
            println!("tilted: hinge {:.1} {:.1}, tilt {:.1} degrees, miss {:.2} mm", best3.0.hinge_height, best3.0.hinge_depth, best3.1, best3.2);
            println!("hinge (above, in front of our eyeball's centre): KOTOR's {:.1} {:.1}, solved {:.1} {:.1}; miss {:.2} -> {:.2} mm", w0.hinge_height, w0.hinge_depth, w1.hinge_height, w1.hinge_depth, miss(&of(&w0)), best.1);
            // pictures: front and three quarters, open and closed, KOTOR and ours with both hinges, each where it stands in its own face
            let flat = |tris: &[Tri], colour: [f64; 3]| -> Vec<Paint> { tris.iter().map(|t| Paint { t: *t, uv: [[0.0; 2]; 3], tex: None, colour }).collect() };
            let pic = 320u32;
            let views = [(0.0, 0.0), (35.0, 20.0), (0.0, 50.0), (90.0, 0.0)];
            let mut sheet = image::RgbImage::from_pixel(pic * 2 * views.len() as u32, pic * 3, image::Rgb([255, 255, 255]));
            for (r, w) in [None, Some(w0), Some(w1)].iter().enumerate() {
                for (half, closed) in [false, true].into_iter().enumerate() {
                    let (skin, ball, lid): (Vec<Tri>, Vec<Tri>, Vec<Tri>) = match w {
                        None => (k.skin_wide.clone(), k.ball.clone(), if closed { k.lid_closed.clone() } else { k.lid.clone() }),
                        Some(w) => {
                            let lid = head_eyes::lid::build_wedge(oo, w);
                            let ps = if closed { lid.turned(lid.closed_turn) } else { lid.positions.clone() };
                            (o.skin_wide.clone(), o.ball.clone(), lid.triangles.iter().map(|t| t.map(|i| ps[i as usize])).collect())
                        }
                    };
                    let mut all = flat(&skin, [205.0, 170.0, 150.0]);
                    all.extend(flat(&ball, [235.0, 235.0, 235.0]));
                    all.extend(flat(&lid, if w.is_none() { [220.0, 60.0, 60.0] } else { [150.0, 80.0, 170.0] }));
                    for (c, &(yaw, pitch)) in views.iter().enumerate() {
                        let cam = Camera { yaw, pitch, centre: [2.0, 2.0, 8.0], half: 18.0, near: if yaw > 60.0 { 14.0 } else { 200.0 } };
                        image::imageops::overlay(&mut sheet, &render(&all, &[], cam, pic), ((half * views.len() + c) as u32 * pic) as i64, (r as u32 * pic) as i64);
                    }
                }
            }
            sheet.save(out.join(format!("{h}.png"))).unwrap();
        }
        Some("upper_demo") => {
            // Bastila's lid from the sliders set by hand, against the wedge read off her KOTOR corners (wedge3): KOTOR's, the wedge and
            // the slider lid, each alone and with the skin, from above, 50 degrees, the front, the side and three quarters
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let out = PathBuf::from(&args[1]);
            std::fs::create_dir_all(&out).unwrap();
            let h = "p_bastilah";
            let k = &kotor.eyes(h)[0];
            let o = &our_eyes(&kit, h, &kotor.frame)[0];
            let w = bastila_wedge(k, o);
            let mut u = bastila_upper();
            u.hinge_height = w.hinge_height;
            u.hinge_depth = w.hinge_depth;
            let oo = o.opening.as_ref().unwrap();
            let flat = |tris: &[Tri], colour: [f64; 3]| -> Vec<Paint> { tris.iter().map(|t| Paint { t: *t, uv: [[0.0; 2]; 3], tex: None, colour }).collect() };
            let views = [(0.0, 90.0), (0.0, 50.0), (0.0, 0.0), (90.0, 0.0), (35.0, 20.0)];
            let pic = 320u32;
            for closed in [false, true] {
                let mut sheet = image::RgbImage::from_pixel(pic * views.len() as u32, pic * 6, image::Rgb([255, 255, 255]));
                let kl_tris = if closed { &k.lid_closed } else { &k.lid };
                let mut rows: Vec<(Vec<Tri>, [f64; 3], bool)> = vec![(kl_tris.clone(), [220.0, 60.0, 60.0], false)];
                for lid in [head_eyes::lid::build_wedge(oo, &w), head_eyes::lid::build_upper(oo, &u)] {
                    let (op_l, cl_l) = o.lid_in(&lid, &k.frame);
                    rows.push((if closed { cl_l } else { op_l }, [150.0, 80.0, 170.0], true));
                }
                for (r, (tris, colour, ours)) in rows.iter().enumerate() {
                    for (c, &(yaw, pitch)) in views.iter().enumerate() {
                        let cam = Camera { yaw, pitch, centre: [2.0, 2.0, 8.0], half: 24.0, near: 200.0 };
                        let alone = render(&flat(tris, *colour), &[], cam, pic);
                        image::imageops::overlay(&mut sheet, &alone, (c as u32 * pic) as i64, (2 * r as u32 * pic) as i64);
                        let (skin, ball) = if *ours { (o.moved(&o.skin_wide, &k.frame), o.moved(&o.ball, &k.frame)) } else { (k.skin_wide.clone(), k.ball.clone()) };
                        let mut all = flat(&skin, [205.0, 170.0, 150.0]);
                        all.extend(flat(&ball, [235.0, 235.0, 235.0]));
                        all.extend(flat(tris, *colour));
                        let cam = Camera { near: if yaw > 60.0 { 14.0 } else { 200.0 }, ..cam };
                        image::imageops::overlay(&mut sheet, &render(&all, &[], cam, pic), (c as u32 * pic) as i64, ((2 * r + 1) as u32 * pic) as i64);
                    }
                }
                sheet.save(out.join(if closed { "closed.png" } else { "open.png" })).unwrap();
            }
            for (i, (name, ..)) in head_eyes::lid::UPPER_SLIDERS.iter().enumerate() {
                println!("{name}: {:.2}", u.values()[i]);
            }
        }
        Some("upper_fit") => {
            // the slider lid searched per head against KOTOR's by what shows of the lid (`Seen`), starting from Bastila's values (or the
            // closest of the heads in env `STARTS`, a values.json) and pulled toward the start (env `PULL`, by default `PULL`), on
            // KOTOR's head with KOTOR's hinge; then the hinge solved on our head, a sheet per head and the values in `values.json`
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let out = PathBuf::from(&args[1]);
            std::fs::create_dir_all(&out).unwrap();
            let picked: Vec<String> = args[2..].to_vec();
            let starts: Vec<head_eyes::lid::Upper> = std::env::var("STARTS")
                .ok()
                .and_then(|f| std::fs::read(f).ok())
                .and_then(|b| serde_json::from_slice::<std::collections::BTreeMap<String, Vec<f64>>>(&b).ok())
                .map(|m| m.values().map(|v| head_eyes::lid::Upper::from_values(v)).collect())
                .unwrap_or_default();
            let pull_by: f64 = std::env::var("PULL").ok().and_then(|v| v.parse().ok()).unwrap_or(PULL);
            let plan_by: f64 = std::env::var("PLAN_W").ok().and_then(|v| v.parse().ok()).unwrap_or(PLAN_WEIGHT);
            let rows = par_map(picked.len(), |i| {
                let h = &picked[i];
                let k = &kotor.eyes(h)[0];
                let o = &our_eyes(&kit, h, &kotor.frame)[0];
                let ko = kotor_opening(&k)?;
                let oo = o.opening.as_ref()?;
                let seen = Seen::new(&k.skin, &k.ball);
                let target = seen.look(&k.lid, &k.lid_closed);
                let k_plan = plan(&k.lid);
                // what shows, per view, then the plan's two ends weighed by `plan_by`
                let of = |u: &head_eyes::lid::Upper| -> [f64; SEEN_VIEWS + 2] {
                    let mut u = *u;
                    u.hinge_height = k.pivot[1];
                    u.hinge_depth = k.pivot[2];
                    let lid = head_eyes::lid::build_upper(&ko, &u);
                    let tris = |ps: &[P3]| -> Vec<Tri> { lid.triangles.iter().map(|t| t.map(|i| ps[i as usize])).collect() };
                    let open = tris(&lid.positions);
                    let m = seen.miss(&target, &seen.look(&open, &tris(&lid.turned(lid.closed_turn))));
                    let e = plan_ends(&k_plan, &plan(&open));
                    [m[0], m[1], m[2], m[3], plan_by * e[0], plan_by * e[1]]
                };
                let t0 = std::time::Instant::now();
                let before = of(&bastila_upper());
                if i == 0 {
                    eprintln!("one evaluation: {:?}", t0.elapsed());
                }
                // the start: Bastila's values, or the closest of the heads in env `STARTS` (a values.json)
                let start = starts
                    .iter()
                    .copied()
                    .chain([bastila_upper()])
                    .min_by(|a, b| of(a).iter().sum::<f64>().total_cmp(&of(b).iter().sum::<f64>()))
                    .unwrap();
                let prior = start.values();
                let pull = |u: &head_eyes::lid::Upper| -> f64 {
                    let v = u.values();
                    (0..head_eyes::lid::UPPER_COUNT - 2).map(|s| ((v[s] - prior[s]) / (head_eyes::lid::UPPER_SLIDERS[s].3 - head_eyes::lid::UPPER_SLIDERS[s].2)).powi(2)).sum::<f64>()
                };
                let (u, after) = fit_upper(&start, &|u| of(u).iter().sum::<f64>() / SEEN_VIEWS as f64 + pull_by * pull(u));
                let make = |op: &head_eyes::lid::Opening, hh: f64, hd: f64| {
                    let mut v = u;
                    v.hinge_height = hh;
                    v.hinge_depth = hd;
                    head_eyes::lid::build_upper(op, &v)
                };
                let (hinge, ..) = solve_hinge_of(k, &ko, o, oo, &make, [k.pivot[1] + k.frame.c[1] - o.frame.c[1], k.pivot[2] + k.frame.c[2] - o.frame.c[2]]);
                sheet_of(k, &ko, o, oo, &make, hinge, &out.join(format!("{h}.png")));
                let mut u = u;
                u.hinge_height = hinge[0];
                u.hinge_depth = hinge[1];
                Some((before, of(&u), after, u))
            });
            let mut values = serde_json::Map::new();
            println!("per view, the band the visible lids disagree on (mm): open from the front, above and the side, closed from the front; then the plan from above at the inner and the outer end, weighed");
            for (h, r) in picked.iter().zip(&rows) {
                let Some((before, now, after, u)) = r else {
                    println!("{h}: no opening");
                    continue;
                };
                let f = |v: &[f64; SEEN_VIEWS + 2]| v.iter().map(|x| format!("{x:4.2}")).collect::<Vec<_>>().join(" ");
                println!("{h:16} Bastila's values {}  searched {}  (mean {after:.2})", f(before), f(now));
                values.insert(h.clone(), json!(u.values().to_vec()));
            }
            std::fs::write(out.join("values.json"), serde_json::to_string_pretty(&values).unwrap()).unwrap();
        }
        Some("plans") => {
            // each head's lid alone from above, KOTOR's (red, filled) against ours on KOTOR's opening (purple outline), one column per
            // values.json given, after the sheet's path: `plans <out.png> <values.json> ...`, the heads of the first values.json
            let sets: Vec<std::collections::BTreeMap<String, Vec<f64>>> = args[2..].iter().map(|f| serde_json::from_slice(&std::fs::read(f).unwrap()).unwrap()).collect();
            let heads: Vec<String> = sets[0].keys().cloned().collect();
            let tiles = par_map(heads.len(), |i| {
                let h = &heads[i];
                let k = &kotor.eyes(h)[0];
                let ko = kotor_opening(&k);
                let k_plan = plan(&k.lid);
                let pts = k.lid.iter().flatten();
                eprintln!("{h}: KOTOR's lid x {:.1}..{:.1} z {:.1}..{:.1}", pts.clone().map(|p| p[0]).fold(f64::MAX, f64::min), pts.clone().map(|p| p[0]).fold(f64::MIN, f64::max), pts.clone().map(|p| p[2]).fold(f64::MAX, f64::min), pts.map(|p| p[2]).fold(f64::MIN, f64::max));
                let corners = ko.as_ref().map_or([0.0; 2], |op| [op.upper[0][0], op.upper[op.upper.len() - 1][0]]);
                sets.iter()
                    .map(|set| {
                        let mut ours = Vec::new();
                        let mut label = h.clone();
                        if let (Some(op), Some(v)) = (&ko, set.get(h)) {
                            let lid = head_eyes::lid::build_upper(op, &head_eyes::lid::Upper::from_values(v));
                            let tris: Vec<Tri> = lid.triangles.iter().map(|t| t.map(|i| lid.positions[i as usize])).collect();
                            ours = plan(&tris);
                            let e = plan_ends(&k_plan, &ours);
                            label = format!("{h} {:.1} {:.1}", e[0], e[1]).replace('.', "_");
                        }
                        plan_picture(&[(&k_plan, [220, 60, 60], true), (&ours, [120, 50, 160], false)], corners, &label)
                    })
                    .collect::<Vec<_>>()
            });
            let (w, h) = (tiles[0][0].width(), tiles[0][0].height());
            let mut sheet = image::RgbImage::from_pixel((w + 6) * sets.len() as u32, (h + 6) * heads.len() as u32, image::Rgb([60, 60, 60]));
            for (r, row) in tiles.iter().enumerate() {
                for (c, t) in row.iter().enumerate() {
                    image::imageops::overlay(&mut sheet, t, (c as u32 * (w + 6)) as i64, (r as u32 * (h + 6)) as i64);
                }
            }
            sheet.save(&args[1]).unwrap();
        }
        Some("wedge_demo") => {
            // Bastila's piece as a few-corner wedge: its corners read off KOTOR's piece round KOTOR's line, rebuilt round our line on our
            // head, and the same with shorter lashes
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let out = PathBuf::from(&args[1]);
            std::fs::create_dir_all(&out).unwrap();
            let h = "p_bastilah";
            let k = &kotor.eyes(h)[0];
            let o = &our_eyes(&kit, h, &kotor.frame)[0];
            let mut w = bastila_wedge(k, o);
            println!("{w:?}");
            let oo = o.opening.as_ref().unwrap();
            // shorter lashes: each lash tip 30% of the way from its root, and the tips brought in with them
            let short = {
                let mut s = w;
                for st in s.points.iter_mut() {
                    let r = st[2];
                    st[3] = [0, 1, 2].map(|c| r[c] + 0.3 * (st[3][c] - r[c]));
                }
                s.tips[0] = [s.tips[0][0] * 0.4, s.tips[0][1] * 0.5 + s.points[0][2][1] * 0.5, s.tips[0][2]];
                s.tips[1] = [s.tips[1][0] * 0.4, s.tips[1][1] * 0.5 + s.points[2][2][1] * 0.5, s.tips[1][2]];
                s
            };
            let flat = |tris: &[Tri], colour: [f64; 3]| -> Vec<Paint> { tris.iter().map(|t| Paint { t: *t, uv: [[0.0; 2]; 3], tex: None, colour }).collect() };
            let views = [(0.0, 90.0), (0.0, 50.0), (0.0, 0.0), (90.0, 0.0), (35.0, 20.0)];
            let pic = 320u32;
            for closed in [false, true] {
                let mut sheet = image::RgbImage::from_pixel(pic * views.len() as u32, pic * 6, image::Rgb([255, 255, 255]));
                let kl_tris = if closed { &k.lid_closed } else { &k.lid };
                let mut rows: Vec<(Vec<Tri>, [f64; 3], bool)> = vec![(kl_tris.clone(), [220.0, 60.0, 60.0], false)];
                for ws in [w, short] {
                    let lid = head_eyes::lid::build_wedge(oo, &ws);
                    let (op_l, cl_l) = o.lid_in(&lid, &k.frame);
                    rows.push((if closed { cl_l } else { op_l }, [150.0, 80.0, 170.0], true));
                }
                for (r, (tris, colour, ours)) in rows.iter().enumerate() {
                    for (c, &(yaw, pitch)) in views.iter().enumerate() {
                        let cam = Camera { yaw, pitch, centre: [2.0, 2.0, 8.0], half: 24.0, near: 200.0 };
                        let alone = render(&flat(tris, *colour), &[], cam, pic);
                        image::imageops::overlay(&mut sheet, &alone, (c as u32 * pic) as i64, (2 * r as u32 * pic) as i64);
                        let (skin, ball) = if *ours { (o.moved(&o.skin_wide, &k.frame), o.moved(&o.ball, &k.frame)) } else { (k.skin_wide.clone(), k.ball.clone()) };
                        let mut all = flat(&skin, [205.0, 170.0, 150.0]);
                        all.extend(flat(&ball, [235.0, 235.0, 235.0]));
                        all.extend(flat(tris, *colour));
                        let cam = Camera { near: if yaw > 60.0 { 14.0 } else { 200.0 }, ..cam };
                        image::imageops::overlay(&mut sheet, &render(&all, &[], cam, pic), (c as u32 * pic) as i64, ((2 * r + 1) as u32 * pic) as i64);
                    }
                }
                sheet.save(out.join(if closed { "closed.png" } else { "open.png" })).unwrap();
            }
            w.hinge_height = 0.0;
        }
        Some("edges") => {
            // KOTOR's opening on each head named: the upper and lower edges every 2 mm across, and the line the lid is placed round
            for h in &args[1..] {
                let k = &kotor.eyes(h)[0];
                let Some(op) = kotor_opening(&k) else { continue };
                let line = head_eyes::lid::Line::new(&op);
                println!("{h}: x, upper edge y z, lower edge y, line z y");
                for (u, l) in op.upper.iter().zip(&op.lower).step_by(20) {
                    let a = line.at(u[0]);
                    println!("  {:6.1} | {:6.1} {:6.1} | {:6.1} | {:6.1} {:6.1}", u[0], u[1], u[2], l[1], a[0], a[1]);
                }
            }
        }
        Some("parts") => {
            // the connected parts of KOTOR's eyeball and skin near the eye on each head named: triangles and extent (mm)
            for h in &args[1..] {
                let k = &kotor.eyes(h)[0];
                for (name, tris) in [("ball", &k.ball), ("skin", &k.skin)] {
                    let ids = pieces(tris);
                    let n = ids.iter().copied().max().map_or(0, |m| m + 1);
                    println!("{h} {name}: {} triangles", tris.len());
                    for p in 0..n {
                        let pts: Vec<P3> = tris.iter().zip(&ids).filter(|(_, i)| **i == p).flat_map(|(t, _)| *t).collect();
                        if pts.is_empty() {
                            continue;
                        }
                        let lo = [0, 1, 2].map(|c| pts.iter().map(|q| q[c]).fold(f64::MAX, f64::min));
                        let hi = [0, 1, 2].map(|c| pts.iter().map(|q| q[c]).fold(f64::MIN, f64::max));
                        println!("  part {p}: {} triangles, x {:.1}..{:.1} y {:.1}..{:.1} z {:.1}..{:.1}", pts.len() / 3, lo[0], hi[0], lo[1], hi[1], lo[2], hi[2]);
                    }
                }
            }
        }
        Some("dump") => {
            // KOTOR's piece on the eye on the character's left: its corners and faces, in the eye's frame (mm)
            for h in &args[1..] {
                let k = &kotor.eyes(h)[0];
                let mut pts: Vec<P3> = Vec::new();
                let mut faces = Vec::new();
                for t in &k.lid {
                    let ids = t.map(|p| match pts.iter().position(|q| norm(sub(*q, p)) < 1e-3) {
                        Some(i) => i,
                        None => {
                            pts.push(p);
                            pts.len() - 1
                        }
                    });
                    faces.push(ids);
                }
                let op = kotor_opening(&k);
                println!("{h}: {} corners, {} triangles; opening from x {:?}", pts.len(), faces.len(), op.map(|o| (o.upper[0][0], o.upper[o.upper.len() - 1][0])));
                for (i, p) in pts.iter().enumerate() {
                    println!("  {i:2}: x {:6.1} y {:6.1} z {:6.1}", p[0], p[1], p[2]);
                }
                println!("  faces: {:?}", faces);
            }
        }
        Some("profile") => {
            // each piece's front-most point along the lid, every mm across its whole width, in KOTOR's eye frame (ours moved there)
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let values: serde_json::Value = std::fs::read(&args[1]).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(serde_json::json!({}));
            for h in &args[2..] {
                let k = &kotor.eyes(h)[0];
                let o = &our_eyes(&kit, h, &kotor.frame)[0];
                let (Some(ko), Some(oo)) = (kotor_opening(&k), o.opening.as_ref()) else { continue };
                let lid = build(oo, &shape_of(&values, h));
                let d = [o.frame.c[0] - k.frame.c[0], o.frame.c[1] - k.frame.c[1], o.frame.c[2] - k.frame.c[2]];
                let ours: Vec<Tri> = lid.triangles.iter().map(|t| t.map(|i| { let p = lid.positions[i as usize]; [p[0] + d[0], p[1] + d[1], p[2] + d[2]] })).collect();
                let (x0, x1) = (ko.upper[0][0], ko.upper[ko.upper.len() - 1][0]);
                println!("{h}: KOTOR's opening from x {x0:.1} to {x1:.1}");
                let kl = head_eyes::lid::Line::new(&ko);
                let ol = head_eyes::lid::Line::new(oo);
                println!("{:>6} {:>6} | {:>17} | {:>17} | {:>11} | {:>11} | {:>11} {:>11}", "x", "t", "KOTOR tip z y", "ours tip z y", "arch z y", "line z y", "K - line", "O - Oline");
                let lo = k.lid.iter().flatten().map(|p| p[0]).fold(f64::MAX, f64::min).min(ours.iter().flatten().map(|p| p[0]).fold(f64::MAX, f64::min));
                let hi = k.lid.iter().flatten().map(|p| p[0]).fold(f64::MIN, f64::max).max(ours.iter().flatten().map(|p| p[0]).fold(f64::MIN, f64::max));
                let mut x = lo.ceil();
                while x <= hi {
                    let tip_of = |tris: &[Tri]| section(tris, x + 1.3e-4).iter().flatten().copied().max_by(|a, b| a[0].total_cmp(&b[0]));
                    let tipf = |p: Option<[f64; 2]>| p.map_or(format!("{:>17}", "-"), |p| format!("{:8.1} {:8.1}", p[0], p[1]));
                    let a = arch_at(&ko, x.clamp(x0, x1 - 0.05)).map_or("-".to_string(), |a| format!("{:5.1} {:5.1}", a[0], a[1]));
                    let l = kl.at(x);
                    let lo = ol.at(x - d[0]);
                    let rel = |p: Option<[f64; 2]>, l: [f64; 2]| p.map_or(format!("{:>11}", "-"), |p| format!("{:5.1} {:5.1}", p[0] - l[0], p[1] - l[1]));
                    let (kt, ot) = (tip_of(&k.lid), tip_of(&ours));
                    println!(
                        "{x:6.1} {:6.2} | {} | {} | {a:>11} | {:5.1} {:5.1} | {} {}",
                        (x - x0) / (x1 - x0),
                        tipf(kt),
                        tipf(ot),
                        l[0],
                        l[1],
                        rel(kt, l),
                        rel(ot.map(|p| [p[0] - d[2], p[1] - d[1]]), lo)
                    );
                    x += 1.0;
                }
            }
        }
        Some("pictures") => {
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let values: serde_json::Value = std::fs::read(&args[1]).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(serde_json::json!({}));
            let out = PathBuf::from(&args[2]);
            std::fs::create_dir_all(&out).unwrap();
            let picked: Vec<String> = args[3..].to_vec();
            let sheets = par_map(picked.len(), |i| cut_sheet(&kotor, &kit, &picked[i], &shape_of(&values, &picked[i])));
            let mut all = image::RgbImage::from_pixel(READ_AT.len() as u32 * PIC, picked.len() as u32 * PIC, image::Rgb([255, 255, 255]));
            for (row, (h, sh)) in picked.iter().zip(&sheets).enumerate() {
                sh.save(out.join(format!("cut_{h}.png"))).unwrap();
                image::imageops::overlay(&mut all, sh, 0, (row as u32 * PIC) as i64);
            }
            all.save(out.join("cuts.png")).unwrap();
        }
        Some("extract") => {
            let heads = kotor.heads();
            let rows = par_map(heads.len(), |i| {
                let k = kotor.eyes(&heads[i]);
                k.each_ref().map(|e| {
                    let op = kotor_opening(&e)?;
                    let st = CUT_AT.map(|t| kotor_points(e, &op, t).map(|p| fit_points(e, &op, t, p)));
                    Some((st, [e.pivot[1], e.pivot[2]]))
                })
            });
            let mut out = serde_json::Map::new();
            for (h, r) in heads.iter().zip(&rows) {
                for (e, eye) in r.iter().enumerate() {
                    let Some((st, piv)) = eye else { continue };
                    let f = |p: &Option<Points>| p.map_or("-".to_string(), |p| format!("L {:5.1} {:5.1} F {:5.1} {:5.1} T {:5.1} U {:5.1}", p.l[0], p.l[1], p.f[0], p.f[1], p.t, p.u));
                    println!("{h:20} {e} piv {:5.1} {:5.1} | {}", piv[0], piv[1], st.iter().map(f).collect::<Vec<_>>().join(" | "));
                }
                out.insert(h.clone(), json!(r.iter().map(|eye| eye.as_ref().map(|(st, piv)| json!({
                    "pivot": piv,
                    "stations": st.iter().map(|p| p.map(|p| json!({"l": p.l, "f": p.f, "t": p.t, "u": p.u}))).collect::<Vec<_>>(),
                }))).collect::<Vec<_>>()));
            }
            write_json(&PathBuf::from(&args[1]), &json!(out));
            // the slider values: both eyes' points at the three places, averaged
            let mut values = serde_json::Map::new();
            for (h, r) in heads.iter().zip(&rows) {
                let eyes: Vec<&([Option<Points>; 5], [f64; 2])> = r.iter().flatten().collect();
                if eyes.is_empty() {
                    continue;
                }
                let mut v = Shape::default().values();
                for (pi, si) in [0usize, 2, 4].into_iter().enumerate() {
                    let pts: Vec<Points> = eyes.iter().filter_map(|e| e.0[si]).collect();
                    if pts.is_empty() {
                        continue;
                    }
                    let m = |f: &dyn Fn(&Points) -> f64| pts.iter().map(f).sum::<f64>() / pts.len() as f64;
                    v[pi] = m(&|p| p.l[0]);
                    v[3 + pi] = m(&|p| p.l[1]);
                    v[6 + pi] = m(&|p| p.l[0] - p.r[0]);
                    v[9 + pi] = m(&|p| p.f[1] - p.r[1]);
                    v[12 + pi] = m(&|p| p.r[0] - p.f[0]);
                    v[15 + pi] = m(&|p| p.t);
                    v[18 + pi] = m(&|p| p.u);
                }
                let all: Vec<Points> = eyes.iter().flat_map(|e| e.0.iter().flatten().copied()).collect();
                v[21] = all.iter().map(|p| (p.r[1] - p.l[1]).max(0.0)).sum::<f64>() / all.len().max(1) as f64;
                v[22] = eyes.iter().map(|e| e.1[0]).sum::<f64>() / eyes.len() as f64;
                v[23] = eyes.iter().map(|e| e.1[1]).sum::<f64>() / eyes.len() as f64;
                values.insert(h.clone(), json!(Shape::from_values(&v).values()));
            }
            let names: Vec<&str> = head_eyes::lid::SLIDERS.iter().map(|s| s.0).collect();
            write_json(&PathBuf::from(&args[2]), &json!({"sliders": names, "heads": values}));
        }
        Some("refine") => {
            // the slider values moved to fit KOTOR's cut at every station of both eyes at once, from the values read at three places
            let values: serde_json::Value = serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let heads = kotor.heads();
            let fits = par_map(heads.len(), |i| {
                let h = &heads[i];
                let k = kotor.eyes(h);
                let o = our_eyes(&kit, h, &kotor.frame);
                // KOTOR's cut where it stands in the face, round our opening's edge
                let targets: Vec<(f64, Vec<[f64; 2]>)> = (0..2)
                    .filter_map(|e| Some((e, kotor_opening(&k[e])?, o[e].opening.clone()?)))
                    .flat_map(|(e, ko, oo)| {
                        let (k, o) = (&k[e], &o[e]);
                        READ_AT.map(|t| {
                            let d = face_shift(k, &ko, o, &oo, t);
                            (t, kotor_cut(k, &ko, t).into_iter().map(|p| [p[0] + d[0], p[1] + d[1]]).collect::<Vec<_>>())
                        })
                    })
                    .filter(|(_, c)| c.len() >= 5)
                    .collect();
                let mut start = shape_of(&values, h);
                // the hinge where KOTOR's stands in the face, round our eyeball's centre
                let hinge: Vec<[f64; 2]> = (0..2).filter(|&e| k[e].own_pivot).map(|e| [k[e].pivot[1] + k[e].frame.c[1] - o[e].frame.c[1], k[e].pivot[2] + k[e].frame.c[2] - o[e].frame.c[2]]).collect();
                if !hinge.is_empty() {
                    start.hinge_height = hinge.iter().map(|p| p[0]).sum::<f64>() / hinge.len() as f64;
                    start.hinge_depth = hinge.iter().map(|p| p[1]).sum::<f64>() / hinge.len() as f64;
                    start = Shape::from_values(&start.values());
                }
                if targets.is_empty() || values["heads"][h].is_null() {
                    return None;
                }
                let cost = |s: &Shape| -> f64 {
                    targets
                        .iter()
                        .map(|(t, c)| {
                            let sec = head_eyes::lid::section(s, *t);
                            let o = sample_outline(&sec);
                            // the lash tip, which a person sees first, is held to KOTOR's front-most point
                            let k = tip(c).unwrap();
                            mean_to(&o, c).max(mean_to(c, &o)) + 0.3 * (sec[3][0] - k[0]).hypot(sec[3][1] - k[1])
                        })
                        .sum::<f64>()
                        / targets.len() as f64
                };
                let (mut best, mut best_cost) = (start, cost(&start));
                // the section's sliders only: the hinge and the reach do not change the cut at rest
                for step in [0.5, 0.25, 0.12, 0.06] {
                    loop {
                        let before = best_cost;
                        for k in 0..22 {
                            for dir in [1.0, -1.0] {
                                let mut v = best.values();
                                v[k] += dir * step;
                                let s = Shape::from_values(&v);
                                let c = cost(&s);
                                if c < best_cost - 1e-5 {
                                    (best, best_cost) = (s, c);
                                }
                            }
                        }
                        if best_cost > before - 1e-4 {
                            break;
                        }
                    }
                }
                eprintln!("{h:22} cut fit {:.3} -> {best_cost:.3} mm", cost(&start));
                Some(best)
            });
            let mut out = values.clone();
            for (h, f) in heads.iter().zip(&fits) {
                if let Some(s) = f {
                    out["heads"][h] = json!(s.values());
                }
            }
            write_json(&PathBuf::from(&args[2]), &out);
        }
        Some("arch") => {
            // where our opening's upper edge sits against KOTOR's in the face (head frame), per station: across, up and forward, in mm
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let heads = kotor.heads();
            let rows = par_map(heads.len(), |i| {
                let k = kotor.eyes(&heads[i]);
                let o = our_eyes(&kit, &heads[i], &kotor.frame);
                let (Some(ko), Some(oo)) = (kotor_opening(&k[0]), o[0].opening.clone()) else { return None };
                let at = |op: &head_eyes::lid::Opening, t: f64| -> P3 {
                    let x = op.upper[0][0] + t * (op.upper[op.upper.len() - 1][0] - op.upper[0][0]);
                    let a = arch_at(op, x).unwrap();
                    [x, a[1], a[0]]
                };
                Some(CUT_AT.map(|t| sub(o[0].frame.back(at(&oo, t)), k[0].frame.back(at(&ko, t)))))
            });
            for (h, r) in heads.iter().zip(&rows) {
                if let Some(r) = r {
                    println!("{h:22} {}", r.iter().map(|d| format!("{:5.1}{:5.1}{:5.1}", d[0], d[1], d[2])).collect::<Vec<_>>().join(" |"));
                }
            }
        }
        Some("export") => {
            // each head's two pieces, open and closed, in viewer 2's frame (metres), for a test copy of viewer 2
            let values: serde_json::Value = serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();
            let heads: Vec<String> = if args.len() > 3 { args[3..].to_vec() } else { kotor.heads() };
            write_lids_js(&kotor, &heads, &|h, op| build(op, &shape_of(&values, h)), &args[2]);
        }
        Some("export_upper") => {
            // the slider lid of each head in `upper_fit`'s values.json, the same way, for a test copy of viewer 2
            let values: std::collections::BTreeMap<String, Vec<f64>> = serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();
            let heads: Vec<String> = values.keys().cloned().collect();
            if std::env::var("OLD_EXPORT").is_ok() {
                write_lids_js(&kotor, &heads, &|h, op| head_eyes::lid::build_upper(op, &head_eyes::lid::Upper::from_values(&values[h])), &args[2]);
            } else {
                write_upper_js(&kotor, &heads, &values, &args[2]);
            }
        }
        Some("noise") => {
            // KOTOR's left eye against its own right eye (both in their own frames, the right one mirrored)
            let heads = kotor.heads();
            let rows = par_map(heads.len(), |i| {
                let k = kotor.eyes(&heads[i]);
                let (Some(a), Some(b)) = (kotor_opening(&k[0]), kotor_opening(&k[1])) else {
                    return ([None, None], [0.0; NR]);
                };
                ([Some(READ_AT.map(|t| cuts(&k[0], &a, &Other::Kotor(&k[1]), &b, &k[1].lid, t).map(|(x, y)| station(&x, &y)).unwrap_or_default())), None], [0.0; NR])
            });
            report(&kotor, &heads, &rows, &args[1]);
        }
        _ => panic!("usage: r149_lid_cut look <out dir> <head> ... | cut <values.json> <out.json>"),
    }
}

/// Each head's two slider lids placed on our head by `lid::upper_on_head`, the same code the browser runs, as `write_lids_js` writes
/// them.
fn write_upper_js(kotor: &Kotor, heads: &[String], values: &std::collections::BTreeMap<String, Vec<f64>>, out: &str) {
    let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
    let base = head_readings::io::f64s(&data_dir().join("sliders/input/base_eyes.bin"));
    let fr = head_eyes::lid::HeadFrame::from_eyes([base[0], base[1], base[2]], [base[3], base[4], base[5]]);
    let _ = kotor;
    let tris: Vec<[u32; 3]> = kit.triangles().chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    let all = par_map(heads.len(), |i| {
        let h = &heads[i];
        let raw: Vec<P3> = kit.build(h).chunks_exact(3).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
        let mut balls = head_readings::eyeballs::ellipsoids(&raw).to_vec();
        // the eye at +x first, as `our_eyes` orders them
        if fr.local(balls[0].centre)[0] < 0.0 {
            balls.swap(0, 1);
        }
        let u = head_eyes::lid::Upper::from_values(&values[h]);
        let round = |p: P3| p.map(|x| (x * 1e6).round() / 1e6);
        let eyes: Vec<serde_json::Value> = balls
            .iter()
            .filter_map(|b| {
                let l = head_eyes::lid::upper_on_head(&raw, &tris, &fr, b, &u)?;
                let tris: Vec<u32> = l.triangles.iter().flatten().copied().collect();
                Some(json!({ "positions": l.positions.iter().flat_map(|&p| round(p)).collect::<Vec<f64>>(), "triangles": tris, "pivot": l.pivot, "axis": l.axis, "closed_deg": l.closed_turn }))
            })
            .collect();
        (h.clone(), json!(eyes))
    });
    let map: serde_json::Map<String, serde_json::Value> = all.into_iter().collect();
    std::fs::write(out, format!("window.WEDGE = {};\n", serde_json::Value::Object(map))).unwrap();
}

/// Each head's two lids, built on our openings by `make`, in viewer 2's frame (metres), as a script that sets `window.WEDGE`.
fn write_lids_js(kotor: &Kotor, heads: &[String], make: &(dyn Fn(&str, &head_eyes::lid::Opening) -> head_eyes::lid::Lid + Sync), out: &str) {
    let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
    let fr = kotor.frame;
    let all = par_map(heads.len(), |i| {
        let h = &heads[i];
        let o = our_eyes(&kit, h, &fr);
        let eyes: Vec<serde_json::Value> = o
            .iter()
            .filter_map(|e| {
                let lid = make(h, e.opening.as_ref()?);
                let world = |p: P3| fr.world(e.frame.back(p));
                let flat = |ps: &[P3]| ps.iter().flat_map(|&p| world(p)).map(|x| (x * 1e6).round() / 1e6).collect::<Vec<f64>>();
                let tris: Vec<u32> = lid.triangles.iter().flat_map(|t| if e.frame.mx > 0.0 { [t[0], t[1], t[2]] } else { [t[0], t[2], t[1]] }).collect();
                // the blink axis in viewer 2's frame, turned so that a right-handed turn by the closing angle closes the piece
                let pivot = world(lid.pivot);
                let mut axis = sub(world(add(lid.pivot, [1.0, 0.0, 0.0])), pivot);
                axis = scale(axis, 1.0 / norm(axis));
                let front = lid.positions.iter().copied().fold([0.0, 0.0, f64::MIN], |a, p| if p[2] > a[2] { p } else { a });
                let want = world(head_eyes::lid::turn(front, lid.pivot, lid.closed_turn));
                if norm(sub(turn(world(front), pivot, axis, lid.closed_turn), want)) > norm(sub(turn(world(front), pivot, axis, -lid.closed_turn), want)) {
                    axis = scale(axis, -1.0);
                }
                Some(json!({ "positions": flat(&lid.positions), "triangles": tris, "pivot": pivot, "axis": axis, "closed_deg": lid.closed_turn }))
            })
            .collect();
        (h.clone(), json!(eyes))
    });
    let map: serde_json::Map<String, serde_json::Value> = all.into_iter().collect();
    std::fs::write(out, format!("window.WEDGE = {};\n", serde_json::Value::Object(map))).unwrap();
}

fn shape_of(values: &serde_json::Value, h: &str) -> Shape {
    match values["heads"][h].as_array() {
        Some(a) => Shape::from_values(&a.iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>()),
        None => Shape::default(),
    }
}

/// One head's cuts on the eye on the character's left, a tile per station, each round its own opening's edge (the cross): KOTOR's
/// skin light grey, eyeball light blue and piece green, ours dark grey, blue and red, on a 1 mm grid (5 mm darker).
fn cut_sheet(kotor: &Kotor, kit: &head_readings::viewer2::Kit, h: &str, s: &Shape) -> image::RgbImage {
    let k = &kotor.eyes(h)[0];
    let o = &our_eyes(kit, h, &kotor.frame)[0];
    let mut sheet = image::RgbImage::from_pixel(READ_AT.len() as u32 * PIC, PIC, image::Rgb([255, 255, 255]));
    let (Some(ko), Some(oo)) = (kotor_opening(&k), o.opening.as_ref()) else { return sheet };
    let lid = build(oo, s);
    let tris: Vec<Tri> = lid.triangles.iter().map(|t| t.map(|i| lid.positions[i as usize])).collect();
    let closed: Vec<Tri> = { let c = lid.turned(lid.closed_turn); lid.triangles.iter().map(|t| t.map(|i| c[i as usize])).collect() };
    let shift = |segs: Vec<[[f64; 2]; 2]>, a: [f64; 2]| -> Vec<[[f64; 2]; 2]> { segs.into_iter().map(|g| g.map(|p| [p[0] - a[0], p[1] - a[1]])).collect() };
    for (n, t) in READ_AT.iter().enumerate() {
        let xk = ko.upper[0][0] + t * (ko.upper[ko.upper.len() - 1][0] - ko.upper[0][0]) + 1.3e-4;
        let xo = oo.upper[0][0] + t * (oo.upper[oo.upper.len() - 1][0] - oo.upper[0][0]) + 1.3e-4;
        let (Some(ak), Some(ao)) = (arch_at(&ko, xk), arch_at(oo, xo)) else { continue };
        let ao = if std::env::var("FACE").is_ok() { [ak[0] + k.frame.c[2] - o.frame.c[2], ak[1] + k.frame.c[1] - o.frame.c[1]] } else { ao };
        let mut parts = vec![
            (shift(section(&k.skin, xk), ak), [200, 200, 200]),
            (shift(section(&k.ball, xk), ak), [170, 200, 245]),
            (shift(section(&o.skin, xo), ao), [90, 90, 90]),
            (shift(section(&o.ball, xo), ao), [50, 90, 220]),
            (shift(section(&k.lid, xk), ak), [40, 170, 70]),
            (shift(section(&tris, xo), ao), [220, 40, 40]),
        ];
        if std::env::var("CLOSED").is_ok() {
            parts.push((shift(section(&k.lid_closed, xk), ak), [150, 220, 150]));
            parts.push((shift(section(&closed, xo), ao), [240, 150, 150]));
        }
        let mut pic = section_picture(&parts, [-1.0, 0.0], 10.0, PIC);
        let sc = PIC as f64 / 20.0;
        for v in 0..PIC {
            for u in 0..PIC {
                let (z, y) = (-11.0 + (u as f64 + 0.5) / sc, 10.0 - (v as f64 + 0.5) / sc);
                if pic.get_pixel(u, v).0 == [255, 255, 255] && (z.rem_euclid(1.0) < 0.5 / sc || y.rem_euclid(1.0) < 0.5 / sc) {
                    pic.put_pixel(u, v, image::Rgb([243, 243, 243]));
                }
                if (z.abs() < 0.4 && y.abs() < 0.04) || (y.abs() < 0.4 && z.abs() < 0.04) {
                    pic.put_pixel(u, v, image::Rgb([0, 0, 0]));
                }
            }
        }
        image::imageops::overlay(&mut sheet, &pic, (n as u32 * PIC) as i64, 0);
    }
    sheet
}

use head_eyes::lid::DEEP;

/// KOTOR's cut at a station as five points round the opening's edge (z forward, y up, mm): the lash tip `l`, the lash root `r`, the top
/// front corner `f`, and the heights of the top surface `t` and of the underside `u` `DEEP` mm behind the edge.
#[derive(Clone, Copy, Debug)]
struct Points {
    l: [f64; 2],
    r: [f64; 2],
    f: [f64; 2],
    t: f64,
    u: f64,
}

fn kotor_points(e: &KotorEye, op: &head_eyes::lid::Opening, t: f64) -> Option<Points> {
    let x = op.upper[0][0] + t * (op.upper[op.upper.len() - 1][0] - op.upper[0][0]) + 1.3e-4;
    let a = arch_at(op, x)?;
    let segs: Vec<[[f64; 2]; 2]> = section(&e.lid, x).into_iter().map(|g| g.map(|p| [p[0] - a[0], p[1] - a[1]])).collect();
    let pts: Vec<[f64; 2]> = segs.iter().flat_map(|g| g.iter().copied()).filter(|p| p[0] > -DEEP - 6.0 && p[1].abs() < 14.0).collect();
    let l = tip(&pts)?;
    // the heights where the cut crosses DEEP mm behind the edge: the highest is the top surface, the lowest the underside
    let mut ys: Vec<f64> = segs
        .iter()
        .filter(|g| (g[0][0] + DEEP) * (g[1][0] + DEEP) <= 0.0 && g[0][0] != g[1][0])
        .map(|g| g[0][1] + (-DEEP - g[0][0]) / (g[1][0] - g[0][0]) * (g[1][1] - g[0][1]))
        .filter(|y| y.abs() < 14.0)
        .collect();
    ys.sort_by(f64::total_cmp);
    let (u, top) = match (ys.first(), ys.last()) {
        (Some(&u), Some(&t)) if t - u > 0.5 => (u, t),
        _ => {
            // a cut that ends before DEEP: its back-most points above and below the lash tip
            let up = pts.iter().filter(|p| p[1] > l[1]).min_by(|a, b| a[0].total_cmp(&b[0]))?;
            let dn = pts.iter().filter(|p| p[1] <= l[1]).min_by(|a, b| a[0].total_cmp(&b[0])).copied().unwrap_or(l);
            (dn[1], up[1])
        }
    };
    // the top front corner: the point furthest above the line from the lash tip to the top surface
    let tp = [-DEEP, top];
    let d = [tp[0] - l[0], tp[1] - l[1]];
    let len = d[0].hypot(d[1]).max(1e-9);
    let above = |p: &[f64; 2]| ((p[0] - l[0]) * d[1] - (p[1] - l[1]) * d[0]) / -len;
    let f = pts.iter().filter(|p| p[0] >= -DEEP && p[1] >= l[1]).copied().max_by(|a, b| above(a).total_cmp(&above(b))).unwrap_or(l);
    let f = if above(&f) < 0.2 { [0.5 * (l[0] + tp[0]), 0.5 * (l[1] + tp[1])] } else { f };
    Some(Points { l, r: l, f, t: top, u })
}

/// KOTOR's whole cut at a station round its opening's edge, sampled every 0.1 mm, within `DEEP` mm behind the edge.
fn kotor_cut(e: &KotorEye, op: &head_eyes::lid::Opening, t: f64) -> Vec<[f64; 2]> {
    let x = op.upper[0][0] + t * (op.upper[op.upper.len() - 1][0] - op.upper[0][0]) + 1.3e-4;
    let Some(a) = arch_at(op, x) else { return Vec::new() };
    sample(&section(&e.lid, x).into_iter().map(|g| g.map(|p| [p[0] - a[0], p[1] - a[1]])).collect::<Vec<_>>())
        .into_iter()
        .filter(|p| p[0] >= -DEEP && p[1].abs() < 14.0)
        .collect()
}

fn sample(segs: &[[[f64; 2]; 2]]) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for g in segs {
        let (a, b) = (g[0], g[1]);
        let n = ((b[0] - a[0]).hypot(b[1] - a[1]) / 0.1).ceil().max(1.0) as usize;
        for k in 0..=n {
            let t = k as f64 / n as f64;
            out.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
        }
    }
    out
}

/// The section's outline the points make, open at the back: the top surface, the front face and the underside.
fn outline(p: &Points) -> Vec<[f64; 2]> {
    sample(&[[[-DEEP, p.t], p.f], [p.f, p.r], [p.r, p.l], [p.l, [-DEEP, p.u]]])
}

/// The points moved to fit KOTOR's whole cut best (the larger of the mean distances both ways), from the points read off it.
fn fit_points(e: &KotorEye, op: &head_eyes::lid::Opening, t: f64, start: Points) -> Points {
    let target = kotor_cut(e, op, t);
    if target.len() < 5 {
        return start;
    }
    // the lash tip stays KOTOR's front-most point, which a person sees first
    let l = start.l;
    let of = |v: &[f64; 6]| Points { l, r: [v[4], v[5]], f: [v[0], v[1]], t: v[2], u: v[3] };
    // a top front corner that the cut does not pin down stays near the middle of the top surface's line, and a lash root it does not pin
    // down stays at the tip
    let cost = |v: &[f64; 6]| {
        let o = outline(&of(v));
        let mid = [0.5 * (v[4] - DEEP), 0.5 * (v[5] + v[2])];
        mean_to(&o, &target).max(mean_to(&target, &o)) + 0.02 * (v[0] - mid[0]).hypot(v[1] - mid[1]) + 0.02 * (v[4] - l[0]).hypot(v[5] - l[1])
    };
    let v0 = [start.f[0], start.f[1], start.t, start.u, l[0] - 0.3, l[1] + 0.1];
    of(&nelder_mead(v0, 0.5, 400, cost))
}

fn nelder_mead<const N: usize>(x0: [f64; N], step: f64, iters: usize, f: impl Fn(&[f64; N]) -> f64) -> [f64; N] {
    let mut pts: Vec<([f64; N], f64)> = (0..=N)
        .map(|i| {
            let mut x = x0;
            if i > 0 {
                x[i - 1] += step;
            }
            (x, f(&x))
        })
        .collect();
    for _ in 0..iters {
        pts.sort_by(|a, b| a.1.total_cmp(&b.1));
        let c: [f64; N] = std::array::from_fn(|k| pts[..N].iter().map(|p| p.0[k]).sum::<f64>() / N as f64);
        let at = |s: f64| -> [f64; N] { std::array::from_fn(|k| c[k] + s * (pts[N].0[k] - c[k])) };
        let r = at(-1.0);
        let fr = f(&r);
        if fr < pts[0].1 {
            let ex = at(-2.0);
            let fe = f(&ex);
            pts[N] = if fe < fr { (ex, fe) } else { (r, fr) };
        } else if fr < pts[N - 1].1 {
            pts[N] = (r, fr);
        } else {
            let ct = at(0.5);
            let fc = f(&ct);
            if fc < pts[N].1 {
                pts[N] = (ct, fc);
            } else {
                let best = pts[0].0;
                for p in pts.iter_mut().skip(1) {
                    p.0 = std::array::from_fn(|k| best[k] + 0.5 * (p.0[k] - best[k]));
                    p.1 = f(&p.0);
                }
            }
        }
    }
    pts.sort_by(|a, b| a.1.total_cmp(&b.1));
    pts[0].0
}

/// Our section's outline, open at the back, sampled every 0.1 mm.
fn sample_outline(sec: &[[f64; 2]; head_eyes::lid::POINTS]) -> Vec<[f64; 2]> {
    sample(&sec.windows(2).map(|w| [w[0], w[1]]).collect::<Vec<_>>())
}

/// How far KOTOR's opening's upper edge stands from ours in the face at a station, in (z, y) mm: a point round KOTOR's edge plus this
/// is the same point of the face round ours.
fn face_shift(k: &KotorEye, ko: &head_eyes::lid::Opening, o: &OurEye, oo: &head_eyes::lid::Opening, t: f64) -> [f64; 2] {
    let x_of = |op: &head_eyes::lid::Opening| op.upper[0][0] + t * (op.upper[op.upper.len() - 1][0] - op.upper[0][0]) + 1.3e-4;
    let ak = arch_at(ko, x_of(ko)).unwrap_or([0.0, 0.0]);
    // ours round the line our section is placed round, which is the opening's edge except near the corners
    let ao = head_eyes::lid::Line::new(oo).at(x_of(oo));
    [ak[0] + k.frame.c[2] - ao[0] - o.frame.c[2], ak[1] + k.frame.c[1] - ao[1] - o.frame.c[1]]
}

/// Bastila's piece as a few-corner wedge: its corners read off KOTOR's piece round KOTOR's line, the back corners brought forward to
/// `DEEP` mm behind the line along their faces, and the hinge where KOTOR's stands round our eyeball's centre.
fn bastila_wedge(k: &KotorEye, o: &OurEye) -> head_eyes::lid::Wedge {
    let ko = kotor_opening(&k).unwrap();
    let kl = head_eyes::lid::Line::new(&ko);
    let mut pts: Vec<P3> = Vec::new();
    for t in &k.lid {
        for p in t {
            if !pts.iter().any(|q| norm(sub(*q, *p)) < 1e-3) {
                pts.push(*p);
            }
        }
    }
    // the corners' roles on Bastila's piece: per station top back, top front, lash root, lash tip, under back; then the tips
    let roles = [[7usize, 8, 6, 14, 9], [5, 2, 0, 13, 10], [4, 1, 1, 11, 3]];
    let station_x = [pts[6][0], pts[0][0], pts[1][0]];
    let rel = |p: P3, x0: f64| {
        let a = kl.at(p[0]);
        [p[0] - x0, p[2] - a[0], p[1] - a[1]]
    };
    let t_of = |x: f64| (x - kl.x_in) / (kl.x_out - kl.x_in);
    let mut w = head_eyes::lid::Wedge {
        places: station_x.map(t_of),
        points: [0, 1, 2].map(|s| roles[s].map(|i| rel(pts[i], station_x[s]))),
        tips: [{
            let r = rel(pts[9], kl.x_in);
            [-r[0], r[1], r[2]]
        }, rel(pts[12], kl.x_out)],
        end_body: [1.0, 0.0],
        end_width: [0.0, 0.0],
        hinge_height: k.pivot[1] + k.frame.c[1] - o.frame.c[1],
        hinge_depth: k.pivot[2] + k.frame.c[2] - o.frame.c[2],
    };
    clamp_back(&mut w);
    w
}

/// The back corners brought forward to `DEEP` mm behind the line, along their faces, so that they stay under our brow.
fn clamp_back(w: &mut head_eyes::lid::Wedge) {
    for st in w.points.iter_mut() {
        for (b, f) in [(0usize, 1usize), (4, 2)] {
            if st[b][1] < -head_eyes::lid::DEEP && st[f][1] > st[b][1] {
                let u = (st[f][1] + head_eyes::lid::DEEP) / (st[f][1] - st[b][1]);
                st[b] = [0, 1, 2].map(|c| st[f][c] + u * (st[b][c] - st[f][c]));
            }
        }
    }
}

/// Points on the triangles, about every `step` mm.
fn surface_points(tris: &[Tri], step: f64) -> Vec<P3> {
    let mut out = Vec::new();
    for t in tris {
        let m = ((norm(sub(t[1], t[0])).max(norm(sub(t[2], t[0]))).max(norm(sub(t[2], t[1]))) / step).ceil() as usize).clamp(1, 60);
        for u in 0..=m {
            for v in 0..=(m - u) {
                let (a, b) = (u as f64 / m as f64, v as f64 / m as f64);
                out.push(add(t[0], add(scale(sub(t[1], t[0]), a), scale(sub(t[2], t[0]), b))));
            }
        }
    }
    out
}

/// A wedge's values as one list, and back.
fn wedge_values(w: &head_eyes::lid::Wedge) -> Vec<f64> {
    let mut v: Vec<f64> = w.places.to_vec();
    for st in &w.points {
        for p in st {
            v.extend_from_slice(p);
        }
    }
    for t in &w.tips {
        v.extend_from_slice(t);
    }
    v.extend_from_slice(&w.end_body);
    v
}

fn wedge_from(v: &[f64], base: &head_eyes::lid::Wedge) -> head_eyes::lid::Wedge {
    let mut w = *base;
    let mut k = 0;
    let mut next = || {
        k += 1;
        v[k - 1]
    };
    for p in w.places.iter_mut() {
        *p = next();
    }
    for st in w.points.iter_mut() {
        for p in st.iter_mut() {
            for c in p.iter_mut() {
                *c = next();
            }
        }
    }
    for t in w.tips.iter_mut() {
        for c in t.iter_mut() {
            *c = next();
        }
    }
    for e in w.end_body.iter_mut() {
        *e = next().clamp(0.0, 1.0);
    }
    w
}

/// A wedge fitted to KOTOR's piece on KOTOR's own head, round KOTOR's line, from `start`: every corner moved until the wedge's surface
/// and KOTOR's lie on each other (the mean distance from each to the other, taken both ways), leaving out the part of KOTOR's piece more
/// than `DEEP` mm behind the line, which our wedge does not have. Returns the wedge and its miss in mm.
fn fit_wedge(k: &KotorEye, ko: &head_eyes::lid::Opening, start: &head_eyes::lid::Wedge) -> (head_eyes::lid::Wedge, f64) {
    let kl = head_eyes::lid::Line::new(ko);
    let target: Vec<P3> = surface_points(&k.lid, 1.0).into_iter().filter(|p| p[2] - kl.at(p[0])[0] > -head_eyes::lid::DEEP - 0.5).collect();
    let target_grid = Near::new(&target);
    let cost = |w: &head_eyes::lid::Wedge| -> f64 {
        let mut w = *w;
        clamp_back(&mut w);
        let lid = head_eyes::lid::build_wedge(ko, &w);
        let tris: Vec<Tri> = lid.triangles.iter().map(|t| t.map(|i| lid.positions[i as usize])).collect();
        let ours = surface_points(&tris, 1.0);
        if ours.is_empty() || target.is_empty() {
            return f64::INFINITY;
        }
        let ours_grid = Near::new(&ours);
        let a = ours.iter().map(|p| target_grid.dist(*p)).sum::<f64>() / ours.len() as f64;
        let b = target.iter().map(|p| ours_grid.dist(*p)).sum::<f64>() / target.len() as f64;
        a.max(b)
    };
    let mut v = wedge_values(start);
    let t0 = std::time::Instant::now();
    let mut best = cost(start);
    eprintln!("one evaluation: {:?}, {} target points", t0.elapsed(), target.len());
    if std::env::var("TIME_ONLY").is_ok() {
        return (*start, best);
    }
    for step in [1.0f64, 0.5, 0.25] {
        for _ in 0..6 {
            let before = best;
            for i in 0..v.len() {
                // the places along the opening and the end shares move in hundredths of the step
                let s = if i < 3 || i >= v.len() - 2 { step * 0.05 } else { step };
                for dir in [1.0, -1.0] {
                    let mut u = v.clone();
                    u[i] += dir * s;
                    let c = cost(&wedge_from(&u, start));
                    if c < best - 1e-4 {
                        best = c;
                        v = u;
                    }
                }
            }
            if best > before - 1e-3 {
                break;
            }
        }
    }
    let mut w = wedge_from(&v, start);
    clamp_back(&mut w);
    (w, best)
}

/// How a piece sits against its own opening, per station from the inner part to the outer part (a fifth to four fifths of the way): how
/// far its lowest point at rest lies above the opening's upper edge (below when negative), how far its lowest point closed lies above the
/// opening's lower edge, and how far the closed piece's front at that point stands in front of the skin just below the lower edge, in
/// mm. NaN where the piece does not show.
fn relations(skin: &[Tri], ball: &[Tri], open: &[Tri], closed: &[Tri], op: &head_eyes::lid::Opening) -> [[f64; 3]; 5] {
    let bare = Depth::scene(skin, ball, &[]);
    let (dopen, dclosed) = (Depth::scene(skin, ball, open), Depth::scene(skin, ball, closed));
    let n = bare.n;
    [0.2, 0.35, 0.5, 0.65, 0.8].map(|t| {
        let i = (t * (op.upper.len() - 1) as f64).round() as usize;
        let (up, lo) = (op.upper[i], op.lower[i]);
        let col = ((up[0] + HALF) / PX).floor() as usize;
        let low = |d: &Depth| (0..n).rev().find(|&j| d.label[j * n + col] == LID && d.xy(col, j)[1] < up[1] + 4.0 && d.xy(col, j)[1] > lo[1] - 8.0);
        let hang = low(&dopen).map_or(f64::NAN, |j| dopen.xy(col, j)[1] - up[1]);
        let (reach, ahead) = match low(&dclosed) {
            Some(j) => {
                let jl = ((HALF - lo[1]) / PX).floor() as usize;
                let skin_z = (jl..(jl + (2.0 / PX) as usize).min(n)).map(|jj| bare.z[jj * n + col]).find(|z| z.is_finite()).unwrap_or(f64::NAN);
                (dclosed.xy(col, j)[1] - lo[1], dclosed.z[j * n + col] - skin_z)
            }
            None => (f64::NAN, f64::NAN),
        };
        [hang, reach, ahead]
    })
}

/// The hinge moved, height and depth, until the closed wedge lands against our opening's lower edge and stands in front of our lower
/// lid as KOTOR's does against its own. Returns the wedge, the miss before and after (mm), and KOTOR's relations and ours after.
fn solve_hinge(k: &KotorEye, ko: &head_eyes::lid::Opening, o: &OurEye, oo: &head_eyes::lid::Opening, w0: &head_eyes::lid::Wedge) -> (head_eyes::lid::Wedge, f64, f64, [[f64; 3]; 5], [[f64; 3]; 5]) {
    let target = relations(&k.skin, &k.ball, &k.lid, &k.lid_closed, ko);
    let of = |w: &head_eyes::lid::Wedge| {
        let lid = head_eyes::lid::build_wedge(oo, w);
        let tris = |ps: &[P3]| -> Vec<Tri> { lid.triangles.iter().map(|t| t.map(|i| ps[i as usize])).collect() };
        relations(&o.skin, &o.ball, &tris(&lid.positions), &tris(&lid.turned(lid.closed_turn)), oo)
    };
    // a station where KOTOR's closed piece does not show is left out; one where ours does not show counts 3 mm
    let miss = |r: &[[f64; 3]; 5]| -> f64 {
        let mut sum = 0.0;
        let mut n = 0.0;
        for i in 0..5 {
            for c in 1..3 {
                if !target[i][c].is_finite() {
                    continue;
                }
                let d = r[i][c] - target[i][c];
                sum += if d.is_finite() { d.abs() } else { 3.0 };
                n += 1.0;
            }
        }
        if n > 0.0 { sum / n } else { 0.0 }
    };
    let before = miss(&of(w0));
    let mut best = (*w0, before);
    for step in [2.0f64, 1.0, 0.5, 0.25] {
        loop {
            let mut moved = false;
            for (dh, dd) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                let mut w = best.0;
                w.hinge_height += dh * step;
                w.hinge_depth += dd * step;
                let m = miss(&of(&w));
                if m < best.1 - 1e-3 {
                    best = (w, m);
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
    }
    let ours = of(&best.0);
    (best.0, before, best.1, target, ours)
}

/// A sheet of one head: KOTOR's piece on KOTOR's head (top), our wedge on KOTOR's head (middle) and our wedge on our head (bottom), each
/// on the eye on the character's left. Columns: the piece alone from straight above and from 50 degrees above, then with the skin open
/// from the front, three quarters and 50 degrees above, then closed from the front, three quarters and the side.
fn sheet(k: &KotorEye, ko: &head_eyes::lid::Opening, o: &OurEye, oo: &head_eyes::lid::Opening, w: &head_eyes::lid::Wedge, path: &std::path::Path) {
    let flat = |tris: &[Tri], colour: [f64; 3]| -> Vec<Paint> { tris.iter().map(|t| Paint { t: *t, uv: [[0.0; 2]; 3], tex: None, colour }).collect() };
    let pic = 300u32;
    let tris_of = |lid: &head_eyes::lid::Lid, closed: bool| -> Vec<Tri> {
        let ps = if closed { lid.turned(lid.closed_turn) } else { lid.positions.clone() };
        lid.triangles.iter().map(|t| t.map(|i| ps[i as usize])).collect()
    };
    let on_kotor = {
        let mut wk = *w;
        wk.hinge_height = k.pivot[1];
        wk.hinge_depth = k.pivot[2];
        head_eyes::lid::build_wedge(ko, &wk)
    };
    let ours = head_eyes::lid::build_wedge(oo, w);
    let red = [220.0, 60.0, 60.0];
    let purple = [150.0, 80.0, 170.0];
    let rows: [(&[Tri], &[Tri], Vec<Tri>, Vec<Tri>, [f64; 3]); 3] = [
        (&k.skin_wide, &k.ball, k.lid.clone(), k.lid_closed.clone(), red),
        (&k.skin_wide, &k.ball, tris_of(&on_kotor, false), tris_of(&on_kotor, true), purple),
        (&o.skin_wide, &o.ball, tris_of(&ours, false), tris_of(&ours, true), purple),
    ];
    // alone, open with skin, closed with skin
    let cols: [(f64, f64, u8); 8] = [(0.0, 90.0, 0), (0.0, 50.0, 0), (0.0, 0.0, 1), (35.0, 20.0, 1), (0.0, 50.0, 1), (0.0, 0.0, 2), (35.0, 20.0, 2), (90.0, 0.0, 2)];
    let mut img = image::RgbImage::from_pixel(pic * cols.len() as u32, pic * 3, image::Rgb([255, 255, 255]));
    for (r, (skin, ball, open, closed, colour)) in rows.iter().enumerate() {
        for (c, &(yaw, pitch, kind)) in cols.iter().enumerate() {
            let lid = if kind == 2 { closed } else { open };
            let mut all = flat(lid, *colour);
            if kind > 0 {
                all.extend(flat(skin, [205.0, 170.0, 150.0]));
                all.extend(flat(ball, [235.0, 235.0, 235.0]));
            }
            let cam = Camera { yaw, pitch, centre: [2.0, 2.0, 8.0], half: if kind == 0 { 22.0 } else { 17.0 }, near: if yaw > 60.0 { 14.0 } else { 200.0 } };
            image::imageops::overlay(&mut img, &render(&all, &[], cam, pic), (c as u32 * pic) as i64, (r as u32 * pic) as i64);
        }
    }
    img.save(path).unwrap();
}

/// Points in 1 mm cells, to find the nearest one quickly.
struct Near {
    cells: std::collections::HashMap<[i32; 3], Vec<P3>>,
}

impl Near {
    fn new(pts: &[P3]) -> Near {
        let mut cells: std::collections::HashMap<[i32; 3], Vec<P3>> = std::collections::HashMap::new();
        for p in pts {
            cells.entry(p.map(|x| x.floor() as i32)).or_default().push(*p);
        }
        Near { cells }
    }

    /// The distance to the nearest point, searched in growing shells of cells (up to 20 mm).
    fn dist(&self, p: P3) -> f64 {
        let c = p.map(|x| x.floor() as i32);
        let mut best = f64::INFINITY;
        for r in 0..=NEAR_CAP {
            // a point in shell r is at least r - 1 mm away
            if best.is_finite() && best < (r - 1) as f64 {
                break;
            }
            for dx in -r..=r {
                for dy in -r..=r {
                    for dz in -r..=r {
                        if dx.abs().max(dy.abs()).max(dz.abs()) != r {
                            continue;
                        }
                        if let Some(v) = self.cells.get(&[c[0] + dx, c[1] + dy, c[2] + dz]) {
                            for q in v {
                                let d = sub(p, *q);
                                best = best.min(dot(d, d));
                            }
                        }
                    }
                }
            }
            if best.is_finite() {
                best = best.min(f64::INFINITY);
            }
        }
        best.sqrt().min(NEAR_CAP as f64)
    }
}

/// How far the nearest-point search looks, in mm; anything further counts this far.
const NEAR_CAP: i32 = 10;

/// The values of a shell as one list (places, corners, tips, end shares), and back.
fn shell_values(w: &head_eyes::lid::Shell) -> Vec<f64> {
    let mut v: Vec<f64> = w.places.to_vec();
    for st in &w.points {
        for p in st {
            v.extend_from_slice(p);
        }
    }
    for t in &w.tips {
        v.extend_from_slice(t);
    }
    v.extend_from_slice(&w.end_body);
    v
}

fn shell_from(v: &[f64], base: &head_eyes::lid::Shell) -> head_eyes::lid::Shell {
    let mut w = *base;
    let mut it = v.iter().copied();
    for p in w.places.iter_mut() {
        *p = it.next().unwrap();
    }
    for st in w.points.iter_mut() {
        for p in st.iter_mut() {
            for c in p.iter_mut() {
                *c = it.next().unwrap();
            }
        }
    }
    for t in w.tips.iter_mut() {
        for c in t.iter_mut() {
            *c = it.next().unwrap();
        }
    }
    for e in w.end_body.iter_mut() {
        *e = it.next().unwrap().clamp(0.0, 1.0);
    }
    w
}

/// The step of each value of a shell's list at the coarsest round: places along the opening, then per corner mm across, degrees round
/// the eyeball and mm out, then the tips the same, then the end shares.
fn shell_steps(n: usize) -> Vec<f64> {
    let mut s = vec![0.05; 3];
    while s.len() < n - 2 {
        s.extend_from_slice(&[1.0, 4.0, 1.0]);
    }
    s.extend_from_slice(&[0.25, 0.25]);
    s
}

/// A shell fitted to KOTOR's piece on KOTOR's own head from `start` (the zero lid): every value moved until the shell's surface and
/// KOTOR's lie on each other (the larger of the mean distances both ways, each capped at `NEAR_CAP` mm), leaving out the part of
/// KOTOR's piece more than `DEEP` mm behind the line. Returns the shell and its miss in mm.
fn fit_shell(k: &KotorEye, ko: &head_eyes::lid::Opening, start: &head_eyes::lid::Shell) -> (head_eyes::lid::Shell, f64) {
    let kl = head_eyes::lid::Line::new(ko);
    let target: Vec<P3> = surface_points(&k.lid, 1.0).into_iter().filter(|p| p[2] - kl.at(p[0])[0] > -head_eyes::lid::DEEP - 0.5).collect();
    let target_grid = Near::new(&target);
    let cost = |w: &head_eyes::lid::Shell| -> f64 {
        let lid = head_eyes::lid::build_wedge(ko, &w.wedge(ko));
        let tris: Vec<Tri> = lid.triangles.iter().map(|t| t.map(|i| lid.positions[i as usize])).collect();
        let ours = surface_points(&tris, 1.0);
        if ours.is_empty() || target.is_empty() {
            return f64::INFINITY;
        }
        let ours_grid = Near::new(&ours);
        let a = ours.iter().map(|p| target_grid.dist(*p)).sum::<f64>() / ours.len() as f64;
        let b = target.iter().map(|p| ours_grid.dist(*p)).sum::<f64>() / target.len() as f64;
        a.max(b)
    };
    let mut v = shell_values(start);
    let steps = shell_steps(v.len());
    let t0 = std::time::Instant::now();
    let mut best = cost(start);
    eprintln!("one evaluation {:?}, {} target points", t0.elapsed(), target.len());
    // the tips first, on a coarse grid of reaches past the corners and end shares
    let n = v.len();
    for (ti, ei) in [(n - 8, n - 2), (n - 5, n - 1)] {
        let mut keep = (v[ti], v[ei]);
        for reach in [0.0, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0] {
            for share in [0.0, 1.0] {
                let mut u = v.clone();
                u[ti] = reach;
                u[ei] = share;
                let c = cost(&shell_from(&u, start));
                if c < best - 1e-4 {
                    best = c;
                    keep = (reach, share);
                }
            }
        }
        v[ti] = keep.0;
        v[ei] = keep.1;
    }
    for scale in [2.0f64, 1.0, 0.5, 0.25] {
        for _ in 0..8 {
            let before = best;
            for i in 0..v.len() {
                for dir in [1.0, -1.0] {
                    let mut u = v.clone();
                    u[i] += dir * steps[i] * scale;
                    let c = cost(&shell_from(&u, start));
                    if c < best - 1e-4 {
                        best = c;
                        v = u;
                    }
                }
            }
            if best > before - 1e-3 {
                break;
            }
        }
    }
    eprintln!("fit done in {:?}, miss {best:.2} mm", t0.elapsed());
    (shell_from(&v, start), best)
}

/// Bastila's lid set by hand: the values read off her KOTOR piece's corners round KOTOR's line (`bastila_wedge`), rounded.
fn bastila_lids() -> head_eyes::lid::Lids {
    head_eyes::lid::Lids {
        places: [0.1, 0.6, 0.95],
        root_forward: [1.2, 5.6, 8.3],
        root_height: [-1.2, -1.1, 1.2],
        top_height: [7.4, 7.5, 1.2],
        under_drop: 3.7,
        lash_forward: [2.7, 5.2, 6.6],
        lash_height: [-0.4, -1.2, 0.0],
        reach: [7.9, 9.8],
        tips: [[-11.3, -1.1], [4.0, -0.9]],
        body_end: [7.9, 0.0],
        hinge_height: 0.0,
        hinge_depth: 1.5,
    }
}

/// The views of what shows of a lid that are compared: open from the front, from above and from the side, closed from the front.
const SEEN_VIEWS: usize = 4;
/// How strongly the search is pulled back toward its start, per slider moved by its whole range.
const PULL: f64 = 0.3;

/// What shows of a lid on one head: the skin and the eyeball drawn once, with the pixels near the white, then each lid drawn over them
/// inside the box it covers only, as `look_at` reads it.
struct Seen {
    bare: Depth,
    near: Vec<bool>,
}

/// What shows of one state of a lid, from the front, from above and from the side, as in `Look`.
struct Shown {
    front: Grid,
    top: Grid,
    side: Grid,
}

impl Seen {
    fn new(skin: &[Tri], ball: &[Tri]) -> Seen {
        let (bare, white) = white(skin, ball);
        let near = near_white(bare.n, &white);
        Seen { bare, near }
    }

    fn look(&self, open: &[Tri], closed: &[Tri]) -> [Shown; 2] {
        [open, closed].map(|lid| self.shown(lid))
    }

    fn shown(&self, lid: &[Tri]) -> Shown {
        let (n, half) = (self.bare.n, self.bare.half);
        let col = |x: f64| (x + half) / PX - 0.5;
        let row = |y: f64| (half - y) / PX - 0.5;
        let pts = lid.iter().flatten();
        let i0 = pts.clone().map(|p| col(p[0])).fold(f64::MAX, f64::min).floor().max(0.0) as usize;
        let i1 = (pts.clone().map(|p| col(p[0])).fold(f64::MIN, f64::max).ceil() as usize + 1).min(n);
        let j0 = pts.clone().map(|p| row(p[1])).fold(f64::MAX, f64::min).floor().max(0.0) as usize;
        let j1 = (pts.map(|p| row(p[1])).fold(f64::MIN, f64::max).ceil() as usize + 1).min(n);
        let (mut front, mut top, mut side) = (Grid::new(CELL, HALF), Grid::new(CELL, HALF), Grid::new(CELL, HALF));
        if i0 >= i1 || j0 >= j1 {
            return Shown { front, top, side };
        }
        let (w, h) = (i1 - i0, j1 - j0);
        // the lid drawn over the bare scene inside its box: where it is front-most, and its depth there
        let mut z: Vec<f64> = (j0..j1).flat_map(|j| self.bare.z[j * n + i0..j * n + i1].iter().copied()).collect();
        let mut on = vec![false; w * h];
        for t in lid {
            let [a, b, c] = *t;
            let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
            if den.abs() < 1e-12 {
                continue;
            }
            let x0 = t.iter().map(|p| col(p[0])).fold(f64::MAX, f64::min).ceil().max(i0 as f64) as usize;
            let x1 = t.iter().map(|p| col(p[0])).fold(f64::MIN, f64::max).floor().min(i1 as f64 - 1.0);
            let y0 = t.iter().map(|p| row(p[1])).fold(f64::MAX, f64::min).ceil().max(j0 as f64) as usize;
            let y1 = t.iter().map(|p| row(p[1])).fold(f64::MIN, f64::max).floor().min(j1 as f64 - 1.0);
            if x1 < x0 as f64 || y1 < y0 as f64 {
                continue;
            }
            for j in y0..=y1 as usize {
                for i in x0..=x1 as usize {
                    let [x, y] = self.bare.xy(i, j);
                    let w0 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
                    let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
                    let w2 = 1.0 - w0 - w1;
                    if w0 >= -1e-9 && w1 >= -1e-9 && w2 >= -1e-9 {
                        let d = w0 * a[2] + w1 * b[2] + w2 * c[2];
                        let k = (j - j0) * w + (i - i0);
                        if d > z[k] {
                            z[k] = d;
                            on[k] = true;
                        }
                    }
                }
            }
        }
        // the part that joins the eye, as `lid_shown` keeps it
        let mut keep = vec![false; w * h];
        let mut stack: Vec<usize> = (0..w * h).filter(|&k| on[k] && self.near[(j0 + k / w) * n + i0 + k % w]).collect();
        for &k in &stack {
            keep[k] = true;
        }
        while let Some(k) = stack.pop() {
            let (i, j) = ((k % w) as i64, (k / w) as i64);
            for dj in -1..=1 {
                for di in -1..=1 {
                    let (ii, jj) = (i + di, j + dj);
                    if ii < 0 || jj < 0 || ii >= w as i64 || jj >= h as i64 {
                        continue;
                    }
                    let q = jj as usize * w + ii as usize;
                    if !keep[q] && on[q] {
                        keep[q] = true;
                        stack.push(q);
                    }
                }
            }
        }
        let mut top_lo = vec![f64::INFINITY; front.n];
        let mut top_hi = vec![f64::NEG_INFINITY; front.n];
        let mut side_lo = vec![f64::INFINITY; front.n];
        let mut side_hi = vec![f64::NEG_INFINITY; front.n];
        for k in 0..w * h {
            if !keep[k] {
                continue;
            }
            let [x, y] = self.bare.xy(i0 + k % w, j0 + k / w);
            if let Some(c) = front.index(x, y) {
                front.on[c] = true;
            }
            let (c, r) = (((x + HALF) / CELL).floor() as usize, ((HALF - y) / CELL).floor() as usize);
            if c < front.n {
                top_lo[c] = top_lo[c].min(z[k]);
                top_hi[c] = top_hi[c].max(z[k]);
            }
            if r < front.n {
                side_lo[r] = side_lo[r].min(z[k]);
                side_hi[r] = side_hi[r].max(z[k]);
            }
        }
        for c in 0..front.n {
            let mut zz = top_lo[c];
            while zz <= top_hi[c] + 1e-9 {
                if let Some(k) = top.index(-HALF + (c as f64 + 0.5) * CELL, zz - Z0) {
                    top.on[k] = true;
                }
                zz += CELL;
            }
            let mut zz = side_lo[c];
            while zz <= side_hi[c] + 1e-9 {
                if let Some(k) = side.index(zz - Z0, HALF - (c as f64 + 0.5) * CELL) {
                    side.on[k] = true;
                }
                zz += CELL;
            }
        }
        Shown { front, top, side }
    }

    /// Per view, the width of the band the two disagree on, in mm.
    fn miss(&self, a: &[Shown; 2], b: &[Shown; 2]) -> [f64; SEEN_VIEWS] {
        [compare(&a[0].front, &b[0].front), compare(&a[0].top, &b[0].top), compare(&a[0].side, &b[0].side), compare(&a[1].front, &b[1].front)].map(|c| c.band_mm)
    }
}

/// KOTOR's opening on one eye, as a person sees it at rest. On some heads (mod_hp_pfha01) the skin's hole round the eye is far larger
/// than the eye, and KOTOR's lid piece covers its top: the skin alone leaves the eyeball showing up to the top of the map. There the
/// lid at rest counts as cover too.
fn kotor_opening(k: &KotorEye) -> Option<head_eyes::lid::Opening> {
    let op = head_eyes::lid::opening(&k.skin, &k.ball)?;
    let open_to_top = op.upper.iter().filter(|p| p[1] > OPEN_TO_TOP).count() as f64 > 0.3 * op.upper.len() as f64;
    if !open_to_top {
        return Some(op);
    }
    let cover: Vec<Tri> = k.skin.iter().chain(&k.lid).copied().collect();
    head_eyes::lid::opening(&cover, &k.ball)
}

/// The height near the top of the opening's map (16 mm), in mm, past which the opening's upper edge counts as not closed by the skin.
const OPEN_TO_TOP: f64 = 15.5;

/// The plan of a lid alone from above, hidden parts included: per `PLAN_CELL` column across the eye, from `-PLAN_HALF` to `PLAN_HALF`
/// mm, the back-most and the front-most depth of its triangles (the back above the front where it has none).
const PLAN_CELL: f64 = 0.1;
const PLAN_HALF: f64 = 34.0;
/// How far in from each end of KOTOR's plan the ends are compared, in mm.
const END_ZONE: f64 = 8.0;
const END_REACH: f64 = 0.2;
const END_TIP: f64 = 2.0;
/// How strongly the plan's ends count in the search, against one view of what shows (env `PLAN_W`).
const PLAN_WEIGHT: f64 = 1.0;

fn plan(tris: &[Tri]) -> Vec<[f64; 2]> {
    let n = (2.0 * PLAN_HALF / PLAN_CELL) as usize;
    let mut cols = vec![[f64::INFINITY, f64::NEG_INFINITY]; n];
    for t in tris {
        let x0 = t.iter().map(|p| p[0]).fold(f64::MAX, f64::min);
        let x1 = t.iter().map(|p| p[0]).fold(f64::MIN, f64::max);
        let c0 = ((x0 + PLAN_HALF) / PLAN_CELL - 0.5).ceil().max(0.0);
        let c1 = ((x1 + PLAN_HALF) / PLAN_CELL - 0.5).floor().min(n as f64 - 1.0);
        if c1 < c0 {
            continue;
        }
        for c in c0 as usize..=c1 as usize {
            let x = -PLAN_HALF + (c as f64 + 0.5) * PLAN_CELL;
            for e in 0..3 {
                let (a, b) = (t[e], t[(e + 1) % 3]);
                if (a[0] - x) * (b[0] - x) > 0.0 || a[0] == b[0] {
                    continue;
                }
                let z = a[2] + (x - a[0]) / (b[0] - a[0]) * (b[2] - a[2]);
                cols[c] = [cols[c][0].min(z), cols[c][1].max(z)];
            }
        }
    }
    cols
}

/// How the plans of two lids alone from above differ at each end, inner and outer, in mm: over the last `END_ZONE` mm of KOTOR's plan
/// and anything of ours past it, the area that only one of the two covers, over `END_ZONE`, plus `END_REACH` times how far apart the
/// two ends lie across the eye, plus `END_REACH` times how much the two ends' widths differ over their last `END_TIP` mm. The last two
/// parts count a thin point at the end, which covers almost no area.
fn plan_ends(k: &[[f64; 2]], o: &[[f64; 2]]) -> [f64; 2] {
    let on = |c: &[f64; 2]| c[0] <= c[1];
    let (Some(a), Some(b)) = (k.iter().position(on), k.iter().rposition(on)) else { return [0.0; 2] };
    let ends = (o.iter().position(on), o.iter().rposition(on));
    let zone = (END_ZONE / PLAN_CELL) as usize;
    let len = |c: &[f64; 2]| if on(c) { c[1] - c[0] } else { 0.0 };
    let mut out = [0.0; 2];
    for c in 0..k.len() {
        let e = if c < a + zone { 0 } else if c + zone > b { 1 } else { continue };
        let both = if on(&k[c]) && on(&o[c]) { (k[c][1].min(o[c][1]) - k[c][0].max(o[c][0])).max(0.0) } else { 0.0 };
        out[e] += (len(&k[c]) + len(&o[c]) - 2.0 * both) * PLAN_CELL;
    }
    let (apart, blunt) = match ends {
        (Some(oa), Some(ob)) => {
            let tip = (END_TIP / PLAN_CELL) as usize;
            let width = |p: &[[f64; 2]], cs: std::ops::Range<usize>| cs.map(|c| p.get(c).map_or(0.0, len)).sum::<f64>() / tip as f64;
            let blunt = [(width(k, a..a + tip) - width(o, oa..oa + tip)).abs(), (width(k, b + 1 - tip..b + 1) - width(o, ob + 1 - tip..ob + 1)).abs()];
            ([a.abs_diff(oa), b.abs_diff(ob)].map(|d| d as f64 * PLAN_CELL), blunt)
        }
        _ => ([END_ZONE; 2], [END_ZONE; 2]),
    };
    [0, 1].map(|e| out[e] / END_ZONE + END_REACH * (apart[e] + blunt[e]))
}

/// One picture of plans from above, each a filled plan and an outline in its colour, with lines at the opening's corners. Across is x
/// (the nose on the left for this eye), down is forward.
fn plan_picture(plans: &[(&[[f64; 2]], [u8; 3], bool)], corners: [f64; 2], label: &str) -> image::RgbImage {
    const X: [f64; 2] = [-28.0, 30.0];
    const Z: [f64; 2] = [-12.0, 34.0];
    const PER_MM: f64 = 7.0;
    let (w, h) = (((X[1] - X[0]) * PER_MM) as u32, ((Z[1] - Z[0]) * PER_MM) as u32);
    let mut img = image::RgbImage::from_pixel(w, h, image::Rgb([255, 255, 255]));
    for c in corners {
        let i = ((c - X[0]) * PER_MM) as u32;
        for j in (0..h).step_by(3) {
            if i < w {
                img.put_pixel(i, j, image::Rgb([150, 150, 150]));
            }
        }
    }
    for &(p, colour, fill) in plans {
        let at = |i: u32| {
            let x = X[0] + (i as f64 + 0.5) / PER_MM;
            let c = ((x + PLAN_HALF) / PLAN_CELL).floor();
            if c < 0.0 || c as usize >= p.len() { None } else { Some(p[c as usize]).filter(|v| v[0] <= v[1]) }
        };
        for i in 0..w {
            let Some([lo, hi]) = at(i) else { continue };
            let (j0, j1) = (((lo - Z[0]) * PER_MM).max(0.0) as u32, (((hi - Z[0]) * PER_MM) as u32).min(h - 1));
            let edge = at(i.wrapping_sub(1)).is_none() || at(i + 1).is_none();
            for j in j0..=j1 {
                let rim = edge || j <= j0 + 1 || j + 1 >= j1;
                if fill && !rim {
                    let q = img.get_pixel(i, j).0;
                    img.put_pixel(i, j, image::Rgb([0, 1, 2].map(|k| ((q[k] as u32 + colour[k] as u32 * 2) / 3) as u8)));
                } else if rim && !fill {
                    img.put_pixel(i, j, image::Rgb(colour));
                }
            }
            // a continuous outline where neighbouring columns step
            if !fill {
                for nb in [at(i.wrapping_sub(1)), at(i + 1)].into_iter().flatten() {
                    for (a, b) in [(lo, nb[0]), (hi, nb[1])] {
                        let (ja, jb) = (((a.min(b) - Z[0]) * PER_MM).max(0.0) as u32, (((a.max(b) - Z[0]) * PER_MM) as u32).min(h - 1));
                        for j in ja..=jb {
                            img.put_pixel(i, j, image::Rgb(colour));
                        }
                    }
                }
            }
        }
    }
    draw_text(&mut img, label, 4, 4);
    img
}

/// A very small 3 by 5 pixel font, scaled by 2, for the heads' names (from r146).
fn draw_text(img: &mut image::RgbImage, text: &str, x: u32, y: u32) {
    const GLYPHS: &str = "abcdefghijklmnopqrstuvwxyz0123456789_";
    const BITS: [u16; 37] = [
        0x2bed, 0x6bae, 0x3923, 0x6b6e, 0x79a7, 0x79a4, 0x396b, 0x5bed, 0x7497, 0x126a, 0x5ad5, 0x4927, 0x5fed, 0x6b6d, 0x2b6a, 0x6ba4,
        0x2b79, 0x6bad, 0x388e, 0x7492, 0x5b6f, 0x5b52, 0x5bfd, 0x52a5, 0x5a92, 0x72a7, 0x2b6a, 0x2c97, 0x62a7, 0x620e, 0x5bc9, 0x798e,
        0x39ea, 0x7292, 0x2aaa, 0x2bc8, 0x0007,
    ];
    let mut cx = x;
    for ch in text.chars() {
        if let Some(g) = GLYPHS.find(ch.to_ascii_lowercase()) {
            let bits = BITS[g];
            for row in 0..5u32 {
                for col in 0..3u32 {
                    if bits >> (14 - (row * 3 + col)) & 1 == 1 {
                        for dy in 0..2 {
                            for dx in 0..2 {
                                let (px, py) = (cx + col * 2 + dx, y + row * 2 + dy);
                                if px < img.width() && py < img.height() {
                                    img.put_pixel(px, py, image::Rgb([0, 0, 0]));
                                }
                            }
                        }
                    }
                }
            }
        }
        cx += 8;
    }
}

/// The slider lid moved from `start` to lower `cost`: each slider in turn stepped both ways, from an eighth of its range down to a
/// 256th, then the whole set nudged at random and searched again, a few times. The hinge is left alone.
fn fit_upper(start: &head_eyes::lid::Upper, cost: &dyn Fn(&head_eyes::lid::Upper) -> f64) -> (head_eyes::lid::Upper, f64) {
    use head_eyes::lid::{UPPER_COUNT, UPPER_SLIDERS, Upper};
    let free = UPPER_COUNT - 2;
    let span = |k: usize| UPPER_SLIDERS[k].3 - UPPER_SLIDERS[k].2;
    let descend = |v: &mut Vec<f64>, best: &mut f64| {
        let mut step = 1.0 / 8.0;
        while step > 1.0 / 256.0 {
            loop {
                let mut moved = false;
                for k in 0..free {
                    for d in [1.0, -1.0] {
                        let mut w = v.clone();
                        w[k] = (w[k] + d * step * span(k)).clamp(UPPER_SLIDERS[k].2, UPPER_SLIDERS[k].3);
                        let c = cost(&Upper::from_values(&w));
                        if c < *best - 1e-4 {
                            *v = w;
                            *best = c;
                            moved = true;
                            break;
                        }
                    }
                }
                if !moved {
                    break;
                }
            }
            step /= 2.0;
        }
    };
    let mut v = start.values().to_vec();
    let mut best = cost(start);
    descend(&mut v, &mut best);
    // a small fixed-seed random walk, so that runs repeat
    let mut seed = 0x9e3779b97f4a7c15u64;
    let mut rand = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    };
    for _ in 0..6 {
        let mut w = v.clone();
        for k in 0..free {
            w[k] = (w[k] + 0.06 * span(k) * rand()).clamp(UPPER_SLIDERS[k].2, UPPER_SLIDERS[k].3);
        }
        let mut c = cost(&Upper::from_values(&w));
        descend(&mut w, &mut c);
        if c < best {
            v = w;
            best = c;
        }
    }
    (Upper::from_values(&v), best)
}

/// Bastila's lid from the sliders, set by hand: the values read off her KOTOR piece's corners round KOTOR's line (`bastila_wedge`),
/// rounded, with the back corners of the inner part and the peak `DEEP` mm behind the line.
fn bastila_upper() -> head_eyes::lid::Upper {
    head_eyes::lid::Upper {
        places: [0.1, 0.6, 0.96],
        root_forward: [1.2, 5.6, 8.3],
        root_height: [-1.2, -1.1, 1.2],
        top_forward: [0.3, 0.3, 8.3],
        top_height: [7.4, 7.5, 1.2],
        brow_height: 9.7,
        under_height: [-1.1, -3.7, -2.1],
        lash_forward: [2.7, 5.2, 6.6],
        lash_height: [-0.4, -1.2, 0.0],
        inner_under_skew: -8.4,
        outer_top_skew: 4.6,
        outer_under_skew: 5.9,
        outer_lash_skew: 6.0,
        outer_top_depth: 5.9,
        outer_brow_height: 7.2,
        outer_under_depth: 1.6,
        reach: [7.9, 9.8],
        tip_forward: [-11.3, 4.0],
        tip_height: [-1.1, -0.9],
        end_body: [1.0, 0.0],
        end_width: [0.0, 0.0],
        hinge_height: 0.0,
        hinge_depth: 1.5,
    }
}

/// The hinge, height and depth, moved until a closed lid lands against our opening's lower edge and stands in front of our lower lid
/// as KOTOR's does against its own. `make` builds the lid on an opening with a hinge. Returns the hinge and the miss before and after.
fn solve_hinge_of(k: &KotorEye, ko: &head_eyes::lid::Opening, o: &OurEye, oo: &head_eyes::lid::Opening, make: &dyn Fn(&head_eyes::lid::Opening, f64, f64) -> head_eyes::lid::Lid, start: [f64; 2]) -> ([f64; 2], f64, f64) {
    let target = relations(&k.skin, &k.ball, &k.lid, &k.lid_closed, ko);
    let of = |h: [f64; 2]| {
        let lid = make(oo, h[0], h[1]);
        let tris = |ps: &[P3]| -> Vec<Tri> { lid.triangles.iter().map(|t| t.map(|i| ps[i as usize])).collect() };
        relations(&o.skin, &o.ball, &tris(&lid.positions), &tris(&lid.turned(lid.closed_turn)), oo)
    };
    let miss = |r: &[[f64; 3]; 5]| -> f64 {
        let (mut sum, mut n) = (0.0, 0.0);
        for i in 0..5 {
            for c in 1..3 {
                if !target[i][c].is_finite() {
                    continue;
                }
                let d = r[i][c] - target[i][c];
                sum += if d.is_finite() { d.abs() } else { 3.0 };
                n += 1.0;
            }
        }
        if n > 0.0 { sum / n } else { 0.0 }
    };
    let before = miss(&of(start));
    let mut best = (start, before);
    for step in [2.0f64, 1.0, 0.5, 0.25] {
        loop {
            let mut moved = false;
            for d in [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]] {
                let h = [best.0[0] + d[0] * step, best.0[1] + d[1] * step];
                let m = miss(&of(h));
                if m < best.1 - 1e-3 {
                    best = (h, m);
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
    }
    (best.0, before, best.1)
}

/// A sheet of one head, as `sheet` draws it, for any lid builder: KOTOR's piece on KOTOR's head, ours on KOTOR's head (with KOTOR's
/// hinge) and ours on our head (with `hinge`).
fn sheet_of(k: &KotorEye, ko: &head_eyes::lid::Opening, o: &OurEye, oo: &head_eyes::lid::Opening, make: &dyn Fn(&head_eyes::lid::Opening, f64, f64) -> head_eyes::lid::Lid, hinge: [f64; 2], path: &std::path::Path) {
    let flat = |tris: &[Tri], colour: [f64; 3]| -> Vec<Paint> { tris.iter().map(|t| Paint { t: *t, uv: [[0.0; 2]; 3], tex: None, colour }).collect() };
    let pic = 300u32;
    let tris_of = |lid: &head_eyes::lid::Lid, closed: bool| -> Vec<Tri> {
        let ps = if closed { lid.turned(lid.closed_turn) } else { lid.positions.clone() };
        lid.triangles.iter().map(|t| t.map(|i| ps[i as usize])).collect()
    };
    let on_kotor = make(ko, k.pivot[1], k.pivot[2]);
    let ours = make(oo, hinge[0], hinge[1]);
    let red = [220.0, 60.0, 60.0];
    let purple = [150.0, 80.0, 170.0];
    let rows: [(&[Tri], &[Tri], Vec<Tri>, Vec<Tri>, [f64; 3]); 3] = [
        (&k.skin_wide, &k.ball, k.lid.clone(), k.lid_closed.clone(), red),
        (&k.skin_wide, &k.ball, tris_of(&on_kotor, false), tris_of(&on_kotor, true), purple),
        (&o.skin_wide, &o.ball, tris_of(&ours, false), tris_of(&ours, true), purple),
    ];
    let cols: [(f64, f64, u8); 8] = [(0.0, 90.0, 0), (0.0, 50.0, 0), (0.0, 0.0, 1), (35.0, 20.0, 1), (0.0, 50.0, 1), (0.0, 0.0, 2), (35.0, 20.0, 2), (90.0, 0.0, 2)];
    let mut img = image::RgbImage::from_pixel(pic * cols.len() as u32, pic * 3, image::Rgb([255, 255, 255]));
    for (r, (skin, ball, open, closed, colour)) in rows.iter().enumerate() {
        for (c, &(yaw, pitch, kind)) in cols.iter().enumerate() {
            let lid = if kind == 2 { closed } else { open };
            let mut all = flat(lid, *colour);
            if kind > 0 {
                all.extend(flat(skin, [205.0, 170.0, 150.0]));
                all.extend(flat(ball, [235.0, 235.0, 235.0]));
            }
            let cam = Camera { yaw, pitch, centre: [2.0, 2.0, 8.0], half: if kind == 0 { 22.0 } else { 17.0 }, near: if yaw > 60.0 { 14.0 } else { 200.0 } };
            image::imageops::overlay(&mut img, &render(&all, &[], cam, pic), (c as u32 * pic) as i64, (r as u32 * pic) as i64);
        }
    }
    img.save(path).unwrap();
}
