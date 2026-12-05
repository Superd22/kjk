//! What the two roughness readings share (r27_top_rough and r116_skin_rough): the head frame, the viewer's meshes, the sampling of a skin
//! with the normals the viewer draws, the nearest-point search, the roughness of one probe, and the number formats of the printouts.
//! Each of the two binaries includes this file with `#[path]`, so every function is used by one of them at least.
#![allow(dead_code)]

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use head_readings::io;
use nalgebra::{Matrix3, Vector3};

pub type V3 = [f64; 3];

// ---------- small vector helpers ----------

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

pub fn dist(a: V3, b: V3) -> f64 {
    norm(sub(a, b))
}

// ---------- the folders of the head work ----------

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME is not set"))
}

pub fn data() -> PathBuf {
    home().join(".claude/tools/likeness-fit-data")
}

/// The slider test's inputs: the base's zones, skin, groups and eyes.
pub fn input() -> PathBuf {
    data().join("sliders/input")
}

pub fn web() -> PathBuf {
    data().join("sliders/web")
}

pub fn need(p: PathBuf) -> PathBuf {
    if !p.exists() {
        eprintln!("missing file: {}", p.display());
        std::process::exit(1);
    }
    p
}

/// The names of the 57 heads, in the order of the slider test's heads.json.
pub fn heads() -> Vec<String> {
    let j = io::json(&need(web().join("heads.json")));
    j.as_array().expect("heads.json is a list").iter().map(|h| h["name"].as_str().expect("a head has a name").to_string()).collect()
}

pub fn env_f64(name: &str, default: f64) -> f64 {
    match std::env::var(name) {
        Ok(v) => v.trim().parse().unwrap_or_else(|_| panic!("{name}={v} is not a number")),
        Err(_) => default,
    }
}

// ---------- the head frame ----------

/// `Frame::head`: from the base's world metres to head-frame millimetres. The origin is between the eyes, x runs across the face (the head's
/// left is +x), y is up and z is forward.
pub struct Frame {
    o: V3,
    r: [V3; 3],
    sc: f64,
}

impl Frame {
    pub fn load() -> Self {
        let e = io::f64s(&need(input().join("base_eyes.bin")));
        let (e0, e1) = ([e[0], e[1], e[2]], [e[3], e[4], e[5]]);
        let o = [(e0[0] + e1[0]) / 2.0, (e0[1] + e1[1]) / 2.0, (e0[2] + e1[2]) / 2.0];
        let mut x = sub(e0, e1);
        let apart = norm(x);
        x = [x[0] / apart, x[1] / apart, x[2] / apart];
        let mut y = [0.0 - x[1] * x[0], 1.0 - x[1] * x[1], 0.0 - x[1] * x[2]];
        let ny = norm(y);
        y = [y[0] / ny, y[1] / ny, y[2] / ny];
        let mut z = cross(x, y);
        if z[2] < 0.0 {
            z = [-z[0], -z[1], -z[2]];
        }
        Self { o, r: [x, y, z], sc: 63.0 / apart }
    }

    pub fn local(&self, p: V3) -> V3 {
        let q = sub(p, self.o);
        [dot(q, self.r[0]) * self.sc, dot(q, self.r[1]) * self.sc, dot(q, self.r[2]) * self.sc]
    }
}

pub fn f32_points(path: &Path) -> Vec<V3> {
    let a = io::f32s(path);
    assert!(a.len().is_multiple_of(3), "{}: not a list of points", path.display());
    a.as_chunks::<3>().0.iter().map(|c| [c[0] as f64, c[1] as f64, c[2] as f64]).collect()
}

// ---------- a viewer build's mesh ----------

/// The triangles the viewer draws (mhbuild.mjs with FULL=1) and which of their vertices are visible skin.
pub struct Mesh {
    pub tris: Vec<[usize; 3]>,
    pub skin: Vec<bool>,
    /// The three base vertices each added vertex was made from.
    pub parents: Vec<[usize; 3]>,
}

pub fn load_mesh(bdir: &Path) -> Mesh {
    let tris: Vec<[usize; 3]> = io::u32s(&need(bdir.join("full_tris.bin"))).as_chunks::<3>().0.iter().map(|c| [c[0] as usize, c[1] as usize, c[2] as usize]).collect();
    let parents: Vec<[usize; 3]> =
        io::u32s(&need(bdir.join("full_parents.bin"))).as_chunks::<3>().0.iter().map(|c| [c[0] as usize, c[1] as usize, c[2] as usize]).collect();
    let base: Vec<bool> = io::u8s(&need(input().join("skin.bin"))).iter().map(|&b| b != 0).collect();
    let mut skin = base.clone();
    skin.extend(parents.iter().map(|p| p.iter().all(|&i| base[i])));
    Mesh { tris, skin, parents }
}

/// The distinct vertices of skin triangles that also touch a hidden vertex (the edge of the eye's opening), within 24 mm of an eyeball's
/// centre, in the head frame.
pub fn opening(v: &[V3], mesh: &Mesh) -> Vec<V3> {
    let mut edge = vec![false; v.len()];
    for t in &mesh.tris {
        let skin_n = t.iter().filter(|&&i| mesh.skin[i]).count();
        if skin_n > 0 && skin_n < 3 {
            for &i in t {
                if mesh.skin[i] {
                    edge[i] = true;
                }
            }
        }
    }
    (0..v.len())
        .filter(|&i| edge[i])
        .map(|i| v[i])
        .filter(|&p| dist(p, [31.5, 0.0, 0.0]).min(dist(p, [-31.5, 0.0, 0.0])) < 24.0)
        .collect()
}

/// KOTOR's raw face mesh of a head (jaw_v4_scratch/k0) in the head frame's millimetres, as the OBJ gives it.
pub fn kotor(h: &str) -> (Vec<V3>, Vec<[usize; 3]>) {
    let (v, t) = io::obj(&need(data().join("jaw_v4_scratch/k0").join(format!("{h}_kotor.obj"))));
    (v, t.into_iter().map(|t| [t[0] as usize, t[1] as usize, t[2] as usize]).collect())
}

/// Head h's hairline: the height in mm over the eyes' line at each x across (link9/hairline). `None` is a bald head, where nothing is cut.
pub struct Hairline {
    x: Vec<f64>,
    y: Vec<f64>,
}

impl Hairline {
    pub fn load(h: &str) -> Option<Option<Self>> {
        let f = data().join("top_face_v4_inputs/link9/hairline").join(format!("{h}.json"));
        if !f.exists() {
            return None;
        }
        Some(Self::from_file(&f))
    }

    fn from_file(f: &Path) -> Option<Self> {
        let j = io::json(f);
        let get = |k: &str| -> Vec<f64> { j[k].as_array().expect("a hairline list").iter().map(|v| v.as_f64().expect("a number")).collect() };
        let (x, y) = (get("x"), get("y"));
        if x.is_empty() {
            None
        } else {
            Some(Self { x, y })
        }
    }

    /// numpy's `interp`: the ends are held beyond the first and last x.
    pub fn at(&self, x: f64) -> f64 {
        let (xs, ys) = (&self.x, &self.y);
        if x <= xs[0] {
            return ys[0];
        }
        if x >= xs[xs.len() - 1] {
            return ys[ys.len() - 1];
        }
        let i = xs.partition_point(|&q| q <= x) - 1;
        let s = (ys[i + 1] - ys[i]) / (xs[i + 1] - xs[i]);
        s * (x - xs[i]) + ys[i]
    }

    /// Every head's hairline that has one, for the median hairline of a head with no file.
    pub fn all() -> Vec<Self> {
        let dir = data().join("top_face_v4_inputs/link9/hairline");
        let mut names: Vec<_> = std::fs::read_dir(need(dir.clone())).expect("the hairline folder").filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().to_string()).collect();
        names.sort();
        names.iter().filter(|n| n.ends_with(".json")).filter_map(|n| Self::from_file(&dir.join(n))).collect()
    }
}

// ---------- the viewer's normals and the sampling of a skin ----------

/// Each vertex's normal as the viewer draws it: the sum of its triangles' area-weighted normals, made unit length.
pub fn vnormals(v: &[V3], t: &[[usize; 3]]) -> Vec<V3> {
    let fn_: Vec<V3> = t.iter().map(|tri| cross(sub(v[tri[1]], v[tri[0]]), sub(v[tri[2]], v[tri[0]]))).collect();
    let mut n = vec![[0.0f64; 3]; v.len()];
    for k in 0..3 {
        for (tri, f) in t.iter().zip(&fn_) {
            let s = &mut n[tri[k]];
            s[0] += f[0];
            s[1] += f[1];
            s[2] += f[2];
        }
    }
    n.into_iter()
        .map(|a| {
            let l = norm(a) + 1e-15;
            [a[0] / l, a[1] / l, a[2] / l]
        })
        .collect()
}

#[derive(Default)]
pub struct Fx(u64);

impl Hasher for Fx {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(b as u64);
        }
    }

    fn write_u64(&mut self, x: u64) {
        self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    fn write_i64(&mut self, x: i64) {
        self.write_u64(x as u64);
    }

    fn write_i32(&mut self, x: i32) {
        self.write_u64(x as u32 as u64);
    }
}

pub type FxMap<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>;

pub struct Samples {
    pub p: Vec<V3>,
    pub n: Vec<V3>,
    /// The tag of the triangle's vertex nearest to each sample, when tags were given.
    pub tag: Vec<i32>,
}

/// Points every `step` mm over the triangles t, each with the normal the viewer draws there (its vertices' normals, changing evenly across
/// the triangle), and with `tag` (one value per vertex) the tag of the triangle's vertex nearest to it. One point is kept per cube of side
/// `step`: the first met, going through the triangles from the shortest subdivision to the longest.
pub fn sample(v: &[V3], t: &[[usize; 3]], step: f64, tag: Option<&[i32]>) -> Samples {
    let vn = vnormals(v, t);
    let ks: Vec<usize> = t
        .iter()
        .map(|tri| {
            let (a, b, c) = (v[tri[0]], v[tri[1]], v[tri[2]]);
            let e = dist(b, a).max(dist(c, b)).max(dist(a, c));
            ((e / step).ceil() as usize).max(1)
        })
        .collect();
    let mut order: Vec<usize> = (0..t.len()).collect();
    order.sort_by_key(|&i| ks[i]);
    let mut seen: FxMap<(i64, i64, i64), ()> = FxMap::default();
    let mut out = Samples { p: Vec::new(), n: Vec::new(), tag: Vec::new() };
    for &ti in &order {
        let k = ks[ti];
        let tri = t[ti];
        let (a, b, c) = (v[tri[0]], v[tri[1]], v[tri[2]]);
        let (na, nb, nc) = (vn[tri[0]], vn[tri[1]], vn[tri[2]]);
        for wi in 0..=k {
            for ui in 0..=(k - wi) {
                let u = ui as f64 / k as f64;
                let w = wi as f64 / k as f64;
                let mut p = [0.0; 3];
                let mut n = [0.0; 3];
                for d in 0..3 {
                    p[d] = a[d] + u * (b[d] - a[d]) + w * (c[d] - a[d]);
                    n[d] = na[d] + u * (nb[d] - na[d]) + w * (nc[d] - na[d]);
                }
                let key = ((p[0] / step).floor() as i64, (p[1] / step).floor() as i64, (p[2] / step).floor() as i64);
                if seen.insert(key, ()).is_some() {
                    continue;
                }
                let l = norm(n) + 1e-15;
                out.p.push(p);
                out.n.push([n[0] / l, n[1] / l, n[2] / l]);
                if let Some(tag) = tag {
                    let c0 = 1.0 - u - w;
                    let near = if c0 >= u && c0 >= w {
                        0
                    } else if u >= w {
                        1
                    } else {
                        2
                    };
                    out.tag.push(tag[tri[near]]);
                }
            }
        }
    }
    out
}

/// The index of one point per cube of side `step` (the first met), in increasing order.
pub fn thin(p: &[V3], step: f64) -> Vec<usize> {
    let mut seen: FxMap<(i64, i64, i64), ()> = FxMap::default();
    let mut out = Vec::new();
    for (i, q) in p.iter().enumerate() {
        if seen.insert(((q[0] / step).floor() as i64, (q[1] / step).floor() as i64, (q[2] / step).floor() as i64), ()).is_none() {
            out.push(i);
        }
    }
    out
}

// ---------- the nearest point ----------

/// A k-d tree over a list of points, for the nearest point of a query.
pub struct KdTree<'a> {
    pts: &'a [V3],
    idx: Vec<u32>,
}

impl<'a> KdTree<'a> {
    pub fn new(pts: &'a [V3]) -> Self {
        let mut idx: Vec<u32> = (0..pts.len() as u32).collect();
        Self::build(pts, &mut idx, 0);
        Self { pts, idx }
    }

    fn build(pts: &[V3], idx: &mut [u32], depth: usize) {
        if idx.len() < 2 {
            return;
        }
        let axis = depth % 3;
        let mid = idx.len() / 2;
        idx.select_nth_unstable_by(mid, |&a, &b| pts[a as usize][axis].total_cmp(&pts[b as usize][axis]));
        let (l, r) = idx.split_at_mut(mid);
        Self::build(pts, l, depth + 1);
        Self::build(pts, &mut r[1..], depth + 1);
    }

    /// The index of the nearest point and its distance.
    pub fn nearest(&self, q: V3) -> (usize, f64) {
        let mut best = (usize::MAX, f64::INFINITY);
        self.search(&self.idx, 0, q, &mut best);
        (best.0, best.1.sqrt())
    }

    fn search(&self, idx: &[u32], depth: usize, q: V3, best: &mut (usize, f64)) {
        if idx.is_empty() {
            return;
        }
        let axis = depth % 3;
        let mid = idx.len() / 2;
        let i = idx[mid] as usize;
        let p = self.pts[i];
        let d = sub(p, q);
        let d2 = dot(d, d);
        if d2 < best.1 {
            *best = (i, d2);
        }
        let delta = q[axis] - p[axis];
        let (near, far) = if delta < 0.0 { (&idx[..mid], &idx[mid + 1..]) } else { (&idx[mid + 1..], &idx[..mid]) };
        self.search(near, depth + 1, q, best);
        if delta * delta < best.1 {
            self.search(far, depth + 1, q, best);
        }
    }
}

// ---------- the roughness of a probe ----------

/// The points of a skin binned in cubes of the reading's radius, so a probe looks only in the 27 cubes round it.
struct Grid {
    cell: f64,
    cells: FxMap<(i32, i32, i32), Vec<u32>>,
}

impl Grid {
    fn new(points: &[V3], cell: f64) -> Self {
        let mut cells: FxMap<(i32, i32, i32), Vec<u32>> = FxMap::default();
        for (i, p) in points.iter().enumerate() {
            cells.entry(Self::key(p, cell)).or_default().push(i as u32);
        }
        Self { cell, cells }
    }

    fn key(p: &V3, cell: f64) -> (i32, i32, i32) {
        ((p[0] / cell).floor() as i32, (p[1] / cell).floor() as i32, (p[2] / cell).floor() as i32)
    }

    /// The points closer to `p` than `r`, with their squared distances.
    fn near(&self, points: &[V3], p: &V3, r: f64, out: &mut Vec<(f64, u32)>) {
        out.clear();
        let (x, y, z) = Self::key(p, self.cell);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let Some(list) = self.cells.get(&(x + dx, y + dy, z + dz)) else { continue };
                    for &i in list {
                        let d = sub(points[i as usize], *p);
                        let d2 = dot(d, d);
                        if d2 < r * r {
                            out.push((d2, i));
                        }
                    }
                }
            }
        }
    }
}

/// Each probe's shading roughness in degrees: the root mean square angle between the drawn normals of the samples within `r` of it (the
/// nearest `kmax` of them) and the field fitted to them that changes evenly across the patch (each component a plane in the patch's own two
/// axes). A broad plane or an even bend reads near 0. NaN where fewer than 12 samples lie within `r`.
///
/// The patch's first axis is the normal's cross product with the world's up. `axis_switch` takes the world's x instead where the patch faces
/// within 26 degrees of straight up or down (the whole head's reading needs it for the top of the skull and the neck).
pub fn rough(s: &[V3], sn: &[V3], probes: &[V3], r: f64, kmax: usize, axis_switch: bool) -> Vec<f64> {
    let grid = Grid::new(s, r);
    let mut near: Vec<(f64, u32)> = Vec::new();
    probes
        .iter()
        .map(|p| {
            grid.near(s, p, r, &mut near);
            if near.len() > kmax {
                near.select_nth_unstable_by(kmax, |a, b| a.0.total_cmp(&b.0));
                near.truncate(kmax);
            }
            if near.len() < 12 {
                return f64::NAN;
            }
            patch(s, sn, p, &near, axis_switch)
        })
        .collect()
}

fn patch(s: &[V3], sn: &[V3], p: &V3, near: &[(f64, u32)], axis_switch: bool) -> f64 {
    let mut n0 = [0.0; 3];
    for &(_, i) in near {
        let n = sn[i as usize];
        n0 = [n0[0] + n[0], n0[1] + n[1], n0[2] + n[2]];
    }
    let l = norm(n0) + 1e-15;
    n0 = [n0[0] / l, n0[1] / l, n0[2] / l];
    let reference = if axis_switch && n0[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let mut t1 = cross(n0, reference);
    let l = norm(t1) + 1e-15;
    t1 = [t1[0] / l, t1[1] / l, t1[2] / l];
    let t2 = cross(n0, t1);
    let mut a = Matrix3::<f64>::zeros();
    let mut b = Matrix3::<f64>::zeros();
    let rows: Vec<(Vector3<f64>, Vector3<f64>)> = near
        .iter()
        .map(|&(_, i)| {
            let q = sub(s[i as usize], *p);
            let n = sn[i as usize];
            (Vector3::new(1.0, dot(q, t1), dot(q, t2)), Vector3::new(n[0], n[1], n[2]))
        })
        .collect();
    for (x, n) in &rows {
        a += x * x.transpose();
        b += x * n.transpose();
    }
    a += Matrix3::<f64>::identity() * 1e-6;
    let Some(coef) = a.lu().solve(&b) else { return f64::NAN };
    let res: f64 = rows.iter().map(|(x, n)| (n - coef.transpose() * x).norm_squared()).sum();
    (res / rows.len() as f64).sqrt().to_degrees()
}

// ---------- running over the heads ----------

/// `f(0)`, `f(1)` ... `f(n - 1)` on PROCS threads (the number of cores by default), the results in order.
pub fn par_map<T: Send, F: Fn(usize) -> T + Sync>(n: usize, f: F) -> Vec<T> {
    let procs = std::env::var("PROCS").ok().and_then(|v| v.parse().ok()).unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |c| c.get()));
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<Option<T>>> = Mutex::new((0..n).map(|_| None).collect());
    std::thread::scope(|sc| {
        for _ in 0..procs.min(n.max(1)) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                if i >= n {
                    break;
                }
                let v = f(i);
                out.lock().expect("a reading thread panicked")[i] = Some(v);
            });
        }
    });
    out.into_inner().expect("a reading thread panicked").into_iter().map(|v| v.expect("every head is read")).collect()
}

// ---------- statistics and number formats ----------

pub fn nanmean(v: &[f64]) -> f64 {
    let ok: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    if ok.is_empty() {
        f64::NAN
    } else {
        ok.iter().sum::<f64>() / ok.len() as f64
    }
}

/// numpy's `median`: NaN when any value is NaN.
pub fn median(v: &[f64]) -> f64 {
    if v.iter().any(|x| x.is_nan()) {
        return f64::NAN;
    }
    percentile(v, 50.0)
}

pub fn nanmedian(v: &[f64]) -> f64 {
    let ok: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    if ok.is_empty() {
        f64::NAN
    } else {
        percentile(&ok, 50.0)
    }
}

/// numpy's `percentile` with its default linear interpolation.
pub fn percentile(v: &[f64], q: f64) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    let pos = q / 100.0 * (s.len() - 1) as f64;
    let lo = pos.floor() as usize;
    let hi = (lo + 1).min(s.len() - 1);
    let f = pos - lo as f64;
    s[lo] + (s[hi] - s[lo]) * f
}

/// Python's `f"{x:.{prec}f}"`.
pub fn fixed(x: f64, prec: usize) -> String {
    if x.is_nan() {
        "nan".into()
    } else if x.is_infinite() {
        if x > 0.0 { "inf".into() } else { "-inf".into() }
    } else {
        format!("{x:.prec$}")
    }
}

/// Python's `str(x)` of a float.
pub fn pystr(x: f64) -> String {
    if x.is_finite() && x.fract() == 0.0 && x.abs() < 1e16 {
        format!("{x:.1}")
    } else {
        format!("{x}")
    }
}

/// A number as Python's `json.dump` writes it (NaN stays the bare word NaN).
pub fn json_num(x: f64) -> String {
    if x.is_nan() {
        "NaN".into()
    } else if x.is_infinite() {
        if x > 0.0 { "Infinity".into() } else { "-Infinity".into() }
    } else {
        format!("{x:?}")
    }
}

pub fn json_opt(x: Option<f64>) -> String {
    x.map_or_else(|| "null".to_string(), json_num)
}

pub fn json_str(s: &str) -> String {
    serde_json::to_string(s).expect("a string is JSON")
}

/// A saved reading, read back: Python's bare `NaN` becomes `null` first, since serde_json does not read it.
pub fn read_saved(path: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(need(path.to_path_buf())).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let text = text.replace("NaN", "null");
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}
