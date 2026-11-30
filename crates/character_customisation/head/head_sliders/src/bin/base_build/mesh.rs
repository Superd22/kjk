//! The shared base mesh and what the command reads with it: the triangles, the merged vertices, the masks and the head frame.

use std::path::{Path, PathBuf};

pub type P3 = [f64; 3];

pub fn read_bytes(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

pub fn f64s(path: &Path) -> Vec<f64> {
    read_bytes(path).chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect()
}

pub fn f32s(path: &Path) -> Vec<f32> {
    read_bytes(path).chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect()
}

pub fn u32s(path: &Path) -> Vec<u32> {
    read_bytes(path).chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect()
}

pub fn points(v: &[f64]) -> Vec<P3> {
    v.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
}

pub fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn add(a: P3, b: P3) -> P3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn scale(a: P3, s: f64) -> P3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn norm(a: P3) -> f64 {
    dot(a, a).sqrt()
}

pub struct Mesh {
    /// the shared base, in metres, as the kit stores it
    pub base: Vec<P3>,
    /// every vertex's merged vertex: the mesh splits some vertices along its texture seams
    pub group: Vec<usize>,
    /// the first vertex of each merged vertex
    pub first: Vec<usize>,
    /// the triangles over the merged vertices, without the ones a merge collapses
    pub tris: Vec<[usize; 3]>,
    /// the neighbours of each merged vertex
    pub nb: Vec<Vec<usize>>,
    pub skin: Vec<bool>,
    pub lip_line: Vec<bool>,
    pub mouth_bag: Vec<bool>,
    /// the hidden merged vertices (the insides the solve leaves out)
    pub hidden: Vec<bool>,
    pub eyes: [P3; 2],
}

impl Mesh {
    pub fn load(input: &Path) -> Mesh {
        let base = points(&f64s(&input.join("base.bin")));
        let group: Vec<usize> = u32s(&input.join("group.bin")).iter().map(|&g| g as usize).collect();
        let first: Vec<usize> = u32s(&input.join("first.bin")).iter().map(|&f| f as usize).collect();
        let tris: Vec<[usize; 3]> = u32s(&input.join("tris.bin"))
            .chunks_exact(3)
            .map(|c| [group[c[0] as usize], group[c[1] as usize], group[c[2] as usize]])
            .filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2])
            .collect();
        let mut nb = vec![Vec::new(); first.len()];
        for t in &tris {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                if !nb[a].contains(&b) {
                    nb[a].push(b);
                }
                if !nb[b].contains(&a) {
                    nb[b].push(a);
                }
            }
        }
        let mask = |p: PathBuf| read_bytes(&p).iter().map(|&b| b != 0).collect::<Vec<bool>>();
        let e = f64s(&input.join("base_eyes.bin"));
        Mesh {
            base,
            group,
            first,
            tris,
            nb,
            skin: mask(input.join("skin.bin")),
            lip_line: mask(input.join("extra/lip_line.bin")),
            mouth_bag: mask(input.join("extra/mouth_bag.bin")),
            hidden: mask(input.join("hidden.bin")),
            eyes: [[e[0], e[1], e[2]], [e[3], e[4], e[5]]],
        }
    }

    /// The merged vertices' positions of a full mesh.
    pub fn merged(&self, p: &[P3]) -> Vec<P3> {
        self.first.iter().map(|&f| p[f]).collect()
    }

    /// A full mesh from merged positions.
    pub fn full(&self, m: &[P3]) -> Vec<P3> {
        self.group.iter().map(|&g| m[g]).collect()
    }

    /// The area-weighted normal of each merged vertex.
    pub fn normals(&self, m: &[P3]) -> Vec<P3> {
        let mut n = vec![[0.0; 3]; m.len()];
        for t in &self.tris {
            let c = cross(sub(m[t[1]], m[t[0]]), sub(m[t[2]], m[t[0]]));
            for &v in t {
                n[v] = add(n[v], c);
            }
        }
        n.iter().map(|a| scale(*a, 1.0 / norm(*a).max(1e-30))).collect()
    }
}

/// The head frame of the readings: from world metres to mm, x out to the head's left, y up and z forward, the origin between the eyes.
pub struct Frame {
    origin: P3,
    rot: [P3; 3],
    scale: f64,
}

impl Frame {
    pub fn new(eyes: [P3; 2]) -> Frame {
        let [e0, e1] = eyes;
        let origin = scale(add(e0, e1), 0.5);
        let x = sub(e0, e1);
        let apart = norm(x);
        let x = scale(x, 1.0 / apart);
        let y = [-x[1] * x[0], 1.0 - x[1] * x[1], -x[1] * x[2]];
        let y = scale(y, 1.0 / norm(y));
        let mut z = cross(x, y);
        if z[2] < 0.0 {
            z = scale(z, -1.0);
        }
        Frame { origin, rot: [x, y, z], scale: 63.0 / apart }
    }

    pub fn local(&self, p: P3) -> P3 {
        let r = sub(p, self.origin);
        self.rot.map(|a| dot(a, r) * self.scale)
    }

    pub fn world(&self, l: P3) -> P3 {
        (0..3).fold(self.origin, |s, k| add(s, scale(self.rot[k], l[k] / self.scale)))
    }
}
