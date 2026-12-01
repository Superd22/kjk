//! Reading 151, our head's own skin lid closed, with no lid piece and no lashes.
//!
//! Usage:
//! - `r151_lid_close mh <out dir> <head> ...`: MakeHuman's eye closing shapes (`lids/mh_eye_closure.bin`, written by
//!   `likeness-fit/mh_closure.py`) added to each head as they are. `<head>.png` shows KOTOR's eye open and closed by its own lid
//!   piece, then ours with the shape at 0, a half and 1, each from the front, from three quarters and from the temple's side.
//!
//! - `r151_lid_close scaled <out dir> <head> ...`: the same shapes, with each column of the lid moved further or less far so that the
//!   upper lid's edge lands on the head's own lower lid, and no moved vertex ends deeper in the eyeball than it began. It also prints,
//!   over the middle four fifths of the eye, the largest gap left between the closed upper edge and the lower edge, and how far at
//!   most the upper edge passes below the lower edge.
//!
//! - `r151_lid_close bone <out dir> <head> ...`: the scaled shape turned into what kjk can play: a hinge for KOTOR's lid bone and a
//!   weight per skin vertex, so that the bone's 34 degree turn closes the lid. `<head>.png` shows KOTOR's eye open and closed, then
//!   ours open, closed by the scaled shape, and with the bone turned 17 and 34 degrees. `all.png` has one row per head: KOTOR's eye open
//!   and closed from the front, ours open, with the bone at 17 and at 34 degrees from the front, and at 34 degrees from three
//!   quarters. It prints how far the bone's closed lid lies
//!   from the scaled shape's, as a mean and at worst, and the hinge's place from the eyeball's centre.
//!
//! Each state is read two ways. The white left is the area of eyeball that still shows from the front, as a share of the area that
//! shows with the eye open. The skin in the eyeball is how deep the deepest skin vertex round the eye lies inside the eyeball, in mm.

#[path = "lids_common/mod.rs"]
mod common;

use common::*;
use std::path::PathBuf;

fn flat(tris: &[Tri], colour: [f64; 3]) -> Vec<Paint> {
    tris.iter().map(|t| Paint { t: *t, uv: [[0.0; 2]; 3], tex: None, colour }).collect()
}

const PIC: u32 = 320;
const VIEWS: [(f64, f64); 3] = [(0.0, 0.0), (35.0, 20.0), (90.0, 0.0)];
const SKIN: [f64; 3] = [205.0, 170.0, 150.0];
const BALL_WHITE: [f64; 3] = [235.0, 235.0, 235.0];

fn row(skin: &[Tri], ball: &[Tri], lid: &[Tri]) -> image::RgbImage {
    let mut img = image::RgbImage::new(PIC * VIEWS.len() as u32, PIC);
    for (c, &(yaw, pitch)) in VIEWS.iter().enumerate() {
        let mut all = flat(skin, SKIN);
        all.extend(flat(ball, BALL_WHITE));
        all.extend(flat(lid, [220.0, 60.0, 60.0]));
        let cam = Camera { yaw, pitch, centre: [2.0, 2.0, 8.0], half: 17.0, near: if yaw > 60.0 { 14.0 } else { 200.0 } };
        image::imageops::overlay(&mut img, &render(&all, &[], cam, PIC), (c as u32 * PIC) as i64, 0);
    }
    img
}

/// The area of eyeball that shows from the front, in mm2.
fn white_area(skin: &[Tri], ball: &[Tri]) -> f64 {
    white(skin, ball).1.iter().filter(|w| **w).count() as f64 * PX * PX
}

/// How deep the deepest skin vertex lies inside the eyeball whose radii are `radii`, in mm.
fn deepest(skin: &[Tri], radii: P3) -> f64 {
    let mean = (radii[0] + radii[1] + radii[2]) / 3.0;
    let out = |p: &P3| ((p[0] / radii[0]).powi(2) + (p[1] / radii[1]).powi(2) + (p[2] / radii[2]).powi(2)).sqrt();
    skin.iter().flatten().filter(|p| p[2] > 0.0).map(|p| (1.0 - out(p)) * mean).fold(0.0, f64::max)
}

/// MakeHuman's closing shape for one eye, moved further or less far per column so that the upper lid's edge lands on the lower lid.
/// `raw` is the head (metres), `shape` the eye's shape on its vertices (metres), and `o` the eye read on the open head. Returns each
/// moved vertex with its move at full closing, in the eye's frame (mm), and per mm column across the eye the closed edge's height
/// above the lower edge. `more` is how much further each mm column's edge must travel than the opening's height there, in mm.
fn scaled_by(raw: &[P3], shape: &[f64], o: &OurEye, fr: &Frame, more: &[f64]) -> (Vec<(usize, P3, P3)>, Vec<f64>) {
    let op = o.opening.as_ref().expect("no opening");
    let (x_in, x_out) = (op.upper[0][0], op.upper[op.upper.len() - 1][0]);
    let moved: Vec<(usize, P3, P3)> = (0..raw.len())
        .filter(|&i| (0..3).any(|c| shape[3 * i + c] != 0.0))
        .map(|i| {
            let d = fr.dir([shape[3 * i], shape[3 * i + 1], shape[3 * i + 2]]).map(|v| v * fr.scale);
            (i, o.frame.to(fr.local(raw[i])), [d[0] * o.frame.mx, d[1], d[2]])
        })
        .collect();
    // per mm column: the opening's height, and how far MakeHuman's shape moves the lid's edge down there
    let cols: Vec<f64> = (0..=((x_out - x_in).ceil() as usize)).map(|k| x_in + k as f64).collect();
    let at = |x: f64| ((x - x_in) / (x_out - x_in) * (op.upper.len() - 1) as f64).round().clamp(0.0, (op.upper.len() - 1) as f64) as usize;
    let travel = |x: f64| moved.iter().filter(|m| (m.1[0] - x).abs() < 1.5).map(|m| -m.2[1]).fold(0.0, f64::max);
    let by: Vec<f64> = cols.iter().enumerate().map(|(k, &x)| ((op.upper[at(x)][1] - op.lower[at(x)][1] + 0.3 + more.get(k).copied().unwrap_or(0.0)) / travel(x).max(0.5)).clamp(0.2, 2.5)).collect();
    if std::env::var("COLUMNS_OUT").is_ok() {
        for (k, &x) in cols.iter().enumerate() {
            eprintln!("  x {x:6.1}  opening {:4.1} mm  MakeHuman moves the edge {:4.1} mm  times {:.2}", op.upper[at(x)][1] - op.lower[at(x)][1], travel(x), by[k]);
        }
    }
    let smooth: Vec<f64> = (0..by.len()).map(|k| (k.saturating_sub(2)..=(k + 2).min(by.len() - 1)).map(|j| by[j]).sum::<f64>() / ((k + 2).min(by.len() - 1) - k.saturating_sub(2) + 1) as f64).collect();
    let by_at = |x: f64| {
        let f = (x - x_in).clamp(0.0, (smooth.len() - 1) as f64);
        let k = (f.floor() as usize).min(smooth.len() - 2);
        smooth[k] + (f - k as f64) * (smooth[k + 1] - smooth[k])
    };
    let out_of = |p: P3| ((p[0] / o.radii[0]).powi(2) + (p[1] / o.radii[1]).powi(2) + (p[2] / o.radii[2]).powi(2)).sqrt();
    let moved: Vec<(usize, P3, P3)> = moved
        .into_iter()
        .map(|(i, p, d)| {
            let s = by_at(p[0]);
            let mut q = [p[0] + s * d[0], p[1] + s * d[1], p[2] + s * d[2]];
            // no deeper in the eyeball than it began, and never inside it if it began outside
            let (now, least) = (out_of(q), out_of(p).min(1.02));
            if now < least {
                q = q.map(|v| v * least / now);
            }
            (i, p, [q[0] - p[0], q[1] - p[1], q[2] - p[2]])
        })
        .collect();
    let edge: Vec<f64> = cols
        .iter()
        .map(|&x| moved.iter().filter(|m| (m.1[0] - x).abs() < 2.5).map(|m| m.1[1] + m.2[1]).fold(f64::MAX, f64::min) - op.lower[at(x)][1])
        .collect();
    (moved, edge)
}

/// The head with both eyes' moved vertices `by` of the way along their moves.
fn moved_head(raw: &[P3], open: &[OurEye; 2], moves: &[Vec<(usize, P3, P3)>; 2], fr: &Frame, by: f64) -> Vec<P3> {
    let mut shown = raw.to_vec();
    for e in 0..2 {
        for (i, p, d) in &moves[e] {
            shown[*i] = fr.world(open[e].frame.back(add(*p, scale(*d, by))));
        }
    }
    shown
}

/// `scaled_by` for both eyes, repeated until no white shows through the closed lids: after each round, every mm column where white
/// still shows from the front is moved further by the height of that white.
fn scaled(kit: &head_readings::viewer2::Kit, raw: &[P3], shape: &[f64], open: &[OurEye; 2], fr: &Frame) -> [(Vec<(usize, P3, P3)>, Vec<f64>); 2] {
    let n = raw.len();
    let mut more: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
    let mut out = [0, 1].map(|e| scaled_by(raw, &shape[3 * n * e..3 * n * (e + 1)], &open[e], fr, &more[e]));
    for _ in 0..3 {
        let shown = moved_head(raw, open, &[out[0].0.clone(), out[1].0.clone()], fr, 1.0);
        let closed = our_eyes_of(kit, raw, &shown, fr);
        for e in 0..2 {
            let x_in = open[e].opening.as_ref().unwrap().upper[0][0];
            let (d, mask) = white(&closed[e].skin, &closed[e].ball);
            more[e].resize(out[e].1.len(), 0.0);
            for (k, _) in mask.iter().enumerate().filter(|(_, w)| **w) {
                let col = (d.xy(k % d.n, k / d.n)[0] - x_in).round();
                if col >= 0.0 && (col as usize) < more[e].len() {
                    more[e][col as usize] += PX * PX;
                }
            }
        }
        out = [0, 1].map(|e| scaled_by(raw, &shape[3 * n * e..3 * n * (e + 1)], &open[e], fr, &more[e]));
    }
    out
}

/// The hinge (height and depth from the eyeball's centre, mm) and each moved vertex's weight on the lid bone for which the bone's
/// closing turn comes closest to the moves `moved` (the eye's frame, mm). A vertex with the weight w goes w of the way to where the
/// turn alone would take it, as kjk's skinning does. Returns the hinge, the weights, and the mean and the largest distance left.
fn to_bone(moved: &[(usize, P3, P3)]) -> ([f64; 2], Vec<f64>, f64, f64) {
    let weights = |h: [f64; 2]| -> (Vec<f64>, f64, f64) {
        let (mut sum, mut worst) = (0.0, 0.0f64);
        let w: Vec<f64> = moved
            .iter()
            .map(|(_, p, d)| {
                let a = sub(head_eyes::lid::turn(*p, [0.0, h[0], h[1]], CLIP_TURN_DEG), *p);
                let w = (dot(*d, a) / dot(a, a).max(1e-9)).clamp(0.0, 1.0);
                let left = norm(sub(*d, scale(a, w)));
                sum += left;
                worst = worst.max(left);
                w
            })
            .collect();
        (w, sum / moved.len().max(1) as f64, worst)
    };
    let mut best = ([0.0, 0.0], f64::MAX);
    for step in [2.0, 0.5, 0.125] {
        let centre = best.0;
        let reach = if step == 2.0 { 8 } else { 4 };
        for i in -reach..=reach {
            for j in -reach..=reach {
                let h = [centre[0] + i as f64 * step, centre[1] + j as f64 * step];
                let (_, mean, worst) = weights(h);
                if mean + 0.25 * worst < best.1 {
                    best = (h, mean + 0.25 * worst);
                }
            }
        }
    }
    let (w, mean, worst) = weights(best.0);
    (best.0, w, mean, worst)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let kotor = Kotor::load();
    let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
    match args.first().map(String::as_str) {
        Some("mh") => {
            let out = PathBuf::from(&args[1]);
            std::fs::create_dir_all(&out).unwrap();
            let shape = head_readings::io::f64s(&data_dir().join("lids/mh_eye_closure.bin"));
            println!("head: white left and skin in the eyeball (mm), with MakeHuman's closing shape at 0, a half and 1, on the eye at +x");
            for h in &args[2..] {
                let raw: Vec<P3> = kit.build(h).chunks_exact(3).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
                let n = raw.len();
                assert_eq!(shape.len(), 6 * n, "the closing shapes are not on this head's vertices");
                let k = &kotor.eyes(h)[0];
                let mut sheet = image::RgbImage::new(PIC * VIEWS.len() as u32, PIC * 5);
                image::imageops::overlay(&mut sheet, &row(&k.skin_wide, &k.ball, &k.lid), 0, 0);
                image::imageops::overlay(&mut sheet, &row(&k.skin_wide, &k.ball, &k.lid_closed), 0, PIC as i64);
                let mut open_white = 0.0;
                let mut line = format!("{h:16}");
                for (r, by) in [0.0, 0.5, 1.0].iter().enumerate() {
                    let shown: Vec<P3> = (0..n).map(|i| [0, 1, 2].map(|c| raw[i][c] + by * (shape[3 * i + c] + shape[3 * (n + i) + c]))).collect();
                    let o = &our_eyes_of(&kit, &raw, &shown, &kotor.frame)[0];
                    image::imageops::overlay(&mut sheet, &row(&o.skin_wide, &o.ball, &[]), 0, ((2 + r as u32) * PIC) as i64);
                    let area = white_area(&o.skin, &o.ball);
                    if r == 0 {
                        open_white = area;
                    }
                    line += &format!("  {:3.0}% {:4.1}", 100.0 * area / open_white.max(1e-9), deepest(&o.skin, o.radii));
                }
                println!("{line}");
                sheet.save(out.join(format!("{h}.png"))).unwrap();
            }
        }
        Some("scaled") => {
            let out = PathBuf::from(&args[1]);
            std::fs::create_dir_all(&out).unwrap();
            let shape = head_readings::io::f64s(&data_dir().join("lids/mh_eye_closure.bin"));
            println!("head: white left at a half and at 1, then the largest gap and the furthest pass below the lower edge (mm), on the eye at +x");
            for h in &args[2..] {
                let raw: Vec<P3> = kit.build(h).chunks_exact(3).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
                let open = our_eyes_of(&kit, &raw, &raw, &kotor.frame);
                let both = scaled(&kit, &raw, &shape, &open, &kotor.frame);
                let moves = [both[0].0.clone(), both[1].0.clone()];
                let k = &kotor.eyes(h)[0];
                let mut sheet = image::RgbImage::new(PIC * VIEWS.len() as u32, PIC * 5);
                image::imageops::overlay(&mut sheet, &row(&k.skin_wide, &k.ball, &k.lid), 0, 0);
                image::imageops::overlay(&mut sheet, &row(&k.skin_wide, &k.ball, &k.lid_closed), 0, PIC as i64);
                let open_white = white_area(&open[0].skin, &open[0].ball);
                let mut line = format!("{h:16}");
                for (r, by) in [0.0, 0.5, 1.0].iter().enumerate() {
                    let shown = moved_head(&raw, &open, &moves, &kotor.frame, *by);
                    let o = &our_eyes_of(&kit, &raw, &shown, &kotor.frame)[0];
                    image::imageops::overlay(&mut sheet, &row(&o.skin_wide, &o.ball, &[]), 0, ((2 + r as u32) * PIC) as i64);
                    if r > 0 {
                        line += &format!("  {:3.0}%", 100.0 * white_area(&o.skin, &o.ball) / open_white.max(1e-9));
                    }
                }
                let edge = &both[0].1;
                let middle = &edge[edge.len() / 10..edge.len() - edge.len() / 10];
                println!("{line}   gap {:4.1}  below {:4.1}", middle.iter().copied().fold(0.0, f64::max), -middle.iter().copied().fold(0.0, f64::min));
                sheet.save(out.join(format!("{h}.png"))).unwrap();
            }
        }
        Some("bone") => {
            let out = PathBuf::from(&args[1]);
            std::fs::create_dir_all(&out).unwrap();
            let shape = head_readings::io::f64s(&data_dir().join("lids/mh_eye_closure.bin"));
            let mut all = image::RgbImage::new(PIC * 6, PIC * (args.len() as u32 - 2));
            println!("head: the bone's closed lid against the scaled shape's (mean and worst, mm), the hinge above and in front of the eyeball's centre (mm), the white left with the bone at 17 and at 34 degrees, on the eye at +x");
            for h in &args[2..] {
                let raw: Vec<P3> = kit.build(h).chunks_exact(3).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
                let open = our_eyes_of(&kit, &raw, &raw, &kotor.frame);
                let both = scaled(&kit, &raw, &shape, &open, &kotor.frame);
                let moves = [both[0].0.clone(), both[1].0.clone()];
                let bones = [to_bone(&moves[0]), to_bone(&moves[1])];
                let k = &kotor.eyes(h)[0];
                let mut sheet = image::RgbImage::new(PIC * VIEWS.len() as u32, PIC * 6);
                image::imageops::overlay(&mut sheet, &row(&k.skin_wide, &k.ball, &k.lid), 0, 0);
                image::imageops::overlay(&mut sheet, &row(&k.skin_wide, &k.ball, &k.lid_closed), 0, PIC as i64);
                // the overview's row: KOTOR open and closed from the front, ours open, at 17 and at 34 degrees from the front, and at
                // 34 degrees from three quarters
                let at = args[2..].iter().position(|a| a == h).unwrap() as u32;
                let mut tile = |from: &image::RgbImage, row: u32, view: u32, to: u32| {
                    let part = image::imageops::crop_imm(from, view * PIC, row * PIC, PIC, PIC).to_image();
                    image::imageops::overlay(&mut all, &part, (to * PIC) as i64, (at * PIC) as i64);
                };
                let open_white = white_area(&open[0].skin, &open[0].ball);
                let mut line = format!("{h:16}  {:4.2} {:4.2}   hinge {:5.1} {:5.1}  ", bones[0].2, bones[0].3, bones[0].0[0], bones[0].0[1]);
                // the states: open, the scaled shape, the bone at 17 and at 34 degrees
                for (r, state) in [None, Some(None), Some(Some(0.5)), Some(Some(1.0))].iter().enumerate() {
                    let mut shown = raw.clone();
                    for e in 0..2 {
                        let pivot = [0.0, bones[e].0[0], bones[e].0[1]];
                        for (m, (i, p, d)) in moves[e].iter().enumerate() {
                            let q = match state {
                                None => *p,
                                Some(None) => add(*p, *d),
                                Some(Some(by)) => add(*p, scale(sub(head_eyes::lid::turn(*p, pivot, by * CLIP_TURN_DEG), *p), bones[e].1[m])),
                            };
                            shown[*i] = kotor.frame.world(open[e].frame.back(q));
                        }
                    }
                    let o = &our_eyes_of(&kit, &raw, &shown, &kotor.frame)[0];
                    image::imageops::overlay(&mut sheet, &row(&o.skin_wide, &o.ball, &[]), 0, ((2 + r as u32) * PIC) as i64);
                    if r >= 2 {
                        line += &format!("  {:3.0}%", 100.0 * white_area(&o.skin, &o.ball) / open_white.max(1e-9));
                    }
                }
                println!("{line}");
                for (row, view, to) in [(0, 0, 0), (1, 0, 1), (2, 0, 2), (4, 0, 3), (5, 0, 4), (5, 1, 5)] {
                    tile(&sheet, row, view, to);
                }
                sheet.save(out.join(format!("{h}.png"))).unwrap();
            }
            all.save(out.join("all.png")).unwrap();
        }
        _ => panic!("usage: r151_lid_close mh|scaled|bone <out dir> <head> ..."),
    }
}
