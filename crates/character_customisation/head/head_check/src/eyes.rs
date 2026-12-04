//! The Eyes feature's own detections, moved here from readings 151 and 152, on the head the game builds.
//!
//! Both read each eye in its own frame, round its eyeball's centre in mm, with x toward the temple, y up and z forward
//! (`head_live::skin_lids::EyeFrame`). The upper lid's skin is hooded, rigged and closed by `head_eyes::lid_close` as the kit does it,
//! and the lash band is built from it by `head_eyes::lash::build` as `head_live::Kit::band` builds it.
//!
//! - The closed lid's tooth (reading 151's sliver): the line a closed eye shows between the upper lid and the lower one, seen from the
//!   front. A tooth or a notch in it is where the closed upper lid passes through the lower lid's skin.
//! - The lash band's faults (reading 152's check): the band cutting through itself, running back on itself, lying inside the eyeball
//!   between the eye's corners, or lying behind a second layer of skin.

use crate::geometry::{Tri, V3, add, dot, norm, scale, sub};
use crate::pose::MM;
use crate::{Base, Detection, Fault, Head, Kind};
use head_eyes::lash::{Edge, Lash, build};
use head_eyes::lid::CLIP_TURN_DEG;
use head_eyes::lid_close::{Rig, Rings, hooded, rig, turned};
use head_live::lids::Frame;
use head_live::skin_lids::EyeFrame;
use std::collections::HashSet;

pub fn detections() -> Vec<Box<dyn Detection>> {
    vec![Box::new(Tooth), Box::new(LashBand), Box::new(EyeballThrough)]
}

/// A fault planted on one eye after it is built, for a detection's known broken head: the eye's number, its rings, its closed skin in
/// its frame and its lash band.
pub type Plant = fn(usize, &Rings, &mut Vec<V3>, &mut Option<Lash>);

/// How far from an eye's centre its skin is read, in mm of the head frame, as `head_live::Kit::band` reads it.
const NEAR: f64 = 40.0;

/// One eye of a head, ready for its detections.
pub(crate) struct Eye {
    frame: Frame,
    /// The eyeball's vertices in the eye's frame.
    ball_points: Vec<V3>,
    eye: EyeFrame,
    /// The head's vertices in the eye's frame, closed.
    shut: Vec<V3>,
    rig: Rig,
    /// The head's triangles near the eye.
    near: Vec<[u32; 3]>,
    /// The skin's two front-most layers seen from the front, open and closed.
    fronts: [Front; 2],
    edge: Edge,
    lash: Option<Lash>,
    ball: Vec<Tri>,
}

/// What the eye detections compute once per head and eye: the eye, and on the base, its tooth's depth and its eyeball's points in
/// front of the skin.
#[derive(Default)]
pub struct Memo {
    eyes: [std::sync::OnceLock<Option<Eye>>; 2],
    tooth: [std::sync::OnceLock<f64>; 2],
    poking: [std::sync::OnceLock<[(usize, f64, V3); 2]>; 2],
}

/// The eye's frame's point `q` in mm in the KOTOR head model's space.
fn back(kit: &head_live::Kit, eye: &Eye, q: V3) -> V3 {
    scale(kit.point(eye.eye.back(&eye.frame, q)).map(f64::from), MM)
}

/// Eye `e` of `head` ("L" is 0). None when the kit has no eyeballs' centres or radii.
fn eye_of(base: &Base, head: &Head, e: usize) -> Option<Eye> {
    let kit = &base.kit;
    if kit.lid_frame.len() != 13 || kit.eyeball_centres.len() != 6 || kit.eyeball_radii.len() != 6 {
        return None;
    }
    let world = &head.built.world;
    let rings = Rings::both();
    let frame = Frame::of(&kit.lid_frame);
    let eye = kit.eye_frame(world, &frame, e);
    let r = &rings[usize::from(eye.mx < 0.0)];
    let pts = hooded(r, &world.iter().map(|&p| eye.to(&frame, p)).collect::<Vec<_>>(), eye.radii);
    let lid = rig(r, &|i| pts[i], eye.radii);
    let mut shut = turned(&pts, &lid, CLIP_TURN_DEG);
    let near: Vec<[u32; 3]> = kit.head_triangles.as_chunks::<3>().0.iter().copied().filter(|t| t.iter().all(|&i| norm(pts[i as usize]) < NEAR)).collect();
    let on = |ps: &[V3]| near.iter().map(|t| t.map(|i| ps[i as usize])).collect::<Vec<Tri>>();
    let edge = Edge::read(r, &|i| pts[i], &lid, &on(&pts), &on(&shut), eye.radii);
    let mut lash = kit.lash_sliders(&head.values).map(|s| build(&edge, &s)).filter(|l| !l.positions.is_empty());
    if let Some(plant) = head.eye_plant {
        plant(e, r, &mut shut, &mut lash);
    }
    let fronts = [Front::new(&on(&pts)), Front::new(&on(&shut))];
    let range = if e == 0 { 0..kit.first_eye } else { kit.first_eye..head.built.eyes.len() };
    let ball_points: Vec<V3> = range.clone().map(|i| eye.to(&frame, kit.from_kotor(head.built.eyes[i]))).collect();
    let ball: Vec<Tri> = (kit.eye_triangles.as_chunks::<3>().0.iter())
        .filter(|t| range.contains(&(t[0] as usize)))
        .map(|t| t.map(|i| eye.to(&frame, kit.from_kotor(head.built.eyes[i as usize]))))
        .collect();
    Some(Eye { frame, ball_points, eye, shut, rig: lid, near, fronts, edge, lash, ball })
}

/// Eye `e` of `head`, built once.
fn eye_built<'a>(base: &Base, head: &'a Head, e: usize) -> Option<&'a Eye> {
    head.eye_memo.eyes[e].get_or_init(|| eye_of(base, head, e)).as_ref()
}

/// The vertices of the head near each eye on the base, "L" first: within `NEAR` and 10 mm more of its eyeball's centre.
pub(crate) fn near(kit: &head_live::Kit, world: &[V3]) -> [Vec<u32>; 2] {
    if kit.lid_frame.len() != 13 || kit.eyeball_centres.len() != 6 {
        return [Vec::new(), Vec::new()];
    }
    let frame = Frame::of(&kit.lid_frame);
    [0, 1].map(|e| {
        let eye = kit.eye_frame(world, &frame, e);
        (0..world.len() as u32).filter(|&i| norm(eye.to(&frame, world[i as usize])) < NEAR + 10.0).collect()
    })
}

/// The faults `find` gives on each eye of `head` that must be read (`changed`). An eye read before in the same state, with the same
/// skin near it and the same lash sliders, takes the faults found then, which the base keeps: a pair of one slider of each eye leaves
/// each eye as the slider of its side alone left it.
fn each_eye(name: &'static str, base: &Base, head: &Head, against: &Head, find: impl Fn(usize) -> Vec<Fault>) -> Vec<Fault> {
    let mut out = Vec::new();
    for e in 0..2 {
        if !changed(base, head, against, e) {
            continue;
        }
        if head.eye_plant.is_some() || head.values == against.values {
            out.extend(find(e));
            continue;
        }
        let key = (name, e, state(base, head, e));
        let cached = base.eye_cache.lock().expect("the eye cache").get(&key).cloned();
        out.extend(cached.unwrap_or_else(|| {
            let found = find(e);
            base.eye_cache.lock().expect("the eye cache").insert(key, found.clone());
            found
        }));
    }
    out
}

/// Eye `e`'s state on `head`: the skin near it and the lash sliders, as one number.
fn state(base: &Base, head: &Head, e: usize) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for &i in &base.eye_near[e] {
        head.built.world[i as usize].map(f64::to_bits).hash(&mut h);
    }
    let lash = base.kit.meta.lash.map_or(0..0, |first| first..first + head_eyes::lash::COUNT);
    for v in &head.values[lash] {
        v.to_bits().hash(&mut h);
    }
    h.finish()
}

/// Whether eye `e` must be read on `head`. An eye whose nearby skin and lash sliders are the base's has the base's eye, whose faults
/// are the base's own. The base itself, read against itself at rest, and a head with a planted fault are always read.
fn changed(base: &Base, head: &Head, against: &Head, e: usize) -> bool {
    if head.eye_plant.is_some() || head.values == against.values {
        return true;
    }
    let lash = base.kit.meta.lash.map_or(0..0, |first| first..first + head_eyes::lash::COUNT);
    let (now, was) = (&head.built.world, &against.built.world);
    head.values[lash.clone()] != against.values[lash] || base.eye_near[e].iter().any(|&i| now[i as usize] != was[i as usize])
}

/// The place of the first pose with the eyes closed, and of the first with them open.
fn closed_pose(base: &Base) -> usize {
    base.poses.iter().position(|p| p.closed).unwrap_or(0)
}

// The closed lid's tooth (reading 151).

/// The depth map's pixel and half width, in mm.
const PX: f64 = 0.05;
const HALF: f64 = 20.0;
/// How far a tooth or a notch must leave the closed lid's smoothed line to count, in mm (`teeth`). On 2026-12-04 David read a jag of
/// about 1 mm near the outer corner as barely showing in a close-up and not on the whole face.
const TOOTH: f64 = 2.0;
/// How far to either side the line is smoothed, and how far from the smooth line a column must lie to be part of a tooth, in mm.
const SMOOTH: f64 = 3.0;
const LEAST: f64 = 0.1;
/// How near a corner the line is not read, in mm: the corners themselves are sharp.
const CORNER: f64 = 0.6;

/// The least weight on the lid bone of each corner of a triangle that counts as the closed lid's.
const LID_SHARE: f64 = 0.5;

const NONE: u8 = 0;
const SKIN: u8 = 1;
const BALL: u8 = 2;
const LID: u8 = 3;

/// Labels and depths seen from the front of the eye, the front-most surface winning.
struct Depth {
    n: usize,
    z: Vec<f64>,
    label: Vec<u8>,
}

impl Depth {
    fn new() -> Depth {
        let n = (2.0 * HALF / PX) as usize;
        Depth { n, z: vec![f64::NEG_INFINITY; n * n], label: vec![NONE; n * n] }
    }

    /// The pixel's centre: column i from the left (x), row j from the top (y down).
    fn xy(&self, i: usize, j: usize) -> [f64; 2] {
        [-HALF + (i as f64 + 0.5) * PX, HALF - (j as f64 + 0.5) * PX]
    }

    fn tri(&mut self, t: &Tri, label: u8) {
        let col = |x: f64| (x + HALF) / PX - 0.5;
        let row = |y: f64| (HALF - y) / PX - 0.5;
        let x0 = t.iter().map(|p| col(p[0])).fold(f64::MAX, f64::min);
        let x1 = t.iter().map(|p| col(p[0])).fold(f64::MIN, f64::max);
        let y0 = t.iter().map(|p| row(p[1])).fold(f64::MAX, f64::min);
        let y1 = t.iter().map(|p| row(p[1])).fold(f64::MIN, f64::max);
        let n = self.n as f64;
        if x1 < 0.0 || y1 < 0.0 || x0 > n || y0 > n {
            return;
        }
        let [a, b, c] = *t;
        let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if den.abs() < 1e-12 {
            return;
        }
        for j in (y0.ceil().max(0.0) as usize)..=(y1.floor().min(n - 1.0) as usize) {
            for i in (x0.ceil().max(0.0) as usize)..=(x1.floor().min(n - 1.0) as usize) {
                let [x, y] = self.xy(i, j);
                let w0 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
                let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
                let w2 = 1.0 - w0 - w1;
                if w0 >= -1e-9 && w1 >= -1e-9 && w2 >= -1e-9 {
                    let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                    let k = j * self.n + i;
                    if z > self.z[k] {
                        self.z[k] = z;
                        self.label[k] = label;
                    }
                }
            }
        }
    }
}

/// The lowest point of the closed upper lid's skin seen from the front, per column of `PX` mm across the eye, where any shows, and
/// its depth.
struct Line {
    x: Vec<f64>,
    y: Vec<Option<(f64, f64)>>,
}

fn closed_line(eye: &Eye) -> Line {
    // the lid is the skin that hangs at least half on the lid bone: round the corners the rig gives small weights to skin below the
    // lid's line, which reading 151 counted as the lid and read as a tooth where nothing shows
    let lid: HashSet<u32> = eye.rig.weights.iter().filter(|w| w.1 >= LID_SHARE).map(|w| w.0 as u32).collect();
    let mut d = Depth::new();
    for t in eye.near.iter().filter(|t| t.iter().all(|&i| norm(eye.shut[i as usize]) < 25.0)) {
        d.tri(&t.map(|i| eye.shut[i as usize]), if t.iter().all(|i| lid.contains(i)) { LID } else { SKIN });
    }
    for t in &eye.ball {
        d.tri(t, BALL);
    }
    let (mut x, mut y) = (Vec::new(), Vec::new());
    for i in 0..d.n {
        x.push(d.xy(i, 0)[0]);
        y.push((0..d.n).rev().find(|&j| d.label[j * d.n + i] == LID).map(|j| (d.xy(i, j)[1], d.z[j * d.n + i])));
    }
    Line { x, y }
}

/// The largest tooth (the line dips below its neighbours) or notch (it rises above them) between the corners `span`, more than `CORNER`
/// mm from them, as it shows on the whole face. Each column's line is compared with the mean of the line over `SMOOTH` mm to either
/// side. A run of columns that leave that smooth line on the same side by more than `LEAST` mm is one tooth, and its size is the area
/// between the two lines over the run. A tooth narrower than a hair adds almost nothing, and a wide notch adds its whole area. The
/// area in mm², the column of its deepest point and its depth there.
fn teeth(line: &Line, span: [f64; 2]) -> (f64, usize, f64) {
    let reach = (SMOOTH / PX).round() as usize;
    let n = line.x.len();
    let off: Vec<Option<f64>> = (0..n)
        .map(|i| {
            let x = line.x[i];
            if x < span[0] + CORNER || x > span[1] - CORNER {
                return None;
            }
            let m = line.y[i]?.0;
            let around: Vec<f64> = (i.saturating_sub(reach)..(i + reach + 1).min(n)).filter_map(|k| line.y[k].map(|y| y.0)).collect();
            Some(m - around.iter().sum::<f64>() / around.len() as f64)
        })
        .collect();
    let mut worst = (0.0, 0, 0.0);
    let mut run = (0.0, 0, 0.0f64, 0.0f64);
    for i in 0..=n {
        let d = off.get(i).copied().flatten().filter(|d| d.abs() > LEAST);
        match d {
            Some(d) if run.0 == 0.0 || d.signum() == run.3 => {
                run.0 += d.abs() * PX;
                if d.abs() > run.2 {
                    (run.1, run.2) = (i, d.abs());
                }
                run.3 = d.signum();
            }
            _ => {
                if run.0 > worst.0 {
                    worst = (run.0, run.1, run.2);
                }
                run = match d {
                    Some(d) => (d.abs() * PX, i, d.abs(), d.signum()),
                    None => (0.0, 0, 0.0, 0.0),
                };
            }
        }
    }
    worst
}

struct Tooth;

impl Detection for Tooth {
    fn name(&self) -> &'static str {
        "closed lid tooth"
    }
    fn feature(&self) -> Option<&'static str> {
        Some("mh_eyes")
    }
    fn kinds(&self) -> &'static [Kind] {
        &[Kind::SkinThroughSkin]
    }
    fn rule(&self) -> &'static str {
        "A tooth or a notch in the line a closed eye shows between its upper and lower lid, seen from the front, more than 0.6 mm from the corners: the line leaves its mean over 3 mm to either side by 2 mm or more. There the closed upper lid passes through the lower lid's skin. The lid is the skin whose every corner hangs at least half on the lid bone. Moved from reading 151, whose 0.3 mm sliver only shows in close-ups."
    }
    fn find(&self, base: &Base, head: &Head, against: &Head) -> Vec<Fault> {
        each_eye(self.name(), base, head, against, |e| {
            let mut out = Vec::new();
            let Some(eye) = eye_built(base, head, e) else { return out };
            let line = closed_line(eye);
            let (area, i, depth) = teeth(&line, eye.rig.span);
            // a tooth the base already has is the base's
            let base_has = head.values != against.values
                && *against.eye_memo.tooth[e].get_or_init(|| eye_built(base, against, e).map_or(0.0, |w| teeth(&closed_line(w), w.rig.span).2))
                    > TOOTH;
            if depth >= TOOTH && !base_has {
                let (y, z) = line.y[i].expect("the line at the tooth");
                out.push(Fault {
                    detection: self.name(),
                    kind: Kind::SkinThroughSkin,
                    pose: closed_pose(base),
                    size: depth,
                    unit: "mm",
                    at: back(&base.kit, eye, [line.x[i], y, z]),
                    what: format!(
                        "the closed {} eye's lid line has a tooth or notch of {area:.1} mm2, {depth:.2} mm deep, {:.1} mm from its outer corner",
                        if e == 0 { "left" } else { "right" },
                        (eye.rig.span[1] - line.x[i]).abs()
                    ),
                    place: "",
                    marks: Vec::new(),
                });
            }
            out
        })
    }
    fn broken(&self, base: &Base) -> (Head, &'static str) {
        let mut head = base.head(&base.neutral.values);
        head.eye_plant = Some(|e, r, shut, _| {
            // three whole spokes in the middle of the left upper lid, from the eyeball to the brow, 8 mm higher once closed
            let spokes: Vec<usize> = (0..r.upper.len()).filter(|&s| r.upper[s]).collect();
            let mid = spokes.len() / 2;
            if e == 0 {
                for &s in &spokes[mid - 1..=mid + 1] {
                    for ring in &r.at {
                        for &v in &ring[s] {
                            shut[v][1] += 8.0;
                        }
                    }
                }
            }
        });
        (head, "three whole spokes of skin in the middle of the closed left upper lid, from the eyeball to the brow, moved 8 mm up, leaving a notch")
    }
}

// The lash band's faults (reading 152).

/// How far behind the second layer of skin a point of the band may lie, in mm.
const THROUGH: f64 = 0.2;
const FRONT_CELL: f64 = 0.25;
const FRONT_HALF: f64 = 30.0;
/// How far behind the front-most skin another surface must lie to count as a second layer, in mm.
const LAYER: f64 = 0.5;

/// The depths of the two front-most layers of the skin at each 0.25 mm cell round the eye, to find what lies behind the skin.
struct Front {
    z: Vec<[f64; 2]>,
}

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
                    z[k] = if d > a + LAYER {
                        [d, if a > d - LAYER { b } else { a }]
                    } else if d > a {
                        [d, b]
                    } else if d < a - LAYER && d > b {
                        [a, d]
                    } else {
                        [a, b]
                    };
                }
            }
        }
        Front { z }
    }

    /// The front-most layer's depth at `p`'s place seen from the front.
    fn first(&self, p: V3) -> Option<f64> {
        let n = (2.0 * FRONT_HALF / FRONT_CELL) as usize;
        let (i, j) = (((p[0] + FRONT_HALF) / FRONT_CELL).round(), ((p[1] + FRONT_HALF) / FRONT_CELL).round());
        if i < 0.0 || j < 0.0 || i >= n as f64 || j >= n as f64 {
            return None;
        }
        Some(self.z[j as usize * n + i as usize][0]).filter(|z| z.is_finite())
    }

    /// The second layer's depth at `p`'s place seen from the front.
    fn at(&self, p: V3) -> Option<f64> {
        let n = (2.0 * FRONT_HALF / FRONT_CELL) as usize;
        let (i, j) = (((p[0] + FRONT_HALF) / FRONT_CELL).round(), ((p[1] + FRONT_HALF) / FRONT_CELL).round());
        if i < 0.0 || j < 0.0 || i >= n as f64 || j >= n as f64 {
            return None;
        }
        Some(self.z[j as usize * n + i as usize][1]).filter(|z| z.is_finite())
    }
}

/// One kind of the band's faults: how many, how bad and where, in the eye's frame.
struct Found {
    kind: Kind,
    count: usize,
    worst: f64,
    unit: &'static str,
    at: V3,
    what: &'static str,
}

/// Reading 152's check of one band.
fn check(eye: &Eye, l: &Lash) -> Vec<Found> {
    let mut out = Vec::new();
    if l.positions.iter().flatten().any(|x| !x.is_finite()) {
        out.push(Found { kind: Kind::Tearing, count: 1, worst: f64::INFINITY, unit: "", at: [0.0; 3], what: "the band could not be built" });
        return out;
    }
    let hinge = eye.rig.hinge;
    let middle = |ps: &[V3]| scale(ps.iter().fold([0.0; 3], |s, p| add(s, *p)), 1.0 / ps.len().max(1) as f64);
    let mesh = crate::geometry::Topology::plain(l.triangles.clone(), l.positions.len());
    let crossed: usize = [0.0, 1.0, 2.0, 3.0]
        .iter()
        .map(|k| crate::geometry::crossings(&mesh, &if *k == 0.0 { l.positions.clone() } else { l.turned(hinge, CLIP_TURN_DEG * k / 3.0) }).len())
        .sum();
    if crossed > 0 {
        out.push(Found { kind: Kind::SkinThroughSkin, count: crossed, worst: crossed as f64, unit: "pairs", at: middle(&l.positions), what: "pairs of the band's triangles cut through each other, open or closing" });
    }
    // a fold: a section's point behind the same point of the section before it, along the guide seen from the front
    let centre = |r: &std::ops::Range<usize>| middle(&l.positions[r.clone()]);
    let (mut folds, mut fold_mm, mut fold_at) = (0, 0.0f64, [0.0; 3]);
    for w in l.rings.windows(3) {
        let [a, b, c] = [&w[0], &w[1], &w[2]];
        if a.len() != b.len() || b.len() != c.len() {
            continue;
        }
        let ahead = sub(centre(c), centre(a));
        let ahead = [ahead[0], ahead[1], 0.0];
        let ahead = scale(ahead, 1.0 / dot(ahead, ahead).sqrt().max(1e-12));
        let behind = (0..b.len())
            .map(|j| dot(sub(l.positions[b.start + j], l.positions[a.start + j]), ahead).min(dot(sub(l.positions[c.start + j], l.positions[b.start + j]), ahead)))
            .fold(f64::MAX, f64::min);
        if behind <= 0.0 {
            folds += 1;
            if -behind >= fold_mm {
                (fold_mm, fold_at) = (-behind, centre(b));
            }
        }
    }
    if folds > 0 {
        out.push(Found { kind: Kind::Folding, count: folds, worst: fold_mm, unit: "mm", at: fold_at, what: "sections of the band run back behind the section before them" });
    }
    let r = eye.eye.radii;
    let span = [eye.edge.points[0][0], eye.edge.points.last().expect("an edge")[0]];
    let mean = (r[0] + r[1] + r[2]) / 3.0;
    let (mut in_ball, mut ball_mm, mut ball_at) = (0, 0.0f64, [0.0; 3]);
    for k in 0..=12 {
        let ps = if k == 0 { l.positions.clone() } else { l.turned(hinge, CLIP_TURN_DEG * k as f64 / 12.0) };
        for p in ps.iter().filter(|p| p[0] > span[0] && p[0] < span[1]) {
            let v = ((p[0] / r[0]).powi(2) + (p[1] / r[1]).powi(2) + (p[2] / r[2]).powi(2)).sqrt();
            if v < 1.0 - 1e-3 {
                in_ball += 1;
                if (1.0 - v) * mean >= ball_mm {
                    (ball_mm, ball_at) = ((1.0 - v) * mean, *p);
                }
            }
        }
    }
    if in_ball > 0 {
        out.push(Found { kind: Kind::PartThrough, count: in_ball, worst: ball_mm, unit: "mm", at: ball_at, what: "points of the band lie inside the eyeball between the eye's corners, open or closing" });
    }
    let closed = l.turned(hinge, CLIP_TURN_DEG);
    let (mut through, mut through_mm, mut through_at) = (0, 0.0f64, [0.0; 3]);
    for (f, ps) in eye.fronts.iter().zip([&l.positions, &closed]) {
        for p in ps {
            if let Some(z) = f.at(*p)
                && z - p[2] > THROUGH
            {
                through += 1;
                if z - p[2] >= through_mm {
                    (through_mm, through_at) = (z - p[2], *p);
                }
            }
        }
    }
    if through > 0 {
        out.push(Found { kind: Kind::PartThrough, count: through, worst: through_mm, unit: "mm", at: through_at, what: "points of the band lie behind a second layer of skin, open or closed" });
    }
    out
}

struct LashBand;

impl Detection for LashBand {
    fn name(&self) -> &'static str {
        "lash band"
    }
    fn feature(&self) -> Option<&'static str> {
        Some("mh_eyes")
    }
    fn kinds(&self) -> &'static [Kind] {
        &[Kind::SkinThroughSkin, Kind::Folding, Kind::PartThrough]
    }
    fn rule(&self) -> &'static str {
        "Reading 152's check of each lash band: any pair of its triangles cutting through each other, open or at a third, two thirds or all of the closing turn; any section running back behind the one before it; any point inside the eyeball between the eye's corners at 13 steps of the closing turn; or any point more than 0.2 mm behind a second layer of skin, open or closed."
    }
    fn find(&self, base: &Base, head: &Head, against: &Head) -> Vec<Fault> {
        each_eye(self.name(), base, head, against, |e| {
            let mut out = Vec::new();
            let Some(eye) = eye_built(base, head, e) else { return out };
            let Some(l) = &eye.lash else { return out };
            for f in check(eye, l) {
                out.push(Fault {
                    detection: self.name(),
                    kind: f.kind,
                    pose: 0,
                    size: f.worst,
                    unit: f.unit,
                    at: back(&base.kit, eye, f.at),
                    what: format!("{}: {} {}", if e == 0 { "left eye" } else { "right eye" }, f.count, f.what),
                    place: "",
                    marks: Vec::new(),
                });
            }
            out
        })
    }
    fn broken(&self, base: &Base) -> (Head, &'static str) {
        let mut head = base.head(&base.neutral.values);
        head.eye_plant = Some(|e, _, _, lash| {
            // the left band's middle section moved 3 mm in toward the eyeball's centre
            if let (0, Some(l)) = (e, lash.as_mut()) {
                let ring = l.rings[l.rings.len() / 2].clone();
                for v in ring {
                    let p = l.positions[v];
                    l.positions[v] = add(p, scale(p, -3.0 / norm(p).max(1e-9)));
                }
            }
        });
        (head, "the middle section of the left lash band moved 3 mm in toward the eyeball's centre")
    }
}

// The eyeball through the lids.

/// How far in front of the skin a point of the eyeball may lie, seen from the front, in mm, and how far round the opening's edge the
/// opening is taken to reach.
const POKE: f64 = 0.2;
const OPENING_EDGE: f64 = 0.3;
/// How far behind a point of the eyeball the skin it came through may lie, in mm. Skin further back, such as the socket seen through
/// the opening near its corners, is not what the eyeball pokes through.
const POKE_FROM: f64 = 3.0;

struct EyeballThrough;

impl EyeballThrough {
    /// The eyeball's points in front of the skin, with the lids open outside the opening and with them closed anywhere: how many,
    /// how far the furthest lies in front, and where.
    fn poking(eye: &Eye) -> [(usize, f64, V3); 2] {
        let mut out = [(0, 0.0f64, [0.0; 3]); 2];
        for (k, front) in eye.fronts.iter().enumerate() {
            for p in &eye.ball_points {
                let inside = k == 0 && eye.edge.opening(p[0]).is_some_and(|(up, down)| p[1] < up + OPENING_EDGE && p[1] > down - OPENING_EDGE);
                if let Some(z) = front.first(*p)
                    && !inside
                    && p[2] - z > POKE
                    && p[2] - z < POKE_FROM
                {
                    out[k].0 += 1;
                    if p[2] - z > out[k].1 {
                        (out[k].1, out[k].2) = (p[2] - z, *p);
                    }
                }
            }
        }
        out
    }
}

impl Detection for EyeballThrough {
    fn name(&self) -> &'static str {
        "eyeball through the lids"
    }
    fn feature(&self) -> Option<&'static str> {
        Some("mh_eyes")
    }
    fn kinds(&self) -> &'static [Kind] {
        &[Kind::PartThrough]
    }
    fn rule(&self) -> &'static str {
        "A point of the eyeball more than 0.2 mm and less than 3 mm in front of the skin seen from the front: with the eyes open, outside the eye opening (and 0.3 mm round its edge); with them closed, anywhere."
    }
    fn find(&self, base: &Base, head: &Head, against: &Head) -> Vec<Fault> {
        let open = base.poses.iter().position(|p| !p.closed && p.keys.is_none()).unwrap_or(0);
        each_eye(self.name(), base, head, against, |e| {
            let mut out = Vec::new();
            let Some(eye) = eye_built(base, head, e) else { return out };
            let had = if head.values == against.values {
                [(0, 0.0, [0.0; 3]); 2]
            } else {
                *against.eye_memo.poking[e].get_or_init(|| eye_built(base, against, e).map_or([(0, 0.0, [0.0; 3]); 2], Self::poking))
            };
            for (k, (n, worst, at)) in Self::poking(eye).into_iter().enumerate() {
                if n > 0 && had[k].0 == 0 {
                    out.push(Fault {
                        detection: self.name(),
                        kind: Kind::PartThrough,
                        pose: if k == 0 { open } else { closed_pose(base) },
                        size: worst,
                        unit: "mm",
                        at: back(&base.kit, eye, at),
                        what: format!(
                            "{} points of the {} eyeball lie in front of the {} lids' skin, the furthest {worst:.2} mm",
                            n,
                            if e == 0 { "left" } else { "right" },
                            if k == 0 { "open" } else { "closed" }
                        ),
                        place: "",
                    marks: Vec::new(),
                    });
                }
            }
            out
        })
    }
    fn broken(&self, base: &Base) -> (Head, &'static str) {
        let mut head = base.head(&base.neutral.values);
        for q in &mut head.built.eyes[..base.kit.first_eye] {
            q[1] += 0.004;
        }
        (head, "the left eyeball moved 4 mm forward")
    }
}
