//! The lips' shape, measured as outlines and proportions on any triangle mesh in the frame of the eyes (`measure::Frame`), and the
//! lip sliders (roadmap B3 and B5 for the mouth). Viewer 2 does not use it: only the `sliders lips` tools read it.

use crate::V3;
use crate::measure::Surface;

/// The part of the face the measure reads, in mm in the frame of the eyes.
pub const WINDOW: crate::measure::Window = crate::measure::Window { x: 45.0, y: [-130.0, -40.0], z: -40.0 };


use crate::measure::Cut;

/// The proportions: key, words for a person, unit.
pub const PROPORTIONS: [(&str, &str); 9] = [
    ("width", "Mouth width, from one corner of the lips to the other, seen from the front (mm)"),
    ("upper_height", "Height of the upper lip in the middle, from the line between the lips to its border (mm)"),
    ("lower_height", "Height of the lower lip in the middle, from the line between the lips to its border (mm)"),
    ("upper_out", "How far the upper lip stands out in front of the nose's base (mm)"),
    ("lower_out", "How far the lower lip stands out in front of the fold above the chin (mm)"),
    ("corner_height", "How high the mouth's corners lie against the middle of the line between the lips (mm)"),
    ("corner_depth", "How far the mouth's corners lie behind the middle of the lips (mm)"),
    ("bow", "The Cupid's bow: how far the peaks of the upper lip's border rise above its middle (mm)"),
    ("lip_line", "How deep the line between the lips sinks behind the two lips in the middle (mm)"),
];

/// The readings of the outlines: the profile down the middle, the profile 10 mm to each side, each half of the lips seen from the
/// front, and each half of the line between the lips seen from the front. The corners' height only compares the line's ends, so a
/// line that arches or dips between the middle and a corner is read by the last one.
pub const READINGS: [&str; 4] = ["middle profile", "profile 10 mm", "front", "front line"];
/// The side profiles' distance from the middle, in mm.
pub const SIDE_X: f64 = 10.0;
/// How deep the line between the lips may show in a profile outline, behind the less prominent lip, in mm. KOTOR's lips part in a
/// slit on most heads, and a cut through the slit sees the inside of the mouth.
pub const LINE_CAP: f64 = 3.0;

/// One column of the lips: a cut upright at `x` across the face.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Column {
    pub x: f64,
    /// Heights and depths: the line between the lips (stomion), the upper and lower lips' crests (their most forward places), and
    /// the upper and lower borders.
    pub line: [f64; 2],
    pub upper: [f64; 2],
    pub lower: [f64; 2],
    pub border_up: f64,
    pub border_down: f64,
    /// How deep the line sinks behind the less prominent crest.
    pub valley: f64,
}

/// One head's lips.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Lips {
    /// The nose's base (subnasale) and the fold above the chin, down the middle, as (depth, height).
    pub nose: [f64; 2],
    pub fold: [f64; 2],
    /// The outlines' anchor: the middle's upper lip depth and its line's height.
    pub anchor: [f64; 2],
    /// How far each corner lies from the middle, +x side first.
    pub halves: [f64; 2],
    /// The columns every 0.5 mm from the middle, on the +x side and on the -x side, out to the corners.
    pub columns: [Vec<Column>; 2],
    /// Each reading's outline on the +x and -x sides (the middle profile only in the first place), lined up on the nose's base.
    pub outlines: Vec<[Option<Vec<[f64; 2]>>; 2]>,
    pub proportions: Vec<f64>,
    /// The mouth's inside: the opening's height and the lower lip's roll (`inside`), each the median over the columns in the middle and
    /// 5 and 10 mm to each side that read, in mm, or NaN.
    #[serde(default)]
    pub inside: [f64; 2],
}

fn cut(surface: &Surface, x: f64) -> Cut {
    raw_cut(surface, x).blurred(0.5)
}

/// The cut without blurring, so a thin slit between the lips still sinks.
fn raw_cut(surface: &Surface, x: f64) -> Cut {
    let from = -125.0;
    let mut z = surface.front(0, x, 1, from, 360);
    // where the lips part and the cut sees no surface between them, the slit is filled as a deep V whose bottom is its middle
    let valid: Vec<usize> = (0..z.len()).filter(|&k| !z[k].is_nan()).collect();
    for w in valid.windows(2) {
        let (a, b) = (w[0], w[1]);
        if b > a + 1 {
            let c = 0.5 * (a + b) as f64;
            let low = z[a].min(z[b]) - 6.0;
            for k in a + 1..b {
                z[k] = low + 0.01 * (k as f64 - c).abs();
            }
        }
    }
    Cut { from, z }
}

fn argmax(c: &Cut, lo: f64, hi: f64) -> Option<(f64, f64)> {
    (c.index(lo)..=c.index(hi)).filter(|&k| !c.z[k].is_nan()).map(|k| (c.u(k), c.z[k])).max_by(|a, b| a.1.total_cmp(&b.1))
}

fn argmin(c: &Cut, lo: f64, hi: f64) -> Option<(f64, f64)> {
    (c.index(lo)..=c.index(hi)).filter(|&k| !c.z[k].is_nan()).map(|k| (c.u(k), c.z[k])).min_by(|a, b| a.1.total_cmp(&b.1))
}

/// A line that sinks deeper than this behind the lips may be an open mouth, in mm.
const OPEN_SINK: f64 = 2.0;

/// The line between the lips in a cut, searched from `lo` to `hi`: a place that sinks behind the lips within 7 mm above and 9 mm
/// below it. The fold above the chin also sinks between two crests, so the highest place that sinks at least half as deep as the
/// deepest is taken.
fn line_in(c: &Cut, raw: &Cut, lo: f64, hi: f64) -> Option<(f64, f64, f64)> {
    let mut all: Vec<(f64, f64, f64)> = Vec::new();
    for k in c.index(lo)..=c.index(hi) {
        let (y, z) = (c.u(k), c.z[k].min(raw.z[k]));
        if z.is_nan() {
            continue;
        }
        let (Some(u), Some(d)) = (argmax(c, y + 0.25, y + 7.0), argmax(c, y - 9.0, y - 0.25)) else { continue };
        all.push((y, z, u.1.min(d.1) - z));
    }
    let deepest = all.iter().map(|a| a.2).fold(f64::NEG_INFINITY, f64::max);
    // the deepest place of the highest stretch that sinks at least half as deep
    let top = all.iter().rev().position(|a| a.2 >= 0.5 * deepest)?;
    let mut k = all.len() - 1 - top;
    while k > 0 && all[k - 1].2 >= all[k].2 {
        k -= 1;
    }
    // the height is read between the cut's samples (0.25 mm apart): read on the samples alone, a move of a few hundredths of a mm
    // flipped the line, and every outline lined up on it, by a whole sample
    let next = |i: usize, j: usize| (all[j].0 - all[i].0).abs() < 0.3;
    // an open mouth sinks deep, and about as deep all across its gap: the line is the middle of the places within 1 mm of the
    // deepest next to it, each end where the sink crosses that depth
    let (mut a, mut b) = (k, k);
    if all[k].2 < OPEN_SINK {
        // a closed line: the top of a parabola through the deepest place and the two beside it
        let mut line = all[k];
        if k > 0 && k + 1 < all.len() && next(k - 1, k) && next(k, k + 1) {
            let (l, m, r) = (all[k - 1].2, all[k].2, all[k + 1].2);
            let d = l - 2.0 * m + r;
            if d < 0.0 {
                line.0 += (0.5 * (l - r) / d).clamp(-0.5, 0.5) * (all[k + 1].0 - all[k].0);
            }
        }
        return Some(line);
    }
    let depth = all[k].2 - 1.0;
    while a + 1 < all.len() && all[a + 1].2 >= depth {
        a += 1;
    }
    while b > 0 && all[b - 1].2 >= depth {
        b -= 1;
    }
    let cross = |inside: usize, outside: Option<usize>| -> f64 {
        match outside.filter(|&o| next(inside.min(o), inside.max(o))) {
            Some(o) => all[inside].0 + (all[inside].2 - depth) / (all[inside].2 - all[o].2) * (all[o].0 - all[inside].0),
            None => all[inside].0,
        }
    };
    let top = cross(a, (a + 1 < all.len()).then_some(a + 1));
    let bottom = cross(b, b.checked_sub(1));
    let mut line = all[(a + b) / 2];
    line.0 = 0.5 * (top + bottom);
    Some(line)
}

/// The longest stretch of the line between the lips that may sink less than 0.3 mm before the corner, in mm.
const CORNER_GAP: f64 = 3.0;
/// How far from a lip's crest the hollow beside it is searched, in mm.
const HOLLOW: f64 = 10.0;
/// A lip whose surface falls back less than this from its crest to the hollow has no border, in mm.
const MIN_FALL: f64 = 0.4;

/// The column at `x`, with the line searched within 3 mm of `near`, or None where the lips have ended.
fn column(surface: &Surface, x: f64, near: f64, nose: [f64; 2], fold: [f64; 2]) -> Option<Column> {
    let raw = raw_cut(surface, x);
    let c = raw.blurred(0.5);
    let (ly, lz, v) = line_in(&c, &raw, near - 1.0, near + 1.0)?;
    if v < 0.3 {
        return None;
    }
    let up = argmax(&c, ly + 0.25, ly + 7.0)?;
    let down = argmax(&c, ly - 9.0, ly - 0.25)?;
    // a lip's border is where its surface has fallen back half way from the lip's crest to the hollow beside it (the deepest place
    // within `HOLLOW` mm above the upper crest, or below the lower one), on the cut blurred by 1 mm. It reads on smooth lips that show
    // no crease at the border, KOTOR's and ours alike.
    let soft = raw.blurred(1.0);
    let half_fall = |crest: f64, dir: f64| -> f64 {
        let (Some(top), Some(hollow)) = (soft.z.get(soft.index(crest)).copied(), if dir > 0.0 { argmin(&soft, crest, crest + HOLLOW) } else { argmin(&soft, crest - HOLLOW, crest) }) else { return f64::NAN };
        let fall = top - hollow.1;
        if !(fall >= MIN_FALL) {
            return f64::NAN;
        }
        let (from, to) = (soft.index(crest), soft.index(hollow.0));
        let ks: Vec<usize> = if to >= from { (from..=to).collect() } else { (to..=from).rev().collect() };
        ks.into_iter().find(|&k| soft.z[k] <= top - 0.5 * fall).map_or(f64::NAN, |k| soft.u(k))
    };
    let bu = half_fall(up.0, 1.0);
    let bd = lower_border(&soft, down.0);
    let _ = (nose, fold);
    Some(Column { x, line: [lz, ly], upper: [up.1, up.0], lower: [down.1, down.0], border_up: bu, border_down: bd, valley: v })
}

/// The lower lip's border in a cut blurred by 1 mm, under the lower crest at `crest`: the place where the lip has fallen back half way
/// from its crest to the fold above the chin. The fold is the deepest place between the crest and the chin's front, the front-most
/// place 5 to 25 mm under the crest. Round 2 took the deepest place within `HOLLOW` mm instead, and on a chin that slopes back that
/// place is the end of the window: on 39 of KOTOR's heads the border lay past the fold, and on pmhc04 it lay 12.5 mm under the line,
/// in the bare patch of his chin, where KOTOR paints his lip 8.5 mm under it.
fn lower_border(soft: &Cut, crest: f64) -> f64 {
    let Some(top) = soft.z.get(soft.index(crest)).copied().filter(|z| !z.is_nan()) else { return f64::NAN };
    let Some(fold) = argmax(soft, crest - 25.0, crest - 5.0).and_then(|chin| argmin(soft, chin.0, crest)) else { return f64::NAN };
    let fall = top - fold.1;
    if !(fall >= MIN_FALL) {
        return f64::NAN;
    }
    (soft.index(fold.0)..=soft.index(crest)).rev().find(|&k| soft.z[k] <= top - 0.5 * fall).map_or(f64::NAN, |k| soft.u(k))
}

/// How far the profiles reach above and below the line between the lips, in mm: past the lips, short of the nose and the chin.
pub const ABOVE: f64 = 11.0;
pub const BELOW: f64 = 13.0;

/// A profile from `ABOVE` the line between the lips down to `BELOW` it at `x`, lined up on the anchor (the middle's line height and
/// its upper lip's depth), with the line between the
/// lips capped at `LINE_CAP` behind the less prominent lip.
fn profile(surface: &Surface, x: f64, col: &Column, anchor: [f64; 2]) -> Option<Vec<[f64; 2]>> {
    let c = cut(surface, x);
    let floor = col.upper[0].min(col.lower[0]) - LINE_CAP;
    let pts: Vec<[f64; 2]> = (c.index(anchor[1] - BELOW)..=c.index(anchor[1] + ABOVE)).rev().filter(|&k| !c.z[k].is_nan()).map(|k| [c.z[k].max(floor) - anchor[0], c.u(k) - anchor[1]]).collect();
    (pts.len() > 40).then_some(pts)
}

/// Measures the lips of a surface, or says what could not be found.
pub fn measure(surface: &Surface) -> Result<Lips, &'static str> {
    measure_with(surface, None)
}

/// How far from the guide the middle's line between the lips is searched, in mm.
const GUIDE_REACH: f64 = 4.0;

/// The upper and lower lip borders of one of our heads, each from one corner to the other, in the frame of the eyes (mm). They are
/// the lip paint's border (`head_paint::lips`), which follows the head's vertices, so they read on our smooth lips where the shading
/// shows no border.
#[cfg(not(target_arch = "wasm32"))]
pub fn our_borders(local: &[V3]) -> [Vec<V3>; 2] {
    let [u, l, _] = our_curves(local);
    [u, l]
}

/// The lip paint's upper border, lower border and opening (the middle of its upper and lower edges) on one of our heads (local mm).
#[cfg(not(target_arch = "wasm32"))]
pub fn our_curves(local: &[V3]) -> [Vec<V3>; 3] {
    let point = |a: &head_paint::folds::Anchor| -> V3 {
        let mut p = [0.0; 3];
        for (&v, w) in a.vertices.iter().zip(a.weights) {
            p = crate::add(p, crate::scale(local[v as usize], w));
        }
        p
    };
    let curve = |a: &[head_paint::folds::Anchor]| a.iter().map(point).collect::<Vec<V3>>();
    let (ou, ol) = (curve(&head_paint::lips::OPENING_UPPER), curve(&head_paint::lips::OPENING_LOWER));
    let opening = ou.iter().zip(&ol).map(|(a, b)| crate::scale(crate::add(*a, *b), 0.5)).collect();
    [curve(&head_paint::lips::UPPER), curve(&head_paint::lips::LOWER), opening]
}

/// Measures the lips of one of our heads (local mm), with the line between the lips searched near the lip paint's opening.
#[cfg(not(target_arch = "wasm32"))]
pub fn measure_ours(local: &[V3], triangles: &[[u32; 3]]) -> Result<Lips, &'static str> {
    measure_with(&tools::local(local, triangles), Some(opening_height(local)))
}

/// The height of the lip paint's opening in the middle of one of our heads (local mm). Our fit of a KOTOR head gives the guide for
/// KOTOR's own mesh too: the fold under the nose sinks as deep as a thin slit, and without a guide the search took it for the line
/// on 21 of our heads and 6 of KOTOR's.
#[cfg(not(target_arch = "wasm32"))]
pub fn opening_height(local: &[V3]) -> f64 {
    border_at(&our_curves(local)[2], 0.0)
}

/// The height of a border curve at `x`, or NaN past its ends.
fn border_at(curve: &[V3], x: f64) -> f64 {
    for w in curve.windows(2) {
        let (a, b) = (w[0], w[1]);
        if (a[0] - x) * (b[0] - x) <= 0.0 && a[0] != b[0] {
            let t = (x - a[0]) / (b[0] - a[0]);
            return a[1] + t * (b[1] - a[1]);
        }
    }
    f64::NAN
}

/// Measures the lips of a surface, with the middle's line between the lips searched within `GUIDE_REACH` of `guide` when one is given.
pub fn measure_with(surface: &Surface, guide: Option<f64>) -> Result<Lips, &'static str> {
    measure_painted(surface, guide, None)
}

/// How far a lip must fall back behind its own crest, toward the line between the lips, to count as turned into the mouth, in mm.
pub const TURNED: f64 = 1.0;

/// The mouth's inside at the cut `x` of a column: the opening's height, the lower lip's roll and the upper lip's roll, in mm.
/// Going from each lip's crest toward the line between the lips, the lip is turned into the mouth where its surface first lies
/// `TURNED` behind its crest. The opening is the height between the two lips' turned places. A lip's roll is the height from its
/// crest to its turned place: a lip that rounds over slowly has a tall roll, one with a sharp edge a short one. A cut that sees no
/// surface between parted lips is filled as a deep V by `raw_cut`, so a parted mouth's gap counts in full.
pub fn inside(surface: &Surface, x: f64, col: &Column) -> [f64; 3] {
    let c = raw_cut(surface, x).blurred(0.25);
    // the crest's height and the turned place are read between the cut's samples (0.25 mm apart): the crest at the top of a parabola
    // through its sample and the two beside it, the turned place where the surface crosses its depth. Read on the samples alone, a
    // move of a few hundredths of a mm flipped the opening by a whole sample.
    let crest_at = |crest: [f64; 2]| -> f64 {
        let k = c.index(crest[1]);
        let (Some(&a), Some(&m), Some(&b)) = (c.z.get(k.wrapping_sub(1)), c.z.get(k), c.z.get(k + 1)) else { return crest[1] };
        let d = a - 2.0 * m + b;
        if !d.is_finite() || d >= 0.0 { crest[1] } else { c.u(k) + 0.5 * (a - b) / d * (c.u(k + 1) - c.u(k)) }
    };
    let turned = |crest: [f64; 2]| -> f64 {
        let (from, to) = (c.index(crest[1]), c.index(col.line[1]));
        let ks: Vec<usize> = if to >= from { (from..=to).collect() } else { (to..=from).rev().collect() };
        let depth = crest[0] - TURNED;
        let k = ks.iter().position(|&k| c.z[k] <= depth);
        match k {
            Some(i) if i > 0 && c.z[ks[i - 1]].is_finite() => {
                let (p, q) = (ks[i - 1], ks[i]);
                c.u(p) + (c.z[p] - depth) / (c.z[p] - c.z[q]) * (c.u(q) - c.u(p))
            }
            Some(i) => c.u(ks[i]),
            None => f64::NAN,
        }
    };
    let up = turned(col.upper);
    let down = turned(col.lower);
    [up - down, down - crest_at(col.lower), crest_at(col.upper) - up]
}

/// The upper lip's painted border, as its height at a given `x` (both in mm in the frame of the eyes), or NaN where it cannot be read.
pub type PaintedUpper<'a> = &'a (dyn Fn(f64) -> f64 + Sync);

/// Measures the lips of a surface as `measure_with` does, with the upper border taken from `upper` when it is given: the place the lip
/// is painted, which is what a person sees, instead of where the lip's shape falls back. On KOTOR's heads the shape's upper border
/// lies a median of 4.2 mm above the painted one, in the skin under the nose.
pub fn measure_painted(surface: &Surface, guide: Option<f64>, upper: Option<PaintedUpper>) -> Result<Lips, &'static str> {
    let raw = raw_cut(surface, 0.0);
    let mid = raw.blurred(0.5);
    let (lo, hi) = guide.filter(|g| g.is_finite()).map_or((-92.0, -58.0), |g| (g - GUIDE_REACH, g + GUIDE_REACH));
    let (ly, _, _) = line_in(&mid, &raw, lo, hi).ok_or("no line between the lips")?;
    let up = argmax(&mid, ly + 0.25, ly + 7.0).ok_or("no upper lip")?;
    let down = argmax(&mid, ly - 9.0, ly - 0.25).ok_or("no lower lip")?;
    let nose = argmin(&mid, up.0, up.0 + 15.0).ok_or("no nose base")?;
    // the fold above the chin: the deepest place between the lower lip and the chin's front, the front-most place 5 to 25 mm under
    // the lower lip
    let chin = argmax(&mid, down.0 - 25.0, down.0 - 5.0).ok_or("no chin")?;
    let fold = argmin(&mid, chin.0, down.0).ok_or("no fold above the chin")?;
    let (nose, fold) = ([nose.1, nose.0], [fold.1, fold.0]);
    let mut columns: [Vec<Column>; 2] = [Vec::new(), Vec::new()];
    for (s, side) in [1.0, -1.0].iter().enumerate() {
        let mut near = ly;
        let mut misses = 0;
        for k in 0..100 {
            let x = side * k as f64 * 0.5;
            let Some(c) = column(surface, x, near, nose, fold) else {
                // a shallow stretch of the line up to `CORNER_GAP` mm long does not end the mouth
                misses += 1;
                if k == 0 || misses as f64 * 0.5 > CORNER_GAP {
                    break;
                }
                continue;
            };
            misses = 0;
            near = c.line[1];
            columns[s].push(c);
        }
    }
    // the borders are smoothed along the mouth over 2 mm each way: our lips' vertices lie about 2 mm apart
    for cols in columns.iter_mut() {
        let up: Vec<f64> = cols.iter().map(|c| c.border_up).collect();
        let down: Vec<f64> = cols.iter().map(|c| c.border_down).collect();
        let smooth = |v: &[f64], i: usize| -> f64 {
            if v[i].is_nan() {
                return f64::NAN;
            }
            let w: Vec<f64> = v[i.saturating_sub(4)..(i + 5).min(v.len())].iter().copied().filter(|x| x.is_finite()).collect();
            w.iter().sum::<f64>() / w.len() as f64
        };
        for i in 0..cols.len() {
            cols[i].border_up = smooth(&up, i);
            cols[i].border_down = smooth(&down, i);
        }
        if let Some(f) = upper {
            for c in cols.iter_mut() {
                c.border_up = f(c.x);
            }
        }
    }
    let m = *columns[0].first().ok_or("the middle column cannot be read")?;
    let mut outlines: Vec<[Option<Vec<[f64; 2]>>; 2]> = Vec::new();
    let anchor = [m.upper[0], m.line[1]];
    outlines.push([profile(surface, 0.0, &m, anchor), None]);
    outlines.push(std::array::from_fn(|s| {
        let c = columns[s].iter().min_by(|a, b| (a.x.abs() - SIDE_X).abs().total_cmp(&(b.x.abs() - SIDE_X).abs())).filter(|c| (c.x.abs() - SIDE_X).abs() < 1.01)?;
        profile(surface, c.x, c, anchor)
    }));
    outlines.push(std::array::from_fn(|s| {
        let cols = &columns[s];
        (cols.len() > 10).then(|| {
            let mut pts: Vec<[f64; 2]> = cols.iter().filter(|c| c.border_up.is_finite()).map(|c| [c.x.abs(), c.border_up - anchor[1]]).collect();
            pts.extend(cols.iter().rev().filter(|c| c.border_down.is_finite()).map(|c| [c.x.abs(), c.border_down - anchor[1]]));
            pts
        })
    }));
    outlines.push(std::array::from_fn(|s| {
        let cols = &columns[s];
        (cols.len() > 10).then(|| cols.iter().map(|c| [c.x.abs(), c.line[1] - anchor[1]]).collect())
    }));
    let corners: Vec<&Column> = columns.iter().filter_map(|c| c.last()).collect();
    let mean = |f: &dyn Fn(&Column) -> f64| corners.iter().map(|c| f(c)).sum::<f64>() / corners.len() as f64;
    let width = columns.iter().map(|c| c.last().map_or(0.0, |c| c.x.abs())).sum::<f64>();
    let bow = columns
        .iter()
        .flat_map(|cs| cs.iter().filter(|c| c.x.abs() >= 1.5 && c.x.abs() <= 9.0))
        .map(|c| c.border_up)
        .filter(|b| b.is_finite())
        .fold(f64::NEG_INFINITY, f64::max)
        - m.border_up;
    let proportions = vec![
        width,
        m.border_up - m.line[1],
        m.line[1] - m.border_down,
        m.upper[0] - nose[0],
        m.lower[0] - fold[0],
        mean(&|c| c.line[1]) - m.line[1],
        0.5 * (m.upper[0] + m.lower[0]) - mean(&|c| 0.5 * (c.upper[0] + c.lower[0])),
        bow,
        m.valley.min(LINE_CAP),
    ];
    let halves = columns.clone().map(|c| c.last().map_or(f64::NAN, |c| c.x.abs()));
    let inside_at: Vec<[f64; 3]> = [0.0, 5.0, -5.0, 10.0, -10.0]
        .iter()
        .filter_map(|&x: &f64| {
            let side = usize::from(x < 0.0);
            let col = columns[side].iter().min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs())).filter(|c| (c.x - x).abs() < 0.3)?;
            Some(inside(surface, col.x, col))
        })
        .collect();
    let median = |k: usize| -> f64 {
        let mut v: Vec<f64> = inside_at.iter().map(|r| r[k]).filter(|v| v.is_finite()).collect();
        if v.len() < 3 {
            return f64::NAN;
        }
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    let inside = [median(0), median(1)];
    Ok(Lips { nose, fold, anchor, halves, columns, outlines, proportions, inside })
}

/// The pass mark of each reading's outline gap, in mm: the gap between the 5% most alike pairs of KOTOR's heads (checks of
/// 2026-11-22, round 2). Below it, ours is as close to KOTOR as two nearly identical KOTOR heads are.
pub const OUTLINE_MARKS: [f64; 4] = [0.35, 0.55, 0.90, 0.34];
/// The pass mark of each proportion, in its unit: a quarter of KOTOR's spread (10th to 90th percentile). The line's depth is not
/// scored (KOTOR's lips part on most heads, and the depth is capped).
pub const PROPORTION_MARKS: [f64; 9] = [3.1, 1.0, 1.2, 0.76, 1.06, 1.1, 1.7, 0.52, f64::INFINITY];

/// How much each proportion counts in the cost. Width and the corners' depth have no outline that reads them well (the front
/// outline's ends are the corners, but a narrow mouth's outline still lies on a wide one's), so they count fully.
pub const PROPORTION_WEIGHTS: [f64; 9] = [1.0, 0.25, 0.25, 0.25, 0.25, 0.25, 1.0, 0.25, 0.0];

/// How far `ours` is from `kotor`, as one number: each reading's gap and each proportion's miss over its mark, squared and summed.
pub fn cost(kotor: &Lips, ours: &Lips) -> f64 {
    let mut c = 0.0;
    for k in 0..2 {
        let d = kotor.inside[k] - ours.inside[k];
        if d.is_finite() {
            c += (d / INSIDE_MARKS[k]).powi(2);
        }
    }
    c + outline_cost(kotor, ours)
}

/// Decision 72's bounded tolerance: a measure may read worse by this share of its own pass mark.
pub const TOLERANCE: f64 = 0.02;
/// How far a lip height may pass KOTOR's, in mm, when every outline improves at the same time.
pub const HEIGHT_PAST: f64 = 0.25;

/// The pass mark of the mouth's inside readings (`Lips::inside`), in mm: a quarter of KOTOR's spread (10th to 90th percentile, round
/// 3): the opening's height spreads from 4.00 to 7.00 mm, and the lower lip's roll from 1.75 to 6.75 mm.
pub const INSIDE_MARKS: [f64; 2] = [0.75, 1.25];

/// The cost of the outlines and the proportions alone.
fn outline_cost(kotor: &Lips, ours: &Lips) -> f64 {
    let mut c = 0.0;
    for r in 0..SCORED {
        c += 2.0 * (reading_gap(kotor, ours, r).unwrap_or(if kotor.outlines[r].iter().any(|o| o.is_some()) { 5.0 } else { 0.0 }) / OUTLINE_MARKS[r]).powi(2);
    }
    if let Some(g) = reading_gap(kotor, ours, LINE_READING) {
        c += 2.0 * LINE_WEIGHT * (g / OUTLINE_MARKS[LINE_READING]).powi(2);
    }
    for (i, m) in PROPORTION_MARKS.iter().enumerate() {
        let d = kotor.proportions[i] - ours.proportions[i];
        if d.is_finite() {
            c += PROPORTION_WEIGHTS[i] * (d / m).powi(2);
        }
    }
    c
}

/// The reading of the line between the lips seen from the front.
pub const LINE_READING: usize = 3;
/// The readings that count fully in the cost: all but the line between the lips. That reading fails check 1 for now (2026-11-25):
/// KOTOR's line moves by 0.74 mm on the median head when its mesh is subdivided, as much as two KOTOR heads differ (0.76 mm), so the
/// cost counts it at `LINE_WEIGHT`. The solves' guards check it like the others, since they compare two of our heads against the
/// same KOTOR line, and KOTOR's own noise is the same on both sides.
pub const SCORED: usize = LINE_READING;
/// How much the line between the lips counts in the cost against a scored reading. It is low because the reading is noisy, and
/// Mouth line curve needs it to be solved at all.
pub const LINE_WEIGHT: f64 = 0.25;

/// The gap between two lines between the lips: the root mean square of their height difference at each distance from the middle
/// that both read. Where the mouth ends is the width's business, and a line that stops short would otherwise be read as one that
/// bends away.
fn line_gap(a: &[[f64; 2]], b: &[[f64; 2]]) -> f64 {
    let d: Vec<f64> = a.iter().filter_map(|p| b.iter().find(|q| (q[0] - p[0]).abs() < 0.01).map(|q| (q[1] - p[1]).powi(2))).collect();
    if d.len() < 10 { f64::NAN } else { (d.iter().sum::<f64>() / d.len() as f64).sqrt() }
}

/// The gap between two heads in one reading: the mean over the sides both can read, or None.
pub fn reading_gap(a: &Lips, b: &Lips, r: usize) -> Option<f64> {
    let gap = if r == LINE_READING { line_gap } else { crate::chin_neck::gap };
    let g: Vec<f64> = (0..2).filter_map(|s| Some(gap(a.outlines[r][s].as_ref()?, b.outlines[r][s].as_ref()?))).filter(|g| g.is_finite()).collect();
    (!g.is_empty()).then(|| g.iter().sum::<f64>() / g.len() as f64)
}

/// The lip sliders: name, the proportion it sets, its hint, and its group.
pub const SLIDERS: [(&str, &str, &str); 12] = [
    ("Mouth width", "width", "How wide the mouth is, from one corner to the other. The lips stretch to the corners."),
    ("Mouth corner depth", "corner_depth", "How far back the corners of the mouth sink into the cheeks."),
    ("Mouth corner height", "corner_height", "How high the corners of the mouth sit. High corners turn the mouth up, low corners turn it down."),
    ("Upper lip fullness", "upper_out", "How far the upper lip stands out."),
    ("Lower lip fullness", "lower_out", "How far the lower lip stands out."),
    ("Upper lip height", "upper_height", "How tall the upper lip is, from the line between the lips to its border."),
    ("Lower lip height", "lower_height", "How tall the lower lip is, from the line between the lips to its border."),
    ("Cupid's bow", "bow", "How high the two peaks of the upper lip rise above the dip between them."),
    ("Mouth opening", "opening", "How deep the groove where the lips meet is. A high value makes both lips turn into the mouth further from the line between them, so the mouth looks more open."),
    ("Lower lip roll", "lower_roll", "How gently the lower lip rounds over into the mouth. A high value gives a soft, rounded edge, and a low value a sharp one."),
    ("Lower lip ends", "lower_ends", "How thin the lower lip gets toward the corners. A high value makes the lip sweep in to a point, and a low value keeps it full and round out to the corners."),
    ("Mouth line curve", "front line", "How the line between the lips bends between the middle and the corners. A high value lifts the line part of the way out, so the mouth looks flatter. A low value lowers it there, so the mouth arches. The middle and the corners stay where they are."),
];

/// The ranges the solve may use, before the KOTOR fits set them.
pub const RANGES: [(f64, f64); 12] = [(-3.0, 6.0), (-6.0, 6.0), (-4.0, 4.0), (-4.0, 5.0), (-4.0, 5.0), (-6.0, 6.0), (-6.0, 6.0), (-2.0, 3.0), (-2.0, 3.0), (-2.0, 2.0), (-1.0, 1.0), (-3.0, 3.0)];
/// The ranges a player gets: the values the 57 solved heads use (round 2, loop 2) with 0.5 more on each side, within the ends that
/// were drawn clean. Mouth width's ends are the solve's own, since narrowing past -3 and widening past 6 turn triangles at the corners.
/// Mouth opening's top is the highest value a preset uses (round 4): pfhb04 turns 1 triangle from somewhere between 1.5 and 1.75.
/// Lower lip roll is clean on every target head from -2 to 1.5, and its top is cut to 1 where mod_kyle_katarn is clean too.
pub const PLAYER_RANGES: [(f64, f64); 12] = [(-3.0, 6.0), (-1.13, 5.28), (-4.0, 3.94), (-1.17, 1.63), (-0.92, 1.91), (-5.0, 4.62), (-2.0, 6.0), (-1.84, 2.6), (-2.0, 1.72), (-2.0, 1.0), (-1.0, 1.0), (-3.0, 3.0)];
/// The sliders whose movement is added after the build's smoothing (kind "after"): the smoothing spreads a corner's move along the
/// lips and erases a bump as narrow as the bow. It would also move the middle of the line with Mouth line curve.
pub const AFTER: [bool; 12] = [true, false, false, false, false, false, false, true, false, false, false, true];

/// How far short of the corner Lower lip ends starts to fade out, in mm. It is gone 1 mm short of the corner.
const ENDS_TIP: f64 = 4.0;
/// Where Mouth line curve moves the line most, as a share of the way from the middle to the corner. On the heads whose line arches
/// most against KOTOR's (pmha02, mod_meetra, n_jedimalek), the gap is largest from about half to three quarters of the way out. At
/// 0.62 the move fell from its peak to nothing in about 4 mm on the base head, whose corner lies 22 mm out, and turned triangles at
/// -3 on 5 heads.
const CURVE_PEAK: f64 = 0.5;
/// How far out from the middle Mouth line curve leaves the line still, as a share of the way to the corner, so the middle profile
/// does not move once the movement is smoothed.
const CURVE_STILL: f64 = 0.2;
/// How far past each lip's border Mouth line curve's move fades out, in mm. Fading out at the border itself squeezed the lower lip
/// between its crest and its border at -3 and turned triangles on pmha02, old_w_f and pfha05.
const CURVE_PAST: f64 = 4.0;
/// How many passes of smoothing Mouth line curve's move gets over the mouth's inside. Unsmoothed, a thin triangle of the inside 6 to
/// 11 mm from the middle (vertices 2974, 2987 and 2995) turned over at +3 on 8 heads.
const CURVE_INSIDE_PASSES: usize = 10;

/// How far round each corner the corner fields move the skin as one piece, in mm.
const FLAT: f64 = 6.0;

/// The lip sliders' movements, made once on the base head. Each is a smooth movement of the vertices round the mouth, in mm for one
/// unit of the slider, so the same value gives the same movement on any head.
pub mod fields {
    use super::*;
    use crate::jaw_edge::smoothstep;
    use crate::mesh::HeadMesh;

    /// The base head's lips, read by the measure, as functions of the distance from the middle.
    struct Base {
        corner: f64,
        xs: Vec<f64>,
        line: Vec<[f64; 2]>,
        upper: Vec<f64>,
        lower: Vec<f64>,
        border_up: Vec<f64>,
        border_down: Vec<f64>,
        nose: f64,
        fold: f64,
    }

    impl Base {
        fn new(l: &Lips) -> Self {
            let cols = &l.columns[0];
            let m = cols[0];
            let fill = |v: f64, d: f64| if v.is_finite() { v } else { d };
            Self {
                corner: 0.5 * (l.halves[0] + l.halves[1]),
                xs: cols.iter().map(|c| c.x).collect(),
                line: cols.iter().map(|c| [c.line[0], c.line[1]]).collect(),
                upper: cols.iter().map(|c| c.upper[1]).collect(),
                lower: cols.iter().map(|c| c.lower[1]).collect(),
                border_up: cols.iter().map(|c| fill(c.border_up, m.border_up)).collect(),
                border_down: cols.iter().map(|c| fill(c.border_down, m.border_down)).collect(),
                nose: l.nose[1],
                fold: l.fold[1],
            }
        }

        /// A column value at distance `x` from the middle, held at the corner past it.
        fn at(&self, v: &[f64], x: f64) -> f64 {
            let x = x.abs();
            let k = self.xs.iter().position(|&a| a >= x).unwrap_or(self.xs.len() - 1);
            if k == 0 {
                return v[0];
            }
            let (a, b) = (self.xs[k - 1], self.xs[k]);
            let t = if b > a { ((x - a) / (b - a)).clamp(0.0, 1.0) } else { 0.0 };
            v[k - 1] + t * (v[k] - v[k - 1])
        }

        fn line_y(&self, x: f64) -> f64 {
            self.at(&self.line.iter().map(|l| l[1]).collect::<Vec<_>>(), x)
        }

        fn line_z(&self, x: f64) -> f64 {
            self.at(&self.line.iter().map(|l| l[0]).collect::<Vec<_>>(), x)
        }
    }

    /// Each merged vertex's share of the upper lip: 1 on the upper lip, 0 on the lower lip, blended round the corners. It is found
    /// by the distance along the skin to the skin clearly above and clearly below the line, so the upper lip's curl into the mouth,
    /// which hangs below the line, stays with the upper lip.
    fn upper_share(mesh: &HeadMesh, q: &[V3], b: &Base) -> Vec<f64> {
        let n = q.len();
        let near_mouth = |p: V3| p[0].abs() < b.corner + 15.0 && p[2] > b.line_z(p[0]) - 15.0;
        let dist = |seed: &dyn Fn(V3) -> bool| -> Vec<f64> {
            let mut d = vec![f64::INFINITY; n];
            let mut heap = std::collections::BinaryHeap::new();
            for g in 0..n {
                if !mesh.hidden[g] && near_mouth(q[g]) && seed(q[g]) {
                    d[g] = 0.0;
                    heap.push(std::cmp::Reverse((0u64, g)));
                }
            }
            while let Some(std::cmp::Reverse((dk, g))) = heap.pop() {
                let dg = dk as f64 / 1e6;
                if dg > d[g] {
                    continue;
                }
                for &j in mesh.neighbours_of(g) {
                    let j = j as usize;
                    if mesh.hidden[j] {
                        continue;
                    }
                    let nd = dg + crate::length(crate::sub(q[j], q[g]));
                    if nd < d[j] {
                        d[j] = nd;
                        heap.push(std::cmp::Reverse(((nd * 1e6) as u64, j)));
                    }
                }
            }
            d
        };
        let up = dist(&|p| p[1] > b.line_y(p[0]) + 2.0);
        let down = dist(&|p| p[1] < b.line_y(p[0]) - 2.0);
        (0..n)
            .map(|g| match (up[g].is_finite(), down[g].is_finite()) {
                (true, true) if up[g] + down[g] > 0.0 => down[g] / (up[g] + down[g]),
                (true, true) => 0.5,
                (true, false) => 1.0,
                (false, true) => 0.0,
                (false, false) => if q[g][1] > b.line_y(q[g][0]) { 1.0 } else { 0.0 },
            })
            .collect()
    }

    /// The movement of slider `k` (of `SLIDERS`) at a merged skin vertex `p` (local mm) with upper share `w`, in local mm.
    fn movement(k: usize, b: &Base, p: V3, w: f64) -> V3 {
        // nothing moves outside the mouth's window: from 5 mm under the fold above the chin to 3 mm over the nose's base, and
        // within 15 mm behind the line. Mouth line curve moves the lining inside the lips as a whole, so it fades out from 20 to 30 mm
        // behind the line
        let (deep, fade) = if k == 11 { (20.0, 10.0) } else { (15.0, 5.0) };
        let window = heights(b, p[1]) * (1.0 - smoothstep((b.line_z(p[0]) - deep - p[2]) / fade));
        if window <= 0.0 {
            return [0.0; 3];
        }
        crate::scale(movement_in(k, b, p, w), window)
    }

    /// The mouth's heights: 1 from 5 mm under the fold above the chin to 3 mm over the nose's base, fading out over 4 mm past them.
    fn heights(b: &Base, v: f64) -> f64 {
        (1.0 - smoothstep((b.fold - 5.0 - v) / 4.0)) * (1.0 - smoothstep((v - b.nose - 3.0) / 4.0))
    }

    fn movement_in(k: usize, b: &Base, p: V3, w: f64) -> V3 {
        let (x, y) = (p[0], p[1]);
        let ax = x.abs();
        let a = ax / b.corner;
        let sx = if x >= 0.0 { 1.0 } else { -1.0 };
        let v = y - b.line_y(x);
        // round the corner the corner fields are flat for `FLAT` mm each way, so a head whose corner lies elsewhere than the base
        // head's still moves its corner as one piece; past that every movement fades out over 20 mm
        let past = 1.0 - smoothstep((ax - b.corner - FLAT) / 20.0);
        // across: the lips' middle part, fading to the corners
        let core = 1.0 - smoothstep((a - 0.55) / 0.45);
        let wide = 1.0 - smoothstep((a - 0.75) / 0.35);
        let inner = b.corner - FLAT;
        // the corners: rising from a third of the way out to `FLAT` mm short of the corner
        let corner = smoothstep((ax - 0.3 * b.corner) / (inner - 0.3 * b.corner)) * past;
        let (cu, cl) = (b.at(&b.upper, x) - b.line_y(x), b.line_y(x) - b.at(&b.lower, x));
        let (bu, bl) = ((b.at(&b.border_up, x) - b.line_y(x)).max(cu + 0.5), (b.line_y(x) - b.at(&b.border_down, x)).max(cl + 0.5));
        let (nu, fl) = ((b.nose - b.line_y(0.0)).max(bu + 2.0), (b.line_y(0.0) - b.fold).max(bl + 2.0));
        match k {
            // width: the corners move out along the mouth, the middle stays; the move follows the face's turn backward
            0 => {
                // the width's move spreads further up and down and past the corner than the other fields, so a wide move shears
                // the cheek gently
                let e = 1.0 - smoothstep((v.abs() - 6.0) / 22.0);
                // the lips stretch evenly from the middle to the corners (a move after the smoothing keeps that shape), and the
                // cheek past the corners gives way over 32 mm
                let m = (ax / b.corner).min(1.0) * (1.0 - smoothstep((ax - b.corner - FLAT) / 32.0));
                // the face's turn backward, read over 4 mm and held from 3 mm short of the corner on, so the corner's tip moves as
                // one piece and its thin triangles do not turn over
                let a0 = ax.min(b.corner - 3.0).max(2.0);
                let slope = ((b.line_z(a0 + 2.0) - b.line_z(a0 - 2.0)) / 4.0).clamp(-2.0, 2.0);
                let dx = sx * m * e;
                [dx, 0.0, slope * m * e]
            }
            1 => [0.0, 0.0, -corner * (1.0 - smoothstep((v.abs() - 3.0) / 10.0))],
            2 => [0.0, corner * (1.0 - smoothstep((v.abs() - 3.0) / 10.0)), 0.0],
            // fullness: the lip comes forward from the line to its crest, fading out by 3 mm past its border
            3 => {
                let h = if v < 0.0 { 1.0 - smoothstep(-v / 3.0) } else if v <= cu { 1.0 } else { 1.0 - smoothstep((v - cu) / (bu - cu + 3.0)) };
                [0.0, 0.0, w * core * past * h]
            }
            4 => {
                let h = if v > 0.0 { 1.0 - smoothstep(v / 3.0) } else if -v <= cl { 1.0 } else { 1.0 - smoothstep((-v - cl) / (bl - cl + 3.0)) };
                [0.0, 0.0, (1.0 - w) * core * past * h]
            }
            // height: the border moves 1 mm, the line stays, and the skin up to the nose's base (down to the fold) gives way
            5 => {
                let h = if v <= 0.0 { 0.0 } else if v <= bu { v / bu } else { 1.0 - smoothstep((v - bu) / (nu - bu)) };
                [0.0, w * wide * past * h, 0.0]
            }
            6 => {
                let h = if v >= 0.0 { 0.0 } else if -v <= bl { -v / bl } else { 1.0 - smoothstep((-v - bl) / (fl - bl)) };
                [0.0, -(1.0 - w) * wide * past * h, 0.0]
            }
            // the bow: along the upper border the lip comes forward at the two peaks and goes back at the dip between them, so the
            // border (where the lip has fallen back half way) rises at the peaks and sinks in the middle
            7 => {
                let bow = (-((ax - 6.0) / 3.0).powi(2)).exp() - 1.5 * (-(x / 3.0).powi(2)).exp();
                let g = (-((v - bu) / 3.0).powi(2)).exp();
                [0.0, 0.0, w * bow * g]
            }
            // the opening: the skin within about 2 mm of the line goes back 1 mm at the line, on both lips, fading toward the corners
            8 => [0.0, 0.0, -core * past * (-(v / 2.0).powi(2)).exp()],
            // the lower lip's roll: the lower lip between its crest and the line goes back 1 mm half way between them. Its crest, the
            // most forward place, then moves down away from the line, and the lip takes longer to turn into the mouth from it
            9 => {
                let t = if v < 0.0 && cl > 0.0 { (-v / cl).min(1.5) } else { 0.0 };
                let h = (std::f64::consts::PI * (1.0 - t).clamp(0.0, 1.0)).sin().powi(2);
                [0.0, 0.0, -(1.0 - w) * core * past * h]
            }
            // the lower lip's ends: from 45% of the way to the corner outward, the lower border rises 1 mm toward the line, as Lower
            // lip height lowers it, so the lip thins into its corners; the line itself stays
            10 => {
                // the move fades out over the last few mm before the corner, where the lip is already thin and its triangles are
                // too small (a quarter of a mm on old_w_f) to take an uneven move
                let tip = 1.0 - smoothstep((ax - b.corner + ENDS_TIP) / (ENDS_TIP - 1.0));
                let ends = smoothstep((a - 0.45) / 0.4) * past * tip;
                let h = if v >= 0.0 { 0.0 } else if -v <= bl { -v / bl } else { 1.0 - smoothstep((-v - bl) / (fl - bl)) };
                [0.0, (1.0 - w) * ends * h, 0.0]
            }
            // the line's curve: the line between the lips rises 1 mm at `CURVE_PEAK` of the way to the corner, and not at all at the
            // middle or in the last `ENDS_TIP` mm before the corner, where the triangles are too small to take an uneven move, so it
            // bends the line without moving its ends (Mouth corner height moves the corners). Each lip
            // moves as one piece from the line to its crest, so its roll and the opening keep their shape, and the move fades out from
            // the crest to `CURVE_PAST` past the border, so the borders move little and one lip grows as the other shrinks
            11 => {
                let end = 1.0 - ENDS_TIP / b.corner;
                let t = ((a - CURVE_STILL) / (end - CURVE_STILL)).clamp(0.0, 1.0);
                let bend = (std::f64::consts::PI * t.powf(0.5f64.ln() / ((CURVE_PEAK - CURVE_STILL) / (end - CURVE_STILL)).ln())).sin().powi(2);
                // the lining that curls into the mouth behind the line moves fully, however far it hangs below or above the line:
                // faded like the lip's outside, it sheared against the lining beside it and turned triangles at the slider's ends
                let inside = 1.0 - smoothstep((p[2] - (b.line_z(x) - 2.0)) / 2.0);
                let h = if v >= 0.0 { 1.0 - smoothstep((v - cu) / (bu - cu + CURVE_PAST)) } else { 1.0 - smoothstep((-v - cl) / (bl - cl + CURVE_PAST)) };
                [0.0, bend * h.max(inside), 0.0]
            }
            _ => [0.0; 3],
        }
    }

    /// The lip sliders as a set, made on `base` (the smoothed base head, metres). Each slider moves 1 mm of its measure per unit,
    /// roughly; the solve and the ranges take care of the rest. Hidden vertices (the mouth's inside) follow their nearest skin, fading
    /// out from 4 to 12 mm behind the line between the lips.
    pub fn make(mesh: &HeadMesh, base: &[V3]) -> crate::set::SliderSet {
        let frame = crate::measure::Frame::head();
        let local: Vec<V3> = base.iter().map(|&p| frame.local(p)).collect();
        let lips = measure(&tools::local(&local, &mesh.triangles)).expect("the base head's lips");
        let b = Base::new(&lips);
        let q = mesh.merge(&local);
        let share = upper_share(mesh, &q, &b);
        let mut sliders = Vec::new();
        for (k, (name, key, hint)) in SLIDERS.iter().enumerate() {
            let mut m: Vec<V3> = (0..q.len()).map(|g| if mesh.hidden[g] { [0.0; 3] } else { movement(k, &b, q[g], share[g]) }).collect();
            // three passes of smoothing over the skin, so no movement has a kink (one for the bow, which is narrow, and none for the line's
            // curve, which is smooth by its own formula and whose still middle the smoothing would move)
            for _ in 0..match k { 7 => 1, 11 => 0, _ => 3 } {
                let prev = m.clone();
                for g in 0..q.len() {
                    if mesh.hidden[g] {
                        continue;
                    }
                    let nb: Vec<usize> = mesh.neighbours_of(g).iter().map(|&j| j as usize).filter(|&j| !mesh.hidden[j]).collect();
                    if nb.is_empty() {
                        continue;
                    }
                    let mut s = [0.0; 3];
                    for &j in &nb {
                        s = crate::add(s, prev[j]);
                    }
                    m[g] = crate::add(crate::scale(prev[g], 0.5), crate::scale(s, 0.5 / nb.len() as f64));
                }
            }
            // Mouth line curve moves the hidden vertices of the mouth's inside (a closed bag that meets the skin only at the lips) by
            // its own formula at their place and at any depth, like the lining beside them: copied from their nearest skin, those at
            // the seam took the move of the lip's outside, and faded with depth they lagged behind the lining, and the seam sheared.
            // The insides of the nostrils and the eyes stay: the move fades out from 8 to 4 mm under the nose's base. The bag's thin
            // triangles take the bend's steep rise near the middle badly, so the move is smoothed over the hidden vertices under the
            // nose alone, the skin and the still middle (seen through the slit by the middle profile) held, `CURVE_INSIDE_PASSES`
            // times.
            if k == 11 {
                for g in (0..q.len()).filter(|&g| mesh.hidden[g]) {
                    let below_nose = 1.0 - smoothstep((q[g][1] - (b.nose - 8.0)) / 4.0);
                    m[g] = crate::scale(movement_in(k, &b, q[g], share[g]), heights(&b, q[g][1]) * below_nose);
                }
                for _ in 0..CURVE_INSIDE_PASSES {
                    let prev = m.clone();
                    for g in (0..q.len()).filter(|&g| mesh.hidden[g] && q[g][1] < b.nose - 4.0 && q[g][0].abs() > CURVE_STILL * b.corner) {
                        let nb = mesh.neighbours_of(g);
                        if nb.is_empty() {
                            continue;
                        }
                        let mut s = [0.0; 3];
                        for &j in nb {
                            s = crate::add(s, prev[j as usize]);
                        }
                        m[g] = crate::add(crate::scale(prev[g], 0.5), crate::scale(s, 0.5 / nb.len() as f64));
                    }
                }
            }
            let all = if k == 11 { mesh.group.iter().map(|&g| m[g as usize]).collect() } else { mesh.expand(&m) };
            let mut vertices = Vec::new();
            let mut moves = Vec::new();
            for (i, d) in all.iter().enumerate() {
                // the vertices the smoothing keeps still move too: the lining of the mouth's corners is kept, and a corner whose
                // lining stays behind tears open
                let d = *d;
                if crate::length(d) < 1e-4 {
                    continue;
                }
                let w = crate::sub(frame.world(crate::add(local[i], d)), frame.world(local[i]));
                vertices.push(i as u32);
                moves.extend(w.map(|c| c as f32));
            }
            sliders.push(crate::set::Slider {
                name: name.to_string(),
                kind: if AFTER[k] { "after" } else { "proportion" }.into(),
                zone: "mouth".into(),
                unit: "1 mm".into(),
                low: if std::env::var("LIPS_PLAYER").is_ok() { PLAYER_RANGES[k].0 } else { RANGES[k].0 },
                high: if std::env::var("LIPS_PLAYER").is_ok() { PLAYER_RANGES[k].1 } else { RANGES[k].1 },
                vertices,
                moves,
                hint: hint.to_string(),
                measure: key.to_string(),
                keys: Vec::new(),
                group: "lips".into(),
                extend: false,
            });
        }
        crate::set::SliderSet { vertex_count: base.len(), sliders, fields: Vec::new() }
    }
}

pub mod tools {
    use super::*;
    use crate::heads::{parallel, threads};
    use crate::mesh::input::Input;
    use crate::under_jaw::tools::{kotor_bare, names};
    use serde_json::json;
    use std::path::Path;

    /// Viewer 2's live head as it builds it today, with the eye opening on the curve: the five features' sets merged, built on
    /// `starts_all.bin` with each head's solved values (the `page_curve.json` files where the curve has them).
    pub struct Live {
        pub mesh: crate::mesh::HeadMesh,
        pub frame: crate::measure::Frame,
        pub smoother: head_shape::smooth::Smoother,
        pub set: crate::set::SliderSet,
        pub names: Vec<String>,
        starts: Vec<f32>,
        values: Vec<Vec<f64>>,
        pub lips_first: usize,
    }

    /// Viewer 2's feature list, which names each feature's slider and page files, read from the live page itself so that a feature
    /// that moves to new files is followed at once.
    const VIEWER_SLIDERS_JS: &str = "/Users/david/.claude/tools/likeness-fit/hq/viewer2/sliders.js";

    /// The slider and page files of every feature viewer 2 builds, the lips left out (they are added by `with_lips`).
    fn feature_files() -> Vec<(String, String)> {
        let text = std::fs::read_to_string(VIEWER_SLIDERS_JS).unwrap_or_else(|e| panic!("{VIEWER_SLIDERS_JS}: {e}"));
        let field = |line: &str, key: &str| -> Option<String> {
            let at = line.find(&format!("{key}: \""))? + key.len() + 3;
            Some(line[at..].split('"').next()?.to_string())
        };
        let files: Vec<(String, String)> = text
            .lines()
            .filter(|l| l.contains("key: \"") && l.contains("sliders: \"") && !l.contains("key: \"lips\""))
            .filter_map(|l| Some((field(l, "sliders")?, field(l, "page")?)))
            .collect();
        assert!(files.len() >= 6, "{VIEWER_SLIDERS_JS}: only {} features read", files.len());
        files
    }

    impl Live {
        pub fn load(input: &Input, data: &Path) -> Self {
            let web = data.join("web");
            let mesh = input.head_mesh();
            let read = |f: &str| std::fs::read_to_string(web.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
            let heads: serde_json::Value = serde_json::from_str(&read("heads.json")).unwrap();
            let names: Vec<String> = heads.as_array().unwrap().iter().map(|h| h["name"].as_str().unwrap().to_string()).collect();
            let mut sets = Vec::new();
            let mut values = vec![Vec::new(); names.len()];
            for (sf, pf) in feature_files() {
                let (sf, pf) = (sf.as_str(), pf.as_str());
                let text = read(sf);
                let set: crate::set::SliderSet = serde_json::from_str(&text).unwrap();
                let raw: serde_json::Value = serde_json::from_str(&text).unwrap();
                // a curve slider rests at its middle, every other slider at 0 (as `sliders.js` sets `zero`)
                let zero: Vec<f64> = raw["sliders"].as_array().unwrap().iter().map(|s| if s["kind"] == "curve" { s["mid"].as_f64().unwrap_or(0.0) } else { 0.0 }).collect();
                let page: serde_json::Value = serde_json::from_str(&read(pf)).unwrap();
                let count = set.sliders.len();
                let last = page["counts"].as_array().and_then(|c| c.last()).map(|c| c.to_string()).unwrap_or_default();
                let order: Option<Vec<Option<usize>>> = page["sliders"]
                    .as_array()
                    .map(|a| a.iter().map(|x| set.sliders.iter().position(|sl| x["name"].as_str() == Some(sl.name.as_str()))).collect());
                for (i, name) in names.iter().enumerate() {
                    let mut out = zero.clone();
                    if let Some(h) = page["heads"].as_array().unwrap().iter().find(|h| h["name"].as_str() == Some(name.as_str())) {
                        let s = if h["solved"]["full"].is_object() { &h["solved"]["full"] } else { &h["solved"]["held_out"] };
                        if let Some(v) = s["counts"][&last]["values"].as_array() {
                            for (k, x) in v.iter().enumerate() {
                                let j = order.as_ref().map_or(Some(k), |o| o.get(k).copied().flatten());
                                if let Some(j) = j.filter(|&j| j < count) {
                                    out[j] = x.as_f64().unwrap_or(0.0);
                                }
                            }
                        }
                    }
                    values[i].extend(out);
                }
                sets.push(set);
            }
            let set = crate::set::SliderSet::merge(&sets);
            let f32s = |f: &str| -> Vec<f32> { std::fs::read(web.join(f)).unwrap().chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect() };
            let base: Vec<V3> = f32s("base.bin").chunks_exact(3).map(|c| [c[0] as f64, c[1] as f64, c[2] as f64]).collect();
            crate::eye_curves::init(&base, &mesh.triangles);
            crate::set::init_mesh(&mesh.triangles, &mesh.keep);
            crate::set::init_curve(mesh.group.clone(), mesh.first.clone(), mesh.hidden.clone());
            let smoother = crate::set::smoother(&base, &mesh.triangles, &mesh.keep);
            let lips_first = set.sliders.len();
            Self { frame: crate::measure::Frame::head(), starts: f32s("starts_all.bin"), mesh, smoother, set, names, values, lips_first }
        }

        pub fn index(&self, name: &str) -> usize {
            self.names.iter().position(|n| n == name).unwrap_or_else(|| panic!("no head {name}"))
        }

        /// A head's live slider values.
        pub fn values(&self, name: &str) -> Vec<f64> {
            self.values[self.index(name)].clone()
        }

        /// A head built from its start shape and `values`, in metres.
        pub fn build(&self, name: &str, values: &[f64]) -> Vec<V3> {
            let i = self.index(name);
            let n = self.mesh.base.len();
            let start: Vec<V3> = self.starts[i * n * 3..(i + 1) * n * 3].chunks_exact(3).map(|c| [c[0] as f64, c[1] as f64, c[2] as f64]).collect();
            self.set.build(&self.smoother, &start, values)
        }

        /// The live head in metres.
        pub fn live(&self, name: &str) -> Vec<V3> {
            self.build(name, &self.values[self.index(name)])
        }

        /// Adds the lip sliders after the live ones: a head's values are then its live values followed by its lip values.
        pub fn with_lips(&mut self, lips: &crate::set::SliderSet) {
            self.lips_first = self.set.sliders.len();
            self.set = crate::set::SliderSet::merge(&[self.set.clone(), lips.clone()]);
        }

        /// A head built with its live values and the lip values `lips`, in the frame of the eyes (mm).
        pub fn with(&self, name: &str, lips: &[f64]) -> Vec<V3> {
            let mut v = self.values[self.index(name)].clone();
            v.truncate(self.lips_first);
            let count = self.set.sliders.len() - self.lips_first;
            // a list of lip values whose length differs from the lip sliders' count was made for another set of sliders, and its
            // values would land on the wrong sliders, so it stops the run. LIPS_PAD=1 pads a shorter list with 0 on purpose, for a
            // page solved before a lip slider was added.
            if lips.len() != count && !(lips.len() < count && std::env::var("LIPS_PAD").is_ok()) {
                panic!("{name}: {} lip values for {count} lip sliders. The values were made for another set of sliders; LIPS_PAD=1 pads a shorter list with 0 on purpose.", lips.len());
            }
            v.extend_from_slice(lips);
            v.resize(self.set.sliders.len(), 0.0);
            self.build(name, &v).iter().map(|&x| self.frame.local(x)).collect()
        }

        /// The base head's start shape (unsmoothed) built with its live values (none) and `lips`.
        pub fn base_with(&self, lips: &[f64]) -> Vec<V3> {
            let mut v = vec![0.0; self.lips_first];
            v.extend_from_slice(lips);
            self.set.build(&self.smoother, &self.mesh.base, &v).iter().map(|&x| self.frame.local(x)).collect()
        }

        /// The lip sliders' ranges.
        pub fn lip_ranges(&self) -> Vec<(f64, f64)> {
            self.set.sliders[self.lips_first..].iter().map(|s| (s.low, s.high)).collect()
        }
    }

    /// The close-up shots of the mouth: from the front and from the side.
    pub const FRONT: crate::feature::Shot = crate::feature::Shot { name: "front", yaw: 0.0, pitch: 0.0, pivot: 0.0, window: [-40.0, 40.0, -120.0, -55.0] };
    pub const SIDE: crate::feature::Shot = crate::feature::Shot { name: "side", yaw: 90.0, pitch: 0.0, pivot: 0.0, window: [-25.0, 55.0, -120.0, -55.0] };
    pub const THREE: crate::feature::Shot = crate::feature::Shot { name: "three-quarter", yaw: 40.0, pitch: 0.0, pivot: 0.0, window: [-40.0, 40.0, -120.0, -55.0] };


    /// Draws a line given in a shot's two coordinates (across and up, in mm) into its picture.
    pub fn line(img: &mut image::RgbImage, shot: &crate::feature::Shot, pts: &[[f64; 2]], colour: [u8; 3], thick: i64) {
        let px = std::env::var("SLIDERS_PX").ok().and_then(|v| v.parse().ok()).unwrap_or(2.5);
        let w = shot.window;
        let put = |img: &mut image::RgbImage, p: [f64; 2]| {
            let (x, y) = ((p[0] - w[0]) * px, (w[3] - p[1]) * px);
            for dy in -thick..=thick {
                for dx in -thick..=thick {
                    let (i, j) = (x as i64 + dx, y as i64 + dy);
                    if i >= 0 && j >= 0 && (i as u32) < img.width() && (j as u32) < img.height() {
                        img.put_pixel(i as u32, j as u32, image::Rgb(colour));
                    }
                }
            }
        };
        if pts.len() == 1 {
            put(img, pts[0]);
        }
        for s in pts.windows(2) {
            for t in 0..6 {
                let f = t as f64 / 6.0;
                put(img, [s[0][0] + f * (s[1][0] - s[0][0]), s[0][1] + f * (s[1][1] - s[0][1])]);
            }
        }
    }

    /// Draws `of`'s outlines lined up on `on`'s nose base: the front shot gets the front outline on both sides (mirrored back) and
    /// the line between the lips; the side shot gets the middle profile, and the 10 mm profiles when `sides`.
    pub fn draw_lips(front: &mut image::RgbImage, side: &mut image::RgbImage, on: &Lips, of: &Lips, colour: [u8; 3], thick: i64, sides: bool) {
        for s in 0..2 {
            let sign = if s == 0 { 1.0 } else { -1.0 };
            if let Some(o) = &of.outlines[2][s] {
                let pts: Vec<[f64; 2]> = o.iter().map(|p| [sign * p[0], p[1] + on.anchor[1]]).collect();
                line(front, &FRONT, &pts, colour, thick);
            }
            let l: Vec<[f64; 2]> = of.columns[s].iter().map(|c| [c.x, c.line[1] - of.anchor[1] + on.anchor[1]]).collect();
            line(front, &FRONT, &l, colour, 0);
        }
        let mut readings = vec![(0, 0)];
        if sides {
            readings.extend([(1, 0), (1, 1)]);
        }
        for (r, s) in readings {
            if let Some(o) = &of.outlines[r][s] {
                let pts: Vec<[f64; 2]> = o.iter().map(|p| [p[0] + on.anchor[0], p[1] + on.anchor[1]]).collect();
                line(side, &SIDE, &pts, colour, if r == 0 { thick } else { 0 });
            }
        }
    }

    /// KOTOR's lips on its own bare mesh.
    pub fn kotor(input: &Input, name: &str) -> Result<Lips, &'static str> {
        let (v, f, _) = kotor_bare(input, name);
        measure_with(&local(&v, &f), guide(input, name))
    }

    /// The guide for KOTOR's line between the lips: the lip paint's opening on our smoothed fit of that head.
    pub fn guide(input: &Input, name: &str) -> Option<f64> {
        let key = format!("heads/{name}/fit_smooth");
        if !input.has(&key) {
            return None;
        }
        let frame = crate::measure::Frame::head();
        let fit: Vec<V3> = input.points(&key).iter().map(|&p| frame.local(p)).collect();
        (fit.len() == input.head_mesh().base.len()).then(|| opening_height(&fit))
    }

    fn subdivided(input: &Input, name: &str) -> Result<Lips, &'static str> {
        let (v, f, _) = kotor_bare(input, name);
        let (sv, sf, _) = crate::checks::butterfly(&v, &f);
        let (sv, sf, _) = crate::checks::butterfly(&sv, &sf);
        measure_with(&local(&sv, &sf), guide(input, name))
    }

    pub fn pct(v: &mut [f64], q: f64) -> f64 {
        v.sort_by(f64::total_cmp);
        if v.is_empty() { f64::NAN } else { v[((v.len() - 1) as f64 * q).round() as usize] }
    }

    /// Our heads from a folder of kit-order bins (metres), in the frame of the eyes.
    pub fn ours(dir: &Path, name: &str, triangles: &[[u32; 3]]) -> Option<Lips> {
        let p = crate::chin_neck::tools::read_bin(dir, name)?;
        measure_ours(&p, triangles).ok()
    }

    /// How far past the corner the slit's end is left out of the fold count, in mm.
    const SLIT_PAST: f64 = 3.0;

    /// The triangles inside the slit between the lips on a head (local mm) whose lips are `l`: within 1.5 mm of the line's height
    /// and behind the lips' front, or facing up or down there. No one sees them, and the thin slivers there turn over under any move
    /// of one lip against the other, so the fold count leaves them out.
    pub fn slit(p: &[V3], triangles: &[[u32; 3]], l: &Lips) -> Vec<bool> {
        // the slit runs on a little past the corner, where the line sinks less than the measure's 0.3 mm
        let line_at = |x: f64| -> Option<&Column> {
            let cols = &l.columns[if x >= 0.0 { 0 } else { 1 }];
            cols.iter().min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs())).filter(|c| (c.x - x).abs() < 4.0 || (x.abs() > c.x.abs() && x.abs() - c.x.abs() < SLIT_PAST))
        };
        triangles
            .iter()
            .map(|t| {
                let c = t.map(|i| p[i as usize]);
                let m = [(c[0][0] + c[1][0] + c[2][0]) / 3.0, (c[0][1] + c[1][1] + c[2][1]) / 3.0, (c[0][2] + c[1][2] + c[2][2]) / 3.0];
                let Some(col) = line_at(m[0]) else { return false };
                if (m[1] - col.line[1]).abs() > 1.5 {
                    return false;
                }
                let n = crate::normalize(crate::cross(crate::sub(c[1], c[0]), crate::sub(c[2], c[0])));
                n[2].abs() < 0.6 || m[2] < col.upper[0].min(col.lower[0]) - 0.8
            })
            .collect()
    }

    /// Turned triangles of `built` against the checker's head, outside the slit.
    pub fn folds(checker: &crate::check::Checker, built_world: &[V3], slit: &[bool]) -> Vec<bool> {
        checker.marks(built_world).iter().zip(slit).map(|(&r, &s)| r && !s).collect()
    }

    /// Solves the 4 by 4 system `m x = b` by elimination with the largest pivot.
    fn solve4(mut m: [[f64; 4]; 4], mut b: [f64; 4]) -> [f64; 4] {
        for col in 0..4 {
            let p = (col..4).max_by(|&i, &j| m[i][col].abs().total_cmp(&m[j][col].abs())).unwrap();
            m.swap(col, p);
            b.swap(col, p);
            for row in col + 1..4 {
                let f = m[row][col] / m[col][col];
                for c in col..4 {
                    m[row][c] -= f * m[col][c];
                }
                b[row] -= f * b[col];
            }
        }
        let mut x = [0.0; 4];
        for row in (0..4).rev() {
            x[row] = (b[row] - (row + 1..4).map(|c| m[row][c] * x[c]).sum::<f64>()) / m[row][row];
        }
        x
    }

    /// Each head's lip values in a page or a solve's output.
    pub fn page_values(file: &str) -> std::collections::HashMap<String, Vec<f64>> {
        let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        d["heads"].as_array().unwrap().iter().filter_map(|h| {
            let v = h.get("values").or_else(|| h["solved"]["full"]["counts"].as_object()?.values().last()?.get("values"))?;
            Some((h["name"].as_str()?.to_string(), serde_json::from_value(v.clone()).ok()?))
        }).collect()
    }

    /// The live heads with the lip sliders of `file` (made by `make`) added.
    pub fn live_lips(input: &Input, data: &Path, file: &str) -> Live {
        let mut live = Live::load(input, data);
        let set: crate::set::SliderSet = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        live.with_lips(&set);
        live
    }

    /// Runs a command of the lips, or says it is not one: `sliders lips <command> <data> ...`.
    pub fn run(command: &str, args: &[String], data: &Path, input: &Input) -> bool {
        match command {
            // KOTOR's bare meshes and the live heads in clay, front, three-quarter and side: `look <data> <out.png> [head...]`
            "look" => {
                let out = args[4].clone();
                let heads: Vec<String> = if args.len() > 5 { args[5..].to_vec() } else { names(input) };
                let live = Live::load(input, data);
                let frame = crate::measure::Frame::head();
                let shots = [FRONT, THREE, SIDE];
                let tiles: Vec<image::RgbImage> = parallel(heads.len() * 2, threads(), |q| {
                    let name = &heads[q / 2];
                    let mut row = Vec::new();
                    if q % 2 == 0 {
                        let (v, f, _) = kotor_bare(input, name);
                        for s in &shots {
                            row.push(crate::render::clay(&v, &f, s, &[], &[]));
                        }
                        crate::render::label(&mut row[0], &format!("{} kotor", name.replace('_', " ")));
                    } else {
                        let p: Vec<V3> = live.live(name).iter().map(|&x| frame.local(x)).collect();
                        for s in &shots {
                            row.push(crate::render::clay(&p, &live.mesh.triangles, s, &[], &[]));
                        }
                        crate::render::label(&mut row[0], "live");
                    }
                    crate::render::sheet(&row, 3)
                });
                crate::render::sheet(&tiles, 4).save(&out).unwrap();
                eprintln!("wrote {out}");
                true
            }

            // KOTOR's bare mesh in clay, front and side, with KOTOR's outlines in red and ours from folders of kit-order bins (or
            // "live") over it: `overlay <data> <out.png> <columns> <label=dir|live>... -- <head>...|all`
            "overlay" => {
                let out = args[4].clone();
                let columns: usize = args[5].parse().unwrap();
                let split = args.iter().position(|a| a == "--").unwrap();
                let palette = [[255, 220, 60], [80, 230, 110], [80, 200, 255], [240, 120, 240]];
                let variants: Vec<(String, String)> = args[6..split].iter().map(|v| { let (a, b) = v.split_once('=').unwrap(); (a.to_string(), b.to_string()) }).collect();
                let heads: Vec<String> = if args[split + 1] == "all" { names(input) } else { args[split + 1..].to_vec() };
                let live = variants.iter().any(|v| v.1 == "live").then(|| Live::load(input, data));
                let mesh = input.head_mesh();
                let tiles: Vec<image::RgbImage> = parallel(heads.len(), threads(), |q| {
                    let name = &heads[q];
                    let (v, f, _) = kotor_bare(input, name);
                    let mut fr = crate::render::clay(&v, &f, &FRONT, &[], &[]);
                    let mut sd = crate::render::clay(&v, &f, &SIDE, &[], &[]);
                    let mut text = name.replace('_', " ");
                    match kotor_lips(input, name) {
                        Err(e) => text.push_str(&format!(" {e}")),
                        Ok(k) => {
                            draw_lips(&mut fr, &mut sd, &k, &k, [235, 60, 50], 1, true);
                            for (i, (label, dir)) in variants.iter().enumerate() {
                                let o = if dir == "live" {
                                    let l = live.as_ref().unwrap();
                                    let p: Vec<V3> = l.live(name).iter().map(|&x| l.frame.local(x)).collect();
                                    measure_ours(&p, &mesh.triangles).ok()
                                } else {
                                    ours(Path::new(dir), name, &mesh.triangles)
                                };
                                let Some(o) = o else { continue };
                                draw_lips(&mut fr, &mut sd, &k, &o, palette[i % 4], 0, false);
                                let g: Vec<String> = (0..READINGS.len()).map(|r| reading_gap(&k, &o, r).map_or("-".into(), |g| format!("{g:.1}"))).collect();
                                text.push_str(&format!(" {}:{}", label.chars().next().unwrap(), g.join("/")));
                            }
                        }
                    }
                    crate::render::label(&mut fr, &text);
                    crate::render::sheet(&[fr, sd], 2)
                });
                crate::render::sheet(&tiles, columns).save(&out).unwrap();
                eprintln!("wrote {out}");
                true
            }
            // the four checks (1, 3 and 4's numbers): KOTOR on its bare mesh and subdivided twice, and our heads from folders of
            // kit-order bins or "live": `checks <data> <out.json> [label=dir|live]...`
            "checks" => {
                let out = args[4].clone();
                let variants: Vec<(String, String)> = args[5..].iter().map(|v| { let (a, b) = v.split_once('=').unwrap(); (a.to_string(), b.to_string()) }).collect();
                let live = variants.iter().any(|v| v.1 == "live").then(|| Live::load(input, data));
                let mesh = input.head_mesh();
                let all = names(input);
                let rows: Vec<(String, Option<Lips>, Option<Lips>, Vec<Option<Lips>>)> = parallel(all.len(), threads(), |q| {
                    let name = &all[q];
                    let k = kotor_lips(input, name);
                    if let Err(e) = &k {
                        eprintln!("{name}: {e}");
                    }
                    let s = subdivided(input, name).ok();
                    let o = variants.iter().map(|(_, dir)| if dir == "live" {
                        let l = live.as_ref().unwrap();
                        let p: Vec<V3> = l.live(name).iter().map(|&x| l.frame.local(x)).collect();
                        measure_ours(&p, &mesh.triangles).ok()
                    } else { ours(Path::new(dir), name, &mesh.triangles) }).collect();
                    (name.clone(), k.ok(), s, o)
                });
                let mut report = serde_json::Map::new();
                for r in 0..READINGS.len() {
                    let mut wob: Vec<f64> = rows.iter().filter_map(|(_, k, s, _)| reading_gap(k.as_ref()?, s.as_ref()?, r)).collect();
                    let mut sides: Vec<f64> = rows.iter().filter_map(|(_, k, _, _)| { let k = k.as_ref()?; Some(crate::chin_neck::gap(k.outlines[r][0].as_ref()?, k.outlines[r][1].as_ref()?)) }).collect();
                    let ks: Vec<(&String, &Lips)> = rows.iter().filter_map(|(n, k, _, _)| Some((n, k.as_ref()?))).collect();
                    let mut pairs = Vec::new();
                    for i in 0..ks.len() {
                        for j in i + 1..ks.len() {
                            if let Some(g) = reading_gap(ks[i].1, ks[j].1, r) { pairs.push(g); }
                        }
                    }
                    let (mut own_sub, mut read_sub, mut own_side, mut read_side) = (0, 0, 0, 0);
                    for (n, _, s, _) in &rows {
                        let Some(s) = s else { continue };
                        if !ks.iter().any(|(m, _)| *m == n) { continue; }
                        let Some(a) = &s.outlines[r][0] else { continue };
                        read_sub += 1;
                        let best = ks.iter().filter_map(|(m, k)| Some((*m, crate::chin_neck::gap(a, k.outlines[r][0].as_ref()?)))).min_by(|a, b| a.1.total_cmp(&b.1));
                        if best.is_some_and(|b| b.0 == n) { own_sub += 1; }
                    }
                    if r > 0 {
                        for (n, k) in &ks {
                            let (Some(right), Some(_)) = (&k.outlines[r][0], &k.outlines[r][1]) else { continue };
                            read_side += 1;
                            let best = ks.iter().filter_map(|(m, o)| Some((*m, crate::chin_neck::gap(right, o.outlines[r][1].as_ref()?)))).min_by(|a, b| a.1.total_cmp(&b.1));
                            if best.is_some_and(|b| b.0 == *n) { own_side += 1; }
                        }
                    }
                    let ours_r: Vec<serde_json::Value> = variants.iter().enumerate().map(|(vi, (label, _))| {
                        let mut g: Vec<f64> = rows.iter().filter_map(|(_, k, _, o)| reading_gap(k.as_ref()?, o[vi].as_ref()?, r)).collect();
                        json!({"label": label, "heads": g.len(), "median": pct(&mut g, 0.5), "p95": pct(&mut g, 0.95)})
                    }).collect();
                    let row = json!({
                        "reading": READINGS[r], "kotor_heads": ks.len(),
                        "wobble_subdivided": {"heads": wob.len(), "median": pct(&mut wob, 0.5), "p95": pct(&mut wob, 0.95)},
                        "wobble_sides": {"heads": sides.len(), "median": pct(&mut sides, 0.5), "p95": pct(&mut sides, 0.95)},
                        "between_heads": {"pairs": pairs.len(), "p5": pct(&mut pairs, 0.05), "median": pct(&mut pairs, 0.5)},
                        "check3_subdivided_finds_itself": [own_sub, read_sub],
                        "check3_right_side_finds_own_left": [own_side, read_side],
                        "ours": ours_r,
                    });
                    println!("{row}");
                    report.insert(READINGS[r].to_string(), row);
                }
                // the proportions: wobble (subdivided, and left against right where a proportion has sides) against KOTOR's spread
                let mut props = Vec::new();
                for (i, (key, words)) in PROPORTIONS.iter().enumerate() {
                    let mut wob: Vec<f64> = rows.iter().filter_map(|(_, k, s, _)| { let d = k.as_ref()?.proportions[i] - s.as_ref()?.proportions[i]; d.is_finite().then_some(d.abs()) }).collect();
                    let mut vals: Vec<f64> = rows.iter().filter_map(|(_, k, _, _)| k.as_ref().map(|k| k.proportions[i])).filter(|v| v.is_finite()).collect();
                    let (p10, p90) = (pct(&mut vals, 0.1), pct(&mut vals, 0.9));
                    let ours_p: Vec<serde_json::Value> = variants.iter().enumerate().map(|(vi, (label, _))| {
                        let mut g: Vec<f64> = rows.iter().filter_map(|(_, k, _, o)| { let d = k.as_ref()?.proportions[i] - o[vi].as_ref()?.proportions[i]; d.is_finite().then_some(d.abs()) }).collect();
                        let mut b: Vec<f64> = rows.iter().filter_map(|(_, k, _, o)| { let d = o[vi].as_ref()?.proportions[i] - k.as_ref()?.proportions[i]; d.is_finite().then_some(d) }).collect();
                        json!({"label": label, "median_gap": pct(&mut g, 0.5), "median_bias": pct(&mut b, 0.5)})
                    }).collect();
                    let row = json!({"key": key, "words": words, "heads": vals.len(), "kotor_p10": p10, "kotor_median": pct(&mut vals, 0.5), "kotor_p90": p90, "spread": p90 - p10, "wobble_median": pct(&mut wob, 0.5), "wobble_p95": pct(&mut wob, 0.95), "ours": ours_p});
                    println!("{row}");
                    props.push(row);
                }
                let mut halves: Vec<f64> = rows.iter().filter_map(|(_, k, _, _)| { let k = k.as_ref()?; let d = 2.0 * (k.halves[0] - k.halves[1]); d.is_finite().then_some(d.abs()) }).collect();
                let row = json!({"width_left_against_right": {"median": pct(&mut halves, 0.5), "p95": pct(&mut halves, 0.95)}});
                println!("{row}");
                props.push(row);
                report.insert("proportions".into(), json!(props));
                let per_head: Vec<serde_json::Value> = rows.iter().map(|(n, k, s, o)| json!({
                    "name": n,
                    "kotor": k.as_ref().map(|k| k.proportions.clone()),
                    "subdivided": s.as_ref().map(|s| s.proportions.clone()),
                    "wobble": (0..READINGS.len()).map(|r| k.as_ref().zip(s.as_ref()).and_then(|(k, s)| reading_gap(k, s, r))).collect::<Vec<_>>(),
                    "ours": variants.iter().enumerate().map(|(vi, (label, _))| json!({"label": label, "gaps": (0..READINGS.len()).map(|r| k.as_ref().zip(o[vi].as_ref()).and_then(|(k, o)| reading_gap(k, o, r))).collect::<Vec<_>>(), "proportions": o[vi].as_ref().map(|o| o.proportions.clone())})).collect::<Vec<_>>(),
                })).collect();
                let ks: Vec<(&String, &Lips)> = rows.iter().filter_map(|(n, k, _, _)| Some((n, k.as_ref()?))).collect();
                let mut pairs: Vec<(f64, String, String)> = Vec::new();
                for i in 0..ks.len() {
                    for j in i + 1..ks.len() {
                        let g: Vec<f64> = (0..SCORED).filter_map(|r| reading_gap(ks[i].1, ks[j].1, r)).collect();
                        if g.len() == SCORED { pairs.push((g.iter().sum::<f64>() / SCORED as f64, ks[i].0.clone(), ks[j].0.clone())); }
                    }
                }
                pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
                report.insert("per_head".into(), json!(per_head));
                report.insert("most_alike".into(), json!(pairs.iter().take(6).collect::<Vec<_>>()));
                report.insert("most_different".into(), json!(pairs.iter().rev().take(6).collect::<Vec<_>>()));
                std::fs::write(&out, serde_json::to_string_pretty(&serde_json::Value::Object(report)).unwrap()).unwrap();
                eprintln!("wrote {out}");
                true
            }

            // the lip sliders made on the base head: `make <data> <out sliders.json>`
            "make" => {
                let live = Live::load(input, data);
                let base = live.smoother.smooth(&live.mesh.base, crate::set::SMOOTHING);
                let set = fields::make(&live.mesh, &base);
                for sl in &set.sliders {
                    eprintln!("{}: {} vertices", sl.name, sl.vertices.len());
                }
                std::fs::write(&args[4], serde_json::to_string(&set).unwrap()).unwrap();
                eprintln!("wrote {}", args[4]);
                true
            }
            // the lip sliders of `SLIDERS` from place `from` on, made on today's base head and added to the end of an existing set, so
            // the sliders already in it keep their movements: `append <data> <sliders.json> <from> <out.json>`
            "append" => {
                let live = Live::load(input, data);
                let base = live.smoother.smooth(&live.mesh.base, crate::set::SMOOTHING);
                let made = fields::make(&live.mesh, &base);
                let mut set: crate::set::SliderSet = serde_json::from_str(&std::fs::read_to_string(&args[4]).unwrap()).unwrap();
                let from: usize = args[5].parse().unwrap();
                assert_eq!(set.sliders.len(), from, "{} holds {} sliders, not {from}", args[4], set.sliders.len());
                for sl in &made.sliders[from..] {
                    eprintln!("{}: {} vertices", sl.name, sl.vertices.len());
                }
                set.sliders.extend(made.sliders[from..].iter().cloned());
                std::fs::write(&args[6], serde_json::to_string(&set).unwrap()).unwrap();
                eprintln!("wrote {}", args[6]);
                true
            }
            // each lip slider's effect on every measure at -2 and +2 on the heads named, as the change per unit:
            // `gain <data> <sliders.json> <head>...`
            "gain" => {
                let live = live_lips(input, data, &args[4]);
                let n = SLIDERS.len();
                for name in &args[5..] {
                    let k0 = measure_ours(&live.with(name, &vec![0.0; n]), &live.mesh.triangles).unwrap();
                    println!("{name}: {}", PROPORTIONS.iter().map(|p| p.0).collect::<Vec<_>>().join(" "));
                    for i in 0..n {
                        let at = |v: f64| { let mut x = vec![0.0; n]; x[i] = v; measure_ours(&live.with(name, &x), &live.mesh.triangles).ok() };
                        let (lo, hi) = (at(-2.0), at(2.0));
                        let row: Vec<String> = (0..PROPORTIONS.len()).map(|j| match (&lo, &hi) { (Some(a), Some(b)) => format!("{:6.2}", (b.proportions[j] - a.proportions[j]) / 4.0), _ => "  -   ".into() }).collect();
                        println!("  {:22} {}", SLIDERS[i].0, row.join(" "));
                    }
                    let _ = k0;
                }
                true
            }
            // every lip slider at both ends (and 0) on the heads named, in clay, front, three-quarter and side, with turned triangles in
            // red: `ends <data> <sliders.json> <out.png> <amount> <head>...`
            "ends" => {
                let live = live_lips(input, data, &args[4]);
                let out = args[5].clone();
                // "range" draws each slider at its own low and high ends
                let amount: f64 = args[6].parse().unwrap_or(f64::NAN);
                let heads = args[7..].to_vec();
                let n = SLIDERS.len();
                let all: Vec<u32> = (0..live.mesh.base.len() as u32).collect();
                let shots = [FRONT, THREE, SIDE];
                // LIPS_ONLY=11 draws only those sliders (by their place in `SLIDERS`)
                let only: Vec<usize> = std::env::var("LIPS_ONLY").map_or((0..n).collect(), |o| o.split(',').map(|i| i.parse().unwrap()).collect());
                let jobs: Vec<(String, usize, f64)> = heads.iter().flat_map(|h| only.iter().flat_map(move |&i| [-1.0, 1.0].map(|s| (h.clone(), i, s)))).collect();
                let tiles: Vec<image::RgbImage> = parallel(jobs.len(), threads(), |q| {
                    let (name, i, sign) = &jobs[q];
                    let zero: Vec<V3> = live.with(name, &vec![0.0; n]).iter().map(|&p| live.frame.world(p)).collect();
                    let mut x = vec![0.0; n];
                    let r = &live.set.sliders[live.lips_first + *i];
                    x[*i] = if amount.is_nan() { if *sign < 0.0 { r.low } else { r.high } } else { sign * amount };
                    let shown = x[*i];
                    let p = live.with(name, &x);
                    let world: Vec<V3> = p.iter().map(|&q| live.frame.world(q)).collect();
                    let zl: Vec<V3> = zero.iter().map(|&q| live.frame.local(q)).collect();
                    let sl = slit(&zl, &live.mesh.triangles, &measure_ours(&zl, &live.mesh.triangles).unwrap());
                    let red = folds(&crate::check::Checker::from_parts(&live.mesh.triangles, &vec![false; world.len()], &zero, &all), &world, &sl);
                    let count = red.iter().filter(|r| **r).count();
                    if count > 0 {
                        let hid = red.iter().enumerate().filter(|(_, r)| **r).filter(|(t, _)| live.mesh.triangles[*t].iter().any(|&i| live.mesh.hidden[live.mesh.group[i as usize] as usize])).count();
                        eprintln!("  of which {hid} touch a hidden vertex");
                        let at: Vec<String> = red.iter().enumerate().filter(|(_, r)| **r).take(4).map(|(t, _)| { let c = live.mesh.triangles[t].map(|i| p[i as usize]); format!("({:.1},{:.1},{:.1}){}", (c[0][0] + c[1][0] + c[2][0]) / 3.0, (c[0][1] + c[1][1] + c[2][1]) / 3.0, (c[0][2] + c[1][2] + c[2][2]) / 3.0, if std::env::var("LIPS_IDS").is_ok() { format!("{:?}", live.mesh.triangles[t]) } else { String::new() }) }).collect();
                        eprintln!("{name} {} {:+}: {count} folds at {}", SLIDERS[*i].0, shown, at.join(" "));
                    }
                    let mut row: Vec<image::RgbImage> = shots.iter().map(|s| crate::render::clay(&p, &live.mesh.triangles, s, &red, &[])).collect();
                    crate::render::label(&mut row[0], &format!("{} {} {:+} folds {count}", name.replace('_', " "), SLIDERS[*i].0, shown));
                    crate::render::sheet(&row, 3)
                });
                crate::render::sheet(&tiles, 2).save(&out).unwrap();
                eprintln!("wrote {out}");
                true
            }

            // each head solved toward KOTOR's lips with the lip sliders on top of its live values, with every turned triangle (against
            // the live head) and a moved nose base costed: `solve <data> <sliders.json> <out.json> <head>...|all`
            "solve" => {
                let live = live_lips(input, data, &args[4]);
                let out = args[5].clone();
                let heads: Vec<String> = if args[6] == "all" { names(input) } else { args[6..].to_vec() };
                let n = SLIDERS.len();
                let mut ranges = live.lip_ranges();
                // LIPS_HOLD=0,6 keeps those sliders (by their place in `SLIDERS`) at 0
                for i in std::env::var("LIPS_HOLD").unwrap_or_default().split(',').filter_map(|v| v.parse::<usize>().ok()) {
                    ranges[i] = (0.0, 0.0);
                }
                // LIPS_FROM=<page.json> starts each head from its values in that page (today's default), and the guard then refuses
                // any outline worse than at those values, not only worse than the head without lips
                let from_page = std::env::var("LIPS_FROM").ok().map(|f| page_values(&f)).unwrap_or_default();
                // LIPS_BASE=<gaps.json> (written by `gaps`) sets the outlines the guard compares against for each head: those of
                // today's default, when the sliders themselves have changed since it was solved
                let base_gaps: std::collections::HashMap<String, Vec<Option<f64>>> = std::env::var("LIPS_BASE").ok().map(|f| {
                    let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap();
                    d["heads"].as_array().unwrap().iter().filter_map(|h| Some((h["name"].as_str()?.to_string(), serde_json::from_value(h.get("gaps")?.clone()).ok()?))).collect()
                }).unwrap_or_default();
                // LIPS_TOLERANCE=1 applies decision 72's bounded tolerance (2026-11-22): an outline or an inside reading may read worse
                // by up to 2% of its own pass mark, and a lip height may pass KOTOR's by up to 0.25 mm when every outline improves
                let tolerant = std::env::var("LIPS_TOLERANCE").is_ok();
                let slack = |r: usize| if tolerant { TOLERANCE * OUTLINE_MARKS[r] } else { 0.0 };
                let all: Vec<u32> = (0..live.mesh.base.len() as u32).collect();
                let rows: Vec<serde_json::Value> = parallel(heads.len(), threads(), |q| {
                    let name = &heads[q];
                    let Ok(k) = kotor_lips(input, name) else { return json!({"name": name, "error": "KOTOR's lips cannot be read"}) };
                    // where KOTOR's lower lip runs into the chin with no fold under it (pmhc04), its lower border cannot be read, and
                    // only its paint shows the lip: the shape then keeps its lower lip's height, or the paint stretches down the chin
                    let mut start = from_page.get(name.as_str()).cloned().unwrap_or(vec![0.0; n]);
                    if start.len() != n && !(start.len() < n && std::env::var("LIPS_PAD").is_ok()) {
                        panic!("{name}: LIPS_FROM holds {} lip values for {n} lip sliders. LIPS_PAD=1 pads a shorter list with 0 on purpose.", start.len());
                    }
                    start.resize(n, 0.0);
                    let mut ranges = ranges.clone();
                    // LIPS_ONLY=8,9 solves only those sliders (by their place in `SLIDERS`) and holds the others at their start
                    if let Ok(only) = std::env::var("LIPS_ONLY") {
                        let only: Vec<usize> = only.split(',').filter_map(|v| v.parse().ok()).collect();
                        for i in (0..n).filter(|i| !only.contains(i)) {
                            ranges[i] = (start[i], start[i]);
                        }
                    }
                    if !k.proportions[2].is_finite() {
                        ranges[6] = (start[6], start[6]);
                    }
                    let zero = live.with(name, &vec![0.0; n]);
                    let zw: Vec<V3> = zero.iter().map(|&p| live.frame.world(p)).collect();
                    let checker = crate::check::Checker::from_parts(&live.mesh.triangles, &vec![false; zw.len()], &zw, &all);
                    let Ok(m0) = our_lips(name, &zero, &live.mesh.triangles) else { return json!({"name": name, "error": "our lips cannot be read"}) };
                    // LIPS_STRICT=1 counts every turned triangle, those inside the slit too
                    let sl = if std::env::var("LIPS_STRICT").is_ok() { vec![false; live.mesh.triangles.len()] } else { slit(&zero, &live.mesh.triangles, &m0) };
                    let m_start = our_lips(name, &live.with(name, &start), &live.mesh.triangles).unwrap_or_else(|_| m0.clone());
                    // a reading missing from an older `LIPS_BASE` file is compared against the better of the head without lips and the start,
                    // and the line between the lips against the start alone: it was not guarded before 2026-11-25, and round 4's corner
                    // heights bent it on many heads (pmha02 from 0.47 to 1.04 mm)
                    let live_gaps: Vec<Option<f64>> = (0..READINGS.len())
                        .map(|r| match base_gaps.get(name.as_str()).and_then(|g| g.get(r)) {
                            Some(g) => *g,
                            None if r == LINE_READING => reading_gap(&k, &m_start, r),
                            None => match (reading_gap(&k, &m0, r), reading_gap(&k, &m_start, r)) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) },
                        })
                        .collect();
                    let parts = |x: &[f64]| -> (f64, usize, Option<Lips>) {
                        let p = live.with(name, x);
                        let folds = folds(&checker, &p.iter().map(|&q| live.frame.world(q)).collect::<Vec<_>>(), &sl).iter().filter(|r| **r).count();
                        match our_lips(name, &p, &live.mesh.triangles) {
                            Ok(m) => {
                                let nose = ((m.nose[0] - m0.nose[0]).powi(2) + (m.nose[1] - m0.nose[1]).powi(2)).sqrt();
                                // an outline worse than today's costs steeply, since the guard refuses it
                                let worse: f64 = (0..READINGS.len()).map(|r| match (reading_gap(&k, &m, r), live_gaps[r]) { (Some(a), Some(b)) => (50.0 * ((a - b - slack(r)).max(0.0) / OUTLINE_MARKS[r]).powi(2)), _ => 0.0 }).sum();
                                (cost(&k, &m) + worse + (nose / 0.5).powi(2) + 3.0 * folds as f64, folds, Some(m))
                            }
                            Err(_) => (1e9, folds, None),
                        }
                    };
                    let mut x = start.clone();
                    let mut best = parts(&x).0;
                    // a coarse look at each slider over its range, then finer steps
                    for _ in 0..2 {
                        for i in 0..n {
                            for t in 0..=8 {
                                let mut y = x.clone();
                                y[i] = ranges[i].0 + (ranges[i].1 - ranges[i].0) * t as f64 / 8.0;
                                let c = parts(&y).0;
                                if c < best { best = c; x = y; }
                            }
                        }
                    }
                    for pass in 0..4 {
                        for i in 0..n {
                            let step = (ranges[i].1 - ranges[i].0) / 16.0 / 2f64.powi(pass);
                            for dir in [-1.0, 1.0] {
                                loop {
                                    let mut y = x.clone();
                                    y[i] = (x[i] + dir * step).clamp(ranges[i].0, ranges[i].1);
                                    if y[i] == x[i] { break; }
                                    let c = parts(&y).0;
                                    if c < best { best = c; x = y; } else { break; }
                                }
                            }
                        }
                    }
                    let gaps = |o: &Lips| (0..READINGS.len()).map(|r| reading_gap(&k, o, r)).collect::<Vec<_>>();
                    // the guard: of the tries below, the cheapest with no turned triangle outside the slit, no outline worse than live
                    // and no lip height past KOTOR's from the side today's head is on. The tries are shares of the move, each also
                    // with the two lip heights left out, and the whole move with one slider left out.
                    let g0 = live_gaps.clone();
                    let solved = x.clone();
                    let mut share = 0.0;
                    let mut tries: Vec<(f64, Vec<usize>)> = [1.0, 0.875, 0.75, 0.625, 0.5, 0.375, 0.25, 0.125].iter().flat_map(|&sh| [(sh, vec![]), (sh, vec![5, 6])]).collect();
                    tries.extend((0..n).map(|i| (1.0, vec![i])));
                    let mut best_try = f64::INFINITY;
                    for (sh, out) in tries {
                        let mut y: Vec<f64> = solved.iter().zip(&start).map(|(v, s)| s + (v - s) * sh).collect();
                        for &i in &out {
                            y[i] = start[i];
                        }
                        let (c, f, m) = parts(&y);
                        let Some(m) = m else { continue };
                        let g = gaps(&m);
                        let mut worse = g.iter().zip(&g0).enumerate().any(|(r, (a, b))| match (a, b) { (Some(a), Some(b)) => *a > *b + slack(r), (None, Some(_)) => true, _ => false });
                        let improves = g.iter().zip(&g0).all(|(a, b)| match (a, b) { (Some(a), Some(b)) => *a < *b, (None, Some(_)) => false, _ => true });
                        for i in [1, 2] {
                            let (kv, lv, sv) = (k.proportions[i], m_start.proportions[i], m.proportions[i]);
                            let allowed = if tolerant && improves { HEIGHT_PAST } else { 0.0 };
                            if (lv <= kv && sv > kv + allowed) || (lv >= kv && sv < kv - allowed) {
                                worse = true;
                            }
                        }
                        // the mouth's inside may not move further from KOTOR's than at the start
                        for i in 0..2 {
                            let (kv, lv, sv) = (k.inside[i], m_start.inside[i], m.inside[i]);
                            let allowed = if tolerant { TOLERANCE * INSIDE_MARKS[i] } else { 0.0 };
                            if kv.is_finite() && lv.is_finite() && (!sv.is_finite() || (sv - kv).abs() > (lv - kv).abs() + allowed + 1e-9) {
                                worse = true;
                            }
                        }
                        if f == 0 && !worse && c < best_try {
                            best_try = c;
                            share = sh;
                            x = y;
                        }
                    }
                    if share == 0.0 {
                        x = start.clone();
                    }
                    let (c1, f1, m1) = parts(&x);
                    let m1 = m1.unwrap();
                    eprintln!("{name}: cost {:.1} -> {c1:.1}, folds {f1}", cost(&k, &m0));
                    json!({"name": name, "values": x, "solved_values": solved, "share": share, "cost_live": cost(&k, &m0), "cost": c1, "folds": f1, "gaps_live": gaps(&m0), "gaps": gaps(&m1), "kotor": k.proportions, "live": m0.proportions, "solved": m1.proportions})
                });
                std::fs::write(&out, serde_json::to_string_pretty(&json!({"sliders": SLIDERS.iter().map(|s| s.0).collect::<Vec<_>>(), "heads": rows})).unwrap()).unwrap();
                eprintln!("wrote {out}");
                true
            }
            // the power of existing sliders: each head solved toward KOTOR's lips with only the sliders of the zones named, nothing
            // held: `power <data> <zones,comma> <head>...`
            "power" => {
                let zones: Vec<&str> = args[4].split(',').collect();
                let live = Live::load(input, data);
                let idx: Vec<usize> = (0..live.set.sliders.len()).filter(|&i| zones.contains(&live.set.sliders[i].zone.as_str())).collect();
                let heads = args[5..].to_vec();
                let rows: Vec<String> = parallel(heads.len(), threads(), |q| {
                    let name = &heads[q];
                    let k = kotor(input, name).unwrap();
                    let v0 = live.values(name);
                    let measure_at = |v: &[f64]| { let p: Vec<V3> = live.build(name, v).iter().map(|&x| live.frame.local(x)).collect(); measure_ours(&p, &live.mesh.triangles).ok() };
                    let f = |v: &[f64]| measure_at(v).map_or(1e9, |o| cost(&k, &o));
                    let mut v = v0.clone();
                    let mut best = f(&v);
                    for pass in 0..3 {
                        for &i in &idx {
                            let s = &live.set.sliders[i];
                            let step = (s.high - s.low) / 6.0 / 2f64.powi(pass);
                            for dir in [-1.0, 1.0] {
                                loop {
                                    let mut y = v.clone();
                                    y[i] = (v[i] + dir * step).clamp(s.low, s.high);
                                    if y[i] == v[i] { break; }
                                    let c = f(&y);
                                    if c < best { best = c; v = y; } else { break; }
                                }
                            }
                        }
                    }
                    let (a, b) = (measure_at(&v0).unwrap(), measure_at(&v).unwrap());
                    let g = |o: &Lips| (0..READINGS.len()).map(|r| reading_gap(&k, o, r).map_or("-".into(), |g| format!("{g:.2}"))).collect::<Vec<_>>().join(" ");
                    let moved: Vec<String> = idx.iter().filter(|&&i| (v[i] - v0[i]).abs() > 1e-9).map(|&i| format!("{} {:.2}->{:.2}", live.set.sliders[i].name, v0[i], v[i])).collect();
                    format!("{name}: cost {:.1} -> {:.1}; gaps live {} -> {}; width {:.1} -> {:.1} (KOTOR {:.1}); corner depth {:.1} -> {:.1} (KOTOR {:.1})\n  {}", f(&v0), best, g(&a), g(&b), a.proportions[0], b.proportions[0], k.proportions[0], a.proportions[6], b.proportions[6], k.proportions[6], moved.join(", "))
                });
                for r in rows { println!("{r}"); }
                true
            }
            // one head's lips at given lip values: gaps, proportions, cost and folds: `try <data> <sliders.json> <head> <v,v,...>`
            "try" => {
                let live = live_lips(input, data, &args[4]);
                let name = &args[5];
                let x: Vec<f64> = args[6].split(',').map(|v| v.parse().unwrap()).collect();
                let k = kotor_lips(input, name).unwrap();
                let all: Vec<u32> = (0..live.mesh.base.len() as u32).collect();
                let zero = live.with(name, &vec![0.0; x.len()]);
                let m0 = our_lips(name, &zero, &live.mesh.triangles).unwrap();
                let zw: Vec<V3> = zero.iter().map(|&p| live.frame.world(p)).collect();
                let checker = crate::check::Checker::from_parts(&live.mesh.triangles, &vec![false; zw.len()], &zw, &all);
                let sl = if std::env::var("LIPS_STRICT").is_ok() { vec![false; live.mesh.triangles.len()] } else { slit(&zero, &live.mesh.triangles, &m0) };
                let p = live.with(name, &x);
                let m = our_lips(name, &p, &live.mesh.triangles).unwrap();
                let f = folds(&checker, &p.iter().map(|&q| live.frame.world(q)).collect::<Vec<_>>(), &sl).iter().filter(|r| **r).count();
                println!("gaps {:?} cost {:.2} folds {f} nose moved {:.2} mm", (0..READINGS.len()).map(|r| reading_gap(&k, &m, r)).collect::<Vec<_>>(), cost(&k, &m), ((m.nose[0] - m0.nose[0]).powi(2) + (m.nose[1] - m0.nose[1]).powi(2)).sqrt());
                if std::env::var("LIPS_COLS").is_ok() {
                    for c in m.columns[0].iter().step_by(2).take(12) {
                        println!("  x {:4.1} line {:6.2} crest {:6.2} border {:6.2} {:6.2}", c.x, c.line[1], c.upper[1], c.border_up, c.border_down);
                    }
                }
                println!("kotor {:?}\nours  {:?}", k.proportions.iter().map(|v| (v * 100.0).round() / 100.0).collect::<Vec<_>>(), m.proportions.iter().map(|v| (v * 100.0).round() / 100.0).collect::<Vec<_>>());
                println!("inside (opening, lower roll): kotor {:.2} {:.2}, ours {:.2} {:.2}", k.inside[0], k.inside[1], m.inside[0], m.inside[1]);
                true
            }
            // one sheet per head: KOTOR, today's head and ours in clay, front and side, each with KOTOR's outlines in red and its own
            // over them (today yellow, ours green), lined up on that head's line between the lips: `sheet <data> <out prefix>
            // <today dir> <ours dir> <head>...`
            "sheet" => {
                let prefix = args[4].clone();
                let (today, new) = (Path::new(&args[5]), Path::new(&args[6]));
                let mesh = input.head_mesh();
                let frame = crate::measure::Frame::head();
                for name in &args[7..] {
                    let (v, f, _) = kotor_bare(input, name);
                    let k = kotor(input, name).unwrap();
                    let mut tiles = Vec::new();
                    let mut col = |p: &[V3], tris: &[[u32; 3]], own: Option<&Lips>, colour: [u8; 3], label: &str| {
                        let mut fr = crate::render::clay(p, tris, &FRONT, &[], &[]);
                        let mut sd = crate::render::clay(p, tris, &SIDE, &[], &[]);
                        let on = own.unwrap_or(&k);
                        draw_lips(&mut fr, &mut sd, on, &k, [235, 60, 50], 1, true);
                        if let Some(o) = own {
                            draw_lips(&mut fr, &mut sd, o, o, colour, 0, true);
                        }
                        crate::render::label(&mut fr, label);
                        tiles.push(fr);
                        tiles.push(sd);
                    };
                    col(&v, &f, None, [0, 0, 0], &format!("{} KOTOR", name.replace('_', " ")));
                    for (dir, colour, word) in [(today, [255, 220, 60], "today"), (new, [80, 230, 110], "ours")] {
                        let p: Vec<V3> = crate::chin_neck::tools::read_bin(dir, name).unwrap();
                        let o = measure_ours(&p, &mesh.triangles).unwrap();
                        let g: Vec<String> = (0..READINGS.len()).map(|r| reading_gap(&k, &o, r).map_or("-".into(), |g| format!("{g:.2}"))).collect();
                        col(&p, &mesh.triangles, Some(&o), colour, &format!("{word} {}", g.join(" ")));
                    }
                    let _ = frame;
                    // rows: front then side; columns: KOTOR, today, ours
                    let order: Vec<image::RgbImage> = [0, 2, 4, 1, 3, 5].iter().map(|&i| tiles[i].clone()).collect();
                    let out = format!("{prefix}{name}.png");
                    crate::render::sheet(&order, 3).save(&out).unwrap();
                    eprintln!("wrote {out}");
                }
                true
            }
            // the heads of a solve written as kit-order bins (metres): `bins <data> <sliders.json> <solve.json> <out dir>`; with
            // the solve "-" every head is written live (lip values 0)
            "bins" => {
                let live = live_lips(input, data, &args[4]);
                let out = Path::new(&args[6]);
                std::fs::create_dir_all(out).unwrap();
                let n = live.set.sliders.len() - live.lips_first;
                let table: std::collections::HashMap<String, Vec<f64>> = if args[5] == "-" {
                    Default::default()
                } else {
                    let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[5]).unwrap()).unwrap();
                    d["heads"].as_array().unwrap().iter().filter_map(|h| Some((h["name"].as_str()?.to_string(), serde_json::from_value(h["values"].clone()).ok()?))).collect()
                };
                let heads = live.names.clone();
                let _: Vec<()> = parallel(heads.len(), threads(), |q| {
                    let name = &heads[q];
                    let x = table.get(name).cloned().unwrap_or(vec![0.0; n]);
                    let p: Vec<V3> = live.with(name, &x).iter().map(|&q| live.frame.world(q)).collect();
                    crate::chin_neck::tools::write_bin(out, name, &p);
                });
                eprintln!("wrote {}", out.display());
                true
            }
            // every head at its lip values in a solve's output, against the same head with the lips at 0: turned triangles outside the
            // slit, turned triangles anywhere, where they are, and the outlines against KOTOR: `verify <data> <sliders.json> <solve.json>`
            "verify" => {
                let live = live_lips(input, data, &args[4]);
                let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[5]).unwrap()).unwrap();
                let table: std::collections::HashMap<String, Vec<f64>> = d["heads"].as_array().unwrap().iter().filter_map(|h| Some((h["name"].as_str()?.to_string(), serde_json::from_value(h["values"].clone()).ok()?))).collect();
                let n = SLIDERS.len();
                let all: Vec<u32> = (0..live.mesh.base.len() as u32).collect();
                let heads = live.names.clone();
                let rows: Vec<String> = parallel(heads.len(), threads(), |q| {
                    let name = &heads[q];
                    let x = table.get(name).cloned().unwrap_or(vec![0.0; n]);
                    let zero = live.with(name, &vec![0.0; n]);
                    let zw: Vec<V3> = zero.iter().map(|&p| live.frame.world(p)).collect();
                    let checker = crate::check::Checker::from_parts(&live.mesh.triangles, &vec![false; zw.len()], &zw, &all);
                    let Ok(m0) = our_lips(name, &zero, &live.mesh.triangles) else { return format!("{name}: unread") };
                    let sl = slit(&zero, &live.mesh.triangles, &m0);
                    let p = live.with(name, &x);
                    let pw: Vec<V3> = p.iter().map(|&q| live.frame.world(q)).collect();
                    let marks = checker.marks(&pw);
                    let any: Vec<usize> = marks.iter().enumerate().filter(|(_, r)| **r).map(|(t, _)| t).collect();
                    let outside = any.iter().filter(|&&t| !sl[t]).count();
                    let at: Vec<String> = any.iter().take(4).map(|&t| { let c = live.mesh.triangles[t].map(|i| p[i as usize]); format!("({:.1},{:.1},{:.1}){}", (c[0][0] + c[1][0] + c[2][0]) / 3.0, (c[0][1] + c[1][1] + c[2][1]) / 3.0, (c[0][2] + c[1][2] + c[2][2]) / 3.0, if sl[t] { "s" } else { "" }) }).collect();
                    let k = kotor_lips(input, name).ok();
                    let worse = match (&k, our_lips(name, &p, &live.mesh.triangles)) { (Some(k), Ok(m)) => (0..READINGS.len()).any(|r| match (reading_gap(k, &m, r), reading_gap(k, &m0, r)) { (Some(a), Some(b)) => a > b + 1e-9, (None, Some(_)) => true, _ => false }), _ => false };
                    format!("{name:22} turned outside slit {outside} anywhere {} faults {} worse {worse} {}", any.len(), checker.faults(&pw).total(), at.join(" "))
                });
                for r in rows { println!("{r}"); }
                true
            }
            // the mouth's inside (opening height, lower lip roll, upper lip roll) on KOTOR's meshes and on the heads of a page, in the
            // middle and 5 and 10 mm to each side, as JSON: `inside <data> <sliders.json> <page.json> <out.json>`
            // the Cupid's bow's width and the shape of the lower lip's ends, on KOTOR's painted lips and shape and on the heads of a
            // page, painted (with each head's paint values) and shaped, as JSON: `bowends <data> <sliders.json> <page.json> <prep dir>
            // <out.json>`. Per side: the bow's peak, the x of the upper border's highest place 1.5 mm out to 60% of the half width;
            // and the end's fullness, the lower lip's depth at 75% of the half width over its depth at 50%. A straight run to the
            // corner gives 0.5, a lip that bulges out to a blunt end more, one that sweeps in to a point less.
            "bowends" => {
                let live = live_lips(input, data, &args[4]);
                let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[5]).unwrap()).unwrap();
                let table: std::collections::HashMap<String, Vec<f64>> = d["heads"].as_array().unwrap().iter().filter_map(|h| {
                    let v = h.get("values").or_else(|| h["solved"]["full"]["counts"].as_object()?.values().last()?.get("values"))?;
                    Some((h["name"].as_str()?.to_string(), serde_json::from_value(v.clone()).ok()?))
                }).collect();
                let prep = Path::new(&args[6]);
                let index: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(prep.join("index.json")).unwrap()).unwrap();
                let n = SLIDERS.len();
                let heads = live.names.clone();
                // per side: the bow's peak and the end's fullness, from a border's points (x, depth from the line, positive away from
                // it). `peak` is the old reading, the highest place 1.5 mm out to 60% of the half width. `centre` is the middle of the
                // border's raised part: the mean distance from the middle over 0 to 60% of the half width, weighted by how far the border
                // rises above its own middle (the mean within 0.75 mm of x = 0), so one noisy column does not move it. `bow` is how far
                // the raised part's top rises above the middle. `end` is the old reading at single columns; `end_s1` and `end_s2` read
                // the border averaged over 1 and 2 mm each way, and `end_band` is the mean depth from 65% to 85% of the half width over
                // the mean from 40% to 60%.
                let features = |up: &[[f64; 2]], down: &[[f64; 2]], halves: [f64; 2]| -> serde_json::Value {
                    let fin = |v: f64| if v.is_finite() { Some(v) } else { None };
                    let sides: Vec<serde_json::Value> = [1.0f64, -1.0].iter().zip(halves).map(|(&s, h)| {
                        let at = |pts: &[[f64; 2]], x: f64| -> f64 {
                            let mut best = f64::NAN;
                            let mut bd = 0.6;
                            for p in pts { if (p[0] - s * x).abs() < bd { bd = (p[0] - s * x).abs(); best = p[1]; } }
                            best
                        };
                        let mean_in = |pts: &[[f64; 2]], a: f64, b: f64| -> f64 {
                            let v: Vec<f64> = pts.iter().filter(|p| p[0] * s >= a && p[0] * s <= b && p[1].is_finite()).map(|p| p[1]).collect();
                            if v.len() < 2 { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 }
                        };
                        let peak = up.iter().filter(|p| p[0] * s >= 1.5 && p[0] * s <= 0.6 * h && p[1].is_finite()).max_by(|a, b| a[1].total_cmp(&b[1])).map(|p| p[0].abs());
                        let d0 = { let v: Vec<f64> = up.iter().filter(|p| p[0].abs() <= 0.75 && p[1].is_finite()).map(|p| p[1]).collect(); if v.is_empty() { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 } };
                        let raised: Vec<(f64, f64)> = up.iter().filter(|p| p[0] * s >= 0.0 && p[0] * s <= 0.6 * h && p[1].is_finite()).map(|p| (p[0].abs(), (p[1] - d0).max(0.0))).collect();
                        let w: f64 = raised.iter().map(|r| r.1).sum();
                        let centre = if w > 0.0 { raised.iter().map(|r| r.0 * r.1).sum::<f64>() / w } else { f64::NAN };
                        let bow = mean_in(up, centre - 1.0, centre + 1.0) - d0;
                        let full = at(down, 0.75 * h) / at(down, 0.5 * h);
                        let s1 = mean_in(down, 0.75 * h - 1.0, 0.75 * h + 1.0) / mean_in(down, 0.5 * h - 1.0, 0.5 * h + 1.0);
                        let s2 = mean_in(down, 0.75 * h - 2.0, 0.75 * h + 2.0) / mean_in(down, 0.5 * h - 2.0, 0.5 * h + 2.0);
                        let band = mean_in(down, 0.65 * h, 0.85 * h) / mean_in(down, 0.4 * h, 0.6 * h);
                        json!({ "peak": peak, "centre": fin(centre), "bow": fin(bow), "end": fin(full), "end_s1": fin(s1), "end_s2": fin(s2), "end_band": fin(band), "half": h })
                    }).collect();
                    json!(sides)
                };
                let rows: Vec<serde_json::Value> = parallel(heads.len(), threads(), |q| {
                    let name = &heads[q];
                    let Ok(k) = kotor(input, name) else { return json!({ "name": name }) };
                    let line = |cols: &[Column], x: f64| cols.iter().min_by(|a, b| (a.x.abs() - x.abs()).abs().total_cmp(&(b.x.abs() - x.abs()).abs())).map_or(f64::NAN, |c| c.line[1]);
                    let shape_pts = |l: &Lips, up: bool| -> Vec<[f64; 2]> { l.columns.iter().flatten().map(|c| [c.x, if up { c.border_up - c.line[1] } else { c.line[1] - c.border_down }]).collect() };
                    let k_shape = features(&shape_pts(&k, true), &shape_pts(&k, false), k.halves);
                    // KOTOR's painted borders, read off its own texture in every column
                    let read = |ext: &str| -> Vec<f64> { std::fs::read(prep.join(format!("{name}.{ext}.f32"))).unwrap_or_default().chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f64).collect() };
                    let frame = crate::measure::Frame::head();
                    let pos: Vec<V3> = read("pos").chunks_exact(3).map(|p| frame.local([p[0], p[1], p[2]])).collect();
                    let uv: Vec<[f64; 2]> = read("uv").chunks_exact(2).map(|p| [p[0], p[1]]).collect();
                    let k_paint = index[name.as_str()]["texture"].as_str().and_then(|t| image::open(t).ok()).map(|tex| {
                        let tex = tex.to_rgb8();
                        let pc = PaintedCut { pos: &pos, uv: &uv, tex: &tex };
                        let (mut up, mut down) = (Vec::new(), Vec::new());
                        for c in k.columns.iter().flatten() {
                            if let Some(b) = pc.border(c.x, c.line[1], k.nose[1] - 1.0, 2.0) { up.push([c.x, b - c.line[1]]); }
                            if c.border_down.is_finite() {
                                if let Some(b) = pc.border_body(c.x, c.line[1], c.border_down, k.fold[1], 2.0) { down.push([c.x, c.line[1] - b]); }
                            }
                        }
                        let f = features(&up, &down, k.halves);
                        // the mouth from the front, 64 by 40 mm at 8 pixels per mm: the painted borders in green, each side's bow
                        // centre in yellow, and the lower lip at 50% and 75% of the half width in cyan
                        let line0 = k.columns[0][0].line[1];
                        let (pw, ph, ppm) = (512u32, 320u32, 8.0);
                        let mut img = image::RgbImage::from_fn(pw, ph, |i, j| {
                            let (x, y) = ((i as f64 - pw as f64 / 2.0) / ppm, line0 + (ph as f64 / 2.0 - j as f64) / ppm);
                            pc.colour(x, y).map_or(image::Rgb([20, 20, 30]), |lab| image::Rgb(head_paint::colour::lab_to_srgb(lab).map(|v| (v * 255.0).round() as u8)))
                        });
                        let mut dot = |x: f64, y: f64, c: [u8; 3], r: i64, tall: i64| {
                            let (ci, cj) = ((x * ppm + pw as f64 / 2.0) as i64, ((line0 - y) * ppm + ph as f64 / 2.0) as i64);
                            for di in -r..=r {
                                for dj in -tall..=tall {
                                    let (i, j) = (ci + di, cj + dj);
                                    if i >= 0 && j >= 0 && i < pw as i64 && j < ph as i64 { img.put_pixel(i as u32, j as u32, image::Rgb(c)); }
                                }
                            }
                        };
                        let line_at = |x: f64| k.columns.iter().flatten().min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs())).map_or(line0, |c| c.line[1]);
                        for p in &up { dot(p[0], line_at(p[0]) + p[1], [40, 255, 80], 1, 1); }
                        for p in &down { dot(p[0], line_at(p[0]) - p[1], [40, 255, 80], 1, 1); }
                        for (side, s) in [1.0f64, -1.0].iter().enumerate() {
                            if let Some(c) = f[side]["centre"].as_f64() { dot(s * c, line_at(s * c) + f[side]["bow"].as_f64().unwrap_or(0.0) + 3.0, [255, 230, 0], 0, 24); }
                            for q in [0.5, 0.75] { let x = s * q * k.halves[side]; dot(x, line_at(x) - 6.0, [0, 220, 255], 0, 30); }
                        }
                        let _ = img.save(Path::new(&args[7]).with_file_name(format!("bowends_{name}.png")));
                        f
                    });
                    let p = live.with(name, &table.get(name).cloned().unwrap_or(vec![0.0; n]));
                    let o = measure_ours(&p, &live.mesh.triangles).ok();
                    let o_shape = o.as_ref().map(|o| features(&shape_pts(o, true), &shape_pts(o, false), o.halves));
                    let o_paint = o.as_ref().and_then(|o| {
                        let [u, l] = our_paint_curves(name, &p, true)?;
                        let cols: Vec<Column> = o.columns.iter().flatten().copied().collect();
                        let up: Vec<[f64; 2]> = u.iter().map(|q| [q[0], q[1] - line(&cols, q[0])]).collect();
                        let down: Vec<[f64; 2]> = l.iter().map(|q| [q[0], line(&cols, q[0]) - q[1]]).collect();
                        let halves = [u.iter().map(|q| q[0]).fold(f64::NEG_INFINITY, f64::max), -u.iter().map(|q| q[0]).fold(f64::INFINITY, f64::min)];
                        Some(features(&up, &down, halves))
                    });
                    json!({ "name": name, "kotor_shape": k_shape, "kotor_paint": k_paint, "ours_shape": o_shape, "ours_paint": o_paint })
                });
                std::fs::write(&args[7], serde_json::to_string_pretty(&json!({ "heads": rows })).unwrap()).unwrap();
                true
            }
            // fits four of the lip paint's values per head, the Cupid's bow's height and width, the painted width and the pointed
            // corners, to where KOTOR paints its lips on its own head, with every other paint value as fitted and the shape at the page's
            // values: `paintfit <data> <sliders.json> <page.json> <prep dir> <fit.json in> <fit.json out> [head...]`. The cost compares
            // the upper border's height on the face (not above the line, which dips under the bow on many heads), lined up on the
            // middle, in mm from the middle; the lower border's depth under
            // the line as a share of its depth from 30% to 50% of the half width, against the share of the half width, where KOTOR's
            // painted lower border reads; and each painted corner's distance from the middle against KOTOR's shape's. A head whose
            // painted upper border cannot be read keeps its bow, and one whose lower border reads in too few columns keeps its corners.
            // A head whose corners lie more than 10 mm from KOTOR's keeps its width.
            "paintfit" => {
                let live = live_lips(input, data, &args[4]);
                let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[5]).unwrap()).unwrap();
                let presets: std::collections::HashMap<String, Vec<f64>> = d["heads"].as_array().unwrap().iter().filter_map(|h| {
                    let v = h.get("values").or_else(|| h["solved"]["full"]["counts"].as_object()?.values().last()?.get("values"))?;
                    Some((h["name"].as_str()?.to_string(), serde_json::from_value(v.clone()).ok()?))
                }).collect();
                let prep = Path::new(&args[6]);
                let index: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(prep.join("index.json")).unwrap()).unwrap();
                let mut fit: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[7]).unwrap()).unwrap();
                let n = SLIDERS.len();
                let heads: Vec<String> = if args.len() > 9 { args[9..].to_vec() } else { live.names.iter().filter(|h| !NOT_TARGETS.contains(&h.as_str())).cloned().collect() };
                const KEYS: [&str; 4] = ["bow_mm", "bow_width_mm", "width_mm", "corner_point_mm"];
                let rows: Vec<serde_json::Value> = parallel(heads.len(), threads(), |q| {
                    let name = &heads[q];
                    let Ok(k) = kotor(input, name) else { return json!({ "name": name, "error": "unread" }) };
                    let Some(tex) = index[name.as_str()]["texture"].as_str().and_then(|t| image::open(t).ok()) else { return json!({ "name": name, "error": "no texture" }) };
                    let tex = tex.to_rgb8();
                    let read = |ext: &str| -> Vec<f64> { std::fs::read(prep.join(format!("{name}.{ext}.f32"))).unwrap_or_default().chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f64).collect() };
                    let frame = crate::measure::Frame::head();
                    let pos: Vec<V3> = read("pos").chunks_exact(3).map(|p| frame.local([p[0], p[1], p[2]])).collect();
                    let uv: Vec<[f64; 2]> = read("uv").chunks_exact(2).map(|p| [p[0], p[1]]).collect();
                    let pc = PaintedCut { pos: &pos, uv: &uv, tex: &tex };
                    let trusted_up = !UNTRUSTED_UPPER.contains(&name.as_str());
                    let (mut up, mut down) = (Vec::new(), Vec::new());
                    for c in k.columns.iter().flatten() {
                        if trusted_up { if let Some(b) = pc.border(c.x, c.line[1], k.nose[1] - 1.0, 2.0) { up.push([c.x, b]); } }
                        if c.border_down.is_finite() { if let Some(b) = pc.border_body(c.x, c.line[1], c.border_down, k.fold[1], 2.0) { down.push([c.x, c.line[1] - b]); } }
                    }
                    let p = live.with(name, &presets.get(name).cloned().unwrap_or(vec![0.0; n]));
                    let Ok(o) = measure_ours(&p, &live.mesh.triangles) else { return json!({ "name": name, "error": "ours unread" }) };
                    let cols: Vec<Column> = o.columns.iter().flatten().copied().collect();
                    let Some(lh) = our_lip_head(&p) else { return json!({ "name": name, "error": "no lip head" }) };
                    let fitted = paint_of(name);
                    let line = |x: f64| cols.iter().min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs())).map_or(f64::NAN, |c| c.line[1]);
                    // a border's points, smoothed over 1 mm each way, as a function of x
                    let smooth = |pts: &[[f64; 2]]| -> Vec<[f64; 2]> {
                        pts.iter().map(|p| { let w: Vec<f64> = pts.iter().filter(|q| (q[0] - p[0]).abs() <= 1.0 && q[1].is_finite()).map(|q| q[1]).collect(); [p[0], w.iter().sum::<f64>() / w.len().max(1) as f64] }).collect()
                    };
                    let mid = |pts: &[[f64; 2]]| -> f64 { let v: Vec<f64> = pts.iter().filter(|p| p[0].abs() <= 0.75).map(|p| p[1]).collect(); if v.is_empty() { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 } };
                    let k_up = table(smooth(&up));
                    let k_up0 = mid(&smooth(&up));
                    // the lower border per side, as the share of the half width against the depth's share of its own 30% to 50% mean
                    let shape_of = |pts: &[[f64; 2]], halves: [f64; 2]| -> [Vec<[f64; 2]>; 2] {
                        let pts = smooth(pts);
                        [0, 1].map(|side| {
                            let s = if side == 0 { 1.0 } else { -1.0 };
                            let h = halves[side];
                            let base: Vec<f64> = pts.iter().filter(|p| p[0] * s >= 0.3 * h && p[0] * s <= 0.5 * h).map(|p| p[1]).collect();
                            if base.len() < 2 { return Vec::new(); }
                            let b = base.iter().sum::<f64>() / base.len() as f64;
                            let mut v: Vec<[f64; 2]> = pts.iter().filter(|p| p[0] * s >= 0.3 * h && p[0] * s <= h).map(|p| [p[0] * s / h, p[1] / b]).collect();
                            v.sort_by(|a, b| a[0].total_cmp(&b[0]));
                            v
                        })
                    };
                    let k_down = shape_of(&down, k.halves);
                    let k_down_f: Vec<Box<dyn Fn(f64) -> f64 + Sync>> = k_down.iter().map(|v| Box::new(table(v.iter().map(|p| [p[0] * 20.0, p[1]]).collect())) as Box<dyn Fn(f64) -> f64 + Sync>).collect();
                    let cost = |l: &head_paint::lips::Lips| -> (f64, [f64; 3]) {
                        let [u, lo] = paint_curves_on(&lh, l);
                        let our_up: Vec<[f64; 2]> = u.clone();
                        let our_down: Vec<[f64; 2]> = lo.iter().map(|q| [q[0], line(q[0]) - q[1]]).collect();
                        let halves = [u.iter().map(|q| q[0]).fold(f64::NEG_INFINITY, f64::max), -u.iter().map(|q| q[0]).fold(f64::INFINITY, f64::min)];
                        let o0 = mid(&our_up);
                        let mut g_up = Vec::new();
                        for q in &our_up {
                            if q[0].abs() > 0.6 * halves[usize::from(q[0] < 0.0)] { continue; }
                            let kv = k_up(q[0]);
                            if kv.is_finite() { g_up.push((q[1] - o0 - (kv - k_up0)).abs()); }
                        }
                        let ours_down = shape_of(&our_down, halves);
                        let mut g_down = Vec::new();
                        for side in 0..2 {
                            for q in &ours_down[side] {
                                let kv = k_down_f[side](q[0] * 20.0);
                                if kv.is_finite() { g_down.push((q[1] - kv).abs()); }
                            }
                        }
                        let g_w = 0.5 * ((halves[0] - k.halves[0]).abs() + (halves[1] - k.halves[1]).abs());
                        let m = |v: &[f64]| if v.len() < 8 { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 };
                        let gu = m(&g_up);
                        let gd = m(&g_down);
                        // the lower shape's share is scaled to mm by a typical 8 mm lower lip
                        let c = gu.max(0.0).min(9.0) * f64::from(u8::from(gu.is_finite())) + 8.0 * gd.min(1.0) * f64::from(u8::from(gd.is_finite())) + 0.3 * g_w;
                        (c, [gu, gd, g_w])
                    };
                    let mut ranges = [(-1.5, 2.0), (-4.0, 8.0), (-6.0, 6.0), (-2.0, 4.0)];
                    if up.len() < 20 { ranges[0] = (fitted.bow_mm, fitted.bow_mm); ranges[1] = (0.0, 0.0); }
                    if down.len() < 20 { ranges[3] = (0.0, 0.0); }
                    let set = |l: &mut head_paint::lips::Lips, v: [f64; 4]| { l.bow_mm = v[0]; l.bow_width_mm = v[1]; l.width_mm = v[2]; l.corner_point_mm = v[3]; };
                    let mut best = [fitted.bow_mm, 0.0, fitted.width_mm, 0.0];
                    let mut l = fitted;
                    set(&mut l, best);
                    let (before, gaps_before) = cost(&l);
                    // the corners are only pointed, never blunted: a blunter end looked boxy on every head tried, and the heads that
                    // asked for one, such as Carth, had their painted lower border misread on a shade inside the lip. A head whose lower
                    // border is more than 0.3 of its depth off keeps its corners for the same reason.
                    ranges[3] = (0.0, ranges[3].1);
                    if !gaps_before[1].is_finite() || gaps_before[1] > 0.3 { ranges[3] = (0.0, 0.0); }
                    // the painted width stays as it is unless `LIPS_FIT_WIDTH` is set: a painted corner inside the shape's corner leaves
                    // the end of the shape's lips bare, as it did on pmhc04 when the width was fitted to KOTOR's corners
                    if gaps_before[2] > 10.0 || std::env::var("LIPS_FIT_WIDTH").is_err() { ranges[2] = (fitted.width_mm, fitted.width_mm); }
                    let mut bc = before;
                    // a coarse search of the bow's width with its height, then steps on each value that halve down to 0.05
                    for bw in (-8..=16).map(|i| i as f64 * 0.5) {
                        for bh in (-3..=4).map(|i| i as f64 * 0.5) {
                            let v = [bh.clamp(ranges[0].0, ranges[0].1), bw.clamp(ranges[1].0, ranges[1].1), best[2], best[3]];
                            set(&mut l, v);
                            let c = cost(&l).0;
                            if c < bc { bc = c; best = v; }
                        }
                    }
                    let mut step = [0.5, 1.0, 1.0, 0.5];
                    for _ in 0..8 {
                        for i in 0..4 {
                            loop {
                                let mut moved = false;
                                for dir in [-1.0, 1.0] {
                                    let mut v = best;
                                    v[i] = (v[i] + dir * step[i]).clamp(ranges[i].0, ranges[i].1);
                                    set(&mut l, v);
                                    let c = cost(&l).0;
                                    if c < bc - 1e-6 { bc = c; best = v; moved = true; }
                                }
                                if !moved { break; }
                            }
                        }
                        step = step.map(|s| (s * 0.5f64).max(0.05));
                    }
                    set(&mut l, best);
                    let (after, gaps_after) = cost(&l);
                    json!({ "name": name, "values": KEYS.iter().zip(best).map(|(k, v)| (k.to_string(), json!((v * 100.0).round() / 100.0))).collect::<serde_json::Map<_, _>>(),
                        "before": { "cost": before, "upper_mm": gaps_before[0], "lower_share": gaps_before[1], "corners_mm": gaps_before[2] },
                        "after": { "cost": after, "upper_mm": gaps_after[0], "lower_share": gaps_after[1], "corners_mm": gaps_after[2] },
                        "up_read": up.len(), "down_read": down.len() })
                });
                for r in &rows {
                    let name = r["name"].as_str().unwrap();
                    if let Some(v) = r["values"].as_object() {
                        for (k, x) in v { fit["heads"][name][k] = x.clone(); }
                    }
                    let g = |w: &str, k: &str| r[w][k].as_f64().map_or("  -  ".into(), |v| format!("{v:5.2}"));
                    println!("{name:22} {} | upper {} -> {} | lower {} -> {} | corners {} -> {}", r["values"], g("before", "upper_mm"), g("after", "upper_mm"), g("before", "lower_share"), g("after", "lower_share"), g("before", "corners_mm"), g("after", "corners_mm"));
                }
                std::fs::write(&args[8], serde_json::to_string_pretty(&fit).unwrap()).unwrap();
                std::fs::write(Path::new(&args[8]).with_extension("rows.json"), serde_json::to_string_pretty(&json!({ "heads": rows })).unwrap()).unwrap();
                true
            }
            "inside" => {
                let live = live_lips(input, data, &args[4]);
                let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[5]).unwrap()).unwrap();
                let table: std::collections::HashMap<String, Vec<f64>> = d["heads"].as_array().unwrap().iter().filter_map(|h| {
                    let v = h.get("values").or_else(|| h["solved"]["full"]["counts"].as_object()?.values().last()?.get("values"))?;
                    Some((h["name"].as_str()?.to_string(), serde_json::from_value(v.clone()).ok()?))
                }).collect();
                let n = SLIDERS.len();
                let heads = live.names.clone();
                let read = |s: &Surface, l: &Lips| -> serde_json::Value {
                    let cols: Vec<serde_json::Value> = [0.0, 5.0, -5.0, 10.0, -10.0].iter().filter_map(|&x| {
                        let side = if x >= 0.0 { 0 } else { 1 };
                        let col = l.columns[side].iter().min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs())).filter(|c| (c.x - x).abs() < 0.3)?;
                        let v = inside(s, col.x, col);
                        Some(json!({ "x": x, "opening": v[0], "lower_roll": v[1], "upper_roll": v[2] }))
                    }).collect();
                    json!(cols)
                };
                let rows: Vec<serde_json::Value> = parallel(heads.len(), threads(), |q| {
                    let name = &heads[q];
                    let (v, f, _) = kotor_bare(input, name);
                    let ks = local(&v, &f);
                    let k = kotor(input, name).ok();
                    let p = live.with(name, &table.get(name).cloned().unwrap_or(vec![0.0; n]));
                    let os = local(&p, &live.mesh.triangles);
                    let o = measure_ours(&p, &live.mesh.triangles).ok();
                    json!({ "name": name, "kotor": k.map(|k| read(&ks, &k)), "ours": o.map(|o| read(&os, &o)) })
                });
                std::fs::write(&args[6], serde_json::to_string_pretty(&json!({ "heads": rows })).unwrap()).unwrap();
                true
            }
            // one head's turned triangles at given lip values, each with its corners before and after, the move of each corner, and
            // whether the corner is hidden: `turned <data> <sliders.json> <head> <v,v,...>`
            "turned" => {
                let live = live_lips(input, data, &args[4]);
                let name = &args[5];
                let x: Vec<f64> = args[6].split(',').map(|v| v.parse().unwrap()).collect();
                let all: Vec<u32> = (0..live.mesh.base.len() as u32).collect();
                let zero = live.with(name, &vec![0.0; x.len()]);
                let zw: Vec<V3> = zero.iter().map(|&p| live.frame.world(p)).collect();
                let checker = crate::check::Checker::from_parts(&live.mesh.triangles, &vec![false; zw.len()], &zw, &all);
                let p = live.with(name, &x);
                let marks = checker.marks(&p.iter().map(|&q| live.frame.world(q)).collect::<Vec<_>>());
                let merged_hidden = |i: usize| live.mesh.hidden[live.mesh.group[i] as usize];
                for (t, _) in marks.iter().enumerate().filter(|(_, r)| **r) {
                    let tri = live.mesh.triangles[t];
                    println!("triangle {t}");
                    for &i in &tri {
                        let (a, b) = (zero[i as usize], p[i as usize]);
                        println!("  v{i:5} group {:5} hidden {} before ({:6.2},{:6.2},{:6.2}) move ({:5.2},{:5.2},{:5.2})", live.mesh.group[i as usize], merged_hidden(i as usize), a[0], a[1], a[2], b[0] - a[0], b[1] - a[1], b[2] - a[2]);
                    }
                }
                true
            }
            // the lip borders of every live head read two ways, from the shading and from the lip paint's border, and how many of
            // KOTOR's columns read a border: `borders <data>`
            "borders" => {
                let live = Live::load(input, data);
                let all = names(input);
                let rows: Vec<String> = parallel(all.len(), threads(), |q| {
                    let name = &all[q];
                    let p: Vec<V3> = live.live(name).iter().map(|&x| live.frame.local(x)).collect();
                    let Ok(a) = our_lips(name, &p, &live.mesh.triangles) else { return format!("{name}: unread") };
                    let share = |l: &Lips, up: bool| { let c: Vec<&Column> = l.columns.iter().flatten().collect(); c.iter().filter(|c| if up { c.border_up } else { c.border_down }.is_finite()).count() as f64 / c.len() as f64 };
                    let k = kotor_lips(input, name).ok();
                    format!("{name:22} line ours {:6.1} paint {:6.1} kotor {:6.1} guide {:6.1} | borders read kotor {:4.2} {:4.2} ours {:4.2} {:4.2} | heights ours {:5.2} {:5.2} kotor {} | width ours {:4.1} kotor {}",
                        a.columns[0][0].line[1], opening_height(&p), k.as_ref().map_or(f64::NAN, |k| k.columns[0][0].line[1]), guide(input, name).unwrap_or(f64::NAN),
                        k.as_ref().map_or(f64::NAN, |k| share(k, true)), k.as_ref().map_or(f64::NAN, |k| share(k, false)), share(&a, true), share(&a, false),
                        a.proportions[1], a.proportions[2], k.as_ref().map_or("-".into(), |k| format!("{:5.2} {:5.2}", k.proportions[1], k.proportions[2])), a.proportions[0], k.as_ref().map_or("-".into(), |k| format!("{:4.1}", k.proportions[0])))
                });
                for r in rows { println!("{r}"); }
                true
            }
            // where KOTOR paints each lip's border against where the shape measure puts it, on KOTOR's own textured mesh, in the
            // middle and 5 and 10 mm to each side: `painted <data> <prep dir> <out.json> [head...]`. The prep dir holds each
            // head's `<name>.pos.f32` and `<name>.uv.f32` and an `index.json` naming its texture.
            "painted" => {
                let prep = Path::new(&args[4]);
                let index: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(prep.join("index.json")).unwrap()).unwrap();
                let heads: Vec<String> = if args.len() > 6 { args[6..].to_vec() } else { names(input) };
                let rows: Vec<serde_json::Value> = parallel(heads.len(), threads(), |q| {
                    let name = &heads[q];
                    let Ok(k) = kotor(input, name) else { return json!({ "name": name, "error": "unread" }) };
                    let kotor_surface = { let (v, f, _) = kotor_bare(input, name); local(&v, &f) };
                    let read = |ext: &str| -> Vec<f64> { std::fs::read(prep.join(format!("{name}.{ext}.f32"))).unwrap().chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f64).collect() };
                    let frame = crate::measure::Frame::head();
                    let pos: Vec<V3> = read("pos").chunks_exact(3).map(|p| frame.local([p[0], p[1], p[2]])).collect();
                    let uv: Vec<[f64; 2]> = read("uv").chunks_exact(2).map(|p| [p[0], p[1]]).collect();
                    let tex = image::open(index[name]["texture"].as_str().unwrap()).unwrap().to_rgb8();
                    let painted = PaintedCut { pos: &pos, uv: &uv, tex: &tex };
                    let columns: Vec<serde_json::Value> = [0.0, 5.0, -5.0, 10.0, -10.0]
                        .iter()
                        .filter_map(|&x| {
                            let side = if x >= 0.0 { 0 } else { 1 };
                            let col = k.columns[side].iter().min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs())).filter(|c| (c.x - x).abs() < 0.3)?;
                            let line = col.line[1];
                            let up = painted.border(x, line, k.nose[1] - 1.0, 2.0);
                            let down = painted.border(x, line, k.fold[1], 2.0);
                            let (steep, share) = lower_candidates(&kotor_surface, x, col);
                            Some(json!({ "x": x, "line": line, "shape_up": col.border_up - line, "shape_down": line - col.border_down,
                                "steep_down": line - steep, "f25_down": line - share[0], "fold_down": line - share[1], "hollow_down": line - share[2],
                                "paint_up": up.map(|b| b - line), "paint_down": down.map(|b| line - b), "crest_up": col.upper[1] - line, "crest_down": line - col.lower[1] }))
                        })
                        .collect();
                    // the mouth from the front, 64 by 40 mm at 8 pixels per mm, with the shape's borders in red, the paint's in green
                    // and the line in blue
                    let line0 = k.columns[0][0].line[1];
                    let (pw, ph, ppm) = (512u32, 320u32, 8.0);
                    let mut img = image::RgbImage::from_fn(pw, ph, |i, j| {
                        let (x, y) = ((i as f64 - pw as f64 / 2.0) / ppm, line0 + (ph as f64 / 2.0 - j as f64) / ppm);
                        painted.colour(x, y).map_or(image::Rgb([20, 20, 30]), |lab| image::Rgb(head_paint::colour::lab_to_srgb(lab).map(|v| (v * 255.0).round() as u8)))
                    });
                    let mut tick = |x: f64, y: f64, c: [u8; 3]| {
                        let (ci, cj) = ((x * ppm + pw as f64 / 2.0) as i64, ((line0 - y) * ppm + ph as f64 / 2.0) as i64);
                        for di in -12..=12 {
                            for dj in 0..2 {
                                let (i, j) = (ci + di, cj + dj);
                                if i >= 0 && j >= 0 && i < pw as i64 && j < ph as i64 {
                                    img.put_pixel(i as u32, j as u32, image::Rgb(c));
                                }
                            }
                        }
                    };
                    for c in &columns {
                        let (x, line) = (c["x"].as_f64().unwrap(), c["line"].as_f64().unwrap());
                        tick(x, line, [60, 120, 255]);
                        tick(x, line + c["shape_up"].as_f64().unwrap_or(f64::NAN), [255, 40, 40]);
                        tick(x, line - c["shape_down"].as_f64().unwrap_or(f64::NAN), [255, 40, 40]);
                        if let Some(v) = c["paint_up"].as_f64() { tick(x, line + v, [40, 255, 80]); }
                        if let Some(v) = c["paint_down"].as_f64() { tick(x, line - v, [40, 255, 80]); }
                    }
                    let _ = img.save(Path::new(&args[5]).with_file_name(format!("painted_{name}.png")));
                    json!({ "name": name, "nose": k.nose[1] - line0, "fold": line0 - k.fold[1], "columns": columns })
                });
                std::fs::write(&args[5], serde_json::to_string_pretty(&json!({ "heads": rows })).unwrap()).unwrap();
                for r in &rows {
                    let c = r["columns"].as_array().and_then(|c| c.first());
                    let f = |key: &str| c.and_then(|c| c[key].as_f64()).map_or("   -  ".into(), |v| format!("{v:6.2}"));
                    println!("{:22} middle: upper lip shape {} paint {} | lower lip shape {} paint {}", r["name"].as_str().unwrap(), f("shape_up"), f("paint_up"), f("shape_down"), f("paint_down"));
                }
                true
            }
            // each head's lip heights in the middle, with and without the lip sliders of a page, read by the shape rule and by the lip
            // paint's own border curves (which follow the vertices, before the paint's per-head offsets):
            // `heights <data> <sliders.json> <page.json> [head...]`
            "heights" => {
                let live = live_lips(input, data, &args[4]);
                let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[5]).unwrap()).unwrap();
                let table: std::collections::HashMap<String, Vec<f64>> = d["heads"].as_array().unwrap().iter().filter_map(|h| {
                    let v = h.get("values").or_else(|| h["solved"]["full"]["counts"].as_object()?.values().last()?.get("values"))?;
                    Some((h["name"].as_str()?.to_string(), serde_json::from_value(v.clone()).ok()?))
                }).collect();
                let heads: Vec<String> = if args.len() > 6 { args[6..].to_vec() } else { live.names.clone() };
                let n = SLIDERS.len();
                let rows: Vec<String> = parallel(heads.len(), threads(), |q| {
                    let name = &heads[q];
                    let read = |p: &[V3]| -> String {
                        let [u, l, o] = our_curves(p);
                        let line = border_at(&o, 0.0);
                        let shape = measure_ours(p, &live.mesh.triangles).ok();
                        format!("shape {:5.2} {:5.2} paint {:5.2} {:5.2} width shape {:4.1} paint {:4.1}",
                            shape.as_ref().map_or(f64::NAN, |s| s.proportions[1]), shape.as_ref().map_or(f64::NAN, |s| s.proportions[2]),
                            border_at(&u, 0.0) - line, line - border_at(&l, 0.0),
                            shape.as_ref().map_or(f64::NAN, |s| s.proportions[0]), o.first().zip(o.last()).map_or(f64::NAN, |(a, b)| (a[0] - b[0]).abs()))
                    };
                    let x = table.get(name).cloned().unwrap_or(vec![0.0; n]);
                    format!("{name:22} without lips {} | with {}", read(&live.with(name, &vec![0.0; n])), read(&live.with(name, &x)))
                });
                for r in rows { println!("{r}"); }
                true
            }
            // one live head's measure with the paint's borders, and the border curves: `ourcols <data> <head>`
            "ourcols" => {
                let live = Live::load(input, data);
                let p: Vec<V3> = live.live(&args[4]).iter().map(|&x| live.frame.local(x)).collect();
                let b = our_borders(&p);
                for (i, c) in b.iter().enumerate() {
                    println!("curve {i}: {}", c.iter().step_by(3).map(|q| format!("({:.1},{:.1},{:.1})", q[0], q[1], q[2])).collect::<Vec<_>>().join(" "));
                }
                let k = measure_ours(&p, &live.mesh.triangles).unwrap();
                for c in k.columns[0].iter().step_by(4) {
                    println!("{:5.1} line {:6.1} {:5.1} up {:6.1} {:5.1} down {:6.1} {:5.1} borders {:6.1} {:6.1} valley {:4.1}", c.x, c.line[1], c.line[0], c.upper[1], c.upper[0], c.lower[1], c.lower[0], c.border_up, c.border_down, c.valley);
                }
                println!("{:?}", k.proportions);
                true
            }
            // the line between the lips seen from the front, KOTOR's and ours with the lip values of a page or a solve (0 for a slider
            // the page lacks), with their gap, as JSON lines: `lines <data> <sliders.json> <page.json> <head>...|all`
            "lines" => {
                let live = live_lips(input, data, &args[4]);
                let values = page_values(&args[5]);
                let n = live.set.sliders.len() - live.lips_first;
                let heads: Vec<String> = if args[6] == "all" { names(input) } else { args[6..].to_vec() };
                for name in &heads {
                    let mut x = values.get(name).cloned().unwrap_or_default();
                    x.resize(n, 0.0);
                    let p = live.with(name, &x);
                    let (k, o) = (kotor_lips(input, name).ok(), our_lips(name, &p, &live.mesh.triangles).ok());
                    let gap = k.as_ref().zip(o.as_ref()).and_then(|(k, o)| reading_gap(k, o, LINE_READING));
                    let line = |l: &Option<Lips>| l.as_ref().map(|l| l.outlines[LINE_READING].clone());
                    println!("{}", json!({"name": name, "gap": gap, "kotor": line(&k), "ours": line(&o)}));
                }
                true
            }
            // one head's measure, on the +x side or with "-" on the -x side: `cols <data> <head> [-]`
            "cols" => {
                let side = usize::from(args.get(5).is_some_and(|a| a == "-"));
                let k = kotor(input, &args[4]).unwrap();
                let s = subdivided(input, &args[4]).ok();
                println!("nose {:?} fold {:?}", k.nose, k.fold);
                for (i, c) in k.columns[side].iter().enumerate() {
                    let sub = s.as_ref().and_then(|s| s.columns[side].get(i)).map_or("-".into(), |d| format!("{:6.2} {:5.1}", d.line[1], d.line[0]));
                    println!("{:5.1} line {:6.2} {:5.1} subdivided {sub} up {:6.1} {:5.1} down {:6.1} {:5.1} borders {:6.1} {:6.1} valley {:4.1}", c.x, c.line[1], c.line[0], c.upper[1], c.upper[0], c.lower[1], c.lower[0], c.border_up, c.border_down, c.valley);
                }
                println!("{:?}", k.proportions);
                true
            }
            // one lip slider's movement per unit at some vertices, with each vertex's place on the smoothed base head and on a head's
            // live shape, and the base head's corner: `field <data> <sliders.json> <slider> <head> <v,v,...>`
            "field" => {
                let live = live_lips(input, data, &args[4]);
                let k: usize = args[5].parse().unwrap();
                let name = &args[6];
                let ids: Vec<u32> = args[7].split(',').map(|v| v.parse().unwrap()).collect();
                let base: Vec<V3> = live.smoother.smooth(&live.mesh.base, crate::set::SMOOTHING).iter().map(|&p| live.frame.local(p)).collect();
                let lips = measure(&tools::local(&base, &live.mesh.triangles)).expect("the base head's lips");
                println!("base corners {:.2} {:.2}", lips.halves[0], lips.halves[1]);
                let head = live.with(name, &vec![0.0; live.set.sliders.len() - live.lips_first]);
                let sl = &live.set.sliders[live.lips_first + k];
                for &i in &ids {
                    let m = sl.vertices.iter().position(|&v| v == i).map_or([0.0; 3], |j| [0, 1, 2].map(|c| sl.moves[j * 3 + c] as f64 * 1000.0));
                    let (b, h) = (base[i as usize], head[i as usize]);
                    println!("v{i:5} base ({:6.2},{:6.2},{:6.2}) {name} ({:6.2},{:6.2},{:6.2}) move ({:5.3},{:5.3},{:5.3})", b[0], b[1], b[2], h[0], h[1], h[2], m[0], m[1], m[2]);
                }
                true
            }
            // one lip slider's movement made even round each corner of the mouth: within `r0` mm of the base head's corner it becomes
            // the stretch (an affine move) that best fits it within `r1` mm, and from `r0` to `r1` it blends back into the old one. An
            // even stretch keeps every triangle's facing, however thin, where the smoothing and the mouth's lining left the old move
            // uneven by a few hundredths of a mm per unit. Every other slider is copied as it is:
            // `cornerfit <data> <sliders.json> <out.json> <slider> <r0> <r1>`. With CORNERFIT_HIDDEN=1 the stretch is fitted to the
            // skin only and replaces only the hidden vertices' move (the mouth's lining), so the skin keeps its move exactly.
            "cornerfit" => {
                let hidden_only = std::env::var("CORNERFIT_HIDDEN").is_ok();
                let live = live_lips(input, data, &args[4]);
                let mut set: crate::set::SliderSet = serde_json::from_str(&std::fs::read_to_string(&args[4]).unwrap()).unwrap();
                let k: usize = args[6].parse().unwrap();
                let (r0, r1): (f64, f64) = (args[7].parse().unwrap(), args[8].parse().unwrap());
                let base: Vec<V3> = live.smoother.smooth(&live.mesh.base, crate::set::SMOOTHING).iter().map(|&p| live.frame.local(p)).collect();
                let lips = measure(&tools::local(&base, &live.mesh.triangles)).expect("the base head's lips");
                let n = base.len();
                let sl = &mut set.sliders[k];
                let mut d = vec![[0.0f64; 3]; n];
                for (j, &v) in sl.vertices.iter().enumerate() {
                    d[v as usize] = [0, 1, 2].map(|c| sl.moves[j * 3 + c] as f64);
                }
                for s in 0..2 {
                    let last = lips.columns[s].last().expect("a column");
                    let c = [if s == 0 { 1.0 } else { -1.0 } * lips.halves[s], last.line[1], last.line[0]];
                    let near: Vec<(usize, f64)> = (0..n).map(|i| (i, crate::length(crate::sub(base[i], c)))).filter(|&(_, r)| r < r1).collect();
                    // least squares of d = A (p - c) + t over the vertices within r1, one row of A and t per component
                    let mut ata = [[0.0f64; 4]; 4];
                    let mut atb = [[0.0f64; 4]; 3];
                    let hidden = |i: usize| live.mesh.hidden[live.mesh.group[i] as usize];
                    for &(i, _) in near.iter().filter(|&&(i, _)| !hidden_only || !hidden(i)) {
                        let q = crate::sub(base[i], c);
                        let row = [q[0], q[1], q[2], 1.0];
                        for a in 0..4 {
                            for b in 0..4 {
                                ata[a][b] += row[a] * row[b];
                            }
                            for comp in 0..3 {
                                atb[comp][a] += row[a] * d[i][comp];
                            }
                        }
                    }
                    let beta: Vec<[f64; 4]> = (0..3).map(|comp| solve4(ata, atb[comp])).collect();
                    let mut worst = 0.0f64;
                    // CORNERFIT_LOCAL=<h> fits the stretch at each vertex over its neighbours within about h mm instead (weights
                    // falling off as a Gaussian of width h), so only the unevenness finer than h goes and the corner keeps its shape
                    if let Some(h) = std::env::var("CORNERFIT_LOCAL").ok().and_then(|v| v.parse::<f64>().ok()) {
                        let old = d.clone();
                        for &(i, r) in &near {
                            let mut ata = [[0.0f64; 4]; 4];
                            let mut atb = [[0.0f64; 4]; 3];
                            for (j, p) in base.iter().enumerate() {
                                let q = crate::sub(*p, base[i]);
                                let w = (-(crate::length(q) / h).powi(2)).exp();
                                if w < 1e-4 {
                                    continue;
                                }
                                let row = [q[0], q[1], q[2], 1.0];
                                for a in 0..4 {
                                    for b in 0..4 {
                                        ata[a][b] += w * row[a] * row[b];
                                    }
                                    for comp in 0..3 {
                                        atb[comp][a] += w * row[a] * old[j][comp];
                                    }
                                }
                            }
                            // a little ridge on the stretch keeps a flat or lone neighbourhood to its weighted mean
                            for a in 0..3 {
                                ata[a][a] += 1e-3 * ata[3][3];
                            }
                            let fit: V3 = [0, 1, 2].map(|comp| solve4(ata, atb[comp])[3]);
                            let t = 1.0 - crate::jaw_edge::smoothstep((r - r0) / (r1 - r0));
                            worst = worst.max(crate::length(crate::sub(fit, old[i])) * t);
                            d[i] = crate::add(crate::scale(old[i], 1.0 - t), crate::scale(fit, t));
                        }
                        eprintln!("side {s}: local fits within {h} mm, {} vertices, largest change {:.4} mm per unit", near.len(), worst * 1000.0);
                        continue;
                    }
                    for &(i, r) in near.iter().filter(|&&(i, _)| !hidden_only || hidden(i)) {
                        let q = crate::sub(base[i], c);
                        let fit: V3 = [0, 1, 2].map(|comp| beta[comp][0] * q[0] + beta[comp][1] * q[1] + beta[comp][2] * q[2] + beta[comp][3]);
                        let t = 1.0 - crate::jaw_edge::smoothstep((r - r0) / (r1 - r0));
                        worst = worst.max(crate::length(crate::sub(fit, d[i])) * t);
                        d[i] = crate::add(crate::scale(d[i], 1.0 - t), crate::scale(fit, t));
                    }
                    eprintln!("side {s}: corner ({:.2}, {:.2}, {:.2}), {} vertices, largest change {:.4} mm per unit", c[0], c[1], c[2], near.len(), worst * 1000.0);
                }
                sl.vertices.clear();
                sl.moves.clear();
                for (i, m) in d.iter().enumerate() {
                    if crate::length(*m) * 1000.0 >= 1e-4 {
                        sl.vertices.push(i as u32);
                        sl.moves.extend(m.map(|c| c as f32));
                    }
                }
                std::fs::write(&args[5], serde_json::to_string(&set).unwrap()).unwrap();
                eprintln!("wrote {}", args[5]);
                true
            }
            // where the facial hair's grid stops round the mouth against where the paint draws the lips, per head, in the mouth's frame
            // (mm). The grid's hard edge is the head's own lip borders (`LipHead`), before the paint's sliders; the painted borders are
            // `LipShape`'s. A positive gap is skin between the two that neither the lip colour nor a hair root covers:
            // `lipmargin <data> <sliders.json> <page.json> <head>...`
            "lipmargin" => {
                let live = live_lips(input, data, &args[4]);
                let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[5]).unwrap()).unwrap();
                let presets = page_presets(&d);
                for name in &args[6..] {
                    let p = live.with(name, presets.get(name.as_str()).unwrap_or_else(|| panic!("{name} has no values in {}", args[5])));
                    let head = our_lip_head(&p).unwrap_or_else(|| panic!("{name}: no lip head"));
                    let shape = head_paint::lips::LipShape::new(&paint_of(name), &head);
                    let at = |pts: &[[f64; 2]], u: f64| head_paint::lips::hermite_at(pts, u);
                    let painted = |c: &[f64], u: f64| { let i = ((u - shape.u0) / head_paint::lips::STEP_MM).round().max(0.0) as usize; c[i.min(c.len() - 1)] };
                    let half = 0.5 * (shape.corners[1][0] - shape.corners[0][0]);
                    let mut row = Vec::new();
                    for s in [-0.8, -0.6, -0.4, -0.2, 0.0, 0.2, 0.4, 0.6, 0.8] {
                        let u = s * half;
                        row.push(format!("{s:+.1}: up {:+.1} lo {:+.1}", at(&head.upper, u) - painted(&shape.upper, u), painted(&shape.lower, u) - at(&head.lower, u)));
                    }
                    println!("{name:20} grid edge outside the paint by (mm, + = bare skin): {}", row.join(" | "));
                }
                true
            }
            // KOTOR's own head seen from the front at the mouth (0.1 mm a pixel, its own texture, no light), with its painted borders as
            // read drawn on it: the upper in green, the lower in red, the shape's lower border in blue and the line between the lips in
            // yellow. `LIPS_LOOK_PROFILE=x,x,...` prints the colour down those columns: `ownlook <data> <sliders.json> <solve.json>
            // <prep dir> <out dir> <head>...`
            "ownlook" => {
                let prep = Path::new(&args[6]);
                let out = Path::new(&args[7]);
                let index: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(prep.join("index.json")).unwrap()).unwrap();
                for name in &args[8..] {
                    let k = kotor(input, name).unwrap_or_else(|e| panic!("{name}: {e}"));
                    let (pos, uv, tex) = own_cut(prep, &index, name).unwrap_or_else(|e| panic!("{name}: {e}"));
                    let pc = PaintedCut { pos: &pos, uv: &uv, tex: &tex };
                    let line0 = k.columns[0][0].line[1];
                    let half = k.halves[0].max(k.halves[1]);
                    let (x0, x1, y0, y1, px) = (-half - 6.0, half + 6.0, line0 - 16.0, line0 + 14.0, 0.1);
                    let mut img = pc.front(x0, x1, y0, y1, px);
                    let mut dot = |x: f64, y: f64, c: [u8; 3]| {
                        let (i, j) = (((x - x0) / px).round() as i64, ((y1 - y) / px).round() as i64);
                        for (di, dj) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                            let (a, b) = (i + di, j + dj);
                            if a >= 0 && b >= 0 && (a as u32) < img.width() && (b as u32) < img.height() { img.put_pixel(a as u32, b as u32, image::Rgb(c)); }
                        }
                    };
                    for c in k.columns.iter().flatten() {
                        dot(c.x, c.line[1], [255, 230, 0]);
                        if c.border_down.is_finite() { dot(c.x, c.border_down, [40, 90, 255]); }
                        if let Some(b) = pc.border(c.x, c.line[1], k.nose[1] - 1.0, 2.0) { dot(c.x, b, [0, 220, 0]); }
                        if c.border_down.is_finite() { if let Some(b) = pc.border_body(c.x, c.line[1], c.border_down, k.fold[1], 2.0) { dot(c.x, b, [255, 0, 0]); } }
                        if let Some(b) = pc.border_below(c.x, c.line[1]) { dot(c.x, b, [255, 0, 255]); }
                    }
                    let path = out.join(format!("ownlook_{name}.png"));
                    img.save(&path).unwrap();
                    eprintln!("wrote {}", path.display());
                    if let Ok(xs) = std::env::var("LIPS_LOOK_PROFILE") {
                        for x in xs.split(',').map(|s| s.parse::<f64>().unwrap()) {
                            let c = k.columns.iter().flatten().min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs())).unwrap();
                            eprintln!("{name} x {:.1}: line {:.2} shape border {:.2} fold {:.2} nose {:.2}", c.x, c.line[1], c.border_down, k.fold[1], k.nose[1]);
                            let mut y = c.line[1] - 20.0;
                            while y < k.nose[1] {
                                if let Some(l) = pc.colour(c.x, y) { eprintln!("  {:6.2} below line {:6.2}  L {:5.1} a {:5.1} b {:5.1}", y, c.line[1] - y, l[0], l[1], l[2]); }
                                y += 0.5;
                            }
                        }
                    }
                }
                true
            }
            // fits the lip paint's Cupid's bow peaks (with Cupid's bow) and its two tapers per head to KOTOR's own head: its painted
            // borders read off its own mesh and texture, the upper walking down from the nose and the lower walking up from the chin
            // (`border_below`). Both borders are compared as heights on the face, in mm, at the same share of each side's half
            // width, so a mouth narrower than KOTOR's is not asked for KOTOR's millimetres across. Heights off the line between the
            // lips would hide the Cupid's bow, because KOTOR's line dips about 1 mm in the middle on many heads. Only the middle 85%
            // of each side is read, because the borders near the corners are not readable. The three controls set the border's
            // shape, so each lip's gap is scored with its mean taken out. The border's mean height off the line is reported, and it
            // may not move further from KOTOR's by more than 0.25 mm. A head only takes values that lower its own gap, a lip
            // read in fewer than 20 columns keeps its values, a lip takes new values only for a gain of at least 0.05 mm, and the
            // heads named in `LIPS_KEEP` (comma separated) are reported but
            // keep theirs: `ownfit <data> <sliders.json> <page.json> <prep dir> <fit.json in> <fit.json out> [head...]`
            "ownfit" => {
                let live = live_lips(input, data, &args[4]);
                let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[5]).unwrap()).unwrap();
                let presets = page_presets(&d);
                let prep = Path::new(&args[6]);
                let index: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(prep.join("index.json")).unwrap()).unwrap();
                let mut fit: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[7]).unwrap()).unwrap();
                let keep: Vec<String> = std::env::var("LIPS_KEEP").map(|v| v.split(',').map(String::from).collect()).unwrap_or_default();
                let heads: Vec<String> = if args.len() > 9 { args[9..].to_vec() } else { live.names.iter().filter(|h| !NOT_TARGETS.contains(&h.as_str())).cloned().collect() };
                const REACH: f64 = 0.85;
                const SCALE: f64 = 40.0;
                let rows: Vec<serde_json::Value> = parallel(heads.len(), threads(), |q| {
                    let name = &heads[q];
                    let Ok(k) = kotor(input, name) else { return json!({ "name": name, "error": "KOTOR's lips unread" }) };
                    let (pos, uv, tex) = match own_cut(prep, &index, name) { Ok(c) => c, Err(e) => return json!({ "name": name, "error": e }) };
                    let pc = PaintedCut { pos: &pos, uv: &uv, tex: &tex };
                    let trusted_up = !UNTRUSTED_UPPER.contains(&name.as_str()) && !OWN_UPPER_MISREAD.contains(&name.as_str());
                    let trusted_lo = OWN_LOWER_READ.contains(&name.as_str());
                    // KOTOR's borders as (share of the half width, height on the face, height off the line), in mm, each height the
                    // median over 3 columns each way. The lower border's height on the face is negated, so that both lips read outward.
                    let (mut ku, mut kl) = (Vec::new(), Vec::new());
                    for c in k.columns.iter().flatten() {
                        let s = c.x / if c.x >= 0.0 { k.halves[0] } else { k.halves[1] };
                        if s.abs() > REACH { continue; }
                        if trusted_up { if let Some(b) = pc.border(c.x, c.line[1], k.nose[1] - 1.0, 2.0) { ku.push([s, b, b - c.line[1]]); } }
                        if trusted_lo { if let Some(b) = pc.border_below(c.x, c.line[1]) { kl.push([s, -b, c.line[1] - b]); } }
                    }
                    let smooth = |pts: &mut Vec<[f64; 3]>, j: usize| -> Vec<[f64; 2]> {
                        pts.sort_by(|a, b| a[0].total_cmp(&b[0]));
                        (0..pts.len()).map(|i| [pts[i][0] * SCALE, pct(&mut pts[i.saturating_sub(3)..(i + 4).min(pts.len())].iter().map(|p| p[j]).collect::<Vec<_>>(), 0.5)]).collect()
                    };
                    let (up_n, lo_n) = (ku.len(), kl.len());
                    let (k_up, k_lo) = (table(smooth(&mut ku, 1)), table(smooth(&mut kl, 1)));
                    let (k_up_line, k_lo_line) = (table(smooth(&mut ku, 2)), table(smooth(&mut kl, 2)));
                    let Some(values) = presets.get(name) else { panic!("{name} has no values in {}", args[5]) };
                    let p = live.with(name, values);
                    let Ok(o) = measure_ours(&p, &live.mesh.triangles) else { return json!({ "name": name, "error": "ours unread" }) };
                    let cols: Vec<Column> = o.columns.iter().flatten().copied().collect();
                    let line = |x: f64| cols.iter().min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs())).map_or(f64::NAN, |c| c.line[1]);
                    let Some(lh) = our_lip_head(&p) else { return json!({ "name": name, "error": "no lip head" }) };
                    let fitted = paint_of(name);
                    // per lip: the mean gap on the face once the mean is taken out (the border's shape), and the mean gap in the
                    // border's height off the line (ours minus KOTOR's)
                    let gaps = |l: &head_paint::lips::Lips| -> [[f64; 2]; 2] {
                        let [u, lo] = paint_curves_on(&lh, l);
                        let halves = [u.iter().map(|q| q[0]).fold(f64::NEG_INFINITY, f64::max), -u.iter().map(|q| q[0]).fold(f64::INFINITY, f64::min)];
                        let g = |pts: &[[f64; 2]], k: &dyn Fn(f64) -> f64, kl: &dyn Fn(f64) -> f64, sign: f64| -> [f64; 2] {
                            let (mut face, mut off) = (Vec::new(), Vec::new());
                            for q in pts {
                                let s = q[0] / if q[0] >= 0.0 { halves[0] } else { halves[1] };
                                if s.abs() > REACH { continue; }
                                let (kv, kvl) = (k(s * SCALE), kl(s * SCALE));
                                if kv.is_finite() { face.push(sign * q[1] - kv); }
                                let ours = sign * (q[1] - line(q[0]));
                                if kvl.is_finite() && ours.is_finite() { off.push(ours - kvl); }
                            }
                            if face.len() < 8 || off.is_empty() { return [f64::NAN; 2] }
                            let m = face.iter().sum::<f64>() / face.len() as f64;
                            [face.iter().map(|d| (d - m).abs()).sum::<f64>() / face.len() as f64, off.iter().sum::<f64>() / off.len() as f64]
                        };
                        [g(&u, &k_up, &k_up_line, 1.0), g(&lo, &k_lo, &k_lo_line, -1.0)]
                    };
                    let (up_ok, lo_ok) = (up_n >= 20, lo_n >= 20);
                    let before = gaps(&fitted);
                    // a lip's cost is its shape gap, or nothing when its height moves further from KOTOR's by more than 0.25 mm
                    let cost = |g: [f64; 2], b: [f64; 2]| if g[0].is_finite() && g[1].abs() <= b[1].abs() + 0.25 { g[0] } else { f64::INFINITY };
                    let mut best = fitted;
                    // LIPS_FIT_SIZE=1 fits Upper and Lower lip size instead of the border's shape: each lip's size is set so that its
                    // border's mean height off the line comes as close as it can to KOTOR's, with the shape controls as they are. A lip
                    // takes its new size only when that brings it at least 0.25 mm closer, and never one that makes its border's shape gap
                    // worse by more than 0.02 mm, because the size moves the border's middle more than its ends.
                    let size_only = std::env::var("LIPS_FIT_SIZE").is_ok();
                    if size_only {
                        for (lip, ok) in [(0usize, up_ok), (1usize, lo_ok)] {
                            if !ok || !before[lip][1].is_finite() { continue; }
                            let range = if lip == 0 { (-4.0, 4.0) } else { (-4.0, 6.0) };
                            let mut l = best;
                            let mut found = (before[lip][1].abs(), if lip == 0 { fitted.upper_mm } else { fitted.lower_mm });
                            let mut x = range.0;
                            while x <= range.1 + 1e-9 {
                                if lip == 0 { l.upper_mm = x } else { l.lower_mm = x }
                                let g = gaps(&l)[lip];
                                if g[1].is_finite() && g[1].abs() < found.0 && g[0] <= before[lip][0] + 0.02 { found = (g[1].abs(), x); }
                                x += 0.05;
                            }
                            if before[lip][1].abs() - found.0 >= 0.25 {
                                if lip == 0 { best.upper_mm = (found.1 * 100.0).round() / 100.0 } else { best.lower_mm = (found.1 * 100.0).round() / 100.0 }
                            }
                        }
                    }
                    if !size_only && up_ok && before[0][0].is_finite() {
                        let mut bc = before[0][0];
                        let mut l = fitted;
                        for sp in (0..=13).map(|i| if i == 0 { 0.0 } else { 0.2 + 0.025 * (i - 1) as f64 }) {
                            for bm in (0..=10).map(|i| i as f64 * 0.2) {
                                l.bow_peaks = sp;
                                l.bow_mm = if sp == 0.0 { fitted.bow_mm } else { bm };
                                for tu in (0..=13).map(|i| if i == 0 { 0.0 } else { 0.2 + 0.05 * (i - 1) as f64 }) {
                                    l.taper_up = tu;
                                    let c = cost(gaps(&l)[0], before[0]);
                                    if c < bc - 1e-9 { bc = c; best = l; }
                                }
                            }
                        }
                    }
                    if !size_only && lo_ok && before[1][0].is_finite() {
                        let mut bc = before[1][0];
                        let mut l = best;
                        for tl in (0..=15).map(|i| if i == 0 { 0.0 } else { 0.1 + 0.05 * (i - 1) as f64 }) {
                            l.taper_lo = tl;
                            let c = cost(gaps(&l)[1], before[1]);
                            if c < bc - 1e-9 { bc = c; best.taper_lo = tl; }
                        }
                    }
                    // a lip takes its new values only for a gain of at least 0.05 mm, because smaller gains lie under the reading's own
                    // noise and would still change the look
                    let fitted_gaps = gaps(&best);
                    if !size_only && !(before[0][0] - fitted_gaps[0][0] >= 0.05) { best.bow_peaks = fitted.bow_peaks; best.bow_mm = fitted.bow_mm; best.taper_up = fitted.taper_up; }
                    if !size_only && !(before[1][0] - fitted_gaps[1][0] >= 0.05) { best.taper_lo = fitted.taper_lo; }
                    let kept = keep.contains(name);
                    if kept { best = fitted; }
                    let after = gaps(&best);
                    // LIPS_OWN_PROFILE=1 prints both lips' heights across the mouth, ours after the fit and KOTOR's
                    if std::env::var("LIPS_OWN_PROFILE").is_ok() {
                        let [u, lo] = paint_curves_on(&lh, &best);
                        let half = |x: f64, c: &[[f64; 2]]| if x >= 0.0 { c.iter().map(|q| q[0]).fold(f64::NEG_INFINITY, f64::max) } else { -c.iter().map(|q| q[0]).fold(f64::INFINITY, f64::min) };
                        for s in [-0.85, -0.7, -0.55, -0.4, -0.25, -0.1, 0.0, 0.1, 0.25, 0.4, 0.55, 0.7, 0.85] {
                            let x = s * half(s, &u);
                            let at = |pts: &[[f64; 2]], sign: f64, off: bool| pts.iter().min_by(|a, b| (a[0] - x).abs().total_cmp(&(b[0] - x).abs())).map_or(f64::NAN, |q| sign * (q[1] - if off { line(q[0]) } else { 0.0 }));
                            eprintln!("{name} share {s:5.2}, off the line: upper ours {:5.2} KOTOR {:5.2} | lower ours {:5.2} KOTOR {:5.2} || on the face: upper ours {:6.2} KOTOR {:6.2} | lower ours {:6.2} KOTOR {:6.2}", at(&u, 1.0, true), k_up_line(s * SCALE), at(&lo, -1.0, true), k_lo_line(s * SCALE), at(&u, 1.0, false), k_up(s * SCALE), at(&lo, -1.0, false), k_lo(s * SCALE));
                        }
                    }
                    json!({ "name": name, "kept": kept,
                        "values": if size_only { json!({ "upper_mm": best.upper_mm, "lower_mm": best.lower_mm }) } else { json!({ "bow_peaks": best.bow_peaks, "bow_mm": (best.bow_mm * 100.0).round() / 100.0, "taper_up": (best.taper_up * 1000.0).round() / 1000.0, "taper_lo": (best.taper_lo * 1000.0).round() / 1000.0 }) },
                        "was": if size_only { json!({ "upper_mm": fitted.upper_mm, "lower_mm": fitted.lower_mm }) } else { json!({ "bow_peaks": fitted.bow_peaks, "bow_mm": fitted.bow_mm, "taper_up": fitted.taper_up, "taper_lo": fitted.taper_lo }) },
                        "shape_before": [before[0][0], before[1][0]], "shape_after": [after[0][0], after[1][0]],
                        "height_before": [before[0][1], before[1][1]], "height_after": [after[0][1], after[1][1]],
                        "up_read": up_n, "lo_read": lo_n })
                });
                for r in &rows {
                    let name = r["name"].as_str().unwrap();
                    if let Some(v) = r["values"].as_object() { if !r["kept"].as_bool().unwrap_or(false) { for (k, x) in v { fit["heads"][name][k] = x.clone(); } } }
                    let g = |w: &str, i: usize| r[w][i].as_f64().map_or("  -  ".into(), |v| format!("{v:5.2}"));
                    println!("{name:22} {} | shape upper {} -> {} lower {} -> {} | height upper {} -> {} lower {} -> {} | read {} {} {}{}", r["values"], g("shape_before", 0), g("shape_after", 0), g("shape_before", 1), g("shape_after", 1), g("height_before", 0), g("height_after", 0), g("height_before", 1), g("height_after", 1), r["up_read"], r["lo_read"], r["error"].as_str().unwrap_or(""), if r["kept"].as_bool().unwrap_or(false) { " (kept)" } else { "" });
                }
                std::fs::write(&args[8], serde_json::to_string_pretty(&fit).unwrap()).unwrap();
                std::fs::write(Path::new(&args[8]).with_extension("rows.json"), serde_json::to_string_pretty(&json!({ "heads": rows })).unwrap()).unwrap();
                true
            }
            // fits the lip paint's Cupid's bow peaks (with Cupid's bow) and its two tapers per head to KOTOR's skin on our own shape:
            // KOTOR's texture baked into our layout (the viewer's "KOTOR's" skin), read on our live head. Both lips' painted borders are
            // compared as heights above or below the line between the lips, in mm, with nothing lined up first. A head only takes
            // values that lower its own gap, and a lip whose border reads in fewer than 20 columns keeps its values:
            // `bakefit <data> <sliders.json> <solve.json> <bake dir> <fit.json in> <fit.json out> [head...]`
            "bakefit" => {
                let live = live_lips(input, data, &args[4]);
                let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[5]).unwrap()).unwrap();
                let presets = page_presets(&d);
                let bakes = Path::new(&args[6]);
                let mut fit: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[7]).unwrap()).unwrap();
                let n = live.set.sliders.len() - live.lips_first;
                let heads: Vec<String> = if args.len() > 9 { args[9..].to_vec() } else { live.names.iter().filter(|h| !NOT_TARGETS.contains(&h.as_str())).cloned().collect() };
                let layout = Path::new("/Users/david/.claude/tools/likeness-fit/hq/paint/live/layout");
                let u32s = |f: &str| -> Vec<u32> { std::fs::read(layout.join(f)).unwrap().chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect() };
                let (ltris, vmap) = (u32s("tris.u32"), u32s("vmap.u32"));
                let flip = std::env::var("LIPS_UV_FLIP").is_ok();
                let luv: Vec<[f64; 2]> = std::fs::read(layout.join("uv.f64")).unwrap().chunks_exact(16).map(|c| { let u = f64::from_le_bytes(c[0..8].try_into().unwrap()); let v = f64::from_le_bytes(c[8..16].try_into().unwrap()); [u, if flip { 1.0 - v } else { v }] }).collect();
                let rows: Vec<serde_json::Value> = parallel(heads.len(), threads(), |q| {
                    let name = &heads[q];
                    let Ok(tex) = image::open(bakes.join(format!("{name}_ours.jpg"))) else { return json!({ "name": name, "error": "no bake" }) };
                    let tex = tex.to_rgb8();
                    let p = live.with(name, &presets.get(name).cloned().unwrap_or(vec![0.0; n]));
                    let Ok(o) = measure_ours(&p, &live.mesh.triangles) else { return json!({ "name": name, "error": "ours unread" }) };
                    // the layout's triangles round the mouth, unindexed, on our live head
                    let line0 = o.columns[0][0].line[1];
                    let (mut pos, mut uv) = (Vec::new(), Vec::new());
                    for t in ltris.chunks_exact(3) {
                        let c: Vec<V3> = t.iter().map(|&i| p[vmap[i as usize] as usize]).collect();
                        if c.iter().any(|q| q[0].abs() > 40.0 || (q[1] - line0).abs() > 25.0) { continue; }
                        for &i in t { pos.push(p[vmap[i as usize] as usize]); uv.push(luv[i as usize]); }
                    }
                    let pc = PaintedCut { pos: &pos, uv: &uv, tex: &tex };
                    let cols: Vec<Column> = o.columns.iter().flatten().copied().collect();
                    let (mut k_up, mut k_lo) = (Vec::new(), Vec::new());
                    for c in &cols {
                        if let Some(b) = pc.border(c.x, c.line[1], o.nose[1] - 1.0, 2.0) { k_up.push([c.x, b - c.line[1]]); }
                        if c.border_down.is_finite() { if let Some(b) = pc.border_body(c.x, c.line[1], c.border_down, o.fold[1], 2.0) { k_lo.push([c.x, c.line[1] - b]); } }
                    }
                    let line = |x: f64| cols.iter().min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs())).map_or(f64::NAN, |c| c.line[1]);
                    let Some(lh) = our_lip_head(&p) else { return json!({ "name": name, "error": "no lip head" }) };
                    let fitted = paint_of(name);
                    let (ku, kl) = (table(k_up.clone()), table(k_lo.clone()));
                    let (up_ok, lo_ok) = (k_up.len() >= 20, k_lo.len() >= 20);
                    // each lip's gap over the columns where both read, in mm: the mean of the gaps once their mean is taken out (the
                    // border's shape, which these three controls set), and that mean (the border's height, which Upper and Lower lip size
                    // set and which is reported, not fitted, here)
                    let gaps4 = |l: &head_paint::lips::Lips| -> [f64; 4] {
                        let [u, lo] = paint_curves_on(&lh, l);
                        let g = |pts: &[[f64; 2]], k: &dyn Fn(f64) -> f64, sign: f64| -> [f64; 2] {
                            let v: Vec<f64> = pts.iter().filter_map(|q| { let kv = k(q[0]); let ours = sign * (q[1] - line(q[0])); (kv.is_finite() && ours.is_finite()).then(|| ours - kv) }).collect();
                            if v.len() < 8 { return [f64::NAN; 2] }
                            let m = v.iter().sum::<f64>() / v.len() as f64;
                            [v.iter().map(|d| (d - m).abs()).sum::<f64>() / v.len() as f64, m]
                        };
                        let (a, b) = (g(&u, &ku, 1.0), g(&lo, &kl, -1.0));
                        [a[0], b[0], a[1], b[1]]
                    };
                    let gaps = |l: &head_paint::lips::Lips| -> [f64; 2] { let g = gaps4(l); [g[0], g[1]] };
                    let cost = |g: [f64; 2]| f64::from(u8::from(up_ok)) * g[0].min(9.0) + f64::from(u8::from(lo_ok)) * g[1].min(9.0);
                    // LIPS_BAKE_PROFILE=1 prints both lips' heights across the mouth, ours and KOTOR's skin's
                    if std::env::var("LIPS_BAKE_PROFILE").is_ok() {
                        let [u, lo] = paint_curves_on(&lh, &fitted);
                        let at = |pts: &[[f64; 2]], x: f64, sign: f64| pts.iter().min_by(|a, b| (a[0] - x).abs().total_cmp(&(b[0] - x).abs())).map_or(f64::NAN, |q| sign * (q[1] - line(q[0])));
                        for x in [-22.0, -18.0, -14.0, -10.0, -6.0, -3.0, 0.0, 3.0, 6.0, 10.0, 14.0, 18.0, 22.0] {
                            eprintln!("{name} x {x:6.1}: upper ours {:5.2} KOTOR {:5.2} | lower ours {:5.2} KOTOR {:5.2}", at(&u, x, 1.0), ku(x), at(&lo, x, -1.0), kl(x));
                        }
                    }
                    let before = gaps(&fitted);
                    let mut best = fitted;
                    let mut bc = cost(before);
                    let mut l = fitted;
                    // a coarse search of the bow's peaks with its height, and of each taper
                    if up_ok {
                        for sp in (0..=13).map(|i| if i == 0 { 0.0 } else { 0.2 + 0.025 * (i - 1) as f64 }) {
                            for bm in (0..=8).map(|i| i as f64 * 0.2) {
                                l.bow_peaks = sp; l.bow_mm = if sp == 0.0 { fitted.bow_mm } else { bm };
                                let c = cost(gaps(&l));
                                if c < bc { bc = c; best = l; }
                            }
                        }
                        l = best;
                        for tu in (0..=13).map(|i| if i == 0 { 0.0 } else { 0.2 + 0.05 * (i - 1) as f64 }) {
                            l.taper_up = tu;
                            let c = cost(gaps(&l));
                            if c < bc { bc = c; best = l; }
                        }
                    }
                    l = best;
                    if lo_ok {
                        for tl in (0..=15).map(|i| if i == 0 { 0.0 } else { 0.1 + 0.05 * (i - 1) as f64 }) {
                            l.taper_lo = tl;
                            let c = cost(gaps(&l));
                            if c < bc { bc = c; best = l; }
                        }
                    }
                    let after = gaps(&best);
                    let (h0, h1) = (gaps4(&fitted), gaps4(&best));
                    json!({ "name": name, "values": { "bow_peaks": best.bow_peaks, "bow_mm": (best.bow_mm * 100.0).round() / 100.0, "taper_up": best.taper_up, "taper_lo": best.taper_lo },
                        "before": before, "after": after, "up_read": k_up.len(), "lo_read": k_lo.len(), "height_before": [h0[2], h0[3]], "height_after": [h1[2], h1[3]],
                        "kotor_mid": [ku(0.0), kl(0.0)] })
                });
                for r in &rows {
                    let name = r["name"].as_str().unwrap();
                    if let Some(v) = r["values"].as_object() { for (k, x) in v { fit["heads"][name][k] = x.clone(); } }
                    let g = |w: &str, i: usize| r[w][i].as_f64().map_or("  -  ".into(), |v| format!("{v:5.2}"));
                    println!("{name:22} {} | shape upper {} -> {} lower {} -> {} | height upper {} -> {} lower {} -> {} | read {} {} {}", r["values"], g("before", 0), g("after", 0), g("before", 1), g("after", 1), g("height_before", 0), g("height_after", 0), g("height_before", 1), g("height_after", 1), r["up_read"], r["lo_read"], r["error"].as_str().unwrap_or(""));
                }
                std::fs::write(&args[8], serde_json::to_string_pretty(&fit).unwrap()).unwrap();
                std::fs::write(Path::new(&args[8]).with_extension("rows.json"), serde_json::to_string_pretty(&json!({ "heads": rows })).unwrap()).unwrap();
                true
            }
            // fits the lip paint's Upper lip size (`upper_mm`) per head so that our painted upper border stands as high above the line
            // between the lips as KOTOR's painted border stands above its line, over the middle 60% of each side, in mm. Nothing is
            // lined up first: the height itself is what is compared. Every other paint value stays as in the fit file:
            // `upperfit <data> <sliders.json> <solve.json> <prep dir> <fit.json in> <fit.json out> [head...]`
            "upperfit" => {
                let live = live_lips(input, data, &args[4]);
                let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[5]).unwrap()).unwrap();
                let presets = page_presets(&d);
                let prep = Path::new(&args[6]);
                let index: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(prep.join("index.json")).unwrap()).unwrap();
                let mut fit: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[7]).unwrap()).unwrap();
                let n = live.set.sliders.len() - live.lips_first;
                let heads: Vec<String> = if args.len() > 9 { args[9..].to_vec() } else { live.names.iter().filter(|h| !NOT_TARGETS.contains(&h.as_str()) && !UNTRUSTED_UPPER.contains(&h.as_str())).cloned().collect() };
                let rows: Vec<serde_json::Value> = parallel(heads.len(), threads(), |q| {
                    let name = &heads[q];
                    let Ok(k) = kotor(input, name) else { return json!({ "name": name, "error": "unread" }) };
                    let Some(tex) = index[name.as_str()]["texture"].as_str().and_then(|t| image::open(t).ok()) else { return json!({ "name": name, "error": "no texture" }) };
                    let tex = tex.to_rgb8();
                    let read = |ext: &str| -> Vec<f64> { std::fs::read(prep.join(format!("{name}.{ext}.f32"))).unwrap_or_default().chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f64).collect() };
                    let frame = crate::measure::Frame::head();
                    let pos: Vec<V3> = read("pos").chunks_exact(3).map(|p| frame.local([p[0], p[1], p[2]])).collect();
                    let uv: Vec<[f64; 2]> = read("uv").chunks_exact(2).map(|p| [p[0], p[1]]).collect();
                    let pc = PaintedCut { pos: &pos, uv: &uv, tex: &tex };
                    // KOTOR's painted upper border's height above its line, per column
                    let k_up: Vec<[f64; 2]> = k.columns.iter().flatten().filter_map(|c| pc.border(c.x, c.line[1], k.nose[1] - 1.0, 2.0).map(|b| [c.x, b - c.line[1]])).collect();
                    if k_up.len() < 20 { return json!({ "name": name, "error": "KOTOR's painted upper border reads in too few columns" }) }
                    let k_at = table(k_up.clone());
                    let p = live.with(name, &presets.get(name).cloned().unwrap_or(vec![0.0; n]));
                    let Ok(o) = measure_ours(&p, &live.mesh.triangles) else { return json!({ "name": name, "error": "ours unread" }) };
                    let cols: Vec<Column> = o.columns.iter().flatten().copied().collect();
                    let line = |x: f64| cols.iter().min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs())).map_or(f64::NAN, |c| c.line[1]);
                    let Some(lh) = our_lip_head(&p) else { return json!({ "name": name, "error": "no lip head" }) };
                    let fitted = paint_of(name);
                    // the mean gap and the mean signed gap (ours minus KOTOR's) over the middle 60% of each side
                    let gap = |l: &head_paint::lips::Lips| -> (f64, f64) {
                        let [u, _] = paint_curves_on(&lh, l);
                        let half = u.iter().map(|q| q[0].abs()).fold(0.0, f64::max);
                        let g: Vec<f64> = u.iter().filter(|q| q[0].abs() <= 0.6 * half).filter_map(|q| { let kv = k_at(q[0]); let ours = q[1] - line(q[0]); (kv.is_finite() && ours.is_finite()).then(|| ours - kv) }).collect();
                        if g.len() < 8 { return (f64::NAN, f64::NAN) }
                        (g.iter().map(|v| v.abs()).sum::<f64>() / g.len() as f64, g.iter().sum::<f64>() / g.len() as f64)
                    };
                    let (before, signed_before) = gap(&fitted);
                    // LIPS_UPPER_PROFILE=1 prints both borders' heights above their lines across the mouth
                    if std::env::var("LIPS_UPPER_PROFILE").is_ok() {
                        let [u, _] = paint_curves_on(&lh, &fitted);
                        let at = |x: f64| u.iter().min_by(|a, b| (a[0] - x).abs().total_cmp(&(b[0] - x).abs())).map_or(f64::NAN, |q| q[1] - line(q[0]));
                        let row: Vec<String> = [-15.0, -12.5, -10.0, -7.5, -5.0, -2.5, 0.0, 2.5, 5.0, 7.5, 10.0, 12.5, 15.0].iter().map(|&x| format!("{x}: {:.2}/{:.2}", at(x), k_at(x))).collect();
                        eprintln!("{name} ours/KOTOR: {}", row.join("  "));
                    }
                    let mut best = (before, fitted.upper_mm);
                    let mut l = fitted;
                    for i in -80..=80 {
                        l.upper_mm = i as f64 * 0.05;
                        let g = gap(&l).0;
                        if g < best.0 { best = (g, l.upper_mm); }
                    }
                    l.upper_mm = best.1;
                    let (after, signed_after) = gap(&l);
                    json!({ "name": name, "upper_mm_before": fitted.upper_mm, "upper_mm": (best.1 * 100.0).round() / 100.0, "gap_before": before, "signed_before": signed_before, "gap_after": after, "signed_after": signed_after, "read": k_up.len() })
                });
                for r in &rows {
                    let name = r["name"].as_str().unwrap();
                    if let Some(v) = r["upper_mm"].as_f64() { fit["heads"][name]["upper_mm"] = json!(v); }
                    let g = |key: &str| r[key].as_f64().map_or("  -  ".into(), |v| format!("{v:5.2}"));
                    println!("{name:22} upper_mm {} -> {} | gap {} -> {} | ours minus KOTOR {} -> {} {}", g("upper_mm_before"), g("upper_mm"), g("gap_before"), g("gap_after"), g("signed_before"), g("signed_after"), r["error"].as_str().unwrap_or(""));
                }
                std::fs::write(&args[8], serde_json::to_string_pretty(&fit).unwrap()).unwrap();
                std::fs::write(Path::new(&args[8]).with_extension("rows.json"), serde_json::to_string_pretty(&json!({ "heads": rows })).unwrap()).unwrap();
                true
            }
            // where the lip paint's corners sit against the end of the slit on our shape, in the paint's mouth frame (u across, v up, mm):
            // the painted corners after the paint's sliders, the ends of the opening's curve, and the slit's end, the outermost visible
            // vertex next to the mouth's hidden inside within 1.5 mm of the opening's height: `paintcorner <data> <sliders.json>
            // <solve.json> <head>...` (LIPS_PAINT_FIT names the paint values)
            "paintcorner" => {
                let live = live_lips(input, data, &args[4]);
                let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[5]).unwrap()).unwrap();
                let table: std::collections::HashMap<String, Vec<f64>> = d["heads"].as_array().unwrap().iter().filter_map(|h| Some((h["name"].as_str()?.to_string(), serde_json::from_value(h["values"].clone()).ok()?))).collect();
                let n = live.set.sliders.len() - live.lips_first;
                for name in &args[6..] {
                    let x = table.get(name).cloned().unwrap_or(vec![0.0; n]);
                    let local = live.with(name, &x);
                    let Some(head) = our_lip_head(&local) else { println!("{name}: no lip head"); continue };
                    let values = paint_of(name);
                    let shape = head_paint::lips::LipShape::new(&values, &head);
                    let frame = crate::measure::Frame::head();
                    let uvw = |p: V3| { let w = frame.world(p); head.frame.uvw([w[0] * 1000.0, w[1] * 1000.0, w[2] * 1000.0]) };
                    let hidden = |i: u32| live.mesh.hidden[live.mesh.group[i as usize] as usize];
                    let opening_v = |u: f64| -> f64 {
                        let o = &head.opening;
                        let k = o.iter().position(|p| p[0] >= u).unwrap_or(o.len() - 1).max(1);
                        let (a, b) = (o[k - 1], o[k]);
                        let t = if (b[0] - a[0]).abs() > 1e-9 { ((u - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0) } else { 0.0 };
                        a[1] + t * (b[1] - a[1])
                    };
                    let mut tip = [f64::INFINITY, f64::NEG_INFINITY];
                    for t in &live.mesh.triangles {
                        let hs = t.map(hidden);
                        if hs.iter().all(|&h| h) || hs.iter().all(|&h| !h) {
                            continue;
                        }
                        for (k, &i) in t.iter().enumerate() {
                            if hs[k] {
                                continue;
                            }
                            let q = uvw(local[i as usize]);
                            if q[2] < -6.0 || (q[1] - opening_v(q[0])).abs() > 1.5 {
                                continue;
                            }
                            tip[0] = tip[0].min(q[0]);
                            tip[1] = tip[1].max(q[0]);
                        }
                    }
                    let o = &head.opening;
                    println!("{name}: painted corners u {:.2} {:.2} | opening curve ends u {:.2} {:.2} | anchor corners u {:.2} {:.2} | slit ends u {:.2} {:.2} | paint stops short by {:.2} {:.2} mm (width_mm {:.2}, corner_point_mm {:.2})",
                        shape.corners[0][0], shape.corners[1][0], o[0][0], o[o.len() - 1][0], head.upper[0][0], head.upper[head.upper.len() - 1][0], tip[0], tip[1], shape.corners[0][0] - tip[0], tip[1] - shape.corners[1][0], values.width_mm, values.corner_point_mm);
                    // the paint's cover on the line between the lips toward the +x corner, as the shader computes it from the vertical
                    // distance to the nearer border: the border's softness doubles from 55% of the half width to the corner
                    let half = shape.corners[1][0];
                    let at = |c: &[f64], u: f64| { let i = ((u - shape.u0) / head_paint::lips::STEP_MM).round().clamp(0.0, (c.len() - 1) as f64) as usize; c[i] };
                    let smooth = |a: f64, b: f64, x: f64| { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
                    let row: Vec<String> = [0.6, 0.7, 0.8, 0.85, 0.9, 0.95, 1.0].iter().map(|&s| {
                        let u = s * half;
                        let (vu, vl, vo) = (at(&shape.upper, u), at(&shape.lower, u), at(&shape.opening, u));
                        let soft = values.softness_mm * (1.0 + smooth(0.55, 1.0, s));
                        let dd = (vu - vo).min(vo - vl);
                        format!("{:.0}%: up {:.2} lo {:.2} cover {:.2}", s * 100.0, vu - vo, vo - vl, smooth(-0.5 * soft, 0.5 * soft, dd))
                    }).collect();
                    println!("  softness {:.2} mm; on the line, the lips' painted heights and the cover: {}", values.softness_mm, row.join(" | "));
                    let mid: Vec<String> = [0.0, 5.0, -5.0, 10.0, -10.0].iter().map(|&u| format!("u {u}: up {:.2} lo {:.2}", at(&shape.upper, u) - at(&shape.opening, u), at(&shape.opening, u) - at(&shape.lower, u))).collect();
                    println!("  painted heights above and below the opening: {} (upper_mm {:.2}, bow_mm {:.2})", mid.join(" | "), values.upper_mm, values.bow_mm);
                }
                true
            }
            // every head at its lip values in a solve's output: the three outline gaps to KOTOR, the proportions and the inside readings,
            // ours and KOTOR's: `gaps <data> <sliders.json> <solve.json> <out.json>`
            "gaps" => {
                let live = live_lips(input, data, &args[4]);
                let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&args[5]).unwrap()).unwrap();
                let table: std::collections::HashMap<String, Vec<f64>> = d["heads"].as_array().unwrap().iter().filter_map(|h| Some((h["name"].as_str()?.to_string(), serde_json::from_value(h["values"].clone()).ok()?))).collect();
                let n = live.set.sliders.len() - live.lips_first;
                let heads = live.names.clone();
                let rows: Vec<serde_json::Value> = parallel(heads.len(), threads(), |q| {
                    let name = &heads[q];
                    let x = table.get(name).cloned().unwrap_or(vec![0.0; n]);
                    let p = live.with(name, &x);
                    let (Ok(k), Ok(m)) = (kotor_lips(input, name), our_lips(name, &p, &live.mesh.triangles)) else { return serde_json::json!({ "name": name }) };
                    let gaps: Vec<Option<f64>> = (0..READINGS.len()).map(|r| reading_gap(&k, &m, r)).collect();
                    serde_json::json!({ "name": name, "gaps": gaps, "ours": m.proportions, "kotor": k.proportions, "inside": m.inside, "inside_kotor": k.inside })
                });
                std::fs::write(&args[6], serde_json::to_string_pretty(&serde_json::json!({ "heads": rows })).unwrap()).unwrap();
                true
            }
            // every head's turned triangles, the slit's included, with one lip slider at each of some values and the other lip sliders
            // at 0: `sweep <data> <sliders.json> <slider> <v,v,...>`
            "sweep" => {
                let live = live_lips(input, data, &args[4]);
                let k: usize = args[5].parse().unwrap();
                let xs: Vec<f64> = args[6].split(',').map(|v| v.parse().unwrap()).collect();
                let n = live.set.sliders.len() - live.lips_first;
                let all: Vec<u32> = (0..live.mesh.base.len() as u32).collect();
                let heads = live.names.clone();
                let rows: Vec<String> = parallel(heads.len(), threads(), |q| {
                    let name = &heads[q];
                    let zw: Vec<V3> = live.with(name, &vec![0.0; n]).iter().map(|&p| live.frame.world(p)).collect();
                    let checker = crate::check::Checker::from_parts(&live.mesh.triangles, &vec![false; zw.len()], &zw, &all);
                    let counts: Vec<String> = xs
                        .iter()
                        .map(|&v| {
                            let mut x = vec![0.0; n];
                            x[k] = v;
                            let pw: Vec<V3> = live.with(name, &x).iter().map(|&p| live.frame.world(p)).collect();
                            format!("{:3}", checker.marks(&pw).iter().filter(|r| **r).count())
                        })
                        .collect();
                    format!("{name:22} {}", counts.join(" "))
                });
                println!("{:22} {}", "head", xs.iter().map(|v| format!("{v:3}")).collect::<Vec<_>>().join(" "));
                for r in rows { println!("{r}"); }
                true
            }
            // the middle cut's front depth every mm, KOTOR's and live: `probe <data> <head> [x]`
            "probe" => {
                let name = &args[4];
                let x: f64 = args.get(5).map(|a| a.parse().unwrap()).unwrap_or(0.0);
                let live = Live::load(input, data);
                let (v, f, _) = kotor_bare(input, name);
                let k = local(&v, &f);
                let p: Vec<V3> = live.live(name).iter().map(|&q| live.frame.local(q)).collect();
                let o = local(&p, &live.mesh.triangles);
                let (ck, co) = (k.front(0, x, 1, -130.0, 360), o.front(0, x, 1, -130.0, 360));
                for i in (0..360).step_by(4) {
                    println!("{:7.1} {:7.2} {:7.2}", -130.0 + i as f64 * 0.25, ck[i], co[i]);
                }
                true
            }
            _ => false,
        }
    }

    /// The heads whose painted upper border cannot be trusted: their two sides disagree by more than 2 mm, or a column does not read
    /// (`painted`, 2026-11-22). They keep the shape's upper border, on KOTOR's side and on ours.
    pub const UNTRUSTED_UPPER: [&str; 11] = ["comm_a_f2", "comm_b_m", "mod_tcs_bastila", "n_dorakh", "n_zezkaiellh", "old_b_f", "p_baodurh", "p_kreiah", "pfhb04", "pmha06", "sith_app"];
    /// The heads that are not lip targets, by David's choice on 2026-11-22: our Kyle Katarn's lips are too flat to read, and
    /// mod_kenobi's beard covers KOTOR's mouth.
    pub const NOT_TARGETS: [&str; 2] = ["mod_kyle_katarn", "mod_kenobi"];

    /// Where the painted upper border is read from, when `LIPS_PAINTED` names the folder `painted` reads: KOTOR's own textured meshes,
    /// and for our heads the lip paint's fit of each head.
    fn painted_dir() -> Option<std::path::PathBuf> {
        std::env::var("LIPS_PAINTED").ok().map(std::path::PathBuf::from)
    }

    /// Whether a head is measured with its painted upper border.
    pub fn uses_painted(name: &str) -> bool {
        painted_dir().is_some() && !UNTRUSTED_UPPER.contains(&name) && !NOT_TARGETS.contains(&name)
    }

    /// A border's heights read at some columns, as a function of `x` that interpolates between them, NaN outside or across a gap.
    fn table(pts: Vec<[f64; 2]>) -> impl Fn(f64) -> f64 + Sync {
        let mut pts: Vec<[f64; 2]> = pts.into_iter().filter(|p| p[0].is_finite()).collect();
        pts.sort_by(|a, b| a[0].total_cmp(&b[0]));
        move |x: f64| {
            let i = pts.partition_point(|p| p[0] < x);
            if i == 0 || i == pts.len() {
                return f64::NAN;
            }
            let (a, b) = (pts[i - 1], pts[i]);
            if b[0] - a[0] > 2.0 {
                return f64::NAN;
            }
            a[1] + (x - a[0]) / (b[0] - a[0]) * (b[1] - a[1])
        }
    }

    /// KOTOR's lips with the upper border where KOTOR paints it, read off its own texture in every column of the shape's measure and
    /// smoothed along the mouth over 2 mm each way like the shape's borders. Heads in `UNTRUSTED_UPPER` keep the shape's border.
    pub fn kotor_lips(input: &Input, name: &str) -> Result<Lips, &'static str> {
        let k = kotor(input, name)?;
        let Some(dir) = painted_dir().filter(|_| uses_painted(name)) else { return Ok(k) };
        let index: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("index.json")).map_err(|_| "no painted index")?).map_err(|_| "bad painted index")?;
        let read = |ext: &str| -> Vec<f64> { std::fs::read(dir.join(format!("{name}.{ext}.f32"))).unwrap_or_default().chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f64).collect() };
        let frame = crate::measure::Frame::head();
        let pos: Vec<V3> = read("pos").chunks_exact(3).map(|p| frame.local([p[0], p[1], p[2]])).collect();
        let uv: Vec<[f64; 2]> = read("uv").chunks_exact(2).map(|p| [p[0], p[1]]).collect();
        let tex = image::open(index[name]["texture"].as_str().ok_or("no texture")?).map_err(|_| "texture")?.to_rgb8();
        let painted = PaintedCut { pos: &pos, uv: &uv, tex: &tex };
        let mut pts = Vec::new();
        for cols in &k.columns {
            let raw: Vec<f64> = cols.iter().map(|c| painted.border(c.x, c.line[1], k.nose[1] - 1.0, 2.0).unwrap_or(f64::NAN)).collect();
            for (i, c) in cols.iter().enumerate() {
                let w: Vec<f64> = raw[i.saturating_sub(4)..(i + 5).min(raw.len())].iter().copied().filter(|v| v.is_finite()).collect();
                pts.push([c.x, if raw[i].is_finite() && !w.is_empty() { w.iter().sum::<f64>() / w.len() as f64 } else { f64::NAN }]);
            }
        }
        let f = table(pts);
        let (v, t, _) = kotor_bare(input, name);
        measure_painted(&local(&v, &t), guide(input, name), Some(&f))
    }

    /// The lip paint's layout, to build a head's lips the way the paint does: its triangles and the mesh vertex of each layout vertex.
    fn paint_layout() -> &'static (Vec<[u32; 3]>, Vec<usize>) {
        static LAYOUT: std::sync::OnceLock<(Vec<[u32; 3]>, Vec<usize>)> = std::sync::OnceLock::new();
        LAYOUT.get_or_init(|| {
            let dir = Path::new("/Users/david/.claude/tools/likeness-fit/hq/paint/live/layout");
            let u32s = |f: &str| -> Vec<u32> { std::fs::read(dir.join(f)).unwrap().chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect() };
            (u32s("tris.u32").chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect(), u32s("vmap.u32").into_iter().map(|v| v as usize).collect())
        })
    }

    /// Each head's lip paint values, from the live recipes that viewer 2 paints with (`lips_<id>` keys). The eight controls added
    /// on 2026-11-22 are left out of the recipes of heads that do not use them, and those take the control's own default, as the
    /// viewer does. Any other missing key stops the run. `LIPS_PAINT_FIT` names a fit file instead (heads, then each control's id).
    fn paint_values() -> &'static std::collections::HashMap<String, head_paint::lips::Lips> {
        static VALUES: std::sync::OnceLock<std::collections::HashMap<String, head_paint::lips::Lips>> = std::sync::OnceLock::new();
        VALUES.get_or_init(|| {
            const NEW: [&str; 13] = ["wet_band", "painted_light", "taper_up", "taper_lo", "bow_peaks", "creases", "mottle", "texture", "upper_light", "lower_light", "upper_edge", "border", "roll_hold"];
            let (path, prefix) = match std::env::var("LIPS_PAINT_FIT") {
                Ok(p) => (p, ""),
                Err(_) => ("/Users/david/.claude/tools/likeness-fit-data/paint/live/recipes.json".into(), "lips_"),
            };
            let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            let fit: serde_json::Value = serde_json::from_str(&text).unwrap();
            fit["heads"].as_object().unwrap().iter().map(|(name, h)| {
                let mut l = head_paint::lips::Lips::DEFAULT;
                for (k, s) in head_paint::lips::SLIDERS.iter().enumerate() {
                    match h[format!("{prefix}{}", s.id)].as_f64() {
                        Some(v) => *l.field(k) = v,
                        None if NEW.contains(&s.id) => *l.field(k) = s.default,
                        None => panic!("{path}: {name} has no lip value {}", s.id),
                    }
                }
                (name.clone(), l)
            }).collect()
        })
    }

    /// Each head's lip values in a page or solve file: a head's `values`, or else the values of its full solve with the most
    /// sliders. A head with neither stops the run, so no head is ever built with its lip sliders quietly at 0.
    fn page_presets(d: &serde_json::Value) -> std::collections::HashMap<String, Vec<f64>> {
        d["heads"].as_array().expect("no heads in the page").iter().map(|h| {
            let name = h["name"].as_str().expect("a head without a name").to_string();
            let v = h.get("values").cloned().or_else(|| {
                let counts = h["solved"]["full"]["counts"].as_object()?;
                let most = counts.keys().max_by_key(|k| k.parse::<usize>().unwrap_or(0))?;
                counts[most].get("values").cloned()
            }).unwrap_or_else(|| panic!("{name} has no lip values in the page"));
            (name, serde_json::from_value(v).unwrap())
        }).collect()
    }

    /// The heads whose painted lower border `border_below` reads on KOTOR's own head, judged on the drawn readings of all 55
    /// target heads on 2026-11-22 (`lips ownlook`). On the others it stops inside the lip (mod_jaesa, mod_keanu, mod_meetra,
    /// n_dodonnah), in a beard, the teeth or an open mouth (p_joleeh, n_hussef, n_dorakh, old_b_m, p_kreiah), or under the lip
    /// (comm_b_f, old_w_f, pmha05), or reads too few columns.
    const OWN_LOWER_READ: [&str; 27] = [
        "comm_a_f", "comm_w_f", "comm_w_m", "mod_exile_canon", "mod_hp_pfha01", "mod_improved_bastila", "mod_layne", "mod_narve_canderous",
        "n_admoffh", "n_daraalah", "n_terenaadareh", "n_traskh", "n_zherronh", "old_a_f", "p_bastilah", "p_carthh", "p_handmaidenbb",
        "pfha02", "pfha05", "pfha06", "pfhb04", "pfhc02", "pmha01", "pmha02", "pmha04", "pmhc04", "sith_app",
    ];

    /// Heads whose painted upper border `border` misreads on KOTOR's own head, from the same pictures: it stops inside the lip or
    /// on the line (mod_jaesa, comm_a_m, mod_meetra), in a moustache (old_b_m), or scatters (comm_b_f, mod_hp_pfhb02, pmba01).
    const OWN_UPPER_MISREAD: [&str; 7] = ["comm_a_m", "comm_b_f", "mod_hp_pfhb02", "mod_jaesa", "mod_meetra", "old_b_m", "pmba01"];

    /// One head's lip paint values. A head missing from the values stops the run.
    fn paint_of(name: &str) -> head_paint::lips::Lips {
        *paint_values().get(name).unwrap_or_else(|| panic!("{name} has no lip paint values"))
    }

    /// Our head's painted upper and lower borders, as the lip paint draws them on `local` (mm, frame of the eyes) with the head's
    /// paint values, from one corner to the other, as (x, height) in the frame of the eyes. With `whole` false, the paint's Cupid's
    /// bow and width are taken as 0.
    pub fn our_paint_curves(name: &str, local: &[V3], whole: bool) -> Option<[Vec<[f64; 2]>; 2]> {
        let head = our_lip_head(local)?;
        let fitted = paint_of(name);
        let values = if whole { fitted } else { head_paint::lips::Lips { bow_mm: 0.0, width_mm: 0.0, bow_width_mm: 0.0, corner_point_mm: 0.0, ..fitted } };
        Some(paint_curves_on(&head, &values))
    }

    /// The lip paint's view of one of our heads, `local` in mm in the frame of the eyes.
    pub fn our_lip_head(local: &[V3]) -> Option<head_paint::lips::LipHead> {
        let frame = crate::measure::Frame::head();
        let world: Vec<[f64; 3]> = local.iter().map(|&p| frame.world(p)).collect();
        let (tris, vmap) = paint_layout();
        head_paint::lips::LipHead::new(&world, tris, vmap)
    }

    /// The painted upper and lower borders the lip paint draws on `head` with `values`, from one corner to the other, as (x, height)
    /// in the frame of the eyes.
    pub fn paint_curves_on(head: &head_paint::lips::LipHead, values: &head_paint::lips::Lips) -> [Vec<[f64; 2]>; 2] {
        let frame = crate::measure::Frame::head();
        let shape = head_paint::lips::LipShape::new(values, head);
        let m = head.frame;
        let r = head_paint::lips::RADIUS_MM;
        // the curves run on 8 mm past each corner; only the part between the corners is the border
        let curve = |c: &[f64]| -> Vec<[f64; 2]> {
            c.iter().enumerate().filter_map(|(i, &v)| {
                let u = shape.u0 + i as f64 * head_paint::lips::STEP_MM;
                if u < shape.corners[0][0] || u > shape.corners[1][0] {
                    return None;
                }
                let (x, z) = (r * (u / r).sin(), r * (u / r).cos() - r);
                let p: V3 = [0, 1, 2].map(|k| (m.origin[k] + m.across[k] * x + m.forward[k] * z + m.up[k] * v) / 1000.0);
                let q = frame.local(p);
                Some([q[0], q[1]])
            }).collect()
        };
        [curve(&shape.upper), curve(&shape.lower)]
    }

    /// Our head's painted upper border, as the lip paint draws it on `local` with the head's paint values, but with the paint's
    /// Cupid's bow and width at 0: those two belong to the paint, and the shape only has to carry the lip.
    pub fn our_painted_upper(name: &str, local: &[V3]) -> Option<impl Fn(f64) -> f64 + Sync> {
        let [u, _] = our_paint_curves(name, local, false)?;
        Some(table(u))
    }

    /// One of our heads measured as its KOTOR target is: with its painted upper border when `uses_painted`, the shape's otherwise.
    pub fn our_lips(name: &str, local: &[V3], triangles: &[[u32; 3]]) -> Result<Lips, &'static str> {
        if !uses_painted(name) {
            return measure_ours(local, triangles);
        }
        let Some(f) = our_painted_upper(name, local) else { return measure_ours(local, triangles) };
        measure_painted(&tools::local(local, triangles), Some(opening_height(local)), Some(&f))
    }

    /// Other places the lower lip's border could be read, on the cut at `x` blurred by 1 mm, below the lower crest: the steepest
    /// fall toward the hollow under it, and the places where the lip has fallen back 25% and 35% of the way to the hollow, and the
    /// hollow itself.
    fn lower_candidates(surface: &Surface, x: f64, col: &Column) -> (f64, [f64; 3]) {
        let soft = raw_cut(surface, x).blurred(1.0);
        let crest = col.lower[1];
        let Some(hollow) = argmin(&soft, crest - HOLLOW, crest) else { return (f64::NAN, [f64::NAN; 3]) };
        let (from, to) = (soft.index(crest), soft.index(hollow.0));
        let top = soft.z[from];
        let fall = top - hollow.1;
        let ks: Vec<usize> = (to..=from).rev().collect();
        let steep = ks.windows(2).filter(|w| !soft.z[w[0]].is_nan() && !soft.z[w[1]].is_nan()).max_by(|a, b| (soft.z[a[0]] - soft.z[a[1]]).total_cmp(&(soft.z[b[0]] - soft.z[b[1]]))).map_or(f64::NAN, |w| soft.u(w[1]));
        let at = |f: f64| ks.iter().find(|&&k| soft.z[k] <= top - f * fall).map_or(f64::NAN, |&k| soft.u(k));
        // the fold above the chin in this column: the deepest place between the lip's crest and the chin's front, the front-most place
        // 5 to 25 mm under the crest; and the place half way from the crest down to it
        let fold_half = argmax(&soft, crest - 25.0, crest - 5.0).and_then(|chin| argmin(&soft, chin.0, crest)).map_or(f64::NAN, |fold| {
            let fall = top - fold.1;
            (soft.index(fold.0)..=from).rev().find(|&k| soft.z[k] <= top - 0.5 * fall).map_or(f64::NAN, |k| soft.u(k))
        });
        (steep, [at(0.25), fold_half, hollow.0])
    }

    /// A KOTOR head's own mouth triangles (unindexed, frame of the eyes, mm), their texture places and its texture, from the prep
    /// folder made by `prep_painted.py`. It fails rather than read an empty cut.
    fn own_cut(prep: &Path, index: &serde_json::Value, name: &str) -> Result<(Vec<V3>, Vec<[f64; 2]>, image::RgbImage), String> {
        let read = |ext: &str| -> Result<Vec<f64>, String> {
            let f = prep.join(format!("{name}.{ext}.f32"));
            Ok(std::fs::read(&f).map_err(|e| format!("{}: {e}", f.display()))?.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f64).collect())
        };
        let frame = crate::measure::Frame::head();
        let pos: Vec<V3> = read("pos")?.chunks_exact(3).map(|p| frame.local([p[0], p[1], p[2]])).collect();
        let uv: Vec<[f64; 2]> = read("uv")?.chunks_exact(2).map(|p| [p[0], p[1]]).collect();
        if pos.is_empty() || pos.len() != uv.len() { return Err(format!("{} places and {} texture places", pos.len(), uv.len())); }
        let t = index[name]["texture"].as_str().ok_or("no texture in the prep index")?;
        let tex = image::open(t).map_err(|e| format!("{t}: {e}"))?.to_rgb8();
        Ok((pos, uv, tex))
    }

    /// A KOTOR head's own mesh with its texture, cut upright to read the colour KOTOR paints down the face.
    struct PaintedCut<'a> {
        /// Unindexed triangles, in the frame of the eyes (mm).
        pos: &'a [V3],
        uv: &'a [[f64; 2]],
        tex: &'a image::RgbImage,
    }

    impl PaintedCut<'_> {
        /// The Lab colour of the front-most surface at height `y` on the upright cut at `x`, or `None` where the cut sees nothing.
        fn colour(&self, x: f64, y: f64) -> Option<[f64; 3]> {
            let mut best: Option<(f64, [f64; 2])> = None;
            for (t, uv) in self.pos.chunks_exact(3).zip(self.uv.chunks_exact(3)) {
                let mut ends: Vec<(V3, [f64; 2])> = Vec::new();
                for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                    let (p, q) = (t[a], t[b]);
                    if (p[0] - x) * (q[0] - x) <= 0.0 && p[0] != q[0] {
                        let s = (x - p[0]) / (q[0] - p[0]);
                        ends.push((crate::add(p, crate::scale(crate::sub(q, p), s)), [uv[a][0] + s * (uv[b][0] - uv[a][0]), uv[a][1] + s * (uv[b][1] - uv[a][1])]));
                    }
                }
                if ends.len() < 2 {
                    continue;
                }
                let ((p, pu), (q, qu)) = (ends[0], ends[1]);
                if (p[1] - y) * (q[1] - y) > 0.0 || p[1] == q[1] {
                    continue;
                }
                let s = (y - p[1]) / (q[1] - p[1]);
                let z = p[2] + s * (q[2] - p[2]);
                if best.is_none_or(|(bz, _)| z > bz) {
                    best = Some((z, [pu[0] + s * (qu[0] - pu[0]), pu[1] + s * (qu[1] - pu[1])]));
                }
            }
            let (_, uv) = best?;
            let (w, h) = (self.tex.width() as f64, self.tex.height() as f64);
            let px = (uv[0].rem_euclid(1.0) * w).min(w - 1.0) as u32;
            let py = ((1.0 - uv[1].rem_euclid(1.0)) * h).min(h - 1.0) as u32;
            let c = self.tex.get_pixel(px, py).0;
            Some(head_paint::colour::srgb_to_lab(c.map(|v| v as f64 / 255.0)))
        }

        /// The cut seen from the front, `px` mm a pixel, x from `x0` to `x1` and height from `y0` to `y1`: the texture of the
        /// front-most surface, with no light.
        fn front(&self, x0: f64, x1: f64, y0: f64, y1: f64, px: f64) -> image::RgbImage {
            let (w, h) = (((x1 - x0) / px) as u32, ((y1 - y0) / px) as u32);
            let mut img = image::RgbImage::new(w, h);
            let mut depth = vec![f64::NEG_INFINITY; (w * h) as usize];
            let (tw, th) = (self.tex.width() as f64, self.tex.height() as f64);
            for (t, uv) in self.pos.chunks_exact(3).zip(self.uv.chunks_exact(3)) {
                let s: Vec<[f64; 2]> = t.iter().map(|p| [(p[0] - x0) / px, (y1 - p[1]) / px]).collect();
                let area = (s[1][0] - s[0][0]) * (s[2][1] - s[0][1]) - (s[2][0] - s[0][0]) * (s[1][1] - s[0][1]);
                if area.abs() < 1e-12 { continue; }
                let (lo_x, hi_x) = (s.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min).floor().max(0.0) as u32, s.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max).ceil().min(w as f64 - 1.0) as u32);
                let (lo_y, hi_y) = (s.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min).floor().max(0.0) as u32, s.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max).ceil().min(h as f64 - 1.0) as u32);
                for j in lo_y..=hi_y {
                    for i in lo_x..=hi_x {
                        let (x, y) = (i as f64 + 0.5, j as f64 + 0.5);
                        let b1 = ((x - s[0][0]) * (s[2][1] - s[0][1]) - (s[2][0] - s[0][0]) * (y - s[0][1])) / area;
                        let b2 = ((s[1][0] - s[0][0]) * (y - s[0][1]) - (x - s[0][0]) * (s[1][1] - s[0][1])) / area;
                        let b0 = 1.0 - b1 - b2;
                        if b0 < 0.0 || b1 < 0.0 || b2 < 0.0 { continue; }
                        let z = b0 * t[0][2] + b1 * t[1][2] + b2 * t[2][2];
                        let k = (j * w + i) as usize;
                        if z <= depth[k] { continue; }
                        depth[k] = z;
                        let u = b0 * uv[0][0] + b1 * uv[1][0] + b2 * uv[2][0];
                        let v = b0 * uv[0][1] + b1 * uv[1][1] + b2 * uv[2][1];
                        let tx = (u.rem_euclid(1.0) * tw).min(tw - 1.0) as u32;
                        let ty = ((1.0 - v.rem_euclid(1.0)) * th).min(th - 1.0) as u32;
                        img.put_pixel(i, j, *self.tex.get_pixel(tx, ty));
                    }
                }
            }
            img
        }

        /// The lower lip's painted border at `x`, read from below. The walk starts on the skin 20 mm under the line at `line`, well
        /// past the fold above the chin, which on full lower lips such as Bastila's lies inside the lip. The skin's redness is the
        /// median over the walk's first 3 mm, and the lip's is the 90th percentile between there and 1 mm under the line. The border
        /// is the first place, coming up, where the redness passes half way from the skin's to the lip's and stays past it for 1 mm.
        /// KOTOR's bright highlight and its wet band lie above that place, so they cannot stop the walk early the way they stop
        /// `border_body`, which walks down from the line.
        fn border_below(&self, x: f64, line: f64) -> Option<f64> {
            let start = line - 20.0;
            let a: Vec<(f64, f64)> = (0..).map(|i| start + 0.1 * i as f64).take_while(|&y| y <= line - 1.0).filter_map(|y| Some((y, self.colour(x, y)?[1]))).collect();
            let mut skin: Vec<f64> = a.iter().filter(|p| p.0 <= start + 3.0).map(|p| p.1).collect();
            if skin.len() < 15 {
                return None;
            }
            let sk = pct(&mut skin, 0.5);
            let lip = pct(&mut a.iter().map(|p| p.1).collect::<Vec<_>>(), 0.9);
            if lip - sk < 6.0 {
                return None;
            }
            let mid = sk + 0.5 * (lip - sk);
            a.iter().enumerate().find(|&(i, p)| p.0 > start + 3.0 && p.1 >= mid && a[i..].iter().take_while(|q| q.0 <= p.0 + 1.0).all(|q| q.1 >= mid)).map(|(_, p)| p.0)
        }

        fn median_lab(&self, x: f64, from: f64, to: f64) -> Option<[f64; 3]> {
            let n = ((to - from).abs() / 0.1).round() as usize + 1;
            let c: Vec<[f64; 3]> = (0..n).filter_map(|i| self.colour(x, from + (to - from) * i as f64 / (n - 1).max(1) as f64)).collect();
            (c.len() * 2 > n).then(|| [0, 1, 2].map(|k| pct(&mut c.iter().map(|p| p[k]).collect::<Vec<_>>(), 0.5)))
        }

        /// The height of a painted lip border at `x`: coming in from the skin around `skin` (a band `band` mm tall) toward the line
        /// between the lips at `line`, the first place whose redness (a*) has passed half way from the skin's to the lip's. The
        /// lip's colour is the reddest 1 mm band between 0.5 mm from the line and half way to the skin, so a lip's gloss or its
        /// light does not stand for its colour.
        fn border(&self, x: f64, line: f64, skin: f64, band: f64) -> Option<f64> {
            let dir = if skin > line { 1.0 } else { -1.0 };
            let reach = 0.5 * (skin - line).abs();
            let lip = (0..)
                .map(|i| 0.5 + 0.25 * i as f64)
                .take_while(|&d| d + 1.0 <= reach.max(1.5))
                .filter_map(|d| self.median_lab(x, line + dir * d, line + dir * (d + 1.0)))
                .max_by(|a, b| a[1].total_cmp(&b[1]))?;
            self.border_from(x, line, skin, band, lip)
        }

        /// The same border with the lip's colour taken as the median of the lip's body, from 30% to 70% of the way from the line at
        /// `line` to the shape's border at `shape`. A pale or glossy lower lip often has its reddest band in the slit, against the
        /// line, and the walk from the skin then stops at the line.
        fn border_body(&self, x: f64, line: f64, shape: f64, skin: f64, band: f64) -> Option<f64> {
            let lip = self.median_lab(x, line + 0.3 * (shape - line), line + 0.7 * (shape - line))?;
            self.border_from(x, line, skin, band, lip)
        }

        fn border_from(&self, x: f64, line: f64, skin: f64, band: f64, lip: [f64; 3]) -> Option<f64> {
            let dir = if skin > line { 1.0 } else { -1.0 };
            let sk = self.median_lab(x, skin - 0.5 * band, skin + 0.5 * band)?;
            // the redness alone: a lip's edge is often as light as the skin beside it, and its gloss lighter
            let d = [0.0, lip[1] - sk[1], 0.0];
            let dd = crate::dot(d, d);
            if dd < 9.0 {
                return None;
            }
            let mut y = skin;
            while (y - line) * dir > 0.5 {
                let c: Vec<[f64; 3]> = [-0.15, 0.0, 0.15].iter().filter_map(|o| self.colour(x, y + o)).collect();
                if !c.is_empty() {
                    let m = [0, 1, 2].map(|k| c.iter().map(|p| p[k]).sum::<f64>() / c.len() as f64);
                    if crate::dot(crate::sub(m, sk), d) / dd >= 0.5 {
                        return Some(y);
                    }
                }
                y -= dir * 0.1;
            }
            None
        }
    }

    /// A surface of a mesh in the frame of the eyes, near the mouth.
    pub fn local(v: &[V3], f: &[[u32; 3]]) -> Surface {
        let t = f.iter().map(|t| t.map(|i| v[i as usize])).filter(|t| t.iter().any(|&p| WINDOW.contains(p))).collect();
        Surface::from_local_in(t, &WINDOW)
    }
}
