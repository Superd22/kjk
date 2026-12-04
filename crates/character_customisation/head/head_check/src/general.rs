//! The general detections: each reads the whole skin, or the eyeballs against the skin, of a head in each pose against the base in
//! the same pose.

use crate::geometry::{V3, add, angle, area_normal, crossings, crossings_of_moved, norm, scale, sub, unit};
use crate::{Base, Detection, Fault, Head, Kind, Part};
use std::collections::HashSet;

/// Two neighbouring triangles are folded when their normals stand more than `FOLD` degrees apart, where they stood less than
/// `FOLD_WAS` apart on the base: the skin has turned back on itself.
const FOLD: f64 = 120.0;
const FOLD_WAS: f64 = 60.0;
/// A crease: neighbours more than `CREASE` degrees apart, at least `CREASE_MORE` degrees sharper than on the base.
const CREASE: f64 = 60.0;
const CREASE_MORE: f64 = 40.0;
/// A spike: a vertex that stands at least `SPIKE` mm further out of the mean of its neighbours than on the base, and at least
/// `SPIKE_TIMES` as far. A part that only grows, such as an ear, stands its curls out further in mm, but not twice as far.
const SPIKE: f64 = 1.0;
const SPIKE_TIMES: f64 = 2.0;
/// An edge torn or stretched: longer than `STRETCH` times its length on the base. Skin squeezed together is a fold or a crease.
const STRETCH: f64 = 3.0;
/// Skin through skin: at least this many pairs of triangles that cut through each other, neither within `KEPT` triangles of a pair
/// that does on the base. A shape change moves the base's own crossings by a triangle or two, and they are the base's.
const CROSSINGS: usize = 1;
const KEPT: usize = 3;
/// A triangle with no corner more than this far from where it is on the base in the same pose, in mm, keeps the base's crossings:
/// only pairs with a triangle that moved further are tested.
const STILL: f64 = 0.05;

pub fn detections() -> Vec<Box<dyn Detection>> {
    vec![Box::new(Folds), Box::new(SkinCrossings), Box::new(Stretch), Box::new(Spikes)]
}

fn normals(base: &Base, pts: &[V3]) -> Vec<V3> {
    (0..base.skin.triangles.len() as u32).map(|t| area_normal(&base.skin.tri(t, pts))).collect()
}

/// The middle of the densest cluster of the triangles `tris`: the one with the most others within 3 mm, with them.
fn centre(base: &Base, pts: &[V3], tris: &[u32]) -> V3 {
    let mid = |t: u32| base.skin.tri(t, pts).iter().fold([0.0; 3], |a, p| add(a, scale(*p, 1.0 / 3.0)));
    let mids: Vec<V3> = tris.iter().map(|&t| mid(t)).collect();
    let near = |c: V3| mids.iter().copied().filter(move |m| norm(sub(*m, c)) < 3.0);
    let Some(&best) = mids.iter().max_by_key(|&&c| near(c).count()) else { return [0.0; 3] };
    let (sum, n) = near(best).fold(([0.0; 3], 0.0), |(s, n), m| (add(s, m), n + 1.0));
    scale(sum, 1.0 / n)
}

/// Each vertex's normal on the skin, from the triangles round its place.
fn vertex_normals(base: &Base, pts: &[V3]) -> Vec<V3> {
    let mut sum = vec![[0.0; 3]; base.skin.first.len()];
    for (t, tri) in base.skin.triangles.iter().enumerate() {
        let n = area_normal(&base.skin.tri(t as u32, pts));
        for v in tri {
            let g = base.skin.group[*v as usize] as usize;
            sum[g] = add(sum[g], n);
        }
    }
    base.skin.group.iter().map(|&g| unit(sum[g as usize])).collect()
}

/// The skin vertex where a fault is planted: on the left cheek, 22 mm below the left eyeball's centre and 6 mm toward the nose.
fn cheek(base: &Base, head: &Head) -> usize {
    let eyes = &head.poses[0].eyes[..base.kit.first_eye];
    let c = scale(eyes.iter().fold([0.0; 3], |s, p| add(s, *p)), 1.0 / eyes.len() as f64);
    let target = [c[0] - 6.0 * c[0].signum(), c[1] + 20.0, c[2] - 22.0];
    let normals = vertex_normals(base, &head.poses[0].skin);
    (0..head.poses[0].skin.len())
        .filter(|&v| normals[v][1] > 0.5)
        .min_by(|&a, &b| norm(sub(head.poses[0].skin[a], target)).total_cmp(&norm(sub(head.poses[0].skin[b], target))))
        .expect("a skin vertex")
}

/// Every copy of vertex `v`'s place on the skin moved by `by`, in every pose.
fn plant(base: &Base, head: &mut Head, v: usize, by: impl Fn(&[V3], usize) -> V3) {
    let g = base.skin.group[v];
    for p in &mut head.poses {
        let d = by(&p.skin, v);
        for (w, &h) in base.skin.group.iter().enumerate() {
            if h == g {
                p.skin[w] = add(p.skin[w], d);
            }
        }
    }
}

/// The triangles `from` and those within `rings` steps of neighbours of them.
fn grown(base: &Base, from: HashSet<u32>, rings: usize) -> HashSet<u32> {
    let mut next: Vec<Vec<u32>> = vec![Vec::new(); base.skin.triangles.len()];
    for &(s, t) in &base.skin.neighbours {
        next[s as usize].push(t);
        next[t as usize].push(s);
    }
    let mut all = from.clone();
    let mut edge: Vec<u32> = from.into_iter().collect();
    for _ in 0..rings {
        edge = edge.iter().flat_map(|&t| next[t as usize].iter().copied()).filter(|t| all.insert(*t)).collect();
    }
    all
}

struct Folds;

impl Detection for Folds {
    fn name(&self) -> &'static str {
        "folds"
    }
    fn feature(&self) -> Option<&'static str> {
        None
    }
    fn kinds(&self) -> &'static [Kind] {
        &[Kind::Folding]
    }
    fn rule(&self) -> &'static str {
        "Two neighbouring triangles of skin whose faces stand more than 120 degrees apart, where they stood less than 60 degrees apart on the base in the same pose."
    }
    fn find(&self, base: &Base, head: &Head, against: &Head) -> Vec<Fault> {
        let mut out = Vec::new();
        for (p, (now, was)) in head.poses.iter().zip(&against.poses).enumerate() {
            let (n, m) = (normals(base, &now.skin), normals(base, &was.skin));
            let mut marks = Vec::new();
            let mut worst = 0.0f64;
            for &(s, t) in &base.skin.neighbours {
                let a = angle(n[s as usize], n[t as usize]);
                if a > FOLD && angle(m[s as usize], m[t as usize]) < FOLD_WAS {
                    marks.extend([s, t]);
                    worst = worst.max(a);
                }
            }
            if !marks.is_empty() {
                let area: f64 = marks.iter().map(|&t| norm(area_normal(&base.skin.tri(t, &now.skin))) / 2.0).sum();
                out.push(Fault {
                    detection: self.name(),
                    kind: Kind::Folding,
                    pose: p,
                    size: worst,
                    unit: "degrees",
                    at: centre(base, &now.skin, &marks),
                    what: format!("{} pairs of neighbouring triangles folded, {area:.2} mm2 of skin, the worst {worst:.0} degrees apart", marks.len() / 2),
                    place: "",
                    marks: vec![(Part::Skin, marks)],
                });
            }
        }
        out
    }
    fn broken(&self, base: &Base) -> (Head, &'static str) {
        let mut head = base.head(&base.neutral.values);
        let v = cheek(base, &head);
        // slid 4 mm along the skin, past its neighbours, so that the triangles behind it turn over
        let normals = vertex_normals(base, &head.poses[0].skin);
        let along = unit(sub([0.0, 0.0, 1.0], scale(normals[v], normals[v][2])));
        plant(base, &mut head, v, |_, _| scale(along, 4.0));
        (head, "one cheek vertex slid 4 mm upward along the skin, past its neighbours")
    }
}

struct SkinCrossings;

impl Detection for SkinCrossings {
    fn name(&self) -> &'static str {
        "skin crossings"
    }
    fn feature(&self) -> Option<&'static str> {
        None
    }
    fn kinds(&self) -> &'static [Kind] {
        &[Kind::SkinThroughSkin]
    }
    fn rule(&self) -> &'static str {
        "Pairs of skin triangles that cut through each other, neither of them within 3 triangles of a pair that does on the base in the same pose."
    }
    fn find(&self, base: &Base, head: &Head, against: &Head) -> Vec<Fault> {
        let was = against.skin_crossings(base);
        let mut out = Vec::new();
        for (p, d) in was.iter().enumerate() {
            let (now, then) = (&head.poses[p].skin, &against.poses[p].skin);
            let moved: Vec<bool> = base.skin.triangles.iter().map(|t| t.iter().any(|&v| norm(sub(now[v as usize], then[v as usize])) > STILL)).collect();
            if !moved.contains(&true) {
                continue;
            }
            let c = crossings_of_moved(&base.skin, now, &moved);
            let kept = grown(base, d.iter().flat_map(|&(s, t)| [s, t]).collect(), KEPT);
            let mut new: Vec<(u32, u32)> = c.iter().copied().filter(|(s, t)| !kept.contains(s) && !kept.contains(t)).collect();
            new.sort_unstable();
            if new.len() >= CROSSINGS {
                let marks: Vec<u32> = new.iter().flat_map(|&(s, t)| [s, t]).collect();
                out.push(Fault {
                    detection: self.name(),
                    kind: Kind::SkinThroughSkin,
                    pose: p,
                    size: new.len() as f64,
                    unit: "pairs",
                    at: centre(base, &head.poses[p].skin, &marks),
                    what: format!("{} pairs of skin triangles cut through each other", new.len()),
                    place: "",
                    marks: vec![(Part::Skin, marks)],
                });
            }
        }
        out
    }
    fn broken(&self, base: &Base) -> (Head, &'static str) {
        let mut head = base.head(&base.neutral.values);
        let poser = crate::pose::Poser::new(&base.kit);
        for (p, pose) in base.poses.iter().enumerate().filter(|(_, p)| p.closed) {
            head.poses[p] = poser.pose_turned(&head.built, pose, head_live::skin_lids::CLIP_TURN_DEG + 30.0);
        }
        (head, "the closed upper lids turned 30 degrees past shut, down through the lower lids")
    }
}

struct Stretch;

impl Detection for Stretch {
    fn name(&self) -> &'static str {
        "stretched edges"
    }
    fn feature(&self) -> Option<&'static str> {
        None
    }
    fn kinds(&self) -> &'static [Kind] {
        &[Kind::Tearing]
    }
    fn rule(&self) -> &'static str {
        "An edge of the skin more than 3 times as long as on the base in the same pose."
    }
    fn find(&self, base: &Base, head: &Head, against: &Head) -> Vec<Fault> {
        let mut out = Vec::new();
        for (p, (now, was)) in head.poses.iter().zip(&against.poses).enumerate() {
            let mut worst = (1.0f64, None);
            let mut marks = Vec::new();
            for &[a, b] in &base.skin.edges {
                let (a, b) = (a as usize, b as usize);
                let rest = norm(sub(was.skin[a], was.skin[b]));
                if rest < 0.05 {
                    continue;
                }
                let r = norm(sub(now.skin[a], now.skin[b])) / rest;
                if r > STRETCH {
                    marks.push((a, b));
                    if r > worst.0 {
                        worst = (r, Some(r));
                    }
                }
            }
            if let Some(r) = worst.1 {
                let tris: Vec<u32> = (0..base.skin.triangles.len() as u32)
                    .filter(|&t| {
                        let g = base.skin.triangles[t as usize].map(|v| base.skin.group[v as usize]);
                        marks.iter().any(|&(a, b)| g.contains(&base.skin.group[a]) && g.contains(&base.skin.group[b]))
                    })
                    .collect();
                out.push(Fault {
                    detection: self.name(),
                    kind: Kind::Tearing,
                    pose: p,
                    size: r,
                    unit: "times the base's length",
                    at: centre(base, &now.skin, &tris),
                    what: format!("{} edges stretched, the worst to {r:.2} times its length on the base", marks.len()),
                    place: "",
                    marks: vec![(Part::Skin, tris)],
                });
            }
        }
        out
    }
    fn broken(&self, base: &Base) -> (Head, &'static str) {
        let mut head = base.head(&base.neutral.values);
        let v = cheek(base, &head);
        let normals = vertex_normals(base, &head.poses[0].skin);
        let n = normals[v];
        plant(base, &mut head, v, |_, _| scale(n, 8.0));
        (head, "one cheek vertex pulled 8 mm out of the face")
    }
}

struct Spikes;

impl Detection for Spikes {
    fn name(&self) -> &'static str {
        "spikes and creases"
    }
    fn feature(&self) -> Option<&'static str> {
        None
    }
    fn kinds(&self) -> &'static [Kind] {
        &[Kind::SpikeOrCrease]
    }
    fn rule(&self) -> &'static str {
        "A vertex that stands at least 1 mm further out of the mean of its neighbours than on the base in the same pose, and at least twice as far (a spike), or two neighbouring triangles more than 60 degrees apart and at least 40 degrees sharper than on the base (a crease)."
    }
    fn find(&self, base: &Base, head: &Head, against: &Head) -> Vec<Fault> {
        let mut out = Vec::new();
        let off = |pts: &[V3], g: usize| -> f64 {
            let around = &base.skin.around[g];
            let mean = scale(around.iter().fold([0.0; 3], |s, &w| add(s, pts[w as usize])), 1.0 / around.len().max(1) as f64);
            norm(sub(pts[base.skin.first[g] as usize], mean))
        };
        for (p, (now, was)) in head.poses.iter().zip(&against.poses).enumerate() {
            let (n, m) = (normals(base, &now.skin), normals(base, &was.skin));
            let mut creased = Vec::new();
            let mut worst_crease = 0.0f64;
            for &(s, t) in &base.skin.neighbours {
                let a = angle(n[s as usize], n[t as usize]);
                if a > CREASE && a <= FOLD {
                    let w = angle(m[s as usize], m[t as usize]);
                    if a - w > CREASE_MORE {
                        creased.extend([s, t]);
                        worst_crease = worst_crease.max(a);
                    }
                }
            }
            let mut spiked = HashSet::new();
            let mut worst_spike = 0.0f64;
            for g in 0..base.skin.first.len() {
                if base.skin.first[g] == u32::MAX || base.skin.around[g].len() < 3 {
                    continue;
                }
                let (now_off, was_off) = (off(&now.skin, g), off(&was.skin, g));
                let more = now_off - was_off;
                if more > SPIKE && now_off > SPIKE_TIMES * was_off {
                    spiked.insert(g as u32);
                    worst_spike = worst_spike.max(more);
                }
            }
            let spike_tris: Vec<u32> = (0..base.skin.triangles.len() as u32)
                .filter(|&t| base.skin.triangles[t as usize].iter().any(|v| spiked.contains(&base.skin.group[*v as usize])))
                .collect();
            if !spike_tris.is_empty() {
                out.push(Fault {
                    detection: self.name(),
                    kind: Kind::SpikeOrCrease,
                    pose: p,
                    size: worst_spike,
                    unit: "mm out of its neighbours",
                    at: centre(base, &now.skin, &spike_tris),
                    what: format!("{} vertices stand out of their neighbours as spikes, the worst {worst_spike:.2} mm more than on the base", spiked.len()),
                    place: "",
                    marks: vec![(Part::Skin, spike_tris)],
                });
            }
            if !creased.is_empty() {
                out.push(Fault {
                    detection: self.name(),
                    kind: Kind::SpikeOrCrease,
                    pose: p,
                    size: worst_crease,
                    unit: "degrees",
                    at: centre(base, &now.skin, &creased),
                    what: format!("{} pairs of neighbouring triangles creased, the sharpest {worst_crease:.0} degrees apart", creased.len() / 2),
                    place: "",
                    marks: vec![(Part::Skin, creased)],
                });
            }
        }
        out
    }
    fn broken(&self, base: &Base) -> (Head, &'static str) {
        let mut head = base.head(&base.neutral.values);
        let v = cheek(base, &head);
        let normals = vertex_normals(base, &head.poses[0].skin);
        let n = normals[v];
        plant(base, &mut head, v, |_, _| scale(n, 2.5));
        (head, "one cheek vertex pulled 2.5 mm out of the face")
    }
}

impl Head {
    /// The pairs of skin triangles that cut through each other, per pose.
    pub fn skin_crossings(&self, base: &Base) -> &Vec<HashSet<(u32, u32)>> {
        self.memo.skin.get_or_init(|| self.poses.iter().map(|p| crossings(&base.skin, &p.skin)).collect())
    }

}

/// What the general detections compute once per head and share.
#[derive(Default)]
pub struct Memo {
    skin: std::sync::OnceLock<Vec<HashSet<(u32, u32)>>>,
}
