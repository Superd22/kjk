//! How close our head mesh can come to KOTOR's noses when every vertex of the nose is free, with no slider in the way.
//!
//! Usage: `nose_ceiling <data> <heads.bin> <out.json> [<obj folder>]`. `heads.bin` is a dump of viewer 2's build, in the manifest's
//! order. Each head's nose is pulled onto KOTOR's own surface, vertex by vertex, kept smooth by a penalty on the bend of the movement,
//! on our mesh as it is and on the same mesh with the nose's triangles split once and twice. Each result is read with the nose
//! slices and scored shape-only against KOTOR's, so the gap that is left on our mesh is the most any slider could ever win, and the
//! gap left on the split mesh says how much of that is the mesh's fault.

use head_sliders::heads::{World, parallel, threads};
use head_sliders::measure::Surface;
use head_sliders::mesh::input::Input;
use head_sliders::nose_slices::{levels, read_levels, shape_only, shape_only_lines};
use head_sliders::{V3, add, cross, dot, length, normalize, scale, sub};
use std::collections::HashMap;
use std::path::PathBuf;

/// The bend penalties, from stiff to loose. Each is run `ROUNDS` times, and the results of the last `KEPT` are scored.
const LAMBDAS: [f64; 6] = [30.0, 10.0, 3.0, 1.0, 0.3, 0.1];
const KEPT: usize = 4;
const ROUNDS: usize = 6;
/// A pair of points further apart than this, or facing more than `FACING` apart, is not used (mm, cosine).
const REACH: f64 = 6.0;
const FACING: f64 = 0.3;
/// The spacing of the points sampled on KOTOR's surface (mm).
const SAMPLE: f64 = 0.5;
const CELL: f64 = 2.0;

/// The nose itself, in the head's frame (mm): within 10 mm of the middle down to 8 mm below the eye line, beside the eyes' inner
/// corners; within 16 mm down the bridge to 20 mm below it, so the bridge's sides run on into the cheek; and within 22 mm at the
/// wings. Only its skin is pulled onto KOTOR's, so that the eyes' corners and the cheeks, which our head and KOTOR's place differently,
/// do not drag the fit, and only its triangles count as turned for the verdict.
fn on_nose(p: V3) -> bool {
    p[1] <= 6.0 && p[0].abs() <= if p[1] > -8.0 { 10.0 } else if p[1] > -20.0 { 16.0 } else { 22.0 }
}

struct Mesh {
    p: Vec<V3>,
    t: Vec<[u32; 3]>,
    zone: Vec<f64>,
    hidden: Vec<bool>,
    held: Vec<bool>,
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
                        if !seen.insert(i) || dot(normals[i as usize], n) < FACING {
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
fn split(m: &Mesh) -> Mesh {
    let mut p = m.p.clone();
    let (mut zone, mut hidden, mut held) = (m.zone.clone(), m.hidden.clone(), m.held.clone());
    let mut mids: HashMap<(u32, u32), u32> = HashMap::new();
    let mut mid = |a: u32, b: u32| -> Option<u32> {
        let (a, b) = (a.min(b), a.max(b));
        if m.zone[a as usize] < 0.5 || m.zone[b as usize] < 0.5 || m.held[a as usize] || m.held[b as usize] {
            return None;
        }
        Some(*mids.entry((a, b)).or_insert_with(|| {
            p.push(scale(add(m.p[a as usize], m.p[b as usize]), 0.5));
            zone.push(0.5 * (m.zone[a as usize] + m.zone[b as usize]));
            hidden.push(m.hidden[a as usize] || m.hidden[b as usize]);
            held.push(false);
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
    Mesh { p, t, zone, hidden, held }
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

/// Pulls the nose of `m` onto KOTOR's surface `k` (both in the head's frame, mm).
fn fit(m: &Mesh, k_tri: &[[V3; 3]], k_samples: &[(V3, V3)], stiffer: f64) -> Fit {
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
    // the nostril's rim, skin beside the hidden inside of the nostril that faces down into it: KOTOR's nostrils are open holes, and
    // pulling that rim onto the hole's walls creases it, so it follows its neighbours instead. Rim skin that faces forward or to the
    // side, such as the outer end of each wing, is still pulled.
    let start_normals = vertex_normals(&m.p, &m.t);
    let rim: Vec<bool> = (0..m.p.len()).map(|i| !m.hidden[i] && nb[i].iter().any(|&j| m.hidden[j]) && start_normals[i][1] < -0.3).collect();
    let data: Vec<bool> = (0..m.p.len()).map(|i| m.zone[i] >= 0.9 && !m.hidden[i] && !rim[i] && !m.held[i] && on_nose(m.p[i])).collect();
    // the bend of the movement at each vertex that is free or touches a free one, with the held vertices' movement at nothing
    let lap: Vec<Vec<(usize, f64)>> = (0..m.p.len())
        .filter(|&i| slot[i] != usize::MAX || nb[i].iter().any(|&j| slot[j] != usize::MAX))
        .filter(|&i| !nb[i].is_empty())
        .map(|i| {
            let w = 1.0 / nb[i].len() as f64;
            let mut row: Vec<(usize, f64)> = Vec::new();
            if slot[i] != usize::MAX {
                row.push((slot[i], 1.0));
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
    for (li, &lambda) in LAMBDAS.iter().enumerate() {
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
            let ours: Vec<usize> = (0..m.t.len()).filter(|&f| m.t[f].iter().all(|&i| !m.hidden[i as usize] && !rim[i as usize]) && m.t[f].iter().any(|&i| data[i as usize])).collect();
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
            solve(&rows, &lap, lambda * stiffer, &mut d);
        }
        if li + KEPT >= LAMBDAS.len() {
            let mut p = m.p.clone();
            for (s, &i) in free.iter().enumerate() {
                p[i] = add(m.p[i], [d[3 * s], d[3 * s + 1], d[3 * s + 2]]);
            }
            stages.push(p);
        }
    }
    Fit { stages }
}

/// The skin triangles that face the other way after the fit than before it: on the nose itself, and elsewhere in its zone.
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
    let nose = flipped.iter().filter(|f| f.iter().all(|&i| on_nose(m.p[i as usize]))).count();
    [nose, flipped.len() - nose]
}

fn write_obj(path: &PathBuf, p: &[V3], t: &[[u32; 3]]) {
    let mut s = String::new();
    for v in p {
        s += &format!("v {:.4} {:.4} {:.4}\n", v[0], v[1], v[2]);
    }
    for f in t {
        s += &format!("f {} {} {}\n", f[0] + 1, f[1] + 1, f[2] + 1);
    }
    std::fs::write(path, s).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data = PathBuf::from(&args[1]);
    let input = Input::open(&data.join("input"));
    let world = World::load(&input, head_sliders::feature::by_key("nose").unwrap());
    let mesh = &world.mesh;
    let bytes = std::fs::read(&args[2]).unwrap();
    let flat: Vec<f64> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f64).collect();
    let vc = mesh.base.len();
    assert_eq!(flat.len(), world.heads.len() * vc * 3, "the dump does not hold every head");
    let obj = args.get(4).map(PathBuf::from);
    if let Some(o) = &obj {
        std::fs::create_dir_all(o).unwrap();
    }
    let export = std::env::var("CEILING_EXPORT").ok().map(PathBuf::from);
    let root_flat: Option<Vec<f64>> = std::env::var("CEILING_ROOT")
        .ok()
        .map(|p| std::fs::read(p).unwrap().chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f64).collect());
    if let Some(dir) = &export {
        std::fs::create_dir_all(dir).unwrap();
        let f = &world.heads[0].frame;
        let meta = serde_json::json!({
            "merged": mesh.merged_count(),
            "group": mesh.group,
            "first": mesh.first,
            "hidden": (0..mesh.merged_count()).map(|g| mesh.hidden[g]).collect::<Vec<_>>(),
            "held": (0..mesh.merged_count()).map(|g| mesh.keep[mesh.first[g] as usize] && !mesh.hidden[g]).collect::<Vec<_>>(),
            "zone": world.zone.weight,
            "lambdas": LAMBDAS[LAMBDAS.len() - KEPT..].to_vec(),
            "frame": { "origin": f.origin, "axes": f.axes, "scale": f.scale },
            "frames_differ": world.heads.iter().any(|h| h.frame.origin != f.origin || h.frame.axes != f.axes || h.frame.scale != f.scale),
            "heads": world.heads.iter().map(|h| h.name.clone()).collect::<Vec<_>>(),
        });
        std::fs::write(dir.join("meta.json"), meta.to_string()).unwrap();
    }
    let only: Option<Vec<String>> = std::env::var("CEILING_HEADS").ok().map(|s| s.split(',').map(str::to_string).collect());
    let picked: Vec<usize> = (0..world.heads.len()).filter(|&i| only.as_ref().is_none_or(|o| o.contains(&world.heads[i].name))).collect();
    let n = mesh.merged_count();
    let tris: Vec<[u32; 3]> = mesh
        .triangles
        .iter()
        .map(|t| t.map(|i| mesh.group[i as usize]))
        .filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2])
        .collect();
    if let Some(dir) = &export {
        std::fs::write(dir.join("triangles.json"), serde_json::json!(tris).to_string()).unwrap();
    }
    let rows = parallel(picked.len(), threads(), |pi| {
        let hi = picked[pi];
        let h = &world.heads[hi];
        let all: Vec<V3> = flat[hi * vc * 3..(hi + 1) * vc * 3].chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
        let merged = mesh.merge(&all);
        let base = Mesh {
            p: merged.iter().map(|&q| h.frame.local(q)).collect(),
            t: tris.clone(),
            zone: world.zone.weight.clone(),
            hidden: (0..n).map(|g| mesh.hidden[g]).collect(),
            held: (0..n).map(|g| mesh.keep[mesh.first[g] as usize] && !mesh.hidden[g]).collect(),
        };
        let kl: Vec<V3> = h.kotor_v.iter().map(|&q| h.frame.local(q)).collect();
        let skin = |i: u32| h.kotor_skin.as_ref().is_none_or(|s| s[i as usize]);
        // KOTOR's skin near our nose: within the box of our nose's zone, widened by 3 mm
        let near_nose: Vec<V3> = (0..n).filter(|&i| base.zone[i] >= 0.9 && on_nose(base.p[i])).map(|i| base.p[i]).collect();
        let lo = [0, 1, 2].map(|a| near_nose.iter().map(|q| q[a]).fold(f64::INFINITY, f64::min) - 3.0);
        let hi_ = [0, 1, 2].map(|a| near_nose.iter().map(|q| q[a]).fold(f64::NEG_INFINITY, f64::max) + 3.0);
        let inside = |q: V3| (0..3).all(|a| q[a] >= lo[a] && q[a] <= hi_[a]);
        let k_all: Vec<[V3; 3]> = h.kotor_f.iter().filter(|f| f.iter().all(|&i| skin(i))).map(|f| f.map(|i| kl[i as usize])).collect();
        let k_tri: Vec<[V3; 3]> = k_all.iter().copied().filter(|t| t.iter().any(|&q| inside(q))).collect();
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
                    samples.push((add(t[0], add(scale(sub(t[1], t[0]), u), scale(sub(t[2], t[0]), v))), nrm));
                }
            }
        }
        let read = |p: &[V3], t: &[[u32; 3]]| read_levels(&Surface::from_local(t.iter().map(|f| f.map(|i| p[i as usize])).collect()));
        let kotor = read_levels(&Surface::from_local(k_all.clone()));
        let score = |r: &Option<Vec<Option<head_sliders::nose_slices::Slice>>>| -> serde_json::Value {
            let mut out = serde_json::Map::new();
            for (li, l) in levels().iter().enumerate() {
                let v = match (&kotor, r) {
                    (Some(k), Some(o)) => match (&k[li], &o[li]) {
                        (Some(ks), Some(os)) => {
                            let s = shape_only(ks, os, l.depth);
                            serde_json::json!({ "shape": s.gap, "scale": s.scale, "outline": os.outline() })
                        }
                        _ => serde_json::Value::Null,
                    },
                    _ => serde_json::Value::Null,
                };
                out.insert(l.key.into(), v);
            }
            serde_json::Value::Object(out)
        };
        let mut row = serde_json::Map::new();
        row.insert("live".into(), score(&read(&base.p, &base.t)));
        if let Some(k) = &kotor {
            let mut ko = serde_json::Map::new();
            for (li, l) in levels().iter().enumerate() {
                if let Some(s) = &k[li] {
                    let (a, b) = (s.half(0), s.half(1));
                    let wob = if a.len() > 2 && b.len() > 2 { shape_only_lines(&a, &b, l.depth).gap } else { f64::NAN };
                    ko.insert(l.key.into(), serde_json::json!({ "outline": s.outline(), "own_sides": wob }));
                }
            }
            row.insert("kotor".into(), serde_json::Value::Object(ko));
        }
        let mut m = base;
        let mut counts = Vec::new();
        let splits: i32 = std::env::var("CEILING_SPLITS").ok().and_then(|s| s.parse().ok()).unwrap_or(3);
        for level in 0..splits {
            if level > 0 {
                m = split(&m);
            }
            // a split halves the edges, which weakens the bend penalty by 4 at each vertex and adds 4 times the pulls, so it is made 16 times
            // stiffer to ask for the same smoothness of the skin
            let f = fit(&m, &k_tri, &samples, 16f64.powi(level));
            if let (0, Some(dir)) = (level, &export) {
                // the head's live and root-only builds, then each kept fit, every merged vertex in the head's frame (mm), as float32
                let root_all: Vec<V3> = root_flat.as_ref().unwrap()[hi * vc * 3..(hi + 1) * vc * 3].chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
                let root_local: Vec<V3> = mesh.merge(&root_all).iter().map(|&q| h.frame.local(q)).collect();
                let mut out: Vec<u8> = Vec::new();
                for p in [&m.p, &root_local].into_iter().chain(f.stages.iter()) {
                    for v in p.iter() {
                        for c in v {
                            out.extend_from_slice(&(*c as f32).to_le_bytes());
                        }
                    }
                }
                std::fs::write(dir.join(format!("{}.f32", h.name)), out).unwrap();
            }
            for (si, p) in f.stages.iter().enumerate() {
                let lambda = LAMBDAS[LAMBDAS.len() - KEPT + si];
                let mut s = score(&read(p, &m.t));
                s["turned"] = serde_json::json!(turned(&m, p));
                s["lambda"] = lambda.into();
                row.insert(format!("split{level}_l{lambda}"), s);
                if let Some(o) = &obj {
                    if si == KEPT - 1 || lambda == 1.0 {
                        write_obj(&o.join(format!("{}_split{level}_l{lambda}.obj", h.name)), p, &m.t);
                    }
                }
            }
            counts.push(m.p.len());
            if level == 0 {
                if let Some(o) = &obj {
                    write_obj(&o.join(format!("{}_live.obj", h.name)), &m.p, &m.t);
                    let mut kt = Vec::new();
                    let mut kp = Vec::new();
                    for t in &k_all {
                        let b = kp.len() as u32;
                        kp.extend_from_slice(t);
                        kt.push([b, b + 1, b + 2]);
                    }
                    write_obj(&o.join(format!("{}_kotor.obj", h.name)), &kp, &kt);
                }
            }
        }
        row.insert("vertices".into(), serde_json::json!(counts));
        eprintln!("{} done", h.name);
        (h.name.clone(), serde_json::Value::Object(row))
    });
    let doc: serde_json::Map<String, serde_json::Value> = rows.into_iter().collect();
    std::fs::write(&args[3], serde_json::to_string(&doc).unwrap()).unwrap();
}
