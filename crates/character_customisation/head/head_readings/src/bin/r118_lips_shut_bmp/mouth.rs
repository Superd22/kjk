//! The mouth's frame, skin, lip paint curves and the triangles the reading watches, as `mouth_lib.py` and `mouth_open.py` built them.
//! Everything is on our 4,750 vertices in the head frame of `Frame::head` (mm, x out to the head's left, y up, z forward).

use head_readings::io;
use serde::de::{Deserializer, MapAccess, Visitor};
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::path::{Path, PathBuf};

pub const VC: usize = 4750;

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME"))
}

fn data() -> PathBuf {
    home().join(".claude/tools/likeness-fit-data")
}

pub fn heads() -> Vec<String> {
    let v = io::json(&data().join("sliders/web/heads.json"));
    v.as_array().unwrap().iter().map(|h| h["name"].as_str().unwrap().to_string()).collect()
}

/// The 43 weights rows of one of the lip paint's curves in `lips.rs`, as dense rows over the 4,750 vertices.
fn anchors(name: &str) -> Vec<Vec<f64>> {
    let path = match std::env::var("LIPS_RS") {
        Ok(p) => PathBuf::from(p),
        Err(_) => {
            let wt = std::env::var("WORKTREES").map(PathBuf::from).unwrap_or_else(|_| home().join("perso/kjk/.claude/worktrees"));
            wt.join("mh-mouth/crates/character_customisation/head/head_paint/src/lips.rs")
        }
    };
    let src = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let head = format!("pub const {name}: [Anchor; 43] = [");
    let start = src.find(&head).unwrap_or_else(|| panic!("{name} not in {}", path.display()));
    let block = &src[start..];
    let block = &block[..block.find("];").expect("end of the block")];
    let mut rows = Vec::new();
    for part in block.split("vertices: [").skip(1) {
        let (v, rest) = part.split_once("], weights: [").expect("weights");
        let w = rest.split_once(']').expect("end of weights").0;
        let v: Vec<usize> = v.split(", ").map(|x| x.parse().unwrap()).collect();
        let w: Vec<f64> = w.split(", ").map(|x| x.parse().unwrap()).collect();
        let mut row = vec![0.0; VC];
        for k in 0..3 {
            row[v[k]] += w[k];
        }
        rows.push(row);
    }
    assert_eq!(rows.len(), 43, "{name}: {} anchors read, not 43", rows.len());
    rows
}

struct Item(f64, usize);
impl PartialEq for Item {
    fn eq(&self, o: &Self) -> bool {
        self.0 == o.0
    }
}
impl Eq for Item {}
impl PartialOrd for Item {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Item {
    fn cmp(&self, o: &Self) -> Ordering {
        o.0.partial_cmp(&self.0).unwrap()
    }
}

/// The poses of one page read: each shape's name and the flat positions of the viewer's vertices, in the order of the file.
pub fn read_poses(path: &Path) -> Vec<(String, Vec<f64>)> {
    struct V;
    impl<'de> Visitor<'de> for V {
        type Value = Vec<(String, Vec<f64>)>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("an object of shapes")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Self::Value, A::Error> {
            let mut out = Vec::new();
            while let Some((k, v)) = m.next_entry::<String, Vec<f64>>()? {
                out.push((k, v));
            }
            Ok(out)
        }
    }
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::Deserializer::from_slice(&bytes).deserialize_map(V).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

pub struct Mouth {
    vm: Vec<usize>,
    origin: [f64; 3],
    rot: [[f64; 3]; 3],
    scale: f64,
    /// The triangles the reading watches.
    ft: Vec<[usize; 3]>,
    /// Points 12 to 30 of the gap between the opening's upper and lower edges, and its middle point (21), as sparse weights.
    gap: Vec<Vec<(usize, f64)>>,
}

impl Mouth {
    pub fn load() -> Mouth {
        let sl = data().join("sliders");
        let input = sl.join("input");
        let eyes = io::f64s(&input.join("base_eyes.bin"));
        let (e0, e1) = ([eyes[0], eyes[1], eyes[2]], [eyes[3], eyes[4], eyes[5]]);
        let origin = [(e0[0] + e1[0]) / 2.0, (e0[1] + e1[1]) / 2.0, (e0[2] + e1[2]) / 2.0];
        let mut x = [e0[0] - e1[0], e0[1] - e1[1], e0[2] - e1[2]];
        let apart = (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt();
        x.iter_mut().for_each(|v| *v /= apart);
        let mut y = [-x[1] * x[0], 1.0 - x[1] * x[1], -x[1] * x[2]];
        let yn = (y[0] * y[0] + y[1] * y[1] + y[2] * y[2]).sqrt();
        y.iter_mut().for_each(|v| *v /= yn);
        let mut z = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        if z[2] < 0.0 {
            z.iter_mut().for_each(|v| *v = -*v);
        }
        let mut m = Mouth { vm: Vec::new(), origin, rot: [x, y, z], scale: 63.0 / apart, ft: Vec::new(), gap: Vec::new() };

        let t: Vec<[usize; 3]> = io::u32s(&sl.join("web/triangles.bin")).as_chunks::<3>().0.iter().map(|c| [c[0] as usize, c[1] as usize, c[2] as usize]).collect();
        let skin: Vec<bool> = io::u8s(&input.join("skin.bin")).iter().map(|&b| b != 0).collect();
        let names: Vec<String> = io::json(&input.join("manifest.json"))["zones"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
        let zone = io::u8s(&input.join("zone.bin"));
        let mouth: Vec<bool> = zone.iter().map(|&k| k != 0 && names[k as usize - 1] == "mouth").collect();
        let base: Vec<[f64; 3]> = io::f32s(&sl.join("web/base.bin")).as_chunks::<3>().0.iter().map(|c| [c[0] as f64, c[1] as f64, c[2] as f64]).collect();
        assert_eq!(base.len(), VC);
        let refp: Vec<[f64; 3]> = base.iter().map(|p| m.local(*p)).collect();

        let (ou, ol) = (anchors("OPENING_UPPER"), anchors("OPENING_LOWER"));
        let opening: Vec<Vec<f64>> = ou.iter().zip(&ol).map(|(a, b)| a.iter().zip(b).map(|(p, q)| 0.5 * (p + q)).collect()).collect();
        m.gap = ou.iter().zip(&ol).map(|(a, b)| a.iter().zip(b).enumerate().filter(|(_, (p, q))| **p - **q != 0.0).map(|(v, (p, q))| (v, p - q)).collect()).collect();

        // the mesh's edges, once each, with their lengths on the base
        let mut edges: Vec<(usize, usize)> = Vec::new();
        for t in &t {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                edges.push((a.min(b), a.max(b)));
            }
        }
        edges.sort();
        edges.dedup();
        let mut adj: Vec<Vec<(usize, f64)>> = vec![Vec::new(); VC];
        for &(a, b) in &edges {
            let l = (0..3).map(|k| (refp[a][k] - refp[b][k]).powi(2)).sum::<f64>().sqrt();
            adj[a].push((b, l));
            adj[b].push((a, l));
        }
        let along = |src: &[usize], limit: f64| -> Vec<f64> {
            let mut d = vec![f64::INFINITY; VC];
            let mut heap = BinaryHeap::new();
            for &s in src {
                d[s] = 0.0;
                heap.push(Item(0.0, s));
            }
            while let Some(Item(du, u)) = heap.pop() {
                if du > d[u] {
                    continue;
                }
                for &(v, l) in &adj[u] {
                    let nd = du + l;
                    if nd <= limit && nd < d[v] {
                        d[v] = nd;
                        heap.push(Item(nd, v));
                    }
                }
            }
            d
        };
        let msrc: Vec<usize> = (0..VC).filter(|&v| mouth[v]).collect();
        let near: Vec<bool> = along(&msrc, 11.0).iter().map(|&d| d <= 10.0).collect();
        let opsrc: Vec<usize> = (0..VC).filter(|&v| opening.iter().any(|r| r[v] != 0.0)).collect();
        let d_op = along(&opsrc, 3.0);

        let vm: Vec<usize> = io::u32s(&home().join(".claude/tools/likeness-fit/hq/mouthtest-src/viewer2/viewer_map.bin")).iter().map(|&v| v as usize).collect();
        let mut on = vec![false; VC];
        vm.iter().for_each(|&v| on[v] = true);
        m.vm = vm;
        m.ft = t
            .iter()
            .filter(|t| t.iter().all(|&v| skin[v]) && t.iter().any(|&v| near[v]) && t.iter().all(|&v| on[v]))
            .filter(|t| !t.iter().any(|&v| d_op[v] <= 1.5))
            .copied()
            .collect();
        m
    }

    fn local(&self, p: [f64; 3]) -> [f64; 3] {
        let r = [p[0] - self.origin[0], p[1] - self.origin[1], p[2] - self.origin[2]];
        self.rot.map(|a| (r[0] * a[0] + r[1] * a[1] + r[2] * a[2]) * self.scale)
    }

    /// The viewer's flat positions as the 4,750 vertices in head-frame mm (the vertices the viewer does not hold stay at the frame's origin).
    pub fn kit(&self, flat: &[f64]) -> Vec<[f64; 3]> {
        let mut p = vec![[0.0; 3]; VC];
        for (i, &v) in self.vm.iter().enumerate() {
            p[v] = [flat[3 * i], flat[3 * i + 1], flat[3 * i + 2]];
        }
        p.iter().map(|q| self.local(*q)).collect()
    }

    pub fn normals(&self, p: &[[f64; 3]]) -> Vec<[f64; 3]> {
        self.ft.iter().map(|t| {
            let (a, b, c) = (p[t[0]], p[t[1]], p[t[2]]);
            let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt() + 1e-15;
            [n[0] / l, n[1] / l, n[2] / l]
        }).collect()
    }

    /// The opening's height (upper edge minus lower edge) at its points 12 to 30.
    pub fn gap_y(&self, p: &[[f64; 3]]) -> Vec<f64> {
        (12..31).map(|i| self.gap[i].iter().map(|&(v, w)| w * p[v][1]).sum()).collect()
    }

    /// The opening's height at its middle point.
    pub fn open_mid(&self, p: &[[f64; 3]]) -> f64 {
        self.gap[21].iter().map(|&(v, w)| w * p[v][1]).sum()
    }
}
