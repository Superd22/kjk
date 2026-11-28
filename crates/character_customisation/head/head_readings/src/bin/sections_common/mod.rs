//! What readings 124 and 128 share: the paths, the head frame, our merged mesh and its builds, KOTOR's bald references, the sampling of the
//! skin, a few statistics, and a JSON writer that prints like Python's `json.dump`. It is a plain module that both binaries include by path,
//! so it is not a binary itself.

#![allow(dead_code)]

use head_readings::io;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

pub type P3 = [f64; 3];

pub fn data_dir() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME")).join(".claude/tools/likeness-fit-data")
}

/// The catalog folder, where each KOTOR head's landmarks and the cached readings of KOTOR's side live.
pub fn catalog_dir() -> PathBuf {
    data_dir().join("catalog")
}

/// The map from world metres to the head frame in mm (`frame()` of lib.py's `skull_lib`), and its turn back to the world's orientation.
pub struct Frame {
    origin: P3,
    rows: [P3; 3],
    scale: f64,
}

impl Frame {
    pub fn head() -> Frame {
        let e = io::f64s(&data_dir().join("sliders/input/base_eyes.bin"));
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

    /// A point of the head frame turned to the world's orientation (`p @ FR`). The head frame is turned about 1.5 degrees against it.
    pub fn to_world(&self, p: P3) -> P3 {
        let r = &self.rows;
        [p[0] * r[0][0] + p[1] * r[1][0] + p[2] * r[2][0], p[0] * r[0][1] + p[1] * r[1][1] + p[2] * r[2][1], p[0] * r[0][2] + p[1] * r[1][2] + p[2] * r[2][2]]
    }
}

fn norm(v: P3) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

pub fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// Our merged mesh: the vertices every head's build is read on, the triangles between them and the heads' names.
pub struct Shared {
    pub frame: Frame,
    pub first: Vec<usize>,
    pub group: Vec<usize>,
    pub tris: Vec<[usize; 3]>,
    pub heads: Vec<String>,
}

impl Shared {
    pub fn load() -> Shared {
        let d = data_dir();
        let heads = io::json(&d.join("sliders/web/heads.json")).as_array().unwrap().iter().map(|h| h["name"].as_str().unwrap().to_string()).collect();
        let first: Vec<usize> = io::u32s(&d.join("sliders/input/first.bin")).into_iter().map(|i| i as usize).collect();
        let group: Vec<usize> = io::u32s(&d.join("sliders/input/group.bin")).into_iter().map(|i| i as usize).collect();
        let raw = io::u32s(&d.join("sliders/web/triangles.bin"));
        let tris = raw
            .as_chunks::<3>()
            .0
            .iter()
            .map(|t| [group[t[0] as usize], group[t[1] as usize], group[t[2] as usize]])
            .filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2])
            .collect();
        Shared { frame: Frame::head(), first, group, tris, heads }
    }

    /// A finished build on our merged vertices, in the head frame (mm).
    pub fn build(&self, dir: &Path, h: &str) -> Vec<P3> {
        let f = io::f32s(&dir.join(format!("{h}.bin")));
        self.first.iter().map(|&i| self.frame.local([f64::from(f[3 * i]), f64::from(f[3 * i + 1]), f64::from(f[3 * i + 2])])).collect()
    }

    /// The merged vertices that are hidden insides (`u8("hidden")`).
    pub fn hidden(&self) -> Vec<bool> {
        io::u8s(&data_dir().join("sliders/input/hidden.bin")).iter().map(|&b| b != 0).collect()
    }

    /// Each ear's flap on our merged vertices (the part inside the root ring), from the ear session's `ears_v4.json` (`ear_flaps`).
    pub fn ear_inner(&self) -> Vec<Vec<usize>> {
        let j = io::json(&data_dir().join("sliders/web/ears/ears_v4.json"));
        j["sides"]
            .as_array()
            .unwrap()
            .iter()
            .map(|sd| {
                let ids = |k: &str| -> BTreeSet<usize> { sd[k].as_array().unwrap().iter().map(|v| self.group[v.as_u64().unwrap() as usize]).collect() };
                let ring = ids("ring");
                ids("inner").difference(&ring).copied().collect()
            })
            .collect()
    }
}

/// The skin of a head's build, as the triangles whose three vertices are not hidden, with the ears' flaps hidden too.
pub fn visible_tris(sh: &Shared, hide_flaps: bool) -> Vec<[usize; 3]> {
    let mut hid = sh.hidden();
    if hide_flaps {
        for inner in sh.ear_inner() {
            for i in inner {
                hid[i] = true;
            }
        }
    }
    sh.tris.iter().copied().filter(|t| !t.iter().any(|&i| hid[i])).collect()
}

/// KOTOR's bald references on our merged vertices (`bald` of skull_lib.py): the folder each head's `<head>_ref.bin` is read from.
pub struct Bald {
    dirs: HashMap<String, PathBuf>,
}

impl Bald {
    pub fn load() -> Bald {
        let d = data_dir();
        let off = |name: &str| std::env::var(name).is_ok_and(|v| v == "0");
        let mut dirs_in_order = vec![d.join("top_face_v4_inputs/bald/ref")];
        if !off("CAPS") {
            dirs_in_order.push(d.join("makehuman_test/skull2/bald_caps"));
        }
        if !off("HAIR4") {
            dirs_in_order.push(d.join("makehuman_test/skull3/bald_hair4"));
        }
        let mut dirs = HashMap::new();
        let refs_of = |dir: &Path| -> Vec<String> {
            std::fs::read_dir(dir)
                .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
                .filter_map(|e| e.ok()?.file_name().into_string().ok())
                .filter_map(|f| f.strip_suffix("_ref.bin").map(str::to_string))
                .collect()
        };
        for dir in dirs_in_order {
            for h in refs_of(&dir) {
                dirs.insert(h, dir.clone());
            }
        }
        if !off("EARFILL") {
            let ears = d.join("makehuman_test/skull2/ref_ears");
            for h in refs_of(&ears) {
                dirs.entry(h).or_insert_with(|| ears.clone());
            }
        }
        Bald { dirs }
    }

    /// The bald reference of a head on our merged vertices (mm).
    pub fn of(&self, h: &str) -> Vec<P3> {
        let dir = self.dirs.get(h).unwrap_or_else(|| panic!("{h} has no bald reference"));
        io::f64s(&dir.join(format!("{h}_ref.bin"))).as_chunks::<3>().0.to_vec()
    }
}

/// The landmarks of a KOTOR head, in mm (`<catalog>/_kotor/<head>.json`, key "mm").
pub fn landmarks(h: &str) -> serde_json::Value {
    let mut j = io::json(&catalog_dir().join("_kotor").join(format!("{h}.json")));
    j["mm"].take()
}

/// Points every `step` mm over a triangle (`sample` of skull_lib.py), handed to `f` one by one.
pub fn sample_tri(a: P3, b: P3, c: P3, step: f64, f: &mut impl FnMut(P3)) {
    let e = norm(sub(b, a)).max(norm(sub(c, b))).max(norm(sub(a, c)));
    let n = ((e / step).ceil() as usize).max(1);
    let nf = n as f64;
    for i in 0..=n {
        for j in 0..=n {
            if j + i > n {
                continue;
            }
            // numpy's meshgrid puts the column index in u and the row index in w
            let (u, w) = (j as f64 / nf, i as f64 / nf);
            f([a[0] + u * (b[0] - a[0]) + w * (c[0] - a[0]), a[1] + u * (b[1] - a[1]) + w * (c[1] - a[1]), a[2] + u * (b[2] - a[2]) + w * (c[2] - a[2])]);
        }
    }
}

/// Python's `round()` and numpy's `np.round()`: halves go to the even number.
pub fn round_even(x: f64) -> i64 {
    x.round_ties_even() as i64
}

pub fn median(v: &[f64]) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = s.len();
    if n % 2 == 1 {
        s[n / 2]
    } else {
        (s[n / 2 - 1] + s[n / 2]) / 2.0
    }
}

/// `np.percentile(v, q)` with numpy's linear interpolation.
pub fn percentile(v: &[f64], q: f64) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let virt = (s.len() - 1) as f64 * (q / 100.0);
    let lo = virt.floor();
    let t = virt - lo;
    let (a, b) = (s[lo as usize], s[(lo as usize + 1).min(s.len() - 1)]);
    let diff = b - a;
    if t >= 0.5 {
        b - diff * (1.0 - t)
    } else {
        a + diff * t
    }
}

pub fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

/// The median gap between any two KOTOR heads (`broken_marks` of marks.py), None when a part has no gap.
pub fn broken_mark(v: &[Option<f64>]) -> Option<f64> {
    let x: Vec<f64> = v.iter().filter_map(|&x| x).collect();
    (!x.is_empty()).then(|| median(&x))
}

/// The two printed lines of `report` in marks.py.
pub fn report(flags: &[(String, Vec<String>)], broken: &[(String, Vec<String>)]) {
    let join = |v: &[(String, Vec<String>)]| v.iter().map(|(h, w)| format!("{h} ({})", w.join(", "))).collect::<Vec<_>>().join("; ");
    println!("  {} heads broken: {}", broken.len(), join(broken));
    println!("  {} heads flagged: {}", flags.len(), join(flags));
}

/// A JSON value that keeps the order of keys and prints like Python's `json.dump` with its default separators.
pub enum J {
    Null,
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl J {
    pub fn opt(x: Option<f64>) -> J {
        x.map_or(J::Null, J::Num)
    }

    pub fn strs(v: &[String]) -> J {
        J::Arr(v.iter().map(|s| J::Str(s.clone())).collect())
    }

    pub fn dump(&self) -> String {
        let mut s = String::new();
        self.write(&mut s);
        s
    }

    fn write(&self, s: &mut String) {
        match self {
            J::Null => s.push_str("null"),
            J::Num(x) if x.is_finite() => s.push_str(&format!("{x:?}")),
            J::Num(_) => s.push_str("null"),
            J::Str(t) => s.push_str(&serde_json::to_string(t).unwrap()),
            J::Arr(v) => {
                s.push('[');
                for (i, x) in v.iter().enumerate() {
                    if i > 0 {
                        s.push_str(", ");
                    }
                    x.write(s);
                }
                s.push(']');
            }
            J::Obj(v) => {
                s.push('{');
                for (i, (k, x)) in v.iter().enumerate() {
                    if i > 0 {
                        s.push_str(", ");
                    }
                    s.push_str(&serde_json::to_string(k).unwrap());
                    s.push_str(": ");
                    x.write(s);
                }
                s.push('}');
            }
        }
    }
}

/// Runs `f` on every item with the work cut into one slice per core, and gives the results in the order of the items.
pub fn par_map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let per = items.len().div_ceil(std::thread::available_parallelism().map_or(4, |n| n.get())).max(1);
    std::thread::scope(|sc| {
        let hs: Vec<_> = items
            .chunks(per)
            .map(|ch| {
                let f = &f;
                sc.spawn(move || ch.iter().map(f).collect::<Vec<_>>())
            })
            .collect();
        hs.into_iter().flat_map(|t| t.join().unwrap()).collect()
    })
}
