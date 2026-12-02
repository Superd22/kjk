//! Reading 151, our head's own upper lid closed by KOTOR's lid bone, with no lid piece and no lashes.
//!
//! The skin round each eye is MakeHuman's grid of rings and spokes (`lids/mh_lid_rings.json`, written by
//! `likeness-fit/mh_lid_rings.py`). `rig` finds, per eye, a hinge for the lid bone and a weight per skin vertex, so that the bone's
//! 34 degree turn brings the upper lid's edge down onto the lower lid's.
//!
//! Usage:
//! - `r151_lid_close rig <out dir> <head> ...|all`: `<head>.png` shows KOTOR's eye open and closed by its own lid piece, then each
//!   of our eyes open, with the bone turned 17 degrees and 34 degrees, from the front, from three quarters above, from the nose's
//!   side and from below. `all.png` has one row per head: KOTOR's eye open and closed, ours open, half closed and closed from the
//!   front, closed from three quarters and from the nose's side, and the other eye closed. It prints one line per eye.
//! - `r151_lid_close blink <out dir> <head> ...`: the frames `f000.png` on of a blink at KOTOR's speed and then a slow one, with one
//!   tile pair per head, two heads across: the eye at +x from the front and from three quarters above.
//!
//! `SET` names a solved set other than the one viewer 2's page names.
//!
//! With `TIDY=1`, `rig` and `blink` first put each opening's border in order (`head_eyes::border`), a step that is still a trial.
//!
//! - `r151_lid_close grid <head>`: each spoke's first eight rings in the eye's frame, with MakeHuman's closing travel there.
//! - `r151_lid_close cause <head> ...|all`: where the lining sticks out past the lids' edge (`head_eyes::border::sticking_out`), on
//!   the head and on its sex's base, and the sliders that push it out most.

#[path = "lids_common/mod.rs"]
mod common;

use common::*;
use head_eyes::lid_close::{MARGIN, Rig, Rings, rig, turned};
use std::path::PathBuf;

fn flat(tris: &[Tri], colour: [f64; 3]) -> Vec<Paint> {
    tris.iter().map(|t| Paint { t: *t, uv: [[0.0; 2]; 3], tex: None, colour }).collect()
}

const PIC: u32 = 480;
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

/// The head `raw` (metres), with both eyes' borders put in order (`head_eyes::border`) when `TIDY=1` is set. It then also prints how
/// many vertices moved when `TIDY_OUT` is set.
fn tidied(kit: &head_readings::viewer2::Kit, raw: &[P3], fr: &Frame) -> Vec<P3> {
    if std::env::var("TIDY").as_deref() != Ok("1") {
        return raw.to_vec();
    }
    let open = our_eyes_of(kit, raw, raw, fr);
    let all = Rings::both();
    let mut out = raw.to_vec();
    for e in 0..2 {
        let o = &open[e];
        let moved = head_eyes::border::tidy(&all[e], &|i| o.frame.to(fr.local(raw[i])), o.radii);
        if std::env::var("TIDY_OUT").is_ok() {
            eprintln!("  eye {e}: {} vertices of the border moved, the furthest by {:.1} mm", moved.len(), moved.iter().map(|&(i, q)| norm(sub(q, o.frame.to(fr.local(raw[i]))))).fold(0.0, f64::max));
        }
        for (i, q) in moved {
            out[i] = fr.world(o.frame.back(q));
        }
    }
    out
}

/// How far the lining may stick out past the edge before it counts, in mm.
const OUT: f64 = 0.5;

fn key(p: P3) -> [i64; 3] {
    p.map(|v| (v * 1000.0).round() as i64)
}

/// The skin round the eye, smooth shaded as kjk shades it, with the eyeball, seen by `cam`. `rest` are the vertices' places with the
/// eye open: vertices that share a place there share a normal.
fn picture(pts: &[P3], rest: &[P3], tris: &[[u32; 3]], ball: &[Tri], cam: Camera, px: u32) -> image::RgbImage {
    painted(pts, rest, tris, ball, cam, px, &|_| SKIN)
}

/// `picture` with each skin triangle in the colour `colour_of` gives it.
fn painted(pts: &[P3], rest: &[P3], tris: &[[u32; 3]], ball: &[Tri], cam: Camera, px: u32, colour_of: &dyn Fn(&[u32; 3]) -> [f64; 3]) -> image::RgbImage {
    let near: Vec<[u32; 3]> = tris.iter().copied().filter(|t| t.iter().any(|&i| norm(rest[i as usize]) < 90.0)).collect();
    let mut normals: std::collections::HashMap<[i64; 3], P3> = std::collections::HashMap::new();
    for t in &near {
        let [a, b, c] = t.map(|i| pts[i as usize]);
        let nrm = cross(sub(b, a), sub(c, a));
        for &i in t {
            let e = normals.entry(key(rest[i as usize])).or_insert([0.0; 3]);
            *e = add(*e, nrm);
        }
    }
    let turn = |d: P3| sub(cam.view(add(d, cam.centre)), cam.view(cam.centre));
    let n = px as usize;
    let mut depth = vec![f64::NEG_INFINITY; n * n];
    let mut img = image::RgbImage::from_pixel(px, px, image::Rgb([40, 44, 52]));
    let light = scale([0.25, 0.45, 1.0], 1.0 / norm([0.25, 0.45, 1.0]));
    let s = px as f64 / (2.0 * cam.half);
    let mut draw = |v: [P3; 3], nrm: [P3; 3], colour: [f64; 3]| {
        if v.iter().any(|q| q[2] > cam.near) {
            return;
        }
        let [a, b, c] = v.map(|q| [(q[0] + cam.half) * s - 0.5, (cam.half - q[1]) * s - 0.5, q[2]]);
        let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if den.abs() < 1e-12 {
            return;
        }
        let (x0, x1) = (a[0].min(b[0]).min(c[0]), a[0].max(b[0]).max(c[0]));
        let (y0, y1) = (a[1].min(b[1]).min(c[1]), a[1].max(b[1]).max(c[1]));
        if x1 < 0.0 || y1 < 0.0 || x0 > n as f64 || y0 > n as f64 {
            return;
        }
        for j in (y0.ceil().max(0.0) as usize)..=(y1.floor().min(n as f64 - 1.0) as usize) {
            for i in (x0.ceil().max(0.0) as usize)..=(x1.floor().min(n as f64 - 1.0) as usize) {
                let (x, y) = (i as f64, j as f64);
                let w0 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
                let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
                let w2 = 1.0 - w0 - w1;
                if w0 < -1e-9 || w1 < -1e-9 || w2 < -1e-9 {
                    continue;
                }
                let d = w0 * a[2] + w1 * b[2] + w2 * c[2];
                if d <= depth[j * n + i] {
                    continue;
                }
                depth[j * n + i] = d;
                let m = add(add(scale(nrm[0], w0), scale(nrm[1], w1)), scale(nrm[2], w2));
                let lit = 0.35 + 0.65 * (dot(m, light) / norm(m).max(1e-12)).abs();
                img.put_pixel(i as u32, j as u32, image::Rgb(colour.map(|c| (c * lit).clamp(0.0, 255.0) as u8)));
            }
        }
    };
    for t in &near {
        draw(t.map(|i| cam.view(pts[i as usize])), t.map(|i| turn(normals[&key(rest[i as usize])])), colour_of(t));
    }
    for t in ball {
        let flat = cross(sub(t[1], t[0]), sub(t[2], t[0]));
        draw(t.map(|q| cam.view(q)), [turn(flat); 3], BALL_WHITE);
    }
    img
}

/// The area of the upper lid's skin that faces away from the front, in mm2: the triangles from the lid's edge up with a moved corner.
/// A closed lid is one sheet that faces the front, so any such area is a fold.
fn folded(pts: &[P3], tris: &[[u32; 3]], r: &Rings, rig: &Rig) -> f64 {
    let moved: std::collections::HashSet<usize> = rig.weights.iter().filter(|w| w.1 > 0.0).map(|w| w.0).collect();
    let front: std::collections::HashSet<usize> = r.at[MARGIN..].iter().flatten().flatten().copied().collect();
    let area = |t: &[u32; 3]| {
        let [a, b, c] = t.map(|i| pts[i as usize]);
        0.5 * cross(sub(b, a), sub(c, a))[2]
    };
    let lid: Vec<f64> = tris.iter().filter(|t| t.iter().all(|&i| front.contains(&(i as usize))) && t.iter().any(|&i| moved.contains(&(i as usize)))).map(area).collect();
    let sense = lid.iter().sum::<f64>().signum();
    lid.iter().map(|a| (-a * sense).max(0.0)).sum()
}

/// The white that shows between the corners `span` from the direction `yaw`, `pitch` (degrees, as a camera's), in mm2. The eyeball
/// is wider than the opening, and what shows of it past a corner is not the lid's to hide.
fn white_from(pts: &[P3], tris: &[[u32; 3]], ball: &[Tri], span: [f64; 2], yaw: f64, pitch: f64) -> f64 {
    let cam = Camera { yaw, pitch, centre: [0.0; 3], half: 1.0, near: 0.0 };
    let skin: Vec<Tri> = tris.iter().filter(|t| t.iter().any(|&i| norm(pts[i as usize]) < 90.0)).map(|t| t.map(|i| cam.view(pts[i as usize]))).collect();
    let ball: Vec<Tri> = ball.iter().filter(|t| t.iter().all(|q| q[0] > span[0] && q[0] < span[1])).map(|t| t.map(|q| cam.view(q))).collect();
    white_area(&skin, &ball)
}

/// The area of eyeball that shows from the front, in mm2.
fn white_area(skin: &[Tri], ball: &[Tri]) -> f64 {
    white(skin, ball).1.iter().filter(|w| **w).count() as f64 * PX * PX
}

/// How deep a tooth or a notch in the closed lid's line may be before it counts as a sliver, in mm. The line's dip at a point is its
/// height there against the mean of its heights a span to either side. A tooth or a step dips as deep over half a span as over a whole
/// one, while a smooth bend dips a quarter as deep, so the depth read is four times the dip over half of `SPAN`, less the dip over
/// `SPAN`, over three: nothing for a bend, the whole depth for a tooth.
const TOOTH: f64 = 0.3;
const SPAN: f64 = 1.0;
/// How near a corner the line is not read, in mm: the corners themselves are sharp.
const CORNER: f64 = 0.6;

/// The lowest point of the closed upper lid's skin seen from the front, per column of `PX` mm across the eye, where any shows: the line
/// a closed eye shows between the upper lid and the lower one. Also how much white shows, in mm2.
struct Line {
    x: Vec<f64>,
    y: Vec<Option<f64>>,
    white: f64,
}

fn closed_line(now: &[P3], tris: &[[u32; 3]], ball: &[Tri], rig: &Rig) -> Line {
    let moved: std::collections::HashSet<u32> = rig.weights.iter().filter(|w| w.1 > 0.0).map(|w| w.0 as u32).collect();
    let mut d = Depth::wide(20.0);
    for t in tris.iter().filter(|t| t.iter().all(|&i| norm(now[i as usize]) < 25.0)) {
        d.tri(&t.map(|i| now[i as usize]), if t.iter().any(|i| moved.contains(i)) { LID } else { common::SKIN });
    }
    for t in ball {
        d.tri(t, BALL);
    }
    let (mut x, mut y) = (Vec::new(), Vec::new());
    for i in 0..d.n {
        x.push(d.xy(i, 0)[0]);
        y.push((0..d.n).rev().find(|&j| d.label[j * d.n + i] == LID).map(|j| d.xy(i, j)[1]));
    }
    let white = d.label.iter().filter(|&&l| l == BALL).count() as f64 * PX * PX;
    if std::env::var("CROSS").is_ok() {
        // where the line is the closed lid passing through the lower lid's skin rather than the lower lid's own edge
        let (mut lid, mut rest) = (Depth::wide(20.0), Depth::wide(20.0));
        for t in tris.iter().filter(|t| t.iter().all(|&i| norm(now[i as usize]) < 25.0)) {
            let q = t.map(|i| now[i as usize]);
            if t.iter().any(|i| moved.contains(i)) { lid.tri(&q, LID) } else { rest.tri(&q, common::SKIN) }
        }
        let (mut cross, mut all) = (0, 0);
        for (i, yy) in y.iter().enumerate() {
            let Some(yy) = yy else { continue };
            let j = ((d.half - yy) / PX - 0.5).round() as usize;
            let k = j * d.n + i;
            if rest.z[k].is_finite() && lid.z[k].is_finite() {
                all += 1;
                cross += usize::from((lid.z[k] - rest.z[k]).abs() < 0.1);
            }
        }
        eprintln!("  line columns where the lid passes through the lower lid's skin: {cross} of {all}");
    }
    Line { x, y, white }
}

struct Teeth {
    tooth: f64,
    tooth_at: f64,
    notch: f64,
    notch_at: f64,
    white: f64,
}

/// The deepest tooth (the line dips below its neighbours) and notch (it rises above them) between the corners `span`.
fn teeth(line: &Line, span: [f64; 2]) -> Teeth {
    let step = (SPAN / PX).round() as usize;
    let half = step / 2;
    let mut t = Teeth { tooth: 0.0, tooth_at: 0.0, notch: 0.0, notch_at: 0.0, white: line.white };
    for i in step..line.x.len().saturating_sub(step) {
        let x = line.x[i];
        if x - SPAN < span[0] + CORNER || x + SPAN > span[1] - CORNER {
            continue;
        }
        let (Some(a), Some(c), Some(m), Some(d), Some(b)) = (line.y[i - step], line.y[i - half], line.y[i], line.y[i + half], line.y[i + step]) else { continue };
        let dip = (4.0 * ((c + d) / 2.0 - m) - ((a + b) / 2.0 - m)) / 3.0;
        if dip > t.tooth {
            (t.tooth, t.tooth_at) = (dip, x);
        }
        if -dip > t.notch {
            (t.notch, t.notch_at) = (-dip, x);
        }
    }
    t
}

/// The line as a picture: 40 pixels per mm over the eye, the corners in grey.
fn line_picture(line: &Line, span: [f64; 2]) -> image::RgbImage {
    let (x0, y0, s) = (span[0] - 1.0, 4.0, 40.0);
    let w = ((span[1] - span[0] + 2.0) * s) as u32;
    let mut img = image::RgbImage::from_pixel(w, (14.0 * s) as u32, image::Rgb([30, 30, 30]));
    for c in span {
        for j in 0..img.height() {
            img.put_pixel((((c - x0) * s) as u32).min(w - 1), j, image::Rgb([90, 90, 90]));
        }
    }
    for (x, y) in line.x.iter().zip(&line.y) {
        if let Some(y) = y {
            let (i, j) = ((x - x0) * s, (y0 - y) * s);
            if i >= 0.0 && j >= 0.0 && (i as u32) < w && (j as u32) < img.height() {
                img.put_pixel(i as u32, j as u32, image::Rgb([240, 220, 120]));
            }
        }
    }
    img
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let kotor = Kotor::load();
    let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), std::env::var("SET").ok().as_deref());
    match args.first().map(String::as_str) {
        Some("rig") => {
            let out = PathBuf::from(&args[1]);
            std::fs::create_dir_all(&out).unwrap();
            let all = Rings::both();
            let tris: Vec<[u32; 3]> = kit.triangles().chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
            const LOOKS: [(f64, f64); 4] = [(0.0, 0.0), (35.0, 20.0), (-35.0, 0.0), (0.0, -25.0)];
            const FROM: [(f64, f64); 5] = [(0.0, 0.0), (35.0, 0.0), (-35.0, 0.0), (0.0, 25.0), (0.0, -25.0)];
            let heads: Vec<String> = if args[2] == "all" { kotor.heads() } else { args[2..].to_vec() };
            let heads: Vec<String> = heads.into_iter().filter(|h| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| kit.build(h))).is_ok()).collect();
            let mut overview = image::RgbImage::new(PIC * 8, PIC * heads.len() as u32);
            println!("head and eye: the hinge above and in front of the eyeball's centre (mm), the largest weight, how far behind and in front of the lower edge the upper edge ends at most (mm), how deep the lid sinks into the eyeball (mm, summed), the white left at 17 degrees from the front, the closed lid's folded area (mm2), then the white left at 34 degrees from the front, from 35 degrees to the temple's side, to the nose's side, from 25 degrees above and below");
            for (at, h) in heads.iter().enumerate() {
                let raw: Vec<P3> = kit.build(h).chunks_exact(3).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
                let raw = tidied(&kit, &raw, &kotor.frame);
                let open = our_eyes_of(&kit, &raw, &raw, &kotor.frame);
                let mut sheet = image::RgbImage::new(PIC * LOOKS.len() as u32, PIC * 8);
                let k = &kotor.eyes(h)[0];
                image::imageops::overlay(&mut sheet, &row(&k.skin_wide, &k.ball, &k.lid), 0, 0);
                image::imageops::overlay(&mut sheet, &row(&k.skin_wide, &k.ball, &k.lid_closed), 0, PIC as i64);
                for e in 0..2 {
                    let o = &open[e];
                    let pts: Vec<P3> = raw.iter().map(|&q| o.frame.to(kotor.frame.local(q))).collect();
            let pts = head_eyes::lid_close::hooded(&Rings::both()[e], &pts, o.radii);
                    let rig = rig(&all[e], &|i| pts[i], o.radii);
                    let whites = white_from(&pts, &tris, &o.ball, rig.span, 0.0, 0.0);
                    let mut line = format!("{h:16} {e}  hinge {:5.1} {:5.1}  most {:.2}  behind {:4.2} front {:4.2} sunk {:4.2}  ", rig.hinge[0], rig.hinge[1], rig.most, rig.behind, rig.front, rig.sunk);
                    for (r, deg) in [0.0, 0.5 * CLIP_TURN_DEG, CLIP_TURN_DEG].iter().enumerate() {
                        let now = turned(&pts, &rig, *deg);
                        for (c, &(yaw, pitch)) in LOOKS.iter().enumerate() {
                            let cam = Camera { yaw, pitch, centre: [1.0, -1.0, 10.0], half: 13.0, near: 200.0 };
                            let pic = picture(&now, &pts, &tris, &o.ball, cam, PIC);
                            image::imageops::overlay(&mut sheet, &pic, (c as u32 * PIC) as i64, ((2 + 3 * e as u32 + r as u32) * PIC) as i64);
                            let to = match (e, r, c) {
                                (0, 0, 0) => Some(2),
                                (0, 1, 0) => Some(3),
                                (0, 2, 0) => Some(4),
                                (0, 2, 1) => Some(5),
                                (0, 2, 2) => Some(6),
                                (1, 2, 0) => Some(7),
                                _ => None,
                            };
                            if let Some(to) = to {
                                image::imageops::overlay(&mut overview, &pic, to * i64::from(PIC), (at as u32 * PIC) as i64);
                            }
                        }
                        if r == 1 {
                            line += &format!("{:3.0}%  ", 100.0 * white_from(&now, &tris, &o.ball, rig.span, 0.0, 0.0) / whites.max(1e-9));
                        }
                        if r == 2 {
                            line += &format!(" fold {:4.1}  ", folded(&now, &tris, &all[e], &rig));
                            for (yaw, pitch) in FROM {
                                line += &format!(" {:3.0}%", 100.0 * white_from(&now, &tris, &o.ball, rig.span, yaw, pitch) / whites.max(1e-9));
                            }
                        }
                    }
                    println!("{line}");
                }
                for (r, to) in [(0u32, 0u32), (1, 1)] {
                    let part = image::imageops::crop_imm(&sheet, 0, r * PIC, PIC, PIC).to_image();
                    image::imageops::overlay(&mut overview, &part, (to * PIC) as i64, (at as u32 * PIC) as i64);
                }
                sheet.save(out.join(format!("{h}.png"))).unwrap();
            }
            overview.save(out.join("all.png")).unwrap();
        }
        Some("corner") => {
            // the closed outer corner up close, from the temple's side, from three quarters and from below, with the lining (rings 0
            // to 2) in red and the lower lid's skin in blue: `corner <out.png> <head> <eye>`
            let h = &args[2];
            let e: usize = args[3].parse().unwrap();
            let all = Rings::both();
            let tris: Vec<[u32; 3]> = kit.triangles().chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
            let raw: Vec<P3> = kit.build(h).chunks_exact(3).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
            let open = our_eyes_of(&kit, &raw, &raw, &kotor.frame);
            let o = &open[e];
            let pts: Vec<P3> = raw.iter().map(|&q| o.frame.to(kotor.frame.local(q))).collect();
            let pts = head_eyes::lid_close::hooded(&Rings::both()[e], &pts, o.radii);
            let r = &all[e];
            let rig = rig(r, &|i| pts[i], o.radii);
            let lining: std::collections::HashSet<u32> = r.at[..MARGIN].iter().flatten().flatten().map(|&i| i as u32).collect();
            let lower: std::collections::HashSet<u32> =
                (0..r.upper.len()).filter(|&s| !r.upper[s]).flat_map(|s| r.at[MARGIN..].iter().map(move |k| &k[s])).flatten().map(|&i| i as u32).collect();
            let colour = |t: &[u32; 3]| if t.iter().all(|i| lining.contains(i)) { [220.0, 70.0, 60.0] } else if t.iter().all(|i| lower.contains(i)) { [120.0, 150.0, 210.0] } else { SKIN };
            let corner = pts[r.at[MARGIN][head_eyes::lid_close::upper_edge(r, &|i| pts[i]).last().copied().unwrap()][0]];
            let mut sheet = image::RgbImage::new(PIC * 4, PIC * 2);
            for (row, deg) in [0.0, CLIP_TURN_DEG].iter().enumerate() {
                let now = turned(&pts, &rig, *deg);
                for (c, (yaw, pitch)) in [(0.0, 0.0), (80.0, 0.0), (45.0, -20.0), (20.0, -50.0)].into_iter().enumerate() {
                    let cam = Camera { yaw, pitch, centre: [corner[0] - 3.0, corner[1] - 1.5, corner[2]], half: 6.0, near: 200.0 };
                    image::imageops::overlay(&mut sheet, &painted(&now, &pts, &tris, &o.ball, cam, PIC, &colour), (c as u32 * PIC) as i64, (row as u32 * PIC) as i64);
                }
            }
            sheet.save(&args[1]).unwrap();
            println!("front {:.2} hinge {:?}", rig.front, rig.hinge);
        }
        Some("sliver") => {
            // the closed lid's line seen from the front, and its teeth: `sliver <head> ...|all`, with `OUT=<dir>` a picture per eye
            let out = std::env::var("OUT").ok().map(PathBuf::from);
            let names = &args[1..];
            let heads: Vec<String> = if names.first().map(String::as_str) == Some("all") { kotor.heads() } else { names.to_vec() };
            let all = Rings::both();
            let tris: Vec<[u32; 3]> = kit.triangles().chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
            let (mut eyes, mut faulty) = (0, 0);
            println!("head and eye: the deepest tooth and notch of the closed lid's line (mm), where they are across the eye (mm from the outer corner), and the white left (mm2)");
            for h in &heads {
                let Ok(built) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| kit.build(h))) else { continue };
                let raw: Vec<P3> = built.chunks_exact(3).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
                let open = our_eyes_of(&kit, &raw, &raw, &kotor.frame);
                for e in 0..2 {
                    let o = &open[e];
                    let pts: Vec<P3> = raw.iter().map(|&q| o.frame.to(kotor.frame.local(q))).collect();
                    let pts = head_eyes::lid_close::hooded(&all[e], &pts, o.radii);
                    let rig = rig(&all[e], &|i| pts[i], o.radii);
                    let now = turned(&pts, &rig, CLIP_TURN_DEG);
                    let line = closed_line(&now, &tris, &o.ball, &rig);
                    let s = teeth(&line, rig.span);
                    eyes += 1;
                    let bad = s.tooth > TOOTH || s.notch > TOOTH;
                    faulty += usize::from(bad);
                    println!(
                        "{h:16} {e}  tooth {:4.2} at {:4.1}  notch {:4.2} at {:4.1}  white {:4.2}{}",
                        s.tooth, rig.span[1] - s.tooth_at, s.notch, rig.span[1] - s.notch_at, s.white, if bad { "  SLIVER" } else { "" }
                    );
                    if let Some(out) = &out {
                        std::fs::create_dir_all(out).unwrap();
                        line_picture(&line, rig.span).save(out.join(format!("{h}_{e}.png"))).unwrap();
                    }
                }
            }
            println!("{faulty} of {eyes} eyes have a sliver (a tooth or notch deeper than {TOOTH} mm)");
        }
        Some("section") => {
            // per upper spoke, closed: x, then each ring's height and depth, and the lower lid's edge there
            let h = &args[1];
            let e: usize = args[2].parse().unwrap();
            let all = Rings::both();
            let raw: Vec<P3> = kit.build(h).chunks_exact(3).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
            let open = our_eyes_of(&kit, &raw, &raw, &kotor.frame);
            let o = &open[e];
            let pts: Vec<P3> = raw.iter().map(|&q| o.frame.to(kotor.frame.local(q))).collect();
            let pts = head_eyes::lid_close::hooded(&Rings::both()[e], &pts, o.radii);
            let r = &all[e];
            let rig = rig(r, &|i| pts[i], o.radii);
            let now = turned(&pts, &rig, CLIP_TURN_DEG);
            let line = head_eyes::lid_close::lower_edge(r, &|i| pts[i]);
            let w: std::collections::HashMap<usize, f64> = rig.weights.iter().copied().collect();
            println!("hinge {:?}  front {:.2}", rig.hinge, rig.front);
            for s in (0..r.upper.len()).filter(|&s| !r.upper[s]) {
                let x = pts[r.at[MARGIN][s][0]][0];
                let rings: Vec<String> = (0..r.at.len().min(9)).map(|k| { let q = pts[r.at[k][s][0]]; format!("{k}:{:5.1} {:5.1} {:5.1}", q[0], q[1], q[2]) }).collect();
                println!("lower x {x:5.1} | {}", rings.join(" | "));
            }
            for s in head_eyes::lid_close::upper_edge(r, &|i| pts[i]) {
                let x = pts[r.at[MARGIN][s][0]][0];
                let low = line.iter().min_by(|a, b| (a[0] - x).abs().total_cmp(&(b[0] - x).abs())).unwrap();
                let rings: Vec<String> = (0..6).map(|k| { let i = r.at[k][s][0]; format!("{}:{:5.1} {:5.1} w{:.2}", k, now[i][1], now[i][2], w.get(&i).copied().unwrap_or(0.0)) }).collect();
                println!("x {x:5.1}  lower {:5.1} {:5.1} | {}", low[1], low[2], rings.join(" | "));
            }
        }
        Some("blink") => {
            let out = PathBuf::from(&args[1]);
            std::fs::create_dir_all(&out).unwrap();
            let all = Rings::both();
            let tris: Vec<[u32; 3]> = kit.triangles().chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
            const TILE: u32 = 320;
            let heads = &args[2..];
            // a blink at KOTOR's speed, then a slow one: how far the bone has turned in each frame, of the clip's 34 degrees
            let ease = |t: f64| t * t * (3.0 - 2.0 * t);
            let mut turns: Vec<f64> = vec![0.0; 8];
            for (close, hold) in [(4, 3), (24, 12)] {
                turns.extend((1..=close).map(|k| ease(f64::from(k) / f64::from(close))));
                turns.extend(std::iter::repeat_n(1.0, hold));
                turns.extend((1..=close).map(|k| ease(1.0 - f64::from(k) / f64::from(close))));
                turns.extend(std::iter::repeat_n(0.0, 10));
            }
            let across = 2u32;
            let down = (heads.len() as u32).div_ceil(across);
            let mut frames: Vec<image::RgbImage> = turns.iter().map(|_| image::RgbImage::new(across * 2 * TILE, down * TILE)).collect();
            for (at, h) in heads.iter().enumerate() {
                let raw: Vec<P3> = kit.build(h).chunks_exact(3).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
                let raw = tidied(&kit, &raw, &kotor.frame);
                let o = &our_eyes_of(&kit, &raw, &raw, &kotor.frame)[0];
                let pts: Vec<P3> = raw.iter().map(|&q| o.frame.to(kotor.frame.local(q))).collect();
            let pts = head_eyes::lid_close::hooded(&Rings::both()[0], &pts, o.radii);
                let rig = rig(&all[0], &|i| pts[i], o.radii);
                for (frame, by) in frames.iter_mut().zip(&turns) {
                    let now = turned(&pts, &rig, by * CLIP_TURN_DEG);
                    for (c, (yaw, pitch)) in [(0.0, 0.0), (35.0, 20.0)].into_iter().enumerate() {
                        let cam = Camera { yaw, pitch, centre: [1.0, -1.0, 10.0], half: 14.0, near: 200.0 };
                        let (x, y) = ((at as u32 % across * 2 + c as u32) * TILE, at as u32 / across * TILE);
                        image::imageops::overlay(frame, &picture(&now, &pts, &tris, &o.ball, cam, TILE), i64::from(x), i64::from(y));
                    }
                }
            }
            for (k, frame) in frames.iter().enumerate() {
                frame.save(out.join(format!("f{k:03}.png"))).unwrap();
            }
        }
        Some("grid") => {
            let all = Rings::both();
            let raw: Vec<P3> = kit.build(&args[1]).chunks_exact(3).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
            let open = our_eyes_of(&kit, &raw, &raw, &kotor.frame);
            for e in 0..2 {
                println!("eye {e}, radii {:.1} {:.1} {:.1}", open[e].radii[0], open[e].radii[1], open[e].radii[2]);
                for s in 0..all[e].upper.len() {
                    let line: Vec<String> = (0..8)
                        .map(|k| {
                            let p = open[e].frame.to(kotor.frame.local(raw[all[e].at[k][s][0]]));
                            format!("{:5.1} {:5.1} {:5.1} ({:4.1})", p[0], p[1], p[2], all[e].down[k][s])
                        })
                        .collect();
                    println!("{} {s:2}  {}", if all[e].upper[s] { "u" } else { "l" }, line.join(" | "));
                }
            }
        }
        Some("moved") => {
            // how far each upper lid's front edge and the skin above it moved from the set viewer 2's page names to `SET`, head frame mm
            let other = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
            let all = Rings::both();
            let heads: Vec<String> = if args[1] == "all" { kotor.heads() } else { args[1..].to_vec() };
            println!("head and eye: the largest move of the upper lid's front edge, then of the skin above it (rings 4 to 7), in mm");
            for h in &heads {
                let (Ok(a), Ok(b)) = (std::panic::catch_unwind(|| other.raw(h)), std::panic::catch_unwind(|| kit.raw(h))) else { continue };
                let at = |raw: &[f64], i: usize| kotor.frame.local([raw[3 * i], raw[3 * i + 1], raw[3 * i + 2]]);
                for e in 0..2 {
                    let most = |rings: std::ops::RangeInclusive<usize>| {
                        let mut m = 0.0f64;
                        for k in rings {
                            for s in (0..all[e].upper.len()).filter(|&s| all[e].upper[s]) {
                                let i = all[e].at[k][s][0];
                                m = m.max(norm(sub(at(&a, i), at(&b, i))));
                            }
                        }
                        m
                    };
                    println!("{h:16} {e}  front edge {:5.2}  above {:5.2}", most(MARGIN..=MARGIN), most(MARGIN + 1..=7));
                }
            }
        }
        Some("cause") => {
            let all = Rings::both();
            let heads: Vec<String> = if args[1] == "all" { kotor.heads() } else { args[1..].to_vec() };
            let mut blame: std::collections::BTreeMap<String, (f64, usize)> = std::collections::BTreeMap::new();
            println!("head and eye, lid: how far the lining sticks out past the edge in all (mm summed over the spokes past {OUT} mm), the worst spoke and by how much, the same on the sex's base with no slider, then the sliders that add most to it (the sum without the slider, minus the sum)");
            for h in &heads {
                let Ok(values) = std::panic::catch_unwind(|| kit.solved(h)) else { continue };
                let start = match kit.values["sex"][h.as_str()].as_str() {
                    Some("m") => &kit.starts[0],
                    _ => &kit.starts[1],
                };
                let pts = |v: &[f64]| -> Vec<P3> { head_readings::viewer2::raw(start, &kit.sliders, v).chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect() };
                let full = pts(&values);
                let open = our_eyes_of(&kit, &full, &full, &kotor.frame);
                for e in 0..2 {
                    let o = &open[e];
                    let to = |raw: &[P3]| -> Vec<P3> { raw.iter().map(|&q| o.frame.to(kotor.frame.local(q))).collect() };
                    // per lid (upper, lower): the sum past OUT, and the worst spoke
                    let measure = |raw: &[P3]| -> [(f64, usize, f64); 2] {
                        let local = to(raw);
                        let outs = head_eyes::border::sticking_out(&all[e], &|i| local[i]);
                        [true, false].map(|upper| {
                            let mut m = (0.0, 0, 0.0);
                            for (s, o) in outs.iter().enumerate().filter(|(s, _)| all[e].upper[*s] == upper) {
                                m.0 += (o.by - OUT).max(0.0);
                                if o.by > m.2 {
                                    (m.1, m.2) = (s, o.by);
                                }
                            }
                            m
                        })
                    };
                    let now = measure(&full);
                    let base = measure(&pts(&vec![0.0; values.len()]));
                    for (lid, name) in ["upper", "lower"].iter().enumerate() {
                        if now[lid].0 <= 0.0 {
                            continue;
                        }
                        let mut by: Vec<(f64, &str)> = (0..values.len())
                            .filter(|&k| values[k] != 0.0)
                            .map(|k| {
                                let mut v = values.clone();
                                v[k] = 0.0;
                                (now[lid].0 - measure(&pts(&v))[lid].0, kit.sliders[k].id.as_str())
                            })
                            .collect();
                        by.sort_by(|a, b| b.0.total_cmp(&a.0));
                        for (d, id) in by.iter().take(3) {
                            let b = blame.entry(format!("{name} {id}")).or_insert((0.0, 0));
                            b.0 += d.max(0.0);
                            b.1 += 1;
                        }
                        let top: Vec<String> = by.iter().take(5).map(|(d, id)| format!("{id} {d:+.2}")).collect();
                        println!("{h:16} {e} {name}  out {:5.2}  spoke {:2} by {:4.2}  base {:4.2}  {}", now[lid].0, now[lid].1, now[lid].2, base[lid].0, top.join(", "));
                    }
                }
            }
            let mut blame: Vec<_> = blame.into_iter().collect();
            blame.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
            println!("sliders among the three that add most, over every head: the sum they add (mm), and on how many eyes");
            for (id, (d, n)) in blame.iter().take(15) {
                println!("  {id:50} {d:6.2} {n:3}");
            }
        }
        _ => panic!("usage: r151_lid_close rig <out dir> <head> ...|all, blink <out dir> <head> ..., or grid <head>"),
    }
}
