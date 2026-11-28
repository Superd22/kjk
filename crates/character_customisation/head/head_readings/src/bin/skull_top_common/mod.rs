//! What readings 111, 114 and 115 share: the paths, the head frame, the merged mesh of the shared base, the ear flaps, KOTOR's bald
//! references, the sampling of the skin, number helpers and a JSON writer that writes numbers the way Python's `json.dump` does. It is a
//! plain module that the three binaries include by path, so it is not a binary itself. It follows `lib.py` and `skull_lib.py` of the
//! MakeHuman slider test.

#![allow(dead_code)]

use head_readings::io;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub type P3 = [f64; 3];
pub type Tris = Vec<[usize; 3]>;

pub fn data_dir() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME")).join(".claude/tools/likeness-fit-data")
}

fn need(path: PathBuf) -> PathBuf {
    assert!(path.exists(), "missing file: {}", path.display());
    path
}

/// The names of the 57 heads, in the order of `heads.json`.
pub fn heads() -> Vec<String> {
    io::json(&need(data_dir().join("sliders/web/heads.json"))).as_array().unwrap().iter().map(|h| h["name"].as_str().unwrap().to_string()).collect()
}

pub fn norm(v: P3) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// The map from the builds' coordinates to the head frame in mm (`frame()` of skull_lib.py).
pub struct Frame {
    origin: P3,
    rows: [P3; 3],
    scale: f64,
}

impl Frame {
    pub fn head() -> Frame {
        let e = io::f64s(&need(data_dir().join("sliders/input/base_eyes.bin")));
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

fn unique(mut v: Vec<usize>) -> Vec<usize> {
    v.sort_unstable();
    v.dedup();
    v
}

/// The shared base: the merged vertices, the hidden ones, the merged triangles, the ear flaps and KOTOR's bald references.
pub struct Shared {
    frame: Frame,
    first: Vec<usize>,
    pub hidden: Vec<bool>,
    pub tris: Tris,
    /// For each ear, the merged vertices of its flap (without its root ring).
    pub flaps: Vec<Vec<usize>>,
    refs: HashMap<String, PathBuf>,
}

impl Shared {
    /// `fold_refs` reads the bald references as the head-fold-1127 copy of skull_lib.py does (only `top_face_v4_inputs/bald/ref`). Without
    /// it they are read as the mh-skull-2 copy does: that folder, then the caps, then the heads with modelled hair, then the ear-filled ones.
    pub fn load(fold_refs: bool) -> Shared {
        let input = data_dir().join("sliders/input");
        let web = data_dir().join("sliders/web");
        let first: Vec<usize> = io::u32s(&need(input.join("first.bin"))).iter().map(|&i| i as usize).collect();
        let group: Vec<usize> = io::u32s(&need(input.join("group.bin"))).iter().map(|&i| i as usize).collect();
        let hidden: Vec<bool> = io::u8s(&need(input.join("hidden.bin"))).iter().map(|&b| b != 0).collect();
        let raw = io::u32s(&need(web.join("triangles.bin")));
        let tris: Tris = raw
            .as_chunks::<3>()
            .0
            .iter()
            .map(|t| [group[t[0] as usize], group[t[1] as usize], group[t[2] as usize]])
            .filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2])
            .collect();
        let ears = io::json(&need(web.join("ears/ears_v4.json")));
        let flaps = ears["sides"]
            .as_array()
            .unwrap()
            .iter()
            .map(|sd| {
                let ids = |key: &str| unique(sd[key].as_array().unwrap().iter().map(|i| group[i.as_u64().unwrap() as usize]).collect());
                let ring = ids("ring");
                ids("inner").into_iter().filter(|i| ring.binary_search(i).is_err()).collect()
            })
            .collect();
        let list = |d: &Path| -> Vec<String> {
            std::fs::read_dir(need(d.to_path_buf())).unwrap().filter_map(|f| f.ok()?.file_name().into_string().ok()).filter(|f| f.ends_with("_ref.bin")).map(|f| f[..f.len() - 8].to_string()).collect()
        };
        let off = |name: &str| std::env::var(name).is_ok_and(|v| v == "0");
        let mut dirs = vec![data_dir().join("top_face_v4_inputs/bald/ref")];
        if !fold_refs && !off("CAPS") {
            dirs.push(data_dir().join("makehuman_test/skull2/bald_caps"));
        }
        if !fold_refs && !off("HAIR4") {
            dirs.push(data_dir().join("makehuman_test/skull3/bald_hair4"));
        }
        let mut refs = HashMap::new();
        for d in &dirs {
            for h in list(d) {
                refs.insert(h, d.clone());
            }
        }
        if !fold_refs && !off("EARFILL") {
            let ears = data_dir().join("makehuman_test/skull2/ref_ears");
            for h in list(&ears) {
                refs.entry(h).or_insert_with(|| ears.clone());
            }
        }
        Shared { frame: Frame::head(), first, hidden, tris, flaps, refs }
    }

    /// The triangles with no hidden corner.
    pub fn visible(&self) -> Tris {
        self.tris.iter().copied().filter(|t| !t.iter().any(|&i| self.hidden[i])).collect()
    }

    /// Whether a build of the head exists in the folder.
    pub fn has_build(dir: &Path, h: &str) -> bool {
        dir.join(format!("{h}.bin")).exists()
    }

    /// A finished build on the merged vertices, in the head frame (mm).
    pub fn build(&self, dir: &Path, h: &str) -> Vec<P3> {
        let f = io::f32s(&need(dir.join(format!("{h}.bin"))));
        let c = f.as_chunks::<3>().0;
        self.first.iter().map(|&i| self.frame.local([f64::from(c[i][0]), f64::from(c[i][1]), f64::from(c[i][2])])).collect()
    }

    /// KOTOR's surface of a head: its bald reference on the merged vertices with the visible triangles, or its raw mesh.
    pub fn kotor_surface(&self, h: &str) -> (Vec<P3>, Tris) {
        match self.refs.get(h) {
            Some(d) => {
                let r = io::f64s(&need(d.join(format!("{h}_ref.bin"))));
                (r.as_chunks::<3>().0.to_vec(), self.visible())
            }
            None => {
                let (v, t) = io::obj(&need(data_dir().join("jaw_v4_scratch/k0").join(format!("{h}_kotor.obj"))));
                (v, t.iter().map(|t| [t[0] as usize, t[1] as usize, t[2] as usize]).collect())
            }
        }
    }
}

/// Points every `step` mm over the triangles (`sample` of skull_lib.py), every point of every triangle.
pub fn sample(v: &[P3], t: &[[usize; 3]], step: f64) -> Vec<P3> {
    let mut out = Vec::new();
    for tri in t {
        let (a, b, c) = (v[tri[0]], v[tri[1]], v[tri[2]]);
        let d = |p: P3, q: P3| norm([q[0] - p[0], q[1] - p[1], q[2] - p[2]]);
        let e = d(a, b).max(d(b, c)).max(d(c, a));
        let n = ((e / step).ceil() as usize).max(1);
        let nf = n as f64;
        for w in 0..=n {
            for u in 0..=(n - w) {
                let (u, w) = (u as f64 / nf, w as f64 / nf);
                out.push([a[0] + u * (b[0] - a[0]) + w * (c[0] - a[0]), a[1] + u * (b[1] - a[1]) + w * (c[1] - a[1]), a[2] + u * (b[2] - a[2]) + w * (c[2] - a[2])]);
            }
        }
    }
    out
}

/// `numpy.median` of values; NaN for none.
pub fn median(v: &[f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let n = s.len();
    if n % 2 == 1 { s[n / 2] } else { 0.5 * (s[n / 2 - 1] + s[n / 2]) }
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

/// Python's `{x:g}` for a mark such as 5 or 1.5.
pub fn general(x: f64) -> String {
    if x == x.trunc() && x.abs() < 1e16 { format!("{}", x as i64) } else { format!("{x}") }
}

/// A JSON value that keeps the order of its keys and writes as Python's `json.dump` does.
pub enum J {
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl J {
    pub fn write(&self, out: &mut String) {
        match self {
            J::Num(x) => out.push_str(&if x.is_nan() {
                "NaN".to_string()
            } else if x.is_infinite() {
                if *x > 0.0 { "Infinity".into() } else { "-Infinity".into() }
            } else {
                py_repr(*x)
            }),
            J::Str(s) => {
                out.push('"');
                for c in s.chars() {
                    match c {
                        '"' => out.push_str("\\\""),
                        '\\' => out.push_str("\\\\"),
                        '\n' => out.push_str("\\n"),
                        c => out.push(c),
                    }
                }
                out.push('"');
            }
            J::Arr(a) => {
                out.push('[');
                for (i, x) in a.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    x.write(out);
                }
                out.push(']');
            }
            J::Obj(o) => {
                out.push('{');
                for (i, (k, x)) in o.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    J::Str(k.clone()).write(out);
                    out.push_str(": ");
                    x.write(out);
                }
                out.push('}');
            }
        }
    }

    pub fn save(&self, path: &Path) {
        let mut s = String::new();
        self.write(&mut s);
        std::fs::write(path, s).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    }
}

/// The `label=directory` arguments.
pub fn sources(args: &[String]) -> Vec<(String, PathBuf)> {
    args.iter().map(|a| a.split_once('=').map(|(l, d)| (l.to_string(), PathBuf::from(d))).unwrap_or_else(|| panic!("{a} is not label=directory"))).collect()
}

/// Runs `job` on every index of `0..n` over all cores and returns the results in order.
pub fn par_map<T: Send>(n: usize, job: impl Fn(usize) -> T + Sync) -> Vec<T> {
    use std::sync::atomic::{AtomicUsize, Ordering};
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
