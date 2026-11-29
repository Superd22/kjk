//! The eye step: each sex's base gets the eye opening of that sex's average KOTOR head, as a smooth change of the skin round the eyes.
//!
//! The bases are averages of free fits to KOTOR's surfaces. KOTOR paints its eye openings instead of modelling them, so a free fit has
//! nothing to follow at the opening, and the bases keep MakeHuman's own opening. Then every head's solve pushes the same eye sliders the
//! same way, often to the ends of their range, and still misses. MakeHuman's eye sliders cannot bring the outer corner both in and
//! back, as KOTOR's lies: the sliders that move it in move it forward as much.
//!
//! The step takes the eye targets of `mhonly/scratch.py` for every head of the sex and averages them:
//! - the eyeball's vertices go to KOTOR's eyeball, with our eyeball's front on the front of KOTOR's;
//! - each vertex of the opening's edge goes to KOTOR's painted outline, at the same share of the way from the inner corner to the outer
//!   corner as on the shared base, but never closer to our eyeball's centre than that vertex is on the shared base.
//!
//! Each eyeball moves as one piece, by the mean of its vertices' moves to their targets. The other vertices within `reach_mm` of an
//! eyeball's centre move freely and smoothly: the step finds the change that brings the edge to its targets while keeping the change's
//! bending (the umbrella Laplacian of the change, squared) small, weighted `bend` against the targets' squared distances. Vertices
//! farther out do not move. The bending also counts on the first ring of them, so the change fades to nothing at `reach_mm` without
//! a kink, which would show as a crease round the eye.


use crate::mesh::*;
use serde::Deserialize;
use serde_json::Value;
use std::path::Path;

#[derive(Deserialize)]
pub struct Params {
    pub openings: String,
    pub kotor_eyes: String,
    pub lids: String,
    pub ball_mm: f64,
    pub reach_mm: f64,
    pub bend: f64,
}

fn json(path: &Path) -> Value {
    serde_json::from_slice(&read_bytes(path)).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn arr(v: &Value) -> P3 {
    [v[0].as_f64().unwrap(), v[1].as_f64().unwrap(), v[2].as_f64().unwrap()]
}

fn usizes(v: &Value) -> Vec<usize> {
    v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect()
}

/// KOTOR's eyeball is larger than ours, so on a small eye or at a far corner, a point of KOTOR's painted outline can lie inside our
/// eyeball, and a lid edge pulled there sinks into the eyeball, which then shows through the skin. Such a target moves forward along the
/// eye's line of sight until it lies `least` from our eyeball's centre: the edge vertex's own distance on the shared base.
fn outside_ball(t: P3, centre: P3, least: f64, look: P3) -> P3 {
    let d = sub(t, centre);
    if norm(d) >= least {
        return t;
    }
    let a = dot(d, look);
    add(t, scale(look, -a + (a * a - dot(d, d) + least * least).sqrt()))
}

/// One head's eye targets: (vertex of the full mesh, target point in metres in the kit's frame).
fn targets(base: &[P3], lids: &Value, kotor: &Value, opening: &Value, ball: f64) -> Vec<(usize, P3)> {
    let mut out = Vec::new();
    for key in ["L", "R"] {
        let ed = &lids["eyes"][key];
        let ring = usizes(&ed["eyeball_centre_vertices"]);
        let c = scale(ring.iter().fold([0.0; 3], |s, &v| add(s, base[v])), 1.0 / ring.len() as f64);
        let ke = kotor.as_array().unwrap().iter().find(|e| (e["centre"][0].as_f64().unwrap() > 0.0) == (c[0] > 0.0)).unwrap();
        let side = if c[0] > 0.0 { "left" } else { "right" };
        let kc = arr(&ke["centre"]);
        let arch = |l: &str| -> Vec<P3> { opening[side][l].as_array().unwrap().iter().map(arr).collect() };
        let all: Vec<P3> = arch("upper").into_iter().chain(arch("lower")).collect();
        let mid = scale(all.iter().fold([0.0; 3], |s, p| add(s, *p)), 1.0 / all.len() as f64);
        let look = sub(mid, kc);
        let look = scale(look, 1.0 / norm(look));
        let front = add(kc, scale(look, ke["radius"].as_f64().unwrap() - ball));
        for &v in &ring {
            out.push((v, add(front, sub(base[v], c))));
        }
        let shares = ed["share_from_inner_corner"].as_array().unwrap();
        for ((v, lid), share) in usizes(&ed["edge"]).into_iter().zip(ed["lid"].as_array().unwrap()).zip(shares) {
            let a = arch(lid.as_str().unwrap());
            let mut s = vec![0.0];
            for w in a.windows(2) {
                s.push(s.last().unwrap() + norm(sub(w[1], w[0])));
            }
            let total = *s.last().unwrap();
            let t = share.as_f64().unwrap() * total;
            let i = s.partition_point(|&x| x < t).clamp(1, a.len() - 1);
            let f = if s[i] > s[i - 1] { ((t - s[i - 1]) / (s[i] - s[i - 1])).clamp(0.0, 1.0) } else { 0.0 };
            out.push((v, outside_ball(add(a[i - 1], scale(sub(a[i], a[i - 1]), f)), front, norm(sub(base[v], c)), look)));
        }
    }
    out
}

/// The step on one sex's base (full mesh, metres). Returns the moved base and the root mean square distance to the mean targets before
/// and after, in head-frame mm.
pub fn step(m: &Mesh, fr: &Frame, data: &Path, heads: &[&String], start: &[P3], p: &Params) -> (Vec<P3>, f64, f64) {
    let lids = json(&data.join(&p.lids));
    let kotor = json(&data.join(&p.kotor_eyes));
    // the mean target of each targeted vertex over the sex's heads, in head-frame mm
    let mut sum: Vec<(usize, P3)> = Vec::new();
    for h in heads {
        let t = targets(&m.base, &lids, &kotor[h.as_str()], &json(&data.join(&p.openings).join(format!("{h}.json"))), p.ball_mm / 1000.0);
        if sum.is_empty() {
            sum = t.iter().map(|&(v, _)| (v, [0.0; 3])).collect();
        }
        for (s, (v, q)) in sum.iter_mut().zip(t) {
            assert_eq!(s.0, v);
            s.1 = add(s.1, scale(fr.local(q), 1.0 / heads.len() as f64));
        }
    }
    let n0 = m.first.len();
    let local: Vec<P3> = m.merged(start).iter().map(|q| fr.local(*q)).collect();
    // the known moves: each eyeball as one piece, and nothing beyond reach_mm
    let mut known: Vec<Option<P3>> = vec![None; n0];
    let mut want: Vec<Option<P3>> = vec![None; n0];
    let mut centres = Vec::new();
    for key in ["L", "R"] {
        let ring: Vec<usize> = usizes(&lids["eyes"][key]["eyeball_centre_vertices"]).into_iter().map(|v| m.group[v]).collect();
        let mv = ring.iter().map(|&g| {
            let (_, t) = sum.iter().find(|(v, _)| m.group[*v] == g).expect("an eyeball target");
            sub(*t, local[g])
        });
        let mv = scale(mv.fold([0.0; 3], add), 1.0 / ring.len() as f64);
        centres.push(scale(ring.iter().fold([0.0; 3], |s, &g| add(s, local[g])), 1.0 / ring.len() as f64));
        for &g in &ring {
            known[g] = Some(mv);
        }
        for v in usizes(&lids["eyes"][key]["edge"]) {
            let (_, t) = sum.iter().find(|(u, _)| *u == v).expect("an edge target");
            want[m.group[v]] = Some(sub(*t, local[m.group[v]]));
        }
    }
    for (i, k) in known.iter_mut().enumerate() {
        if k.is_none() && centres.iter().all(|c| norm(sub(local[i], *c)) >= p.reach_mm) {
            *k = Some([0.0; 3]);
        }
    }
    let free: Vec<usize> = (0..n0).filter(|&i| known[i].is_none()).collect();
    let mut col = vec![usize::MAX; n0];
    for (k, &i) in free.iter().enumerate() {
        col[i] = k;
    }
    // bend * |L d|^2 and |d - want|^2 on the edge: one linear system
    let n = free.len();
    let mut a = nalgebra::DMatrix::<f64>::zeros(3 * n, 3 * n);
    let mut b = nalgebra::DVector::<f64>::zeros(3 * n);
    // the bending counts on the free vertices and on the still vertices next to them, so the change leaves reach_mm without a kink
    let rows: Vec<usize> = (0..n0).filter(|&i| known[i].is_none() || (known[i] == Some([0.0; 3]) && m.nb[i].iter().any(|&j| known[j].is_none()))).collect();
    for &i in &rows {
        let w = 1.0 / m.nb[i].len() as f64;
        // the row of L at i: d_i - w * sum of the neighbours' d, split into free columns and a known constant
        let mut row: Vec<(usize, f64)> = Vec::new();
        let mut cst = [0.0; 3];
        match known[i] {
            Some(d) => cst = d,
            None => row.push((col[i], 1.0)),
        }
        for &j in &m.nb[i] {
            match known[j] {
                Some(d) => cst = sub(cst, scale(d, w)),
                None => row.push((col[j], -w)),
            }
        }
        for &(r, x) in &row {
            for ax in 0..3 {
                for &(c, y) in &row {
                    a[(3 * r + ax, 3 * c + ax)] += p.bend * x * y;
                }
                b[3 * r + ax] -= p.bend * x * cst[ax];
            }
        }
    }
    for (i, wv) in want.iter().enumerate() {
        if let (Some(t), c) = (wv, col[i]) {
            if c != usize::MAX {
                for ax in 0..3 {
                    a[(3 * c + ax, 3 * c + ax)] += 1.0;
                    b[3 * c + ax] += t[ax];
                }
            }
        }
    }
    let d = a.cholesky().expect("the eye step's system").solve(&b);
    let d = nalgebra::DMatrix::from_fn(n, 3, |i, ax| d[3 * i + ax]);
    let mut moved = local.clone();
    for (i, q) in moved.iter_mut().enumerate() {
        let dv = match known[i] {
            Some(k) => k,
            None => [d[(col[i], 0)], d[(col[i], 1)], d[(col[i], 2)]],
        };
        *q = add(*q, dv);
    }
    let rms = |pts: &[P3]| (sum.iter().map(|&(v, t)| norm(sub(pts[m.group[v]], t)).powi(2)).sum::<f64>() / sum.len() as f64).sqrt();
    let (before, after) = (rms(&local), rms(&moved));
    let mut out = start.to_vec();
    for (v, o) in out.iter_mut().enumerate() {
        *o = fr.world(moved[m.group[v]]);
    }
    // vertices that did not move keep their exact positions
    for (v, o) in out.iter_mut().enumerate() {
        if known[m.group[v]] == Some([0.0; 3]) {
            *o = start[v];
        }
    }
    (out, before, after)
}
