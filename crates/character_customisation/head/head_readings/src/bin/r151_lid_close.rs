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
//! - `r151_lid_close grid <head>`: each spoke's first eight rings in the eye's frame, with MakeHuman's closing travel there.

#[path = "lids_common/mod.rs"]
mod common;

use common::*;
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

/// The rings of skin round one eye (`lids/mh_lid_rings.json`, written by `likeness-fit/mh_lid_rings.py`). Ring 0 is the edge of the
/// opening on the eyeball, ring `MARGIN` the front edge of the lids. The spokes run round the opening, the upper lid's from the inner
/// corner to the outer one and then the lower lid's back.
struct Rings {
    upper: Vec<bool>,
    /// Per ring, per spoke, the vertex there as its copies in the head's vertices.
    at: Vec<Vec<Vec<usize>>>,
    /// Per ring, per spoke, how far MakeHuman's closing shape moves the vertex down, in mm on MakeHuman's own head.
    down: Vec<Vec<f64>>,
}

const MARGIN: usize = 3;

fn rings() -> [Rings; 2] {
    let all: serde_json::Value = serde_json::from_slice(&std::fs::read(data_dir().join("lids/mh_lid_rings.json")).expect("lids/mh_lid_rings.json")).unwrap();
    ["L", "R"].map(|side| {
        let eye = &all[side];
        Rings {
            upper: eye["lid"].as_array().unwrap().iter().map(|l| l == "upper").collect(),
            at: eye["rings"].as_array().unwrap().iter().map(|ring| ring.as_array().unwrap().iter().map(|v| v.as_array().unwrap().iter().map(|i| i.as_u64().unwrap() as usize).collect()).collect()).collect(),
            down: eye["travel_mm"].as_array().unwrap().iter().map(|ring| ring.as_array().unwrap().iter().map(|t| -t[1].as_f64().unwrap()).collect()).collect(),
        }
    })
}

/// How far below the lower lid's edge the upper lid's edge ends, in mm, where the opening is at least twice as tall.
const OVERLAP: f64 = 0.5;
/// How far behind the lower lid's edge the closed upper edge should end, in mm: the upper lid tucks in behind the lower one.
const TUCK: f64 = 0.5;
/// How far below the lower lid's edge the upper edge ends where it ends in front of it, in mm.
const FLUSH: f64 = 0.15;
/// How much further down the upper edge travels per mm that it ends behind the lower edge.
const DEEPER: f64 = 0.6;
/// How far from a corner, in mm, the upper edge ends as far past the lower edge as in the middle of the eye.
const EASE: f64 = 3.0;
/// The furthest in front of the lower edge that an upper edge's end still steers the hinge, in mm.
const FAR: f64 = 1.5;
/// Where the hinge may lie from the eyeball's centre, in mm: its height and its depth.
const HINGE_UP: [f64; 2] = [-12.0, 3.0];
const HINGE_DEEP: [f64; 2] = [-25.0, -3.0];
/// How far in front of the eyeball the lid's skin stays, in mm.
const CLEAR: f64 = 0.3;
/// The largest weight a vertex may carry on the lid bone.
const MOST: f64 = 0.92;

/// What closes one eye's upper lid in kjk: the lid bone's hinge and each skin vertex's weight on that bone.
struct Rig {
    /// The hinge's height and depth from the eyeball's centre, in mm.
    hinge: [f64; 2],
    /// Each moved vertex of the head and its weight.
    weights: Vec<(usize, f64)>,
    /// How far behind the lower lid's edge the closed upper edge ends at most, and how far in front of it at most, in mm.
    behind: f64,
    front: f64,
    most: f64,
    /// How deep the lid's skin sinks into the eyeball, half closed and closed: the sum over its vertices, in mm.
    sunk: f64,
    /// Where the inner and the outer corner lie across the face, in mm.
    span: [f64; 2],
}

/// The point of the line `line` (sorted by x) at `x`, held past its ends.
fn on_line(line: &[P3], x: f64) -> P3 {
    let i = line.partition_point(|q| q[0] < x);
    if i == 0 {
        return line[0];
    }
    if i == line.len() {
        return line[i - 1];
    }
    let (a, b) = (line[i - 1], line[i]);
    add(a, scale(sub(b, a), (x - a[0]) / (b[0] - a[0]).max(1e-9)))
}

/// The rig of one eye. `at` gives a head vertex's place in the eye's frame (mm), and `radii` are the eyeball's.
///
/// Each spoke of the upper lid has a foot, the front of the lid's edge there. The foot travels down to the lower lid's edge and
/// `OVERLAP` past it, and so do the back of the edge and the lining behind it, which close the gap under a lid that ends in front
/// of the lower one. The vertices further up the lid travel the share of the foot's distance that MakeHuman's closing shape gives
/// them. The hinge is the one for which the feet end `TUCK` behind the lower lid's edge, as nearly as one hinge allows.
fn rig(r: &Rings, at: &dyn Fn(usize) -> P3, radii: P3) -> Rig {
    let n = r.upper.len();
    let p = |k: usize, s: usize| at(r.at[k][s][0]);
    // the corners are the ends of the lids' edge across the face; the upper lid is the higher of the two runs between them
    let by_x = |a: &usize, b: &usize| p(MARGIN, *a)[0].total_cmp(&p(MARGIN, *b)[0]);
    let (inner, outer) = ((0..n).min_by(by_x).unwrap(), (0..n).max_by(by_x).unwrap());
    let run = |from: usize, to: usize| -> Vec<usize> { (0..n).map(|k| (from + k) % n).take_while(|&s| s != to).skip(1).collect() };
    let height = |run: &[usize]| run.iter().map(|&s| p(MARGIN, s)[1]).sum::<f64>() / run.len().max(1) as f64;
    let (up, low) = match (run(inner, outer), run(outer, inner)) {
        (a, b) if height(&a) > height(&b) => (a, b),
        (a, b) => (b, a),
    };
    // the lower lid's edge seen from the front, from corner to corner
    let top = |s: usize| if r.upper[s] { p(MARGIN, s) } else { (2..=4).map(|k| p(k, s)).fold([0.0, f64::MIN, 0.0], |a, b| if b[1] > a[1] { b } else { a }) };
    let mut line: Vec<P3> = low.iter().map(|&s| top(s)).collect();
    line.push(p(MARGIN, inner));
    line.push(p(MARGIN, outer));
    line.sort_by(|a, b| a[0].total_cmp(&b[0]));
    struct Spoke {
        s: usize,
        /// The front of the lid's edge and how far down it must travel.
        foot: P3,
        need: f64,
        /// How far down the lining behind the edge (ring 1) and the back of the edge (ring 2) must travel.
        back: [f64; 2],
    }
    // at a corner the upper edge ends level with the lower edge, not past it
    let span = [p(MARGIN, inner)[0], p(MARGIN, outer)[0]];
    let near = |x: f64| (x - span[0]).min(span[1] - x).max(0.0);
    let ease = |x: f64| {
        let t = (near(x) / EASE).min(1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let over = |height: f64, x: f64| height.max(0.0) + ease(x) * OVERLAP.min(0.5 * height.max(0.0));
    let mut spokes: Vec<Spoke> = up
        .iter()
        .filter(|&&s| r.down[MARGIN][s] > 0.05)
        .map(|&s| {
            let foot = p(MARGIN, s);
            let land = |q: P3| over(q[1] - on_line(&line, q[0])[1], foot[0]);
            Spoke { s, foot, need: land(foot), back: [land(p(1, s)), land(p(2, s))] }
        })
        .collect();
    // between two spokes the upper edge is straight and the lower edge is not: travel further where the lower edge dips under it
    let mut more = vec![0.0f64; spokes.len()];
    for i in 0..spokes.len().saturating_sub(1) {
        let (a, b) = (&spokes[i], &spokes[i + 1]);
        if (b.foot[0] - a.foot[0]).abs() < 0.05 {
            continue;
        }
        for q in &line {
            let t = (q[0] - a.foot[0]) / (b.foot[0] - a.foot[0]);
            if t <= 0.0 || t >= 1.0 {
                continue;
            }
            let open = a.foot[1] + t * (b.foot[1] - a.foot[1]);
            let short = over(open - q[1], q[0]) - (a.need + t * (b.need - a.need));
            more[i] = more[i].max(short);
            more[i + 1] = more[i + 1].max(short);
        }
    }
    for (sp, m) in spokes.iter_mut().zip(&more) {
        sp.need += m;
    }
    let turn_of = |pivot: P3, q: P3| sub(head_eyes::lid::turn(q, pivot, CLIP_TURN_DEG), q);
    // per spoke for a hinge: how far down the foot travels, and how far in front of the lower lid's edge it ends. A foot that ends
    // away from the lower edge in depth travels further down, so that no white shows between the two from above or from below.
    let feet = |h: [f64; 2]| -> Option<Vec<(f64, f64)>> {
        let pivot = [0.0, h[0], h[1]];
        spokes
            .iter()
            .map(|sp| {
                let a = turn_of(pivot, sp.foot);
                if a[1] > -1e-6 {
                    return None;
                }
                let edge = on_line(&line, sp.foot[0])[2];
                let (mut need, mut miss) = (sp.need, 0.0);
                for _ in 0..4 {
                    miss = sp.foot[2] + need / -a[1] * a[2] - edge;
                    // behind the lower edge the foot sinks out of sight; in front of it, it would hang over the lower lid
                    let past = if miss < 0.0 { DEEPER * -miss } else { -(OVERLAP - FLUSH) * (miss / 0.3).min(1.0) };
                    need = (sp.need + past * ease(sp.foot[0])).max(0.0);
                }
                Some((need, miss))
            })
            .collect()
    };
    // every moved vertex and its weight
    let weights = |h: [f64; 2]| -> Option<Vec<(usize, f64, usize)>> {
        let pivot = [0.0, h[0], h[1]];
        let feet = feet(h)?;
        let mut out = Vec::new();
        for (sp, (need, _)) in spokes.iter().zip(&feet) {
            for k in (1..r.at.len()).filter(|&k| k < MARGIN || r.down[k][sp.s] > 0.0) {
                let down = match k {
                    MARGIN => *need,
                    k if k > MARGIN => (r.down[k][sp.s] / r.down[MARGIN][sp.s]).min(1.0) * need,
                    k => sp.back[k - 1],
                };
                for &i in &r.at[k][sp.s] {
                    let a = turn_of(pivot, at(i));
                    if a[1] > -1e-6 {
                        return None;
                    }
                    out.push((i, down / -a[1], k));
                }
            }
        }
        Some(out)
    };
    let landing = |h: [f64; 2]| -> (f64, f64) {
        let (Some(feet), Some(weights)) = (feet(h), weights(h)) else { return (f64::MAX, f64::MAX) };
        let (mut sum, mut total) = (0.0, 0.0);
        for (sp, (_, miss)) in spokes.iter().zip(&feet) {
            // an edge that ends in front of the lower lid hangs over it: that counts three times as far. Past `FAR` a miss counts no
            // more: no hinge brings a hooded corner back onto the lower lid, and it must not pull the hinge away from the rest
            let miss = (miss + TUCK).min(FAR);
            let miss = if miss > 0.0 { 3.0 * miss } else { miss };
            sum += sp.need * sp.need * miss * miss;
            total += sp.need * sp.need;
        }
        ((sum / f64::max(total, 1e-9)).sqrt(), weights.iter().map(|w| w.1).fold(0.0, f64::max))
    };
    // how deep the lid's skin from its edge up sinks into the eyeball, half closed and closed: the sum over its vertices, in mm
    let sunk = |h: [f64; 2]| -> f64 {
        let pivot = [0.0, h[0], h[1]];
        let Some(weights) = weights(h) else { return f64::MAX };
        let mean = (radii[0] + radii[1] + radii[2]) / 3.0;
        weights
            .iter()
            .filter(|w| w.2 >= MARGIN)
            .flat_map(|&(i, w, _)| [0.5, 1.0].map(|by| add(at(i), scale(sub(head_eyes::lid::turn(at(i), pivot, by * CLIP_TURN_DEG), at(i)), w))))
            .map(|q| (CLEAR / mean + 1.0 - ((q[0] / radii[0]).powi(2) + (q[1] / radii[1]).powi(2) + (q[2] / radii[2]).powi(2)).sqrt()).max(0.0) * mean)
            .sum()
    };
    let cost = |h: [f64; 2]| {
        let (miss, most) = landing(h);
        if most > MOST { f64::MAX } else { miss + 3.0 * sunk(h) + 0.01 * h[0].hypot(h[1]) }
    };
    let mut best = ([0.0, -10.0], f64::MAX);
    for (step, reach) in [(1.0, 30), (0.25, 4), (0.0625, 4)] {
        let centre = best.0;
        for i in -reach..=reach {
            for j in -reach..=reach {
                let h = [centre[0] + f64::from(i) * step, centre[1] + f64::from(j) * step];
                if h[0] < HINGE_UP[0] || h[0] > HINGE_UP[1] || h[1] < HINGE_DEEP[0] || h[1] > HINGE_DEEP[1] {
                    continue;
                }
                let c = cost(h);
                if c < best.1 {
                    best = (h, c);
                }
            }
        }
    }
    let feet = feet(best.0).expect("no hinge closes the lid");
    if std::env::var("SPOKES_OUT").is_ok() {
        for (sp, (need, miss)) in spokes.iter().zip(&feet) {
            eprintln!("  spoke {:2}  foot {:5.1} {:5.1} {:5.1}  travels {need:4.1} mm down  ends {miss:5.2} mm in front of the lower edge", sp.s, sp.foot[0], sp.foot[1], sp.foot[2]);
        }
    }
    let weights = weights(best.0).unwrap();
    let most = weights.iter().map(|w| w.1).fold(0.0, f64::max);
    let sunk = sunk(best.0);
    let reach = feet.iter().map(|f| f.1).fold((f64::MAX, f64::MIN), |a, m| (a.0.min(m), a.1.max(m)));
    Rig { hinge: best.0, weights: weights.into_iter().map(|(i, w, _)| (i, w.clamp(0.0, 1.0))).collect(), behind: -reach.0, front: reach.1, most, sunk, span }
}

/// The head's skin in the eye's frame with the rig's bone turned by `deg` degrees.
fn turned(pts: &[P3], rig: &Rig, deg: f64) -> Vec<P3> {
    let mut out = pts.to_vec();
    let pivot = [0.0, rig.hinge[0], rig.hinge[1]];
    for &(i, w) in &rig.weights {
        out[i] = add(pts[i], scale(sub(head_eyes::lid::turn(pts[i], pivot, deg), pts[i]), w));
    }
    out
}

fn key(p: P3) -> [i64; 3] {
    p.map(|v| (v * 1000.0).round() as i64)
}

/// The skin round the eye, smooth shaded as kjk shades it, with the eyeball, seen by `cam`. `rest` are the vertices' places with the
/// eye open: vertices that share a place there share a normal.
fn picture(pts: &[P3], rest: &[P3], tris: &[[u32; 3]], ball: &[Tri], cam: Camera, px: u32) -> image::RgbImage {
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
        draw(t.map(|i| cam.view(pts[i as usize])), t.map(|i| turn(normals[&key(rest[i as usize])])), SKIN);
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let kotor = Kotor::load();
    let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), None);
    match args.first().map(String::as_str) {
        Some("rig") => {
            let out = PathBuf::from(&args[1]);
            std::fs::create_dir_all(&out).unwrap();
            let all = rings();
            let tris: Vec<[u32; 3]> = kit.triangles().chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
            const LOOKS: [(f64, f64); 4] = [(0.0, 0.0), (35.0, 20.0), (-35.0, 0.0), (0.0, -25.0)];
            const FROM: [(f64, f64); 5] = [(0.0, 0.0), (35.0, 0.0), (-35.0, 0.0), (0.0, 25.0), (0.0, -25.0)];
            let heads: Vec<String> = if args[2] == "all" { kotor.heads() } else { args[2..].to_vec() };
            let heads: Vec<String> = heads.into_iter().filter(|h| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| kit.build(h))).is_ok()).collect();
            let mut overview = image::RgbImage::new(PIC * 8, PIC * heads.len() as u32);
            println!("head and eye: the hinge above and in front of the eyeball's centre (mm), the largest weight, how far behind and in front of the lower edge the upper edge ends at most (mm), how deep the lid sinks into the eyeball (mm, summed), the white left at 17 degrees from the front, the closed lid's folded area (mm2), then the white left at 34 degrees from the front, from 35 degrees to the temple's side, to the nose's side, from 25 degrees above and below");
            for (at, h) in heads.iter().enumerate() {
                let raw: Vec<P3> = kit.build(h).chunks_exact(3).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
                let open = our_eyes_of(&kit, &raw, &raw, &kotor.frame);
                let mut sheet = image::RgbImage::new(PIC * LOOKS.len() as u32, PIC * 8);
                let k = &kotor.eyes(h)[0];
                image::imageops::overlay(&mut sheet, &row(&k.skin_wide, &k.ball, &k.lid), 0, 0);
                image::imageops::overlay(&mut sheet, &row(&k.skin_wide, &k.ball, &k.lid_closed), 0, PIC as i64);
                for e in 0..2 {
                    let o = &open[e];
                    let pts: Vec<P3> = raw.iter().map(|&q| o.frame.to(kotor.frame.local(q))).collect();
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
        Some("grid") => {
            let all = rings();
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
        _ => panic!("usage: r151_lid_close rig <out dir> <head> ...|all, or grid <head>"),
    }
}
