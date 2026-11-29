//! The eye step: each sex's base gets the eye opening of that sex's average KOTOR head, as a smooth change of the skin round the eyes.
//!
//! The bases are averages of free fits to KOTOR's surfaces. KOTOR paints its eye openings instead of modelling them, so a free fit has
//! nothing to follow at the opening, and the bases keep MakeHuman's own opening. Then every head's solve pushes the same eye sliders the
//! same way, often to the ends of their range, and still misses. MakeHuman's eye sliders cannot bring the outer corner both in and
//! back, as KOTOR's lies: the sliders that move it in move it forward as much.
//!
//! The step takes the eye targets of `mhonly/scratch.py` for every head of the sex and averages them:
//! - the eyeball's vertices go behind the middle of KOTOR's painted opening, along the line from KOTOR's eyeball's centre, to where the
//!   painted outline lies as far from our eyeball's centre as our opening's edge does on the shared base (`place`);
//! - each vertex of the opening's edge goes to KOTOR's painted outline, at the same share of the way from the inner corner to the outer
//!   corner as on the shared base, but never closer to our eyeball's centre than that vertex is on the shared base. A target that lies
//!   closer moves straight forward, so it keeps its place seen from the front;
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
    pub reach_mm: f64,
    pub bend: f64,
    /// How much nearer KOTOR's painted outline lies to our eyeball's centre than our opening's edge does on the shared base (mm of the
    /// kit's frame). A larger value puts the eyeball further forward.
    pub inset_mm: f64,
    /// The weight of the base's own bending on the skin below each lower lid, against the squared distances of the edge to its
    /// targets. It fairs out the groove under the lower lid, which shows as a bag (readings 25 and 139).
    pub fair: f64,
    /// The skin that `fair` counts on: from the first to the second distance (head-frame mm) from the nearest vertex of the lower lid,
    /// lower than that vertex, in front of the eyeball's centre, and no more than 2 mm past the opening's ends.
    pub fair_mm: [f64; 2],
}

pub fn json(path: &Path) -> Value {
    serde_json::from_slice(&read_bytes(path)).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn arr(v: &Value) -> P3 {
    [v[0].as_f64().unwrap(), v[1].as_f64().unwrap(), v[2].as_f64().unwrap()]
}

fn usizes(v: &Value) -> Vec<usize> {
    v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect()
}

/// KOTOR's eyeball is larger than ours, so on a small eye or at a far corner, a point of KOTOR's painted outline can lie inside our
/// eyeball, and a lid edge pulled there sinks into the eyeball, which then shows through the skin. Such a target moves straight forward,
/// along the head frame's z (`front`), until it lies `least` from our eyeball's centre: the edge vertex's own distance on the shared
/// base. Seen from the front, as reading 136 compares the openings, the target does not move.
fn outside_ball(t: P3, centre: P3, least: f64, front: P3) -> P3 {
    let d = sub(t, centre);
    if norm(d) >= least {
        return t;
    }
    let a = dot(d, front);
    add(t, scale(front, -a + (a * a - dot(d, d) + least * least).sqrt()))
}

/// One eye's place: our eyeball's centre on the shared base, the side's name in the opening's file, the eye's line of sight (from
/// KOTOR's eyeball's centre to the middle of its painted opening) and our eyeball's target centre, in metres in the kit's frame.
///
/// The target centre lies on the line of sight, behind the middle of KOTOR's painted opening, where the painted outline lies as far
/// from it on average as our opening's edge lies from our eyeball's centre on the shared base, less `inset` (metres). So the lids rest on our eyeball
/// where KOTOR paints them. KOTOR's eyeball is larger than ours, and on some heads its fitted sphere does not follow the painted eye
/// (Female C2's left eyeball fits a sphere of 21 mm whose centre lies 6 mm behind the painted opening). Our eyeball's front put on that
/// sphere's front stood 2.4 mm ahead of KOTOR's painted eye on a typical head, so the eyeball bulged past the lids, and the skin round
/// it was pulled inside it.
fn place(base: &[P3], ed: &Value, kotor: &Value, opening: &Value, inset: f64) -> (P3, &'static str, P3, P3) {
    let ring = usizes(&ed["eyeball_centre_vertices"]);
    let c = scale(ring.iter().fold([0.0; 3], |s, &v| add(s, base[v])), 1.0 / ring.len() as f64);
    let rim = usizes(&ed["edge"]);
    let edge = rim.iter().map(|&v| norm(sub(base[v], c))).sum::<f64>() / rim.len() as f64 - inset;
    let ke = kotor.as_array().unwrap().iter().find(|e| (e["centre"][0].as_f64().unwrap() > 0.0) == (c[0] > 0.0)).unwrap();
    let side = if c[0] > 0.0 { "left" } else { "right" };
    let kc = arr(&ke["centre"]);
    let all: Vec<P3> = ["upper", "lower"].iter().flat_map(|l| opening[side][*l].as_array().unwrap().iter().map(arr)).collect();
    let mid = scale(all.iter().fold([0.0; 3], |s, p| add(s, *p)), 1.0 / all.len() as f64);
    let look = sub(mid, kc);
    let look = scale(look, 1.0 / norm(look));
    // the mean distance grows with t, so bisect for the t where it is `edge`
    let mean = |t: f64| all.iter().map(|p| norm(sub(*p, sub(mid, scale(look, t))))).sum::<f64>() / all.len() as f64;
    let (mut lo, mut hi) = (0.0, 4.0 * edge);
    for _ in 0..60 {
        let t = 0.5 * (lo + hi);
        if mean(t) < edge {
            lo = t;
        } else {
            hi = t;
        }
    }
    (c, side, look, sub(mid, scale(look, 0.5 * (lo + hi))))
}

/// One head's eye targets: (vertex of the full mesh, target point in metres in the kit's frame).
pub fn targets(base: &[P3], lids: &Value, kotor: &Value, opening: &Value, ahead: P3, inset: f64) -> Vec<(usize, P3)> {
    let mut out = Vec::new();
    for key in ["L", "R"] {
        let ed = &lids["eyes"][key];
        let ring = usizes(&ed["eyeball_centre_vertices"]);
        let (c, side, _, front) = place(base, ed, kotor, opening, inset);
        let arch = |l: &str| -> Vec<P3> { opening[side][l].as_array().unwrap().iter().map(arr).collect() };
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
            out.push((v, outside_ball(add(a[i - 1], scale(sub(a[i], a[i - 1]), f)), front, norm(sub(base[v], c)), ahead)));
        }
    }
    out
}

/// The head frame's z in the kit's frame.
fn ahead(fr: &Frame) -> P3 {
    let a = sub(fr.world([0.0, 0.0, 1.0]), fr.world([0.0; 3]));
    scale(a, 1.0 / norm(a))
}

/// Every head's eye targets, as { head: [[vertex, x, y, z], ...] } in metres in the kit's frame, for the solve.
pub fn all_targets<'a>(m: &Mesh, fr: &Frame, data: &Path, heads: impl Iterator<Item = &'a String>, p: &Params) -> Value {
    let lids = json(&data.join(&p.lids));
    let kotor = json(&data.join(&p.kotor_eyes));
    Value::Object(
        heads
            .map(|h| {
                let t = targets(&m.base, &lids, &kotor[h.as_str()], &json(&data.join(&p.openings).join(format!("{h}.json"))), ahead(fr), p.inset_mm / 1000.0);
                (h.clone(), Value::from(t.into_iter().map(|(v, q)| serde_json::json!([v, q[0], q[1], q[2]])).collect::<Vec<_>>()))
            })
            .collect(),
    )
}

/// The step on one sex's base (full mesh, metres). Returns the moved base and the root mean square distance to the mean targets before
/// and after, in head-frame mm.
pub fn step(m: &Mesh, fr: &Frame, data: &Path, heads: &[&String], start: &[P3], p: &Params) -> (Vec<P3>, f64, f64) {
    let lids = json(&data.join(&p.lids));
    let kotor = json(&data.join(&p.kotor_eyes));
    let ahead = ahead(fr);
    // the mean target of each targeted vertex over the sex's heads, in head-frame mm
    let mut sum: Vec<(usize, P3)> = Vec::new();
    for h in heads {
        let t = targets(&m.base, &lids, &kotor[h.as_str()], &json(&data.join(&p.openings).join(format!("{h}.json"))), ahead, p.inset_mm / 1000.0);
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
    // the skin below the lower lids, on the shared base
    let mut below = vec![false; n0];
    for (key, c) in ["L", "R"].iter().zip(&centres) {
        let ed = &lids["eyes"][*key];
        let low: Vec<P3> = usizes(&ed["edge"]).into_iter().zip(ed["lid"].as_array().unwrap()).filter(|(_, l)| l.as_str() == Some("lower")).map(|(v, _)| fr.local(m.base[v])).collect();
        let (x0, x1) = low.iter().fold((f64::MAX, f64::MIN), |(a, b), q| (a.min(q[0]), b.max(q[0])));
        for (i, bl) in below.iter_mut().enumerate() {
            let q = fr.local(m.base[m.first[i]]);
            let (d, k) = low.iter().enumerate().map(|(k, l)| (norm(sub(q, *l)), k)).fold((f64::MAX, 0), |a, b| if b.0 < a.0 { b } else { a });
            if d > p.fair_mm[0] && d < p.fair_mm[1] && q[1] < low[k][1] && q[2] > c[2] && q[0] > x0 - 2.0 && q[0] < x1 + 2.0 {
                *bl = true;
            }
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
    // below the lower lids, the base's own bending counts too: the row of L at i plus L of the base at i, weighted fair
    let fair_rows: Vec<usize> = (0..n0).filter(|&i| below[i] && known[i].is_none()).collect();
    for (&i, wt, own) in rows.iter().map(|i| (i, p.bend, false)).chain(fair_rows.iter().map(|i| (i, p.fair, true))) {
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
        if own {
            cst = add(cst, sub(local[i], scale(m.nb[i].iter().fold([0.0; 3], |s, &j| add(s, local[j])), w)));
        }
        for &(r, x) in &row {
            for ax in 0..3 {
                for &(c, y) in &row {
                    a[(3 * r + ax, 3 * c + ax)] += wt * x * y;
                }
                b[3 * r + ax] -= wt * x * cst[ax];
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
