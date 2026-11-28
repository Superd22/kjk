//! What the top-of-the-face readings 25, 26 and 28 share: the paths, the head frame, the sampling of the skin and a few number helpers.
//! It is a plain module that those three binaries include by path, so it is not a binary itself.

#![allow(dead_code)]

use head_readings::io;
use std::collections::HashSet;
use std::hash::{BuildHasherDefault, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

pub type P3 = [f64; 3];

pub fn data_dir() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME")).join(".claude/tools/likeness-fit-data")
}

pub fn input_dir() -> PathBuf {
    data_dir().join("sliders/input")
}

pub fn k0_dir() -> PathBuf {
    data_dir().join("jaw_v4_scratch/k0")
}

pub fn t9_dir() -> PathBuf {
    data_dir().join("top_face_v4_inputs/link9")
}

/// A floating-point environment variable, or the default when it is not set.
pub fn env_f64(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().map_or(default, |s| s.trim().parse().unwrap_or_else(|_| panic!("{name}={s} is not a number")))
}

/// The heads the readings run on: the heads of `heads.json` that have a target in the old chain's link 7, as `THEADS` of top_lib.py does,
/// or the heads named in `HEADS` (comma separated) when it is set.
pub fn read_heads() -> Vec<String> {
    let all: Vec<String> =
        io::json(&data_dir().join("sliders/web/heads.json")).as_array().unwrap().iter().map(|h| h["name"].as_str().unwrap().to_string()).collect();
    let theads: Vec<String> = all.into_iter().filter(|h| t9_dir().join("targets_l").join(format!("{h}_target.obj")).exists()).collect();
    match std::env::var("HEADS") {
        Ok(s) if s.split(',').any(|x| !x.is_empty()) => s.split(',').filter(|x| !x.is_empty()).map(str::to_string).collect(),
        _ => theads,
    }
}

/// The map from world metres to the head frame in mm (`Frame::head` of measure.rs, as `frame()` of top_lib.py).
pub struct Frame {
    origin: P3,
    rows: [P3; 3],
    scale: f64,
}

impl Frame {
    pub fn head() -> Frame {
        let e = io::f64s(&input_dir().join("base_eyes.bin"));
        let (e0, e1) = ([e[0], e[1], e[2]], [e[3], e[4], e[5]]);
        let o = [0.5 * (e0[0] + e1[0]), 0.5 * (e0[1] + e1[1]), 0.5 * (e0[2] + e1[2])];
        let mut x = [e0[0] - e1[0], e0[1] - e1[1], e0[2] - e1[2]];
        let apart = norm(x);
        x = [x[0] / apart, x[1] / apart, x[2] / apart];
        let mut y = [0.0 - x[1] * x[0], 1.0 - x[1] * x[1], 0.0 - x[1] * x[2]];
        let ny = norm(y);
        y = [y[0] / ny, y[1] / ny, y[2] / ny];
        let mut z = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        if z[2] < 0.0 {
            z = [-z[0], -z[1], -z[2]];
        }
        Frame { origin: o, rows: [x, y, z], scale: 63.0 / apart }
    }

    pub fn local(&self, p: P3) -> P3 {
        let d = [p[0] - self.origin[0], p[1] - self.origin[1], p[2] - self.origin[2]];
        let dot = |r: &P3| (d[0] * r[0] + d[1] * r[1] + d[2] * r[2]) * self.scale;
        [dot(&self.rows[0]), dot(&self.rows[1]), dot(&self.rows[2])]
    }
}

fn norm(v: P3) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// A build directory's triangles of the viewer's own mesh, and which of its vertices are skin (`load` of top_mesh.py).
pub struct Mesh {
    pub tris: Vec<[u32; 3]>,
    pub skin: Vec<bool>,
}

impl Mesh {
    pub fn load(dir: &Path) -> Mesh {
        let t = io::u32s(&dir.join("full_tris.bin"));
        let pa = io::u32s(&dir.join("full_parents.bin"));
        let mut skin: Vec<bool> = io::u8s(&input_dir().join("skin.bin")).iter().map(|&b| b != 0).collect();
        let base = skin.len();
        for p in pa.as_chunks::<3>().0 {
            skin.push(p.iter().all(|&i| skin[i as usize]));
        }
        assert!(base <= skin.len());
        Mesh { tris: t.as_chunks::<3>().0.to_vec(), skin }
    }

    /// The triangles whose three vertices are skin.
    pub fn skin_tris(&self) -> Vec<[u32; 3]> {
        self.tris.iter().copied().filter(|t| t.iter().all(|&i| self.skin[i as usize])).collect()
    }
}

/// A head's `<name>.full.bin` in the head frame.
pub fn head_vertices(dir: &Path, name: &str, frame: &Frame) -> Vec<P3> {
    io::f32s(&dir.join(format!("{name}.full.bin"))).as_chunks::<3>().0.iter().map(|c| frame.local([f64::from(c[0]), f64::from(c[1]), f64::from(c[2])])).collect()
}

/// KOTOR's own skin of a head, with its triangles.
pub fn kotor_mesh(name: &str) -> (Vec<P3>, Vec<[u32; 3]>) {
    io::obj(&k0_dir().join(format!("{name}_kotor.obj")))
}

/// The corners of a triangle.
pub fn corners(v: &[P3], t: &[u32; 3]) -> [P3; 3] {
    [v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]]
}

/// The mean of a triangle's corners.
pub fn centre(v: &[P3], t: &[u32; 3]) -> P3 {
    let c = corners(v, t);
    [(c[0][0] + c[1][0] + c[2][0]) / 3.0, (c[0][1] + c[1][1] + c[2][1]) / 3.0, (c[0][2] + c[1][2] + c[2][2]) / 3.0]
}

#[derive(Default)]
pub struct CellHasher(u64);

impl Hasher for CellHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0.rotate_left(5) ^ u64::from(b)).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
    }
    fn write_i64(&mut self, i: i64) {
        self.0 = (self.0.rotate_left(5) ^ i as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

/// Points every `step` mm over the triangles `t`, with one point kept per cube of side `step` (the first met), in the order of `sample`
/// of top_rough.py: the triangles grouped by the number of divisions of their longest edge, the smallest number first.
pub fn sample(v: &[P3], t: &[[u32; 3]], step: f64) -> Vec<P3> {
    let divisions: Vec<usize> = t
        .iter()
        .map(|tri| {
            let [a, b, c] = corners(v, tri);
            let e = dist(a, b).max(dist(b, c)).max(dist(c, a));
            ((e / step).ceil() as usize).max(1)
        })
        .collect();
    let mut order: Vec<usize> = (0..t.len()).collect();
    order.sort_by_key(|&i| divisions[i]);
    let mut seen: HashSet<[i64; 3], BuildHasherDefault<CellHasher>> = HashSet::default();
    let mut out = Vec::new();
    for &i in &order {
        let k = divisions[i];
        let [a, b, c] = corners(v, &t[i]);
        let kf = k as f64;
        for w in 0..=k {
            for u in 0..=(k - w) {
                let (u, w) = (u as f64 / kf, w as f64 / kf);
                let p = [
                    a[0] + u * (b[0] - a[0]) + w * (c[0] - a[0]),
                    a[1] + u * (b[1] - a[1]) + w * (c[1] - a[1]),
                    a[2] + u * (b[2] - a[2]) + w * (c[2] - a[2]),
                ];
                if seen.insert([(p[0] / step).floor() as i64, (p[1] / step).floor() as i64, (p[2] / step).floor() as i64]) {
                    out.push(p);
                }
            }
        }
    }
    out
}

fn dist(a: P3, b: P3) -> f64 {
    norm([a[0] - b[0], a[1] - b[1], a[2] - b[2]])
}

/// `numpy.interp(x, xp, fp, left, right)` with NaN to the left and right, over the grid `xs` and the values `fp` that are finite.
pub fn interp_nan_outside(xs: &[f64], z: &[f64]) -> Vec<f64> {
    let (xp, fp): (Vec<f64>, Vec<f64>) = xs.iter().zip(z).filter(|(_, f)| f.is_finite()).map(|(a, b)| (*a, *b)).unzip();
    xs.iter().map(|&x| interp_one(x, &xp, &fp, f64::NAN, f64::NAN)).collect()
}

/// `numpy.interp` of one point.
pub fn interp_one(x: f64, xp: &[f64], fp: &[f64], left: f64, right: f64) -> f64 {
    let n = xp.len();
    if x.is_nan() {
        return x;
    }
    if x < xp[0] {
        return left;
    }
    if x > xp[n - 1] {
        return right;
    }
    if x == xp[n - 1] {
        return fp[n - 1];
    }
    let j = xp.partition_point(|&q| q <= x) - 1;
    let slope = (fp[j + 1] - fp[j]) / (xp[j + 1] - xp[j]);
    slope * (x - xp[j]) + fp[j]
}

/// `numpy.median` of values without NaN; NaN for none.
pub fn median(v: &[f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let n = s.len();
    if n % 2 == 1 {
        s[n / 2]
    } else {
        0.5 * (s[n / 2 - 1] + s[n / 2])
    }
}

/// `numpy.nanmedian`.
pub fn nanmedian(v: &[f64]) -> f64 {
    median(&v.iter().copied().filter(|x| !x.is_nan()).collect::<Vec<_>>())
}

/// Python's `round(x, digits)`: the nearest number to the decimal that `x` rounds to.
pub fn round_to(x: f64, digits: usize) -> f64 {
    if !x.is_finite() {
        return x;
    }
    format!("{x:.digits$}").parse().unwrap()
}

/// How Python's `repr` writes a float.
pub fn py_repr(x: f64) -> String {
    if x.is_nan() {
        return "nan".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf".into() } else { "-inf".into() };
    }
    if x == x.trunc() && x.abs() < 1e16 {
        return format!("{x:.1}");
    }
    let s = format!("{x:?}");
    match s.split_once('e') {
        Some((m, e)) => {
            let (sign, digits) = e.strip_prefix('-').map_or(('+', e), |d| ('-', d));
            format!("{m}e{sign}{digits:0>2}")
        }
        None => s,
    }
}

/// A number the way Python's `json.dump` writes it.
pub fn json_num(x: f64) -> String {
    if x.is_nan() {
        "NaN".into()
    } else if x.is_infinite() {
        if x > 0.0 { "Infinity".into() } else { "-Infinity".into() }
    } else {
        py_repr(x)
    }
}

pub fn json_opt(x: Option<f64>) -> String {
    x.map_or_else(|| "null".into(), json_num)
}

/// Python's `f"{x:g}"` for the numbers these readings print.
pub fn fmt_g(x: f64) -> String {
    if x == x.trunc() { format!("{x:.0}") } else { format!("{x}") }
}

/// Python's `{x:.Nf}` (NaN is written `nan`).
pub fn fixed(x: f64, digits: usize) -> String {
    if x.is_nan() { "nan".into() } else { format!("{x:.digits$}") }
}

/// Runs `job` on every index of `0..n` over all cores and returns the results in order.
pub fn par_map<T: Send>(n: usize, job: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let slots: Vec<std::sync::Mutex<Option<T>>> = (0..n).map(|_| std::sync::Mutex::new(None)).collect();
    let threads = std::thread::available_parallelism().map_or(4, |c| c.get()).min(n.max(1));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= n {
                        break;
                    }
                    *slots[i].lock().unwrap() = Some(job(i));
                }
            });
        }
    });
    slots.into_iter().map(|m| m.into_inner().unwrap().unwrap()).collect()
}

/// The `label=directory` arguments after the output file.
pub fn sources(args: &[String]) -> Vec<(String, PathBuf)> {
    args.iter().map(|a| a.split_once('=').map(|(l, d)| (l.to_string(), PathBuf::from(d))).unwrap_or_else(|| panic!("{a} is not label=directory"))).collect()
}
