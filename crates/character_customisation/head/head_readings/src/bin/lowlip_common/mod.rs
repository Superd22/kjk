//! What readings 120, 121 and 126 share: the head frame, KOTOR's meshes and lips, the middle profile read on a mesh, the lower lip's
//! landmarks and measures, and the small number and JSON helpers the three scripts print and write with.
//!
//! This module is the Rust port of `makehuman_test/face_place.py`, `mouth_lowlip.py` and the parts of `mouth_lib.py` and `lib.py` that
//! `gaps/lowlip_full.py`, `gaps/lowlip_reach.py` and `gaps/female_cues.py` use.

#![allow(dead_code)]

pub mod json_out;
pub mod lip_cuts;
pub mod stats;

use head_readings::io;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

pub use json_out::J;

pub const VC: usize = 4750;
pub const XS: [f64; 5] = [-10.0, -5.0, 0.0, 5.0, 10.0];
pub const XKEYS: [&str; 5] = ["-10.0", "-5.0", "0.0", "5.0", "10.0"];

pub fn data() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME")).join(".claude/tools/likeness-fit-data")
}

pub fn input() -> PathBuf {
    data().join("sliders/input")
}

pub fn web() -> PathBuf {
    data().join("sliders/web")
}

pub fn catalog() -> PathBuf {
    data().join("catalog")
}

/// Reads a JSON file that may hold `NaN`, which Python writes for a missing number and serde_json refuses.
pub fn json_tolerant(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text.replace("NaN", "null"))
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

pub fn heads() -> Vec<String> {
    io::json(&web().join("heads.json"))
        .as_array()
        .expect("heads.json")
        .iter()
        .map(|h| h["name"].as_str().expect("name").to_string())
        .collect()
}

/// Runs `f` on every item on all cores and returns the results in the order of the items.
pub fn par_map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism()
        .map_or(4, |n| n.get())
        .min(items.len().max(1));
    let mut out: Vec<Option<R>> = items.iter().map(|_| None).collect();
    let parts: Vec<Vec<(usize, R)>> = std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= items.len() {
                            break;
                        }
                        mine.push((i, f(&items[i])));
                    }
                    mine
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|w| w.join().expect("worker"))
            .collect()
    });
    for (i, r) in parts.into_iter().flatten() {
        out[i] = Some(r);
    }
    out.into_iter().map(|r| r.expect("result")).collect()
}

pub type V3 = [f64; 3];

/// The head frame of `Frame::head`: millimetres, x out to the head's left, y up, z forward, origin between the eyes.
pub struct Frame {
    pub origin: V3,
    pub axes: [V3; 3],
    pub scale: f64,
}

fn norm(v: V3) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

impl Frame {
    pub fn load() -> Frame {
        let e = io::f64s(&input().join("base_eyes.bin"));
        let (e0, e1) = ([e[0], e[1], e[2]], [e[3], e[4], e[5]]);
        let origin = [
            (e0[0] + e1[0]) / 2.0,
            (e0[1] + e1[1]) / 2.0,
            (e0[2] + e1[2]) / 2.0,
        ];
        let mut x = [e0[0] - e1[0], e0[1] - e1[1], e0[2] - e1[2]];
        let apart = norm(x);
        x = [x[0] / apart, x[1] / apart, x[2] / apart];
        let mut y = [0.0 - x[1] * x[0], 1.0 - x[1] * x[1], 0.0 - x[1] * x[2]];
        let ny = norm(y);
        y = [y[0] / ny, y[1] / ny, y[2] / ny];
        let mut z = [
            x[1] * y[2] - x[2] * y[1],
            x[2] * y[0] - x[0] * y[2],
            x[0] * y[1] - x[1] * y[0],
        ];
        if z[2] < 0.0 {
            z = [-z[0], -z[1], -z[2]];
        }
        Frame {
            origin,
            axes: [x, y, z],
            scale: 63.0 / apart,
        }
    }

    pub fn local(&self, p: V3) -> V3 {
        let d = [
            p[0] - self.origin[0],
            p[1] - self.origin[1],
            p[2] - self.origin[2],
        ];
        let mut q = [0.0; 3];
        for (k, a) in self.axes.iter().enumerate() {
            q[k] = (d[0] * a[0] + d[1] * a[1] + d[2] * a[2]) * self.scale;
        }
        q
    }
}

pub fn triples_f32(path: &Path) -> Vec<V3> {
    io::f32s(path)
        .as_chunks::<3>()
        .0
        .iter()
        .map(|c| [c[0] as f64, c[1] as f64, c[2] as f64])
        .collect()
}

/// A folder of builds' file for one head, in the head frame.
pub fn read_dir(frame: &Frame, dir: &Path, head: &str) -> Vec<V3> {
    triples_f32(&dir.join(format!("{head}.bin")))
        .into_iter()
        .map(|p| frame.local(p))
        .collect()
}

/// KOTOR's head mesh of one head in the head frame, and its triangles.
pub fn kotor_mesh(frame: &Frame, head: &str) -> (Vec<V3>, Vec<[u32; 3]>) {
    let dir = input().join("heads").join(head);
    let v = io::f64s(&dir.join("kotor_v.bin"));
    let f = io::u32s(&dir.join("kotor_f.bin"));
    (
        v.as_chunks::<3>()
            .0
            .iter()
            .map(|c| frame.local(*c))
            .collect(),
        f.as_chunks::<3>().0.to_vec(),
    )
}

/// The triangles of our skin: those whose three vertices are skin.
pub fn skin_triangles() -> Vec<[u32; 3]> {
    let skin = io::u8s(&input().join("skin.bin"));
    io::u32s(&web().join("triangles.bin"))
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|t| t.iter().all(|&i| skin[i as usize] != 0))
        .copied()
        .collect()
}

/// KOTOR's lips of each head, as the middle's x and the line between the lips' height of every column, per side (side 0 is +x).
pub struct Lips {
    pub heads: HashMap<String, [Vec<(f64, f64)>; 2]>,
}

impl Lips {
    pub fn load() -> Lips {
        let all = io::json(&data().join("makehuman_test/mouth/values/lips_kotor.json"));
        let mut heads = HashMap::new();
        for (name, l) in all.as_object().expect("lips") {
            let Some(cols) = l.get("columns").and_then(Value::as_array) else {
                continue;
            };
            let side = |s: usize| -> Vec<(f64, f64)> {
                cols[s]
                    .as_array()
                    .expect("side")
                    .iter()
                    .map(|c| {
                        (
                            c["x"].as_f64().expect("x"),
                            c["line"][1].as_f64().expect("line"),
                        )
                    })
                    .collect()
            };
            heads.insert(name.clone(), [side(0), side(1)]);
        }
        Lips { heads }
    }

    pub fn has(&self, head: &str) -> bool {
        self.heads.contains_key(head)
    }

    /// The height of KOTOR's line between the lips at x: the column nearest to it.
    pub fn line(&self, head: &str, x: f64) -> f64 {
        let cols = &self.heads[head][if x >= 0.0 { 0 } else { 1 }];
        let mut best = 0;
        for (i, c) in cols.iter().enumerate() {
            if (c.0 - x).abs() < (cols[best].0 - x).abs() {
                best = i;
            }
        }
        cols[best].1
    }
}

/// The curve of the opening between the lips on our heads: 43 points, each a weighted sum of three vertices, from the lip paint's anchors.
pub struct Opening {
    rows: Vec<Vec<(usize, f64)>>,
}

pub fn anchors(name: &str) -> Vec<Vec<f64>> {
    let src = include_str!("../../../../head_paint/src/lips.rs");
    let from = src
        .find(&format!("pub const {name}: [Anchor; 43] = ["))
        .unwrap_or_else(|| panic!("{name} not found"));
    let block = &src[from..];
    let block = &block[..block.find("];").expect("block end")];
    let mut dense = Vec::new();
    for part in block.split("vertices: [").skip(1) {
        let (verts, rest) = part.split_once(']').expect("vertices");
        let weights = rest
            .split("weights: [")
            .nth(1)
            .expect("weights")
            .split_once(']')
            .expect("weights end")
            .0;
        let verts: Vec<usize> = verts
            .split(',')
            .map(|s| s.trim().parse().expect("vertex"))
            .collect();
        let weights: Vec<f64> = weights
            .split(',')
            .map(|s| s.trim().parse().expect("weight"))
            .collect();
        let mut row = vec![0.0; VC];
        // numpy's `A[i, v] += w` reads every old value first, so a vertex named twice keeps only the last weight added to its old value
        let new: Vec<f64> = verts
            .iter()
            .zip(&weights)
            .map(|(&v, &w)| row[v] + w)
            .collect();
        for (&v, n) in verts.iter().zip(new) {
            row[v] = n;
        }
        dense.push(row);
    }
    assert_eq!(
        dense.len(),
        43,
        "{name}: {} anchors read, not 43",
        dense.len()
    );
    dense
}

impl Opening {
    pub fn load() -> Opening {
        let (upper, lower) = (anchors("OPENING_UPPER"), anchors("OPENING_LOWER"));
        let rows = upper
            .iter()
            .zip(&lower)
            .map(|(u, l)| {
                (0..VC)
                    .map(|j| (j, 0.5 * (u[j] + l[j])))
                    .filter(|&(_, w)| w != 0.0)
                    .collect()
            })
            .collect();
        Opening { rows }
    }

    pub fn points(&self, p: &[V3]) -> Vec<V3> {
        self.rows
            .iter()
            .map(|row| {
                let mut o = [0.0; 3];
                for &(j, w) in row {
                    for c in 0..3 {
                        o[c] += w * p[j][c];
                    }
                }
                o
            })
            .collect()
    }

    /// The height of our line between the lips at x, read as `mouth_lowlip.oline` reads it, `np.interp` and its quirks included.
    pub fn line(&self, p: &[V3], x: f64) -> f64 {
        let o = self.points(p);
        let (mut xp, mut fp): (Vec<f64>, Vec<f64>) = o.iter().map(|q| (q[0], q[1])).unzip();
        if o[0][0] < o[o.len() - 1][0] {
            xp.reverse();
            fp.reverse();
        }
        stats::np_interp(x, &xp, &fp)
    }
}

pub const YS_LEN: usize = 300;

pub fn ys(i: usize) -> f64 {
    -140.0 + 0.5 * i as f64
}

const BAND: f64 = 2.5;

/// The middle profile of a mesh moved by -x along x: at each height every 0.5 mm from -140 up, the front-most skin over a band 2.5 mm each
/// side of the middle, read on points sampled about 0.3 mm apart over the triangles. A height with no skin reads NaN.
pub fn profile(v: &[V3], f: &[[u32; 3]], x: f64) -> Vec<f64> {
    let mut z = vec![f64::NAN; YS_LEN];
    for t in f {
        let q: [V3; 3] = [0, 1, 2].map(|k| {
            let p = v[t[k] as usize];
            [p[0] - x, p[1], p[2]]
        });
        let (a, b, c) = (q[0], q[1], q[2]);
        let near = a[0].abs().min(b[0].abs()).min(c[0].abs()) < BAND + 10.0
            && a[2].max(b[2]).max(c[2]) > 0.0;
        if !near {
            continue;
        }
        let (ab, ac) = (
            [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
            [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
        );
        let cross = [
            ab[1] * ac[2] - ab[2] * ac[1],
            ab[2] * ac[0] - ab[0] * ac[2],
            ab[0] * ac[1] - ab[1] * ac[0],
        ];
        let area = norm(cross);
        let k = ((area / 2.0).sqrt() / 0.3).ceil() as i64 + 1;
        for ui in 0..=k {
            let u = ui as f64 / k as f64;
            for wi in 0..=(k - ui) {
                let w = wi as f64 / k as f64;
                let px = a[0] + u * ab[0] + w * ac[0];
                let pz = a[2] + u * ab[2] + w * ac[2];
                if !(px.abs() < BAND && pz > 0.0) {
                    continue;
                }
                let py = a[1] + u * ab[1] + w * ac[1];
                let bin = ((py - ys(0)) / 0.5).round_ties_even();
                if bin >= 0.0 && (bin as usize) < YS_LEN {
                    let slot = &mut z[bin as usize];
                    if slot.is_nan() || pz > *slot {
                        *slot = pz;
                    }
                }
            }
        }
    }
    z
}

pub type Pt = [f64; 2];

/// What numpy raises as a ValueError when it takes the extreme of nothing.
#[derive(Debug)]
pub struct Empty;

pub struct Landmarks {
    pub upper_lip: Pt,
    pub line: Pt,
    pub lower_lip: Option<Pt>,
    pub chin_fold: Option<Pt>,
}

fn pick(z: &[f64], lo: f64, hi: f64, largest: bool, edge: bool) -> Option<Pt> {
    let idx: Vec<usize> = (0..YS_LEN)
        .filter(|&i| ys(i) >= lo && ys(i) <= hi && !z[i].is_nan())
        .collect();
    if idx.is_empty() {
        return None;
    }
    let mut k = 0;
    for (n, &i) in idx.iter().enumerate() {
        let better = if largest {
            z[i] > z[idx[k]]
        } else {
            z[i] < z[idx[k]]
        };
        if better {
            k = n;
        }
    }
    if !edge && (k == 0 || k == idx.len() - 1) {
        return None;
    }
    Some([ys(idx[k]), z[idx[k]]])
}

/// The point deepest behind the chord from a to b, between them in height.
fn deepest(z: &[f64], a: Pt, b: Pt) -> Option<Pt> {
    let (lo, hi) = (a[0].min(b[0]), a[0].max(b[0]));
    let mut best: Option<(usize, f64)> = None;
    for (i, &zi) in z.iter().enumerate() {
        if !(ys(i) > lo && ys(i) < hi) || zi.is_nan() {
            continue;
        }
        let t = (ys(i) - a[0]) / (b[0] - a[0]);
        let depth = a[1] + t * (b[1] - a[1]) - zi;
        if best.is_none_or(|(_, d)| depth > d) {
            best = Some((i, depth));
        }
    }
    best.map(|(i, _)| [ys(i), z[i]])
}

/// The point furthest in front of the chord from a to b, between them in height.
fn front(z: &[f64], a: Pt, b: Pt) -> Result<Pt, Empty> {
    let mut best: Option<(usize, f64)> = None;
    for (i, &zi) in z.iter().enumerate() {
        if !(ys(i) > b[0] && ys(i) < a[0]) || zi.is_nan() {
            continue;
        }
        let t = (ys(i) - a[0]) / (b[0] - a[0]);
        let ahead = zi - (a[1] + t * (b[1] - a[1]));
        if best.is_none_or(|(_, d)| ahead > d) {
            best = Some((i, ahead));
        }
    }
    best.map(|(i, _)| [ys(i), z[i]]).ok_or(Empty)
}

/// The landmarks of a middle profile, anchored on the height of the line between the lips. Where Python would fail with a TypeError on a
/// missing landmark, this panics too, since the script that calls it would stop there.
pub fn landmarks(z: &[f64], line_y: f64) -> Result<Landmarks, Empty> {
    let tip = pick(z, -60.0, -20.0, true, true).expect("TypeError: no nose tip");
    let line = pick(z, line_y - 2.5, line_y + 2.5, false, true)
        .expect("TypeError: no line between the lips");
    let base = deepest(z, tip, line).expect("TypeError: no nose base");
    let upper_lip = front(z, base, line)?;
    let lower_lip = pick(z, line[0] - 16.0, line[0] - 0.5, true, false);
    let Some(ll) = lower_lip else {
        return Ok(Landmarks {
            upper_lip,
            line,
            lower_lip,
            chin_fold: None,
        });
    };
    let lowest = (0..YS_LEN)
        .find(|&i| ys(i) < ll[0] && !z[i].is_nan() && z[i] > ll[1] - 30.0)
        .ok_or(Empty)?;
    let chin_bottom = [ys(lowest), z[lowest]];
    let fold = deepest(z, ll, front(z, ll, chin_bottom)?).expect("TypeError: no chin fold");
    front(z, fold, chin_bottom)?;
    Ok(Landmarks {
        upper_lip,
        line,
        lower_lip,
        chin_fold: Some(fold),
    })
}

pub struct Measure {
    pub set_back: f64,
    pub height: f64,
    pub round: f64,
    pub slope: f64,
    pub depth: f64,
    pub curve: f64,
}

/// The lower lip against its own profile's landmarks (`mouth_lowlip.measure`), or None when the profile has no lower lip or fold.
pub fn measure(z: &[f64], line_y: f64) -> Result<Option<Measure>, Empty> {
    let l = landmarks(z, line_y)?;
    let (ul, line) = (l.upper_lip, l.line);
    let (Some(ll), Some(fold)) = (l.lower_lip, l.chin_fold) else {
        return Ok(None);
    };
    if fold[0] >= ll[0] {
        return Ok(None);
    }
    let inside = |lo: f64, hi: f64| -> Vec<usize> {
        (0..YS_LEN)
            .filter(|&i| ys(i) < hi && ys(i) > lo && !z[i].is_nan())
            .collect()
    };
    let down = inside(fold[0], ll[0]);
    let half = ll[1] - 0.5 * (ll[1] - fold[1]);
    let hp = down
        .iter()
        .rev()
        .find(|&&i| z[i] <= half)
        .map_or(fold, |&i| [ys(i), z[i]]);
    let chord = |a: Pt, b: Pt, i: usize| a[1] + (ys(i) - a[0]) / (b[0] - a[0]) * (b[1] - a[1]);
    let above_line = inside(fold[0], line[0]);
    let above_hp = inside(fold[0], hp[0]);
    let round = above_line
        .iter()
        .map(|&i| z[i] - chord(line, fold, i))
        .fold(None, |m: Option<f64>, d| Some(m.map_or(d, |m| m.max(d))));
    let curve = if above_hp.len() > 1 {
        above_hp
            .iter()
            .map(|&i| z[i] - chord(hp, fold, i))
            .fold(f64::NEG_INFINITY, f64::max)
    } else {
        0.0
    };
    Ok(Some(Measure {
        set_back: ul[1] - ll[1],
        height: line[0] - hp[0],
        round: round.unwrap_or(0.0),
        slope: (ll[1] - fold[1]).atan2(ll[0] - fold[0]).to_degrees(),
        depth: ll[1] - fold[1],
        curve,
    }))
}
