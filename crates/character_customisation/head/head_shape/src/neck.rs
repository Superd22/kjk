//! The neck's open edge, where our head joins KOTOR's bodies.
//!
//! Our mesh carries a neck and shoulders, but only the part above one closed
//! loop of its edges is drawn and exported. That loop is the rim. KOTOR's
//! player heads all end on the same ring of vertices, and the bodies' torsos
//! share those vertices, so the rim is placed exactly on that ring. Every
//! vertex below the rim follows the rim, and the vertices above it follow it
//! less and less up to `reach` metres away.
//!
//! The rim's vertices are spread along the target ring by their share of the
//! rim's length, starting where the whole rim lies closest to the ring. Our
//! rim has more vertices than KOTOR's ring, so they sit on the ring's
//! straight segments, and the join to the body has no gap.
//!
//! The sliders must not move the rim off the ring either, so each slider's
//! movement is scaled by `lean_shares`: nothing on the rim, rising with the
//! height up the neck to all of it at the jaw line. A slider that moves the
//! whole head then leans the neck under it.

/// Where each rim vertex goes on the target ring. The start and direction along the ring are the ones that put the rim closest to it when
/// the rim's vertices keep their share of the loop's length. Then each corner of the ring takes one rim vertex.
pub fn rim_targets(rim: &[[f64; 3]], ring: &[[f64; 3]]) -> Vec<[f64; 3]> {
    let share = shares(rim);
    let ring_len = loop_length(ring);
    let mut best = (f64::INFINITY, 0.0, 1.0);
    const STARTS: usize = 1440;
    for k in 0..STARTS {
        let start = ring_len * k as f64 / STARTS as f64;
        for dir in [1.0, -1.0] {
            let cost: f64 = rim.iter().zip(&share).map(|(p, s)| dist2(*p, at_length(ring, start + dir * s * ring_len))).sum();
            if cost < best.0 {
                best = (cost, start, dir);
            }
        }
    }
    let (_, start, dir) = best;
    // Each corner of the ring takes the rim vertex nearest to it along the loop, so the body's vertices all lie on the rim. The rim
    // vertices between two such vertices are spread along the ring's segment between the two corners by their share of the rim between them.
    let along: Vec<f64> = share.iter().map(|s| (dir * s * ring_len).rem_euclid(ring_len)).collect();
    let corners = corner_lengths(ring);
    let mut pinned: Vec<(usize, f64)> = Vec::new();
    for c in &corners {
        let rel = (c - start).rem_euclid(ring_len);
        let i = (0..rim.len())
            .min_by(|&a, &b| loop_gap(along[a], rel, ring_len).total_cmp(&loop_gap(along[b], rel, ring_len)))
            .unwrap_or(0);
        if !pinned.iter().any(|&(j, _)| j == i) {
            pinned.push((i, rel));
        }
    }
    pinned.sort_by_key(|&(i, _)| i);
    if pinned.len() < 2 {
        return along.iter().map(|a| at_length(ring, start + a)).collect();
    }
    let mut out = vec![[0.0; 3]; rim.len()];
    for k in 0..pinned.len() {
        let (i0, l0) = pinned[k];
        let (i1, l1) = pinned[(k + 1) % pinned.len()];
        let count = (i1 + rim.len() - i0) % rim.len();
        let count = if count == 0 { rim.len() } else { count };
        let s0 = share[i0];
        let span_rim = (share[i1] - s0).rem_euclid(1.0);
        let span_rim = if span_rim == 0.0 { 1.0 } else { span_rim };
        let span_ring = if dir > 0.0 { (l1 - l0).rem_euclid(ring_len) } else { -(l0 - l1).rem_euclid(ring_len) };
        for step in 0..count {
            let i = (i0 + step) % rim.len();
            let f = (share[i] - s0).rem_euclid(1.0) / span_rim;
            out[i] = at_length(ring, start + l0 + f * span_ring);
        }
    }
    out
}

fn loop_gap(a: f64, b: f64, len: f64) -> f64 {
    let d = (a - b).rem_euclid(len);
    d.min(len - d)
}

/// The distance along the closed polyline from its first point to each of its points.
fn corner_lengths(p: &[[f64; 3]]) -> Vec<f64> {
    let mut s = 0.0;
    let mut out = Vec::with_capacity(p.len());
    for i in 0..p.len() {
        out.push(s);
        s += dist2(p[i], p[(i + 1) % p.len()]).sqrt();
    }
    out
}

/// Moves the rim onto the target ring and carries the move to the rest of the head.
///
/// `base` is the base head (for distances, so a slider never changes which vertices follow), `positions` the head being built, `rim` the
/// rim's vertices in loop order, `below` marks every vertex under the rim, and `ring` is the target ring as a closed polyline. A vertex
/// at the place of a rim vertex moves exactly as it does, which covers the copies that the texture layout splits. A vertex below the rim
/// moves as the rim vertices near it do. A vertex above moves by that amount times a weight that falls smoothly from 1 at the rim to 0 at
/// `reach` metres from it.
pub fn place_rim(base: &[[f64; 3]], positions: &[[f64; 3]], rim: &[u32], below: &[bool], ring: &[[f64; 3]], reach: f64) -> Vec<[f64; 3]> {
    let now: Vec<[f64; 3]> = rim.iter().map(|&i| positions[i as usize]).collect();
    let goal = rim_targets(&now, ring);
    let moves: Vec<[f64; 3]> = goal.iter().zip(&now).map(|(g, p)| std::array::from_fn(|c| g[c] - p[c])).collect();
    let anchors: Vec<[f64; 3]> = rim.iter().map(|&i| base[i as usize]).collect();
    // The rim's vertices are 5 to 15 mm apart, so a vertex takes a blend of the nearest ones' moves over about that width.
    let width = 0.006;
    base.iter()
        .zip(positions)
        .zip(below)
        .map(|((b, p), &under)| {
            let d2: Vec<f64> = anchors.iter().map(|a| dist2(*a, *b)).collect();
            let nearest = d2.iter().copied().fold(f64::INFINITY, f64::min);
            let fade = if under {
                1.0
            } else {
                let t = (1.0 - nearest.sqrt() / reach).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            };
            if fade == 0.0 {
                return *p;
            }
            if nearest < 1e-14 {
                let k = d2.iter().position(|&d| d == nearest).unwrap_or(0);
                return std::array::from_fn(|c| p[c] + moves[k][c]);
            }
            let w: Vec<f64> = d2.iter().map(|d| (-(d - nearest) / (width * width)).exp()).collect();
            let total: f64 = w.iter().sum();
            std::array::from_fn(|c| p[c] + fade * w.iter().zip(&moves).map(|(w, m)| w * m[c]).sum::<f64>() / total)
        })
        .collect()
}

/// How much of a move of the whole head each vertex takes, so that the neck leans under the head rather than shearing in a thin band:
/// 0 on the rim and below it, rising smoothly with the height above the rim to 1 at the jaw line, at each angle round the neck. The jaw
/// line at an angle is the lowest height where the skin stands `JAW_STEP` further out from the neck's middle than the neck does just
/// above the rim: the underside of the jaw at the front and the sides, the bottom of the skull at the back. `shown` marks the drawn
/// skin, which alone finds the jaw line. Heights are along +Y, which is up.
pub fn lean_shares(positions: &[[f64; 3]], rim: &[u32], shown: &[bool], below: &[bool]) -> Vec<f64> {
    let ring: Vec<[f64; 3]> = rim.iter().map(|&v| positions[v as usize]).collect();
    let middle = [0, 2].map(|k| ring.iter().map(|p| p[k]).sum::<f64>() / ring.len() as f64);
    let angle = |p: &[f64; 3]| (p[0] - middle[0]).atan2(p[2] - middle[1]);
    let radius = |p: &[f64; 3]| (p[0] - middle[0]).hypot(p[2] - middle[1]);
    let bin = |a: f64| ((a + std::f64::consts::PI) / std::f64::consts::TAU * LEAN_BINS as f64).floor() as usize % LEAN_BINS;
    // The rim's height at any angle, read along a straight line between the two rim vertices on either side. A step from one slice of
    // angle to the next would show as stripes up the neck on every slider the shares scale, where the rim drops steeply at the front.
    let mut around: Vec<(f64, f64)> = ring.iter().map(|p| (angle(p), p[1])).collect();
    around.sort_by(|a, b| a.0.total_cmp(&b.0));
    let rim_height = |a: f64| {
        let after = around.iter().position(|q| q.0 >= a).unwrap_or(around.len());
        let (lo, hi) = (around[(after + around.len() - 1) % around.len()], around[after % around.len()]);
        let span = (hi.0 - lo.0).rem_euclid(std::f64::consts::TAU);
        if span < 1e-12 {
            return lo.1;
        }
        let f = (a - lo.0).rem_euclid(std::f64::consts::TAU) / span;
        lo.1 + (hi.1 - lo.1) * f
    };
    let height = |p: &[f64; 3]| p[1] - rim_height(angle(p));
    // the jaw line's height in each bin
    let mut jaw = vec![f64::INFINITY; LEAN_BINS];
    let mut neck: Vec<Vec<f64>> = vec![Vec::new(); LEAN_BINS];
    for (p, _) in positions.iter().zip(shown).filter(|(_, s)| **s) {
        let h = height(p);
        if (0.005..0.015).contains(&h) {
            neck[bin(angle(p))].push(radius(p));
        }
    }
    let neck: Vec<f64> = neck.iter().map(|r| if r.is_empty() { f64::INFINITY } else { r.iter().sum::<f64>() / r.len() as f64 }).collect();
    for (p, _) in positions.iter().zip(shown).filter(|(_, s)| **s) {
        let (b, h) = (bin(angle(p)), height(p));
        if h > 0.0 && radius(p) > neck[b] + JAW_STEP {
            jaw[b] = jaw[b].min(h);
        }
    }
    // a slice with no skin in it takes the nearest slice's jaw line
    let mut jaw: Vec<f64> = (0..LEAN_BINS)
        .map(|b| {
            let found = (0..LEAN_BINS).map(|k| jaw[(b + k) % LEAN_BINS].min(jaw[(b + LEAN_BINS - k) % LEAN_BINS])).find(|h| h.is_finite());
            found.unwrap_or(LEAN_LOWEST).max(LEAN_LOWEST)
        })
        .collect();
    for _ in 0..3 {
        jaw = (0..LEAN_BINS).map(|b| (jaw[(b + LEAN_BINS - 1) % LEAN_BINS] + 2.0 * jaw[b] + jaw[(b + 1) % LEAN_BINS]) / 4.0).collect();
    }
    // the jaw line between bins' middles is read along a straight line from one to the next
    let jaw_at = |a: f64| {
        let x = (a + std::f64::consts::PI) / std::f64::consts::TAU * LEAN_BINS as f64 - 0.5;
        let b0 = x.floor().rem_euclid(LEAN_BINS as f64) as usize;
        let f = x - x.floor();
        jaw[b0] * (1.0 - f) + jaw[(b0 + 1) % LEAN_BINS] * f
    };
    let mut shares: Vec<f64> = positions
        .iter()
        .zip(below)
        .map(|(p, &under)| {
            if under {
                return 0.0;
            }
            let t = (height(p) / jaw_at(angle(p))).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        })
        .collect();
    // a rim vertex can stand a little above the lowest of the rim in its slice, and must still not move
    for &v in rim {
        shares[v as usize] = 0.0;
    }
    shares
}

/// Smooths a movement over the neck: each vertex moves `rounds` times toward the mean move of its neighbours along `edges`, by
/// `strength` of the way (0 leaves it as it is). The sliders' pushes carry fine ridges that are too small to see alone, but several neck
/// sliders stretching the neck at once add them up into cords. Smoothing is the same for a sum as for its parts, so smoothing each
/// slider's push smooths every mix of them. Each of `same` is a set of vertices at one place, which the mesh splits along a seam: they
/// take their mean after every round, so that the seam stays closed, or the move of one of them that `strength` holds.
pub fn smooth_moves(moves: &mut [[f64; 3]], edges: &[[u32; 2]], same: &[Vec<u32>], strength: &[f64], rounds: usize) {
    let mut next: Vec<Vec<usize>> = vec![Vec::new(); moves.len()];
    for &[a, b] in edges {
        next[a as usize].push(b as usize);
        next[b as usize].push(a as usize);
    }
    let moving: Vec<usize> = (0..moves.len()).filter(|&v| strength[v] > 0.0 && !next[v].is_empty()).collect();
    for _ in 0..rounds {
        let mean: Vec<[f64; 3]> = moving
            .iter()
            .map(|&v| {
                let n = next[v].len() as f64;
                [0, 1, 2].map(|k| next[v].iter().map(|&w| moves[w][k]).sum::<f64>() / n)
            })
            .collect();
        for (&v, m) in moving.iter().zip(&mean) {
            for k in 0..3 {
                moves[v][k] += strength[v] * (m[k] - moves[v][k]);
            }
        }
        for group in same {
            // a held vertex holds its copies too
            let m = match group.iter().find(|&&v| strength[v as usize] == 0.0) {
                Some(&held) => moves[held as usize],
                None => [0, 1, 2].map(|k| group.iter().map(|&v| moves[v as usize][k]).sum::<f64>() / group.len() as f64),
            };
            for &v in group {
                moves[v as usize] = m;
            }
        }
    }
}

/// How many slices of angle round the neck `lean_shares` finds the jaw line in.
const LEAN_BINS: usize = 36;
/// How much further out from the neck's middle than the neck the skin must stand to be the jaw line, in metres.
const JAW_STEP: f64 = 0.015;
/// The lowest the jaw line may be above the rim, in metres, so that no lean is steeper than this.
const LEAN_LOWEST: f64 = 0.03;

/// The closed loops of a mesh's open edges, the edges that only one triangle has, each in loop order.
pub fn open_loops(triangles: &[[u32; 3]]) -> Vec<Vec<u32>> {
    let mut count: std::collections::HashMap<(u32, u32), u32> = std::collections::HashMap::new();
    for t in triangles {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if a != b {
                *count.entry((a.min(b), a.max(b))).or_default() += 1;
            }
        }
    }
    let mut next: std::collections::BTreeMap<u32, Vec<u32>> = std::collections::BTreeMap::new();
    for (&(a, b), &n) in &count {
        if n == 1 {
            next.entry(a).or_default().push(b);
            next.entry(b).or_default().push(a);
        }
    }
    let mut seen = std::collections::HashSet::new();
    let mut loops = Vec::new();
    for &first in next.keys() {
        if seen.contains(&first) {
            continue;
        }
        let mut path = vec![first];
        seen.insert(first);
        while let Some(&v) = next[path.last().expect("a vertex")].iter().find(|v| !seen.contains(*v)) {
            seen.insert(v);
            path.push(v);
        }
        loops.push(path);
    }
    loops
}

fn dist2(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|c| (a[c] - b[c]).powi(2)).sum()
}

fn loop_length(p: &[[f64; 3]]) -> f64 {
    (0..p.len()).map(|i| dist2(p[i], p[(i + 1) % p.len()]).sqrt()).sum()
}

/// Each point's distance along the closed loop from its first point, as a share of the loop's length.
fn shares(p: &[[f64; 3]]) -> Vec<f64> {
    let total = loop_length(p);
    let mut s = 0.0;
    let mut out = Vec::with_capacity(p.len());
    for i in 0..p.len() {
        out.push(s / total);
        s += dist2(p[i], p[(i + 1) % p.len()]).sqrt();
    }
    out
}

/// The point at `length` along the closed polyline, wrapping round.
fn at_length(p: &[[f64; 3]], length: f64) -> [f64; 3] {
    let total = loop_length(p);
    let mut l = length.rem_euclid(total);
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let seg = dist2(a, b).sqrt();
        if l <= seg || i + 1 == p.len() {
            let t = if seg > 0.0 { (l / seg).min(1.0) } else { 0.0 };
            return std::array::from_fn(|c| a[c] + t * (b[c] - a[c]));
        }
        l -= seg;
    }
    p[0]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn circle(n: usize, r: f64, y: f64, turn: f64) -> Vec<[f64; 3]> {
        (0..n)
            .map(|i| {
                let a = turn + std::f64::consts::TAU * i as f64 / n as f64;
                [r * a.cos(), y, r * a.sin()]
            })
            .collect()
    }

    fn on_polyline(p: [f64; 3], ring: &[[f64; 3]]) -> f64 {
        (0..ring.len())
            .map(|i| {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                let ab: [f64; 3] = std::array::from_fn(|c| b[c] - a[c]);
                let t = ((0..3).map(|c| (p[c] - a[c]) * ab[c]).sum::<f64>() / dist2(a, b)).clamp(0.0, 1.0);
                dist2(p, std::array::from_fn(|c| a[c] + t * ab[c])).sqrt()
            })
            .fold(f64::INFINITY, f64::min)
    }

    #[test]
    fn the_rim_lands_on_the_ring() {
        let rim = circle(40, 0.05, 0.6, 0.1);
        let ring = circle(8, 0.055, 0.59, 0.0);
        for p in rim_targets(&rim, &ring) {
            assert!(on_polyline(p, &ring) < 1e-9);
        }
    }

    #[test]
    fn the_targets_keep_the_rims_order_and_direction() {
        let rim = circle(40, 0.05, 0.6, 0.0);
        let ring = circle(10, 0.05, 0.6, 0.02);
        let t = rim_targets(&rim, &ring);
        for (p, q) in rim.iter().zip(&t) {
            assert!(dist2(*p, *q).sqrt() < 0.004, "{p:?} went to {q:?}");
        }
    }

    #[test]
    fn every_corner_of_the_ring_is_a_rim_vertex() {
        let rim = circle(42, 0.05, 0.6, 0.03);
        for n in [8, 10] {
            let ring = circle(n, 0.056, 0.58, 0.0);
            let t = rim_targets(&rim, &ring);
            for c in &ring {
                assert!(t.iter().any(|p| dist2(*p, *c) < 1e-18), "corner {c:?} is not on the rim");
            }
            for i in 0..t.len() {
                assert!(dist2(t[i], t[(i + 1) % t.len()]).sqrt() < 0.02, "rim vertices {i} and the next are far apart");
            }
        }
    }

    #[test]
    fn a_strip_has_one_open_loop_in_order() {
        // a ring of 6 quads, open at the top and the bottom
        let tris: Vec<[u32; 3]> = (0..6).flat_map(|i| [[i, (i + 1) % 6, 6 + i], [(i + 1) % 6, 6 + (i + 1) % 6, 6 + i]]).collect();
        let mut loops = open_loops(&tris);
        loops.sort_by_key(|l| l[0]);
        assert_eq!(loops.len(), 2);
        for l in &loops {
            assert_eq!(l.len(), 6);
            for k in 0..6 {
                let (a, b) = (l[k] % 6, l[(k + 1) % 6] % 6);
                assert!((a + 1) % 6 == b || (b + 1) % 6 == a, "{l:?} is not in loop order");
            }
        }
    }

    #[test]
    fn the_lean_grows_from_the_rim_to_the_jaw_line() {
        // a neck 50 mm wide round, in rings 5 mm apart, that flares 20 mm out at 60 mm up (the jaw line), the rim at the bottom
        let mut positions = Vec::new();
        for k in 0..20 {
            let r = if k * 5 >= 60 { 0.07 } else { 0.05 };
            positions.extend(circle(24, r, 0.6 + 0.005 * k as f64, 0.0));
        }
        let rim: Vec<u32> = (0..24).collect();
        let shown = vec![true; positions.len()];
        let below = vec![false; positions.len()];
        let s = lean_shares(&positions, &rim, &shown, &below);
        let ring_share = |k: usize| s[24 * k];
        assert_eq!(ring_share(0), 0.0);
        for k in 1..12 {
            assert!(ring_share(k) > ring_share(k - 1), "ring {k} does not rise");
        }
        for k in 12..20 {
            assert_eq!(ring_share(k), 1.0, "ring {k} is above the jaw line");
        }
        for k in 0..20 {
            assert!((1..24).all(|i| (s[24 * k + i] - ring_share(k)).abs() < 1e-9), "ring {k} is not even round the neck");
        }
    }

    #[test]
    fn smoothing_flattens_ridges_and_keeps_seams_closed() {
        // a line of vertices whose moves zigzag, both ends held still, and vertex 6 split into a copy 12 joined to 7 only
        let mut moves: Vec<[f64; 3]> = (0..13).map(|i| [0.0, 0.0, if i % 2 == 0 { 0.001 } else { -0.001 }]).collect();
        moves[0] = [0.0; 3];
        moves[11] = [0.0; 3];
        moves[12] = moves[6];
        let mut edges: Vec<[u32; 2]> = (0..11).filter(|&i| i != 6).map(|i| [i, i + 1]).collect();
        edges.push([12, 7]);
        let mut strength = vec![0.5; 13];
        strength[0] = 0.0;
        strength[11] = 0.0;
        moves.push([0.0, 0.0, 0.002]);
        strength.push(0.5);
        smooth_moves(&mut moves, &edges, &[vec![6, 12], vec![0, 13]], &strength, 200);
        assert_eq!(moves[13], [0.0; 3], "a copy of a held vertex moved");
        moves.pop();
        assert_eq!(moves[0], [0.0; 3]);
        assert_eq!(moves[11], [0.0; 3]);
        assert_eq!(moves[6], moves[12]);
        for (i, m) in moves.iter().enumerate() {
            assert!(m[2].abs() < 0.0001, "vertex {i} still zigzags: {m:?}");
        }
    }

    #[test]
    fn far_vertices_stay_and_copies_move_together() {
        let rim = circle(24, 0.05, 0.6, 0.0);
        let ring = circle(10, 0.06, 0.58, 0.0);
        let mut base = rim.clone();
        base.push(rim[3]);
        base.push([0.0, 0.7, 0.05]);
        base.push([0.05, 0.62, 0.0]);
        base.push([0.0, 0.55, 0.05]);
        let rim_ids: Vec<u32> = (0..24).collect();
        let mut below = vec![false; base.len()];
        below[27] = true;
        let out = place_rim(&base, &base, &rim_ids, &below, &ring, 0.03);
        for &i in &rim_ids {
            assert!(on_polyline(out[i as usize], &ring) < 1e-9);
        }
        assert!(dist2(out[24], out[3]) < 1e-20);
        assert!(dist2(out[25], base[25]) < 1e-20);
        let near = dist2(out[26], base[26]).sqrt();
        assert!(near > 0.0 && near < dist2(out[0], base[0]).sqrt());
        assert!(dist2(out[27], base[27]).sqrt() > 0.015);
    }
}
