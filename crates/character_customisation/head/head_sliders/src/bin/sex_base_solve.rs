//! The sex-base test's solve (makehuman_test/sexbase_solve.py writes its inputs and reads its outputs). Usage: `sex_base_solve <bundle dir>`.
//!
//! A group of heads is solved again on its own base: each head's slider values, and one correction of the fixed bases shared by the
//! group. A head is today's build, plus the group's base move, plus the correction, plus each slider's movement times its change. Its
//! target is KOTOR's surface, read point to plane at the closest point of a dense sampling, found again in each of `iter` rounds. The
//! changes are held in each slider's range, pulled toward 0 by each column's ridge, and every vertex's change counts `hold_w` per mm^2
//! against the mean squared gap. A slider with two sides keeps only its larger one. After all heads, the correction grows by the mean
//! leftover over the group along KOTOR's normals, smoothed and faded by `fadepin`, and the heads are solved again, `rounds` times.
//!
//! The bundle holds `meta.json` and little-endian arrays: `A.f64` (vertex, axis, column), `lo.f64`, `hi.f64`, `ridge.f64`, `owner.u32`,
//! `side.i32`, `skin.u8`, `tris.u32`, `nb_ptr.u32`, `nb.u32`, `fadepin.f64`, and per head, concatenated in the order of `meta.json`:
//! `x0.f64`, `today.f64`, `sexmove.f64`, `eyes.f64`, `kv.f64`, `kt.u32` and `kfill.u8`. It writes `dx.f64` (per head, per column), `dF.f64` and
//! `log.json`.
//!
//! A bundle may also hold point targets for single vertices (`lm.f64`, five numbers per target: the merged vertex, its target x, y and z
//! in mm and its weight; `lm_n.u32`, how many targets each head has, in the order of `meta.json`). Each target pulls its vertex to the
//! point, with the head's mean of weight times squared distance counted `lm_w` against the mean squared gap. The MakeHuman-only test
//! uses them for the eyes, whose opening KOTOR paints instead of modelling.
//!
//! A bundle may also hold `broad.u32`, a list of merged vertices, each written as the vertex, the number of vertices round it and those
//! vertices. When `broad_w` is over 0, each head's total change counts `broad_w` times the mean over the list of how far each vertex's
//! change moves it in or out of the skin beyond the mean change of the vertices round it. It is the crumple below, read over a wider
//! patch than the vertex's own neighbours, so it holds back a bulge a few mm wide that the crumple does not see. The MakeHuman-only test
//! uses it under the lower lids (reading 141). An optional `fixed.u8` (one byte per column) keeps the columns marked 1 at each head's
//! starting value, so a solve can start from a solved set and change only some sliders. An optional `broad_cols.u8` (one byte per column) limits it to the columns marked 1, so
//! the sliders that are not marked may still bulge the patch.
//!
//! A bundle may also hold `crumple.u8`, a mask of the merged vertices round the eyes. When `crumple_w` is over 0, each head's total
//! change counts `crumple_w` times the mean over the mask of its crumple squared (mm^2): how far each masked vertex's change moves it in
//! or out of the skin, along the head's normal, beyond the mean change of its neighbours. That is reading 137, so a solve that chases the
//! eye targets with many sliders at once is held back from crumpling the lids, while each slider can still move far. The mask's value is
//! each vertex's weight: a vertex marked 4 counts 4 times. The skin below the lower lid gets a larger weight, which keeps bags from
//! forming there (readings 25 and 139).

use nalgebra::{DMatrix, DVector};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Deserialize)]
struct Meta {
    n0: usize,
    cols: usize,
    rounds: usize,
    iter: usize,
    fill_w: f64,
    match_mm: f64,
    eye_mm: f64,
    smooth: usize,
    hold_w: f64,
    step: f64,
    #[serde(default)]
    lm_w: f64,
    #[serde(default)]
    bend_w: f64,
    #[serde(default)]
    crumple_w: f64,
    #[serde(default)]
    broad_w: f64,
    #[serde(default)]
    clear_w: f64,
    #[serde(default)]
    clear_mm: f64,
    /// The least cosine between our normal and KOTOR's for a match on the vertices of `crumple.u8`; elsewhere it is 0.5.
    #[serde(default = "half")]
    eye_facing: f64,
    heads: Vec<HeadMeta>,
}

fn half() -> f64 {
    0.5
}

#[derive(Deserialize)]
struct HeadMeta {
    name: String,
    kv: usize,
    kt: usize,
}

fn bytes(dir: &Path, name: &str) -> Vec<u8> {
    std::fs::read(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}
fn f64s(dir: &Path, name: &str) -> Vec<f64> {
    bytes(dir, name).chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect()
}
fn u32s(dir: &Path, name: &str) -> Vec<u32> {
    bytes(dir, name).chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect()
}
fn i32s(dir: &Path, name: &str) -> Vec<i32> {
    bytes(dir, name).chunks_exact(4).map(|c| i32::from_le_bytes(c.try_into().unwrap())).collect()
}

type V = [f64; 3];
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: V) -> f64 {
    dot(a, a).sqrt()
}
fn at(v: &[f64], i: usize) -> V {
    [v[3 * i], v[3 * i + 1], v[3 * i + 2]]
}

/// KOTOR's surface sampled every `step` mm, as skull_lib.sample does, with each point's triangle normal turned away from a point inside
/// the head, its filled mark, and a grid for the closest point within `reach` mm.
struct Surface {
    p: Vec<V>,
    n: Vec<V>,
    fill: Vec<bool>,
    lo: V,
    cell: f64,
    dims: [usize; 3],
    start: Vec<u32>,
    items: Vec<u32>,
}

impl Surface {
    fn new(kv: &[f64], kt: &[u32], kfill: &[u8], step: f64, reach: f64) -> Self {
        let (mut p, mut n, mut fill) = (Vec::new(), Vec::new(), Vec::new());
        let inside = [0.0, -20.0, -70.0];
        let filled = kfill.iter().any(|&f| f != 0);
        for t in kt.chunks_exact(3) {
            let (a, b, c) = (at(kv, t[0] as usize), at(kv, t[1] as usize), at(kv, t[2] as usize));
            let e = norm(sub(b, a)).max(norm(sub(c, b))).max(norm(sub(a, c)));
            let k = ((e / step).ceil() as usize).max(1);
            let mut nn = cross(sub(b, a), sub(c, a));
            let l = norm(nn) + 1e-12;
            nn = [nn[0] / l, nn[1] / l, nn[2] / l];
            for w in 0..=k {
                for u in 0..=k - w {
                    let (u, w) = (u as f64 / k as f64, w as f64 / k as f64);
                    let q = [a[0] + u * (b[0] - a[0]) + w * (c[0] - a[0]), a[1] + u * (b[1] - a[1]) + w * (c[1] - a[1]), a[2] + u * (b[2] - a[2]) + w * (c[2] - a[2])];
                    let s = if dot(nn, sub(q, inside)) < 0.0 { -1.0 } else { 1.0 };
                    p.push(q);
                    n.push([s * nn[0], s * nn[1], s * nn[2]]);
                    fill.push(false);
                }
            }
        }
        if filled {
            // a point's filled mark is its nearest KOTOR vertex's
            let nv = kv.len() / 3;
            let vs: Vec<V> = (0..nv).map(|i| at(kv, i)).collect();
            let g = Grid::new(&vs, 3.0);
            for (q, f) in p.iter().zip(fill.iter_mut()) {
                *f = g.nearest(&vs, *q, f64::INFINITY).is_some_and(|(i, _)| kfill[i] != 0);
            }
        }
        let g = Grid::new(&p, reach / 4.0);
        Self { p, n, fill, lo: g.lo, cell: g.cell, dims: g.dims, start: g.start, items: g.items }
    }

    fn nearest(&self, q: V, reach: f64) -> Option<(usize, f64)> {
        nearest_in(&self.p, self.lo, self.cell, self.dims, &self.start, &self.items, q, reach)
    }
}

struct Grid {
    lo: V,
    cell: f64,
    dims: [usize; 3],
    start: Vec<u32>,
    items: Vec<u32>,
}

impl Grid {
    fn new(p: &[V], cell: f64) -> Self {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for q in p {
            for k in 0..3 {
                lo[k] = lo[k].min(q[k]);
                hi[k] = hi[k].max(q[k]);
            }
        }
        let dims = [0, 1, 2].map(|k| (((hi[k] - lo[k]) / cell) as usize + 1).max(1));
        let id = |q: &V| {
            let c = [0, 1, 2].map(|k| (((q[k] - lo[k]) / cell) as usize).min(dims[k] - 1));
            (c[2] * dims[1] + c[1]) * dims[0] + c[0]
        };
        let mut count = vec![0u32; dims[0] * dims[1] * dims[2] + 1];
        for q in p {
            count[id(q) + 1] += 1;
        }
        for i in 1..count.len() {
            count[i] += count[i - 1];
        }
        let mut fillp = count.clone();
        let mut items = vec![0u32; p.len()];
        for (i, q) in p.iter().enumerate() {
            let c = id(q);
            items[fillp[c] as usize] = i as u32;
            fillp[c] += 1;
        }
        Self { lo, cell, dims, start: count, items }
    }

    fn nearest(&self, p: &[V], q: V, reach: f64) -> Option<(usize, f64)> {
        nearest_in(p, self.lo, self.cell, self.dims, &self.start, &self.items, q, reach)
    }
}

/// The closest point to q within `reach` (infinite: anywhere), searching the grid's shells outward.
#[allow(clippy::too_many_arguments)]
fn nearest_in(p: &[V], lo: V, cell: f64, dims: [usize; 3], start: &[u32], items: &[u32], q: V, reach: f64) -> Option<(usize, f64)> {
    let c = [0, 1, 2].map(|k| ((q[k] - lo[k]) / cell).floor() as i64);
    let mut best: Option<(usize, f64)> = None;
    let max_r = if reach.is_finite() { (reach / cell).ceil() as i64 + 1 } else { dims.iter().copied().max().unwrap() as i64 + 1 };
    for r in 0..=max_r {
        // every cell at Chebyshev distance r from c
        for dz in -r..=r {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dy.abs()).max(dz.abs()) != r {
                        continue;
                    }
                    let cc = [c[0] + dx, c[1] + dy, c[2] + dz];
                    if (0..3).any(|k| cc[k] < 0 || cc[k] >= dims[k] as i64) {
                        continue;
                    }
                    let id = (cc[2] as usize * dims[1] + cc[1] as usize) * dims[0] + cc[0] as usize;
                    for &i in &items[start[id] as usize..start[id + 1] as usize] {
                        let d = norm(sub(p[i as usize], q));
                        if best.is_none_or(|(_, b)| d < b) {
                            best = Some((i as usize, d));
                        }
                    }
                }
            }
        }
        // a point in a cell further out is at least (r * cell) away
        if let Some((_, b)) = best
            && b <= r as f64 * cell
        {
            break;
        }
    }
    best.filter(|&(_, d)| d < reach)
}

/// min 1/2 x'Hx - b'x with lo <= x <= hi, by a primal active set: Newton steps on the free values, stopping at the first bound met,
/// and freeing the bound value whose gradient points most strongly inside.
fn box_qp(h: &DMatrix<f64>, b: &DVector<f64>, lo: &[f64], hi: &[f64]) -> DVector<f64> {
    let n = b.len();
    let mut x = DVector::from_iterator(n, (0..n).map(|i| 0.0f64.clamp(lo[i], hi[i])));
    // 0 free, -1 at its low end, 1 at its high end
    let mut st: Vec<i8> = (0..n).map(|i| if hi[i] - lo[i] < 1e-12 { -1 } else if x[i] <= lo[i] { -1 } else if x[i] >= hi[i] { 1 } else { 0 }).collect();
    for _ in 0..4 * n + 50 {
        let free: Vec<usize> = (0..n).filter(|&i| st[i] == 0).collect();
        let grad = h * &x - b;
        let mut p = DVector::zeros(n);
        if !free.is_empty() {
            let hf = DMatrix::from_fn(free.len(), free.len(), |r, c| h[(free[r], free[c])]);
            let gf = DVector::from_iterator(free.len(), free.iter().map(|&i| -grad[i]));
            let sol = hf.cholesky().expect("the solve's matrix is not positive definite").solve(&gf);
            for (k, &i) in free.iter().enumerate() {
                p[i] = sol[k];
            }
        }
        if p.amax() < 1e-10 {
            let mut worst = (None, 1e-9);
            for i in 0..n {
                if hi[i] - lo[i] < 1e-12 {
                    continue;
                }
                let v = if st[i] == -1 { -grad[i] } else if st[i] == 1 { grad[i] } else { 0.0 };
                if v > worst.1 {
                    worst = (Some(i), v);
                }
            }
            match worst.0 {
                Some(i) => st[i] = 0,
                None => break,
            }
            continue;
        }
        let mut alpha = 1.0;
        let mut block = None;
        for &i in &free {
            let t = if p[i] < 0.0 { (lo[i] - x[i]) / p[i] } else if p[i] > 0.0 { (hi[i] - x[i]) / p[i] } else { f64::INFINITY };
            if t < alpha {
                alpha = t.max(0.0);
                block = Some(i);
            }
        }
        x += alpha * &p;
        if let Some(i) = block {
            if p[i] < 0.0 {
                x[i] = lo[i];
                st[i] = -1;
            } else {
                x[i] = hi[i];
                st[i] = 1;
            }
        }
    }
    x
}

struct Shared {
    meta: Meta,
    a: Vec<f64>,
    lo: Vec<f64>,
    hi: Vec<f64>,
    ridge: Vec<f64>,
    owner: Vec<u32>,
    side: Vec<i32>,
    skin: Vec<bool>,
    tris: Vec<u32>,
    hold: DMatrix<f64>,
    /// The masked vertices of `crumple.u8`, each one's neighbours, and its weight (the mask's value).
    crumple: Vec<(usize, Vec<usize>, f64)>,
    in_zone: Vec<bool>,
    /// The vertices of `broad.u32`, each with the vertices round it, and a weight of 1.
    broad: Vec<(usize, Vec<usize>, f64)>,
    /// Each eyeball's ring of 8 vertices, and the vertices of `clear.u32` that must stay out of the eyeballs.
    clear_rings: [Vec<usize>; 2],
    clear_near: Vec<usize>,
    /// The columns each head keeps at its starting value (`fixed.u8`, none when the file is missing).
    fixed: Vec<bool>,
    /// The columns `broad.u32` holds (`broad_cols.u8`, all of them when the file is missing).
    broad_cols: Vec<bool>,
}

struct Head {
    x0: Vec<f64>,
    x_today: Vec<f64>,
    d: Vec<f64>,
    eyes: [V; 2],
    surf: Surface,
    /// Point targets: the merged vertex, the point (mm) and the weight.
    lm: Vec<(usize, V, f64)>,
}

struct Out {
    dx: Vec<f64>,
    today_gap: f64,
    gap: f64,
    change: f64,
    left: Vec<V>,
    wt: Vec<f64>,
    lm_gap: f64,
}

fn vertex_normals(p: &[V], tris: &[u32]) -> Vec<V> {
    let mut vn = vec![[0.0; 3]; p.len()];
    for t in tris.chunks_exact(3) {
        let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
        let f = cross(sub(p[b], p[a]), sub(p[c], p[a]));
        for v in [a, b, c] {
            for k in 0..3 {
                vn[v][k] += f[k];
            }
        }
    }
    for n in &mut vn {
        let l = norm(*n) + 1e-12;
        *n = [n[0] / l, n[1] / l, n[2] / l];
    }
    vn
}

fn solve_head(s: &Shared, h: &Head, df: &[V]) -> Out {
    let m = &s.meta;
    let (n0, c) = (m.n0, m.cols);
    let x_today: Vec<V> = (0..n0).map(|i| at(&h.x_today, i)).collect();
    let idx: Vec<usize> = (0..n0)
        .filter(|&i| s.skin[i] && h.eyes.iter().map(|e| norm(sub(x_today[i], *e))).fold(f64::INFINITY, f64::min) > m.eye_mm)
        .collect();
    let p0: Vec<V> = (0..n0).map(|i| {
        let d = at(&h.d, i);
        [x_today[i][0] + d[0] + df[i][0], x_today[i][1] + d[1] + df[i][1], x_today[i][2] + d[2] + df[i][2]]
    }).collect();
    let lo2: Vec<f64> = (0..c).map(|k| if s.fixed[k] { 0.0 } else { s.lo[k] - h.x0[k] }).collect();
    let hi2: Vec<f64> = (0..c).map(|k| if s.fixed[k] { 0.0 } else { s.hi[k] - h.x0[k] }).collect();
    // the cost of each masked vertex's change in or out of the skin beyond the mean change of its own neighbours, as a matrix over the
    // columns, and its product with the head's starting values
    let held_in = |list: &[(usize, Vec<usize>, f64)], weight: f64, cols: &[bool]| {
        let vn = vertex_normals(&p0, &s.tris);
        let mut k = DMatrix::<f64>::zeros(list.len(), c);
        for (r, (i, nb, g)) in list.iter().enumerate() {
            let w = 1.0 / nb.len() as f64;
            let g = g.sqrt();
            for col in (0..c).filter(|&col| cols[col]) {
                let mut l = [0.0; 3];
                for (ax, la) in l.iter_mut().enumerate() {
                    *la = s.a[(3 * i + ax) * c + col] - nb.iter().map(|&j| s.a[(3 * j + ax) * c + col]).sum::<f64>() * w;
                }
                k[(r, col)] = g * dot(vn[*i], l);
            }
        }
        let kk = k.tr_mul(&k) * (weight / list.len() as f64);
        let kx0 = &kk * DVector::from_column_slice(&h.x0);
        (kk, kx0)
    };
    let broad = (m.broad_w > 0.0 && !s.broad.is_empty()).then(|| held_in(&s.broad, m.broad_w, &s.broad_cols));
    let crumple = if m.crumple_w > 0.0 && !s.crumple.is_empty() {
        Some(held_in(&s.crumple, m.crumple_w, &vec![true; c]))
    } else {
        None
    };
    let mut dx = vec![0.0; c];
    let mv = |dx: &[f64], i: usize| -> V {
        let mut r = [0.0; 3];
        for (k, rk) in r.iter_mut().enumerate() {
            let row = &s.a[(3 * i + k) * c..(3 * i + k + 1) * c];
            *rk = row.iter().zip(dx).map(|(a, x)| a * x).sum();
        }
        r
    };
    let place = |dx: &[f64]| -> Vec<V> {
        (0..n0).map(|i| { let d = mv(dx, i); [p0[i][0] + d[0], p0[i][1] + d[1], p0[i][2] + d[2]] }).collect()
    };
    // the vertices kept out of the eyeballs: once a vertex comes within clear_mm of an eyeball, it is pulled out to 2 * clear_mm
    // outside it along the line from the eyeball's centre, for the rest of the solve
    let mut clear: Vec<(usize, usize)> = Vec::new();
    let mut today_gap = f64::NAN;
    let (mut cp, mut nrm, mut w) = (vec![[0.0; 3]; idx.len()], vec![[0.0; 3]; idx.len()], vec![0.0; idx.len()]);
    for it in 0..m.iter {
        let mut held = vec![false; c];
        for clash in 0..3 {
            let p = place(&dx);
            let vn = vertex_normals(&p, &s.tris);
            for (j, &i) in idx.iter().enumerate() {
                match h.surf.nearest(p[i], m.match_mm) {
                    Some((k, _)) => {
                        cp[j] = h.surf.p[k];
                        nrm[j] = h.surf.n[k];
                        let facing = if s.in_zone[i] { m.eye_facing } else { 0.5 };
                        w[j] = if dot(vn[i], nrm[j]) > facing { if h.surf.fill[k] { m.fill_w } else { 1.0 } } else { 0.0 };
                    }
                    None => w[j] = 0.0,
                }
            }
            if it == 0 && clash == 0 {
                let (mut sg, mut sw) = (0.0, 0.0);
                for (j, &i) in idx.iter().enumerate() {
                    let g = dot(nrm[j], sub(x_today[i], cp[j]));
                    sg += w[j] * g * g;
                    sw += w[j];
                }
                today_gap = (sg / sw.max(1.0)).sqrt();
            }
            let wsum: f64 = w.iter().sum::<f64>().max(1.0);
            let mut r = DMatrix::<f64>::zeros(idx.len(), c);
            let mut rhs = DVector::<f64>::zeros(idx.len());
            for (j, &i) in idx.iter().enumerate() {
                if w[j] == 0.0 {
                    continue;
                }
                let sw = (w[j] / wsum).sqrt();
                for k in 0..c {
                    let a = [s.a[(3 * i) * c + k], s.a[(3 * i + 1) * c + k], s.a[(3 * i + 2) * c + k]];
                    r[(j, k)] = dot(nrm[j], a) * sw;
                }
                rhs[j] = -dot(nrm[j], sub(p0[i], cp[j])) * sw;
            }
            let mut hm = r.tr_mul(&r) + &s.hold;
            let mut b = r.tr_mul(&rhs);
            if m.clear_w > 0.0 && !s.clear_near.is_empty() {
                let mut balls = Vec::new();
                for ring in &s.clear_rings {
                    let k = ring.len() as f64;
                    let c = ring.iter().fold([0.0; 3], |a, &v| [a[0] + p[v][0] / k, a[1] + p[v][1] / k, a[2] + p[v][2] / k]);
                    let r = 12.3 / 6.907 * (ring.iter().map(|&v| norm(sub(p[v], c)).powi(2)).sum::<f64>() / k).sqrt();
                    balls.push((c, r));
                }
                for &i in &s.clear_near {
                    for (e, &(c, r)) in balls.iter().enumerate() {
                        if p[i][2] > c[2] && norm(sub(p[i], c)) < r + m.clear_mm && !clear.contains(&(i, e)) {
                            clear.push((i, e));
                        }
                    }
                }
                if !clear.is_empty() {
                    let sw = (m.clear_w / clear.len() as f64).sqrt();
                    let mut rc = DMatrix::<f64>::zeros(clear.len(), c);
                    let mut bc = DVector::<f64>::zeros(clear.len());
                    for (j, &(i, e)) in clear.iter().enumerate() {
                        let (bc_, r) = balls[e];
                        let ring = &s.clear_rings[e];
                        let d = sub(p[i], bc_);
                        let u = [d[0] / norm(d), d[1] / norm(d), d[2] / norm(d)];
                        let c0 = ring.iter().fold([0.0; 3], |a, &v| [a[0] + p0[v][0] / 8.0, a[1] + p0[v][1] / 8.0, a[2] + p0[v][2] / 8.0]);
                        for k in 0..c {
                            let mut a = [0.0; 3];
                            for ax in 0..3 {
                                a[ax] = s.a[(3 * i + ax) * c + k] - ring.iter().map(|&v| s.a[(3 * v + ax) * c + k]).sum::<f64>() / ring.len() as f64;
                            }
                            rc[(j, k)] = dot(u, a) * sw;
                        }
                        bc[j] = (r + 2.0 * m.clear_mm - dot(u, sub(p0[i], c0))) * sw;
                    }
                    hm += rc.tr_mul(&rc);
                    b += rc.tr_mul(&bc);
                }
            }
            if !h.lm.is_empty() {
                let wl: f64 = h.lm.iter().map(|t| t.2).sum::<f64>().max(1e-9);
                let mut rl = DMatrix::<f64>::zeros(3 * h.lm.len(), c);
                let mut bl = DVector::<f64>::zeros(3 * h.lm.len());
                for (j, &(i, t, wt)) in h.lm.iter().enumerate() {
                    let sw = (m.lm_w * wt / wl).sqrt();
                    for ax in 0..3 {
                        for k in 0..c {
                            rl[(3 * j + ax, k)] = s.a[(3 * i + ax) * c + k] * sw;
                        }
                        bl[3 * j + ax] = (t[ax] - p0[i][ax]) * sw;
                    }
                }
                hm += rl.tr_mul(&rl);
                b += rl.tr_mul(&bl);
            }
            for (kk, kx0) in crumple.iter().chain(&broad) {
                hm += kk;
                b -= kx0;
            }
            for k in 0..c {
                hm[(k, k)] += s.ridge[k];
            }
            let (mut l3, mut h3) = (lo2.clone(), hi2.clone());
            for k in 0..c {
                if held[k] {
                    l3[k] = -h.x0[k];
                    h3[k] = -h.x0[k];
                }
                if l3[k] > h3[k] {
                    l3[k] = h3[k];
                }
            }
            dx = box_qp(&hm, &b, &l3, &h3).iter().copied().collect();
            // a slider with two sides keeps only its larger one
            let mut any = false;
            let mut k = 0;
            while k < c {
                if s.side[k] == 1 && k + 1 < c && s.owner[k + 1] == s.owner[k] {
                    let (xp, xn) = (h.x0[k] + dx[k], h.x0[k + 1] + dx[k + 1]);
                    if xp > 1e-6 && xn > 1e-6 {
                        held[if xp < xn { k } else { k + 1 }] = true;
                        any = true;
                    }
                    k += 2;
                } else {
                    k += 1;
                }
            }
            if !any {
                break;
            }
        }
    }
    let p = place(&dx);
    let (mut sg, mut sw) = (0.0, 0.0);
    let mut left = vec![[0.0; 3]; n0];
    let mut wt = vec![0.0; n0];
    for (j, &i) in idx.iter().enumerate() {
        let g = dot(nrm[j], sub(p[i], cp[j]));
        sg += w[j] * g * g;
        sw += w[j];
        if w[j] > 0.0 {
            left[i] = [-g * nrm[j][0], -g * nrm[j][1], -g * nrm[j][2]];
            wt[i] = 1.0;
        }
    }
    let (mut ch, mut nch) = (0.0, 0.0);
    for i in 0..n0 {
        if s.skin[i] {
            ch += norm(mv(&dx, i));
            nch += 1.0;
        }
    }
    let lm_gap = if h.lm.is_empty() { 0.0 } else { (h.lm.iter().map(|&(i, t, _)| { let d = norm(sub(p[i], t)); d * d }).sum::<f64>() / h.lm.len() as f64).sqrt() };
    Out { dx, today_gap, gap: (sg / sw.max(1.0)).sqrt(), change: ch / nch, left, wt, lm_gap }
}

fn per_head(outs: &[Out], heads: &[HeadMeta], f: impl Fn(&Out) -> f64) -> serde_json::Value {
    serde_json::Value::Object(outs.iter().zip(heads).map(|(o, h)| (h.name.clone(), serde_json::Value::from(f(o)))).collect())
}

/// The cost of each pair of columns' bending: how far each skin vertex's change leaves the mean change of its neighbours along the
/// triangles (the umbrella Laplacian), squared and averaged over the skin vertices, in mm^2. Small creases and dents bend the change a
/// lot, while a broad move of the face bends it little, so `bend_w` holds back the crumpling without shrinking the sliders.
fn bend(am: &DMatrix<f64>, skin: &[u8], tris: &[u32], n0: usize) -> DMatrix<f64> {
    let mut nb: Vec<Vec<usize>> = vec![Vec::new(); n0];
    for t in tris.chunks_exact(3) {
        for k in 0..3 {
            let (i, j) = (t[k] as usize, t[(k + 1) % 3] as usize);
            if !nb[i].contains(&j) {
                nb[i].push(j);
            }
            if !nb[j].contains(&i) {
                nb[j].push(i);
            }
        }
    }
    let c = am.ncols();
    let rows: Vec<usize> = (0..n0).filter(|&i| skin[i] != 0 && !nb[i].is_empty()).collect();
    let mut l = DMatrix::<f64>::zeros(3 * rows.len(), c);
    for (r, &i) in rows.iter().enumerate() {
        let w = 1.0 / nb[i].len() as f64;
        for ax in 0..3 {
            for k in 0..c {
                let mean: f64 = nb[i].iter().map(|&j| am[(3 * j + ax, k)]).sum::<f64>() * w;
                l[(3 * r + ax, k)] = am[(3 * i + ax, k)] - mean;
            }
        }
    }
    l.tr_mul(&l) / rows.len().max(1) as f64
}

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("usage: sex_base_solve <bundle dir>"));
    let meta: Meta = serde_json::from_slice(&bytes(&dir, "meta.json")).expect("meta.json");
    let (n0, c) = (meta.n0, meta.cols);
    let a = f64s(&dir, "A.f64");
    assert_eq!(a.len(), n0 * 3 * c, "A.f64 holds {} values", a.len());
    let am = DMatrix::from_row_slice(n0 * 3, c, &a);
    let mut hold = am.tr_mul(&am) * (meta.hold_w / n0 as f64);
    if meta.bend_w > 0.0 {
        hold += bend(&am, &bytes(&dir, "skin.u8"), &u32s(&dir, "tris.u32"), n0) * meta.bend_w;
    }
    let fadepin = f64s(&dir, "fadepin.f64");
    let nb_ptr = u32s(&dir, "nb_ptr.u32");
    let nb = u32s(&dir, "nb.u32");
    let (x0s, xs, ds, eyes, kvs, kts, kfs) =
        (f64s(&dir, "x0.f64"), f64s(&dir, "today.f64"), f64s(&dir, "sexmove.f64"), f64s(&dir, "eyes.f64"), f64s(&dir, "kv.f64"), u32s(&dir, "kt.u32"), bytes(&dir, "kfill.u8"));
    let shared = Shared {
        lo: f64s(&dir, "lo.f64"),
        hi: f64s(&dir, "hi.f64"),
        ridge: f64s(&dir, "ridge.f64"),
        owner: u32s(&dir, "owner.u32"),
        side: i32s(&dir, "side.i32"),
        skin: bytes(&dir, "skin.u8").iter().map(|&b| b != 0).collect(),
        crumple: if dir.join("crumple.u8").exists() {
            let mask = bytes(&dir, "crumple.u8");
            let mut nb: Vec<Vec<usize>> = vec![Vec::new(); n0];
            for t in u32s(&dir, "tris.u32").chunks_exact(3) {
                for k in 0..3 {
                    let (i, j) = (t[k] as usize, t[(k + 1) % 3] as usize);
                    if !nb[i].contains(&j) {
                        nb[i].push(j);
                    }
                    if !nb[j].contains(&i) {
                        nb[j].push(i);
                    }
                }
            }
            (0..n0).filter(|&i| mask[i] != 0 && nb[i].len() >= 3).map(|i| (i, nb[i].clone(), mask[i] as f64)).collect()
        } else {
            Vec::new()
        },
        broad: if dir.join("broad.u32").exists() {
            let raw = u32s(&dir, "broad.u32");
            let mut out = Vec::new();
            let mut at = 0;
            while at < raw.len() {
                let (i, n) = (raw[at] as usize, raw[at + 1] as usize);
                out.push((i, raw[at + 2..at + 2 + n].iter().map(|&j| j as usize).collect(), 1.0));
                at += 2 + n;
            }
            out
        } else {
            Vec::new()
        },
        clear_rings: if dir.join("clear.u32").exists() {
            let raw = u32s(&dir, "clear.u32");
            [raw[0..8].iter().map(|&v| v as usize).collect(), raw[8..16].iter().map(|&v| v as usize).collect()]
        } else {
            [Vec::new(), Vec::new()]
        },
        clear_near: if dir.join("clear.u32").exists() { u32s(&dir, "clear.u32")[16..].iter().map(|&v| v as usize).collect() } else { Vec::new() },
        fixed: if dir.join("fixed.u8").exists() {
            bytes(&dir, "fixed.u8").iter().map(|&b| b != 0).collect()
        } else {
            vec![false; meta.cols]
        },
        broad_cols: if dir.join("broad_cols.u8").exists() {
            bytes(&dir, "broad_cols.u8").iter().map(|&b| b != 0).collect()
        } else {
            vec![true; meta.cols]
        },
        in_zone: if dir.join("crumple.u8").exists() { bytes(&dir, "crumple.u8").iter().map(|&b| b != 0).collect() } else { vec![false; n0] },
        tris: u32s(&dir, "tris.u32"),
        a,
        hold,
        meta,
    };
    let nh = shared.meta.heads.len();
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let t0 = std::time::Instant::now();
    // KOTOR's surfaces, sampled once for every round
    let mut offs = Vec::new();
    let (mut ov, mut ot) = (0, 0);
    for hm in &shared.meta.heads {
        offs.push((ov, ot));
        ov += hm.kv;
        ot += hm.kt;
    }
    let lm_all = if dir.join("lm.f64").exists() { f64s(&dir, "lm.f64") } else { Vec::new() };
    let lm_n = if dir.join("lm_n.u32").exists() { u32s(&dir, "lm_n.u32") } else { vec![0; nh] };
    let mut lm_off = vec![0usize; nh + 1];
    for h in 0..nh {
        lm_off[h + 1] = lm_off[h] + lm_n[h] as usize;
    }
    assert_eq!(lm_all.len(), 5 * lm_off[nh], "lm.f64 holds {} values for {} targets", lm_all.len(), lm_off[nh]);
    let heads: Vec<Mutex<Option<Head>>> = (0..nh).map(|_| Mutex::new(None)).collect();
    let next = AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let h = next.fetch_add(1, Ordering::Relaxed);
                if h >= nh {
                    break;
                }
                let hm = &shared.meta.heads[h];
                let (ov, ot) = offs[h];
                let surf = Surface::new(&kvs[3 * ov..3 * (ov + hm.kv)], &kts[3 * ot..3 * (ot + hm.kt)], &kfs[ov..ov + hm.kv], shared.meta.step, shared.meta.match_mm);
                *heads[h].lock().unwrap() = Some(Head {
                    x0: x0s[h * c..(h + 1) * c].to_vec(),
                    x_today: xs[h * 3 * n0..(h + 1) * 3 * n0].to_vec(),
                    d: ds[h * 3 * n0..(h + 1) * 3 * n0].to_vec(),
                    eyes: [at(&eyes, 2 * h), at(&eyes, 2 * h + 1)],
                    surf,
                    lm: (lm_off[h]..lm_off[h + 1]).map(|j| (lm_all[5 * j] as usize, [lm_all[5 * j + 1], lm_all[5 * j + 2], lm_all[5 * j + 3]], lm_all[5 * j + 4])).collect(),
                });
            });
        }
    });
    let heads: Vec<Head> = heads.into_iter().map(|m| m.into_inner().unwrap().unwrap()).collect();
    eprintln!("{nh} heads, {c} columns: surfaces sampled in {:.1} s", t0.elapsed().as_secs_f64());
    let mut df = vec![[0.0; 3]; n0];
    let mut log = Vec::new();
    let mut last: Vec<Out> = Vec::new();
    for rnd in 0..shared.meta.rounds {
        let outs: Vec<Mutex<Option<Out>>> = (0..nh).map(|_| Mutex::new(None)).collect();
        let next = AtomicUsize::new(0);
        std::thread::scope(|sc| {
            for _ in 0..threads {
                sc.spawn(|| loop {
                    let h = next.fetch_add(1, Ordering::Relaxed);
                    if h >= nh {
                        break;
                    }
                    *outs[h].lock().unwrap() = Some(solve_head(&shared, &heads[h], &df));
                });
            }
        });
        let outs: Vec<Out> = outs.into_iter().map(|m| m.into_inner().unwrap().unwrap()).collect();
        let mean = |f: &dyn Fn(&Out) -> f64| outs.iter().map(f).sum::<f64>() / nh as f64;
        if rnd == 0 {
            println!("today: mean gap {:.3} mm", mean(&|o| o.today_gap));
            log.push(serde_json::json!({"round": 0, "gap": per_head(&outs, &shared.meta.heads, |o| o.today_gap)}));
        }
        // the group's mean leftover, smoothed and faded, is the next step of the correction
        let mut step = vec![[0.0; 3]; n0];
        for (i, st) in step.iter_mut().enumerate() {
            let wsum: f64 = outs.iter().map(|o| o.wt[i]).sum();
            if wsum >= 0.3 * nh as f64 {
                for (k, sk) in st.iter_mut().enumerate() {
                    *sk = outs.iter().map(|o| o.left[i][k]).sum::<f64>() / wsum.max(1.0);
                }
            }
        }
        for _ in 0..shared.meta.smooth {
            let prev = step.clone();
            for (i, st) in step.iter_mut().enumerate() {
                let ns = &nb[nb_ptr[i] as usize..nb_ptr[i + 1] as usize];
                if ns.is_empty() {
                    continue;
                }
                for k in 0..3 {
                    let m = ns.iter().map(|&j| prev[j as usize][k]).sum::<f64>() / ns.len() as f64;
                    st[k] = 0.5 * prev[i][k] + 0.5 * m;
                }
            }
        }
        for (st, f) in step.iter_mut().zip(&fadepin) {
            for v in st.iter_mut() {
                *v *= f;
            }
        }
        let sm: Vec<f64> = step.iter().map(|v| norm(*v)).collect();
        println!(
            "round {}: mean gap {:.3} mm, mean change of the skin {:.2} mm; correction step largest {:.2} mm ({:.0} s)",
            rnd + 1,
            mean(&|o| o.gap),
            mean(&|o| o.change),
            sm.iter().copied().fold(0.0, f64::max),
            t0.elapsed().as_secs_f64()
        );
        if outs.iter().any(|o| o.lm_gap > 0.0) {
            println!("round {}: point targets, root mean square distance {:.3} mm", rnd + 1, mean(&|o| o.lm_gap));
        }
        log.push(serde_json::json!({"round": rnd + 1, "gap": per_head(&outs, &shared.meta.heads, |o| o.gap), "change": per_head(&outs, &shared.meta.heads, |o| o.change), "lm": per_head(&outs, &shared.meta.heads, |o| o.lm_gap)}));
        if rnd + 1 < shared.meta.rounds {
            for (f, st) in df.iter_mut().zip(&step) {
                for k in 0..3 {
                    f[k] += st[k];
                }
            }
        }
        last = outs;
    }
    let dx: Vec<u8> = last.iter().flat_map(|o| o.dx.iter().flat_map(|v| v.to_le_bytes())).collect();
    std::fs::write(dir.join("dx.f64"), dx).unwrap();
    let dfb: Vec<u8> = df.iter().flat_map(|v| v.iter().flat_map(|x| x.to_le_bytes())).collect();
    std::fs::write(dir.join("dF.f64"), dfb).unwrap();
    std::fs::write(dir.join("log.json"), serde_json::to_vec(&log).unwrap()).unwrap();
}
