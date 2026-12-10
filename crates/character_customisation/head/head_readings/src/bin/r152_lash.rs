//! Reading 152, the stylized lash band (`head_eyes::lash`) on our head's own upper lid (`head_eyes::lid_close`): its pictures, and the
//! check that no slider setting breaks it.
//!
//! Usage:
//! - `r152_lash at <out.png> <head> <value> ...`: one row of pictures of the band with the given slider values (the values of a new
//!   head where none is given), and its check on both eyes. Across the row: the band alone from above, from the front, from the
//!   temple's side and from three quarters, then on the face with the eye open from the front, from three quarters and from 50
//!   degrees above, then closed from the front and from three quarters.
//! - `r152_lash ends <out dir> <head>`: `<n>_<slider>.png`, one sheet per slider with rows at its lowest value, its value on a new
//!   head and its highest value, the other sliders as on a new head. `new.png` is the band of a new head.
//! - `r152_lash fit <out values.json> <head> ...|all`: each head's slider values, one set for both eyes, that bring our upper lid with
//!   the band nearest KOTOR's upper lid with its piece: the lid's line from the front, its front edge from above and its profile
//!   from the side (`Outline`). A head whose KOTOR piece shows less than `NO_LASH` mm² in front of its skin from above gets no band.
//!   Env `ROUNDS` (150).
//! - `r152_lash show <out dir> <values.json or -> <head> ...`: `<head>.png`, KOTOR's eye above ours: from the front open and closed,
//!   from three quarters, and from above open and closed with the lid alone.
//! - `r152_lash stress <head> ...|all`: on each eye, every combination of the sliders at their lowest and highest values, and env
//!   `SETTINGS` (500) random settings, each checked.
//!
//! The check of one band counts four faults. A crossing is a pair of its triangles that cut through each other, open or closed. A fold
//! is a place where the band runs back on itself: a point of a section that lies behind the same point of the section before it,
//! along the guide seen from the front, the way the sections stand square to. A point in the eyeball is a point of the band between the eye's corners inside the eyeball, at rest or at any of 12
//! steps of the closing turn: past the corners the eyeball lies under the skin, and so does the wing.
//! A point through the skin is a point of the band more than `THROUGH` mm behind a second layer of skin seen from the front, open or
//! closed: the band's root lies inside the lid, under its front, and a point behind the lid's back has gone through it.
//!
//! Our head is built from `SET` (default x9x), the set whose eye opening sliders keep the upper lid's margin whole.

#[path = "lids_common/mod.rs"]
mod common;

use common::*;
use head_eyes::lash::{COUNT, Edge, Lash, SLIDERS, Sliders, build};
use head_eyes::lid_close::{Rig, Rings, rig, turned};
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

/// How far behind the second layer of skin a point of the band may lie, in mm.
const THROUGH: f64 = 0.2;

/// One of our eyes, ready for the band: the skin and the eyeball in the eye's frame, open and closed, the rig and the edge.
struct Eye {
    o: OurEye,
    rig: Rig,
    edge: Edge,
    /// The skin near the eye, open and closed, and the upper lid's own skin open and closed (the triangles of its rings).
    skin: [Vec<Tri>; 2],
    lid: [Vec<Tri>; 2],
}

fn eyes(kit: &head_readings::viewer2::Kit, fr: &Frame, h: &str) -> [Eye; 2] {
    let raw: Vec<P3> = kit.build(h).chunks_exact(3).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
    let open = our_eyes_of(kit, &raw, &raw, fr);
    let tris: Vec<[u32; 3]> = kit.triangles().chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    let all = Rings::both();
    let mut out = open.map(|o| {
        let pts: Vec<P3> = raw.iter().map(|&q| o.frame.to(fr.local(q))).collect();
        (o, pts)
    });
    let made: Vec<Eye> = out
        .iter_mut()
        .enumerate()
        .map(|(e, (o, pts))| {
            let r = &all[e];
            *pts = head_eyes::lid_close::hooded(r, pts, o.radii);
            let rig = rig(r, &|i| pts[i], o.radii);
            let near: Vec<[u32; 3]> = tris.iter().copied().filter(|t| t.iter().all(|&i| norm(pts[i as usize]) < WIDE)).collect();
            let shut = turned(pts, &rig, CLIP_TURN_DEG);
            let on = |ps: &[P3], ts: &[[u32; 3]]| -> Vec<Tri> { ts.iter().map(|t| t.map(|i| ps[i as usize])).collect() };
            let skin_open = on(pts, &near);
            let skin_shut = on(&shut, &near);
            let edge = Edge::read(r, &|i| pts[i], &rig, &skin_open, &skin_shut, o.radii);
            let rings: std::collections::HashSet<u32> =
                (0..r.upper.len()).filter(|&s| r.upper[s]).flat_map(|s| r.at.iter().flat_map(move |k| k[s].iter().map(|&i| i as u32))).collect();
            let lid_tris: Vec<[u32; 3]> = near.iter().copied().filter(|t| t.iter().all(|i| rings.contains(i))).collect();
            Eye {
                o: OurEye { frame: o.frame, skin: o.skin.clone(), skin_wide: o.skin_wide.clone(), ball: o.ball.clone(), ball_points: o.ball_points.clone(), radii: o.radii, opening: None },
                skin: [skin_open, skin_shut],
                lid: [on(pts, &lid_tris), on(&shut, &lid_tris)],
                rig,
                edge,
            }
        })
        .collect();
    let mut made = made.into_iter();
    [made.next().unwrap(), made.next().unwrap()]
}

fn lash_tris(l: &Lash, ps: &[P3]) -> Vec<Tri> {
    l.triangles.iter().map(|t| t.map(|i| ps[i as usize])).collect()
}

fn flat(tris: &[Tri], colour: [f64; 3]) -> Vec<Paint> {
    tris.iter().map(|t| Paint { t: *t, uv: [[0.0; 2]; 3], tex: None, colour }).collect()
}

const PIC: u32 = 300;
const SKIN: [f64; 3] = [205.0, 170.0, 150.0];
const WHITE: [f64; 3] = [235.0, 235.0, 235.0];
const BAND: [f64; 3] = [60.0, 40.0, 50.0];
/// Each column of a row: the camera's turn toward the temple and its look down, in degrees, and what is drawn (0 the band alone, 1
/// on the face with the eye open, 2 on the face closed).
const VIEWS: [(f64, f64, u8); 9] = [(0.0, 90.0, 0), (0.0, 0.0, 0), (90.0, 0.0, 0), (35.0, 20.0, 0), (0.0, 0.0, 1), (35.0, 20.0, 1), (0.0, 50.0, 1), (0.0, 0.0, 2), (35.0, 20.0, 2)];

fn row(eye: &Eye, l: &Lash) -> image::RgbImage {
    let mut img = image::RgbImage::new(PIC * VIEWS.len() as u32, PIC);
    let closed = l.turned(eye.rig.hinge, CLIP_TURN_DEG);
    for (c, &(yaw, pitch, kind)) in VIEWS.iter().enumerate() {
        let mut all = flat(&lash_tris(l, if kind == 2 { &closed } else { &l.positions }), BAND);
        if kind > 0 {
            all.extend(flat(&eye.skin[usize::from(kind == 2)], SKIN));
            all.extend(flat(&eye.o.ball, WHITE));
        }
        let cam = Camera { yaw, pitch, centre: [2.0, 2.0, 8.0], half: if kind == 0 { 20.0 } else { 16.0 }, near: 200.0 };
        image::imageops::overlay(&mut img, &render(&all, &[], cam, PIC), (c as u32 * PIC) as i64, 0);
    }
    img
}

type Key = [i64; 3];
fn key(p: P3) -> Key {
    p.map(|x| (x * 1e4).round() as i64)
}

/// Whether the segment from `a` to `b` passes through the inside of triangle `t`.
fn pierces(a: P3, b: P3, t: &Tri) -> bool {
    const EPS: f64 = 1e-6;
    let (e1, e2, d) = (sub(t[1], t[0]), sub(t[2], t[0]), sub(b, a));
    let h = cross(d, e2);
    let det = dot(e1, h);
    if det.abs() < 1e-12 {
        return false;
    }
    let s = sub(a, t[0]);
    let u = dot(s, h) / det;
    let q = cross(s, e1);
    let v = dot(d, q) / det;
    let w = dot(e2, q) / det;
    u > EPS && v > EPS && u + v < 1.0 - EPS && w > EPS && w < 1.0 - EPS
}

/// The pairs of triangles that cut through each other.
fn crossings(tris: &[Tri]) -> Vec<(usize, usize)> {
    const CELL: f64 = 1.0;
    let mut cells: std::collections::HashMap<Key, Vec<u32>> = std::collections::HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        let lo = [0, 1, 2].map(|k| (t.iter().map(|p| p[k]).fold(f64::MAX, f64::min) / CELL).floor() as i64);
        let hi = [0, 1, 2].map(|k| (t.iter().map(|p| p[k]).fold(f64::MIN, f64::max) / CELL).floor() as i64);
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    cells.entry([x, y, z]).or_default().push(i as u32);
                }
            }
        }
    }
    let keys: Vec<[Key; 3]> = tris.iter().map(|t| t.map(key)).collect();
    let mut seen = std::collections::HashSet::new();
    let mut found = Vec::new();
    for list in cells.values() {
        for (n, &i) in list.iter().enumerate() {
            for &j in &list[n + 1..] {
                let (i, j) = (i.min(j) as usize, i.max(j) as usize);
                if keys[i].iter().any(|k| keys[j].contains(k)) || !seen.insert((i, j)) {
                    continue;
                }
                let (a, c) = (&tris[i], &tris[j]);
                if (0..3).any(|e| pierces(a[e], a[(e + 1) % 3], c) || pierces(c[e], c[(e + 1) % 3], a)) {
                    found.push((i, j));
                }
            }
        }
    }
    found
}

#[derive(Clone, Copy, Debug, Default)]
struct Check {
    crossings: usize,
    folds: usize,
    /// How far the worst folded point lies behind the section before it, in mm.
    fold_mm: f64,
    in_ball: usize,
    in_ball_mm: f64,
    through: usize,
    through_mm: f64,
    /// Of `crossings`, those in the band while it closes or closed, at a third, two thirds and the whole of the closing turn.
    closing_crossings: usize,
    /// The share of the eye opening's area, seen from the front, that the open band hides.
    cover: f64,
}

impl Check {
    fn clean(&self) -> bool {
        self.crossings == 0 && self.folds == 0 && self.in_ball == 0 && self.through == 0
    }
}

/// The depths of the two front-most layers of `tris` at each 0.25 mm cell round the eye, to find what lies behind the skin.
struct Front {
    z: Vec<[f64; 2]>,
}

const FRONT_CELL: f64 = 0.25;
const FRONT_HALF: f64 = 30.0;
/// How far behind the front-most skin another surface must lie to count as a second layer, in mm.
const LAYER: f64 = 0.5;

impl Front {
    fn new(tris: &[Tri]) -> Front {
        let n = (2.0 * FRONT_HALF / FRONT_CELL) as usize;
        let mut z = vec![[f64::NEG_INFINITY; 2]; n * n];
        for t in tris {
            let sc = t.map(|q| [(q[0] + FRONT_HALF) / FRONT_CELL, (q[1] + FRONT_HALF) / FRONT_CELL, q[2]]);
            let [a, b, c] = sc;
            let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
            if den.abs() < 1e-12 {
                continue;
            }
            let x0 = sc.iter().map(|q| q[0]).fold(f64::MAX, f64::min).ceil().max(0.0) as usize;
            let x1 = sc.iter().map(|q| q[0]).fold(f64::MIN, f64::max).floor().min(n as f64 - 1.0);
            let y0 = sc.iter().map(|q| q[1]).fold(f64::MAX, f64::min).ceil().max(0.0) as usize;
            let y1 = sc.iter().map(|q| q[1]).fold(f64::MIN, f64::max).floor().min(n as f64 - 1.0);
            if x1 < 0.0 || y1 < 0.0 {
                continue;
            }
            for j in y0..=y1 as usize {
                for i in x0..=x1 as usize {
                    let (x, y) = (i as f64, j as f64);
                    let w0 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
                    let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
                    let w2 = 1.0 - w0 - w1;
                    if w0 < -1e-9 || w1 < -1e-9 || w2 < -1e-9 {
                        continue;
                    }
                    let d = w0 * a[2] + w1 * b[2] + w2 * c[2];
                    let k = j * n + i;
                    // a second layer lies at least LAYER behind the first: the skin's own neighbouring triangles do not count
                    let [a, b] = z[k];
                    z[k] = if d > a + LAYER { [d, if a > d - LAYER { b } else { a }] } else if d > a { [d, b] } else if d < a - LAYER && d > b { [a, d] } else { [a, b] };
                }
            }
        }
        Front { z }
    }

    /// Both layers' depths at `p`'s place seen from the front.
    fn both(&self, p: P3) -> Option<[f64; 2]> {
        let n = (2.0 * FRONT_HALF / FRONT_CELL) as usize;
        let (i, j) = (((p[0] + FRONT_HALF) / FRONT_CELL).round(), ((p[1] + FRONT_HALF) / FRONT_CELL).round());
        if i < 0.0 || j < 0.0 || i >= n as f64 || j >= n as f64 {
            return None;
        }
        Some(self.z[j as usize * n + i as usize])
    }

    /// The second layer's depth at `p`'s place seen from the front.
    fn at(&self, p: P3) -> Option<f64> {
        let n = (2.0 * FRONT_HALF / FRONT_CELL) as usize;
        let (i, j) = (((p[0] + FRONT_HALF) / FRONT_CELL).round(), ((p[1] + FRONT_HALF) / FRONT_CELL).round());
        if i < 0.0 || j < 0.0 || i >= n as f64 || j >= n as f64 {
            return None;
        }
        Some(self.z[j as usize * n + i as usize][1]).filter(|z| z.is_finite())
    }
}

fn check(eye: &Eye, fronts: &[Front; 2], l: &Lash) -> Check {
    let mut out = Check::default();
    if l.positions.is_empty() {
        return out;
    }
    if l.positions.iter().flatten().any(|x| !x.is_finite()) {
        out.crossings = usize::MAX;
        return out;
    }
    let closed = l.turned(eye.rig.hinge, CLIP_TURN_DEG);
    let mut lowest: std::collections::HashMap<i64, f64> = std::collections::HashMap::new();
    for p in &l.positions {
        let low = lowest.entry((p[0] / FRONT_CELL).round() as i64).or_insert(f64::MAX);
        *low = low.min(p[1]);
    }
    let (mut hidden, mut whole) = (0.0, 0.0);
    for (&c, &low) in &lowest {
        if let Some((up, down)) = eye.edge.opening(c as f64 * FRONT_CELL)
            && up > down
        {
            hidden += (up - low).clamp(0.0, up - down);
            whole += up - down;
        }
    }
    out.cover = if whole > 0.0 { hidden / whole } else { 0.0 };
    let pairs = [crossings(&lash_tris(l, &l.positions)), crossings(&lash_tris(l, &closed))];
    let closing: usize = [1.0, 2.0].iter().map(|k| crossings(&lash_tris(l, &l.turned(eye.rig.hinge, CLIP_TURN_DEG * k / 3.0))).len()).sum();
    out.closing_crossings = pairs[1].len() + closing;
    out.crossings = pairs[0].len() + out.closing_crossings;
    if std::env::var("WHERE").is_ok() {
        let along = |t: usize| {
            let v = l.triangles[t][0] as usize;
            l.along[l.rings.iter().position(|r| r.contains(&v)).unwrap()]
        };
        for (k, ps) in pairs.iter().enumerate() {
            for &(i, j) in ps.iter().take(6) {
                let rj = |t: usize| l.triangles[t].map(|v| { let v = v as usize; let r = l.rings.iter().position(|r| r.contains(&v)).unwrap(); (r, v - l.rings[r].start) });
                eprintln!("cross {} at {:.1} and {:.1} mm along {:?} {:?}", if k == 0 { "open" } else { "closed" }, along(i), along(j), rj(i), rj(j));
            }
        }
    }
    // a fold: a section's point behind the same point of the section before it, along the guide seen from the front
    let centre = |r: &std::ops::Range<usize>| scale(l.positions[r.clone()].iter().fold([0.0; 3], |acc, q| add(acc, *q)), 1.0 / r.len() as f64);
    for w in l.rings.windows(3) {
        let [a, b, c] = [&w[0], &w[1], &w[2]];
        if a.len() != b.len() || b.len() != c.len() {
            continue;
        }
        // the sections stand square to the guide seen from the front, so the way along it is read from the front
        let ahead = sub(centre(c), centre(a));
        let ahead = [ahead[0], ahead[1], 0.0];
        let ahead = scale(ahead, 1.0 / dot(ahead, ahead).sqrt().max(1e-12));
        let back = (0..b.len())
            .map(|j| dot(sub(l.positions[b.start + j], l.positions[a.start + j]), ahead).min(dot(sub(l.positions[c.start + j], l.positions[b.start + j]), ahead)))
            .fold(f64::MAX, f64::min);
        if back <= 0.0 {
            out.folds += 1;
            out.fold_mm = out.fold_mm.max(-back);
            if std::env::var("WHERE").is_ok() {
                let ring = l.rings.iter().position(|r| r == b).unwrap();
                eprintln!("fold at {:.2} mm along of {:.2}, {:.3} mm back", l.along[ring], l.along.last().unwrap(), -back);
            }
        }
    }
    let r = eye.o.radii;
    let span = [eye.edge.points[0][0], eye.edge.points.last().unwrap()[0]];
    let mean = (r[0] + r[1] + r[2]) / 3.0;
    for k in 0..=12 {
        let ps = if k == 0 { l.positions.clone() } else { l.turned(eye.rig.hinge, CLIP_TURN_DEG * k as f64 / 12.0) };
        for p in ps.iter().filter(|p| p[0] > span[0] && p[0] < span[1]) {
            let v = ((p[0] / r[0]).powi(2) + (p[1] / r[1]).powi(2) + (p[2] / r[2]).powi(2)).sqrt();
            if v < 1.0 - 1e-3 {
                if std::env::var("WHERE").is_ok() {
                    eprintln!("in ball at step {k}: {:.1?}", p);
                }
                out.in_ball += 1;
                out.in_ball_mm = out.in_ball_mm.max((1.0 - v) * mean);
            }
        }
    }
    for (f, ps) in fronts.iter().zip([&l.positions, &closed]) {
        for p in ps.iter() {
            if let Some(z) = f.at(*p)
                && z - p[2] > THROUGH
            {
                out.through += 1;
                out.through_mm = out.through_mm.max(z - p[2]);
                if std::env::var("WHERE").is_ok() {
                    let i = ps.iter().position(|q| q == p).unwrap();
                    let ring = l.rings.iter().position(|r| r.contains(&i)).unwrap();
                    eprintln!("through {} at {:.1} mm along, point {}, {:.1?}, {:.2} mm behind", if std::ptr::eq(ps, &closed) { "closed" } else { "open" }, l.along[ring], i - l.rings[ring].start, p, z - p[2]);
                }
            }
        }
    }
    out
}

/// The upper lid's outlines on one eye, skin and lid piece or band together, read from a depth map seen from the front, every
/// `COL` mm. `line` is the top of the white per column across the eye: the lid's line seen from the front. `front` is per column the
/// front-most depth of the lid from that line up to `LID_UP` mm above it: the lid's front edge seen from above. `side` is, every `COL`
/// mm up from the line, the front-most depth of the lid over the middle `SIDE_WIDE` mm of the eye: the lid's profile from the side.
struct Outline {
    line: Vec<f64>,
    front: Vec<f64>,
    side: Vec<f64>,
}

const COL: f64 = 0.25;
const LID_UP: f64 = 6.0;
const SIDE_UP: f64 = 8.0;
const SIDE_WIDE: f64 = 4.0;
/// A column's white must run at least this far down from its top, in mm: a speck of eyeball seen through a gap is not the white.
const WHITE_RUN: f64 = 0.5;

fn outline(d: &Depth) -> Outline {
    let n = d.n;
    let columns = (2.0 * HALF / COL) as usize;
    let pixel = |x: f64, y: f64| -> Option<usize> {
        let (i, j) = (((x + HALF) / PX).floor(), ((HALF - y) / PX).floor());
        (i >= 0.0 && j >= 0.0 && i < n as f64 && j < n as f64).then(|| j as usize * n + i as usize)
    };
    let x_of = |c: usize| -HALF + (c as f64 + 0.5) * COL;
    let run = (WHITE_RUN / PX).ceil() as usize;
    let line: Vec<f64> = (0..columns)
        .map(|c| {
            let x = x_of(c);
            // from 12 mm above the eye's centre down, the first eyeball pixel with eyeball under it for WHITE_RUN
            let mut y = 12.0;
            while y > -12.0 {
                if (0..run).all(|k| pixel(x, y - k as f64 * PX).is_some_and(|p| d.label[p] == BALL)) {
                    return y;
                }
                y -= PX;
            }
            f64::NAN
        })
        .collect();
    let lid_z = |x: f64, y: f64| pixel(x, y).filter(|&p| d.label[p] == common::SKIN || d.label[p] == LID).map(|p| d.z[p]);
    let front: Vec<f64> = (0..columns)
        .map(|c| {
            if !line[c].is_finite() {
                return f64::NAN;
            }
            let steps = (LID_UP / PX) as usize;
            (0..=steps).filter_map(|k| lid_z(x_of(c), line[c] + k as f64 * PX)).fold(f64::NAN, f64::max)
        })
        .collect();
    let shown: Vec<usize> = (0..columns).filter(|&c| line[c].is_finite()).collect();
    let middle = if shown.is_empty() { 0.0 } else { shown.iter().map(|&c| x_of(c)).sum::<f64>() / shown.len() as f64 };
    let side: Vec<f64> = (0..=(SIDE_UP / COL) as usize)
        .map(|r| {
            shown
                .iter()
                .filter(|&&c| (x_of(c) - middle).abs() <= 0.5 * SIDE_WIDE)
                .filter_map(|&c| lid_z(x_of(c), line[c] + r as f64 * COL))
                .fold(f64::NAN, f64::max)
        })
        .collect();
    Outline { line, front, side }
}

/// The mean and the largest difference between two outlines where both are read, in mm.
fn differ(a: &[f64], b: &[f64]) -> (f64, f64) {
    let d: Vec<f64> = a.iter().zip(b).filter(|(x, y)| x.is_finite() && y.is_finite()).map(|(x, y)| (x - y).abs()).collect();
    if d.is_empty() { (0.0, 0.0) } else { (d.iter().sum::<f64>() / d.len() as f64, d.iter().copied().fold(0.0, f64::max)) }
}

/// One head's KOTOR eyes and their outlines, and our eyes put in KOTOR's eye frames, ready to fit or draw the band.
struct Pair {
    k: [KotorEye; 2],
    k_outline: [Outline; 2],
    /// How much of KOTOR's piece stands in front of its skin seen from above, in mm², the mean of both eyes.
    k_shows: f64,
    ours: [Eye; 2],
    /// Our wider skin and the eyeball, open, in KOTOR's eye frame.
    skin_wide: [Vec<Tri>; 2],
    ball: [Vec<Tri>; 2],
    /// Our skin and eyeball drawn from the front.
    drawn: [Depth; 2],
}

impl Pair {
    fn load(kotor: &Kotor, kit: &head_readings::viewer2::Kit, h: &str) -> Pair {
        let k = kotor.eyes(h);
        let k_outline = k.each_ref().map(|e| outline(&Depth::scene(&e.skin, &e.ball, &e.lid)));
        let k_shows = k.iter().map(|e| above(&e.skin_wide, &e.ball, &e.lid).mask.area()).sum::<f64>() / 2.0;
        let ours = eyes(kit, &kotor.frame, h);
        let skin = [0, 1].map(|e| ours[e].o.moved(&ours[e].o.skin, &k[e].frame));
        let skin_wide = [0, 1].map(|e| ours[e].o.moved(&ours[e].o.skin_wide, &k[e].frame));
        let ball = [0, 1].map(|e| ours[e].o.moved(&ours[e].o.ball, &k[e].frame));
        let drawn = [0, 1].map(|e| Depth::scene(&skin[e], &ball[e], &[]));
        Pair { k, k_outline, k_shows, ours, skin_wide, ball, drawn }
    }

    /// The band on eye `e`, open and closed, in KOTOR's eye frame.
    fn band(&self, e: usize, s: &Sliders) -> (Lash, Vec<Tri>, Vec<Tri>) {
        let l = build(&self.ours[e].edge, s);
        let open = self.ours[e].o.moved(&lash_tris(&l, &l.positions), &self.k[e].frame);
        let closed = self.ours[e].o.moved(&lash_tris(&l, &l.turned(self.ours[e].rig.hinge, CLIP_TURN_DEG)), &self.k[e].frame);
        (l, open, closed)
    }

    /// How our lid with the band on eye `e` compares with KOTOR's lid with its piece.
    fn score(&self, e: usize, s: &Sliders) -> Fit {
        let (_, open, _) = self.band(e, s);
        let mut d = self.drawn[e].clone();
        for t in &open {
            d.tri(t, LID);
        }
        let o = outline(&d);
        let k = &self.k_outline[e];
        Fit { line: differ(&o.line, &k.line), front: differ(&o.front, &k.front), side: differ(&o.side, &k.side) }
    }
}

/// How our lid compares with KOTOR's on one eye: the mean and the largest difference of the lid's line from the front, of its front
/// edge from above and of its profile from the side, in mm.
#[derive(Clone, Copy, Debug, Default)]
struct Fit {
    line: (f64, f64),
    front: (f64, f64),
    side: (f64, f64),
}

impl Fit {
    /// What the fit lowers: the three means, and half the largest differences of the line and the front edge.
    fn cost(&self) -> f64 {
        self.line.0 + self.front.0 + self.side.0 + 0.5 * (self.line.1 + self.front.1)
    }
}

/// A head whose KOTOR lid piece shows less than this in front of the skin seen from above, in mm², has no lash: every woman's piece
/// shows at least 89 mm², and the men with no lash 0 to 58 mm².
const NO_LASH: f64 = 60.0;

/// The slider values that make `cost` lowest, by Nelder and Mead's search from `start`, each value held in its range.
fn search(cost: &dyn Fn(&[f64; COUNT]) -> f64, start: [f64; COUNT], rounds: usize) -> ([f64; COUNT], f64) {
    let held = |v: [f64; COUNT]| Sliders::from_values(&v).values();
    let mut simplex: Vec<([f64; COUNT], f64)> = vec![(held(start), cost(&held(start)))];
    for k in 0..COUNT {
        let mut v = start;
        let (lo, hi) = (SLIDERS[k].2, SLIDERS[k].3);
        v[k] = if v[k] + 0.25 * (hi - lo) <= hi { v[k] + 0.25 * (hi - lo) } else { v[k] - 0.25 * (hi - lo) };
        let v = held(v);
        simplex.push((v, cost(&v)));
    }
    for _ in 0..rounds {
        simplex.sort_by(|a, b| a.1.total_cmp(&b.1));
        let worst = simplex[COUNT];
        let centre: [f64; COUNT] = std::array::from_fn(|k| simplex[..COUNT].iter().map(|p| p.0[k]).sum::<f64>() / COUNT as f64);
        let toward = |t: f64| held(std::array::from_fn(|k| centre[k] + t * (worst.0[k] - centre[k])));
        let r = toward(-1.0);
        let rc = cost(&r);
        if rc < simplex[0].1 {
            let x = toward(-2.0);
            let xc = cost(&x);
            simplex[COUNT] = if xc < rc { (x, xc) } else { (r, rc) };
        } else if rc < simplex[COUNT - 1].1 {
            simplex[COUNT] = (r, rc);
        } else {
            let c = toward(0.5);
            let cc = cost(&c);
            if cc < worst.1 {
                simplex[COUNT] = (c, cc);
            } else {
                let best = simplex[0].0;
                for p in simplex.iter_mut().skip(1) {
                    let v = held(std::array::from_fn(|k| best[k] + 0.5 * (p.0[k] - best[k])));
                    *p = (v, cost(&v));
                }
            }
        }
    }
    simplex.sort_by(|a, b| a.1.total_cmp(&b.1));
    simplex[0]
}

/// The pictures of one head: KOTOR's eye at +x above ours. Across: from the front open and closed, from three quarters open, and
/// from above open and closed with the lid alone (KOTOR's piece, and our lid's own skin with the band).
fn show(kotor: &Kotor, pair: &Pair, h: &str, s: &Sliders) -> image::RgbImage {
    let paint = kotor.paint(h);
    let k = &pair.k[0];
    let (pivot, axis, deg) = k.turn_head;
    let eye = &pair.ours[0];
    let (l, open, closed) = pair.band(0, s);
    let our_lid = [eye.o.moved(&eye.lid[0], &k.frame), eye.o.moved(&eye.lid[1], &k.frame)];
    let skin_closed = eye.o.moved(&eye.skin[1], &k.frame);
    let _ = l;
    const VIEWS: [(f64, f64, bool, bool); 5] = [(0.0, 0.0, false, false), (0.0, 0.0, true, false), (35.0, 15.0, false, false), (0.0, 90.0, false, true), (0.0, 90.0, true, true)];
    let mut sheet = image::RgbImage::new(PIC * VIEWS.len() as u32, 2 * PIC);
    for (c, &(yaw, pitch, shut, alone)) in VIEWS.iter().enumerate() {
        let cam = Camera { yaw, pitch, centre: [2.0, 2.0, 10.0], half: if alone { 22.0 } else { 16.0 }, near: 200.0 };
        let ktris: Vec<Paint> = paint
            .tris
            .iter()
            .enumerate()
            .filter(|(i, _)| if alone { paint.lid[*i] } else { paint.face[*i] || paint.lid[*i] || paint.ball[*i] })
            .filter(|(_, p)| norm(sub(p.t[0], k.frame.back([0.0; 3]))) < 40.0)
            .map(|(i, p)| {
                let mut q = p.clone();
                if shut && paint.lid[i] {
                    q.t = q.t.map(|v| turn(v, pivot, axis, deg));
                }
                q.t = k.frame.tri(&q.t);
                q
            })
            .collect();
        image::imageops::overlay(&mut sheet, &render(&ktris, &paint.textures, cam, PIC), (c as u32 * PIC) as i64, 0);
        let mut ours = flat(if shut { &closed } else { &open }, BAND);
        if alone {
            ours.extend(flat(&our_lid[usize::from(shut)], SKIN));
        } else {
            ours.extend(flat(if shut { &skin_closed } else { &pair.skin_wide[0] }, SKIN));
            ours.extend(flat(&pair.ball[0], WHITE));
        }
        image::imageops::overlay(&mut sheet, &render(&ours, &[], cam, PIC), (c as u32 * PIC) as i64, PIC as i64);
    }
    sheet
}

/// Each head's slider values from a file `fit` wrote, or none for "-".
fn read_values(path: &str) -> serde_json::Map<String, serde_json::Value> {
    if path == "-" {
        return serde_json::Map::new();
    }
    serde_json::from_slice::<serde_json::Value>(&std::fs::read(path).unwrap()).unwrap().as_object().cloned().unwrap_or_default()
}

/// A head's values, or a new head's when it has none.
fn values_of(values: &serde_json::Map<String, serde_json::Value>, h: &str) -> Sliders {
    values.get(h).and_then(|v| v.as_array()).map_or_else(Sliders::default, |a| Sliders::from_values(&a.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect::<Vec<_>>()))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let kotor = Kotor::load();
    let set = std::env::var("SET").unwrap_or_else(|_| "x9x".into());
    let kit = head_readings::viewer2::Kit::load(std::path::Path::new(head_readings::viewer2::ROOT), Some(&set));
    let fr = kotor.frame;
    match args.first().map(String::as_str) {
        Some("at") => {
            let out = PathBuf::from(&args[1]);
            let values: Vec<f64> = args[3..].iter().map(|v| v.parse().unwrap()).collect();
            let s = if values.is_empty() { Sliders::default() } else { Sliders::from_values(&values) };
            let es = eyes(&kit, &fr, &args[2]);
            let mut sheet = image::RgbImage::new(PIC * VIEWS.len() as u32, 2 * PIC);
            for (e, eye) in es.iter().enumerate() {
                let l = build(&eye.edge, &s);
                let fronts = [Front::new(&eye.skin[0]), Front::new(&eye.skin[1])];
                if std::env::var("PATH_OF").is_ok() && e == 0 {
                    for (r, a) in l.rings.iter().zip(&l.along).skip(l.rings.len().saturating_sub(40)).step_by(2) {
                        let c = scale(l.positions[r.clone()].iter().fold([0.0; 3], |acc, q| add(acc, *q)), 1.0 / r.len() as f64);
                        println!("  {a:5.1} mm: centre {:5.1} {:5.1} {:5.1}  weight {:.2}", c[0], c[1], c[2], l.weights[r.start]);
                    }
                }
                if std::env::var("ROOTS").is_ok() {
                    let closed = l.turned(eye.rig.hinge, CLIP_TURN_DEG);
                    for (k, r) in l.rings.iter().enumerate().take(12) {
                        let j = if r.len() == 1 { r.start } else { r.start + 12 };
                        let (o, c) = (l.positions[j], closed[j]);
                        println!(
                            "  ring {k} root open {:5.2?} front {:5.2?} | closed {:5.2?} front {:5.2?} w {:.3}",
                            o, fronts[0].both(o), c, fronts[1].both(c), l.weights[j]
                        );
                    }
                }
                if let Some(from) = std::env::var("DUMP").ok().and_then(|v| v.parse::<usize>().ok()) {
                    let closed = l.turned(eye.rig.hinge, CLIP_TURN_DEG);
                    for r in l.rings.iter().skip(from).take(8) {
                        let c = scale(closed[r.clone()].iter().fold([0.0; 3], |acc, q| add(acc, *q)), 1.0 / r.len() as f64);
                        let o = scale(l.positions[r.clone()].iter().fold([0.0; 3], |acc, q| add(acc, *q)), 1.0 / r.len() as f64);
                        let ext = closed[r.clone()].iter().map(|q| norm(sub(*q, c))).fold(0.0, f64::max);
                        println!("  open {:6.2?} closed {:6.2?} size {ext:.3} w {:.3} shut0 {:5.2?}", o, c, l.weights[r.start], l.shut[r.start]);
                        if std::env::var("POINTS").is_ok() {
                            for p in &closed[r.clone()] {
                                println!("    {:.4} {:.4} {:.4}", p[0], p[1], p[2]);
                            }
                        }
                    }
                }
                println!("eye {e}: edge {:.1} mm, {} sections, {:?}", eye.edge.length(), l.along.len(), check(eye, &fronts, &l));
                image::imageops::overlay(&mut sheet, &row(eye, &l), 0, (e as u32 * PIC) as i64);
            }
            sheet.save(&out).unwrap();
        }
        Some("near") => {
            // close-ups of the eye at +x closed: from the front, three quarters, below and the temple's side cut through the eye
            let out = PathBuf::from(&args[1]);
            let values: Vec<f64> = args[3..].iter().map(|v| v.parse().unwrap()).collect();
            let s = if values.is_empty() { Sliders::default() } else { Sliders::from_values(&values) };
            let eye = &eyes(&kit, &fr, &args[2])[0];
            let l = build(&eye.edge, &s);
            let looks: [(f64, f64, f64); 4] = [(0.0, 0.0, 200.0), (35.0, 15.0, 200.0), (0.0, -30.0, 200.0), (90.0, 0.0, 0.0)];
            let mut sheet = image::RgbImage::new(PIC * 8, PIC * 2);
            for (r, deg) in [0.0, CLIP_TURN_DEG].iter().enumerate() {
                let ps = l.turned(eye.rig.hinge, *deg);
                for (c, &(yaw, pitch, near)) in looks.iter().enumerate() {
                    for (k, x) in [std::env::var("NEAR_X").ok().and_then(|v| v.parse().ok()).unwrap_or(4.0), 12.0].iter().enumerate() {
                        let mut all = flat(&lash_tris(&l, &ps), [200.0, 40.0, 40.0]);
                        all.extend(flat(&eye.skin[r], SKIN));
                        all.extend(flat(&eye.o.ball, WHITE));
                        let cam = Camera { yaw, pitch, centre: [*x, 3.0, 9.0], half: 7.0, near: if near == 0.0 { 1.0 } else { near } };
                        let pic = render(&all, &[], cam, PIC);
                        image::imageops::overlay(&mut sheet, &pic, ((2 * c + k) as u32 * PIC) as i64, (r as u32 * PIC) as i64);
                    }
                }
            }
            sheet.save(&out).unwrap();
        }
        Some("guide") => {
            // each upper spoke of the eye at +x: rings 0 to 4, and the opening's upper edge seen from the front at the same place
            let es = eyes(&kit, &fr, &args[1]);
            let eye = &es[0];
            let raw: Vec<P3> = kit.build(&args[1]).chunks_exact(3).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
            let pts: Vec<P3> = raw.iter().map(|&q| eye.o.frame.to(fr.local(q))).collect();
            let pts = head_eyes::lid_close::hooded(&Rings::both()[0], &pts, eye.o.radii);
            let r = &Rings::both()[0];
            let op = head_eyes::lid::opening(&eye.o.skin, &eye.o.ball).expect("an opening");
            let edge_y = |x: f64| op.upper.iter().min_by(|a, b| (a[0] - x).abs().total_cmp(&(b[0] - x).abs())).map_or(f64::NAN, |q| q[1]);
            for s in head_eyes::lid_close::upper_edge(r, &|i| pts[i]) {
                let ring = |k: usize| pts[r.at[k][s][0]];
                println!(
                    "spoke {s:2}: x {:5.1}  opening edge y {:5.1}  rings y,z: {}",
                    ring(3)[0],
                    edge_y(ring(3)[0]),
                    (0..=5).map(|k| format!("{:5.1},{:5.1}", ring(k)[1], ring(k)[2])).collect::<Vec<_>>().join("  ")
                );
            }
        }
        Some("bench") => {
            // the time of one try of the fit, over 20 tries
            let pair = Pair::load(&kotor, &kit, &args[1]);
            let s = Sliders::default();
            let t = std::time::Instant::now();
            for _ in 0..20 {
                let _ = pair.score(0, &s);
            }
            println!("ms per try of one eye: {:.1}", t.elapsed().as_secs_f64() * 50.0);
        }
        Some("kotor") => {
            // KOTOR's lid pieces: how much of each shows from the front, from above and from the side, and how far it stands out
            let heads = kotor.heads();
            let rows = par_map(heads.len(), |i| {
                let k = kotor.eyes(&heads[i]);
                k.each_ref().map(|e| (measure(&e.skin, &e.ball, &e.lid, &e.lid_closed), above(&e.skin_wide, &e.ball, &e.lid)))
            });
            println!("{:22} {:>7} {:>7} {:>7} {:>7} {:>6} {:>6} {:>6} {:>6}", "head", "front", "above", "span", "side", "aheadS", "aheadR", "hang", "depth");
            for (h, r) in heads.iter().zip(&rows) {
                let m = |f: &dyn Fn(&(Measured, Above)) -> f64| 0.5 * (f(&r[0]) + f(&r[1]));
                println!(
                    "{h:22} {:7.1} {:7.1} {:7.1} {:7.1} {:6.2} {:6.2} {:6.2} {:6.2}",
                    m(&|x| x.0.open.front.area()),
                    m(&|x| x.1.mask.area()),
                    m(&|x| x.1.edge.iter().filter(|v| v.is_finite()).count() as f64 * CELL),
                    m(&|x| x.0.open.side.area()),
                    m(&|x| x.0.rest.ahead_of_skin),
                    m(&|x| x.0.rest.ahead_of_rim),
                    m(&|x| x.0.rest.hang),
                    m(&|x| x.0.rest.depth)
                );
            }
        }
        Some("show") => {
            // `show <out dir> <values.json or -> <head> ...`: KOTOR above ours, with the fitted values or a new head's
            let out = PathBuf::from(&args[1]);
            std::fs::create_dir_all(&out).unwrap();
            let values = read_values(&args[2]);
            let heads = args[3..].to_vec();
            par_map(heads.len(), |i| {
                let pair = Pair::load(&kotor, &kit, &heads[i]);
                show(&kotor, &pair, &heads[i], &values_of(&values, &heads[i])).save(out.join(format!("{}.png", heads[i]))).unwrap();
            });
        }
        Some("fit") => {
            // `fit <out values.json> <head> ...|all`: each head's slider values, one set for both eyes, against KOTOR's pieces
            let heads = if args[2] == "all" { kotor.heads() } else { args[2..].to_vec() };
            let rounds: usize = std::env::var("ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(150);
            // FROM names an earlier fit: each head's search also starts from its values there. A fit made before the taper was split
            // in two (nine values, one Taper) gives its Taper to the end it thinned.
            let earlier: serde_json::Map<String, serde_json::Value> = std::env::var("FROM")
                .ok()
                .map(|f| serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap())
                .unwrap_or_default();
            let earlier_of = |h: &str| -> Option<[f64; COUNT]> {
                let v: Vec<f64> = earlier.get(h)?.as_array()?.iter().filter_map(|x| x.as_f64()).collect();
                let v = if v.len() == COUNT - 1 { [&v[..5], &[v[5].max(0.0), (-v[5]).max(0.0)], &v[6..]].concat() } else { v };
                (v.len() == COUNT).then(|| std::array::from_fn(|k| v[k]))
            };
            let fits = par_map(heads.len(), |i| {
                let h = &heads[i];
                let Ok(pair) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Pair::load(&kotor, &kit, h))) else {
                    return None;
                };
                // a head whose KOTOR piece barely stands out of the skin has no lash
                let mut none = Sliders::default().values();
                none[0] = 0.0;
                if pair.k_shows < NO_LASH {
                    let s = Sliders::from_values(&none);
                    return Some((none, f64::NAN, [pair.score(0, &s), pair.score(1, &s)]));
                }
                let cost = |v: &[f64; COUNT]| {
                    let s = Sliders::from_values(v);
                    pair.score(0, &s).cost() + pair.score(1, &s).cost()
                };
                // from a new head's values, and from no band
                let a = search(&cost, Sliders::default().values(), rounds);
                let b = (none, cost(&none));
                let mut best = if b.1 <= a.1 { b } else { search(&cost, a.0, rounds / 2) };
                if let Some(start) = earlier_of(h) {
                    let c = search(&cost, start, rounds);
                    if c.1 < best.1 {
                        best = c;
                    }
                }
                let s = Sliders::from_values(&best.0);
                Some((best.0, best.1, [pair.score(0, &s), pair.score(1, &s)]))
            });
            let mut all = serde_json::Map::new();
            println!("{:22} {:>5} | {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} | {:>9} {:>9} {:>9}", "head", "cost", "thick", "prot", "ends", "tilt", "curl", "in_tp", "out_tp", "wing", "lift", "start", "line", "front", "side");
            for (h, f) in heads.iter().zip(&fits) {
                let Some((v, c, sc)) = f else {
                    println!("{h:22} not a head of this kit");
                    continue;
                };
                let pair = |g: &dyn Fn(&Fit) -> (f64, f64)| format!("{:4.2}/{:4.2}", 0.5 * (g(&sc[0]).0 + g(&sc[1]).0), g(&sc[0]).1.max(g(&sc[1]).1));
                println!(
                    "{h:22} {c:5.2} | {} | {} {} {}",
                    v.iter().map(|x| format!("{x:5.2}")).collect::<Vec<_>>().join(" "),
                    pair(&|x| x.line),
                    pair(&|x| x.front),
                    pair(&|x| x.side)
                );
                all.insert(h.clone(), serde_json::json!(v.to_vec()));
            }
            write_json(std::path::Path::new(&args[1]), &serde_json::Value::Object(all));
        }
        Some("ends") => {
            let out = PathBuf::from(&args[1]);
            std::fs::create_dir_all(&out).unwrap();
            let eye = &eyes(&kit, &fr, &args[2])[0];
            let fronts = [Front::new(&eye.skin[0]), Front::new(&eye.skin[1])];
            let new = Sliders::default();
            let l = build(&eye.edge, &new);
            row(eye, &l).save(out.join("new.png")).unwrap();
            println!("new head: {:?}", check(eye, &fronts, &l));
            for k in 0..COUNT {
                let (name, _, low, high, _) = SLIDERS[k];
                let mut sheet = image::RgbImage::new(PIC * VIEWS.len() as u32, PIC * 3);
                for (r, v) in [low, new.values()[k], high].iter().enumerate() {
                    let mut values = new.values();
                    values[k] = *v;
                    let l = build(&eye.edge, &Sliders::from_values(&values));
                    image::imageops::overlay(&mut sheet, &row(eye, &l), 0, (r as u32 * PIC) as i64);
                    println!("{name} at {v}: {:?}", check(eye, &fronts, &l));
                }
                sheet.save(out.join(format!("{}_{}.png", k + 1, name.to_lowercase().replace(' ', "_")))).unwrap();
            }
        }
        Some("stress") => {
            let random: usize = std::env::var("SETTINGS").ok().and_then(|v| v.parse().ok()).unwrap_or(500);
            let heads = if args[1] == "all" { kotor.heads() } else { args[1..].to_vec() };
            // FITTED names a fit: each head is checked at its own fitted values only
            let fitted: Option<serde_json::Map<String, serde_json::Value>> =
                std::env::var("FITTED").ok().map(|f| serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap());
            let (mut total, mut broken) = (0usize, 0usize);
            for h in &heads {
                let Ok(es) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| eyes(&kit, &fr, h))) else {
                    println!("{h}: not a head of this kit");
                    continue;
                };
                for (e, eye) in es.iter().enumerate() {
                    let fronts = [Front::new(&eye.skin[0]), Front::new(&eye.skin[1])];
                    let mut seed = 0x9e3779b97f4a7c15u64 ^ (e as u64) ^ (h.len() as u64);
                    let mut settings: Vec<[f64; COUNT]> = (0..1usize << COUNT).map(|m| std::array::from_fn(|k| if m >> k & 1 == 1 { SLIDERS[k].3 } else { SLIDERS[k].2 })).collect();
                    if let Some(f) = &fitted {
                        let Some(v) = f.get(h).and_then(|v| v.as_array()) else { continue };
                        settings = vec![std::array::from_fn(|k| v[k].as_f64().unwrap())];
                    }
                    for _ in 0..if fitted.is_some() { 0 } else { random } {
                        settings.push(std::array::from_fn(|k| {
                            seed ^= seed << 13;
                            seed ^= seed >> 7;
                            seed ^= seed << 17;
                            SLIDERS[k].2 + (SLIDERS[k].3 - SLIDERS[k].2) * ((seed >> 11) as f64 / (1u64 << 53) as f64)
                        }));
                    }
                    let checks = par_map(settings.len(), |i| check(eye, &fronts, &build(&eye.edge, &Sliders::from_values(&settings[i]))));
                    let bad: Vec<usize> = (0..settings.len()).filter(|&i| !checks[i].clean()).collect();
                    total += 1;
                    broken += usize::from(!bad.is_empty());
                    println!(
                        "{h} eye {e}: {} settings, {} with a fault ({} crossings, {} folds, {} points in the eyeball, deepest {:.2} mm, {} points through the skin, deepest {:.2} mm)",
                        settings.len(),
                        bad.len(),
                        checks.iter().map(|c| c.crossings).sum::<usize>(),
                        checks.iter().map(|c| c.folds).sum::<usize>(),
                        checks.iter().map(|c| c.in_ball).sum::<usize>(),
                        checks.iter().map(|c| c.in_ball_mm).fold(0.0, f64::max),
                        checks.iter().map(|c| c.through).sum::<usize>(),
                        checks.iter().map(|c| c.through_mm).fold(0.0, f64::max),
                    );
                    let with = |f: &dyn Fn(&Check) -> bool| checks.iter().filter(|c| f(c)).count();
                    println!(
                        "  settings with: open crossings {}, closing crossings {}, folds {}, points in the eyeball {}, points through the skin {}",
                        with(&|c| c.crossings > c.closing_crossings),
                        with(&|c| c.closing_crossings > 0),
                        with(&|c| c.folds > 0),
                        with(&|c| c.in_ball > 0),
                        with(&|c| c.through > 0),
                    );
                    println!(
                        "  open band hides at most {:.0}% of the opening; settings hiding over 25% {}, over 40% {}, over 60% {}",
                        100.0 * checks.iter().map(|c| c.cover).fold(0.0, f64::max),
                        with(&|c| c.cover > 0.25),
                        with(&|c| c.cover > 0.4),
                        with(&|c| c.cover > 0.6),
                    );
                    for &i in bad.iter().take(std::env::var("SHOW_BAD").ok().and_then(|v| v.parse().ok()).unwrap_or(3)) {
                        println!("  {:?} {:?}", if std::env::var("FULL").is_ok() { settings[i] } else { settings[i].map(|x| (x * 100.0).round() / 100.0) }, checks[i]);
                    }
                }
            }
            println!("{broken} of {total} eyes have a setting with a fault");
        }
        _ => panic!("usage: r152_lash at <out.png> <head> <value> ... | ends <out dir> <head> | stress <head> ...|all"),
    }
}
