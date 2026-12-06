//! Fits our face bones to MakeHuman's face pose units and writes the facial expressions the game ships (`head_live::expressions`).
//!
//! `expression_fit <MakeHuman data folder> <out.json> [<report folder>]`
//! `expression_fit --weights <face_weights.json> <MakeHuman data folder>`
//!
//! The MakeHuman data folder is the `data` folder of MakeHuman Community 1.2.0 (`makehuman-community-1.2.0-macos.zip` from
//! files.makehumancommunity.org), whose assets are CC0. It reads `3dobjs/base.obj`, the skeleton `rigs/default.mhskel` with its skin
//! weights `rigs/default_weights.mhw`, the 59 face pose units of `poseunits/face-poseunits.bvh` and the expression presets of
//! `expressions/*.mhpose`. The kit numbers its head's vertices as MakeHuman's base mesh cut below the neck and split along its texture
//! seams (`MakeHuman::kit_order`), so each vertex of our head has its vertex on the base mesh.
//!
//! Each unit poses MakeHuman's base mesh. A unit's frame turns each bone about its head, in the world's axes, and a bone's turn carries
//! its children. The skin follows its weights. The moves of the base mesh's vertices are then carried over to the same vertices of
//! our head at the kit's own values, rigged, and our face bones are fitted to them by least squares (Gauss-Newton over the true
//! skinning). The mouth, brow, lower lid and nostril bones move, as KOTOR's clips move them; the jaw and the upper lids turn. The
//! eyeballs take the turn of MakeHuman's eye bones. The moves are kept in the head model's axes, divided by the head's key scale, so
//! that any head plays them at its own size.
//!
//! The report folder, when given, gets `fit.json`: per unit and per expression, how far the skin of the face stands from MakeHuman's
//! after the fit, and how far an expression made of the fitted units stands from the expression fitted whole.

use head_live::expressions::{Expression, Expressions, Move, Unit};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

type V3 = [f64; 3];
type M3 = [[f64; 3]; 3];

/// The 16 slots of the designer's expressions, in order, each with the name the designer shows and the MakeHuman preset it plays.
/// Each slot plays the part that KOTOR 2's unused `emotions` clip gives its key of the same number.
const SLOTS: [(&str, &str); 16] = [
    ("Expression 1", "attention01"),
    ("Expression 2", "boring01"),
    ("Expression 3", "disgust01"),
    ("Expression 4", "smile05"),
    ("Expression 5", "fear01"),
    ("Expression 6", "determination01"),
    ("Expression 7", "surprise01"),
    ("Expression 8", "smile03"),
    ("Expression 9", "smile01"),
    ("Expression 10", "determination02"),
    ("Expression 11", "sceptical01"),
    ("Expression 12", "sad01"),
    ("Expression 13", "sad02"),
    ("Expression 14", "doubt01"),
    ("Expression 15", "threaten01"),
    ("Expression 16", "anger01"),
];

/// The bones that move, and the bones that turn: the jaw and the upper lids. The eyeballs take MakeHuman's eye turns.
const MOVED: [&str; 12] = [
    "f_um_g", "f_lmc_g", "f_rmc_g", "f_llm_g", "f_rlm_g", "f_mdbrw_g", "f_lbrw_g", "f_rbrw_g", "f_llweye_g", "f_rlweye_g", "f_lns_g",
    "f_rns_g",
];
const JAW: &str = "f_jaw_g";
const LIDS: [&str; 2] = ["eyellid", "eyerlid"];
const EYES: [&str; 2] = ["eyela", "eyera"];
const MH_EYES: [&str; 2] = ["eye.L", "eye.R"];

/// How much the fit holds each move and turn back, as a share of how strongly the skin pulls on it.
const HOLD: f64 = 0.02;

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: V3, s: f64) -> V3 {
    a.map(|x| x * s)
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn mul(a: &M3, b: &M3) -> M3 {
    let mut m = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            m[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    m
}
fn apply(m: &M3, v: V3) -> V3 {
    [0, 1, 2].map(|i| dot(m[i], v))
}
fn transpose(m: &M3) -> M3 {
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| m[j][i]))
}
const I3: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn rot_axis(axis: usize, rad: f64) -> M3 {
    let (s, c) = rad.sin_cos();
    match axis {
        0 => [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]],
        1 => [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]],
        _ => [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]],
    }
}

/// The turn of a rotation vector (axis times angle in radians).
fn exp(w: V3) -> M3 {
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

fn quat_of(m: &M3) -> [f64; 4] {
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

fn matrix_of(q: [f64; 4]) -> M3 {
    let [x, y, z, w] = q;
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
        [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
        [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
    ]
}

/// MakeHuman's base mesh, skeleton, skin weights, pose units and presets.
struct MakeHuman {
    verts: Vec<V3>,
    /// The faces of the base mesh's groups by name, in the file's order: each corner's vertex and texture vertex.
    groups: BTreeMap<String, Vec<Vec<(usize, Option<usize>)>>>,
    /// The bones, parents first: name, parent, head.
    bones: Vec<(String, Option<usize>, V3)>,
    /// Each vertex's bones and weights, summing to 1.
    weights: Vec<Vec<(usize, f64)>>,
    /// Per unit (the rest first), each bone's turn in the world's axes.
    units: Vec<(String, Vec<M3>)>,
    presets: BTreeMap<String, Vec<(String, f64)>>,
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

impl MakeHuman {
    fn read(data: &Path) -> MakeHuman {
        let mut verts: Vec<V3> = Vec::new();
        let mut groups: BTreeMap<String, Vec<Vec<(usize, Option<usize>)>>> = BTreeMap::new();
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

    /// Each frame's turn of every bone, in the world's axes. A joint's channels are X, Y and Z rotations in degrees, applied as
    /// Rx · Ry · Rz; the root's three positions are ignored.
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
                        turns[b] = mul(&mul(&rot_axis(0, x), &rot_axis(1, y)), &rot_axis(2, z));
                    }
                }
                turns
            })
            .collect()
    }

    /// The base mesh posed by each bone's turn.
    fn pose(&self, turns: &[M3]) -> Vec<V3> {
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
    fn blend(&self, weights: &[(usize, f64)]) -> Vec<M3> {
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
    fn kit_order(&self) -> Vec<usize> {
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

    fn unit(&self, name: &str) -> usize {
        self.units.iter().position(|u| u.0 == name).unwrap_or_else(|| panic!("no unit {name}"))
    }
}

/// Our head at the kit's own values, rigged: its drawn skin in the head model's space, each drawn vertex's bones and weights, and
/// the bones' rest places and parents.
struct Ours {
    skin: Vec<V3>,
    joints: Vec<[u16; 4]>,
    weights: Vec<[f32; 4]>,
    names: Vec<String>,
    parents: Vec<Option<usize>>,
    places: Vec<V3>,
    key_scale: f64,
    /// The base mesh's vertex of each drawn vertex, or the two whose midpoint it is.
    source: Vec<(usize, usize)>,
    /// MakeHuman's axes (viewer 2's frame) into the head model's.
    axes: M3,
    /// How many drawn vertices come before the midpoints, and the edges whose midpoints follow.
    drawn: usize,
    edges: Vec<[u32; 2]>,
}

impl Ours {
    /// Our head; with `rig_only`, without the face weights the kit's folder may hold.
    fn read(mh: &MakeHuman, rig_only: bool) -> Ours {
        let folder = Path::new(head_live::FOLDER);
        let mut kit = head_live::Kit::read(folder).unwrap_or_else(|e| panic!("{e}"));
        if rig_only {
            kit.face_weights = None;
        }
        let rig = head_live::rig::FaceRig::read(folder, &kit).unwrap_or_else(|e| panic!("{e}"));
        let mut built = kit.build_rigged(&kit.meta.values(), &rig);
        if std::env::var_os("EXPRESSION_FIT_KIT_WEIGHTS").is_some() {
            let plain = kit.build(&kit.meta.values());
            built.joints = plain.joints;
            built.weights = plain.weights;
        }
        let matched = mh.kit_order();
        assert_eq!(matched.len() * 3, kit.start.len(), "the kit numbers its vertices differently from MakeHuman's cut head");
        let mut source: Vec<(usize, usize)> = kit.viewer_map.iter().map(|&v| (matched[v as usize], matched[v as usize])).collect();
        for &[a, b] in &kit.edges {
            source.push((source[a as usize].0, source[b as usize].0));
        }
        assert_eq!(source.len(), built.skin.len());
        let m = &kit.to_kotor;
        let axes: M3 = [0, 1, 2].map(|r| [0, 1, 2].map(|c| f64::from(m[4 * r + c])));
        Ours {
            skin: built.skin.iter().map(|p| p.map(f64::from)).collect(),
            joints: built.joints,
            weights: built.weights,
            names: kit.meta.bones.clone(),
            parents: kit.meta.bone_parents.iter().map(|&p| usize::try_from(p).ok()).collect(),
            places: built.bones.expect("the head has a rig").iter().map(|p| p.map(f64::from)).collect(),
            key_scale: f64::from(built.key_scale),
            source,
            axes,
            drawn: kit.viewer_map.len(),
            edges: kit.edges.clone(),
        }
    }

    fn bone(&self, name: &str) -> usize {
        self.names.iter().position(|b| b == name).unwrap_or_else(|| panic!("no bone {name}"))
    }

    /// The target of each drawn vertex: its place moved as MakeHuman's base mesh moves from `rest` to `posed`.
    fn target(&self, rest: &[V3], posed: &[V3]) -> Vec<V3> {
        self.skin
            .iter()
            .zip(&self.source)
            .map(|(p, &(a, b))| {
                let d = scale(add(sub(posed[a], rest[a]), sub(posed[b], rest[b])), 0.5);
                add(*p, apply(&self.axes, d))
            })
            .collect()
    }

    /// The skin posed by each bone's move and turn, in the head model's space. A bone's skinning matrix is its parent's, then its
    /// own turn about its rest place, then its move.
    fn pose(&self, moves: &[(V3, M3)]) -> Vec<V3> {
        let skin = self.mats(moves);
        self.skin
            .iter()
            .zip(self.joints.iter().zip(&self.weights))
            .map(|(v, (j, w))| {
                (0..4).filter(|&k| w[k] > 0.0).fold([0.0; 3], |acc, k| {
                    let (r, t) = skin[usize::from(j[k])];
                    add(acc, scale(add(apply(&r, *v), t), f64::from(w[k])))
                })
            })
            .collect()
    }

    /// Each bone's skinning matrix for the moves.
    fn mats(&self, moves: &[(V3, M3)]) -> Vec<(M3, V3)> {
        let mut skin: Vec<(M3, V3)> = Vec::with_capacity(self.names.len());
        for (b, &(t, r)) in moves.iter().enumerate() {
            let own = (r, add(sub(self.places[b], apply(&r, self.places[b])), t));
            skin.push(match self.parents[b] {
                Some(p) => {
                    let (pr, pt) = skin[p];
                    (mul(&pr, &own.0), add(apply(&pr, own.1), pt))
                }
                None => own,
            });
        }
        skin
    }

    /// The midpoints' weights again from their ends', as the kit makes them.
    fn midpoints(&mut self) {
        for (k, &[a, b]) in self.edges.iter().enumerate() {
            let mut sum: Vec<(u16, f32)> = Vec::new();
            for e in [a as usize, b as usize] {
                for i in 0..4 {
                    let (bone, w) = (self.joints[e][i], self.weights[e][i]);
                    if w > 0.0 {
                        match sum.iter_mut().find(|s| s.0 == bone) {
                            Some(s) => s.1 += w / 2.0,
                            None => sum.push((bone, w / 2.0)),
                        }
                    }
                }
            }
            sum.sort_by(|x, y| y.1.total_cmp(&x.1));
            sum.truncate(4);
            let total: f32 = sum.iter().map(|s| s.1).sum::<f32>().max(1e-6);
            let (mut j, mut w) = ([0u16; 4], [0.0f32; 4]);
            for (i, (bone, share)) in sum.into_iter().enumerate() {
                j[i] = bone;
                w[i] = share / total;
            }
            self.joints[self.drawn + k] = j;
            self.weights[self.drawn + k] = w;
        }
    }
}

/// The fit's unknowns: three per moved bone, three for the jaw's turn and one per upper lid's turn about the head's across axis.
struct Fit<'a> {
    ours: &'a Ours,
    moved: Vec<usize>,
    jaw: usize,
    lids: [usize; 2],
    /// The eyeballs' turns, held as given.
    eyes: [(usize, M3); 2],
    /// The drawn vertices that the fit compares, and the share each counts for.
    used: Vec<usize>,
}

impl Fit<'_> {
    fn len(&self) -> usize {
        3 * self.moved.len() + 3 + 2
    }

    fn moves(&self, x: &[f64]) -> Vec<(V3, M3)> {
        let mut out = vec![([0.0; 3], I3); self.ours.names.len()];
        for (k, &b) in self.moved.iter().enumerate() {
            out[b].0 = [x[3 * k], x[3 * k + 1], x[3 * k + 2]];
        }
        let at = 3 * self.moved.len();
        out[self.jaw].1 = exp([x[at], x[at + 1], x[at + 2]]);
        for (e, &b) in self.lids.iter().enumerate() {
            out[b].1 = exp([x[at + 3 + e], 0.0, 0.0]);
        }
        for &(b, r) in &self.eyes {
            out[b].1 = r;
        }
        out
    }

    fn residual(&self, x: &[f64], target: &[V3]) -> Vec<f64> {
        let posed = self.ours.pose(&self.moves(x));
        self.used.iter().flat_map(|&v| sub(posed[v], target[v])).collect()
    }

    /// Gauss-Newton with a hold on every unknown, from rest.
    fn solve(&self, target: &[V3]) -> Vec<f64> {
        let n = self.len();
        let mut x = vec![0.0; n];
        for _ in 0..6 {
            let r0 = self.residual(&x, target);
            let h = 1e-5;
            let cols: Vec<Vec<f64>> = (0..n)
                .map(|j| {
                    let mut xj = x.clone();
                    xj[j] += h;
                    self.residual(&xj, target).iter().zip(&r0).map(|(a, b)| (a - b) / h).collect()
                })
                .collect();
            let mut a = vec![vec![0.0; n]; n];
            let mut g = vec![0.0; n];
            for i in 0..n {
                for j in i..n {
                    let s: f64 = cols[i].iter().zip(&cols[j]).map(|(p, q)| p * q).sum();
                    a[i][j] = s;
                    a[j][i] = s;
                }
                g[i] = -cols[i].iter().zip(&r0).map(|(p, q)| p * q).sum::<f64>();
            }
            for i in 0..n {
                let hold = HOLD * a[i][i] + 1e-12;
                a[i][i] += hold;
                g[i] -= hold * x[i];
            }
            let step = solve_spd(a, g);
            let size: f64 = step.iter().map(|s| s * s).sum::<f64>().sqrt();
            x.iter_mut().zip(&step).for_each(|(xi, s)| *xi += s);
            if size < 1e-7 {
                break;
            }
        }
        x
    }

    /// How much of the target's move the posed skin makes, along the target's move, over the vertices the target moves at least half
    /// as far as its furthest: 1 when the skin reaches it, 0 when it stays at rest.
    fn reach(&self, x: &[f64], target: &[V3]) -> f64 {
        let posed = self.ours.pose(&self.moves(x));
        let moves: Vec<(V3, V3)> = self.used.iter().map(|&v| (sub(target[v], self.ours.skin[v]), sub(posed[v], self.ours.skin[v]))).collect();
        let far = moves.iter().map(|(t, _)| dot(*t, *t)).fold(0.0, f64::max);
        let (mut along, mut whole) = (0.0, 0.0);
        for (t, p) in moves.iter().filter(|(t, _)| dot(*t, *t) >= far / 4.0) {
            along += dot(*t, *p);
            whole += dot(*t, *t);
        }
        if whole > 0.0 { along / whole } else { 0.0 }
    }

    /// The root mean square distance, in mm, between the posed skin and the target over the compared vertices.
    fn error(&self, x: &[f64], target: &[V3]) -> f64 {
        let r = self.residual(x, target);
        (r.iter().map(|v| v * v).sum::<f64>() / self.used.len() as f64).sqrt() * 1000.0
    }
}

fn solve_spd(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    for i in 0..n {
        let p = a[i][i];
        for j in i + 1..n {
            let f = a[j][i] / p;
            for k in i..n {
                a[j][k] -= f * a[i][k];
            }
            b[j] -= f * b[i];
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        x[i] = (b[i] - (i + 1..n).map(|k| a[i][k] * x[k]).sum::<f64>()) / a[i][i];
    }
    x
}

/// MakeHuman's units that move the brows, which the brow bones' weights are solved against.
const BROW_UNITS: [&str; 7] =
    ["LeftBrowDown", "RightBrowDown", "LeftOuterBrowUp", "RightOuterBrowUp", "LeftInnerBrowUp", "RightInnerBrowUp", "NoseWrinkler"];
const BROWS: [&str; 3] = ["f_lbrw_g", "f_mdbrw_g", "f_rbrw_g"];
/// How many times the solved shares are smoothed along the mesh, each time halfway toward their neighbours' mean.
const SMOOTHING: usize = 3;

/// The brow bones' shares of the drawn vertices above the eyes' centres, solved against MakeHuman's brow units. In turn, the bones'
/// moves are fitted for each unit with the shares so far, then each vertex's shares are those that best follow every unit with
/// those moves, none below 0 and together at most 1, the vertex's other bones keeping the rest.
fn solve_brow_weights(mh: &MakeHuman, ours: &mut Ours, rest: &[V3], used: &[usize]) -> head_live::FaceWeights {
    let brows: Vec<usize> = BROWS.iter().map(|n| ours.bone(n)).collect();
    let still = ours.bone("head_g");
    let eye_z = EYES.iter().map(|n| ours.places[ours.bone(n)][2]).sum::<f64>() / 2.0;
    let targets: Vec<Vec<V3>> = BROW_UNITS.iter().map(|u| ours.target(rest, &mh.pose(&mh.units[mh.unit(u)].1))).collect();
    let region: Vec<usize> = (0..ours.drawn)
        .filter(|&d| {
            let on_brow = (0..4).any(|k| ours.weights[d][k] > 0.0 && brows.contains(&usize::from(ours.joints[d][k])));
            let moved = targets.iter().any(|t| dot(sub(t[d], ours.skin[d]), sub(t[d], ours.skin[d])) > 0.2e-3 * 0.2e-3);
            (on_brow || moved) && ours.skin[d][2] > eye_z
        })
        .collect();
    eprintln!("solving the brow weights of {} drawn vertices", region.len());
    let mut shares: Vec<[f64; 3]> = vec![[0.0; 3]; region.len()];
    let original: BTreeMap<usize, ([u16; 4], [f32; 4])> = region.iter().map(|&d| (d, (ours.joints[d], ours.weights[d]))).collect();
    for round in 0..5 {
        let mats: Vec<Vec<(M3, V3)>> = targets
            .iter()
            .map(|target| {
                let fit = Fit {
                    ours,
                    moved: MOVED.iter().map(|n| ours.bone(n)).collect(),
                    jaw: ours.bone(JAW),
                    lids: LIDS.map(|n| ours.bone(n)),
                    eyes: EYES.map(|n| (ours.bone(n), I3)),
                    used: used.to_vec(),
                };
                let x = fit.solve(target);
                if round == 4 {
                    eprintln!("  reach {:.2}", fit.reach(&x, target));
                }
                ours.mats(&fit.moves(&x))
            })
            .collect();
        if round == 4 {
            break;
        }
        for (i, &d) in region.iter().enumerate() {
            let v = ours.skin[d];
            let others: Vec<(usize, f64)> = (0..4)
                .filter(|&k| ours.weights[d][k] > 0.0 && !brows.contains(&usize::from(ours.joints[d][k])))
                .map(|k| (usize::from(ours.joints[d][k]), f64::from(ours.weights[d][k])))
                .collect();
            let total: f64 = others.iter().map(|o| o.1).sum();
            let others = if total > 0.0 { others.iter().map(|&(b, w)| (b, w / total)).collect() } else { vec![(still, 1.0)] };
            let (mut a, mut g) = ([[0.0; 3]; 3], [0.0; 3]);
            for (m, target) in mats.iter().zip(&targets) {
                let at = |b: usize| add(apply(&m[b].0, v), m[b].1);
                let rest_of = others.iter().fold([0.0; 3], |acc, &(b, w)| add(acc, scale(at(b), w)));
                let c: Vec<V3> = brows.iter().map(|&b| sub(at(b), rest_of)).collect();
                let r = sub(target[d], rest_of);
                for p in 0..3 {
                    for q in 0..3 {
                        a[p][q] += dot(c[p], c[q]);
                    }
                    g[p] += dot(c[p], r);
                }
            }
            let hold = 1e-3 * (a[0][0] + a[1][1] + a[2][2]) / 3.0 + 1e-14;
            let s = &mut shares[i];
            for _ in 0..200 {
                for p in 0..3 {
                    let others_sum: f64 = (0..3).filter(|&q| q != p).map(|q| s[q]).sum();
                    let off: f64 = (0..3).filter(|&q| q != p).map(|q| a[p][q] * s[q]).sum();
                    s[p] = ((g[p] - off) / (a[p][p] + hold)).clamp(0.0, (1.0 - others_sum).max(0.0));
                }
            }
        }
        // each share smoothed toward its neighbours' along the mesh's edges, those outside the region counting as none
        let place: BTreeMap<usize, usize> = region.iter().enumerate().map(|(i, &d)| (d, i)).collect();
        for _ in 0..SMOOTHING {
            let mut sum = vec![([0.0; 3], 0.0); region.len()];
            for &[a, b] in &ours.edges {
                for (from, to) in [(a as usize, b as usize), (b as usize, a as usize)] {
                    if let Some(&i) = place.get(&to) {
                        let s = place.get(&from).map_or([0.0; 3], |&j| shares[j]);
                        sum[i].0 = add(sum[i].0, s);
                        sum[i].1 += 1.0;
                    }
                }
            }
            for (s, (total, n)) in shares.iter_mut().zip(sum) {
                if n > 0.0 {
                    *s = add(scale(*s, 0.5), scale(total, 0.5 / n));
                }
            }
        }
        let bones: Vec<u16> = brows.iter().map(|&b| b as u16).collect();
        for (&d, s) in region.iter().zip(&shares) {
            let (j, w) = head_live::FaceWeights::apply(original[&d], &bones, &s.map(|x| x as f32));
            ours.joints[d] = j;
            ours.weights[d] = w;
        }
        ours.midpoints();
    }
    head_live::FaceWeights {
        about: "The brow bones' shares, solved by expression_fit against MakeHuman's CC0 brow pose units (MakeHuman Community 1.2.0). \
                This file is CC0."
            .into(),
        drawn: ours.drawn,
        bones: BROWS.iter().map(|b| (*b).to_string()).collect(),
        shares: region.iter().zip(&shares).map(|(&d, s)| (d as u32, s.map(|x| (x * 1e4).round() as f32 / 1e4).to_vec())).collect(),
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let weights_out = match args.first().map(String::as_str) {
        Some("--weights") => {
            args.remove(0);
            Some(PathBuf::from(args.remove(0)))
        }
        _ => None,
    };
    let (data, out) = (PathBuf::from(&args[0]), PathBuf::from(&args[1]));
    let report = args.get(2).map(PathBuf::from);
    let mh = MakeHuman::read(&data);
    let mut ours = Ours::read(&mh, weights_out.is_some());
    let rest = mh.pose(&vec![I3; mh.bones.len()]);

    // MakeHuman's eye turns, in the head model's axes, go to the eyeball nearest each eye bone
    let axes = ours.axes;
    let det = axes[0][0] * (axes[1][1] * axes[2][2] - axes[1][2] * axes[2][1]) - axes[0][1] * (axes[1][0] * axes[2][2] - axes[1][2] * axes[2][0])
        + axes[0][2] * (axes[1][0] * axes[2][1] - axes[1][1] * axes[2][0]);
    let unit_axes: M3 = axes.map(|row| row.map(|x| x / det.abs().cbrt()));
    let eye_of = |mh_eye: &str| -> (usize, usize) {
        let b = mh.bones.iter().position(|x| x.0 == mh_eye).unwrap();
        let at = apply(&axes, mh.bones[b].2);
        let ours_eye = EYES
            .iter()
            .map(|n| ours.bone(n))
            .min_by(|&p, &q| {
                let d = |e: usize| dot(sub(ours.places[e], at), sub(ours.places[e], at));
                d(p).total_cmp(&d(q))
            })
            .unwrap();
        (b, ours_eye)
    };
    let eyes = MH_EYES.map(eye_of);
    let eye_turn = |turns: &[M3], (mh_b, _): (usize, usize)| -> M3 {
        // the eye bone's turn in the world, its parents' turns included
        let mut chain = Vec::new();
        let mut at = Some(mh_b);
        while let Some(b) = at {
            chain.push(b);
            at = mh.bones[b].1;
        }
        let world = chain.iter().rev().fold(I3, |acc, &b| mul(&acc, &turns[b]));
        mul(&mul(&unit_axes, &world), &transpose(&unit_axes))
    };

    // the compared vertices: those that hang from a face bone or that MakeHuman's units move
    let face: Vec<usize> = MOVED.iter().chain([&JAW]).chain(LIDS.iter()).map(|n| ours.bone(n)).collect();
    let all_units: Vec<(usize, f64)> = (1..mh.units.len()).map(|u| (u, 1.0)).collect();
    let moved_by_mh: Vec<bool> = {
        let mut any = vec![false; mh.verts.len()];
        for &(u, _) in &all_units {
            for (v, p) in mh.pose(&mh.units[u].1).iter().enumerate() {
                if dot(sub(*p, rest[v]), sub(*p, rest[v])) > 1e-8 {
                    any[v] = true;
                }
            }
        }
        any
    };
    let used: Vec<usize> = (0..ours.skin.len())
        .filter(|&v| {
            let (j, w) = (ours.joints[v], ours.weights[v]);
            (0..4).any(|k| w[k] > 0.0 && face.contains(&usize::from(j[k]))) || moved_by_mh[ours.source[v].0] || moved_by_mh[ours.source[v].1]
        })
        .collect();
    eprintln!("{} of {} drawn vertices are compared", used.len(), ours.skin.len());
    if let Some(path) = weights_out {
        let solved = solve_brow_weights(&mh, &mut ours, &rest, &used);
        std::fs::write(&path, serde_json::to_string(&solved).unwrap() + "\n").expect("face weights");
        return;
    }
    let ours = ours;

    let fit_for = |turns: &[M3]| -> (Vec<f64>, Fit<'_>, Vec<V3>) {
        let fit = Fit {
            ours: &ours,
            moved: MOVED.iter().map(|n| ours.bone(n)).collect(),
            jaw: ours.bone(JAW),
            lids: LIDS.map(|n| ours.bone(n)),
            eyes: eyes.map(|e| (e.1, eye_turn(turns, e))),
            used: used.clone(),
        };
        let target = ours.target(&rest, &mh.pose(turns));
        let x = fit.solve(&target);
        (x, fit, target)
    };

    let mut units = Vec::new();
    let mut unit_report = serde_json::Map::new();
    for u in 1..mh.units.len() {
        let (name, turns) = (&mh.units[u].0, &mh.units[u].1);
        let (x, fit, target) = fit_for(turns);
        let still = fit.error(&vec![0.0; fit.len()], &target);
        let after = fit.error(&x, &target);
        unit_report.insert(name.clone(), json!({ "mm_before": still, "mm_after": after, "reach": fit.reach(&x, &target) }));
        let moves = fit.moves(&x);
        let kept: Vec<Move> = moves
            .iter()
            .enumerate()
            .filter(|(_, (t, r))| dot(*t, *t) > 1e-12 || (r[0][0] + r[1][1] + r[2][2]) < 3.0 - 1e-9)
            .map(|(b, (t, r))| Move {
                bone: ours.names[b].clone(),
                offset: scale(*t, 1.0 / ours.key_scale).map(|x| x as f32),
                turn: quat_of(r).map(|x| x as f32),
            })
            .collect();
        units.push(Unit { name: name.clone(), moves: kept });
    }

    let expressions: Vec<Expression> = SLOTS
        .iter()
        .enumerate()
        .map(|(id, (name, preset))| {
            let weights = &mh.presets[*preset];
            Expression {
                id: id as u8,
                name: (*name).to_string(),
                source: (*preset).to_string(),
                units: weights.iter().map(|(u, w)| (u.clone(), *w as f32)).collect(),
            }
        })
        .collect();
    let shipped = Expressions {
        about: "Facial expressions for our head, made from MakeHuman's face pose units and expression presets (MakeHuman Community \
                1.2.0, files.makehumancommunity.org/releases/makehuman-community-1.2.0-macos.zip, data/poseunits and \
                data/expressions, all marked CC0) by crates/character_customisation/head/head_live/src/bin/expression_fit.rs. \
                This file is CC0 too."
            .into(),
        units,
        expressions,
    };
    std::fs::write(&out, serde_json::to_string_pretty(&shipped).unwrap() + "\n").expect("out.json");

    if let Some(report) = report {
        std::fs::create_dir_all(&report).unwrap();
        let mut expr_report = serde_json::Map::new();
        for e in &shipped.expressions {
            let weights: Vec<(usize, f64)> = e.units.iter().map(|(u, w)| (mh.unit(u), f64::from(*w))).collect();
            let turns = mh.blend(&weights);
            let (x, fit, target) = fit_for(&turns);
            let still = fit.error(&vec![0.0; fit.len()], &target);
            let whole = fit.error(&x, &target);
            // the expression as the game plays it: the fitted units mixed
            let pose = shipped.pose(e.id, 1.0);
            let mut mixed = vec![([0.0; 3], I3); ours.names.len()];
            for (bone, offset, turn) in pose {
                let b = ours.bone(&bone);
                mixed[b] = (scale(offset.map(f64::from), ours.key_scale), matrix_of(turn.map(f64::from)));
            }
            let posed = ours.pose(&mixed);
            let mix = (fit.used.iter().map(|&v| dot(sub(posed[v], target[v]), sub(posed[v], target[v]))).sum::<f64>() / fit.used.len() as f64)
                .sqrt()
                * 1000.0;
            let whole_posed = ours.pose(&fit.moves(&x));
            let apart = (fit.used.iter().map(|&v| dot(sub(posed[v], whole_posed[v]), sub(posed[v], whole_posed[v]))).sum::<f64>()
                / fit.used.len() as f64)
                .sqrt()
                * 1000.0;
            expr_report.insert(
                e.source.clone(),
                json!({ "slot": e.id + 1, "mm_before": still, "mm_fitted_whole": whole, "mm_units_mixed": mix, "mm_mix_from_whole": apart }),
            );
        }
        let text = serde_json::to_string_pretty(&json!({ "units": unit_report, "expressions": expr_report })).unwrap();
        std::fs::write(report.join("fit.json"), text).unwrap();
    }
}
