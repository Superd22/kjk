//! The nose cut level, at a stack of heights from the eye line to the base, as a measure of the surface between the outlines.
//! Every other nose measure reads an outline seen from one side, which says nothing of the skin between its edges.
//!
//! A slice is read at a height set by the head's own landmarks, so that the same slice falls on the same part of every nose. It is
//! lined up across on its own mirror line and in depth on its own front-most point, so it compares shape and not place. The place
//! (how far the slice's front and mirror line sit from KOTOR's) is reported apart. The shape is the reach of the skin to each side of
//! the mirror line, at each depth behind the front, read on the front-most skin of the cut.

use crate::measure::{Cut, STEP, Surface};

/// Where a slice sits. `t` runs from 0 at the eye line to 1 at the tip's height, then on to 2 at the base under the tip, linearly in
/// height between those landmarks.
#[derive(Clone, Copy)]
pub struct Level {
    pub key: &'static str,
    pub label: &'static str,
    pub t: f64,
    /// How far behind the front the slice's shape is read (mm).
    pub depth: f64,
    /// The part of the outline nearer the front than this is left out of the score (mm), so a slice can read the wings behind the tip
    /// without the tip.
    pub skip: f64,
}

pub const LEVELS: [Level; 8] = [
    Level { key: "root", label: "Root, at the eye line", t: 0.0, depth: 3.0, skip: 0.0 },
    Level { key: "bridge_upper", label: "Upper bridge, 1/4 of the way to the tip", t: 0.25, depth: 4.0, skip: 0.0 },
    Level { key: "bridge_mid", label: "Middle of the bridge", t: 0.5, depth: 5.0, skip: 0.0 },
    Level { key: "bridge_lower", label: "Lower bridge, 3/4 of the way to the tip", t: 0.75, depth: 6.0, skip: 0.0 },
    Level { key: "tip", label: "Tip, at the tip's height", t: 1.0, depth: 10.0, skip: 0.0 },
    Level { key: "tip_lower", label: "Below the tip, 1/4 of the way to the base", t: 1.25, depth: 12.0, skip: 0.0 },
    // read at the tip's height, where the middle of the cut is the tip itself on every head, and deep enough to take in the wings'
    // sides; halfway down to the base the middle fell on the column between the nostrils on some heads and the tip on others
    Level { key: "wings", label: "Wings, at the tip's height, 14 mm deep", t: 1.0, depth: 14.0, skip: 0.0 },
    Level { key: "base", label: "Base, 4/5 of the way from the tip to the base", t: 1.8, depth: 10.0, skip: 0.0 },
];

/// The levels, with any trial levels that `NOSE_SLICES_TRY` adds after them, as `key:t:depth:skip` separated by commas.
pub fn levels() -> &'static [Level] {
    static ALL: std::sync::OnceLock<Vec<Level>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let mut v: Vec<Level> = LEVELS.iter().map(|l| Level { ..*l }).collect();
        #[cfg(not(target_arch = "wasm32"))]
        if let Ok(t) = std::env::var("NOSE_SLICES_TRY") {
            for e in t.split(',').filter(|e| !e.is_empty()) {
                let f: Vec<&str> = e.split(':').collect();
                assert_eq!(f.len(), 4, "NOSE_SLICES_TRY entry {e} is not key:t:depth:skip");
                let key: &'static str = Box::leak(f[0].to_string().into_boxed_str());
                let n = |i: usize| f[i].parse::<f64>().unwrap_or_else(|_| panic!("NOSE_SLICES_TRY entry {e} has a bad number"));
                let label: &'static str = Box::leak(format!("Trial {key}, t {}, depth {}, from {} mm behind", f[1], f[2], f[3]).into_boxed_str());
                v.push(Level { key, label, t: n(1), depth: n(2), skip: n(3) });
            }
        }
        v
    })
}

/// Half the width of the cut that is read (mm).
pub const HALF: f64 = 25.0;
/// The depths behind the front at which the reach is read run from `DEPTH_STEP` to the level's depth.
pub const DEPTH_STEP: f64 = 0.25;
/// How far to each side of the cut's middle the mirror line is searched (mm).
const CENTRE_SEARCH: f64 = 3.0;
/// How far to each side of the mirror line the mirror fit compares the cut (mm).
const CENTRE_SPAN: f64 = 8.0;
/// How far to each side of the mirror line the front-most point is searched (mm).
const FRONT_SEARCH: f64 = 4.0;

/// The height of slice `t` for a head whose tip and base sit at heights `tip_y` and `base_y` (mm, the eye line at 0).
pub fn height(t: f64, tip_y: f64, base_y: f64) -> f64 {
    if t <= 1.0 { t * tip_y } else { tip_y + (t - 1.0) * (base_y - tip_y) }
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct Slice {
    pub y: f64,
    /// The mirror line across (mm).
    pub centre: f64,
    /// The front-most depth on the mirror line's side (mm).
    pub front: f64,
    /// The reach of the skin to the -x side and to the +x side of the mirror line, at each depth of `depths(level)` behind the front,
    /// NaN where the skin within that depth runs out of the cut.
    pub reach: [Vec<f64>; 2],
    /// The front-most skin of the cut, as (x, z) lined up on the mirror line and the front, every 0.25 mm, for drawing.
    pub envelope: Vec<[f64; 2]>,
    /// Every piece of the cut, lined up the same way, for drawing.
    pub segments: Vec<[[f64; 2]; 2]>,
    /// The level's `skip`.
    pub skip: f64,
}

pub fn depths(level: &Level) -> Vec<f64> {
    let n = (level.depth / DEPTH_STEP).round() as usize;
    (1..=n).map(|i| i as f64 * DEPTH_STEP).collect()
}

/// The mirror line of a cut: the place across, within `CENTRE_SEARCH` of the middle, about which the front-most skin within
/// `CENTRE_SPAN` is most nearly mirror-symmetrical.
fn centre(cut: &Cut) -> Option<f64> {
    let mut best: Option<(f64, f64)> = None;
    let n = (2.0 * CENTRE_SEARCH / 0.05).round() as i32;
    for i in 0..=n {
        let c = -CENTRE_SEARCH + i as f64 * 0.05;
        let (mut s, mut w) = (0.0, 0.0);
        let mut u = STEP;
        while u <= CENTRE_SPAN {
            let (a, b) = (cut.at(c - u), cut.at(c + u));
            if !a.is_nan() && !b.is_nan() {
                s += (a - b).powi(2);
                w += 1.0;
            }
            u += STEP;
        }
        if w < 0.75 * CENTRE_SPAN / STEP {
            continue;
        }
        let cost = s / w;
        if best.is_none_or(|(bc, _)| cost < bc) {
            best = Some((cost, c));
        }
    }
    best.map(|b| b.1)
}

/// The slice of a surface at height `y`, read to `level`'s depth.
pub fn read(surface: &Surface, y: f64, level: &Level) -> Option<Slice> {
    let count = (2.0 * HALF / STEP).round() as usize + 1;
    let cut = Cut { from: -HALF, z: surface.front(1, y, 0, -HALF, count) };
    let c = centre(&cut)?;
    let k0 = (cut.index(c - FRONT_SEARCH)..=cut.index(c + FRONT_SEARCH))
        .filter(|&k| !cut.z[k].is_nan())
        .max_by(|&a, &b| cut.z[a].total_cmp(&cut.z[b]))?;
    let z0 = cut.z[k0];
    // walking out from the front, where the skin first falls more than `d` behind the front, interpolated between samples
    let edge = |d: f64, dir: isize| -> f64 {
        let level = z0 - d;
        let mut k = k0 as isize;
        loop {
            let next = k + dir;
            if next < 0 || next >= cut.z.len() as isize || cut.z[next as usize].is_nan() {
                return f64::NAN;
            }
            let (a, b) = (cut.z[k as usize], cut.z[next as usize]);
            if b < level {
                return cut.u(k as usize) + (a - level) / (a - b) * dir as f64 * STEP;
            }
            k = next;
        }
    };
    let ds = depths(level);
    let reach = [ds.iter().map(|&d| c - edge(d, -1)).collect(), ds.iter().map(|&d| edge(d, 1) - c).collect()];
    let envelope = (0..cut.z.len()).filter(|&k| !cut.z[k].is_nan()).map(|k| [cut.u(k) - c, cut.z[k] - z0]).collect();
    let segments = surface.cut(1, y, 0).into_iter().map(|s| s.map(|p| [p[0] - c, p[1] - z0])).collect();
    Some(Slice { y, centre: c, front: z0, reach, envelope, segments, skip: level.skip })
}

impl Slice {
    /// The outline the measure reads: the front-most skin from the front out to each side's reach at the deepest depth, as (x, z).
    pub fn outline(&self) -> Vec<[f64; 2]> {
        let (l, r) = (self.reach[0].last().copied().unwrap_or(f64::NAN), self.reach[1].last().copied().unwrap_or(f64::NAN));
        // a side whose skin runs out of the cut before the depth is reached has no outline to read
        if l.is_nan() || r.is_nan() {
            return Vec::new();
        }
        let (lo, hi) = (-l - 1e-6, r + 1e-6);
        let inside: Vec<[f64; 2]> = self.envelope.iter().copied().filter(|p| p[0] >= lo && p[0] <= hi).collect();
        if self.skip <= 0.0 {
            return inside;
        }
        // the two sides from `skip` behind the front out, as one line that runs from the -x side's back to the +x side's back and
        // jumps across the part left out
        inside.into_iter().filter(|p| p[1] <= -self.skip).collect()
    }

    /// One side of the outline, from the mirror line out, the -x side mirrored onto +x.
    pub fn half(&self, side: usize) -> Vec<[f64; 2]> {
        let mut h: Vec<[f64; 2]> = self.outline().into_iter().filter(|p| if side == 0 { p[0] <= 0.0 } else { p[0] >= 0.0 }).map(|p| [p[0].abs(), p[1]]).collect();
        h.sort_by(|a, b| a[0].total_cmp(&b[0]));
        h
    }
}

fn to_segment(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dz * dz;
    let s = if l2 > 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / l2).clamp(0.0, 1.0) } else { 0.0 };
    ((p[0] - a[0] - s * dx).powi(2) + (p[1] - a[1] - s * dz).powi(2)).sqrt()
}

/// The mean distance from the points of line `a`, filled in every 0.1 mm, to line `b` (mm).
fn mean_distance(a: &[[f64; 2]], b: &[[f64; 2]]) -> f64 {
    mean_distance_by(a, b, true)
}

/// As `mean_distance`, with each filled-in point weighed by the length it stands for when `by_length`, and all alike otherwise, which
/// is how the Python scripts (`check4.py`'s `curve_gap`) read it.
fn mean_distance_by(a: &[[f64; 2]], b: &[[f64; 2]], by_length: bool) -> f64 {
    let (mut s, mut n) = (0.0, 0.0);
    for w in a.windows(2) {
        let len = ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt();
        let steps = (len / 0.1).ceil().max(1.0) as usize;
        for i in 0..steps {
            let t = i as f64 / steps as f64;
            let p = [w[0][0] + t * (w[1][0] - w[0][0]), w[0][1] + t * (w[1][1] - w[0][1])];
            let d = b.windows(2).map(|q| to_segment(p, q[0], q[1])).fold(f64::INFINITY, f64::min);
            let w = if by_length { len / steps as f64 } else { 1.0 };
            s += d * w;
            n += w;
        }
    }
    if n > 0.0 { s / n } else { f64::NAN }
}

/// The gap between two lines: the mean of the mean distances each way (mm). It does not jump where a line runs steep or flat, as a
/// gap read along one axis would at a nostril's edge.
pub fn curve_gap(a: &[[f64; 2]], b: &[[f64; 2]]) -> f64 {
    if a.len() < 2 || b.len() < 2 {
        return f64::NAN;
    }
    0.5 * (mean_distance(a, b) + mean_distance(b, a))
}

/// The shape gap between two slices, each lined up on its own mirror line and front (mm).
pub fn shape_gap(a: &Slice, b: &Slice) -> f64 {
    if a.skip > 0.0 {
        // the outline has a gap in the middle, so each side is compared with the same side
        return 0.5 * (curve_gap(&a.half(0), &b.half(0)) + curve_gap(&a.half(1), &b.half(1)));
    }
    curve_gap(&a.outline(), &b.outline())
}

/// The bounds of the shape-only score's scale, so that it cannot buy a match by blowing a small outline up or shrinking a large one.
pub const SHAPE_SCALE: [f64; 2] = [0.75, 1.33];

/// The shape-only gap between two slices: ours scaled to KOTOR's size, and the scale reported apart.
#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct ShapeOnly {
    /// The gap after scaling (mm).
    pub gap: f64,
    /// Ours to KOTOR's: above 1 when ours is the smaller.
    pub scale: f64,
    /// Whether the scale was held at one of `SHAPE_SCALE`'s bounds.
    pub at_bound: bool,
}

/// The area between a line and the depth line `depth` behind its front (mm²), by the trapezium rule along x.
fn area_to(line: &[[f64; 2]], depth: f64) -> f64 {
    line.windows(2).map(|w| (w[1][0] - w[0][0]) * 0.5 * (w[0][1] + w[1][1] + 2.0 * depth)).sum()
}

/// The shape-only gap between KOTOR's line `k` and ours `o`, both read `depth` deep and lined up on their front point. Ours is scaled
/// about that point by the square root of KOTOR's area over ours, held within `SHAPE_SCALE`, and both are then compared only down to
/// the shallower of the two depths, so that the scaling cannot buy a match by stretching the depth.
pub fn shape_only_lines(k: &[[f64; 2]], o: &[[f64; 2]], depth: f64) -> ShapeOnly {
    let (ak, ao) = (area_to(k, depth), area_to(o, depth));
    let raw = (ak / ao).sqrt();
    let scale = raw.clamp(SHAPE_SCALE[0], SHAPE_SCALE[1]);
    let at_bound = scale == SHAPE_SCALE[0] || scale == SHAPE_SCALE[1];
    let d = depth.min(depth * scale) + 1e-9;
    let kc: Vec<[f64; 2]> = k.iter().copied().filter(|p| p[1] >= -d).collect();
    let oc: Vec<[f64; 2]> = o.iter().map(|p| [p[0] * scale, p[1] * scale]).filter(|p| p[1] >= -d).collect();
    ShapeOnly { gap: curve_gap(&kc, &oc), scale, at_bound }
}

/// `shape_only_lines` with the Python scripts' unweighted mean distance, only to check the port against `shape.py`.
fn shape_only_lines_unweighted(k: &[[f64; 2]], o: &[[f64; 2]], depth: f64) -> ShapeOnly {
    let r = shape_only_lines(k, o, depth);
    let d = depth.min(depth * r.scale) + 1e-9;
    let kc: Vec<[f64; 2]> = k.iter().copied().filter(|p| p[1] >= -d).collect();
    let oc: Vec<[f64; 2]> = o.iter().map(|p| [p[0] * r.scale, p[1] * r.scale]).filter(|p| p[1] >= -d).collect();
    let gap = if kc.len() < 2 || oc.len() < 2 { f64::NAN } else { 0.5 * (mean_distance_by(&kc, &oc, false) + mean_distance_by(&oc, &kc, false)) };
    ShapeOnly { gap, ..r }
}

/// The shape-only gap between KOTOR's slice `k` and ours `o`, read to `depth`.
pub fn shape_only(k: &Slice, o: &Slice, depth: f64) -> ShapeOnly {
    shape_only_lines(&k.outline(), &o.outline(), depth)
}

/// How far a slice's two sides differ, one mirrored onto the other (mm).
pub fn lopsided(a: &Slice) -> f64 {
    curve_gap(&a.half(0), &a.half(1))
}

/// Every level's slice of a surface, at the heights its own tip and base set, or None when the nose's landmarks cannot be read.
pub fn read_levels(s: &Surface) -> Option<Vec<Option<Slice>>> {
    let m = crate::measure::measure(s).ok()?;
    let (tip_y, base_y) = (m.marks.tip[1], m.marks.base[1]);
    Some(levels().iter().map(|l| read(s, height(l.t, tip_y, base_y), l)).collect())
}

/// The index of a level by its key.
pub fn level_index(key: &str) -> usize {
    levels().iter().position(|l| l.key == key).unwrap_or_else(|| panic!("no slice level {key}"))
}

/// A line resampled to `n` points evenly along its length.
pub fn resampled(line: &[[f64; 2]], n: usize) -> Vec<[f64; 2]> {
    if line.len() < 2 {
        return Vec::new();
    }
    let mut acc = vec![0.0];
    for w in line.windows(2) {
        acc.push(acc.last().unwrap() + ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt());
    }
    let total = *acc.last().unwrap();
    let mut j = 0;
    (0..n)
        .map(|i| {
            let d = total * i as f64 / (n - 1) as f64;
            while j + 2 < acc.len() && acc[j + 1] < d {
                j += 1;
            }
            let t = if acc[j + 1] > acc[j] { ((d - acc[j]) / (acc[j + 1] - acc[j])).clamp(0.0, 1.0) } else { 0.0 };
            [line[j][0] + t * (line[j + 1][0] - line[j][0]), line[j][1] + t * (line[j + 1][1] - line[j][1])]
        })
        .collect()
}

/// The distance from a point to a line (mm).
pub fn to_line(p: [f64; 2], line: &[[f64; 2]]) -> f64 {
    line.windows(2).map(|q| to_segment(p, q[0], q[1])).fold(f64::INFINITY, f64::min)
}

#[cfg(not(target_arch = "wasm32"))]
pub mod tools {
    use super::*;
    use crate::V3;
    use crate::measure::Frame;
    use crate::mesh::input::Input;
    use std::path::Path;

    /// `sliders noseslices <command> <data> ...`; returns false for an unknown command.
    pub fn run(command: &str, args: &[String], data: &Path, input: &Input) -> bool {
        match command {
            "read" => read_all(args, data, input),
            "shapecheck" => shape_check(args),
            _ => return false,
        }
        true
    }

    fn read_f32(path: &str) -> Vec<f32> {
        let b = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
    }

    /// A head's landmarks and its slices.
    struct Read {
        tip: [f64; 2],
        base_y: f64,
        slices: Vec<Option<Slice>>,
        /// Each slice's shape gap to the same slice read `JITTER` mm higher and lower, the mean of the two (mm).
        jitter: Vec<f64>,
        /// The cut down the middle as (y, z), every 0.25 mm from 6 mm above the eye line to 10 mm below the base, for drawing.
        profile: Vec<[f64; 2]>,
    }

    fn slices(v: &[V3], f: &[[u32; 3]], frame: &Frame) -> Result<Read, String> {
        let nose = crate::feature::by_key("nose").unwrap();
        let s = Surface::within(v, f, frame, &nose.window());
        let m = crate::measure::measure(&s).map_err(|e| e.to_string())?;
        let (tip_y, base_y) = (m.marks.tip[1], m.marks.base[1]);
        let slices: Vec<Option<Slice>> = levels().iter().map(|l| read(&s, height(l.t, tip_y, base_y), l)).collect();
        let jitter = levels()
            .iter()
            .zip(&slices)
            .map(|(l, at)| {
                let Some(at) = at else { return f64::NAN };
                let g: Vec<f64> = [-JITTER, JITTER].iter().filter_map(|d| read(&s, at.y + d, l)).map(|o| shape_gap(at, &o)).collect();
                if g.len() == 2 { 0.5 * (g[0] + g[1]) } else { f64::NAN }
            })
            .collect();
        let from = base_y - 10.0;
        let count = ((6.0 - from) / STEP) as usize;
        let profile = s.front(0, 0.0, 1, from, count).into_iter().enumerate().filter(|(_, z)| !z.is_nan()).map(|(k, z)| [from + k as f64 * STEP, z]).collect();
        Ok(Read { tip: [tip_y, m.marks.tip[2]], base_y, slices, jitter, profile })
    }

    /// How far a slice's height can move on the same head, from the wobble of the tip and base landmarks (mm).
    const JITTER: f64 = 0.5;

    fn median(mut v: Vec<f64>) -> f64 {
        v.retain(|x| !x.is_nan());
        if v.is_empty() {
            return f64::NAN;
        }
        v.sort_by(f64::total_cmp);
        let n = v.len();
        if n % 2 == 1 { v[n / 2] } else { 0.5 * (v[n / 2 - 1] + v[n / 2]) }
    }

    /// `sliders noseslices read <data> <out.json> [<name>=<heads.bin> ...]`: every slice of every head, on KOTOR's own mesh and on each
    /// dump of viewer 2's own build that `dump.mjs` wrote, each slice's shape gap to KOTOR's and its lopsidedness, the place of each
    /// slice against KOTOR's, and checks 1 and 3 on KOTOR's game heads. The dump's head order must be the manifest's.
    fn read_all(args: &[String], _data: &Path, input: &Input) {
        let world = crate::heads::World::load(input, crate::feature::by_key("nose").unwrap());
        let vc = world.mesh.base.len();
        let tris = world.mesh.triangles.clone();
        let mut dumps = Vec::new();
        for a in &args[5..] {
            let (name, path) = a.split_once('=').unwrap_or_else(|| panic!("{a} is not <name>=<heads.bin>"));
            let flat = read_f32(path);
            assert_eq!(flat.len(), world.heads.len() * vc * 3, "{path} does not hold {} heads of {vc} vertices", world.heads.len());
            let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path.replace(".bin", ".json")).unwrap()).unwrap();
            let order: Vec<&str> = meta["heads"].as_array().unwrap().iter().map(|h| h.as_str().unwrap()).collect();
            let ours: Vec<&str> = world.heads.iter().map(|h| h.name.as_str()).collect();
            assert_eq!(order, ours, "{path} holds its heads in another order than the manifest");
            dumps.push((name.to_string(), flat));
        }
        let reads = crate::heads::parallel(world.heads.len(), crate::heads::threads(), |i| {
            let h = &world.heads[i];
            let k = slices(&h.kotor_v, &h.kotor_f, &h.frame);
            let ours: Vec<Result<Read, String>> = dumps
                .iter()
                .map(|(_, flat)| {
                    let v: Vec<V3> = flat[i * vc * 3..(i + 1) * vc * 3].chunks_exact(3).map(|c| [c[0] as f64, c[1] as f64, c[2] as f64]).collect();
                    slices(&v, &tris, &h.frame)
                })
                .collect();
            (k, ours)
        });
        let mut failed = Vec::new();
        let mut rows = serde_json::Map::new();
        for (h, (k, ours)) in world.heads.iter().zip(&reads) {
            let mut row = serde_json::Map::new();
            row.insert("mod".into(), h.is_mod.into());
            let one = |r: &Result<Read, String>, kotor: Option<&Read>| -> serde_json::Value {
                let r = match r {
                    Ok(r) => r,
                    Err(e) => return serde_json::json!({ "error": e }),
                };
                let mut out = serde_json::Map::new();
                for (li, l) in levels().iter().enumerate() {
                    let Some(s) = &r.slices[li] else {
                        out.insert(l.key.into(), serde_json::Value::Null);
                        continue;
                    };
                    let mut v = serde_json::to_value(s).unwrap();
                    v["outline"] = serde_json::to_value(s.outline()).unwrap();
                    v["lopsided"] = lopsided(s).into();
                    if let Some(Some(ks)) = kotor.map(|k| &k.slices[li]) {
                        v["gap"] = shape_gap(s, ks).into();
                        v["shape_only"] = serde_json::to_value(shape_only(ks, s, l.depth)).unwrap();
                        v["place"] = serde_json::json!({ "height": s.y - ks.y, "across": s.centre - ks.centre, "depth": s.front - ks.front });
                    }
                    out.insert(l.key.into(), v);
                }
                serde_json::json!({ "tip": r.tip, "base_y": r.base_y, "profile": r.profile, "slices": out })
            };
            row.insert("kotor".into(), one(k, None));
            if let Err(e) = k {
                failed.push(format!("{} on KOTOR: {e}", h.name));
            }
            for ((name, _), r) in dumps.iter().zip(ours) {
                if let Err(e) = r {
                    failed.push(format!("{} in {name}: {e}", h.name));
                }
                row.insert(name.clone(), one(r, k.as_ref().ok()));
            }
            for (li, l) in levels().iter().enumerate() {
                if k.as_ref().is_ok_and(|k| k.slices[li].is_none()) {
                    failed.push(format!("{} on KOTOR: no {} slice", h.name, l.key));
                }
            }
            rows.insert(h.name.clone(), serde_json::Value::Object(row));
        }
        // checks 1 and 3 on KOTOR's game heads: a head's two sides against each other, against the same side of two different heads
        let game: Vec<usize> = (0..world.heads.len()).filter(|&i| !world.heads[i].is_mod && reads[i].0.is_ok()).collect();
        let mut checks = serde_json::Map::new();
        for (li, l) in levels().iter().enumerate() {
            let halves: Vec<Option<[Vec<[f64; 2]>; 2]>> =
                game.iter().map(|&i| reads[i].0.as_ref().unwrap().slices[li].as_ref().map(|s| [s.half(0), s.half(1)])).collect();
            let wobble: Vec<f64> = halves.iter().flatten().map(|h| curve_gap(&h[0], &h[1])).collect();
            let mut spread = Vec::new();
            let mut own = 0;
            let mut counted = 0;
            for (a, ha) in halves.iter().enumerate() {
                let Some(ha) = ha else { continue };
                let mut best = (f64::INFINITY, usize::MAX);
                for (b, hb) in halves.iter().enumerate() {
                    let Some(hb) = hb else { continue };
                    let g = curve_gap(&ha[1], &hb[0]);
                    if g < best.0 {
                        best = (g, b);
                    }
                    if b > a {
                        spread.push(0.5 * (curve_gap(&ha[0], &hb[0]) + curve_gap(&ha[1], &hb[1])));
                    }
                }
                counted += 1;
                if best.1 == a {
                    own += 1;
                }
            }
            // check 1 for the shape-only score: a head's -x half against its +x half, and two heads' whole outlines
            let shape_wobble: Vec<f64> = halves.iter().flatten().filter(|h| h[0].len() > 2 && h[1].len() > 2).map(|h| shape_only_lines(&h[0], &h[1], l.depth).gap).collect();
            let outlines: Vec<Vec<[f64; 2]>> = game.iter().filter_map(|&i| reads[i].0.as_ref().unwrap().slices[li].as_ref().map(|s| s.outline())).collect();
            let mut shape_spread = Vec::new();
            for a in 0..outlines.len() {
                for b in a + 1..outlines.len() {
                    shape_spread.push(shape_only_lines(&outlines[a], &outlines[b], l.depth).gap);
                }
            }
            let (sw, ss) = (median(shape_wobble), median(shape_spread));
            let (w, sp) = (median(wobble.clone()), median(spread.clone()));
            let jit = median(game.iter().map(|&i| reads[i].0.as_ref().unwrap().jitter[li]).collect());
            eprintln!(
                "{:13} check 1: own sides {:.2} mm, two heads {:.2} mm, ratio {:.1}; height moved {JITTER} mm {:.2} mm, ratio {:.1}. check 3: {own} of {counted} heads' right side is nearest their own left",
                l.key, w, sp, sp / w, jit, sp / jit
            );
            eprintln!("{:13} check 1 of the shape-only score: own sides {sw:.2} mm, two heads {ss:.2} mm, ratio {:.1}", l.key, ss / sw);
            checks.insert(
                l.key.into(),
                serde_json::json!({ "wobble": w, "height_wobble": jit, "spread": sp, "own_nearest": own, "heads": counted, "wobbles": wobble, "shape_wobble": sw, "shape_spread": ss }),
            );
        }
        if !failed.is_empty() {
            eprintln!("{} readings failed:\n  {}", failed.len(), failed.join("\n  "));
        }
        let levels: Vec<serde_json::Value> =
            levels().iter().map(|l| serde_json::json!({ "key": l.key, "label": l.label, "t": l.t, "skip": l.skip, "depths": depths(l) })).collect();
        let doc = serde_json::json!({ "levels": levels, "checks": checks, "failed": failed, "heads": rows });
        std::fs::write(&args[4], serde_json::to_string(&doc).unwrap()).unwrap();
        eprintln!("read {} heads into {}", world.heads.len(), args[4]);
    }

    /// `sliders noseslices shapecheck <data> <slices.json> <python shape.json>`: the shape-only score of every head, level and source of
    /// a `read` output, against the Python `shape.py`'s own on the same file. Prints the largest difference of gap and scale per level,
    /// and stops with an error when any head's difference passes `SHAPE_TOLERANCE`, or when one side has a head the other lacks.
    fn shape_check(args: &[String]) {
        const SHAPE_TOLERANCE: f64 = 1e-6;
        let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[4]).unwrap()).unwrap();
        let py: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[5]).unwrap()).unwrap();
        let line = |v: &serde_json::Value| -> Vec<[f64; 2]> {
            v.as_array().map(|a| a.iter().map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()]).collect()).unwrap_or_default()
        };
        let heads = d["heads"].as_object().unwrap();
        let mut worst_all: f64 = 0.0;
        let mut weighting: f64 = 0.0;
        let mut compared = 0;
        let mut failures = Vec::new();
        for l in d["levels"].as_array().unwrap() {
            let key = l["key"].as_str().unwrap();
            let depth = l["depths"].as_array().unwrap().last().unwrap().as_f64().unwrap();
            let Some(pl) = py.get(key) else { panic!("the Python file has no level {key}") };
            for (src, prow) in pl.as_object().unwrap().iter().filter(|(k, _)| *k != "wobble" && *k != "spread") {
                let per = prow["per_head"].as_object().unwrap();
                let (mut wg, mut ws, mut ww, mut n) = (0.0f64, 0.0f64, 0.0f64, 0);
                for (name, h) in heads {
                    let (k, o) = (line(&h["kotor"]["slices"][key]["outline"]), line(&h[src]["slices"][key]["outline"]));
                    let ours = (!k.is_empty() && !o.is_empty()).then(|| shape_only_lines_unweighted(&k, &o, depth));
                    match (ours, per.get(name)) {
                        (Some(r), Some(p)) => {
                            let weighted = shape_only_lines(&k, &o, depth).gap;
                            ww = ww.max((weighted - r.gap).abs());
                            let (dg, ds) = ((r.gap - p[1].as_f64().unwrap()).abs(), (r.scale - p[2].as_f64().unwrap()).abs());
                            wg = wg.max(dg);
                            ws = ws.max(ds);
                            n += 1;
                            if dg > SHAPE_TOLERANCE || ds > SHAPE_TOLERANCE {
                                failures.push(format!("{key} {src} {name}: gap {:.4} against {:.4}, scale {:.4} against {:.4}", r.gap, p[1], r.scale, p[2]));
                            }
                        }
                        (None, None) => {}
                        (a, b) => failures.push(format!("{key} {src} {name}: read by {} only", if a.is_some() { "Rust" } else if b.is_some() { "Python" } else { "neither" })),
                    }
                }
                compared += n;
                worst_all = worst_all.max(wg).max(ws);
                weighting = weighting.max(ww);
                eprintln!("{key:13} {src:6} {n} heads: largest difference {wg:.6} mm on the gap, {ws:.6} on the scale; weighing by length moves the gap by up to {ww:.3} mm");
            }
        }
        if !failures.is_empty() {
            panic!("{} readings differ by more than {SHAPE_TOLERANCE}:\n  {}", failures.len(), failures.join("\n  "));
        }
        eprintln!(
            "{compared} readings agree with the Python within {SHAPE_TOLERANCE} mm, read the Python's way; the largest difference is {worst_all:.2e}. \
             The Rust score weighs each point by its length, which moves the gap by up to {weighting:.3} mm"
        );
    }
}
