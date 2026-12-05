//! The shared base's files and frame, as `lib.py` and `mouth_lib.py` loaded them. Everything is on our 4,750 vertices in the head frame of
//! `Frame::head` (millimetres, x out to the head's left, y up, z forward).

use head_readings::io;
use std::path::{Path, PathBuf};

pub const VC: usize = 4750;
pub type V3 = [f64; 3];

pub fn data() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME")).join(".claude/tools/likeness-fit-data")
}

/// The 57 heads, or only those `CATALOG_HEADS` names (comma separated).
pub fn heads() -> Vec<String> {
    let v = io::json(&data().join("sliders/web/heads.json"));
    let want = std::env::var("CATALOG_HEADS").ok();
    v.as_array()
        .unwrap()
        .iter()
        .map(|h| h["name"].as_str().unwrap().to_string())
        .filter(|n| want.as_ref().is_none_or(|w| w.split(',').any(|x| x == n)))
        .collect()
}

pub fn triples(f: &[f32]) -> Vec<V3> {
    f.as_chunks::<3>()
        .0
        .iter()
        .map(|c| [c[0] as f64, c[1] as f64, c[2] as f64])
        .collect()
}

/// The turn and the scale from the world's metres to the head frame, as `Frame::head`.
pub struct Frame {
    o: V3,
    r: [V3; 3],
    sc: f64,
}

impl Frame {
    pub fn new() -> Frame {
        let e = io::f64s(&data().join("sliders/input/base_eyes.bin"));
        let o = [
            (e[0] + e[3]) / 2.0,
            (e[1] + e[4]) / 2.0,
            (e[2] + e[5]) / 2.0,
        ];
        let mut x = [e[0] - e[3], e[1] - e[4], e[2] - e[5]];
        let apart = norm(x);
        x = x.map(|v| v / apart);
        let mut y = [0.0 - x[1] * x[0], 1.0 - x[1] * x[1], 0.0 - x[1] * x[2]];
        let n = norm(y);
        y = y.map(|v| v / n);
        let mut z = cross(x, y);
        if z[2] < 0.0 {
            z = z.map(|v| -v);
        }
        Frame {
            o,
            r: [x, y, z],
            sc: 63.0 / apart,
        }
    }

    pub fn local(&self, p: V3) -> V3 {
        let q = [p[0] - self.o[0], p[1] - self.o[1], p[2] - self.o[2]];
        [
            dot(q, self.r[0]) * self.sc,
            dot(q, self.r[1]) * self.sc,
            dot(q, self.r[2]) * self.sc,
        ]
    }
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// A build of one head in the head frame (`mouth_lib.read_dir`).
pub fn read_dir(f: &Frame, dir: &Path, head: &str) -> Vec<V3> {
    let p = io::f32s(&dir.join(format!("{head}.bin")));
    assert_eq!(p.len(), VC * 3, "{head}: build has {} floats", p.len());
    triples(&p).into_iter().map(|v| f.local(v)).collect()
}

pub fn base(f: &Frame) -> Vec<V3> {
    let b = triples(&io::f32s(&data().join("sliders/web/base.bin")));
    assert_eq!(b.len(), VC);
    b.into_iter().map(|v| f.local(v)).collect()
}

pub fn tris() -> Vec<[usize; 3]> {
    io::u32s(&data().join("sliders/web/triangles.bin"))
        .as_chunks::<3>()
        .0
        .iter()
        .map(|c| [c[0] as usize, c[1] as usize, c[2] as usize])
        .collect()
}

pub fn skin() -> Vec<bool> {
    io::u8s(&data().join("sliders/input/skin.bin"))
        .iter()
        .map(|&b| b != 0)
        .collect()
}

/// The lip paint's curve `name` as 43 anchors, each a list of (vertex, weight), read from `lips.rs` of this checkout.
pub fn anchors(name: &str) -> Vec<Vec<(usize, f64)>> {
    let src = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../head_paint/src/lips.rs"
    ));
    let head = format!("pub const {name}: [Anchor; 43] = [");
    let start = src
        .find(&head)
        .unwrap_or_else(|| panic!("{name} not in lips.rs"));
    let block = &src[start..];
    let block = &block[..block.find("];").expect("end of the block")];
    let mut rows = Vec::new();
    for part in block.split("vertices: [").skip(1) {
        let (v, rest) = part.split_once("], weights: [").expect("weights");
        let w = rest.split_once(']').expect("end of weights").0;
        let v: Vec<usize> = v.split(", ").map(|x| x.parse().unwrap()).collect();
        let w: Vec<f64> = w.split(", ").map(|x| x.parse().unwrap()).collect();
        rows.push((0..3).map(|k| (v[k], w[k])).collect());
    }
    assert_eq!(
        rows.len(),
        43,
        "{name}: {} anchors read, not 43",
        rows.len()
    );
    rows
}

/// The 43 points of a curve on the vertices `p`.
pub fn curve(a: &[Vec<(usize, f64)>], p: &[V3]) -> Vec<V3> {
    a.iter()
        .map(|row| {
            let mut s = [0.0; 3];
            for &(v, w) in row {
                for k in 0..3 {
                    s[k] += w * p[v][k];
                }
            }
            s
        })
        .collect()
}

/// Whether each vertex lies in the zone named `zone` among the eight face zones of the manifest (the other zones are not needed here).
pub fn in_zone(zone: &str) -> Vec<bool> {
    let m = io::json(&data().join("sliders/input/manifest.json"));
    let names: Vec<&str> = m["zones"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap())
        .collect();
    io::u8s(&data().join("sliders/input/zone.bin"))
        .iter()
        .map(|&k| k > 0 && names[k as usize - 1] == zone)
        .collect()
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
