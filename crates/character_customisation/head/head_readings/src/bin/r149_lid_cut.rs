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
    let (Some(a), Some(b)) = (head_eyes::lid::opening(&k[0].skin, &k[0].ball), head_eyes::lid::opening(&k[1].skin, &k[1].ball)) else {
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
                    let (Some(ko), Some(oo)) = (head_eyes::lid::opening(&k[e].skin, &k[e].ball), o[e].opening.as_ref()) else { return None };
                    let lid = build(oo, &s);
                    let tris: Vec<Tri> = lid.triangles.iter().map(|t| t.map(|i| lid.positions[i as usize])).collect();
                    Some(READ_AT.map(|t| cuts(&k[e], &ko, &Other::Ours(&o[e]), oo, &tris, t).map(|(a, b)| station(&a, &b)).unwrap_or_default()))
                });
                (st, noise_of(&k))
            });
            report(&kotor, &heads, &rows, &args[2]);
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
                    let op = head_eyes::lid::opening(&e.skin, &e.ball)?;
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
                    .filter_map(|e| Some((e, head_eyes::lid::opening(&k[e].skin, &k[e].ball)?, o[e].opening.clone()?)))
                    .flat_map(|(e, ko, oo)| {
                        let (k, o) = (&k[e], &o[e]);
                        CUT_AT.map(|t| {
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
                let (Some(ko), Some(oo)) = (head_eyes::lid::opening(&k[0].skin, &k[0].ball), o[0].opening.clone()) else { return None };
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
            let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let values: serde_json::Value = serde_json::from_slice(&std::fs::read(&args[1]).unwrap()).unwrap();
            let heads: Vec<String> = if args.len() > 3 { args[3..].to_vec() } else { kotor.heads() };
            let fr = kotor.frame;
            let all = par_map(heads.len(), |i| {
                let h = &heads[i];
                let s = shape_of(&values, h);
                let o = our_eyes(&kit, h, &fr);
                let eyes: Vec<serde_json::Value> = o
                    .iter()
                    .filter_map(|e| {
                        let lid = build(e.opening.as_ref()?, &s);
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
            std::fs::write(&args[2], format!("window.WEDGE = {};\n", serde_json::Value::Object(map))).unwrap();
        }
        Some("noise") => {
            // KOTOR's left eye against its own right eye (both in their own frames, the right one mirrored)
            let heads = kotor.heads();
            let rows = par_map(heads.len(), |i| {
                let k = kotor.eyes(&heads[i]);
                let (Some(a), Some(b)) = (head_eyes::lid::opening(&k[0].skin, &k[0].ball), head_eyes::lid::opening(&k[1].skin, &k[1].ball)) else {
                    return ([None, None], [0.0; NR]);
                };
                ([Some(READ_AT.map(|t| cuts(&k[0], &a, &Other::Kotor(&k[1]), &b, &k[1].lid, t).map(|(x, y)| station(&x, &y)).unwrap_or_default())), None], [0.0; NR])
            });
            report(&kotor, &heads, &rows, &args[1]);
        }
        _ => panic!("usage: r149_lid_cut look <out dir> <head> ... | cut <values.json> <out.json>"),
    }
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
    let (Some(ko), Some(oo)) = (head_eyes::lid::opening(&k.skin, &k.ball), o.opening.as_ref()) else { return sheet };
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
    let at = |op: &head_eyes::lid::Opening| -> [f64; 2] {
        let x = op.upper[0][0] + t * (op.upper[op.upper.len() - 1][0] - op.upper[0][0]) + 1.3e-4;
        arch_at(op, x).unwrap_or([0.0, 0.0])
    };
    let (ak, ao) = (at(ko), at(oo));
    [ak[0] + k.frame.c[2] - ao[0] - o.frame.c[2], ak[1] + k.frame.c[1] - ao[1] - o.frame.c[1]]
}
