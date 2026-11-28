//! The free fit of our base mesh onto every KOTOR head, version 2 (2026-11-28, conversation free-fit-v2). Each of our vertices may move
//! freely toward the KOTOR head. Nothing is limited to slider movements, and the base mesh and its vertex order stay the same, so named
//! sliders can be learned from the fits later (docs/research/2026-11-28-head-registration-and-sliders.md).
//!
//! The fit starts from today's slider head of viewer 2 and solves for a movement of the merged vertices away from it. The movement is
//! kept smooth by a bending term on the movement (not on the shape), so the slider head's fine detail (lips, lids, nostrils) stays,
//! and the fit follows the KOTOR head in its broad shape. Each round pulls every vertex toward the closest point of the target's surface
//! (closest point on a triangle, not on a vertex), and points spread over the target pull the closest point of our surface back, so a
//! coarse target's features are reached from both sides. The stiffness falls round by round, as in optimal-step non-rigid ICP.
//!
//! What each zone is pulled to:
//! - The skin of the face, the neck and the skull follow KOTOR's own mesh.
//! - On the heads with modelled hair or a cap, the skull under the hair follows the head's bald reference instead (decision 71 and the
//!   skull work, sets wr7 and wr8). KOTOR's hair triangles are left out of the target there.
//! - The ears are masked out. They ride along with the skin around them and are hidden in the comparisons.
//! - The eye opening and the lids within EYE_HOLD of each eyeball's centre are held on the slider head, whose eye curve reads KOTOR's
//!   painted opening. The fit's pull fades in from EYE_HOLD to EYE_FREE.
//! - The lips are stiff (FF_LIP_STIFF), so they move with the face as one piece and keep their slit; the line between them has no pull
//!   of its own, and both lips are pulled only weakly (FF_LIPS, FF_LOWER_LIP), because the mouth set
//!   ma31i shapes its roll better than KOTOR's few triangles do.
//! - The neck's rim and the skin below it are held, because the neck pin puts them where KOTOR's body meets the head. The pull fades in
//!   over FF_NECK_RAMP mm above them.
//! - The hidden insides (the mouth's bag and the nostrils) have no target and move with the skin around them.
//!
//! The last step smooths the shape (FF_SMOOTH), as the old fit's did, with the neck's rim held. The eye area then goes back to the slider
//! head exactly, and the lips to their shape before the smoothing.
//!
//! After each solve, triangles that turned over and neighbours that folded against each other (the fold guard of `check.rs`, over the
//! whole head) are found. Their vertices and their neighbours are made stiffer, and the round is solved again.
//!
//! Usage: `free_fit <set name> [heads...]`, with the environment:
//! - FF_INPUT: the slider kit's inputs (default ~/.claude/tools/likeness-fit-data/sliders/input),
//! - FF_START: the folder of today's builds as read57.mjs writes them (default freefit2/today),
//! - FF_OUT: where the sets go (default ~/.claude/tools/likeness-fit-data/freefit2), and the weights named below.
//!
//! Writes `<out>/<set>/<head>.bin` (4,750 float32 positions in the fit's frame, in metres, like the kit's builds) and `report.json`.

use head_paint::closest::Bvh;
use head_sliders::heads::{parallel, threads};
use head_sliders::mesh::input::Input;
use head_sliders::{V3, add, cross, dot, length, normalize, scale, sub};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// The most the lips' stiffness and the fold guard may stiffen one vertex, so the system stays well scaled for the solver.
const STIFF_CAP: f64 = 256.0;

fn env_f(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME"))
}

fn smoothstep(lo: f64, hi: f64, x: f64) -> f64 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A symmetric sparse matrix as rows of (column, value), built by adding entries.
struct Sparse {
    rows: Vec<HashMap<u32, f64>>,
}

impl Sparse {
    fn new(n: usize) -> Self {
        Self { rows: vec![HashMap::new(); n] }
    }
    fn add(&mut self, i: usize, j: usize, v: f64) {
        *self.rows[i].entry(j as u32).or_insert(0.0) += v;
    }
    fn csr(&self) -> Csr {
        let mut ptr = vec![0u32];
        let mut col = Vec::new();
        let mut val = Vec::new();
        for r in &self.rows {
            let mut e: Vec<(u32, f64)> = r.iter().map(|(&c, &v)| (c, v)).collect();
            e.sort_by_key(|x| x.0);
            for (c, v) in e {
                col.push(c);
                val.push(v);
            }
            ptr.push(col.len() as u32);
        }
        Csr { ptr, col, val }
    }
}

struct Csr {
    ptr: Vec<u32>,
    col: Vec<u32>,
    val: Vec<f64>,
}

impl Csr {
    fn n(&self) -> usize {
        self.ptr.len() - 1
    }
    fn mul(&self, x: &[V3], out: &mut [V3]) {
        for i in 0..self.n() {
            let mut s = [0.0; 3];
            for k in self.ptr[i] as usize..self.ptr[i + 1] as usize {
                let v = self.val[k];
                let xj = x[self.col[k] as usize];
                s[0] += v * xj[0];
                s[1] += v * xj[1];
                s[2] += v * xj[2];
            }
            out[i] = s;
        }
    }
    fn diag(&self) -> Vec<f64> {
        (0..self.n())
            .map(|i| (self.ptr[i] as usize..self.ptr[i + 1] as usize).find(|&k| self.col[k] as usize == i).map_or(1.0, |k| self.val[k]))
            .collect()
    }
}

/// Conjugate gradients with a Jacobi preconditioner, for three right-hand sides at once (x, y and z), from the start x.
fn cg(a: &Csr, b: &[V3], x: &mut [V3], iters: usize, tol: f64) -> f64 {
    let n = a.n();
    let d = a.diag();
    let mut ax = vec![[0.0; 3]; n];
    a.mul(x, &mut ax);
    let mut r: Vec<V3> = (0..n).map(|i| sub(b[i], ax[i])).collect();
    let mut z: Vec<V3> = (0..n).map(|i| scale(r[i], 1.0 / d[i])).collect();
    let mut p = z.clone();
    let rz = |r: &[V3], z: &[V3], c: usize| -> f64 { (0..n).map(|i| r[i][c] * z[i][c]).sum() };
    let mut rzo = [rz(&r, &z, 0), rz(&r, &z, 1), rz(&r, &z, 2)];
    let bn: f64 = b.iter().map(|v| dot(*v, *v)).sum::<f64>().sqrt().max(1e-12);
    let mut ap = vec![[0.0; 3]; n];
    let mut last = f64::INFINITY;
    for _ in 0..iters {
        a.mul(&p, &mut ap);
        for c in 0..3 {
            let pap: f64 = (0..n).map(|i| p[i][c] * ap[i][c]).sum();
            if pap.abs() < 1e-300 {
                continue;
            }
            let alpha = rzo[c] / pap;
            for i in 0..n {
                x[i][c] += alpha * p[i][c];
                r[i][c] -= alpha * ap[i][c];
            }
        }
        let rn: f64 = r.iter().map(|v| dot(*v, *v)).sum::<f64>().sqrt();
        last = rn / bn;
        if last < tol {
            break;
        }
        for i in 0..n {
            z[i] = scale(r[i], 1.0 / d[i]);
        }
        for c in 0..3 {
            let rzn = rz(&r, &z, c);
            let beta = if rzo[c].abs() < 1e-300 { 0.0 } else { rzn / rzo[c] };
            for i in 0..n {
                p[i][c] = z[i][c] + beta * p[i][c];
            }
            rzo[c] = rzn;
        }
    }
    last
}

fn tri_normal(p: &[V3], t: [u32; 3]) -> V3 {
    let [a, b, c] = t.map(|i| p[i as usize]);
    cross(sub(b, a), sub(c, a))
}

fn vertex_normals(p: &[V3], tris: &[[u32; 3]]) -> Vec<V3> {
    let mut n = vec![[0.0; 3]; p.len()];
    for &t in tris {
        let f = tri_normal(p, t);
        for &i in &t {
            n[i as usize] = add(n[i as usize], f);
        }
    }
    n.into_iter().map(normalize).collect()
}

/// Points spread over the triangles, about `step` mm apart, with the triangle each lies on.
fn samples(v: &[V3], tris: &[[u32; 3]], keep: &[bool], step: f64) -> Vec<(V3, usize)> {
    let mut out = Vec::new();
    for (k, &t) in tris.iter().enumerate() {
        if !keep[k] {
            continue;
        }
        let [a, b, c] = t.map(|i| v[i as usize]);
        let e = length(sub(b, a)).max(length(sub(c, b))).max(length(sub(a, c)));
        let m = ((e / step).ceil() as usize).max(1);
        for i in 0..=m {
            for j in 0..=(m - i) {
                let (u, w) = (i as f64 / m as f64, j as f64 / m as f64);
                if m > 1 && (i == 0 || j == 0 || i + j == m) && !(i == 0 && j == 0) {
                    // edge points are shared with the neighbour; keep only interior points and one corner per triangle
                    continue;
                }
                out.push((add(a, add(scale(sub(b, a), u), scale(sub(c, a), w))), k));
            }
        }
    }
    out
}

/// What every head shares: the merged mesh of our base and the masks on it.
struct Shared {
    group: Vec<u32>,
    first: Vec<u32>,
    n: usize,
    tris: Vec<[u32; 3]>,
    nb: Vec<Vec<u32>>,
    hidden: Vec<bool>,
    ears: Vec<bool>,
    lip_line: Vec<bool>,
    held_neck: Vec<bool>,
    /// Each merged vertex's distance from the nearer eyeball's centre on the shared base (mm).
    eye_d: Vec<f64>,
    base_eyes: [V3; 2],
    lap: Sparse,
}

fn shared(input: &Input) -> Shared {
    let mesh = input.head_mesh();
    let group = mesh.group.clone();
    let first = mesh.first.clone();
    let n = first.len();
    let mut seen = HashSet::new();
    let mut tris = Vec::new();
    for t in &mesh.triangles {
        let m = t.map(|i| group[i as usize]);
        if m[0] == m[1] || m[1] == m[2] || m[0] == m[2] {
            continue;
        }
        let mut key = m;
        key.sort();
        if seen.insert(key) {
            tris.push(m);
        }
    }
    let mut nbs: Vec<HashSet<u32>> = vec![HashSet::new(); n];
    for t in &tris {
        for k in 0..3 {
            nbs[t[k] as usize].insert(t[(k + 1) % 3]);
            nbs[t[(k + 1) % 3] as usize].insert(t[k]);
        }
    }
    let nb: Vec<Vec<u32>> = nbs.into_iter().map(|s| s.into_iter().collect()).collect();
    let per = |name: &str| -> Vec<bool> {
        let a = input.u8s(name);
        let mut out = vec![false; n];
        for (i, &x) in a.iter().enumerate() {
            if x != 0 {
                out[group[i] as usize] = true;
            }
        }
        out
    };
    let ears = per("extra/ears");
    let lip_line = per("extra/lip_line");
    let mut held_neck = per("extra/below");
    for &r in &input.u32s("extra/rim") {
        held_neck[group[r as usize] as usize] = true;
    }
    let be = input.points("base_eyes");
    let base_eyes = [scale(be[0], 1000.0), scale(be[1], 1000.0)];
    let eye_d: Vec<f64> = first.iter().map(|&f| {
        let p = scale(mesh.base[f as usize], 1000.0);
        length(sub(p, base_eyes[0])).min(length(sub(p, base_eyes[1])))
    }).collect();
    // the uniform Laplacian L = I - mean of the neighbours; the bending term is L^T L
    let mut lap = Sparse::new(n);
    for i in 0..n {
        let d = nb[i].len() as f64;
        if d == 0.0 {
            continue;
        }
        lap.add(i, i, 1.0);
        for &j in &nb[i] {
            lap.add(i, j as usize, -1.0 / d);
        }
    }
    Shared {
        group,
        first,
        n,
        tris,
        nb,
        hidden: input.u8s("hidden").iter().map(|&h| h != 0).collect(),
        ears,
        lip_line,
        held_neck,
        eye_d,
        base_eyes,
        lap,
    }
}

/// The distance of every vertex to the nearest vertex of a set, straight through space (mm), capped at `cap`.
fn distance_to(p: &[V3], set: &[bool], cap: f64) -> Vec<f64> {
    let pts: Vec<V3> = p.iter().zip(set).filter(|x| *x.1).map(|x| *x.0).collect();
    p.iter().map(|&q| pts.iter().map(|&s| length(sub(q, s))).fold(cap, f64::min)).collect()
}

/// The head frame of the skull tools (`skull_lib.LOCAL`): mm, origin between the base head's eyes.
struct HeadFrame {
    o: V3,
    r: [V3; 3],
    sc: f64,
}

impl HeadFrame {
    fn new(e: &[V3]) -> Self {
        let o = scale(add(e[0], e[1]), 0.5);
        let x0 = sub(e[0], e[1]);
        let apart = length(x0);
        let x = scale(x0, 1.0 / apart);
        let y = normalize(sub([0.0, 1.0, 0.0], scale(x, x[1])));
        let mut z = cross(x, y);
        if z[2] < 0.0 {
            z = scale(z, -1.0);
        }
        Self { o, r: [x, y, z], sc: 63.0 / apart }
    }
    /// From the head frame (mm) back to the fit's frame (metres).
    fn to_world(&self, q: V3) -> V3 {
        let s = scale(q, 1.0 / self.sc);
        add(self.o, add(add(scale(self.r[0], s[0]), scale(self.r[1], s[1])), scale(self.r[2], s[2])))
    }
}

fn read_f32(path: &Path) -> Vec<V3> {
    let b = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    b.as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c) as f64).collect::<Vec<_>>().as_chunks::<3>().0.to_vec()
}

fn read_f64(path: &Path) -> Vec<V3> {
    let b = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    b.as_chunks::<8>().0.iter().map(|c| f64::from_le_bytes(*c)).collect::<Vec<_>>().as_chunks::<3>().0.to_vec()
}

struct Target {
    bvh: Bvh,
    normals: Vec<V3>,
    keep: Vec<bool>,
    v: Vec<V3>,
    tris: Vec<[u32; 3]>,
}

fn target(v: Vec<V3>, tris: Vec<[u32; 3]>, keep: Vec<bool>, outward: V3) -> Target {
    let mut normals: Vec<V3> = tris.iter().map(|&t| normalize(tri_normal(&v, t))).collect();
    // KOTOR's winding is not ours on every head: turn the normals so most face away from the head's middle
    let mut score = 0.0;
    for (k, &t) in tris.iter().enumerate() {
        let c = scale(add(add(v[t[0] as usize], v[t[1] as usize]), v[t[2] as usize]), 1.0 / 3.0);
        score += dot(normals[k], sub(c, outward)).signum();
    }
    if score < 0.0 {
        for n in &mut normals {
            *n = scale(*n, -1.0);
        }
    }
    Target { bvh: Bvh::new(v.clone(), tris.clone()), normals, keep, v, tris }
}

struct Weights {
    eye_hold: f64,
    eye_free: f64,
    lower_lip: f64,
    hold_lip_line: bool,
    lips: f64,
    lip_hold: f64,
    lip_free: f64,
    reverse: f64,
    lip_stiff: f64,
    neck_ramp: f64,
    smooth: f64,
    smooth_hold: f64,
    smooth_lips: f64,
    reverse_cap: f64,
    cap: f64,
    hold: f64,
    membrane: f64,
    stiff: Vec<f64>,
    rounds: usize,
    guard: usize,
    step: f64,
}

fn weights() -> Weights {
    let stiff: Vec<f64> = std::env::var("FF_STIFF")
        .ok()
        .map(|s| s.split(',').map(|x| x.parse().expect("FF_STIFF")).collect())
        .unwrap_or_else(|| vec![300.0, 100.0, 50.0, 30.0]);
    Weights {
        eye_hold: env_f("FF_EYE_HOLD", 15.0),
        eye_free: env_f("FF_EYE_FREE", 21.0),
        lower_lip: env_f("FF_LOWER_LIP", 0.1),
        hold_lip_line: env_f("FF_HOLD_LIP_LINE", 0.0) != 0.0,
        lips: env_f("FF_LIPS", 0.15),
        lip_hold: env_f("FF_LIP_HOLD", 9.0),
        lip_free: env_f("FF_LIP_FREE", 15.0),
        reverse: env_f("FF_REVERSE", 0.5),
        lip_stiff: env_f("FF_LIP_STIFF", 30.0),
        neck_ramp: env_f("FF_NECK_RAMP", 10.0),
        smooth: env_f("FF_SMOOTH", 3.0),
        smooth_hold: env_f("FF_SMOOTH_HOLD", 50.0),
        smooth_lips: env_f("FF_SMOOTH_LIPS", 1.0),
        reverse_cap: env_f("FF_REVERSE_CAP", 4.0),
        cap: env_f("FF_CAP", 8.0),
        hold: env_f("FF_HOLD", 20.0),
        membrane: env_f("FF_MEMBRANE", 0.1),
        stiff,
        rounds: env_f("FF_ROUNDS", 3.0) as usize,
        guard: env_f("FF_GUARD", 4.0) as usize,
        step: env_f("FF_STEP", 1.5),
    }
}

/// Triangles that turned over against the start, and pairs of neighbours that folded against each other where they met gently.
fn faults(sh: &Shared, start: &[V3], now: &[V3], pairs: &[[usize; 2]]) -> (Vec<bool>, usize, usize) {
    let n0: Vec<V3> = sh.tris.iter().map(|&t| normalize(tri_normal(start, t))).collect();
    let n1: Vec<V3> = sh.tris.iter().map(|&t| normalize(tri_normal(now, t))).collect();
    let mut bad = vec![false; sh.n];
    let (mut flipped, mut folded) = (0, 0);
    for (k, t) in sh.tris.iter().enumerate() {
        if t.iter().all(|&i| sh.hidden[i as usize]) {
            continue;
        }
        if dot(n0[k], n1[k]) < 0.0 {
            flipped += 1;
            for &i in t {
                bad[i as usize] = true;
            }
        }
    }
    for &[a, b] in pairs {
        if dot(n1[a], n1[b]) < 0.0 && dot(n0[a], n0[b]) > 0.707 {
            folded += 1;
            for &i in sh.tris[a].iter().chain(&sh.tris[b]) {
                bad[i as usize] = true;
            }
        }
    }
    (bad, flipped, folded)
}

fn fit_head(sh: &Shared, input: &Input, start_dir: &Path, w: &Weights, name: &str, hf: &HeadFrame) -> (Vec<V3>, Value) {
    let mm = |p: V3| scale(p, 1000.0);
    let today = read_f32(&start_dir.join("builds").join(format!("{name}.bin")));
    let s: Vec<V3> = sh.first.iter().map(|&f| mm(today[f as usize])).collect();
    let kv: Vec<V3> = input.points(&format!("heads/{name}/kotor_v")).into_iter().map(mm).collect();
    let kf = input.triangles(&format!("heads/{name}/kotor_f"));
    let kskin: Option<Vec<u8>> = input.has(&format!("extra/heads/{name}/kotor_skin")).then(|| input.u8s(&format!("extra/heads/{name}/kotor_skin")));
    let data = home().join(".claude/tools/likeness-fit-data");
    let bald_dirs = [data.join("makehuman_test/skull2/bald_caps"), data.join("top_face_v4_inputs/bald/ref")];
    let bald = bald_dirs.iter().find(|d| d.join(format!("{name}_ref.bin")).exists()).map(|d| {
        let r: Vec<V3> = read_f64(&d.join(format!("{name}_ref.bin"))).into_iter().map(|q| mm(hf.to_world(q))).collect();
        let real: Vec<bool> = std::fs::read(d.join(format!("{name}_real.bin"))).expect("real").iter().map(|&x| x != 0).collect();
        (r, real)
    });
    let centre = scale(add(sh.base_eyes[0], sh.base_eyes[1]), 0.5);
    let middle = add(centre, [0.0, 0.0, -80.0]);
    // on a haired head, KOTOR's hair triangles are not a target; a triangle counts as skin when two of its corners are skin
    let kkeep: Vec<bool> = match (&bald, &kskin) {
        (Some(_), Some(sk)) => kf.iter().map(|t| t.iter().filter(|&&i| sk[i as usize] != 0).count() >= 2).collect(),
        _ => vec![true; kf.len()],
    };
    let kot = target(kv, kf, kkeep, middle);
    let btarget = bald.as_ref().map(|(r, real)| {
        let keep: Vec<bool> = sh.tris.iter().map(|t| t.iter().any(|&i| !real[i as usize])).collect();
        target(r.clone(), sh.tris.clone(), keep, middle)
    });
    // the pull of each vertex, and whether it goes to the bald reference
    // the eye area is the same vertices on every head: those near the eyeballs' centres on the shared base
    let eye_d = &sh.eye_d;
    let ear_d = distance_to(&s, &sh.ears, 50.0);
    let neck_d = distance_to(&s, &sh.held_neck, 50.0);
    let lip_d = distance_to(&s, &sh.lip_line, 50.0);
    let lip_pts: Vec<V3> = s.iter().zip(&sh.lip_line).filter(|x| *x.1).map(|x| *x.0).collect();
    let mut a = vec![0.0; sh.n];
    let mut hold = vec![0.0; sh.n];
    let mut on_bald = vec![false; sh.n];
    for i in 0..sh.n {
        if sh.hidden[i] {
            continue;
        }
        let mut wt = 1.0;
        wt *= smoothstep(w.eye_hold, w.eye_free, eye_d[i]);
        wt *= smoothstep(2.0, 10.0, ear_d[i]);
        wt *= if sh.ears[i] { 0.0 } else { 1.0 };
        wt *= smoothstep(0.0, w.neck_ramp, neck_d[i]);
        wt *= smoothstep(0.5, 3.0, lip_d[i]);
        if lip_d[i] < w.lip_free {
            // the lips, both of them: KOTOR's few lip triangles only nudge the slider head's lips
            let lower = lip_pts.iter().min_by(|x, y| length(sub(**x, s[i])).total_cmp(&length(sub(**y, s[i])))).is_some_and(|q| s[i][1] < q[1]);
            let floor = if lower { w.lower_lip } else { w.lips };
            wt *= floor + (1.0 - floor) * smoothstep(w.lip_hold, w.lip_free, lip_d[i]);
        }
        a[i] = wt;
        if eye_d[i] < w.eye_free {
            hold[i] = w.hold * (1.0 - smoothstep(w.eye_hold, w.eye_free, eye_d[i]));
        }
        if sh.held_neck[i] || (w.hold_lip_line && sh.lip_line[i]) {
            hold[i] = w.hold;
        }
        if let Some((_, real)) = &bald {
            on_bald[i] = !real[i];
        }
    }
    // the pairs of neighbouring triangles for the fold guard
    let mut edges: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    for (k, t) in sh.tris.iter().enumerate() {
        for (x, y) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            edges.entry((x.min(y), x.max(y))).or_default().push(k);
        }
    }
    let pairs: Vec<[usize; 2]> = edges.values().filter(|f| f.len() == 2).map(|f| [f[0], f[1]]).collect();
    let ksamples = samples(&kot.v, &kot.tris, &kot.keep, w.step);
    let bsamples = btarget.as_ref().map(|b| samples(&b.v, &b.tris, &b.keep, w.step)).unwrap_or_default();

    let mut d = vec![[0.0; 3]; sh.n];
    // the lips are stiff, so they move with the face as one piece and keep the slider head's shape and the slit between them
    let mut extra_stiff: Vec<f64> = (0..sh.n).map(|i| 1.0 + w.lip_stiff * (1.0 - smoothstep(w.lip_hold, w.lip_free, lip_d[i]))).collect();
    let mut last_faults = (0, 0);
    let mut worst_cg: f64 = 0.0;
    for (si, &lambda) in w.stiff.iter().enumerate() {
        for round in 0..w.rounds {
            let x: Vec<V3> = (0..sh.n).map(|i| add(s[i], d[i])).collect();
            let normals = vertex_normals(&x, &sh.tris);
            let cap = if si == 0 { w.cap * 1.5 } else { w.cap };
            let mut m = Sparse::new(sh.n);
            let mut rhs = vec![[0.0; 3]; sh.n];
            // forward: each vertex to the closest point of its target
            for i in 0..sh.n {
                if a[i] > 0.0 {
                    let t = if on_bald[i] { btarget.as_ref().unwrap() } else { &kot };
                    let c = t.bvh.closest_with(x[i], |k| t.keep[k as usize] && dot(t.normals[k as usize], normals[i]) > 0.5);
                    if let Some(c) = c
                        && c.distance < cap
                    {
                        let dir = sub(c.point, x[i]);
                        let along = if c.distance > 0.5 { dot(normalize(dir), normals[i]).abs() } else { 1.0 };
                        if along > 0.6 {
                            m.add(i, i, a[i]);
                            rhs[i] = add(rhs[i], scale(sub(c.point, s[i]), a[i]));
                        }
                    }
                }
                if hold[i] > 0.0 {
                    m.add(i, i, hold[i]);
                }
            }
            // reverse: each sample of the target pulls the closest point of our surface
            let ours = Bvh::new(x.clone(), sh.tris.clone());
            let our_n: Vec<V3> = sh.tris.iter().map(|&t| normalize(tri_normal(&x, t))).collect();
            for (pts, t, bald_side) in [(&ksamples, &kot, false), (&bsamples, btarget.as_ref().unwrap_or(&kot), true)] {
                for &(p, k) in pts.iter() {
                    let nk = t.normals[k];
                    let c = ours.closest_with(p, |q| {
                        let tri = sh.tris[q as usize];
                        dot(our_n[q as usize], nk) > 0.5 && tri.iter().all(|&i| a[i as usize] > 0.0 && on_bald[i as usize] == bald_side)
                    });
                    let Some(c) = c else { continue };
                    if c.distance > w.reverse_cap {
                        continue;
                    }
                    // a target point that lies along our surface rather than in front of it or behind it has no partner on our head
                    if c.distance > 0.5 && dot(normalize(sub(p, c.point)), our_n[c.triangle as usize]).abs() < 0.8 {
                        continue;
                    }
                    let tri = sh.tris[c.triangle as usize];
                    let wv = tri.iter().map(|&i| a[i as usize]).fold(1.0, f64::min) * w.reverse * w.step * w.step;
                    let bc = c.barycentric;
                    // the point Σ b_j (s_j + d_j) is pulled to p
                    let sp = add(add(scale(s[tri[0] as usize], bc[0]), scale(s[tri[1] as usize], bc[1])), scale(s[tri[2] as usize], bc[2]));
                    let r = sub(p, sp);
                    for j in 0..3 {
                        for l in 0..3 {
                            m.add(tri[j] as usize, tri[l] as usize, wv * bc[j] * bc[l]);
                        }
                        rhs[tri[j] as usize] = add(rhs[tri[j] as usize], scale(r, wv * bc[j]));
                    }
                }
            }
            // stiffness: bending of the movement, and a little membrane, both stiffer where the guard found faults
            for i in 0..sh.n {
                for &j in &sh.nb[i] {
                    let ew = w.membrane * lambda * 0.5 * (extra_stiff[i] + extra_stiff[j as usize]) / sh.nb[i].len() as f64;
                    m.add(i, i, ew);
                    m.add(i, j as usize, -ew);
                }
            }
            let mut bend = Sparse::new(sh.n);
            for r in 0..sh.n {
                let e = lambda * extra_stiff[r];
                let row: Vec<(u32, f64)> = sh.lap.rows[r].iter().map(|(&c, &v)| (c, v)).collect();
                for &(p, vp) in &row {
                    for &(q, vq) in &row {
                        bend.add(p as usize, q as usize, e * vp * vq);
                    }
                }
            }
            let mut full = bend;
            for (i, row) in m.rows.iter().enumerate() {
                for (&c, &v) in row {
                    full.add(i, c as usize, v);
                }
            }
            let csr = full.csr();
            worst_cg = worst_cg.max(cg(&csr, &rhs, &mut d, 6000, 1e-7));
            let x1: Vec<V3> = (0..sh.n).map(|i| add(s[i], d[i])).collect();
            let (_, flipped, folded) = faults(sh, &s, &x1, &pairs);
            last_faults = (flipped, folded);
            if (flipped + folded) > 0 && round + 1 == w.rounds {
                // the guard: stiffen the faults and their neighbours, and solve the stage again
                for _ in 0..w.guard {
                    let x1: Vec<V3> = (0..sh.n).map(|i| add(s[i], d[i])).collect();
                    let (bad, f1, f2) = faults(sh, &s, &x1, &pairs);
                    last_faults = (f1, f2);
                    if f1 + f2 == 0 {
                        break;
                    }
                    let mut grow = bad.clone();
                    for i in 0..sh.n {
                        if bad[i] {
                            for &j in &sh.nb[i] {
                                grow[j as usize] = true;
                            }
                        }
                    }
                    for i in 0..sh.n {
                        if grow[i] {
                            extra_stiff[i] = (extra_stiff[i] * 4.0).min(STIFF_CAP);
                        }
                    }
                    let mut full = Sparse::new(sh.n);
                    for r in 0..sh.n {
                        let e = lambda * extra_stiff[r];
                        let row: Vec<(u32, f64)> = sh.lap.rows[r].iter().map(|(&c, &v)| (c, v)).collect();
                        for &(p, vp) in &row {
                            for &(q, vq) in &row {
                                full.add(p as usize, q as usize, e * vp * vq);
                            }
                        }
                    }
                    for (i, row) in m.rows.iter().enumerate() {
                        for (&c, &v) in row {
                            full.add(i, c as usize, v);
                        }
                    }
                    worst_cg = worst_cg.max(cg(&full.csr(), &rhs, &mut d, 6000, 1e-7));
                }
            }
        }
    }
    let mut x: Vec<V3> = (0..sh.n).map(|i| add(s[i], d[i])).collect();
    if w.smooth > 0.0 {
        // the last step smooths the shape itself, as the old fit's last step did: it solves (diag(c) + smooth L^T L) x = diag(c) fit, where c
        // is 1 on free skin and grows on the held eye area, the lips and the neck's rim, so they keep their shape
        let mut m = Sparse::new(sh.n);
        let mut rhs = vec![[0.0; 3]; sh.n];
        for i in 0..sh.n {
            let held = 1.0 - smoothstep(w.eye_hold, w.eye_free, eye_d[i]);
            let lips = 1.0 - smoothstep(w.lip_hold, w.lip_free, lip_d[i]);
            let neck = if sh.held_neck[i] { 1.0 } else { 0.0 };
            let c = 1.0 + w.smooth_hold * held.max(w.smooth_lips * lips).max(neck);
            m.add(i, i, c);
            rhs[i] = scale(x[i], c);
            let row: Vec<(u32, f64)> = sh.lap.rows[i].iter().map(|(&c, &v)| (c, v)).collect();
            for &(p, vp) in &row {
                for &(q, vq) in &row {
                    m.add(p as usize, q as usize, w.smooth * vp * vq);
                }
            }
        }
        let mut y = x.clone();
        worst_cg = worst_cg.max(cg(&m.csr(), &rhs, &mut y, 6000, 1e-9));
        // the smoothing would still round the lid's edge and pull the line between the lips toward the mouth's inside: the eye area
        // goes back to the slider head (its eye curve reads KOTOR's opening), and the lips to their shape before the smoothing
        for i in 0..sh.n {
            let lips = 1.0 - smoothstep(w.lip_hold, w.lip_free, lip_d[i]);
            let eye = 1.0 - smoothstep(w.eye_hold, w.eye_free, eye_d[i]);
            let p = add(scale(y[i], 1.0 - lips), scale(x[i], lips));
            y[i] = add(scale(p, 1.0 - eye), scale(s[i], eye));
        }
        x = y;
    }
    // the report: how far the fit and the start lie from KOTOR's surface, per vertex weighted by its pull
    let dist = |p: &[V3]| -> (f64, f64) {
        let mut v: Vec<f64> = (0..sh.n)
            .filter(|&i| a[i] >= 0.99 && !on_bald[i])
            .filter_map(|i| kot.bvh.closest_with(p[i], |k| kot.keep[k as usize]).map(|c| c.distance))
            .collect();
        v.sort_by(f64::total_cmp);
        let mean = v.iter().sum::<f64>() / v.len().max(1) as f64;
        (mean, v.get(v.len() * 95 / 100).copied().unwrap_or(0.0))
    };
    let (fm, f95) = dist(&x);
    let (sm, s95) = dist(&s);
    let moved: f64 = (0..sh.n).map(|i| length(sub(x[i], s[i]))).sum::<f64>() / sh.n as f64;
    let out: Vec<V3> = sh.group.iter().map(|&g| scale(x[g as usize], 0.001)).collect();
    let report = json!({
        "head": name, "bald": bald.is_some(),
        "fit_to_kotor_mm": fm, "fit_to_kotor_p95": f95, "start_to_kotor_mm": sm, "start_to_kotor_p95": s95,
        "moved_mm": moved, "worst_solver_residual": worst_cg, "flipped": last_faults.0, "folded": last_faults.1,
    });
    (out, report)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let set = args.first().expect("usage: free_fit <set name> [heads...]").clone();
    let data = home().join(".claude/tools/likeness-fit-data");
    let input_dir = std::env::var("FF_INPUT").map(PathBuf::from).unwrap_or_else(|_| data.join("sliders/input"));
    let start_dir = std::env::var("FF_START").map(PathBuf::from).unwrap_or_else(|_| data.join("freefit2/today"));
    let out_dir = std::env::var("FF_OUT").map(PathBuf::from).unwrap_or_else(|_| data.join("freefit2")).join(&set);
    std::fs::create_dir_all(&out_dir).expect("the set's folder");
    let input = Input::open(&input_dir);
    let sh = shared(&input);
    let w = weights();
    let hf = HeadFrame::new(&input.points("base_eyes"));
    let names: Vec<String> = if args.len() > 1 {
        args[1..].to_vec()
    } else {
        input.manifest["heads"].as_array().unwrap().iter().map(|h| h["name"].as_str().unwrap().to_string()).collect()
    };
    let t0 = std::time::Instant::now();
    let reports = parallel(names.len(), threads(), |k| {
        let (pos, rep) = fit_head(&sh, &input, &start_dir, &w, &names[k], &hf);
        let bytes: Vec<u8> = pos.iter().flat_map(|p| p.iter().flat_map(|&c| (c as f32).to_le_bytes())).collect();
        std::fs::write(out_dir.join(format!("{}.bin", names[k])), bytes).expect("write the fit");
        eprintln!("{} {}", names[k], rep);
        rep
    });
    let summary = json!({
        "set": set, "seconds": t0.elapsed().as_secs_f64(),
        "weights": {"eye_hold": w.eye_hold, "eye_free": w.eye_free, "lower_lip": w.lower_lip, "lips": w.lips, "lip_hold": w.lip_hold, "lip_free": w.lip_free, "reverse": w.reverse, "lip_stiff": w.lip_stiff, "neck_ramp": w.neck_ramp, "smooth": w.smooth, "smooth_hold": w.smooth_hold, "smooth_lips": w.smooth_lips, "reverse_cap": w.reverse_cap, "cap": w.cap,
                    "hold": w.hold, "membrane": w.membrane, "stiff": w.stiff, "rounds": w.rounds, "guard": w.guard, "step": w.step},
        "heads": reports,
    });
    std::fs::write(out_dir.join("report.json"), serde_json::to_string_pretty(&summary).unwrap()).expect("write the report");
    let mean = |k: &str| reports.iter().map(|r| r[k].as_f64().unwrap()).sum::<f64>() / reports.len() as f64;
    println!(
        "{} heads in {:.0} s: fit {:.3} mm from KOTOR (p95 {:.2}), start {:.3} mm (p95 {:.2}), {} flipped, {} folded",
        reports.len(),
        t0.elapsed().as_secs_f64(),
        mean("fit_to_kotor_mm"),
        mean("fit_to_kotor_p95"),
        mean("start_to_kotor_mm"),
        mean("start_to_kotor_p95"),
        reports.iter().map(|r| r["flipped"].as_u64().unwrap()).sum::<u64>(),
        reports.iter().map(|r| r["folded"].as_u64().unwrap()).sum::<u64>()
    );
}
