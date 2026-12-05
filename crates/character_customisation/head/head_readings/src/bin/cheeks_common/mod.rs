//! What readings 109, 122 and 125 share: the paths, the head frame, the merged mesh of the shared base, KOTOR's bald references, the ear flaps,
//! the sampling of the skin, number helpers and a JSON writer that writes numbers the way Python's `json.dump` does. It is a plain module that
//! the three binaries include by path, so it is not a binary itself. It follows `skull_lib.py` of the MakeHuman slider test.

#![allow(dead_code)]

use head_readings::io;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

pub type P3 = [f64; 3];

pub fn data_dir() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME")).join(".claude/tools/likeness-fit-data")
}

/// The catalog folder, which holds `_kotor/` with KOTOR's landmarks and cached readings. `CATALOG` replaces it, to test the computation
/// that fills the caches.
pub fn catalog_dir() -> PathBuf {
    std::env::var("CATALOG").map_or_else(|_| data_dir().join("catalog"), PathBuf::from)
}

fn need(path: PathBuf) -> PathBuf {
    assert!(path.exists(), "missing file: {}", path.display());
    path
}

/// The names of the 57 heads, in the order of `heads.json`.
pub fn heads() -> Vec<String> {
    io::json(&need(data_dir().join("sliders/web/heads.json"))).as_array().unwrap().iter().map(|h| h["name"].as_str().unwrap().to_string()).collect()
}

/// A JSON file that may hold Python's `NaN` and `Infinity`, which become null.
pub fn json_lenient(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text.replace("-Infinity", "null").replace("Infinity", "null").replace("NaN", "null")).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// KOTOR's landmarks of a head from the catalog (`_kotor/<head>.json`, key "mm"): the (x, y, z) of the named place.
pub fn landmark(h: &str, name: &str) -> Option<P3> {
    let d = json_lenient(&need(catalog_dir().join("_kotor").join(format!("{h}.json"))));
    let a = d["mm"].get(name)?.as_array()?;
    if a.is_empty() {
        return None;
    }
    Some([a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a[2].as_f64().unwrap()])
}

/// The map from world metres to the head frame in mm (`frame()` of skull_lib.py), and back to the world's orientation (`p @ FR`).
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

    /// World metres to the head frame (mm).
    pub fn local(&self, p: P3) -> P3 {
        let d = [p[0] - self.origin[0], p[1] - self.origin[1], p[2] - self.origin[2]];
        let dot = |r: &P3| (d[0] * r[0] + d[1] * r[1] + d[2] * r[2]) * self.scale;
        [dot(&self.rows[0]), dot(&self.rows[1]), dot(&self.rows[2])]
    }

    /// The head frame turned back to the world's orientation (the head frame is turned about 1.5 degrees against it): `p @ FR` of Python.
    pub fn world(&self, p: P3) -> P3 {
        let r = &self.rows;
        [
            p[0] * r[0][0] + p[1] * r[1][0] + p[2] * r[2][0],
            p[0] * r[0][1] + p[1] * r[1][1] + p[2] * r[2][1],
            p[0] * r[0][2] + p[1] * r[1][2] + p[2] * r[2][2],
        ]
    }
}

pub fn norm(v: P3) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

pub type Tris = Vec<[usize; 3]>;

/// The shared base: the merged vertices, the hidden ones, the merged triangles, the ear flaps and KOTOR's bald references.
pub struct Shared {
    pub frame: Frame,
    first: Vec<usize>,
    pub hidden: Vec<bool>,
    pub tris: Tris,
    flaps: Vec<(Vec<usize>, Vec<usize>)>,
    refs: HashMap<String, PathBuf>,
}

fn unique(mut v: Vec<usize>) -> Vec<usize> {
    v.sort_unstable();
    v.dedup();
    v
}

impl Shared {
    pub fn load() -> Shared {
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
                let inner = ids("inner").into_iter().filter(|i| ring.binary_search(i).is_err()).collect();
                (ring, inner)
            })
            .collect();
        // the five heads with a modelled hair cap, then the four with modelled hair, have bald references of their own; the filled references
        // of the others come last (skull_lib.py: BALD/ref, CAPS, HAIR4, then EARS)
        let mut dirs = vec![data_dir().join("top_face_v4_inputs/bald/ref")];
        if std::env::var("CAPS").is_ok_and(|v| v == "0") {
        } else {
            dirs.push(data_dir().join("makehuman_test/skull2/bald_caps"));
        }
        if std::env::var("HAIR4").is_ok_and(|v| v == "0") {
        } else {
            dirs.push(data_dir().join("makehuman_test/skull3/bald_hair4"));
        }
        let mut refs = HashMap::new();
        let list = |d: &Path| -> Vec<String> {
            std::fs::read_dir(need(d.to_path_buf())).unwrap().filter_map(|f| f.ok()?.file_name().into_string().ok()).filter(|f| f.ends_with("_ref.bin")).map(|f| f[..f.len() - 8].to_string()).collect()
        };
        for d in &dirs {
            for h in list(d) {
                refs.insert(h, d.clone());
            }
        }
        if std::env::var("EARFILL").is_ok_and(|v| v == "0") {
        } else {
            let ears = data_dir().join("makehuman_test/skull2/ref_ears");
            for h in list(&ears) {
                refs.entry(h).or_insert_with(|| ears.clone());
            }
        }
        Shared { frame: Frame::head(), first, hidden, tris, flaps, refs }
    }

    /// The hidden mask with each ear's flap hidden too, which is how our builds are read.
    pub fn hidden_without_flaps(&self) -> Vec<bool> {
        let mut hid = self.hidden.clone();
        for (_, inner) in &self.flaps {
            for &i in inner {
                hid[i] = true;
            }
        }
        hid
    }

    /// The triangles with no hidden corner.
    pub fn visible(&self, hid: &[bool]) -> Tris {
        self.tris.iter().copied().filter(|t| !t.iter().any(|&i| hid[i])).collect()
    }

    /// A finished build on the merged vertices, in the head frame (mm).
    pub fn build(&self, dir: &Path, h: &str) -> Vec<P3> {
        let f = io::f32s(&need(dir.join(format!("{h}.bin"))));
        let c = f.as_chunks::<3>().0;
        self.first.iter().map(|&i| self.frame.local([f64::from(c[i][0]), f64::from(c[i][1]), f64::from(c[i][2])])).collect()
    }

    /// The bald reference of a head on the merged vertices (mm), and which of them lie on KOTOR's real skin.
    pub fn bald(&self, h: &str) -> Option<(Vec<P3>, Vec<bool>)> {
        let d = self.refs.get(h)?;
        let r = io::f64s(&need(d.join(format!("{h}_ref.bin"))));
        let real = io::u8s(&need(d.join(format!("{h}_real.bin")))).iter().map(|&b| b != 0).collect();
        Some((r.as_chunks::<3>().0.to_vec(), real))
    }

    /// KOTOR's raw face mesh of a head in the head frame (mm).
    pub fn kotor_raw(&self, h: &str) -> (Vec<P3>, Tris) {
        let (v, t) = io::obj(&need(data_dir().join("jaw_v4_scratch/k0").join(format!("{h}_kotor.obj"))));
        (v, t.iter().map(|t| [t[0] as usize, t[1] as usize, t[2] as usize]).collect())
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

/// The segments where the plane at height `y` cuts the triangles, as points in (x, z) (`slice_segments` of skull_lib.py).
pub fn slice_segments(v: &[P3], t: &[[usize; 3]], y: f64) -> Vec<[[f64; 2]; 2]> {
    let mut out = Vec::new();
    for tri in t {
        let d = [v[tri[0]][1] - y, v[tri[1]][1] - y, v[tri[2]][1] - y];
        let (lo, hi) = (d[0].min(d[1]).min(d[2]), d[0].max(d[1]).max(d[2]));
        if !(lo < 0.0 && hi > 0.0) {
            continue;
        }
        let mut p = Vec::with_capacity(2);
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let (da, db) = (d[a], d[b]);
            if (da < 0.0) != (db < 0.0) {
                let s = da / (da - db);
                let (pa, pb) = (v[tri[a]], v[tri[b]]);
                let q = [pa[0] + s * (pb[0] - pa[0]), pa[2] + s * (pb[2] - pa[2])];
                p.push(q);
            }
        }
        if p.len() == 2 {
            out.push([p[0], p[1]]);
        }
    }
    out
}

/// For rays from `centre` (x, z) at angles `ang` (radians, 0 = straight forward, positive toward +x), the distance to the outermost segment
/// each ray crosses (NaN where none): `radial` of skull_lib.py.
pub fn radial(seg: &[[[f64; 2]; 2]], centre: [f64; 2], ang: &[f64]) -> Vec<f64> {
    ang.iter()
        .map(|&a| {
            let dir = [a.sin(), a.cos()];
            let mut best = f64::NEG_INFINITY;
            for s in seg {
                let p = [s[0][0] - centre[0], s[0][1] - centre[1]];
                let e = [s[1][0] - s[0][0], s[1][1] - s[0][1]];
                let den = dir[0] * (-e[1]) - dir[1] * (-e[0]);
                let r = (p[0] * (-e[1]) - p[1] * (-e[0])) / den;
                let sp = (dir[0] * p[1] - dir[1] * p[0]) / den;
                if (0.0..=1.0).contains(&sp) && r > 0.0 && r.is_finite() && r > best {
                    best = r;
                }
            }
            if best.is_finite() { best } else { f64::NAN }
        })
        .collect()
}

/// `numpy.median` of values without NaN; NaN for none.
pub fn median(v: &[f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let n = s.len();
    if n % 2 == 1 { s[n / 2] } else { 0.5 * (s[n / 2 - 1] + s[n / 2]) }
}

/// `numpy.percentile(v, q)` with linear interpolation.
pub fn percentile(v: &[f64], q: f64) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let pos = q / 100.0 * (s.len() - 1) as f64;
    let (lo, hi) = (pos.floor() as usize, pos.ceil() as usize);
    let t = pos - pos.floor();
    let (a, b) = (s[lo], s[hi]);
    if t >= 0.5 { b - (b - a) * (1.0 - t) } else { a + (b - a) * t }
}

pub fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

/// The mean of the values that are not None (the gap of a part, or None for none).
pub fn some(v: &[Option<f64>]) -> Vec<f64> {
    v.iter().flatten().copied().collect()
}

/// Python's `{x:.Nf}` (NaN is written `nan`).
pub fn fixed(x: f64, digits: usize) -> String {
    if x.is_nan() { "nan".into() } else { format!("{x:.digits$}") }
}

/// Python's `{x:+.Nf}`.
pub fn signed(x: f64, digits: usize) -> String {
    if x.is_nan() { "+nan".into() } else { format!("{x:+.digits$}") }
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

/// A JSON value that keeps the order of its keys and writes as Python's `json.dump` does.
pub enum J {
    Null,
    Int(i64),
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl J {
    pub fn opt(x: Option<f64>) -> J {
        x.map_or(J::Null, J::Num)
    }

    pub fn nums(v: &[f64]) -> J {
        J::Arr(v.iter().map(|&x| J::Num(x)).collect())
    }

    /// A list of numbers with None (written null) for NaN, as `np.where(np.isnan(x), None, x).tolist()` does.
    pub fn nums_nan_null(v: &[f64]) -> J {
        J::Arr(v.iter().map(|&x| if x.is_nan() { J::Null } else { J::Num(x) }).collect())
    }

    pub fn strs(v: &[String]) -> J {
        J::Arr(v.iter().map(|s| J::Str(s.clone())).collect())
    }

    pub fn obj(items: Vec<(&str, J)>) -> J {
        J::Obj(items.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }

    pub fn from_value(v: &Value) -> J {
        match v {
            Value::Null | Value::Bool(_) => J::Null,
            Value::Number(n) => n.as_i64().map_or_else(|| J::Num(n.as_f64().unwrap()), J::Int),
            Value::String(s) => J::Str(s.clone()),
            Value::Array(a) => J::Arr(a.iter().map(J::from_value).collect()),
            Value::Object(o) => J::Obj(o.iter().map(|(k, v)| (k.clone(), J::from_value(v))).collect()),
        }
    }

    pub fn write(&self, out: &mut String) {
        match self {
            J::Null => out.push_str("null"),
            J::Int(i) => out.push_str(&i.to_string()),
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

/// A list of numbers or nulls from a JSON array, as NaN for null.
pub fn nan_list(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect()
}

pub fn opt_f64(v: &Value) -> Option<f64> {
    v.as_f64()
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

/// The `label=directory` arguments.
pub fn sources(args: &[String]) -> Vec<(String, PathBuf)> {
    args.iter().map(|a| a.split_once('=').map(|(l, d)| (l.to_string(), PathBuf::from(d))).unwrap_or_else(|| panic!("{a} is not label=directory"))).collect()
}

/// `marks.py`'s `broken_marks`: the median of each part's gaps, which may hold None.
pub fn broken_marks(pairs: &[(String, Vec<Option<f64>>)]) -> HashMap<String, Option<f64>> {
    pairs.iter().map(|(k, v)| (k.clone(), if v.iter().any(Option::is_some) { Some(median(&some(v))) } else { None })).collect()
}

/// `marks.py`'s `summary` of one field: per part, the median gap over the heads, and how many heads are off and broken there.
pub struct PartSummary {
    pub median: Option<f64>,
    pub off: usize,
    pub broken: usize,
}

pub fn summary_json(rows: &[(&str, PartSummary)]) -> J {
    J::Obj(
        rows.iter()
            .map(|(k, s)| (k.to_string(), J::obj(vec![("median", J::opt(s.median)), ("off", J::Int(s.off as i64)), ("broken", J::Int(s.broken as i64))])))
            .collect(),
    )
}

/// How many of the heads' reasons name the part (start with `name` and a space).
pub fn count_named(reasons: &[&Vec<String>], name: &str) -> usize {
    reasons.iter().filter(|r| r.iter().any(|w| w.starts_with(&format!("{name} ")))).count()
}

/// `marks.py`'s `report`.
pub fn report(flags: &[(String, Vec<String>)], broken: &[(String, Vec<String>)]) {
    let join = |v: &[(String, Vec<String>)]| v.iter().map(|(h, w)| format!("{h} ({})", w.join(", "))).collect::<Vec<_>>().join("; ");
    println!("  {} heads broken: {}", broken.len(), join(broken));
    println!("  {} heads flagged: {}", flags.len(), join(flags));
}
