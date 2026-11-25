//! How close our head mesh can come to KOTOR's eyes, brows and forehead when every vertex there is free, with no slider in the way.
//! This is link 6 of the top of the face (`docs/research/head-notes/kjk-top-face-v4-2026-11-24.md`), built from `jaw_ceiling.rs`.
//!
//! Usage: `top_ceiling <data> <out folder>`, with `CEILING_HEADS` a comma list of heads. Each head starts from its FLAME fit
//! (`fit_smooth`), with no slider, or from viewer 2's build when `CEILING_START` is set. The top of its face is pulled onto KOTOR's own
//! skin, vertex by vertex, kept smooth by a penalty on the bend of the movement, on our mesh as it is and with the region's triangles
//! split once (`CEILING_SPLITS`, 2 by default). The nose is validated and held still.
//!
//! Only skin that can be seen from the front near the eyes takes part. KOTOR's skin folds into a pocket behind each eyeball, and ours
//! goes on into a lining of the socket behind our eyeball. Without this rule both would pull our lids into the socket. Every kept fit is
//! written as an .obj in the fit's frame (metres, KOTOR's own coordinates), and the readings of `top_v4` score them in Python.

use head_sliders::heads::{parallel, threads};
use head_sliders::measure::Frame;
use head_sliders::mesh::input::Input;
use head_sliders::{V3, add, cross, dot, length, normalize, scale, sub};
use std::collections::HashMap;
use std::path::PathBuf;

/// The bend penalties, from stiff to loose. Each is run `ROUNDS` times, and the results of the last `KEPT` are written.
const LAMBDAS: [f64; 6] = [30.0, 10.0, 3.0, 1.0, 0.3, 0.1];
const KEPT: usize = 6;

/// The bend penalties to run: `CEILING_LAMBDAS` (a comma list, stiff to loose, all of them kept) or the six above.
fn lambdas() -> Vec<f64> {
    match std::env::var("CEILING_LAMBDAS") {
        Ok(t) => t.split(',').map(|x| x.parse().unwrap()).collect(),
        Err(_) => LAMBDAS.to_vec(),
    }
}
const ROUNDS: usize = 6;
/// A pair of points further apart than this, or facing more than `FACING` apart, is not used (mm, cosine).
const REACH: f64 = 6.0;
const FACING: f64 = 0.3;

/// `FACING`, or `CEILING_FACING` when it is set: at the outer end of Jolee's brow KOTOR's skin juts forward where ours already turns to
/// the side, and the pairs there were thrown out, so the fit left her brow 4 mm behind KOTOR's.
fn facing() -> f64 {
    static F: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *F.get_or_init(|| std::env::var("CEILING_FACING").ok().and_then(|v| v.parse().ok()).unwrap_or(FACING))
}
/// The spacing of the points sampled on KOTOR's surface (mm).
const SAMPLE: f64 = 0.5;
const CELL: f64 = 2.0;

/// How far around an eye's centre (mm, across the face) the rule of skin seen from the front applies.
const EYE_REACH: f64 = 26.0;
/// A point counts as hidden when other skin, or the eyeball, lies more than this in front of it (mm).
const HIDDEN_BY: f64 = 1.0;
/// KOTOR's eyeballs' radius when no sphere is given (mm).
const EYE_RADIUS: f64 = 13.0;

/// Whether the point `p` is hidden from the front by the triangles `tri` or by one of `eyes` (all mm, in the head's frame, z toward the
/// front). With `sphere`, an eye hides what lies behind its sphere's front, as KOTOR's eyeball hides KOTOR's pocket. Without it, an eye
/// hides what lies behind its centre within its radius across the face: KOTOR's eyeballs are larger than ours, so their sphere also
/// swallowed our lids, and only the lining of our socket lies behind the eye's centre. Only points within `EYE_REACH` of an eye across
/// the face are tested; the others count as seen.
fn hidden(p: V3, tri: &[[V3; 3]], eyes: &[(V3, f64)], sphere: bool) -> bool {
    if !eyes.iter().any(|(c, _)| (p[0] - c[0]).hypot(p[1] - c[1]) < EYE_REACH) {
        return false;
    }
    for (c, r) in eyes {
        let rho2 = (p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2);
        let front = if sphere { c[2] + (r * r - rho2).max(0.0).sqrt() } else { c[2] };
        if rho2 < r * r && front > p[2] + HIDDEN_BY {
            return true;
        }
    }
    tri.iter().any(|t| {
        // the triangle's depth at p's place seen from the front, by barycentric weights in x and y
        let (a, b, c) = (t[0], t[1], t[2]);
        let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if den.abs() < 1e-9 {
            return false;
        }
        let w0 = ((b[1] - c[1]) * (p[0] - c[0]) + (c[0] - b[0]) * (p[1] - c[1])) / den;
        let w1 = ((c[1] - a[1]) * (p[0] - c[0]) + (a[0] - c[0]) * (p[1] - c[1])) / den;
        let w2 = 1.0 - w0 - w1;
        w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 && w0 * a[2] + w1 * b[2] + w2 * c[2] > p[2] + HIDDEN_BY
    })
}

fn smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn distances(local: &[V3], fence: &[bool]) -> Vec<f64> {
    let f: Vec<V3> = local.iter().zip(fence).filter(|(_, x)| **x).map(|(p, _)| *p).collect();
    local.iter().map(|p| f.iter().map(|q| length(sub(*p, *q))).fold(f64::INFINITY, f64::min)).collect()
}

struct Mesh {
    p: Vec<V3>,
    t: Vec<[u32; 3]>,
    zone: Vec<f64>,
    hidden: Vec<bool>,
    held: Vec<bool>,
    /// The skin pulled onto KOTOR's: full weight in the zone, and seen from the front.
    pulled: Vec<bool>,
    /// How many times stiffer than elsewhere the bend penalty is at each vertex.
    stiff: Vec<f64>,
}

fn nearest(p: V3, a: V3, b: V3, c: V3) -> (V3, [f64; 3]) {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return (a, [1.0, 0.0, 0.0]);
    }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return (b, [0.0, 1.0, 0.0]);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return (add(a, scale(ab, v)), [1.0 - v, v, 0.0]);
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return (c, [0.0, 0.0, 1.0]);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return (add(a, scale(ac, w)), [1.0 - w, 0.0, w]);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return (add(b, scale(sub(c, b), w)), [0.0, 1.0 - w, w]);
    }
    let den = 1.0 / (va + vb + vc);
    let (v, w) = (vb * den, vc * den);
    (add(a, add(scale(ab, v), scale(ac, w))), [1.0 - v - w, v, w])
}

fn normal(a: V3, b: V3, c: V3) -> V3 {
    normalize(cross(sub(b, a), sub(c, a)))
}

/// Triangles bucketed in a grid, for the nearest point within `REACH`.
struct Grid {
    cells: HashMap<[i32; 3], Vec<u32>>,
}

fn cell(p: V3) -> [i32; 3] {
    p.map(|x| (x / CELL).floor() as i32)
}

impl Grid {
    fn new(tri: &[[V3; 3]]) -> Self {
        let mut cells: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
        for (i, t) in tri.iter().enumerate() {
            let lo = cell([0, 1, 2].map(|a| t[0][a].min(t[1][a]).min(t[2][a])));
            let hi = cell([0, 1, 2].map(|a| t[0][a].max(t[1][a]).max(t[2][a])));
            for x in lo[0]..=hi[0] {
                for y in lo[1]..=hi[1] {
                    for z in lo[2]..=hi[2] {
                        cells.entry([x, y, z]).or_default().push(i as u32);
                    }
                }
            }
        }
        Self { cells }
    }

    /// The nearest triangle within `REACH` whose normal faces within `FACING` of `n`: its index, the point and its weights.
    fn near(&self, tri: &[[V3; 3]], normals: &[V3], p: V3, n: V3) -> Option<(usize, V3, [f64; 3])> {
        let c = cell(p);
        let r = (REACH / CELL).ceil() as i32;
        let mut best: Option<(f64, usize, V3, [f64; 3])> = None;
        let mut seen = std::collections::HashSet::new();
        for x in -r..=r {
            for y in -r..=r {
                for z in -r..=r {
                    let Some(list) = self.cells.get(&[c[0] + x, c[1] + y, c[2] + z]) else { continue };
                    for &i in list {
                        if !seen.insert(i) || dot(normals[i as usize], n) < facing() {
                            continue;
                        }
                        let t = &tri[i as usize];
                        let (q, w) = nearest(p, t[0], t[1], t[2]);
                        let d = length(sub(q, p));
                        if d < REACH && best.as_ref().is_none_or(|b| d < b.0) {
                            best = Some((d, i as usize, q, w));
                        }
                    }
                }
            }
        }
        best.map(|b| (b.1, b.2, b.3))
    }
}

fn vertex_normals(p: &[V3], t: &[[u32; 3]]) -> Vec<V3> {
    let mut n = vec![[0.0; 3]; p.len()];
    for f in t {
        let c = cross(sub(p[f[1] as usize], p[f[0] as usize]), sub(p[f[2] as usize], p[f[0] as usize]));
        for &i in f {
            n[i as usize] = add(n[i as usize], c);
        }
    }
    n.into_iter().map(normalize).collect()
}

/// The mesh with every edge whose two ends lie at least half in the nose's zone split at its middle.
fn split(m: &Mesh, region: &[bool]) -> (Mesh, Vec<[u32; 2]>) {
    let mut p = m.p.clone();
    let (mut zone, mut hidden, mut held, mut pulled, mut stiff) = (m.zone.clone(), m.hidden.clone(), m.held.clone(), m.pulled.clone(), m.stiff.clone());
    let mut mids: HashMap<(u32, u32), u32> = HashMap::new();
    let mut parents: Vec<[u32; 2]> = Vec::new();
    let mut mid = |a: u32, b: u32| -> Option<u32> {
        let (a, b) = (a.min(b), a.max(b));
        if m.zone[a as usize] < 0.5 || m.zone[b as usize] < 0.5 || m.held[a as usize] || m.held[b as usize] || !region[a as usize] || !region[b as usize] {
            return None;
        }
        Some(*mids.entry((a, b)).or_insert_with(|| {
            parents.push([a, b]);
            p.push(scale(add(m.p[a as usize], m.p[b as usize]), 0.5));
            zone.push(0.5 * (m.zone[a as usize] + m.zone[b as usize]));
            hidden.push(m.hidden[a as usize] || m.hidden[b as usize]);
            held.push(false);
            pulled.push(m.pulled[a as usize] && m.pulled[b as usize]);
            stiff.push(0.5 * (m.stiff[a as usize] + m.stiff[b as usize]));
            (p.len() - 1) as u32
        }))
    };
    let mut t = Vec::new();
    for f in &m.t {
        let e = [mid(f[0], f[1]), mid(f[1], f[2]), mid(f[2], f[0])];
        match e.iter().filter(|x| x.is_some()).count() {
            0 => t.push(*f),
            3 => {
                let [a, b, c] = e.map(Option::unwrap);
                t.extend([[f[0], a, c], [a, f[1], b], [c, b, f[2]], [a, b, c]]);
            }
            k => {
                // turn the triangle so that its first edge is split, and for two splits its second as well
                let r = (0..3).find(|&r| e[r].is_some() && (k == 1 || e[(r + 1) % 3].is_some())).unwrap();
                let v = [f[r], f[(r + 1) % 3], f[(r + 2) % 3]];
                let m0 = e[r].unwrap();
                if k == 1 {
                    t.extend([[v[0], m0, v[2]], [m0, v[1], v[2]]]);
                } else {
                    let m1 = e[(r + 1) % 3].unwrap();
                    t.extend([[m0, v[1], m1], [v[0], m0, m1], [v[0], m1, v[2]]]);
                }
            }
        }
    }
    (Mesh { p, t, zone, hidden, held, pulled, stiff }, parents)
}

/// A sparse row of the least squares over the free vertices' coordinates (vertex slot times 3 plus the axis): its weights, the target
/// it aims at, and its own weight.
struct Row {
    on: Vec<(usize, f64)>,
    target: f64,
    w: f64,
}

/// Rows that pull the point with barycentric weights `w` on the vertices `tri` (movement `d` from `p0`) toward `q`: along the normal
/// `n` at full weight, and in every direction at `SLIDE`'s weight, so that vertices cannot bunch up by sliding along the skin.
fn pull(rows: &mut Vec<Row>, slot: &[usize], p0: &[V3], tri: &[u32], w: &[f64], q: V3, n: V3, weight: f64) {
    let mut at = q;
    for (c, &i) in tri.iter().enumerate() {
        at = sub(at, scale(p0[i as usize], w[c]));
    }
    let free: Vec<(usize, f64)> = tri.iter().zip(w).filter(|(i, w)| slot[**i as usize] != usize::MAX && **w > 1e-6).map(|(i, w)| (slot[*i as usize], *w)).collect();
    if free.is_empty() {
        return;
    }
    let mut on = Vec::new();
    for &(s, a) in &free {
        for c in 0..3 {
            on.push((3 * s + c, a * n[c]));
        }
    }
    rows.push(Row { on, target: dot(at, n), w: weight });
    for c in 0..3 {
        rows.push(Row { on: free.iter().map(|&(s, a)| (3 * s + c, a)).collect(), target: at[c], w: weight * SLIDE });
    }
}

/// The weight of the pull in every direction, against the pull along the normal.
const SLIDE: f64 = 0.05;

/// Solves for the free coordinates' movement by conjugate gradients on the normal equations, from `d`.
fn solve(rows: &[Row], lap: &[Vec<(usize, f64)>], lambda: f64, d: &mut [f64]) {
    let n = d.len();
    let apply = |x: &[f64]| -> Vec<f64> {
        let mut y = vec![0.0; n];
        for r in rows {
            let s: f64 = r.on.iter().map(|&(i, a)| x[i] * a).sum();
            for &(i, a) in &r.on {
                y[i] += s * r.w * a;
            }
        }
        for l in lap {
            for c in 0..3 {
                let s: f64 = l.iter().map(|&(i, a)| x[3 * i + c] * a).sum();
                for &(i, a) in l {
                    y[3 * i + c] += s * lambda * a;
                }
            }
        }
        y
    };
    let mut b = vec![0.0; n];
    for r in rows {
        for &(i, a) in &r.on {
            b[i] += r.target * r.w * a;
        }
    }
    let ax = apply(d);
    let mut res: Vec<f64> = (0..n).map(|i| b[i] - ax[i]).collect();
    let mut dir = res.clone();
    let mut rr: f64 = res.iter().map(|v| v * v).sum();
    for _ in 0..600 {
        if rr < 1e-12 {
            break;
        }
        let ad = apply(&dir);
        let pap: f64 = (0..n).map(|i| dir[i] * ad[i]).sum();
        if pap <= 0.0 {
            break;
        }
        let alpha = rr / pap;
        for i in 0..n {
            d[i] += alpha * dir[i];
            res[i] -= alpha * ad[i];
        }
        let nr: f64 = res.iter().map(|v| v * v).sum();
        let beta = nr / rr;
        for i in 0..n {
            dir[i] = res[i] + beta * dir[i];
        }
        rr = nr;
    }
}

struct Fit {
    /// The positions after each of the last `KEPT` bend penalties.
    stages: Vec<Vec<V3>>,
}

/// How strongly a pinned vertex is held on its point, against one vertex's pull onto KOTOR's skin.
const PIN_WEIGHT: f64 = 20.0;

/// Pulls the top of the face of `m` onto KOTOR's surface `k` (both in the head's frame, mm). Each pin holds one vertex on a point.
fn fit(m: &Mesh, k_tri: &[[V3; 3]], k_samples: &[(V3, V3)], stiffer: f64, pins: &[(usize, V3)]) -> Fit {
    let free: Vec<usize> = (0..m.p.len()).filter(|&i| m.zone[i] > 0.02 && !m.held[i]).collect();
    let mut slot = vec![usize::MAX; m.p.len()];
    for (s, &i) in free.iter().enumerate() {
        slot[i] = s;
    }
    let mut nb: Vec<Vec<usize>> = vec![Vec::new(); m.p.len()];
    for f in &m.t {
        for e in 0..3 {
            let (a, b) = (f[e] as usize, f[(e + 1) % 3] as usize);
            if !nb[a].contains(&b) {
                nb[a].push(b);
                nb[b].push(a);
            }
        }
    }
    let data: Vec<bool> = (0..m.p.len()).map(|i| m.pulled[i] && !m.held[i]).collect();
    // the bend of the movement at each vertex that is free or touches a free one, with the held vertices' movement at nothing
    let lap: Vec<Vec<(usize, f64)>> = (0..m.p.len())
        .filter(|&i| slot[i] != usize::MAX || nb[i].iter().any(|&j| slot[j] != usize::MAX))
        .filter(|&i| !nb[i].is_empty())
        .map(|i| {
            let k = m.stiff[i].sqrt();
            let w = k / nb[i].len() as f64;
            let mut row: Vec<(usize, f64)> = Vec::new();
            if slot[i] != usize::MAX {
                row.push((slot[i], k));
            }
            for &j in &nb[i] {
                if slot[j] != usize::MAX {
                    row.push((slot[j], -w));
                }
            }
            row
        })
        .collect();
    let k_normals: Vec<V3> = k_tri.iter().map(|t| normal(t[0], t[1], t[2])).collect();
    let k_grid = Grid::new(k_tri);
    let mut d = vec![0.0; 3 * free.len()];
    let mut stages = Vec::new();
    let all = lambdas();
    let kept = if std::env::var("CEILING_LAMBDAS").is_ok() { all.len() } else { KEPT };
    for (li, &lambda) in all.iter().enumerate() {
        for _ in 0..ROUNDS {
            let mut p = m.p.clone();
            for (s, &i) in free.iter().enumerate() {
                p[i] = add(m.p[i], [d[3 * s], d[3 * s + 1], d[3 * s + 2]]);
            }
            let vn = vertex_normals(&p, &m.t);
            let mut rows = Vec::new();
            for &i in &free {
                if !data[i] {
                    continue;
                }
                if let Some((f, q, _)) = k_grid.near(k_tri, &k_normals, p[i], vn[i]) {
                    pull(&mut rows, &slot, &m.p, &[i as u32], &[1.0], q, k_normals[f], 1.0);
                }
            }
            let forward = rows.len().max(1);
            // the other way: each of KOTOR's points pulls the nearest point of our skin, so a corner of KOTOR's that no vertex of ours
            // lies near still draws our triangles to it
            let ours: Vec<usize> = (0..m.t.len()).filter(|&f| m.t[f].iter().all(|&i| !m.hidden[i as usize]) && m.t[f].iter().any(|&i| data[i as usize])).collect();
            let o_tri: Vec<[V3; 3]> = ours.iter().map(|&f| m.t[f].map(|i| p[i as usize])).collect();
            let o_normals: Vec<V3> = o_tri.iter().map(|t| normal(t[0], t[1], t[2])).collect();
            let o_grid = Grid::new(&o_tri);
            let start = rows.len();
            for &(s, sn) in k_samples {
                let Some((f, _, w)) = o_grid.near(&o_tri, &o_normals, s, sn) else { continue };
                pull(&mut rows, &slot, &m.p, &m.t[ours[f]], &w, s, sn, 1.0);
            }
            let backward = (rows.len() - start).max(1);
            for r in &mut rows[start..] {
                r.w = forward as f64 / backward as f64;
            }
            for &(i, q) in pins {
                if slot[i] != usize::MAX {
                    for c in 0..3 {
                        rows.push(Row { on: vec![(3 * slot[i] + c, 1.0)], target: q[c] - m.p[i][c], w: PIN_WEIGHT });
                    }
                }
            }
            solve(&rows, &lap, lambda * stiffer, &mut d);
        }
        if li + kept >= all.len() {
            let mut p = m.p.clone();
            for (s, &i) in free.iter().enumerate() {
                p[i] = add(m.p[i], [d[3 * s], d[3 * s + 1], d[3 * s + 2]]);
            }
            stages.push(p);
        }
    }
    Fit { stages }
}

/// The skin triangles that face the other way after the fit than before it: in the pulled skin, and elsewhere in the zone.
fn turned(m: &Mesh, p: &[V3]) -> [usize; 2] {
    let flipped: Vec<&[u32; 3]> = m
        .t
        .iter()
        .filter(|f| f.iter().any(|&i| m.zone[i as usize] > 0.02) && f.iter().all(|&i| !m.hidden[i as usize]))
        .filter(|f| {
            let [a, b, c] = f.map(|i| i as usize);
            let (n0, n1) = (cross(sub(m.p[b], m.p[a]), sub(m.p[c], m.p[a])), cross(sub(p[b], p[a]), sub(p[c], p[a])));
            dot(n0, n1) < 0.0
        })
        .collect();
    let pulled = flipped.iter().filter(|f| f.iter().all(|&i| m.pulled[i as usize])).count();
    [pulled, flipped.len() - pulled]
}

fn write_obj(path: &PathBuf, p: &[V3], t: &[[u32; 3]]) {
    let mut s = String::new();
    for v in p {
        s += &format!("v {:.7} {:.7} {:.7}\n", v[0], v[1], v[2]);
    }
    for f in t {
        s += &format!("f {} {} {}\n", f[0] + 1, f[1] + 1, f[2] + 1);
    }
    std::fs::write(path, s).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let input = Input::open(&PathBuf::from(&args[1]).join("input"));
    let out = PathBuf::from(&args[2]);
    std::fs::create_dir_all(&out).unwrap();
    let mesh = input.head_mesh();
    let n = mesh.merged_count();
    let base_frame = Frame::from_eyes(mesh.eyes);
    let local: Vec<V3> = mesh.first.iter().map(|&i| base_frame.local(mesh.base[i as usize])).collect();
    // the top of the face on the base head: from 12 mm below the eyes up to 75 mm above them, out to 62 mm from the middle, and in
    // front of 40 mm behind the eyes, each border faded over 12 to 15 mm. The nose is validated (decision 80), so it is held, and the
    // skin within 6 mm of it fades in.
    let nose = 1 + head_sliders::mesh::ZONES.iter().position(|z| *z == "nose").unwrap() as u8;
    // with CEILING_NOSE_FREE=<mm>, the top <mm> of the nose's zone is not held and follows the brow: holding it creased the skin where
    // the glabella moved onto KOTOR's and the nose's top row stayed (pmha02 and Jolee, David on 2026-11-25)
    let nose_top = (0..n).filter(|&g| mesh.zone[mesh.first[g] as usize] == nose).map(|g| local[g][1]).fold(f64::NEG_INFINITY, f64::max);
    let nose_free: f64 = std::env::var("CEILING_NOSE_FREE").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let on_nose: Vec<bool> = (0..n).map(|g| mesh.zone[mesh.first[g] as usize] == nose && local[g][1] <= nose_top - nose_free).collect();
    // `keep` only asks the smoothing to hold a vertex still. It covers the lid's edge and a ring round each eye, which a free fit must
    // move, so it is not held within `EYE_REACH` of the base head's eyes.
    let base_eyes = mesh.eyes.map(|e| base_frame.local(e));
    let near_eye = |p: V3| base_eyes.iter().any(|e| (p[0] - e[0]).hypot(p[1] - e[1]) < EYE_REACH);
    let mut held: Vec<bool> = (0..n).map(|g| mesh.keep[mesh.first[g] as usize] && !mesh.hidden[g] && !near_eye(local[g])).collect();
    for g in 0..n {
        held[g] |= on_nose[g];
    }
    let dn = distances(&local, &on_nose);
    // with CEILING_RING set (a width in mm, 4 by default), the lid ring is held: the opening is a curve construction, fitted on its
    // own in link 8, and a free pull folded the ring's dense skin. The edge of the opening is the visible skin next to the hidden skin that fills it, and the skin
    // within 4 mm of that edge (or the width given) is held, fading in over as much again.
    let ring = std::env::var("CEILING_RING").is_ok();
    let ring_mm: f64 = std::env::var("CEILING_RING").ok().and_then(|v| v.parse().ok()).unwrap_or(4.0);
    let dring: Vec<f64> = if ring {
        let mut edge = vec![false; n];
        for t in &mesh.triangles {
            let g = t.map(|i| mesh.group[i as usize] as usize);
            if g.iter().any(|&x| mesh.hidden[x]) {
                for &x in &g {
                    edge[x] |= !mesh.hidden[x] && near_eye(local[x]);
                }
            }
        }
        distances(&local, &edge)
    } else {
        vec![f64::INFINITY; n]
    };
    if ring {
        for g in 0..n {
            held[g] |= mesh.keep[mesh.first[g] as usize] && !mesh.hidden[g] && dring[g] < ring_mm;
        }
    }
    // with CEILING_PULL_CORNER=<mm>, the skin within that distance of each opening's outer corner (on the base head, the edge vertex
    // furthest from the middle on each side) is pulled onto KOTOR's even nearer the edge than CEILING_PULL_FROM: there our skin stood
    // forward of KOTOR's and hid the end of the eyeball from the side (Bastila, pmhc01; top of the face, item 6). That skin wraps back
    // behind the eyeball's centre, so it is pulled even where the front view cannot see it
    let corner_mm: Option<f64> = std::env::var("CEILING_PULL_CORNER").ok().and_then(|v| v.parse::<f64>().ok());
    let mut corner_g: Vec<usize> = Vec::new();
    let near_corner: Vec<bool> = match corner_mm {
        Some(mm) => {
            let mut edge = vec![false; n];
            for t in &mesh.triangles {
                let g = t.map(|i| mesh.group[i as usize] as usize);
                if g.iter().any(|&x| mesh.hidden[x]) {
                    for &x in &g {
                        edge[x] |= !mesh.hidden[x] && near_eye(local[x]);
                    }
                }
            }
            corner_g = [1.0, -1.0]
                .iter()
                .filter_map(|&s| (0..n).filter(|&g| edge[g] && local[g][0] * s > 0.0).max_by(|&a, &b| (local[a][0] * s).total_cmp(&(local[b][0] * s))))
                .collect();
            let corners: Vec<V3> = corner_g.iter().map(|&g| local[g]).collect();
            let near: Vec<bool> = (0..n).map(|g| corners.iter().any(|&c| length(sub(local[g], c)) < mm)).collect();
            if std::env::var("CEILING_DEBUG").is_ok() {
                eprintln!("corners {corners:?}: {} vertices near, {} of them free of the ring", near.iter().filter(|&&x| x).count(), (0..n).filter(|&g| near[g] && dring[g] >= 1.0).count());
            }
            near
        }
        None => vec![false; n],
    };
    // with CEILING_TOP=<mm>, the zone fades out over the 15 mm below that height above the eyes' line instead of below 90 mm, so that the
    // fit reaches the top of the forehead; the split keeps the zone of 90 mm, so the split mesh does not change
    let zone_to = |top: f64| -> Vec<f64> {
        (0..n)
            .map(|g| {
                if held[g] {
                    return 0.0;
                }
                let p = local[g];
                smoothstep(dn[g] / 6.0) * smoothstep((p[1] + 27.0) / 15.0) * smoothstep((top - p[1]) / 15.0) * smoothstep((74.0 - p[0].abs()) / 12.0)
                    * smoothstep((p[2] + 40.0) / 15.0) * smoothstep((dring[g] - ring_mm) / ring_mm)
            })
            .collect()
    };
    let zone = zone_to(std::env::var("CEILING_TOP").ok().and_then(|v| v.parse().ok()).unwrap_or(90.0));
    let split_zone = zone_to(90.0);
    // with CEILING_BAND="<mm>,<times>", the bend penalty is that many times stronger on the skin within <mm> of the opening's edge (fading
    // out over half as much again), where the fits folded under the brow, 5 to 7 mm above the opening
    let stiff: Vec<f64> = match std::env::var("CEILING_BAND") {
        Ok(t) => {
            let b: Vec<f64> = t.split(',').map(|x| x.parse().unwrap()).collect();
            (0..n).map(|g| 1.0 + (b[1] - 1.0) * smoothstep((1.5 * b[0] - dring[g]) / (0.5 * b[0]))).collect()
        }
        Err(_) => vec![1.0; n],
    };
    let tris: Vec<[u32; 3]> = mesh
        .triangles
        .iter()
        .map(|t| t.map(|i| mesh.group[i as usize]))
        .filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2])
        .collect();
    // CEILING_SPLIT_BOX="<x>,<y>,<z>" splits only the edges whose two ends lie within <x> mm of the middle, below <y> and in front of <z> on
    // the base head (the head frame, mm), such as "32,-85,-50" for the chin and the underside of the chin
    let region: Vec<bool> = match std::env::var("CEILING_SPLIT_BOX") {
        Ok(t) => {
            let b: Vec<f64> = t.split(',').map(|x| x.parse().unwrap()).collect();
            local.iter().map(|p| p[0].abs() <= b[0] && p[1] <= b[1] && p[2] >= b[2]).collect()
        }
        Err(_) => vec![true; n],
    };
    let region: Vec<bool> = (0..n).map(|g| region[g] && split_zone[g] >= 0.5).collect();
    // which merged vertices are hidden (inside the eye opening and the mouth), kept still by the smoothing, their zone of `mesh::ZONES` (counted from 1), and held, for `top_v4`
    std::fs::write(
        out.join("flags.json"),
        serde_json::json!({ "hidden": (0..n).map(|g| mesh.hidden[g]).collect::<Vec<bool>>(), "keep": (0..n).map(|g| mesh.keep[mesh.first[g] as usize]).collect::<Vec<bool>>(), "label": (0..n).map(|g| mesh.zone[mesh.first[g] as usize]).collect::<Vec<u8>>(), "held": held, "zone": zone }).to_string(),
    )
    .unwrap();
    let names: Vec<String> = std::env::var("CEILING_HEADS").expect("CEILING_HEADS").split(',').map(str::to_string).collect();
    let splits: i32 = std::env::var("CEILING_SPLITS").ok().and_then(|s| s.parse().ok()).unwrap_or(2);
    let rows = parallel(names.len(), threads(), |hi| {
        let name = &names[hi];
        let eyes = input.points(&format!("heads/{name}/eyes"));
        let frame = head_sliders::measure::head_frame([eyes[0], eyes[1]]);
        // CEILING_START names a folder of viewer 2's builds (`<head>.bin`, from `v2build.mjs`), so that the fit joins the rest of the head
        // as viewer 2 shows it
        let start = match std::env::var("CEILING_START") {
            Ok(dir) => {
                let b = std::fs::read(PathBuf::from(dir).join(format!("{name}.bin"))).unwrap();
                let flat: Vec<f64> = b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f64).collect();
                mesh.merge(&flat.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect::<Vec<V3>>())
            }
            Err(_) => mesh.merge(&input.points(&format!("heads/{name}/fit_smooth"))),
        };
        let p0: Vec<V3> = start.iter().map(|&q| frame.local(q)).collect();
        // KOTOR's eyeballs in the head's frame, with their radius from `CEILING_EYES` (`kotor_eyes.json`) when it is given
        let k_eyes: Vec<(V3, f64)> = {
            let radii: Option<Vec<f64>> = std::env::var("CEILING_EYES").ok().map(|path| {
                let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
                v[name.as_str()].as_array().map(|a| a.iter().map(|e| e["radius"].as_f64().unwrap() * frame.scale).collect()).unwrap_or_default()
            });
            eyes.iter().enumerate().map(|(i, &e)| (frame.local(e), radii.as_ref().and_then(|r| r.get(i).copied()).unwrap_or(EYE_RADIUS))).collect()
        };
        // our skin seen from the front: a vertex is hidden by our own skin in front of it, or lies behind the centre of the eye (KOTOR's
        // eye centre, where the fit puts our eyeball), as the lining of our socket does
        let o_tri: Vec<[V3; 3]> = tris.iter().filter(|f| f.iter().all(|&i| !mesh.hidden[i as usize])).map(|f| f.map(|i| p0[i as usize])).collect();
        // with CEILING_PULL_FROM=<mm>, the skin nearer the opening's edge than that moves only with the smoothing and is not pulled onto
        // KOTOR's: with the ring held, the fits folded where the moved skin met the held ring, 1.5 to 3 mm above the opening
        let pull_from: f64 = std::env::var("CEILING_PULL_FROM").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
        let pulled: Vec<bool> =
            (0..n)
                .map(|g| zone[g] >= 0.9 && !mesh.hidden[g] && (near_corner[g] || (dring[g] >= pull_from && !hidden(p0[g], &o_tri, &k_eyes, false))))
                .collect();
        if std::env::var("CEILING_DEBUG").is_ok() {
            eprintln!("{name}: {} corner vertices pulled, {} in the corner with a zone weight under 0.9", (0..n).filter(|&g| near_corner[g] && pulled[g]).count(), (0..n).filter(|&g| near_corner[g] && zone[g] < 0.9).count());
        }
        let base = Mesh {
            stiff: stiff.clone(),
            p: p0,
            t: tris.clone(),
            zone: zone.clone(),
            hidden: (0..n).map(|g| mesh.hidden[g]).collect(),
            held: held.clone(),
            pulled,
        };
        let kotor_v = input.points(&format!("heads/{name}/kotor_v"));
        let kotor_f = input.triangles(&format!("heads/{name}/kotor_f"));
        let skin: Option<Vec<bool>> =
            input.has(&format!("extra/heads/{name}/kotor_skin")).then(|| input.u8s(&format!("extra/heads/{name}/kotor_skin")).iter().map(|&s| s != 0).collect());
        let kl: Vec<V3> = kotor_v.iter().map(|&q| frame.local(q)).collect();
        // KOTOR's skin flag comes from the texture's colour, and the dark painted brows left the brow ridge out of the fit (Jolee's and
        // pfhc02's outer brow stayed 3 to 4 mm behind KOTOR's). With CEILING_BROW_SKIN=<low>,<high> every vertex between those heights
        // above the eyes' line counts as skin.
        let brow_skin: Option<(f64, f64)> = std::env::var("CEILING_BROW_SKIN").ok().map(|t| {
            let b: Vec<f64> = t.split(',').map(|x| x.parse().unwrap()).collect();
            (b[0], b[1])
        });
        // with CEILING_PULL_CORNER, KOTOR's skin near each outer corner (this head's own corner on its start) counts as skin, under the
        // painted liner and lashes, and is kept although the front view cannot see it, since it wraps back past the eyeball
        let head_corners: Vec<V3> = corner_g.iter().map(|&g| base.p[g]).collect();
        let at_corner = |q: V3| corner_mm.is_some_and(|mm| head_corners.iter().any(|&c| length(sub(q, c)) < mm));
        let is_skin = |i: u32| {
            skin.as_ref().is_none_or(|s| s[i as usize]) || brow_skin.is_some_and(|(lo, hi)| (lo..=hi).contains(&kl[i as usize][1])) || at_corner(kl[i as usize])
        };
        // KOTOR's skin near the pulled skin: within its box, widened by 3 mm
        let near: Vec<V3> = (0..n).filter(|&i| base.pulled[i]).map(|i| base.p[i]).collect();
        let lo = [0, 1, 2].map(|a| near.iter().map(|q| q[a]).fold(f64::INFINITY, f64::min) - 3.0);
        let hi_ = [0, 1, 2].map(|a| near.iter().map(|q| q[a]).fold(f64::NEG_INFINITY, f64::max) + 3.0);
        let inside = |q: V3| (0..3).all(|a| q[a] >= lo[a] && q[a] <= hi_[a]);
        // with CEILING_HAIR=<folder of KOTOR's hair parts>, the bald references' hair rule (`bald::tools::hair_faces`) says which of
        // KOTOR's triangles are skin instead of the colour flag: KOTOR's forehead triangles are large and span the skin and the painted
        // hair, so the colour flag left the forehead above 35 to 55 mm out of the fit
        let hair_rule: Option<Vec<bool>> = std::env::var("CEILING_HAIR").ok().map(|dir| {
            let k = head_sliders::bald::tools::kotor(&input, std::path::Path::new(&dir), name);
            head_sliders::bald::tools::hair_faces(&input, name, &k)
        });
        let all_k: Vec<[V3; 3]> = kotor_f
            .iter()
            .enumerate()
            .filter(|(fi, f)| match &hair_rule {
                Some(h) => !h[*fi] || f.iter().all(|&i| is_skin(i)),
                None => f.iter().all(|&i| is_skin(i)),
            })
            .map(|(_, f)| f.map(|i| kl[i as usize]))
            .collect();
        // KOTOR's pocket behind each eyeball is left out: a triangle whose middle is hidden from the front by KOTOR's other skin or eyeball
        let k_tri: Vec<[V3; 3]> = all_k
            .iter()
            .filter(|t| t.iter().any(|&q| inside(q)))
            .filter(|t| {
                let m = scale(add(add(t[0], t[1]), t[2]), 1.0 / 3.0);
                at_corner(m) || !hidden(m, &all_k, &k_eyes, true)
            })
            .copied()
            .collect();
        // with CEILING_HAIRLINE=<folder of `top_v4/hairline.py`'s `<head>.json`>, KOTOR's surface above the head's hairline is left out:
        // tufts and plates of hair are part of some heads' face mesh, and the fit pulled the forehead into them
        let hairline: Option<(Vec<f64>, Vec<f64>)> = std::env::var("CEILING_HAIRLINE").ok().and_then(|dir| {
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(PathBuf::from(dir).join(format!("{name}.json"))).ok()?).ok()?;
            let col = |k: &str| v[k].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect::<Vec<f64>>();
            let (x, y) = (col("x"), col("y"));
            (!x.is_empty()).then_some((x, y))
        });
        let above_hairline = |p: V3| {
            hairline.as_ref().is_some_and(|(xs, ys)| {
                let k = xs.partition_point(|&x| x < p[0]);
                let y = if k == 0 {
                    ys[0]
                } else if k == xs.len() {
                    ys[k - 1]
                } else {
                    let t = (p[0] - xs[k - 1]) / (xs[k] - xs[k - 1]);
                    ys[k - 1] + t * (ys[k] - ys[k - 1])
                };
                p[1] > y
            })
        };
        let mut samples = Vec::new();
        for t in &k_tri {
            let c = scale(add(add(t[0], t[1]), t[2]), 1.0 / 3.0);
            if !inside(c) {
                continue;
            }
            let nrm = normal(t[0], t[1], t[2]);
            let edge = length(sub(t[1], t[0])).max(length(sub(t[2], t[1]))).max(length(sub(t[0], t[2])));
            let k = (edge / SAMPLE).ceil().max(1.0) as usize;
            for a in 0..=k {
                for b in 0..=(k - a) {
                    let (u, v) = (a as f64 / k as f64, b as f64 / k as f64);
                    let q = add(t[0], add(scale(sub(t[1], t[0]), u), scale(sub(t[2], t[0]), v)));
                    if !above_hairline(q) {
                        samples.push((q, nrm));
                    }
                }
            }
        }
        let world = |p: &[V3]| -> Vec<V3> { p.iter().map(|&q| frame.world(q)).collect() };
        // CEILING_PINS names a folder of `<head>.json` files, each a list of [merged vertex, x, y, z] in the fit's frame (metres)
        let pins: Vec<(usize, V3)> = std::env::var("CEILING_PINS")
            .ok()
            .and_then(|dir| std::fs::read_to_string(PathBuf::from(dir).join(format!("{name}.json"))).ok())
            .map(|t| serde_json::from_str::<Vec<[f64; 4]>>(&t).unwrap().iter().map(|r| (r[0] as usize, frame.local([r[1], r[2], r[3]]))).collect())
            .unwrap_or_default();
        write_obj(&out.join(format!("{name}_start.obj")), &world(&base.p), &base.t);
        let mut row = serde_json::Map::new();
        let mut m = base;
        for level in 0..splits {
            if level > 0 {
                let (next, parents) = split(&m, &region);
                m = next;
                std::fs::write(out.join(format!("split{level}_parents.json")), serde_json::to_string(&parents).unwrap()).unwrap();
            }
            // a split halves the edges, which weakens the bend penalty by 4 at each vertex and adds 4 times the pulls, so it is made 16 times
            // stiffer to ask for the same smoothness of the skin
            let f = fit(&m, &k_tri, &samples, 16f64.powi(level), if level == 0 { &pins } else { &[] });
            for (si, p) in f.stages.iter().enumerate() {
                let all = lambdas();
                let lambda = all[all.len() - f.stages.len() + si];
                write_obj(&out.join(format!("{name}_split{level}_l{lambda}.obj")), &world(p), &m.t);
                row.insert(format!("split{level}_l{lambda}"), serde_json::json!({ "turned": turned(&m, p), "vertices": m.p.len() }));
            }
        }
        eprintln!("{name} done");
        (name.clone(), serde_json::Value::Object(row))
    });
    let doc: serde_json::Map<String, serde_json::Value> = rows.into_iter().collect();
    std::fs::write(out.join("summary.json"), serde_json::to_string_pretty(&doc).unwrap()).unwrap();
}
