//! The upper lid of the head's own skin closed by KOTOR's lid bone, with no lid piece.
//!
//! The skin round each eye is MakeHuman's grid: rings that run round the opening, crossed by spokes that run away from it
//! (`data/lid_rings.txt`, written by `tools/sliders/export_lid_rings.py`). `rig` gives one eye's hinge for the lid bone and a weight
//! on that bone per skin vertex, so that the 34 degree turn KOTOR's clips give the bone (`lid::CLIP_TURN_DEG`) brings the upper lid's
//! edge down onto the lower lid's. A vertex with the weight w goes w of the way to where the turn alone would take it, as skinning
//! does.
//!
//! Everything is in the eye's frame (`lid`): mm, the origin at the eyeball's centre, x toward the temple, y up, z forward.

use crate::lid::{CLIP_TURN_DEG, V3, turn};

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

/// The rings of skin round one eye. Ring 0 is the edge of the opening on the eyeball, ring `MARGIN` the front edge of the lids. The
/// spokes are in the order they run round the opening.
pub struct Rings {
    /// Per spoke, whether MakeHuman counts it as the upper lid's.
    pub upper: Vec<bool>,
    /// Per ring, per spoke, the vertex there as its copies in the head's vertices.
    pub at: Vec<Vec<Vec<usize>>>,
    /// Per ring, per spoke, how far MakeHuman's closing shape moves the vertex down, in mm on MakeHuman's own head.
    pub down: Vec<Vec<f64>>,
}

pub const MARGIN: usize = 3;

const TABLE: &str = include_str!("../data/lid_rings.txt");

impl Rings {
    /// Both eyes' rings: the eye at +x of the head ("L"), then the other.
    pub fn both() -> [Rings; 2] {
        let mut eyes: Vec<Rings> = Vec::new();
        for line in TABLE.lines() {
            let mut words = line.split_whitespace();
            match words.next() {
                Some("eye") => eyes.push(Rings { upper: Vec::new(), at: Vec::new(), down: Vec::new() }),
                Some(lid) => {
                    let eye = eyes.last_mut().expect("a spoke before its eye");
                    eye.upper.push(lid == "u");
                    for (k, word) in words.enumerate() {
                        let (copies, down) = word.split_once(':').expect("a ring's word");
                        if eye.at.len() <= k {
                            eye.at.push(Vec::new());
                            eye.down.push(Vec::new());
                        }
                        eye.at[k].push(copies.split(',').map(|i| i.parse().expect("a vertex")).collect());
                        eye.down[k].push(down.parse().expect("a distance"));
                    }
                }
                None => {}
            }
        }
        let right = eyes.pop().expect("two eyes");
        [eyes.pop().expect("two eyes"), right]
    }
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
pub struct Rig {
    /// The hinge's height and depth from the eyeball's centre, in mm.
    pub hinge: [f64; 2],
    /// Each moved vertex of the head and its weight.
    pub weights: Vec<(usize, f64)>,
    /// How far behind the lower lid's edge the closed upper edge ends at most, and how far in front of it at most, in mm.
    pub behind: f64,
    pub front: f64,
    /// The largest weight any vertex would need, before weights are held at 1.
    pub most: f64,
    /// How deep the lid's skin sinks into the eyeball, half closed and closed: the sum over its vertices, in mm.
    pub sunk: f64,
    /// Where the inner and the outer corner lie across the face, in mm.
    pub span: [f64; 2],
}

/// The point of the line `line` (sorted by x) at `x`, held past its ends.
fn on_line(line: &[V3], x: f64) -> V3 {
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

/// The corners and the two runs of spokes between them: the inner and the outer corner (the ends of the lids' front edge across the
/// face), the upper lid's spokes from the inner corner to the outer one, and the lower lid's spokes. The upper lid is the higher run.
fn runs(r: &Rings, at: &dyn Fn(usize) -> V3) -> (usize, usize, Vec<usize>, Vec<usize>) {
    let n = r.upper.len();
    let p = |s: usize| at(r.at[MARGIN][s][0]);
    let by_x = |a: &usize, b: &usize| p(*a)[0].total_cmp(&p(*b)[0]);
    let (inner, outer) = ((0..n).min_by(by_x).unwrap(), (0..n).max_by(by_x).unwrap());
    let run = |from: usize, to: usize| -> Vec<usize> { (0..n).map(|k| (from + k) % n).take_while(|&s| s != to).skip(1).collect() };
    let height = |run: &[usize]| run.iter().map(|&s| p(s)[1]).sum::<f64>() / run.len().max(1) as f64;
    let (a, b) = (run(inner, outer), run(outer, inner));
    if height(&a) > height(&b) {
        (inner, outer, a, b)
    } else {
        let mut b = b;
        b.reverse();
        (inner, outer, b, a)
    }
}

/// The lower lid's edge seen from the front, from corner to corner, sorted across the face: per spoke the highest of its rings 2 to 4.
fn lower_line(r: &Rings, at: &dyn Fn(usize) -> V3, inner: usize, outer: usize, low: &[usize]) -> Vec<V3> {
    let p = |k: usize, s: usize| at(r.at[k][s][0]);
    let top = |s: usize| if r.upper[s] { p(MARGIN, s) } else { (2..=4).map(|k| p(k, s)).fold([0.0, f64::MIN, 0.0], |a, b| if b[1] > a[1] { b } else { a }) };
    let mut line: Vec<V3> = low.iter().map(|&s| top(s)).collect();
    line.push(p(MARGIN, inner));
    line.push(p(MARGIN, outer));
    line.sort_by(|a, b| a[0].total_cmp(&b[0]));
    line
}

/// The lower lid's edge seen from the front, from corner to corner, sorted across the face.
pub fn lower_edge(r: &Rings, at: &dyn Fn(usize) -> V3) -> Vec<V3> {
    let (inner, outer, _, low) = runs(r, at);
    lower_line(r, at, inner, outer, &low)
}

/// The lower lid's rim from the inner corner to the outer one, as head vertices: per spoke the vertex `lower_line` takes, sorted across
/// the face, with the corners' rim vertices at its ends.
pub fn lower_rim(r: &Rings, at: &dyn Fn(usize) -> V3) -> Vec<usize> {
    let (inner, outer, _, low) = runs(r, at);
    let top = |s: usize| (2..=4).map(|k| r.at[k][s][0]).max_by(|&a, &b| at(a)[1].total_cmp(&at(b)[1])).unwrap();
    let mut ids: Vec<usize> = low.iter().map(|&s| if r.upper[s] { r.at[MARGIN][s][0] } else { top(s) }).collect();
    ids.sort_by(|&a, &b| at(a)[0].total_cmp(&at(b)[0]));
    std::iter::once(r.at[MARGIN][inner][0]).chain(ids).chain(std::iter::once(r.at[MARGIN][outer][0])).collect()
}

/// The height of the line `line` (sorted across the face) at `x`, held past its ends.
pub fn height_at(line: &[V3], x: f64) -> f64 {
    on_line(line, x)[1]
}

/// The upper lid's spokes from the inner corner to the outer one, both corners included.
pub fn upper_edge(r: &Rings, at: &dyn Fn(usize) -> V3) -> Vec<usize> {
    let (inner, outer, up, _) = runs(r, at);
    std::iter::once(inner).chain(up).chain(std::iter::once(outer)).collect()
}

/// How far in front of the lower lid's edge the upper lid's edge may stand open, in mm. One bone's turn moves the edge down and barely
/// back, so an edge further in front closes into a shelf that hangs over the lower lid.
const HOOD: f64 = 1.0;
/// Over how many rings above the edge the move back fades out, and over how many mm across the face it spreads to the spokes beside.
const HOOD_RINGS: usize = 3;
const HOOD_SPREAD: f64 = 3.0;
/// How far in front of the eyeball the lining stays when it moves back, in mm.
const HOOD_ON_BALL: f64 = 0.3;

/// The moves that bring a hooded upper lid back over the lower one: where the upper lid's edge stands more than `HOOD` in front of
/// the lower lid's edge, the edge and its lining move back by the difference, and the skin above follows less and less over
/// `HOOD_RINGS` rings. `at` gives a head vertex's place in the eye's frame, and `radii` are the eyeball's. Each moved vertex comes
/// with its new place.
pub fn hood(r: &Rings, at: &dyn Fn(usize) -> V3, radii: V3) -> Vec<(usize, V3)> {
    let p = |k: usize, s: usize| at(r.at[k][s][0]);
    let (inner, outer, up, low) = runs(r, at);
    let line = lower_line(r, at, inner, outer, &low);
    let past: Vec<(usize, f64, f64)> = up.iter().map(|&s| { let e = p(MARGIN, s); (s, e[0], (e[2] - on_line(&line, e[0])[2] - HOOD).max(0.0)) }).collect();
    let corner = |s: usize| { let e = p(MARGIN, s); (s, e[0], 0.0) };
    let mut out = Vec::new();
    for &(s, x, _) in past.iter().chain(&[corner(inner), corner(outer)]) {
        // the move spreads to the spokes beside, falling off smoothly across the face
        let back = past
            .iter()
            .map(|&(_, x2, b)| {
                let t = (1.0 - (x - x2).abs() / HOOD_SPREAD).max(0.0);
                b * t * t * (3.0 - 2.0 * t)
            })
            .fold(0.0, f64::max);
        if back <= 1e-3 {
            continue;
        }
        for k in 1..(MARGIN + HOOD_RINGS).min(r.at.len()) {
            let share = if k <= MARGIN { 1.0 } else { 1.0 - (k - MARGIN) as f64 / HOOD_RINGS as f64 };
            let share = share * share * (3.0 - 2.0 * share);
            for &i in &r.at[k][s] {
                let q = at(i);
                let mut z = q[2] - back * share;
                if k < MARGIN {
                    // the lining stays in front of the eyeball
                    let flat = (q[0] / radii[0]).powi(2) + (q[1] / radii[1]).powi(2);
                    let least = radii[2] * (1.0 - flat).max(0.0).sqrt() + HOOD_ON_BALL;
                    z = z.max(least.min(q[2]));
                }
                out.push((i, [q[0], q[1], z]));
            }
        }
    }
    out
}

/// `pts` with the hood's moves (`hood`) made.
pub fn hooded(r: &Rings, pts: &[V3], radii: V3) -> Vec<V3> {
    let mut out = pts.to_vec();
    for (i, q) in hood(r, &|i| pts[i], radii) {
        out[i] = q;
    }
    out
}

/// How fast, in mm per mm across the face, the depth by which the closed upper edge ends below the lower lid's edge may change from one
/// spoke to the next. An edge that ends deep behind the lower lid next to one that ends flush in front of it crosses the lower lid's
/// skin between them, and the line the closed eye shows breaks there into a tooth (reading 151's `sliver`). Above 0.15 the teeth stay;
/// at 0.1 and under, white starts to show from above, where the edge no longer tucks deep enough.
const SLOPE: f64 = 0.15;

/// `feet` (per spoke, how far its foot travels down and how far in front of the lower lid's edge it ends) with no foot ending deeper
/// below the lower lid's edge than its neighbours allow (`SLOPE`): the deep feet come up. `spokes` are the feet's open places and how
/// far each stands above the lower edge, and `miss` gives how far in front of the lower edge a foot ends after travelling a distance.
fn even(spokes: &[(V3, f64)], mut feet: Vec<(f64, f64)>, miss: &dyn Fn(V3, f64) -> f64) -> Vec<(f64, f64)> {
    let below: Vec<f64> = feet.iter().zip(spokes).map(|(f, s)| f.0 - s.1).collect();
    for (i, (foot, above)) in spokes.iter().enumerate() {
        let most = (0..spokes.len()).map(|j| below[j] + SLOPE * (spokes[j].0[0] - foot[0]).abs()).fold(f64::INFINITY, f64::min);
        if below[i] > most {
            let need = (above + most).max(0.0);
            feet[i] = (need, miss(*foot, need));
        }
    }
    feet
}

/// The rig of one eye. `at` gives a head vertex's place in the eye's frame (mm), and `radii` are the eyeball's.
///
/// Each spoke of the upper lid has a foot, the front of the lid's edge there. The foot travels down to the lower lid's edge and
/// `OVERLAP` past it, and so do the back of the edge and the lining behind it, which close the gap under a lid that ends in front
/// of the lower one. The vertices further up the lid travel the share of the foot's distance that MakeHuman's closing shape gives
/// them. The hinge is the one for which the feet end `TUCK` behind the lower lid's edge, as nearly as one hinge allows.
pub fn rig(r: &Rings, at: &dyn Fn(usize) -> V3, radii: V3) -> Rig {
    let p = |k: usize, s: usize| at(r.at[k][s][0]);
    let (inner, outer, up, low) = runs(r, at);
    let line = lower_line(r, at, inner, outer, &low);
    struct Spoke {
        s: usize,
        /// The front of the lid's edge and how far down it must travel.
        foot: V3,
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
            let land = |q: V3| over(q[1] - on_line(&line, q[0])[1], foot[0]);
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
    let turn_of = |pivot: V3, q: V3| sub(turn(q, pivot, CLIP_TURN_DEG), q);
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
                    // an edge that ends in front of the lower lid goes no further than FLUSH below the lower lid's edge, or it hangs
                    // over the lower lid as a tooth
                    if miss > 0.0 {
                        need = need.min((sp.foot[1] - on_line(&line, sp.foot[0])[1] + FLUSH).max(0.0));
                    }
                }
                Some((need, miss))
            })
            .collect::<Option<Vec<(f64, f64)>>>()
            .map(|feet| even(&spokes.iter().map(|sp| (sp.foot, sp.foot[1] - on_line(&line, sp.foot[0])[1])).collect::<Vec<_>>(), feet, &|foot, need| {
                let a = turn_of(pivot, foot);
                foot[2] + need / -a[1] * a[2] - on_line(&line, foot[0])[2]
            }))
    };
    // every moved vertex and its weight
    let weights = |h: [f64; 2]| -> Option<Vec<(usize, f64, usize)>> {
        let pivot = [0.0, h[0], h[1]];
        let feet = feet(h)?;
        let mut out = Vec::new();
        for (sp, (need, _)) in spokes.iter().zip(&feet) {
            // the lining ends no lower than the closed edge: where the edge ends in front of the lower lid, a lining hanging under it
            // would show as a pouch below the lash
            let closed = sp.foot[1] - need;
            for k in (1..r.at.len()).filter(|&k| k < MARGIN || r.down[k][sp.s] > 0.0) {
                let down = match k {
                    MARGIN => *need,
                    k if k > MARGIN => (r.down[k][sp.s] / r.down[MARGIN][sp.s]).min(1.0) * need,
                    k => sp.back[k - 1].min(p(k, sp.s)[1] - closed).max(0.0),
                };
                for &i in &r.at[k][sp.s] {
                    let a = turn_of(pivot, at(i));
                    if a[1] > -1e-6 {
                        return None;
                    }
                    let w = down / -a[1];
                    out.push((i, w, k));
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
            .flat_map(|&(i, w, _)| [0.5, 1.0].map(|by| add(at(i), scale(sub(turn(at(i), pivot, by * CLIP_TURN_DEG), at(i)), w))))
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
    let weights = weights(best.0).unwrap();
    let most = weights.iter().map(|w| w.1).fold(0.0, f64::max);
    let sunk = sunk(best.0);
    let reach = feet.iter().map(|f| f.1).fold((f64::MAX, f64::MIN), |a, m| (a.0.min(m), a.1.max(m)));
    Rig { hinge: best.0, weights: weights.into_iter().map(|(i, w, _)| (i, w.clamp(0.0, 1.0))).collect(), behind: -reach.0, front: reach.1, most, sunk, span }
}

/// The head's skin in the eye's frame with the rig's bone turned by `deg` degrees.
pub fn turned(pts: &[V3], rig: &Rig, deg: f64) -> Vec<V3> {
    let mut out = pts.to_vec();
    let pivot = [0.0, rig.hinge[0], rig.hinge[1]];
    for &(i, w) in &rig.weights {
        out[i] = add(pts[i], scale(sub(turn(pts[i], pivot, deg), pts[i]), w));
    }
    out
}
