//! MakeHuman's base mesh, default skeleton, skin weights, face pose units and expression presets, read from the `data` folder of
//! MakeHuman Community 1.2.0 (`makehuman-community-1.2.0-macos.zip` from files.makehumancommunity.org), whose assets are CC0. The
//! tool that makes our facial expressions (`game/examples/expression_solve.rs`) poses the base mesh with them.
//!
//! A unit's frame turns each bone about its head, in the world's axes, and a bone's turn carries its children. The skin follows its
//! weights. The base mesh is read in metres, MakeHuman's decimetres divided by ten, in viewer 2's frame.

use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

pub type V3 = [f64; 3];
pub type M3 = [[f64; 3]; 3];
/// Faces, each its corners' vertex and texture vertex.
pub type Faces = Vec<Vec<(usize, Option<usize>)>>;

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn scale(a: V3, s: f64) -> V3 {
    a.map(|x| x * s)
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn mul(a: &M3, b: &M3) -> M3 {
    let mut m = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            m[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    m
}
pub fn apply(m: &M3, v: V3) -> V3 {
    [0, 1, 2].map(|i| dot(m[i], v))
}
pub fn transpose(m: &M3) -> M3 {
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| m[j][i]))
}
pub const I3: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub fn rot_axis(axis: usize, rad: f64) -> M3 {
    let (s, c) = rad.sin_cos();
    match axis {
        0 => [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]],
        1 => [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]],
        _ => [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]],
    }
}

/// The turn of a rotation vector (axis times angle in radians).
pub fn exp(w: V3) -> M3 {
    let a = dot(w, w).sqrt();
    if a < 1e-12 {
        return I3;
    }
    let k = scale(w, 1.0 / a);
    let (s, c) = a.sin_cos();
    let kx: M3 = [[0.0, -k[2], k[1]], [k[2], 0.0, -k[0]], [-k[1], k[0], 0.0]];
    let kk = mul(&kx, &kx);
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| I3[i][j] + s * kx[i][j] + (1.0 - c) * kk[i][j]))
}

pub fn quat_of(m: &M3) -> [f64; 4] {
    let t = m[0][0] + m[1][1] + m[2][2];
    let q = if t > 0.0 {
        let s = (t + 1.0).sqrt() * 2.0;
        [(m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s, (m[1][0] - m[0][1]) / s, s / 4.0]
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        [s / 4.0, (m[0][1] + m[1][0]) / s, (m[0][2] + m[2][0]) / s, (m[2][1] - m[1][2]) / s]
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        [(m[0][1] + m[1][0]) / s, s / 4.0, (m[1][2] + m[2][1]) / s, (m[0][2] - m[2][0]) / s]
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
        [(m[0][2] + m[2][0]) / s, (m[1][2] + m[2][1]) / s, s / 4.0, (m[1][0] - m[0][1]) / s]
    };
    if q[3] < 0.0 { q.map(|x| -x) } else { q }
}

pub fn matrix_of(q: [f64; 4]) -> M3 {
    let [x, y, z, w] = q;
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
        [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
        [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
    ]
}

/// MakeHuman's base mesh, skeleton, skin weights, pose units and presets.
pub struct MakeHuman {
    pub verts: Vec<V3>,
    /// The faces of the base mesh's groups by name, in the file's order: each corner's vertex and texture vertex.
    pub groups: BTreeMap<String, Faces>,
    /// The bones, parents first: name, parent, head.
    pub bones: Vec<(String, Option<usize>, V3)>,
    /// Each vertex's bones and weights, summing to 1.
    pub weights: Vec<Vec<(usize, f64)>>,
    /// Per unit (the rest first), each bone's turn in the world's axes.
    pub units: Vec<(String, Vec<M3>)>,
    pub presets: BTreeMap<String, Vec<(String, f64)>>,
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

impl MakeHuman {
    pub fn read(data: &Path) -> MakeHuman {
        let mut verts: Vec<V3> = Vec::new();
        let mut groups: BTreeMap<String, Faces> = BTreeMap::new();
        let mut group = String::new();
        for line in std::fs::read_to_string(data.join("3dobjs/base.obj")).expect("base.obj").lines() {
            if let Some(l) = line.strip_prefix("v ") {
                let mut it = l.split_whitespace().map(|x| x.parse::<f64>().expect("a number") / 10.0);
                verts.push([it.next().unwrap(), it.next().unwrap(), it.next().unwrap()]);
            } else if let Some(g) = line.strip_prefix("g ") {
                group = g.trim().to_string();
            } else if let Some(f) = line.strip_prefix("f ") {
                let corners = f
                    .split_whitespace()
                    .map(|c| {
                        let mut it = c.split('/');
                        let v = it.next().unwrap().parse::<usize>().unwrap() - 1;
                        (v, it.next().and_then(|t| t.parse::<usize>().ok()).map(|t| t - 1))
                    })
                    .collect();
                groups.entry(group.clone()).or_default().push(corners);
            }
        }
        let skel = read_json(&data.join("rigs/default.mhskel"));
        let joint = |name: &str| -> V3 {
            let ids = skel["joints"][name].as_array().unwrap_or_else(|| panic!("joint {name}"));
            let mut c = [0.0; 3];
            for id in ids {
                c = add(c, verts[id.as_u64().unwrap() as usize]);
            }
            scale(c, 1.0 / ids.len() as f64)
        };
        let defs = skel["bones"].as_object().expect("bones");
        let mut bones: Vec<(String, Option<usize>, V3)> = Vec::new();
        let mut left: Vec<&String> = defs.keys().collect();
        while !left.is_empty() {
            let before = left.len();
            left.retain(|name| {
                let parent = defs[*name]["parent"].as_str();
                let p = match parent {
                    None => None,
                    Some(p) => match bones.iter().position(|b| b.0 == p) {
                        Some(i) => Some(i),
                        None => return true,
                    },
                };
                bones.push(((*name).clone(), p, joint(defs[*name]["head"].as_str().expect("head"))));
                false
            });
            assert!(left.len() < before, "the skeleton's parents loop");
        }
        let mut weights = vec![Vec::new(); verts.len()];
        for (bone, list) in read_json(&data.join("rigs/default_weights.mhw"))["weights"].as_object().expect("weights") {
            let b = bones.iter().position(|x| &x.0 == bone).unwrap_or_else(|| panic!("weights of an unknown bone {bone}"));
            for pair in list.as_array().unwrap() {
                weights[pair[0].as_u64().unwrap() as usize].push((b, pair[1].as_f64().unwrap()));
            }
        }
        for w in &mut weights {
            let total: f64 = w.iter().map(|x| x.1).sum();
            if total > 0.0 {
                w.iter_mut().for_each(|x| x.1 /= total);
            }
        }
        let names: Vec<String> = read_json(&data.join("poseunits/face-poseunits.json"))["framemapping"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_str().unwrap().to_string())
            .collect();
        let units = Self::bvh(&std::fs::read_to_string(data.join("poseunits/face-poseunits.bvh")).expect("bvh"), &bones)
            .into_iter()
            .zip(names)
            .map(|(turns, name)| (name, turns))
            .collect();
        let mut presets = BTreeMap::new();
        for entry in std::fs::read_dir(data.join("expressions")).expect("expressions") {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "mhpose") {
                let v = read_json(&path);
                assert_eq!(v["license"].as_str(), Some("CC0"), "{} is not CC0", path.display());
                let units = v["unit_poses"].as_object().unwrap().iter().map(|(k, w)| (k.clone(), w.as_f64().unwrap())).collect();
                presets.insert(path.file_stem().unwrap().to_string_lossy().into_owned(), units);
            }
        }
        MakeHuman { verts, groups, bones, weights, units, presets }
    }

    /// Each frame's turn of every bone, in the world's axes. A joint's channels are X, Y and Z rotations in degrees in the file's
    /// Z-up axes, which MakeHuman reads as Rx · Rz(-Y) · Ry(Z) in its Y-up axes; the root's three positions are ignored.
    fn bvh(text: &str, bones: &[(String, Option<usize>, V3)]) -> Vec<Vec<M3>> {
        let mut joints: Vec<(Option<usize>, usize)> = Vec::new();
        let mut words = text.split_whitespace().peekable();
        let mut channels = 0;
        while let Some(w) = words.next() {
            match w {
                "ROOT" | "JOINT" => {
                    let name = words.next().unwrap();
                    let bone = bones.iter().position(|b| b.0 == name);
                    joints.push((bone, channels));
                }
                "CHANNELS" => {
                    let n: usize = words.next().unwrap().parse().unwrap();
                    if let Some(last) = joints.last_mut() {
                        last.1 = channels + n - 3;
                    }
                    channels += n;
                    for _ in 0..n {
                        words.next();
                    }
                }
                "MOTION" => break,
                _ => {}
            }
        }
        words.next();
        let frames: usize = words.next().unwrap().parse().unwrap();
        for _ in 0..3 {
            words.next();
        }
        let values: Vec<f64> = words.map(|w| w.parse().unwrap()).collect();
        assert_eq!(values.len(), frames * channels);
        (0..frames)
            .map(|f| {
                let row = &values[f * channels..(f + 1) * channels];
                let mut turns = vec![I3; bones.len()];
                for &(bone, at) in &joints {
                    if let Some(b) = bone {
                        let [x, y, z] = [row[at], row[at + 1], row[at + 2]].map(f64::to_radians);
                        // the file is Z-up: its Y turn is a turn about MakeHuman's Z the other way, its Z turn one about Y
                        turns[b] = mul(&mul(&rot_axis(0, x), &rot_axis(2, -y)), &rot_axis(1, z));
                    }
                }
                turns
            })
            .collect()
    }

    /// The base mesh posed by each bone's turn.
    pub fn pose(&self, turns: &[M3]) -> Vec<V3> {
        let mut skin: Vec<(M3, V3)> = Vec::with_capacity(self.bones.len());
        for (b, (_, parent, head)) in self.bones.iter().enumerate() {
            // x -> P(R(x - h) + h)
            let own = (turns[b], sub(*head, apply(&turns[b], *head)));
            skin.push(match parent {
                Some(p) => {
                    let (pr, pt) = skin[*p];
                    (mul(&pr, &own.0), add(apply(&pr, own.1), pt))
                }
                None => own,
            });
        }
        self.verts
            .iter()
            .zip(&self.weights)
            .map(|(v, w)| {
                if w.is_empty() {
                    return *v;
                }
                w.iter().fold([0.0; 3], |acc, &(b, s)| add(acc, scale(add(apply(&skin[b].0, *v), skin[b].1), s)))
            })
            .collect()
    }

    /// Each bone's turn for weights over units, as MakeHuman blends them: each unit's turn taken toward rest by its weight, then
    /// the turns applied one after the other.
    pub fn blend(&self, weights: &[(usize, f64)]) -> Vec<M3> {
        (0..self.bones.len())
            .map(|b| {
                weights.iter().fold(I3, |acc, &(u, w)| {
                    let q = quat_of(&self.units[u].1[b]);
                    let angle = 2.0 * q[3].clamp(-1.0, 1.0).acos();
                    let s = (angle / 2.0).sin();
                    if s.abs() < 1e-12 {
                        return acc;
                    }
                    let axis = [q[0] / s, q[1] / s, q[2] / s];
                    mul(&exp(scale(axis, angle * w)), &acc)
                })
            })
            .collect()
    }

    /// The base mesh's vertex of each vertex of the kit's head: the faces of the body above 0.53 m, their corners split by texture
    /// vertex in the order they first appear, then each eye's joint vertices in order.
    pub fn kit_order(&self) -> Vec<usize> {
        let mut seen = std::collections::BTreeSet::new();
        let mut order = Vec::new();
        for face in &self.groups["body"] {
            if face.iter().all(|&(v, _)| self.verts[v][1] > 0.53) {
                for &corner in face {
                    if seen.insert(corner) {
                        order.push(corner.0);
                    }
                }
            }
        }
        for group in ["joint-l-eye", "joint-r-eye"] {
            let eye: std::collections::BTreeSet<usize> = self.groups[group].iter().flatten().map(|c| c.0).collect();
            for v in eye {
                if seen.insert((v, None)) {
                    order.push(v);
                }
            }
        }
        order
    }

    pub fn unit(&self, name: &str) -> usize {
        self.units.iter().position(|u| u.0 == name).unwrap_or_else(|| panic!("no unit {name}"))
    }
}
