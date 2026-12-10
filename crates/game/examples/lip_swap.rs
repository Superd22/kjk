//! A test that puts the mouth of KOTOR's Bastila on our head one ingredient at a time, to see which of her lips' shape, paint and
//! skin weights makes them look as they do (https://github.com/Superd22/kjk/issues/59). Nothing here ships.
//!
//! `lip_swap prepare <out folder>` writes:
//! - `positions.bin`, our head's vertices lying on Bastila's own head (her free fit, `mhonly/kfit/mh0` under
//!   `~/.claude/tools/likeness-fit-data` or `$LIKENESS_DATA`, moved onto her skin), in viewer 2's frame, with `mouth.bin` and
//!   `whole.bin`, the share of each vertex a test takes of them: the mouth alone, or the whole head (`KJK_HEAD_POSITIONS`);
//! - `face_weights.json`, which hangs our mouth as Bastila's skin hangs: each of our vertices takes the bones and weights of the
//!   point of her skin nearest it on the same lip, so that it moves as her skin moves there. It goes in a copy of the head's data
//!   folder (`KJK_DESIGNER_HEAD`).
//!
//! `lip_swap paint <our paint.png> <Bastila's texture> <out.png>` writes our paint with Bastila's own texture over the lips, her
//! colours scaled so that her skin round the lips has the colour of ours. Run it with
//! `KJK_HEAD_POSITIONS=<out>/positions.bin,<out>/whole.bin`, so that the head it builds lies on hers.

use std::path::{Path, PathBuf};

use head_live::makehuman::{V3, add, apply, dot, matrix_of, scale, sub};
use vfs::resolver::{Resolver, TextureQuality};
use vfs::{DirIndex, Game};

const HEAD: &str = "p_bastilah";
const JAW: &str = "f_jaw_g";
/// How far from the line between the mouth corners the swapped shape is whole, and where it is gone, in metres.
const SHAPE: (f64, f64) = (0.014, 0.026);
/// The same for the swapped paint.
const PAINT: (f64, f64) = (0.011, 0.017);
const SIZE: usize = 2048;

fn smooth(lo: f64, hi: f64, x: f64) -> f64 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn length(v: V3) -> f64 {
    dot(v, v).sqrt()
}

fn data() -> PathBuf {
    std::env::var("LIKENESS_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").expect("HOME")).join(".claude/tools/likeness-fit-data"))
}

/// `fit` moved, turned and scaled onto `skin` by iterative closest points (`expression_solve`'s `align`).
fn align(mut fit: Vec<V3>, skin: &[V3]) -> Vec<V3> {
    for _ in 0..12 {
        let mut pairs: Vec<(V3, V3, f64)> = fit.iter().step_by(4).map(|p| {
            let (n, d) = nearest(skin, *p, |_| true);
            (*p, skin[n], d)
        }).collect();
        pairs.sort_by(|a, b| a.2.total_cmp(&b.2));
        pairs.truncate(pairs.len() * 4 / 5);
        let n = pairs.len() as f64;
        let ca = scale(pairs.iter().fold([0.0; 3], |c, p| add(c, p.0)), 1.0 / n);
        let cb = scale(pairs.iter().fold([0.0; 3], |c, p| add(c, p.1)), 1.0 / n);
        let mut m = [[0.0; 3]; 3];
        let (mut sa, mut sb) = (0.0, 0.0);
        for (a, b, _) in &pairs {
            let (a, b) = (sub(*a, ca), sub(*b, cb));
            for i in 0..3 {
                for j in 0..3 {
                    m[i][j] += a[i] * b[j];
                }
            }
            sa += dot(a, a);
            sb += dot(b, b);
        }
        let k = [
            [m[0][0] + m[1][1] + m[2][2], m[1][2] - m[2][1], m[2][0] - m[0][2], m[0][1] - m[1][0]],
            [m[1][2] - m[2][1], m[0][0] - m[1][1] - m[2][2], m[0][1] + m[1][0], m[2][0] + m[0][2]],
            [m[2][0] - m[0][2], m[0][1] + m[1][0], -m[0][0] + m[1][1] - m[2][2], m[1][2] + m[2][1]],
            [m[0][1] - m[1][0], m[2][0] + m[0][2], m[1][2] + m[2][1], -m[0][0] - m[1][1] + m[2][2]],
        ];
        let shift = k.iter().map(|r| r.iter().map(|x| x.abs()).sum::<f64>()).fold(0.0, f64::max);
        let mut q = [1.0, 0.0, 0.0, 0.0];
        for _ in 0..200 {
            let mut nq = [0.0; 4];
            for i in 0..4 {
                nq[i] = (0..4).map(|j| k[i][j] * q[j]).sum::<f64>() + shift * q[i];
            }
            let l = nq.iter().map(|x| x * x).sum::<f64>().sqrt();
            q = nq.map(|x| x / l);
        }
        let r = matrix_of([q[1], q[2], q[3], q[0]]);
        let sc = (sb / sa).sqrt();
        let t = sub(cb, scale(apply(&r, ca), sc));
        fit = fit.iter().map(|p| add(scale(apply(&r, *p), sc), t)).collect();
    }
    fit
}

/// The vertex of `skin` nearest `p` among those `keep` keeps, and its distance.
fn nearest(skin: &[V3], p: V3, keep: impl Fn(usize) -> bool) -> (usize, f64) {
    skin.iter()
        .enumerate()
        .filter(|(i, _)| keep(*i))
        .map(|(i, q)| (i, length(sub(*q, p))))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .expect("a vertex")
}

/// The point of triangle `t` nearest `p`, as its shares of the triangle's corners.
fn closest(p: V3, t: [V3; 3]) -> [f64; 3] {
    let (ab, ac, ap) = (sub(t[1], t[0]), sub(t[2], t[0]), sub(p, t[0]));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return [1.0, 0.0, 0.0];
    }
    let bp = sub(p, t[1]);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return [0.0, 1.0, 0.0];
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return [1.0 - v, v, 0.0];
    }
    let cp = sub(p, t[2]);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return [0.0, 0.0, 1.0];
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return [1.0 - w, 0.0, w];
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return [0.0, 1.0 - w, w];
    }
    let den = 1.0 / (va + vb + vc);
    [1.0 - vb * den - vc * den, vb * den, vc * den]
}

/// Bastila's face as KOTOR 1 has it: her skin's vertices in her head model's space, their texture places, triangles, bones and
/// weights, and her bones' names and parents.
struct Hers {
    skin: Vec<V3>,
    uv: Vec<[f32; 2]>,
    triangles: Vec<[usize; 3]>,
    joints: Vec<[usize; 4]>,
    weights: Vec<[f64; 4]>,
    bones: Vec<String>,
    parents: Vec<Option<usize>>,
}

impl Hers {
    fn read() -> (Hers, Resolver) {
        let discovery = vfs::discover(|var| std::env::var(var).ok());
        let install = discovery.get(Game::Kotor1).expect("KOTOR 1's install");
        let index = DirIndex::of_install(install).expect("index");
        let resolver = Resolver::base(Game::Kotor1, &index, TextureQuality::Low).expect("resolver");
        let model = kjk_game::viewer::model(&resolver, HEAD).expect("model").expect("Bastila's head");
        let mut hers = Hers {
            skin: Vec::new(),
            uv: Vec::new(),
            triangles: Vec::new(),
            joints: Vec::new(),
            weights: Vec::new(),
            bones: model.nodes.iter().map(|n| n.name.to_ascii_lowercase()).collect(),
            parents: model.nodes.iter().map(|n| n.parent).collect(),
        };
        for mesh in model.meshes.iter().filter(|m| m.skin.is_some() && m.positions.len() > 200) {
            let s = mesh.skin.as_ref().unwrap();
            let m = &model.nodes[mesh.node].world;
            let first = hers.skin.len();
            eprintln!("her mesh on {} has {} vertices and wears {:?}", model.nodes[mesh.node].name, mesh.positions.len(), mesh.texture);
            for (i, p) in mesh.positions.iter().enumerate() {
                hers.skin.push([0, 1, 2].map(|r| (0..3).map(|c| f64::from(m[r][c]) * f64::from(p[c])).sum::<f64>() + f64::from(m[r][3])));
                hers.uv.push(mesh.uv1.get(i).copied().unwrap_or([0.0; 2]));
                hers.joints.push(s.vertex_joints[i].map(|j| s.joints.get(usize::from(j)).copied().unwrap_or(0)));
                hers.weights.push(s.vertex_weights[i].map(f64::from));
            }
            hers.triangles.extend(mesh.indices.as_chunks::<3>().0.iter().map(|t| t.map(|i| first + i as usize)));
        }
        (hers, resolver)
    }

    /// Each vertex's share of the jaw and the bones it carries.
    fn jaw(&self) -> Vec<f64> {
        jaw_shares(&self.joints, &self.weights, &self.bones, &self.parents)
    }
}

fn jaw_shares(joints: &[[usize; 4]], weights: &[[f64; 4]], bones: &[String], parents: &[Option<usize>]) -> Vec<f64> {
    let carried: Vec<bool> = (0..bones.len())
        .map(|b| {
            let mut at = Some(b);
            while let Some(i) = at {
                if bones[i].eq_ignore_ascii_case(JAW) {
                    return true;
                }
                at = parents[i];
            }
            false
        })
        .collect();
    joints.iter().zip(weights).map(|(j, w)| (0..4).filter(|&k| carried[j[k]]).map(|k| w[k]).sum()).collect()
}

/// The rig's lists of our mouth's drawn vertices (`rig_lips.json`).
struct Lips {
    upper: Vec<usize>,
    lower: Vec<usize>,
    inside: Vec<usize>,
    corners: [usize; 2],
}

impl Lips {
    fn read(folder: &Path) -> Lips {
        let json: serde_json::Value = serde_json::from_slice(&std::fs::read(folder.join("rig_lips.json")).expect("rig_lips.json")).expect("json");
        let list = |names: &[&str]| -> Vec<usize> {
            names.iter().flat_map(|n| json[*n].as_array().expect("a list").iter().map(|v| v.as_u64().unwrap() as usize)).collect()
        };
        let corners = list(&["corners"]);
        Lips { upper: list(&["openUpper", "upperEdge"]), lower: list(&["openLower", "lowerEdge"]), inside: list(&["inside"]), corners: [corners[0], corners[1]] }
    }
}

/// How far each head vertex of `world` (viewer 2's frame) is from the line between the mouth corners. A vertex inside the mouth is
/// measured as seen from the front, so that the mouth's bag goes with the lips in front of it.
fn from_mouth(kit: &head_live::Kit, world: &[[f64; 3]], lips: &Lips) -> Vec<f64> {
    let [a, b] = lips.corners.map(|d| world[kit.viewer_map[d] as usize]);
    let mut flat = vec![false; world.len()];
    for &d in &lips.inside {
        flat[kit.viewer_map[d] as usize] = true;
    }
    world
        .iter()
        .zip(&flat)
        .map(|(p, &flat)| {
            let squash = |v: V3| if flat { [v[0], v[1], 0.0] } else { v };
            let (ab, ap) = (squash(sub(b, a)), squash(sub(*p, a)));
            let t = (dot(ap, ab) / dot(ab, ab)).clamp(0.0, 1.0);
            length(sub(ap, scale(ab, t)))
        })
        .collect()
}

fn floats(path: &Path, values: impl Iterator<Item = f32>) {
    std::fs::write(path, values.flat_map(f32::to_le_bytes).collect::<Vec<u8>>()).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

/// How far `p` is from her skin.
fn gap(hers: &Hers, p: V3) -> f64 {
    hers.triangles
        .iter()
        .map(|t| {
            let corners = t.map(|i| hers.skin[i]);
            let c = closest(p, corners);
            length(sub((0..3).fold([0.0; 3], |q, k| add(q, scale(corners[k], c[k]))), p))
        })
        .fold(f64::MAX, f64::min)
}

/// Her free fit in her head model's space, as it is or moved onto her skin (`align`), whichever leaves the vertices `judged` nearer
/// her skin.
fn fit_on(kit: &head_live::Kit, hers: &Hers, judged: &[usize]) -> Vec<V3> {
    let bytes = std::fs::read(data().join("mhonly/kfit/mh0").join(format!("{HEAD}.bin"))).expect("Bastila's free fit");
    let fit: Vec<V3> = bytes.as_chunks::<12>().0.iter().map(|c| kit.point([0, 1, 2].map(|k| f64::from(f32::from_le_bytes(c[4 * k..4 * k + 4].try_into().unwrap())))).map(f64::from)).collect();
    let moved = align(fit.clone(), &hers.skin);
    let median = |fit: &[V3]| {
        let mut gaps: Vec<f64> = judged.iter().map(|&v| gap(hers, fit[v])).collect();
        gaps.sort_by(f64::total_cmp);
        (gaps[gaps.len() / 2] * 1000.0, gaps[gaps.len() * 95 / 100] * 1000.0)
    };
    let (as_is, onto) = (median(&fit), median(&moved));
    eprintln!("round the mouth her free fit stands {:.2} mm from her skin at the median ({:.2} at the 95th percentile) as it is, and {:.2} mm ({:.2}) moved onto her skin", as_is.0, as_is.1, onto.0, onto.1);
    if as_is.0 <= onto.0 { fit } else { moved }
}

fn prepare(out: &Path) {
    let folder = ui::catalogue::designer_head();
    let kit = head_live::Kit::read(&folder).unwrap_or_else(|e| panic!("{e}"));
    let lips = Lips::read(&folder);
    let (hers, resolver) = Hers::read();
    if let Some(table) = resolver.two_da("appearance") {
        for row in 0..table.row_labels.len() {
            let label = table.text(row, "label").unwrap_or_default();
            if label.to_ascii_lowercase().contains("bastila") {
                eprintln!("appearance.2da row {row} is {label}, head {:?}", table.text(row, "normalhead"));
            }
        }
    }
    let world = kit.world(&kit.meta.values());
    let far = from_mouth(&kit, &world, &lips);
    let mut outside = vec![true; world.len()];
    lips.inside.iter().for_each(|&d| outside[kit.viewer_map[d] as usize] = false);
    let judged: Vec<usize> = (0..world.len()).filter(|&v| outside[v] && far[v] < SHAPE.0).collect();
    let fit = fit_on(&kit, &hers, &judged);

    // back to viewer 2's frame
    let m = kit.to_kotor.map(f64::from);
    let a = [[m[0], m[1], m[2]], [m[4], m[5], m[6]], [m[8], m[9], m[10]]];
    let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1]) - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0]) + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
    let inv = [
        [(a[1][1] * a[2][2] - a[1][2] * a[2][1]) / det, (a[0][2] * a[2][1] - a[0][1] * a[2][2]) / det, (a[0][1] * a[1][2] - a[0][2] * a[1][1]) / det],
        [(a[1][2] * a[2][0] - a[1][0] * a[2][2]) / det, (a[0][0] * a[2][2] - a[0][2] * a[2][0]) / det, (a[0][2] * a[1][0] - a[0][0] * a[1][2]) / det],
        [(a[1][0] * a[2][1] - a[1][1] * a[2][0]) / det, (a[0][1] * a[2][0] - a[0][0] * a[2][1]) / det, (a[0][0] * a[1][1] - a[0][1] * a[1][0]) / det],
    ];
    let back: Vec<V3> = fit.iter().map(|p| apply(&inv, sub(*p, [m[3], m[7], m[11]]))).collect();
    let mut moved: Vec<f64> = world.iter().zip(&back).map(|(p, q)| length(sub(*p, *q))).collect();
    let share: Vec<f64> = far.iter().map(|&d| 1.0 - smooth(SHAPE.0, SHAPE.1, d)).collect();
    let in_mouth: Vec<f64> = moved.iter().zip(&share).filter(|(_, s)| **s > 0.99).map(|(d, _)| *d).collect();
    eprintln!("the mouth takes {} of {} vertices whole, which move {:.1} mm on average", in_mouth.len(), world.len(), 1000.0 * in_mouth.iter().sum::<f64>() / in_mouth.len() as f64);
    moved.sort_by(f64::total_cmp);
    eprintln!("over the whole head her fit stands {:.1} mm from ours at the median", 1000.0 * moved[moved.len() / 2]);
    std::fs::create_dir_all(out).expect("out folder");
    floats(&out.join("positions.bin"), back.iter().flatten().map(|x| *x as f32));
    floats(&out.join("mouth.bin"), share.iter().map(|x| *x as f32));
    floats(&out.join("whole.bin"), share.iter().map(|_| 1.0));

    // the weights
    let rig = head_live::rig::FaceRig::read(&folder, &kit).unwrap_or_else(|e| panic!("{e}"));
    let built = kit.build_rigged(&kit.meta.values(), &rig);
    let n = kit.viewer_map.len();
    let joints: Vec<[usize; 4]> = built.joints.iter().map(|j| j.map(usize::from)).collect();
    let weights: Vec<[f64; 4]> = built.weights.iter().map(|w| w.map(f64::from)).collect();
    let parents: Vec<Option<usize>> = kit.meta.bone_parents.iter().map(|&p| usize::try_from(p).ok()).collect();
    let ours_jaw = jaw_shares(&joints, &weights, &kit.meta.bones, &parents);
    // which lip each of our vertices belongs to: the rig's lists near the opening, the nearer of them inside the mouth, and elsewhere
    // whether the vertex hangs mostly from the jaw
    let mut lower: Vec<bool> = ours_jaw[..n].iter().map(|&j| j > 0.5).collect();
    let at = |d: usize| world[kit.viewer_map[d] as usize];
    for &d in &lips.inside {
        let up = lips.upper.iter().map(|&u| length(sub(at(u), at(d)))).fold(f64::MAX, f64::min);
        let low = lips.lower.iter().map(|&u| length(sub(at(u), at(d)))).fold(f64::MAX, f64::min);
        lower[d] = low < up;
    }
    lips.upper.iter().for_each(|&d| lower[d] = false);
    lips.lower.iter().for_each(|&d| lower[d] = true);
    let her_jaw = hers.jaw();
    let bone_of: Vec<usize> = hers
        .bones
        .iter()
        .map(|b| kit.meta.bones.iter().position(|m| m.eq_ignore_ascii_case(b)).unwrap_or_else(|| kit.meta.bones.iter().position(|m| m == "head_g").expect("head_g")))
        .collect();
    let listed: std::collections::BTreeSet<u32> = kit.face_weights.iter().flat_map(|f| f.shares.iter().map(|s| s.0)).collect();
    let mut shares = Vec::new();
    let (mut whole, mut most) = (0, 0.0f64);
    for d in 0..n {
        let v = kit.viewer_map[d] as usize;
        if share[v] <= 0.0 && !listed.contains(&(d as u32)) {
            continue;
        }
        let mut own = vec![0.0; kit.meta.bones.len()];
        for k in 0..4 {
            own[joints[d][k]] += weights[d][k];
        }
        if share[v] > 0.0 {
            // the point of her skin nearest it, on a triangle that has a corner on the same lip, hangs as her skin moves there
            let (mut best, mut on, mut at) = (f64::MAX, [0; 3], [0.0; 3]);
            for t in hers.triangles.iter().filter(|t| t.iter().any(|&i| (her_jaw[i] > 0.5) == lower[d])) {
                let corners = t.map(|i| hers.skin[i]);
                let c = closest(fit[v], corners);
                let gap = length(sub((0..3).fold([0.0; 3], |q, k| add(q, scale(corners[k], c[k]))), fit[v]));
                if gap < best {
                    (best, on, at) = (gap, *t, c);
                }
            }
            let mut hung = vec![0.0; kit.meta.bones.len()];
            for (k, part) in on.into_iter().zip(at) {
                for slot in 0..4 {
                    hung[bone_of[hers.joints[k][slot]]] += part * hers.weights[k][slot];
                }
            }
            let total: f64 = hung.iter().sum::<f64>().max(1e-9);
            for (o, h) in own.iter_mut().zip(&hung) {
                *o += share[v] * (h / total - *o);
            }
            if share[v] > 0.99 {
                whole += 1;
                most += own.iter().copied().fold(0.0, f64::max);
            }
        }
        shares.push((d as u32, own.iter().map(|x| ((x * 1e4).round() / 1e4) as f32).collect()));
    }
    eprintln!("{whole} vertices hang as hers do, {:.2} on their first bone on average", most / f64::from(whole.max(1)));
    let face = head_live::FaceWeights {
        about: format!("A test: the mouth hung as {HEAD}'s own skin hangs, each vertex as the nearest point of her skin, made by crates/game/examples/lip_swap.rs."),
        drawn: n,
        bones: kit.meta.bones.clone(),
        shares,
    };
    std::fs::write(out.join(head_live::FaceWeights::FILE), serde_json::to_string(&face).unwrap() + "\n").expect("face weights");
}

fn paint(ours: &Path, texture: &Path, out: &Path) {
    let folder = ui::catalogue::designer_head();
    let kit = head_live::Kit::read(&folder).unwrap_or_else(|e| panic!("{e}"));
    let lips = Lips::read(&folder);
    let (hers, _) = Hers::read();
    let values = kit.meta.values();
    let built = kit.build(&values);
    let n = kit.viewer_map.len();
    let far = from_mouth(&kit, &built.world, &lips);
    // every skin vertex's share: a midpoint takes the mean of its two ends
    let mut share: Vec<f64> = (0..n).map(|d| 1.0 - smooth(PAINT.0, PAINT.1, far[kit.viewer_map[d] as usize])).collect();
    for e in &kit.edges {
        share.push((share[e[0] as usize] + share[e[1] as usize]) / 2.0);
    }
    let skin: Vec<V3> = built.skin.iter().map(|p| p.map(f64::from)).collect();
    let uv: Vec<[f64; 2]> = kit.skin_uv.as_chunks::<2>().0.iter().map(|u| u.map(f64::from)).collect();
    assert_eq!(skin.len(), uv.len(), "the skin's vertices and their texture places");
    assert_eq!(skin.len(), share.len(), "the skin's vertices and their shares");
    let mut picture = image::open(ours).unwrap_or_else(|e| panic!("{}: {e}", ours.display())).to_rgb8();
    assert_eq!(picture.width() as usize, SIZE, "our paint's size");
    let her = image::open(texture).unwrap_or_else(|e| panic!("{}: {e}", texture.display())).to_rgb8();
    let sample = |uv: [f64; 2]| -> [f64; 3] {
        let x = uv[0].rem_euclid(1.0) * f64::from(her.width()) - 0.5;
        let y = (1.0 - uv[1].rem_euclid(1.0)) * f64::from(her.height()) - 0.5;
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let at = |xx: f64, yy: f64| her.get_pixel((xx.max(0.0) as u32).min(her.width() - 1), (yy.max(0.0) as u32).min(her.height() - 1)).0.map(f64::from);
        let (a, b, c, d) = (at(x0, y0), at(x0 + 1.0, y0), at(x0, y0 + 1.0), at(x0 + 1.0, y0 + 1.0));
        [0, 1, 2].map(|k| (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (c[k] * (1.0 - fx) + d[k] * fx) * fy)
    };
    // her triangles near the mouth, so that each texel only looks at those
    let [ca, cb] = lips.corners.map(|d| skin[d]);
    let middle = scale(add(ca, cb), 0.5);
    let near: Vec<[usize; 3]> = hers.triangles.iter().copied().filter(|t| t.iter().any(|&i| length(sub(hers.skin[i], middle)) < 0.06)).collect();
    eprintln!("{} of her {} triangles lie near the mouth", near.len(), hers.triangles.len());
    let res = SIZE as f64;
    let mut texels: Vec<(u32, u32, f64, [f64; 3])> = Vec::new();
    for t in kit.triangles.as_chunks::<3>().0 {
        let t = t.map(|i| i as usize);
        if t.iter().all(|&i| share[i] <= 0.0) {
            continue;
        }
        let [a, b, c] = t.map(|i| uv[i].map(|x| x * res));
        let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if den.abs() < 1e-12 {
            continue;
        }
        let lo = [a[0].min(b[0]).min(c[0]).floor().max(0.0) as usize, a[1].min(b[1]).min(c[1]).floor().max(0.0) as usize];
        let hi = [(a[0].max(b[0]).max(c[0]).ceil() as usize).min(SIZE), (a[1].max(b[1]).max(c[1]).ceil() as usize).min(SIZE)];
        for py in lo[1]..hi[1] {
            for px in lo[0]..hi[0] {
                let (x, y) = (px as f64 + 0.5, py as f64 + 0.5);
                let w0 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
                let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
                let w = [w0, w1, 1.0 - w0 - w1];
                if w.iter().any(|x| *x < -1e-6) {
                    continue;
                }
                let s: f64 = (0..3).map(|k| w[k] * share[t[k]]).sum();
                if s <= 0.0 {
                    continue;
                }
                let p = (0..3).fold([0.0; 3], |p, k| add(p, scale(skin[t[k]], w[k])));
                let (mut best, mut colour) = (f64::MAX, [0.0; 3]);
                for h in &near {
                    let corners = h.map(|i| hers.skin[i]);
                    let c = closest(p, corners);
                    let q = (0..3).fold([0.0; 3], |q, k| add(q, scale(corners[k], c[k])));
                    let d = length(sub(q, p));
                    if d < best {
                        best = d;
                        colour = sample([0, 1].map(|j| (0..3).map(|k| c[k] * f64::from(hers.uv[h[k]][j])).sum()));
                    }
                }
                texels.push((px as u32, (SIZE - 1 - py) as u32, s, colour));
            }
        }
    }
    // her colours scaled so that her skin round the lips has the colour of ours
    let (mut mine, mut theirs) = ([0.0; 3], [0.0; 3]);
    for &(x, y, s, colour) in texels.iter().filter(|t| t.2 > 0.05 && t.2 < 0.5) {
        let own = picture.get_pixel(x, y).0.map(f64::from);
        for k in 0..3 {
            mine[k] += own[k] * (1.0 - s);
            theirs[k] += colour[k] * (1.0 - s);
        }
    }
    let gain = [0, 1, 2].map(|k| mine[k] / theirs[k].max(1e-9));
    eprintln!("{} texels take her paint, her colours times {:.2} {:.2} {:.2}", texels.len(), gain[0], gain[1], gain[2]);
    for (x, y, s, colour) in texels {
        let own = picture.get_pixel(x, y).0.map(f64::from);
        picture.put_pixel(x, y, image::Rgb([0, 1, 2].map(|k| (own[k] + s * (colour[k] * gain[k] - own[k])).round().clamp(0.0, 255.0) as u8)));
    }
    picture.save(out).unwrap_or_else(|e| panic!("{}: {e}", out.display()));
    // her own texture in our skin's colours, for a graft of her own mouth: turned upside down, as the game reads a kit's pictures
    let mut graft = her.clone();
    for (x, y, pixel) in her.enumerate_pixels() {
        graft.put_pixel(x, her.height() - 1 - y, image::Rgb([0, 1, 2].map(|k| (f64::from(pixel.0[k]) * gain[k]).round().clamp(0.0, 255.0) as u8)));
    }
    let beside = out.with_file_name("graft.png");
    graft.save(&beside).unwrap_or_else(|e| panic!("{}: {e}", beside.display()));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["prepare", out] => prepare(Path::new(out)),
        ["paint", ours, texture, out] => paint(Path::new(ours), Path::new(texture), Path::new(out)),
        _ => eprintln!("lip_swap prepare <out folder> | lip_swap paint <our paint.png> <Bastila's texture> <out.png>"),
    }
}
