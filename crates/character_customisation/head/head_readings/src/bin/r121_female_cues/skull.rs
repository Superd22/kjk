//! The jaw's front outline read on a head (`jaw_neck.py`'s `read`, `build_one` and `kotor_one`, with the parts of
//! `skull_lib.py` they use).

use crate::common::{self, Frame, V3};
use head_readings::io;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

pub const OUTLINE_LEN: usize = 126;
/// The outline's first height, in millimetres under the eyes.
pub const Y0: f64 = -125.0;

pub struct Outline {
    pub left: Vec<f64>,
    pub right: Vec<f64>,
}

impl Outline {
    pub fn from_json(v: &serde_json::Value) -> Outline {
        let list = |k: &str| {
            v[k].as_array()
                .expect(k)
                .iter()
                .map(|x| x.as_f64().unwrap_or(f64::NAN))
                .collect()
        };
        Outline {
            left: list("left"),
            right: list("right"),
        }
    }

    /// Half the head's width at each height: the mean of its reach to the left and to the right, or the one that exists.
    pub fn half(&self) -> Vec<f64> {
        self.left
            .iter()
            .zip(&self.right)
            .map(|(&l, &r)| match (l.is_nan(), r.is_nan()) {
                (true, true) => f64::NAN,
                (true, false) => r,
                (false, true) => l,
                (false, false) => (l + r) / 2.0,
            })
            .collect()
    }
}

/// Our merged vertices and triangles, and the ear flaps hidden when a build is read.
pub struct Skull {
    first: Vec<usize>,
    triangles: Vec<[usize; 3]>,
    hidden: Vec<bool>,
    flaps: Vec<usize>,
}

impl Skull {
    pub fn load() -> Skull {
        let input = common::input();
        let first: Vec<usize> = io::u32s(&input.join("first.bin"))
            .iter()
            .map(|&i| i as usize)
            .collect();
        let group: Vec<usize> = io::u32s(&input.join("group.bin"))
            .iter()
            .map(|&i| i as usize)
            .collect();
        let triangles = io::u32s(&common::web().join("triangles.bin"))
            .as_chunks::<3>()
            .0
            .iter()
            .map(|t| {
                [
                    group[t[0] as usize],
                    group[t[1] as usize],
                    group[t[2] as usize],
                ]
            })
            .filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2])
            .collect();
        let hidden = io::u8s(&input.join("hidden.bin"))
            .iter()
            .map(|&b| b != 0)
            .collect();
        let ears = io::json(&common::web().join("ears/ears_v4.json"));
        let mut flaps = Vec::new();
        for side in ears["sides"].as_array().expect("sides") {
            let merged = |k: &str| -> BTreeSet<usize> {
                side[k]
                    .as_array()
                    .expect(k)
                    .iter()
                    .map(|i| group[i.as_u64().expect("index") as usize])
                    .collect()
            };
            let ring = merged("ring");
            flaps.extend(merged("inner").difference(&ring));
        }
        Skull {
            first,
            triangles,
            hidden,
            flaps,
        }
    }

    fn visible(&self, hidden: &[bool]) -> Vec<[usize; 3]> {
        self.triangles
            .iter()
            .filter(|t| !t.iter().any(|&i| hidden[i]))
            .copied()
            .collect()
    }

    /// A finished build with the ear flaps hidden.
    pub fn build_outline(&self, frame: &Frame, dir: &Path, head: &str) -> Outline {
        let all = common::triples_f32(&dir.join(format!("{head}.bin")));
        let v: Vec<V3> = self.first.iter().map(|&i| frame.local(all[i])).collect();
        let mut hidden = self.hidden.clone();
        for &i in &self.flaps {
            hidden[i] = true;
        }
        read(frame, &v, &self.visible(&hidden))
    }

    /// KOTOR's bald reference of a head, in millimetres, with no ear flap hidden.
    pub fn kotor_outline(&self, frame: &Frame, head: &str) -> Outline {
        let path = reference_dir(head).join(format!("{head}_ref.bin"));
        let r = io::f64s(&path);
        let v: Vec<V3> = r.as_chunks::<3>().0.to_vec();
        read(frame, &v, &self.visible(&self.hidden))
    }
}

/// The folder of a head's bald reference: later folders win over earlier ones, and the ear-filled folder only serves heads with none else.
fn reference_dir(head: &str) -> PathBuf {
    let data = common::data();
    let on = |name: &str| std::env::var(name).map_or(true, |v| v != "0");
    let mut dirs = vec![data.join("top_face_v4_inputs/bald/ref")];
    if on("CAPS") {
        dirs.push(data.join("makehuman_test/skull2/bald_caps"));
    }
    if on("HAIR4") {
        dirs.push(data.join("makehuman_test/skull3/bald_hair4"));
    }
    let mut found: HashMap<&str, PathBuf> = HashMap::new();
    for d in &dirs {
        if d.join(format!("{head}_ref.bin")).exists() {
            found.insert(head, d.clone());
        }
    }
    let ears = data.join("makehuman_test/skull2/ref_ears");
    if on("EARFILL") && !found.contains_key(head) && ears.join(format!("{head}_ref.bin")).exists() {
        found.insert(head, ears);
    }
    found
        .remove(head)
        .unwrap_or_else(|| panic!("{head} has no bald reference"))
}

/// The outline of a mesh: points every 1 mm over the triangles, turned back to the world's orientation.
fn read(frame: &Frame, v: &[V3], t: &[[usize; 3]]) -> Outline {
    let mut left = vec![f64::NAN; OUTLINE_LEN];
    let mut right = vec![f64::NAN; OUTLINE_LEN];
    for tri in t {
        let (a, b, c) = (v[tri[0]], v[tri[1]], v[tri[2]]);
        let dist = |p: V3, q: V3| {
            ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()
        };
        let e = dist(b, a).max(dist(c, b)).max(dist(a, c));
        let n = ((e / 1.0).ceil() as i64).max(1);
        for ui in 0..=n {
            let u = ui as f64 / n as f64;
            for wi in 0..=(n - ui) {
                let w = wi as f64 / n as f64;
                let p: V3 = [0, 1, 2].map(|k| a[k] + u * (b[k] - a[k]) + w * (c[k] - a[k]));
                let q: V3 = [0, 1, 2].map(|j| {
                    p[0] * frame.axes[0][j] + p[1] * frame.axes[1][j] + p[2] * frame.axes[2][j]
                });
                let k = (q[1] - Y0).round_ties_even();
                if k >= 0.0 && (k as usize) < OUTLINE_LEN {
                    let k = k as usize;
                    left[k] = if left[k].is_nan() || q[0] > left[k] {
                        q[0]
                    } else {
                        left[k]
                    };
                    right[k] = if right[k].is_nan() || -q[0] > right[k] {
                        -q[0]
                    } else {
                        right[k]
                    };
                }
            }
        }
    }
    Outline { left, right }
}
