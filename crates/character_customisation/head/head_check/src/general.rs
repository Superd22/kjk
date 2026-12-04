//! The general detections: each reads the whole skin, or the eyeballs against the skin, of a head in each pose against the base in
//! the same pose.

use crate::geometry::{V3, add, angle, area_normal, crossings, crossings_of_moved, dot, norm, scale, sub, unit};
use crate::{Base, Detection, Fault, Head, Kind, Part};
use std::collections::HashSet;

/// Two neighbouring triangles are folded when their normals stand more than `FOLD` degrees apart, where they stood less than
/// `FOLD_WAS` apart on the base: the skin has turned back on itself.
const FOLD: f64 = 120.0;
const FOLD_WAS: f64 = 60.0;
/// A crease: neighbours more than `CREASE` degrees apart, at least `CREASE_MORE` degrees sharper than on the base.
const CREASE: f64 = 60.0;
const CREASE_MORE: f64 = 40.0;
/// A spike: a vertex that moves at least `SPIKE` mm further out of the skin, along its normal, than the mean of its neighbours does
/// (`bumps`). A smooth change of shape, however large, moves a vertex with its neighbours. On 2026-12-04 David read a point 1.4 mm high
/// on the ear's rim as too small to be a fault, and one large triangle of the skull, a cheek or the neck standing 2 mm out of the mean
/// of its neighbours, as a whole slid along the skin, as no fault at all.
const SPIKE: f64 = 2.0;
/// An edge torn or stretched: longer than `STRETCH` times its length on the base, where its two triangles also bend `STRETCH_BEND`
/// degrees more than on the base. Skin squeezed together is a fold or a crease. On 2026-12-04 David read edges stretched 3 to 5 times
/// on the nose, the upper lip, the chin and the ears as no fault while the skin stayed smooth, bending at most 21 degrees more there.
const STRETCH: f64 = 3.0;
const STRETCH_BEND: f64 = 30.0;
/// Skin through skin: at least this many pairs of triangles that cut through each other, neither within `KEPT` triangles of a pair
/// that does on the base. A shape change moves the base's own crossings by a triangle or two, and they are the base's.
const CROSSINGS: usize = 1;
const KEPT: usize = 3;
/// A triangle with no corner more than this far from where it is on the base in the same pose, in mm, keeps the base's crossings:
/// only pairs with a triangle that moved further are tested.
const STILL: f64 = 0.05;

/// A fault counts only when at least this much of its skin shows, in mm², from one of `VIEWS`: no other skin, eyeball or lash hides
/// it. On 2026-12-04 David read folds of 2.3 mm² in the eye's margin, crossings along the line where the lips meet, a point 1.4 mm
/// high on the ear's rim, and creases and folds of a couple of triangles with 3 to 5 mm² showing as too small to be faults: none shows
/// on the whole face. He read a flap of skin cutting through the neck, with 29 mm² showing, as a fault.
const SHOWN: f64 = 20.0;
/// A fault counts only when one of its spots goes at least this far wrong, in mm, in its detection's own way (`Spot::mm`).
const DEEP: f64 = 2.0;
/// Spots of a detection closer than this, in mm, are one fault.
const LINK: f64 = 4.0;
/// The size of the pixels that measure what shows, in mm.
const SHOWN_PX: f64 = 0.1;
/// The directions a fault is looked at from, in degrees round the head from the front: the front, both three quarter views and both
/// sides, as the game's cameras see a head.
const VIEWS: [f64; 5] = [0.0, 45.0, -45.0, 90.0, -90.0];

pub fn detections() -> Vec<Box<dyn Detection>> {
    vec![Box::new(Folds), Box::new(SkinCrossings), Box::new(Stretch), Box::new(Spikes), Box::new(Crumples), Box::new(Lumps)]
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

/// One spot a detection found: its triangles, how bad it is in the detection's own measure, and how far the skin goes wrong there in
/// mm (how far it turns back over itself, goes through other skin, stretches or stands out) when that is cheap to know at once. A
/// detection whose spots leave `mm` at NaN measures it in `faults_of`, only as far as needed.
struct Spot {
    tris: Vec<u32>,
    value: f64,
    mm: f64,
}

/// How far the skin turns back over itself at two folded neighbours, in mm: the height, across their shared edge, of the one of the
/// two that turned further from where it faced on the base (`was`).
fn fold_mm(base: &Base, (pts, was): (&[V3], &[V3]), s: u32, t: u32) -> f64 {
    let turned = |x: u32| angle(area_normal(&base.skin.tri(x, pts)), area_normal(&base.skin.tri(x, was)));
    let (over, other) = if turned(s) >= turned(t) { (s, t) } else { (t, s) };
    let tri = base.skin.tri(over, pts);
    let g = base.skin.triangles[over as usize].map(|v| base.skin.group[v as usize]);
    let h = base.skin.triangles[other as usize].map(|v| base.skin.group[v as usize]);
    let Some(k) = (0..3).find(|&k| !h.contains(&g[k])) else { return 0.0 };
    let (p, q, r) = (tri[k], tri[(k + 1) % 3], tri[(k + 2) % 3]);
    norm(crate::geometry::cross(sub(q, p), sub(r, p))) / norm(sub(r, q)).max(1e-9)
}

/// How many rings of vertices round a crossing are read for its depth. `ring_groups` takes them from `Base::crumple_rings`, so it
/// must be `CRUMPLE_RINGS`.
const THROUGH_RINGS: usize = 3;
const _: () = assert!(THROUGH_RINGS == CRUMPLE_RINGS);

/// The groups within `THROUGH_RINGS` rings of the vertices of triangle `t`, sorted.
fn ring_groups(base: &Base, t: u32) -> Vec<u32> {
    let mut out: Vec<u32> = base.skin.triangles[t as usize].iter().flat_map(|&v| base.crumple_rings[base.skin.group[v as usize] as usize].iter().copied()).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// How near the other sheet a vertex must lie on the base to be measured against it, in mm.
const THROUGH_NEAR: f64 = 3.0;

/// A triangle of a sheet on the base, ready to have points projected onto it.
struct Plane {
    tri: u32,
    corner: V3,
    normal: V3,
    e1: V3,
    e2: V3,
    d11: f64,
    d12: f64,
    d22: f64,
    den: f64,
    /// Its corners' middle, and the furthest corner's distance from it.
    mid: V3,
    reach: f64,
}

impl Plane {
    fn new(tri: u32, t: [V3; 3]) -> Plane {
        let (e1, e2) = (sub(t[1], t[0]), sub(t[2], t[0]));
        let (d11, d12, d22) = (dot(e1, e1), dot(e1, e2), dot(e2, e2));
        let mid = scale(add(add(t[0], t[1]), t[2]), 1.0 / 3.0);
        let reach = t.iter().map(|p| norm(sub(*p, mid))).fold(0.0, f64::max);
        Plane { tri, corner: t[0], normal: unit(area_normal(&t)), e1, e2, d11, d12, d22, den: d11 * d22 - d12 * d12, mid, reach }
    }

    /// The signed distance of `p` from the plane, when `p` lies right over or under the triangle.
    fn side(&self, p: V3) -> Option<f64> {
        let d = dot(sub(p, self.corner), self.normal);
        let q = sub(p, scale(self.normal, d));
        let w = sub(q, self.corner);
        let (w1, w2) = (dot(w, self.e1), dot(w, self.e2));
        if self.den.abs() < 1e-12 {
            return None;
        }
        let (u, v) = ((self.d22 * w1 - self.d12 * w2) / self.den, (self.d11 * w2 - self.d12 * w1) / self.den);
        (u >= 0.0 && v >= 0.0 && u + v <= 1.0).then_some(d)
    }
}

/// How deep two crossing triangles' skin has gone through each other since the base, in mm. Each sheet is the skin within
/// `THROUGH_RINGS` rings of its triangle. Each vertex of one sheet is paired with the other sheet's triangle right under or over it on
/// the base, within `THROUGH_NEAR` mm. Where the vertex now lies on the other side of that triangle's plane than on the base, it has
/// gone through by its distance from it. Skin that sits against other skin on the base, as the lips do, goes through only by what
/// it has moved since.
fn through_mm(base: &Base, (pts, was): (&[V3], &[V3]), s: u32, t: u32) -> f64 {
    let (gs, gt) = (ring_groups(base, s), ring_groups(base, t));
    let sheet = |groups: &[u32]| -> Vec<Plane> {
        let mut tris: Vec<u32> = groups
            .iter()
            .flat_map(|&g| base.skin.tris_of[g as usize].iter().copied())
            .filter(|&x| base.skin.triangles[x as usize].iter().all(|v| groups.binary_search(&base.skin.group[*v as usize]).is_ok()))
            .collect();
        tris.sort_unstable();
        tris.dedup();
        tris.into_iter().map(|x| Plane::new(x, base.skin.tri(x, was))).collect()
    };
    let through = |vertices: &[u32], others: &[u32], surface: &[Plane]| {
        let mut deepest = 0.0f64;
        for g in vertices.iter().filter(|g| others.binary_search(g).is_err()) {
            let v = base.skin.first[*g as usize] as usize;
            // a triangle further than `THROUGH_NEAR` from the vertex everywhere cannot pair with it
            let paired = surface
                .iter()
                .filter(|x| norm(sub(was[v], x.mid)) - x.reach < THROUGH_NEAR)
                .filter_map(|x| x.side(was[v]).filter(|d| d.abs() < THROUGH_NEAR).map(|d| (x.tri, d)))
                .min_by(|a, b| a.1.abs().total_cmp(&b.1.abs()));
            if let Some((x, d_was)) = paired {
                let tri = base.skin.tri(x, pts);
                let d_now = dot(sub(pts[v], tri[0]), unit(area_normal(&tri)));
                if d_now * d_was < 0.0 {
                    deepest = deepest.max(d_now.abs());
                }
            }
        }
        deepest
    };
    through(&gs, &gt, &sheet(&gt)).max(through(&gt, &gs, &sheet(&gs)))
}

/// The spots grouped into faults: spots whose middles lie within `LINK` mm of each other, directly or through others, are one.
fn group(base: &Base, pts: &[V3], spots: Vec<Spot>) -> Vec<Vec<Spot>> {
    let mid = |s: &Spot| {
        let sum = s.tris.iter().fold([0.0; 3], |a, &t| add(a, base.skin.tri(t, pts).iter().fold([0.0; 3], |b, p| add(b, scale(*p, 1.0 / 3.0)))));
        scale(sum, 1.0 / s.tris.len().max(1) as f64)
    };
    let mids: Vec<V3> = spots.iter().map(mid).collect();
    let mut parent: Vec<usize> = (0..spots.len()).collect();
    fn root(parent: &mut [usize], i: usize) -> usize {
        let mut i = i;
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let cell = |p: V3| p.map(|x| (x / LINK).floor() as i64);
    let mut cells: std::collections::HashMap<[i64; 3], Vec<usize>> = std::collections::HashMap::new();
    for (i, m) in mids.iter().enumerate() {
        cells.entry(cell(*m)).or_default().push(i);
    }
    for (i, m) in mids.iter().enumerate() {
        let c = cell(*m);
        for d in 0..27 {
            let key = [c[0] + d % 3 - 1, c[1] + (d / 3) % 3 - 1, c[2] + d / 9 - 1];
            for &j in cells.get(&key).into_iter().flatten() {
                if j > i && norm(sub(mids[j], *m)) < LINK {
                    let (a, b) = (root(&mut parent, i), root(&mut parent, j));
                    parent[a] = b;
                }
            }
        }
    }
    let mut groups: std::collections::BTreeMap<usize, Vec<Spot>> = std::collections::BTreeMap::new();
    for (i, s) in spots.into_iter().enumerate() {
        let r = root(&mut parent, i);
        groups.entry(r).or_default().push(s);
    }
    groups.into_values().collect()
}

/// How much of the skin triangles `tris` shows from one of the directions `VIEWS`, in mm², when it is at least `floor` from one of
/// them. The views are drawn from the one where the triangles' own area seen from it, grown by a pixel all round, is the largest, and
/// the first that reaches the floor gives the area. A view whose own area cannot reach the floor is not drawn, so that most small
/// faults are turned away without drawing anything.
fn shown(base: &Base, head: &Head, pose: usize, tris: &[u32], floor: f64) -> Option<f64> {
    let skin = &head.poses[pose].skin;
    let most = |yaw: f64| {
        let (sin, cos) = f64::to_radians(yaw).sin_cos();
        let flat = |p: V3| [cos * p[0] - sin * p[1], p[2]];
        tris.iter()
            .map(|&t| {
                let [a, b, c] = base.skin.tri(t, skin).map(flat);
                let area = ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs() / 2.0;
                let rim = [(a, b), (b, c), (c, a)].iter().map(|(p, q)| (q[0] - p[0]).hypot(q[1] - p[1])).sum::<f64>();
                area + rim * SHOWN_PX + std::f64::consts::PI * SHOWN_PX * SHOWN_PX
            })
            .sum::<f64>()
    };
    let mut views: Vec<(f64, f64)> = VIEWS.iter().map(|&yaw| (most(yaw), yaw)).collect();
    views.sort_by(|a, b| b.0.total_cmp(&a.0));
    views.into_iter().take_while(|v| v.0 >= floor).map(|(_, yaw)| shown_from(base, head, pose, tris, yaw)).find(|&a| a >= floor)
}

/// How much of the skin triangles `tris` shows from `yaw` degrees round the head from the front, in mm²: the pixels of `SHOWN_PX` mm
/// where one of them is the front-most of the skin, the eyeballs and the lash. Only the tiles of `TILE` pixels that one of `tris`
/// reaches into are drawn, since no other pixel can count.
fn shown_from(base: &Base, head: &Head, pose: usize, tris: &[u32], yaw: f64) -> f64 {
    const TILE: usize = 8;
    let (sin, cos) = yaw.to_radians().sin_cos();
    // across, up, and toward the camera
    let turn = |p: V3| [cos * p[0] - sin * p[1], p[2], sin * p[0] + cos * p[1]];
    let posed = &head.poses[pose];
    let ours: HashSet<u32> = tris.iter().copied().collect();
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for &t in tris {
        for p in base.skin.tri(t, &posed.skin).map(turn) {
            for (k, x) in [p[0], p[1]].into_iter().enumerate() {
                lo[k] = lo[k].min(x - 1.0);
                hi[k] = hi[k].max(x + 1.0);
            }
        }
    }
    let size = [0, 1].map(|k| (((hi[k] - lo[k]) / SHOWN_PX).ceil() as usize).min(2000));
    let tiles = [0, 1].map(|k| size[k].div_ceil(TILE));
    let pixels = |t: &[V3; 3]| -> Option<([V3; 3], [usize; 4])> {
        let q = t.map(|p| [(p[0] - lo[0]) / SHOWN_PX, (p[1] - lo[1]) / SHOWN_PX, p[2]]);
        let x0 = q.iter().map(|p| p[0]).fold(f64::MAX, f64::min).ceil().max(0.0);
        let x1 = q.iter().map(|p| p[0]).fold(f64::MIN, f64::max).floor().min(size[0] as f64 - 1.0);
        let y0 = q.iter().map(|p| p[1]).fold(f64::MAX, f64::min).ceil().max(0.0);
        let y1 = q.iter().map(|p| p[1]).fold(f64::MIN, f64::max).floor().min(size[1] as f64 - 1.0);
        (x0 <= x1 && y0 <= y1).then_some((q, [x0 as usize, x1 as usize, y0 as usize, y1 as usize]))
    };
    let mut open = vec![false; tiles[0] * tiles[1]];
    for &t in tris {
        if let Some((_, [x0, x1, y0, y1])) = pixels(&base.skin.tri(t, &posed.skin).map(turn)) {
            for ty in y0 / TILE..=y1 / TILE {
                for tx in x0 / TILE..=x1 / TILE {
                    open[ty * tiles[0] + tx] = true;
                }
            }
        }
    }
    let mut depth = vec![f64::NEG_INFINITY; size[0] * size[1]];
    let mut mine = vec![false; size[0] * size[1]];
    let mut draw = |t: [V3; 3], is_ours: bool| {
        let Some((q, [x0, x1, y0, y1])) = pixels(&t) else {
            return;
        };
        let [a, b, c] = q;
        let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if den.abs() < 1e-12 {
            return;
        }
        for ty in y0 / TILE..=y1 / TILE {
            for tx in x0 / TILE..=x1 / TILE {
                if !open[ty * tiles[0] + tx] {
                    continue;
                }
                for j in (ty * TILE).max(y0)..=((ty + 1) * TILE - 1).min(y1) {
                    for i in (tx * TILE).max(x0)..=((tx + 1) * TILE - 1).min(x1) {
                        let (x, y) = (i as f64, j as f64);
                        let w0 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
                        let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
                        let w2 = 1.0 - w0 - w1;
                        if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                            continue;
                        }
                        let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                        let k = j * size[0] + i;
                        if z > depth[k] {
                            depth[k] = z;
                            mine[k] = is_ours;
                        }
                    }
                }
            }
        }
    };
    let inside = |t: &[V3; 3]| t.iter().any(|p| p[0] >= lo[0] && p[0] <= hi[0]) && t.iter().any(|p| p[1] >= lo[1] && p[1] <= hi[1]);
    for t in 0..base.skin.triangles.len() as u32 {
        let tri = base.skin.tri(t, &posed.skin).map(turn);
        if inside(&tri) {
            draw(tri, ours.contains(&t));
        }
    }
    for t in 0..base.eyes.triangles.len() as u32 {
        let tri = base.eyes.tri(t, &posed.eyes).map(turn);
        if inside(&tri) {
            draw(tri, false);
        }
    }
    if let Some((band, _, _)) = &head.built.lash
        && band.positions.len() == posed.lash.len()
    {
        for t in band.triangles.as_chunks::<3>().0 {
            let tri = t.map(|i| turn(posed.lash[i as usize]));
            if inside(&tri) {
                draw(tri, false);
            }
        }
    }
    mine.iter().filter(|m| **m).count() as f64 * SHOWN_PX * SHOWN_PX
}

/// The faults of a detection's spots in pose `pose`: each group of spots with a spot going at least `DEEP` mm wrong, whose skin shows
/// over `SHOWN` mm² (`shown`). `what`
/// words a fault from its number of spots and its worst value.
fn faults_of(
    d: &dyn Detection,
    (base, head, pose): (&Base, &Head, usize),
    spots: Vec<Spot>,
    (kind, unit): (Kind, &'static str),
    what: impl Fn(usize, f64) -> String,
    measure: impl Fn(&Spot) -> f64,
) -> Vec<Fault> {
    let mut out = Vec::new();
    for mut g in group(base, &head.poses[pose].skin, spots) {
        // each spot is measured once, and only until one of them goes deep enough
        let Some(deep) = g.iter_mut().position(|s| {
            if s.mm.is_nan() {
                s.mm = measure(s);
            }
            s.mm >= DEEP
        }) else {
            continue;
        };
        let mut tris: Vec<u32> = g.iter().flat_map(|s| s.tris.iter().copied()).collect();
        tris.sort_unstable();
        tris.dedup();
        let Some(area) = shown(base, head, pose, &tris, SHOWN) else {
            continue;
        };
        let deepest = g.iter().map(|s| if s.mm.is_nan() { measure(s) } else { s.mm }).fold(g[deep].mm, f64::max);
        let worst = g.iter().map(|s| s.value).fold(f64::MIN, f64::max);
        out.push(Fault {
            detection: d.name(),
            kind,
            pose,
            size: worst,
            unit,
            at: centre(base, &head.poses[pose].skin, &tris),
            what: format!("{}, going {deepest:.1} mm wrong, {area:.1} mm2 of it showing", what(g.len(), worst)),
            place: "",
            marks: vec![(Part::Skin, tris)],
        });
    }
    out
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
        "Two neighbouring triangles of skin whose faces stand more than 120 degrees apart, where they stood less than 60 degrees apart on the base in the same pose. Folds within 4 mm of each other are one fault, which counts when one of them goes at least 2 mm wrong and at least 20 mm2 of it shows from the front, a three quarter view or a side."
    }
    fn find(&self, base: &Base, head: &Head, against: &Head) -> Vec<Fault> {
        let mut out = Vec::new();
        for (p, (now, was)) in head.poses.iter().zip(&against.poses).enumerate() {
            let (n, m) = (normals(base, &now.skin), normals(base, &was.skin));
            let mut spots = Vec::new();
            for &(s, t) in &base.skin.neighbours {
                let a = angle(n[s as usize], n[t as usize]);
                if a > FOLD && angle(m[s as usize], m[t as usize]) < FOLD_WAS {
                    spots.push(Spot { tris: vec![s, t], value: a, mm: f64::NAN });
                }
            }
            out.extend(faults_of(
                self,
                (base, head, p),
                spots,
                (Kind::Folding, "degrees"),
                |n, worst| format!("{n} pairs of neighbouring triangles folded, the worst {worst:.0} degrees apart"),
                |s| fold_mm(base, (&now.skin, &was.skin), s.tris[0], s.tris[1]),
            ));
        }
        out
    }
    fn broken(&self, base: &Base) -> (Head, &'static str) {
        let mut head = base.head(&base.neutral.values);
        let v = cheek(base, &head);
        // a cheek vertex and its ring of neighbours slid 6 mm along the skin, past the next ring, so that the triangles behind them
        // turn over
        let normals = vertex_normals(base, &head.poses[0].skin);
        let along = unit(sub([0.0, 0.0, 1.0], scale(normals[v], normals[v][2])));
        let ring: Vec<usize> = base.skin.around[base.skin.group[v] as usize].iter().map(|&w| w as usize).collect();
        for w in std::iter::once(v).chain(ring) {
            plant(base, &mut head, w, |_, _| scale(along, 6.0));
        }
        (head, "a cheek vertex and its ring of neighbours slid 6 mm upward along the skin, past the next ring")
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
        "Pairs of skin triangles that cut through each other, neither of them within 3 triangles of a pair that does on the base in the same pose. Pairs within 4 mm of each other are one fault, which counts when one of them goes at least 2 mm wrong and at least 20 mm2 of it shows from the front, a three quarter view or a side."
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
            let spots = new.iter().map(|&(s, t)| Spot { tris: vec![s, t], value: 1.0, mm: f64::NAN }).collect();
            let found = faults_of(
                self,
                (base, head, p),
                spots,
                (Kind::SkinThroughSkin, "pairs"),
                |n, _| format!("{n} pairs of skin triangles cut through each other"),
                |s| through_mm(base, (now, then), s.tris[0], s.tris[1]),
            );
            out.extend(found.into_iter().filter(|f| f.marks[0].1.len() >= 2 * CROSSINGS).map(|mut f| {
                f.size = f.marks[0].1.len() as f64 / 2.0;
                f
            }));
        }
        out
    }
    fn broken(&self, base: &Base) -> (Head, &'static str) {
        let mut head = base.head(&base.neutral.values);
        // the left ear, the kit's ear flap at -X, pushed 12 mm into the side of the head
        let flaps: HashSet<u32> = base.kit.ear_members.iter().flatten().copied().collect();
        let n = base.kit.viewer_map.len();
        let on = |d: usize| {
            if d < n { flaps.contains(&base.kit.viewer_map[d]) } else { base.kit.edges[d - n].iter().all(|&e| flaps.contains(&base.kit.viewer_map[e as usize])) }
        };
        let rest = &head.poses[0].skin;
        let ear: Vec<usize> = (0..rest.len()).filter(|&d| on(d) && rest[d][0] < 0.0).collect();
        for p in &mut head.poses {
            for &v in &ear {
                p.skin[v][0] += 12.0;
            }
        }
        (head, "the left ear pushed 12 mm into the side of the head")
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
        "An edge of the skin, not on the mesh's open edge, more than 3 times as long as on the base in the same pose, where its two triangles bend at least 30 degrees more than on the base. The base itself is not read against its pose with the eyes open, since a pose stretches the skin as the rig means it to. Edges within 4 mm of each other are one fault, which counts when one of them goes at least 2 mm wrong and at least 20 mm2 of it shows from the front, a three quarter view or a side."
    }
    fn find(&self, base: &Base, head: &Head, against: &Head) -> Vec<Fault> {
        let mut out = Vec::new();
        // the base read against itself with the eyes open: a pose stretches the skin as the rig means it to, as the closing lid does
        if std::ptr::eq(against, &base.rest) {
            return out;
        }
        for (p, (now, was)) in head.poses.iter().zip(&against.poses).enumerate() {
            let mut stretched: std::collections::HashMap<(u32, u32), (f64, f64)> = std::collections::HashMap::new();
            for &[a, b] in &base.skin.edges {
                // the mesh's open edge, such as the neck's cut, is not skin anyone sees stretch
                if base.skin.open[base.skin.group[a as usize] as usize] || base.skin.open[base.skin.group[b as usize] as usize] {
                    continue;
                }
                let rest = norm(sub(was.skin[a as usize], was.skin[b as usize]));
                if rest < 0.05 {
                    continue;
                }
                let long = norm(sub(now.skin[a as usize], now.skin[b as usize]));
                if long / rest > STRETCH {
                    let (g, h) = (base.skin.group[a as usize], base.skin.group[b as usize]);
                    stretched.insert((g.min(h), g.max(h)), (long / rest, long - rest));
                }
            }
            if stretched.is_empty() {
                continue;
            }
            let mut tris_of: std::collections::BTreeMap<(u32, u32), Vec<u32>> = std::collections::BTreeMap::new();
            for (t, tri) in base.skin.triangles.iter().enumerate() {
                let g = tri.map(|v| base.skin.group[v as usize]);
                for k in 0..3 {
                    let key = (g[k].min(g[(k + 1) % 3]), g[k].max(g[(k + 1) % 3]));
                    if stretched.contains_key(&key) {
                        tris_of.entry(key).or_default().push(t as u32);
                    }
                }
            }
            let (n, m) = (normals(base, &now.skin), normals(base, &was.skin));
            let bend = |tris: &[u32], nn: &[V3]| if tris.len() == 2 { angle(nn[tris[0] as usize], nn[tris[1] as usize]) } else { 0.0 };
            let spots = tris_of
                .into_iter()
                .filter(|(_, tris)| bend(tris, &n) - bend(tris, &m) > STRETCH_BEND)
                .map(|(key, tris)| Spot { tris, value: stretched[&key].0, mm: stretched[&key].1 })
                .collect();
            out.extend(faults_of(
                self,
                (base, head, p),
                spots,
                (Kind::Tearing, "times the base's length"),
                |n, worst| format!("{n} edges stretched, the worst to {worst:.2} times its length on the base"),
                |s| s.mm,
            ));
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
        "A vertex that moves at least 2 mm further out of the skin than the mean of its neighbours does, from the base in the same pose (a spike), or two neighbouring triangles more than 60 degrees apart and at least 40 degrees sharper than on the base (a crease). Spikes, and creases, within 4 mm of each other are one fault, which counts when one of them goes at least 2 mm wrong and at least 20 mm2 of it shows from the front, a three quarter view or a side."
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
            let mut creases = Vec::new();
            for &(s, t) in &base.skin.neighbours {
                let a = angle(n[s as usize], n[t as usize]);
                if a > CREASE && a <= FOLD && a - angle(m[s as usize], m[t as usize]) > CREASE_MORE {
                    // how far the crease's edge stands out more than on the base
                    let gs = base.skin.triangles[s as usize].map(|v| base.skin.group[v as usize] as usize);
                    let gt = base.skin.triangles[t as usize].map(|v| base.skin.group[v as usize] as usize);
                    let mm = gs.iter().filter(|g| gt.contains(g)).map(|&g| off(&now.skin, g) - off(&was.skin, g)).fold(0.0, f64::max);
                    creases.push(Spot { tris: vec![s, t], value: a, mm });
                }
            }
            let mut spiked: std::collections::BTreeMap<u32, (f64, f64)> = std::collections::BTreeMap::new();
            for (g, (mm, edge)) in bumps(base, &now.skin, &was.skin).into_iter().enumerate() {
                if mm.abs() > SPIKE {
                    spiked.insert(g as u32, (mm.abs(), mm.abs() / edge));
                }
            }
            let mut round: std::collections::BTreeMap<u32, Vec<u32>> = std::collections::BTreeMap::new();
            if !spiked.is_empty() {
                for (t, tri) in base.skin.triangles.iter().enumerate() {
                    for v in tri {
                        let g = base.skin.group[*v as usize];
                        if spiked.contains_key(&g) {
                            round.entry(g).or_default().push(t as u32);
                        }
                    }
                }
            }
            let spikes = round.into_iter().map(|(g, tris)| Spot { tris, value: spiked[&g].1, mm: spiked[&g].0 }).collect();
            out.extend(faults_of(
                self,
                (base, head, p),
                spikes,
                (Kind::SpikeOrCrease, "times its edges' length out of its neighbours"),
                |n, worst| format!("{n} vertices stand out of their neighbours as spikes, the sharpest by {worst:.2} times its edges' length more than on the base"),
                |s| s.mm,
            ));
            out.extend(faults_of(
                self,
                (base, head, p),
                creases,
                (Kind::SpikeOrCrease, "degrees"),
                |n, worst| format!("{n} pairs of neighbouring triangles creased, the sharpest {worst:.0} degrees apart"),
                |s| s.mm,
            ));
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

/// Crumpled skin (readings 133 and 137): the part of the skin's change from the base in the same pose that varies from one vertex to
/// the next, along the skin's normal, over the mean length of the vertex's edges on the base, so that large triangles, such as the
/// skull's, read the same bend as small ones. A smooth change, however large, leaves it near 0. Each vertex reads the root mean square
/// of it over the vertices within `CRUMPLE_RINGS` rings, and is crumpled over `CRUMPLE`. Reading 133 found crumpled-looking mouths at
/// 0.29 to 0.46 mm and smooth ones at 0.04 to 0.15 mm, on edges of about 1.5 mm: 0.25 mm there is 0.17. Vertices on the mesh's open
/// edge, such as the neck's cut, have neighbours on one side only and are not read.
const CRUMPLE: f64 = 0.17;
pub const CRUMPLE_RINGS: usize = 3;
/// How much crumpled skin must show to be a fault, in mm². On 2026-12-04 David read a neck and a face crumpled over several
/// centimetres as broken, though no single fold or crease in them reached the other detections' floors.
const CRUMPLE_SHOWN: f64 = 100.0;

/// Each place's bump on `now` against `was`: how far it moved out of the skin, along its normal, more than the mean of its neighbours
/// did, in mm, and the mean length of its edges on the base. A smooth change of shape, however large, leaves it near 0. Places on the
/// mesh's open edge, such as the neck's cut, have neighbours on one side only and read 0.
fn bumps(base: &Base, now: &[V3], was: &[V3]) -> Vec<(f64, f64)> {
    let normals = vertex_normals(base, now);
    (0..base.skin.first.len())
        .map(|g| {
            if base.skin.first[g] == u32::MAX || base.skin.around[g].is_empty() || base.skin.open[g] {
                return (0.0, 1.0);
            }
            let v = base.skin.first[g] as usize;
            let around = &base.skin.around[g];
            let mean = scale(around.iter().fold([0.0; 3], |s, &w| add(s, sub(now[w as usize], was[w as usize]))), 1.0 / around.len() as f64);
            let edge = around.iter().map(|&w| norm(sub(was[w as usize], was[v]))).sum::<f64>() / around.len() as f64;
            (dot(sub(sub(now[v], was[v]), mean), normals[v]), edge.max(0.1))
        })
        .collect()
}

struct Crumples;

impl Crumples {
    /// Each place's crumple on `now` against `was`, in mm.
    fn crumple(base: &Base, now: &[V3], was: &[V3]) -> Vec<f64> {
        let groups = base.skin.first.len();
        let own: Vec<f64> = bumps(base, now, was).into_iter().map(|(mm, edge)| mm / edge).collect();
        // a ring's root mean square is never above its largest member, so a pose with no vertex over the floor has nothing crumpled
        if own.iter().all(|o| o.abs() <= CRUMPLE) {
            return vec![0.0; groups];
        }
        base.crumple_rings
            .iter()
            .map(|ring| if ring.is_empty() { 0.0 } else { (ring.iter().map(|&h| own[h as usize].powi(2)).sum::<f64>() / ring.len() as f64).sqrt() })
            .collect()
    }
}

impl Detection for Crumples {
    fn name(&self) -> &'static str {
        "crumpled skin"
    }
    fn feature(&self) -> Option<&'static str> {
        None
    }
    fn kinds(&self) -> &'static [Kind] {
        &[Kind::SpikeOrCrease]
    }
    fn rule(&self) -> &'static str {
        "Skin covered in small dents, creases and lumps (readings 133 and 137): the part of the skin's change from the base in the same pose that varies from one vertex to the next, along its normal, over the vertex's edges' length, as a root mean square over three rings round each vertex, over 0.17 (0.25 mm on edges of 1.5 mm). The mesh's open edge is not read. Crumpled skin within 4 mm of other crumpled skin is one fault, which counts when at least 100 mm2 of it shows from the front, a three quarter view or a side."
    }
    fn find(&self, base: &Base, head: &Head, against: &Head) -> Vec<Fault> {
        let mut out = Vec::new();
        for (p, (now, was)) in head.poses.iter().zip(&against.poses).enumerate() {
            let crumple = Self::crumple(base, &now.skin, &was.skin);
            let crumpled: Vec<u32> = (0..crumple.len() as u32).filter(|&g| crumple[g as usize] > CRUMPLE).collect();
            if crumpled.is_empty() {
                continue;
            }
            let spots: Vec<Spot> = crumpled.iter().map(|&g| Spot { tris: base.skin.tris_of[g as usize].clone(), value: crumple[g as usize], mm: f64::NAN }).collect();
            for g in group(base, &now.skin, spots) {
                let mut tris: Vec<u32> = g.iter().flat_map(|s| s.tris.iter().copied()).collect();
                tris.sort_unstable();
                tris.dedup();
                let Some(area) = shown(base, head, p, &tris, CRUMPLE_SHOWN) else {
                    continue;
                };
                let worst = g.iter().map(|s| s.value).fold(0.0, f64::max);
                out.push(Fault {
                    detection: self.name(),
                    kind: Kind::SpikeOrCrease,
                    pose: p,
                    size: area,
                    unit: "mm2",
                    at: centre(base, &now.skin, &tris),
                    what: format!("crumpled skin, {area:.0} mm2 of it showing, crumpled up to {worst:.2} of its edges' length"),
                    place: "",
                    marks: vec![(Part::Skin, tris)],
                });
            }
        }
        out
    }
    fn broken(&self, base: &Base) -> (Head, &'static str) {
        // a head David read as completely crumpled on 2026-12-04, on the female base, and crumpled the same way on the male one
        let plan = crate::settings::Plan { features: Vec::new(), ends: false, pairs: false, mixes: 20 };
        let mix = crate::settings::settings(&base.kit, &plan).into_iter().find(|s| s.label == "random mix 12 of every slider").expect("the random mix");
        (base.head(&mix.values), "random mix 12 of every slider, which David read as completely crumpled")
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

/// Lumpy skin: the skin's change from the base with the eyes open, less its mean over the skin within `LUMP_RADIUS` mm, along its
/// normal, so that lumps about a centimetre across read and a smooth change of shape does not. Crumpled skin reads one vertex against its
/// neighbours and misses them. A vertex is lumpy over `LUMP` mm, and a head is broken by how much of it is lumpy, not by any one lump: a pointed ear or an
/// ear flap reaches lumps as high as a mixed-up face does, on far less skin. On 2026-12-04 David read heads with every slider moved at once as
/// "a swollen rotten mess" over the whole face, though no fault the other detections found showed it.
pub const LUMP_RADIUS: f64 = 8.0;
/// How many rings of neighbours `Base::lump_near` looks through for the skin within `LUMP_RADIUS`.
pub const LUMP_REACH: usize = 12;
const LUMP: f64 = 1.0;
/// How much of the head must be lumpy for the head to be broken, in mm² with the eyes open. On the bases, the 20 gentle mixes reached
/// 3 cm², one slider at an end at most 53 cm² (the chin's height, which David passed), and every random mix of every slider at least
/// 78 cm².
pub const LUMPY_AREA: f64 = 6500.0;

struct Lumps;

/// The lumpy skin of `head` against `against`, with the eyes open: its area in mm², its triangles, and its highest lump in mm.
fn lumpy(base: &Base, head: &Head, against: &Head) -> (f64, Vec<u32>, f64) {
    let (now, was) = (&head.poses[0], &against.poses[0]);
    let lump = Lumps::lumps(base, &now.skin, &was.skin);
    let lumpy: Vec<u32> = (0..lump.len() as u32).filter(|&g| lump[g as usize].abs() > LUMP).collect();
    let mut tris: Vec<u32> = lumpy.iter().flat_map(|&g| base.skin.tris_of[g as usize].iter().copied()).collect();
    tris.sort_unstable();
    tris.dedup();
    let area = tris.iter().map(|&t| norm(area_normal(&base.skin.tri(t, &now.skin))) / 2.0).sum();
    (area, tris, lumpy.iter().map(|&g| lump[g as usize].abs()).fold(0.0, f64::max))
}

/// How much of `head`'s skin is lumpy against `against`, in mm², with the eyes open.
pub fn lumpy_area(base: &Base, head: &Head, against: &Head) -> f64 {
    lumpy(base, head, against).0
}

impl Lumps {
    /// Each place's lump on `now` against `was`, in mm.
    fn lumps(base: &Base, now: &[V3], was: &[V3]) -> Vec<f64> {
        let normals = vertex_normals(base, now);
        let change: Vec<V3> = (0..base.skin.first.len())
            .map(|g| {
                let v = base.skin.first[g];
                if v == u32::MAX { [0.0; 3] } else { sub(now[v as usize], was[v as usize]) }
            })
            .collect();
        (0..change.len())
            .map(|g| {
                let near = &base.lump_near[g];
                if near.is_empty() || base.skin.open[g] {
                    return 0.0;
                }
                let mean = scale(near.iter().fold([0.0; 3], |s, &h| add(s, change[h as usize])), 1.0 / near.len() as f64);
                dot(sub(change[g], mean), normals[base.skin.first[g] as usize])
            })
            .collect()
    }
}

impl Detection for Lumps {
    fn name(&self) -> &'static str {
        "lumpy skin"
    }
    fn feature(&self) -> Option<&'static str> {
        None
    }
    fn kinds(&self) -> &'static [Kind] {
        &[Kind::SpikeOrCrease]
    }
    fn rule(&self) -> &'static str {
        "Skin covered in lumps about a centimetre across, with the eyes open: the skin's change from the base, less its mean over the skin within 8 mm, along its normal, beyond 1 mm. The mesh's open edge is not read. The head is broken when its lumpy skin covers at least 65 cm2."
    }
    fn find(&self, base: &Base, head: &Head, against: &Head) -> Vec<Fault> {
        let now = &head.poses[0];
        let (area, tris, worst) = lumpy(base, head, against);
        if area < LUMPY_AREA {
            return Vec::new();
        }
        vec![Fault {
            detection: self.name(),
            kind: Kind::SpikeOrCrease,
            pose: 0,
            size: area,
            unit: "mm2",
            at: centre(base, &now.skin, &tris),
            what: format!("lumpy skin over {:.0} cm2 of the head, lumps up to {worst:.2} mm", area / 100.0),
            place: "",
            marks: vec![(Part::Skin, tris)],
        }]
    }
    fn broken(&self, base: &Base) -> (Head, &'static str) {
        let plan = crate::settings::Plan { features: Vec::new(), ends: false, pairs: false, mixes: 20 };
        let mix = crate::settings::settings(&base.kit, &plan).into_iter().find(|s| s.label == "random mix 16 of every slider").expect("the random mix");
        (base.head(&mix.values), "random mix 16 of every slider, which David read as a swollen rotten mess")
    }
}
