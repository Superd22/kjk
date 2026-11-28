//! What the three outline readings load: the heads, the head frame, the meshes of KOTOR and of the builds, the hidden skin and the bald
//! references (lib.py, mouth_lib.py and makehuman_test/skull_lib.py of the Python readings).
#![allow(dead_code)]


use head_readings::io;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub type V3 = [f64; 3];

pub fn data_dir() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME")).join(".claude/tools/likeness-fit-data")
}

pub fn web_dir() -> PathBuf {
    data_dir().join("sliders/web")
}

pub fn input_dir() -> PathBuf {
    data_dir().join("sliders/input")
}

pub fn catalog_dir() -> PathBuf {
    data_dir().join("catalog")
}

/// The 57 heads, in the order of heads.json.
pub fn heads() -> Vec<String> {
    let all = io::json(&web_dir().join("heads.json"));
    all.as_array().unwrap().iter().map(|h| h["name"].as_str().unwrap().to_string()).collect()
}

/// The head frame of `Frame::head`: from the base's world metres to head-frame mm, as a turn and a scale.
pub struct Frame {
    o: V3,
    pub r: [V3; 3],
    sc: f64,
}

impl Frame {
    pub fn load() -> Frame {
        let e = io::f64s(&input_dir().join("base_eyes.bin"));
        assert_eq!(e.len(), 6, "base_eyes.bin");
        let o = [(e[0] + e[3]) / 2.0, (e[1] + e[4]) / 2.0, (e[2] + e[5]) / 2.0];
        let mut x = [e[0] - e[3], e[1] - e[4], e[2] - e[5]];
        let apart = crate::npy::norm3(x);
        x = x.map(|c| c / apart);
        let mut y = [0.0 - x[1] * x[0], 1.0 - x[1] * x[1], 0.0 - x[1] * x[2]];
        let ny = crate::npy::norm3(y);
        y = y.map(|c| c / ny);
        let mut z = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        if z[2] < 0.0 {
            z = z.map(|c| -c);
        }
        Frame { o, r: [x, y, z], sc: 63.0 / apart }
    }

    /// A point of the base's world in head-frame mm.
    pub fn local(&self, p: V3) -> V3 {
        let d = [p[0] - self.o[0], p[1] - self.o[1], p[2] - self.o[2]];
        let mut out = [0.0; 3];
        for (i, row) in self.r.iter().enumerate() {
            // numpy's matrix product accumulates with fused multiply-adds, so a vertex lands on the same bits as in Python
            out[i] = d[2].mul_add(row[2], d[1].mul_add(row[1], d[0] * row[0])) * self.sc;
        }
        out
    }

    /// A head-frame point turned into the world's orientation (the head frame is turned about 1.5 degrees against it), `p @ R`.
    pub fn to_world_orientation(&self, p: V3) -> V3 {
        let r = &self.r;
        [0, 1, 2].map(|j| (p[0] * r[0][j] + p[1] * r[1][j]) + p[2] * r[2][j])
    }
}

/// Rows of three numbers.
pub fn rows3(a: &[f64]) -> Vec<V3> {
    assert_eq!(a.len() % 3, 0);
    a.as_chunks::<3>().0.to_vec()
}

/// A folder of builds' positions of one head in head-frame mm (read_dir).
pub fn read_dir(f: &Frame, d: &Path, h: &str) -> Vec<V3> {
    let a: Vec<f64> = io::f32s(&d.join(format!("{h}.bin"))).into_iter().map(f64::from).collect();
    rows3(&a).into_iter().map(|p| f.local(p)).collect()
}

/// KOTOR's mesh of a head in head-frame mm, with its triangles (kotor_mesh).
pub fn kotor_mesh(f: &Frame, h: &str) -> (Vec<V3>, Vec<[usize; 3]>) {
    let manifest = io::json(&input_dir().join("manifest.json"));
    let arrays = &manifest["arrays"];
    for (key, dtype) in [("kotor_v", "float64"), ("kotor_f", "uint32")] {
        let got = arrays[format!("heads/{h}/{key}")]["dtype"].as_str().unwrap_or_else(|| panic!("no array heads/{h}/{key} in the manifest"));
        assert_eq!(got, dtype, "heads/{h}/{key}");
    }
    let dir = input_dir().join("heads").join(h);
    let v = rows3(&io::f64s(&dir.join("kotor_v.bin"))).into_iter().map(|p| f.local(p)).collect();
    let t = io::u32s(&dir.join("kotor_f.bin")).as_chunks::<3>().0.iter().map(|c| c.map(|i| i as usize)).collect();
    (v, t)
}

/// The triangles whose three vertices are all skin (`T[SKIN[T].all(1)]`).
pub fn skin_tris() -> Vec<[usize; 3]> {
    let skin = io::u8s(&input_dir().join("skin.bin"));
    all_tris().into_iter().filter(|t| t.iter().all(|&i| skin[i] != 0)).collect()
}

/// The 4,750 vertices' triangles.
pub fn all_tris() -> Vec<[usize; 3]> {
    io::u32s(&web_dir().join("triangles.bin")).as_chunks::<3>().0.iter().map(|c| c.map(|i| i as usize)).collect()
}

/// The skull reading's merged vertices: the first vertex of each, the group of each of the 4,750, and the hidden ones.
pub struct Merged {
    pub first: Vec<usize>,
    pub group: Vec<usize>,
    pub hidden: Vec<bool>,
    pub tris: Vec<[usize; 3]>,
}

impl Merged {
    pub fn load() -> Merged {
        let first: Vec<usize> = io::u32s(&input_dir().join("first.bin")).into_iter().map(|x| x as usize).collect();
        let group: Vec<usize> = io::u32s(&input_dir().join("group.bin")).into_iter().map(|x| x as usize).collect();
        let hidden: Vec<bool> = io::u8s(&input_dir().join("hidden.bin")).into_iter().map(|x| x != 0).collect();
        let tris = all_tris()
            .into_iter()
            .map(|t| [group[t[0]], group[t[1]], group[t[2]]])
            .filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2])
            .collect();
        Merged { first, group, hidden, tris }
    }

    /// The triangles that have no hidden vertex, given the hidden mask.
    pub fn visible_tris(&self, hidden: &[bool]) -> Vec<[usize; 3]> {
        self.tris.iter().copied().filter(|t| !t.iter().any(|&i| hidden[i])).collect()
    }

    /// The merged vertices inside each ear's flap, ring left out (skull_solve_masks.FLAPS, the `inner` of each side).
    pub fn flap_inner(&self) -> Vec<bool> {
        let mut out = vec![false; self.first.len()];
        let ears = io::json(&web_dir().join("ears/ears_v4.json"));
        for side in ears["sides"].as_array().unwrap() {
            let ring: Vec<usize> = side["ring"].as_array().unwrap().iter().map(|i| self.group[i.as_u64().unwrap() as usize]).collect();
            for i in side["inner"].as_array().unwrap() {
                let g = self.group[i.as_u64().unwrap() as usize];
                if !ring.contains(&g) {
                    out[g] = true;
                }
            }
        }
        out
    }

    /// The hidden mask with each ear's flap hidden too (skull_solve_masks.FLAPS).
    pub fn hidden_with_flaps(&self) -> Vec<bool> {
        let ears = io::json(&web_dir().join("ears/ears_v4.json"));
        let mut hid = self.hidden.clone();
        let uniq = |side: &serde_json::Value, key: &str| -> Vec<usize> {
            let mut v: Vec<usize> = side[key].as_array().unwrap().iter().map(|i| self.group[i.as_u64().unwrap() as usize]).collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        for side in ears["sides"].as_array().unwrap() {
            let ring = uniq(side, "ring");
            for i in uniq(side, "inner") {
                if ring.binary_search(&i).is_err() {
                    hid[i] = true;
                }
            }
        }
        hid
    }

    /// A finished build on the merged vertices, in head-frame mm (skull_lib.build).
    pub fn build(&self, f: &Frame, d: &Path, h: &str) -> Vec<V3> {
        let all = read_dir(f, d, h);
        self.first.iter().map(|&i| all[i]).collect()
    }
}

/// A bald reference of a head on the merged vertices (mm), and which of its vertices lie on KOTOR's real skin.
pub struct Bald {
    pub reference: Vec<V3>,
    pub real: Vec<bool>,
}

/// The folder that holds each head's bald reference (skull_lib._REF): the references of the bald heads, then the five heads with a modelled
/// hair cap (CAPS=0 leaves them out), then the four with modelled hair (HAIR4=0), then the ear-closed references of the rest (EARFILL=0).
pub fn bald_dirs() -> HashMap<String, PathBuf> {
    let d = data_dir();
    let mut dirs = vec![d.join("top_face_v4_inputs/bald/ref")];
    if std::env::var("CAPS").as_deref() != Ok("0") {
        dirs.push(d.join("makehuman_test/skull2/bald_caps"));
    }
    if std::env::var("HAIR4").as_deref() != Ok("0") {
        dirs.push(d.join("makehuman_test/skull3/bald_hair4"));
    }
    let mut map = HashMap::new();
    let list = |dir: &Path| -> Vec<String> {
        let rd = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        rd.filter_map(|e| e.ok()).filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_suffix("_ref.bin")).map(String::from)).collect()
    };
    for dir in &dirs {
        for n in list(dir) {
            map.insert(n, dir.clone());
        }
    }
    if std::env::var("EARFILL").as_deref() != Ok("0") {
        let ears = d.join("makehuman_test/skull2/ref_ears");
        for n in list(&ears) {
            map.entry(n).or_insert_with(|| ears.clone());
        }
    }
    map
}

pub fn bald(dirs: &HashMap<String, PathBuf>, h: &str) -> Option<Bald> {
    let dir = dirs.get(h)?;
    let reference = rows3(&io::f64s(&dir.join(format!("{h}_ref.bin"))));
    let real = io::u8s(&dir.join(format!("{h}_real.bin"))).into_iter().map(|x| x != 0).collect();
    Some(Bald { reference, real })
}

/// KOTOR's raw face mesh of a head, already in the head frame (skull_lib.kotor).
pub fn kotor_raw(h: &str) -> (Vec<V3>, Vec<[usize; 3]>) {
    let (v, t) = io::obj(&data_dir().join("jaw_v4_scratch/k0").join(format!("{h}_kotor.obj")));
    (v, t.into_iter().map(|t| [t[0] as usize, t[1] as usize, t[2] as usize]).collect())
}

/// Calls `f` with the index of the triangle and each point sampled over it, about `step` mm apart (skull_lib.sample, in its order).
pub fn for_each_sample(v: &[V3], t: &[[usize; 3]], step: f64, mut f: impl FnMut(usize, V3)) {
    for (k, tri) in t.iter().enumerate() {
        let (a, b, c) = (v[tri[0]], v[tri[1]], v[tri[2]]);
        let len = |p: V3, q: V3| crate::npy::norm3([q[0] - p[0], q[1] - p[1], q[2] - p[2]]);
        let e = len(a, b).max(len(b, c)).max(len(c, a));
        let n = ((e / step).ceil() as usize).max(1);
        let nf = n as f64;
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        for w in 0..=n {
            let wf = w as f64 / nf;
            for u in 0..=(n - w) {
                let uf = u as f64 / nf;
                f(k, [0, 1, 2].map(|i| (a[i] + uf * ab[i]) + wf * ac[i]));
            }
        }
    }
}

/// The heads whose bald reference comes from the first folders of `bald_dirs` and not from the ear-closed ones (skull_lib.HAIRED), sorted.
pub fn haired() -> Vec<String> {
    let d = data_dir();
    let mut dirs = vec![d.join("top_face_v4_inputs/bald/ref")];
    if std::env::var("CAPS").as_deref() != Ok("0") {
        dirs.push(d.join("makehuman_test/skull2/bald_caps"));
    }
    if std::env::var("HAIR4").as_deref() != Ok("0") {
        dirs.push(d.join("makehuman_test/skull3/bald_hair4"));
    }
    let mut out: Vec<String> = Vec::new();
    for dir in &dirs {
        let rd = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        for e in rd.filter_map(|e| e.ok()) {
            if let Some(n) = e.file_name().to_str().and_then(|n| n.strip_suffix("_ref.bin")) {
                out.push(n.to_string());
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// KOTOR's surface of a head: the bald reference with its triangles that have no hidden vertex and which vertices are filled, or the raw mesh
/// (skull_measure.kotor_surface).
pub fn kotor_surface(m: &Merged, dirs: &HashMap<String, PathBuf>, h: &str) -> (Vec<V3>, Vec<[usize; 3]>, Option<Vec<bool>>) {
    match bald(dirs, h) {
        Some(b) => (b.reference, m.visible_tris(&m.hidden), Some(b.real.iter().map(|r| !r).collect())),
        None => {
            let (v, t) = kotor_raw(h);
            (v, t, None)
        }
    }
}
