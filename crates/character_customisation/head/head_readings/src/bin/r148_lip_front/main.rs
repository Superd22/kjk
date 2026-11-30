//! Reading 148, the lips' outline from the front against KOTOR's. What makes KOTOR's lips read as lips is a crisp outline with clean
//! curves: an upper border with a Cupid's bow, a lower border that tapers to pointed corners, and a mouth line between them. This
//! reading compares that outline, seen from the front in the head frame (x across, y up, mm), with KOTOR's, on every head.
//!
//! It reads two outlines on each mesh:
//! - the shape: the ridge at the upper lip's border (reading 146's ridge) and the lower lip's bottom edge, the first place under the
//!   lower lip's front where the skin faces 30 degrees down, each fitted with one smooth curve from corner to corner;
//! - the paint: where the lip colour ends. On KOTOR's heads it is the outline of the painted lips traced by eye on a front picture of
//!   KOTOR's own textured face, merged over two or three passes (`TRACED`, written by the scratchpad tools `traces_merge.py`). Reading
//!   the border from the colours by rule failed on every try, on lips whose painted highlights, shadows or halves are as near the skin's
//!   colour as the border is. On our heads it is the lip paint's own border (`head_paint::lips::LipShape`) for the head's lip paint values.
//!
//! Both are read every DX mm across the mouth, out to each side's corner. The mouth line is KOTOR's from the scorecard's file of KOTOR's
//! lips, and ours the lip paint's opening curves. The corners are the outermost places where each outline still has both borders.
//!
//! For each outline it gives the largest miss along the curve, so that a fault in one place cannot hide behind a good median: the
//! largest distance from any point of KOTOR's outline to ours, or of ours to KOTOR's (mm, in the head frame, with no line-up), and the
//! largest height miss of each border where both read. It also gives the median miss, each corner's miss and the miss of the mouth line.
//! A head is flagged when the shape's largest miss passes MARK_SHAPE (3.5 mm) or the paint's passes MARK_PAINT (2.5 mm). The marks sit
//! above each outline's own wobble: the shape's left half against its mirrored right half misses by 2.4 mm on a typical KOTOR head, and
//! two tracing passes of the same painted lips differ by 1.7 mm (upper) and 1.9 mm (lower) at their worst point on a typical head.
//!
//! Usage: `r148_lip_front <label=build dir> ...`, env `TRACED` (KOTOR's traced painted lips), `KOTOR_UV` (the folder of KOTOR's faces
//! with their texture coordinates, written by the scratchpad tool `kotor_uv.py`, for the front pictures `PICS`), `KITS` (a folder of kjk kits
//! whose lip paint values replace viewer 2's recipe for their head), `OUT` (json with every curve, for pictures), `HEADS`, `MARK_SHAPE`, `MARK_PAINT`,
//! `FIT_PAINT` (a file: the painted border's sliders of each `KITS` head are fitted to KOTOR's traced outline on the first build and
//! written there, and the build is read with them). With the label
//! `kotor`, KOTOR's left half is read as "ours" against its mirrored right half (check 1), and each head's right half is matched
//! against every head's left half (check 3).

#[path = "../lowlip_common/mod.rs"]
#[allow(dead_code)]
mod common;

use common::lip_cuts::{cut, marks, z_at};
use common::stats::nanmedian;
use common::{Frame, Opening, V3};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const DX: f64 = 0.5;
/// How far out the shape's borders are read, as a share of the half width. Past it the lips taper into the corner, where the
/// landmarks wander, and the outline runs straight to the corner.
const SHAPE_REACH: f64 = 0.9;
/// The front picture's cell, half width and height, in mm.
const PIC: f64 = 0.2;
const PIC_X: f64 = 36.0;
const PIC_H: f64 = 50.0;
/// How much the bend of the shape's smooth outline costs against its landmarks' misses.
const BEND_W_SHAPE: f64 = 8.0;

fn env(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(default)
}

/// A curve across the mouth: (x, y) points from one corner to the other, in the head frame.
type Curve = Vec<[f64; 2]>;

/// One mesh's outlines: the shape's upper and lower borders, the paint's upper and lower borders and the mouth line.
#[derive(Default, Clone)]
struct Outline {
    shape: [Curve; 2],
    paint: [Curve; 2],
    line: Curve,
}

/// KOTOR's face with its texture: positions in the head frame, triangles, each triangle's corners' uv and the texture in linear 0 to 1.
struct Textured {
    v: Vec<V3>,
    f: Vec<[u32; 3]>,
    uv: Vec<[[f64; 2]; 3]>,
    img: image::RgbImage,
}

impl Textured {
    fn load(frame: &Frame, path: &Path) -> Option<Textured> {
        let d: Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
        let v = d["positions"].as_array()?.iter().map(|p| frame.local([0, 1, 2].map(|k| p[k].as_f64().unwrap_or(0.0)))).collect();
        let f = d["triangles"].as_array()?.iter().map(|t| [0, 1, 2].map(|k| t[k].as_u64().unwrap_or(0) as u32)).collect();
        let uv = d["uvs"].as_array()?.iter().map(|t| [0, 1, 2].map(|k| [t[k][0].as_f64().unwrap_or(0.0), t[k][1].as_f64().unwrap_or(0.0)])).collect();
        let img = image::open(d["texture"].as_str()?).ok()?.to_rgb8();
        Some(Textured { v, f, uv, img })
    }

    /// KOTOR's face seen from the front over the mouth: the colour of the front-most skin in each cell of PIC mm, x from -PIC_X to
    /// PIC_X and y from `bottom` up PIC_H mm, row by row from the bottom; NaN where there is none.
    fn front(&self, bottom: f64) -> Picture {
        let (nx, ny) = ((2.0 * PIC_X / PIC).round() as usize, (PIC_H / PIC).round() as usize);
        let mut z = vec![f64::NEG_INFINITY; nx * ny];
        let mut c = vec![[f64::NAN; 3]; nx * ny];
        let (w, h) = (self.img.width() as f64, self.img.height() as f64);
        for (t, uv) in self.f.iter().zip(&self.uv) {
            let q = t.map(|i| self.v[i as usize]);
            if q.iter().all(|p| p[2] < 0.0) || q.iter().all(|p| p[1] < bottom) || q.iter().all(|p| p[1] > bottom + PIC_H) || q.iter().all(|p| p[0].abs() > PIC_X) {
                continue;
            }
            let d = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1]);
            if d.abs() < 1e-12 {
                continue;
            }
            let cell = |x: f64, y: f64| ((x + PIC_X) / PIC, (y - bottom) / PIC);
            let (x0, x1) = (q.iter().map(|p| cell(p[0], 0.0).0).fold(f64::INFINITY, f64::min).floor().max(0.0) as usize, q.iter().map(|p| cell(p[0], 0.0).0).fold(f64::NEG_INFINITY, f64::max).ceil().min(nx as f64 - 1.0) as usize);
            let (y0, y1) = (q.iter().map(|p| cell(0.0, p[1]).1).fold(f64::INFINITY, f64::min).floor().max(0.0) as usize, q.iter().map(|p| cell(0.0, p[1]).1).fold(f64::NEG_INFINITY, f64::max).ceil().min(ny as f64 - 1.0) as usize);
            for iy in y0..=y1 {
                for ix in x0..=x1 {
                    let (px, py) = (-PIC_X + (ix as f64 + 0.5) * PIC, bottom + (iy as f64 + 0.5) * PIC);
                    let b1 = ((px - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (py - q[0][1])) / d;
                    let b2 = ((q[1][0] - q[0][0]) * (py - q[0][1]) - (px - q[0][0]) * (q[1][1] - q[0][1])) / d;
                    let b0 = 1.0 - b1 - b2;
                    if b0 < -1e-9 || b1 < -1e-9 || b2 < -1e-9 {
                        continue;
                    }
                    let pz = b0 * q[0][2] + b1 * q[1][2] + b2 * q[2][2];
                    let k = iy * nx + ix;
                    if pz <= z[k] {
                        continue;
                    }
                    let u = [0, 1].map(|j| b0 * uv[0][j] + b1 * uv[1][j] + b2 * uv[2][j]);
                    let (tx, ty) = ((u[0].rem_euclid(1.0) * w) as u32, ((1.0 - u[1].rem_euclid(1.0)) * h) as u32);
                    let rgb = self.img.get_pixel(tx.min(self.img.width() - 1), ty.min(self.img.height() - 1)).0;
                    z[k] = pz;
                    c[k] = rgb.map(|v| v as f64 / 255.0);
                }
            }
        }
        Picture { nx, ny, c }
    }
}

/// A front picture of a face over the mouth (`Textured::front`).
struct Picture {
    nx: usize,
    ny: usize,
    c: Vec<[f64; 3]>,
}

impl Picture {
    fn save(&self, path: &Path) {
        let mut img = image::RgbImage::new(self.nx as u32, self.ny as u32);
        for iy in 0..self.ny {
            for ix in 0..self.nx {
                let v = self.c[iy * self.nx + ix];
                let p = if v[0].is_nan() { [0, 0, 0] } else { v.map(|x| (x * 255.0).round() as u8) };
                img.put_pixel(ix as u32, (self.ny - 1 - iy) as u32, image::Rgb(p));
            }
        }
        img.save(path).unwrap();
    }
}

/// A smooth lip outline: the two corners' distances from the middle (x > 0 first), and the upper and lower borders' heights over and
/// under the mouth line at KNOTS of the way from the middle to each corner, joined by a smooth curve that reaches 0 at the corner.
/// Its values are, in order: the two corners, then each border's middle and its six knots on the x > 0 side and on the x < 0 side.
#[derive(Clone)]
struct LipCurve {
    p: Vec<f64>,
}

/// The shares of the way from the middle to the corner where a lip curve has a control height, past the middle.
const KNOTS: [f64; 6] = [0.15, 0.3, 0.45, 0.6, 0.75, 0.9];
const PER_BORDER: usize = 1 + 2 * KNOTS.len();

impl LipCurve {
    fn new(corners: [f64; 2], up: f64, lo: f64) -> LipCurve {
        let mut p = vec![corners[0], corners[1]];
        for h in [up, lo] {
            p.push(h);
            for _ in 0..2 * KNOTS.len() {
                p.push(h);
            }
        }
        // the heights fall toward the corners from the start
        let mut c = LipCurve { p };
        for b in 0..2 {
            for s in 0..2 {
                for (j, t) in KNOTS.iter().enumerate() {
                    let i = c.idx(b, s, j + 1);
                    c.p[i] *= (1.0 - t * t).max(0.1);
                }
            }
        }
        c
    }

    /// The index of border `b`'s control `j` (0 the middle, 1 to 6 the knots) on side `s`.
    fn idx(&self, b: usize, s: usize, j: usize) -> usize {
        2 + b * PER_BORDER + if j == 0 { 0 } else { 1 + s * KNOTS.len() + j - 1 }
    }

    /// Border `b`'s height off the mouth line at x, or None past the corner.
    fn height(&self, b: usize, x: f64) -> Option<f64> {
        let s = if x >= 0.0 { 0 } else { 1 };
        let t = x.abs() / self.p[s].max(1.0);
        if t >= 1.0 {
            return None;
        }
        let mut pts = vec![[0.0, self.p[self.idx(b, s, 0)]]];
        for (j, k) in KNOTS.iter().enumerate() {
            pts.push([*k, self.p[self.idx(b, s, j + 1)]]);
        }
        pts.push([1.0, 0.0]);
        Some(head_paint::lips::hermite_at(&pts, t).max(0.0))
    }

    /// The bend of the borders: the sum of the squared second differences of each border's heights from corner to corner, in mm².
    fn bend(&self) -> f64 {
        let mut sum = 0.0;
        for b in 0..2 {
            let mut h = vec![0.0];
            for j in (1..=KNOTS.len()).rev() {
                h.push(self.p[self.idx(b, 1, j)]);
            }
            h.push(self.p[self.idx(b, 0, 0)]);
            for j in 1..=KNOTS.len() {
                h.push(self.p[self.idx(b, 0, j)]);
            }
            h.push(0.0);
            sum += h.windows(3).map(|w| (w[0] - 2.0 * w[1] + w[2]).powi(2)).sum::<f64>();
        }
        sum
    }

    /// The outline every DX mm: (upper, lower) curves in the head frame.
    fn curves(&self, line_at: &dyn Fn(f64) -> f64) -> [Curve; 2] {
        let mut out = [Vec::new(), Vec::new()];
        let (r, l) = (-self.p[1], self.p[0]);
        let mut xs: Vec<f64> = (0..).map(|i| r + i as f64 * DX).take_while(|x| *x < l).collect();
        xs.push(l);
        for x in xs {
            let lx = line_at(x);
            out[0].push([x, lx + self.height(0, x).unwrap_or(0.0)]);
            out[1].push([x, lx - self.height(1, x).unwrap_or(0.0)]);
        }
        out
    }
}

/// Moves each free value up and down by each step in turn, keeping what lowers `energy`, until no step helps.
fn descend(c: &mut LipCurve, free: &[bool], energy: &dyn Fn(&LipCurve) -> f64) {
    let mut best = energy(c);
    for step in [2.0, 1.0, 0.5, 0.25, 0.1] {
        for _ in 0..40 {
            let mut moved = false;
            for i in 0..c.p.len() {
                if !free[i] {
                    continue;
                }
                for d in [step, -step] {
                    let old = c.p[i];
                    c.p[i] = (old + d).max(0.0);
                    let e = energy(c);
                    if e < best - 1e-9 {
                        best = e;
                        moved = true;
                        break;
                    }
                    c.p[i] = old;
                }
            }
            if !moved {
                break;
            }
        }
    }
}

/// A smooth outline through a shape's landmarks, the corners held: each border's heights fitted to the landmarks with a Huber loss of
/// 1 mm, so a landmark that jumps to another facet barely pulls it, plus BEND_W_SHAPE times the outline's bend.
fn fit_shape(raw: &[Curve; 2], corners: [f64; 2], line_at: &dyn Fn(f64) -> f64) -> LipCurve {
    let mid = |b: usize| nanmedian(&raw[b].iter().filter(|p| p[0].abs() < 3.0).map(|p| (p[1] - line_at(p[0])).abs()).collect::<Vec<_>>());
    let (u0, l0) = (mid(0), mid(1));
    let mut c = LipCurve::new(corners, if u0.is_finite() { u0 } else { 5.0 }, if l0.is_finite() { l0 } else { 7.0 });
    let huber = |r: f64| if r.abs() < 1.0 { 0.5 * r * r } else { r.abs() - 0.5 };
    let energy = |c: &LipCurve| -> f64 {
        let mut e = 0.0;
        for b in 0..2 {
            for p in &raw[b] {
                if let Some(h) = c.height(b, p[0]) {
                    let target = if b == 0 { p[1] - line_at(p[0]) } else { line_at(p[0]) - p[1] };
                    e += huber(h - target);
                }
            }
        }
        e + BEND_W_SHAPE * c.bend()
    };
    let mut free = vec![true; c.p.len()];
    free[0] = false;
    free[1] = false;
    descend(&mut c, &free, &energy);
    c
}

/// The lower lip's bottom edge in a shape cut: going down from the lower lip's front toward the fold over the chin, the first place
/// where the skin faces 30 degrees down (it falls back 0.58 mm per mm of height, over 1 mm). Above it the lip faces the viewer.
fn lower_edge(z: &[f64], line: f64, lower: [f64; 2], fold: [f64; 2]) -> f64 {
    let mut y = lower[0] - 0.5;
    while y > fold[0] + 0.5 {
        if z_at(z, line, y + 0.5) - z_at(z, line, y - 0.5) >= 0.58 {
            return y;
        }
        y -= 0.25;
    }
    f64::NAN
}

/// The shape's borders across the mouth, out to `halves` on each side, with the mouth line at x given by `line_at`.
fn shape_outline(v: &[V3], f: &[[u32; 3]], halves: [f64; 2], line_at: &dyn Fn(f64) -> f64) -> [Curve; 2] {
    let mut up = Vec::new();
    let mut lo = Vec::new();
    for (s, sign) in [(1usize, -1.0), (0, 1.0)] {
        let mut xs: Vec<f64> = (0..).map(|k| k as f64 * DX).take_while(|x| *x <= SHAPE_REACH * halves[s]).collect();
        if sign < 0.0 {
            xs.reverse();
            xs.pop();
        }
        for ax in xs {
            let x = sign * ax;
            let lg = line_at(x);
            let z = cut(v, f, x, lg);
            let Some(m) = marks(&z, lg) else { continue };
            up.push([x, m.ridge[0]]);
            if let (Some(l), Some(fd)) = (m.lower, m.fold) {
                let e = lower_edge(&z, lg, l, fd);
                if e.is_finite() {
                    lo.push([x, e]);
                }
            }
        }
    }
    // one smooth outline through the landmarks, which jump between facets
    fit_shape(&[up, lo], halves, line_at).curves(line_at)
}

/// The height of a curve at x, linear between its points, or NaN outside it.
fn at(c: &Curve, x: f64) -> f64 {
    for w in c.windows(2) {
        let (a, b) = (w[0], w[1]);
        if (a[0] <= x && x <= b[0]) || (b[0] <= x && x <= a[0]) {
            let t = if (b[0] - a[0]).abs() < 1e-9 { 0.0 } else { (x - a[0]) / (b[0] - a[0]) };
            return a[1] + t * (b[1] - a[1]);
        }
    }
    f64::NAN
}

fn seg_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let l2 = ab[0] * ab[0] + ab[1] * ab[1];
    let t = if l2 > 0.0 { (((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
    ((p[0] - a[0] - t * ab[0]).powi(2) + (p[1] - a[1] - t * ab[1]).powi(2)).sqrt()
}

/// The closed outline: the upper border from the head's right corner to its left, then the lower border back.
fn closed(b: &[Curve; 2]) -> Curve {
    let mut c = b[0].clone();
    c.extend(b[1].iter().rev());
    if let Some(&first) = c.first() {
        c.push(first);
    }
    c
}

/// The largest distance from a point of `a` to the polyline `b`, and that point.
fn farthest(a: &Curve, b: &Curve) -> (f64, [f64; 2]) {
    let mut best = (0.0, [f64::NAN; 2]);
    for &p in a {
        let d = b.windows(2).map(|w| seg_dist(p, w[0], w[1])).fold(f64::INFINITY, f64::min);
        if d.is_finite() && d > best.0 {
            best = (d, p);
        }
    }
    best
}

/// The numbers comparing one of our outlines (shape or paint) with KOTOR's.
fn compare(k: &[Curve; 2], o: &[Curve; 2]) -> Value {
    if k[0].len() < 4 || o[0].len() < 4 || k[1].len() < 4 || o[1].len() < 4 {
        return json!(null);
    }
    let (kc, oc) = (closed(k), closed(o));
    let (d1, p1) = farthest(&kc, &oc);
    let (d2, p2) = farthest(&oc, &kc);
    let mut borders = Vec::new();
    for b in 0..2 {
        let mut misses = Vec::new();
        let mut worst = (0.0f64, f64::NAN);
        for p in &k[b] {
            let y = at(&o[b], p[0]);
            if y.is_finite() {
                let m = y - p[1];
                misses.push(m.abs());
                if m.abs() > worst.0.abs() {
                    worst = (m, p[0]);
                }
            }
        }
        borders.push(json!({ "largest": worst.0, "at_x": worst.1, "median": nanmedian(&misses) }));
    }
    // each corner: the outline's end on that side, x wider (+) and y higher (+)
    let ends = |c: &Curve| -> [[f64; 2]; 2] {
        let r = c.iter().cloned().fold([f64::INFINITY, 0.0], |m, p| if p[0] < m[0] { p } else { m });
        let l = c.iter().cloned().fold([f64::NEG_INFINITY, 0.0], |m, p| if p[0] > m[0] { p } else { m });
        [r, l]
    };
    let (ke, oe) = (ends(&kc), ends(&oc));
    let corners: Vec<Value> = (0..2).map(|s| json!([(oe[s][0].abs() - ke[s][0].abs()), oe[s][1] - ke[s][1]])).collect();
    let mut dists = Vec::new();
    for &p in &kc {
        dists.push(oc.windows(2).map(|w| seg_dist(p, w[0], w[1])).fold(f64::INFINITY, f64::min));
    }
    json!({
        "largest": d1.max(d2),
        "largest_at": if d1 >= d2 { json!({ "kotor_point": p1 }) } else { json!({ "our_point": p2 }) },
        "median": nanmedian(&dists),
        "upper": borders[0],
        "lower": borders[1],
        "corners": corners,
    })
}

/// KOTOR's lips of one head from the scorecard's file: the mouth line per side and the half widths.
struct KLips {
    cols: [Vec<(f64, f64)>; 2],
    halves: [f64; 2],
}

impl KLips {
    fn of(v: &Value) -> Option<KLips> {
        let side = |s: usize| -> Vec<(f64, f64)> {
            v["columns"][s].as_array().map(|a| a.iter().filter_map(|c| Some((c["x"].as_f64()?, c["line"][1].as_f64()?))).collect()).unwrap_or_default()
        };
        Some(KLips { cols: [side(0), side(1)], halves: [v["halves"][0].as_f64()?, v["halves"][1].as_f64()?] })
    }

    fn line(&self, x: f64) -> f64 {
        let cols = &self.cols[if x >= 0.0 { 0 } else { 1 }];
        let ax = x.abs();
        let mut best = cols[0];
        for c in cols {
            if (c.0 - ax).abs() < (best.0 - ax).abs() {
                best = *c;
            }
        }
        best.1
    }
}

/// KOTOR's outlines of one head: the shape read on its own mesh, the paint from the traced outline of its painted lips. None for a head
/// with no traced outline. With `PICS`, the front picture of its textured face is saved too.
fn kotor_outline(frame: &Frame, uv_dir: Option<&PathBuf>, traced: &Value, name: &str, k: &KLips) -> Option<Outline> {
    let t = traced.get(name)?;
    let (kv, kf) = common::kotor_mesh(frame, name);
    let shape = shape_outline(&kv, &kf, k.halves, &|x| k.line(x));
    if let (Some(dir), Ok(d)) = (uv_dir, std::env::var("PICS"))
        && let Some(tex) = Textured::load(frame, &dir.join(format!("{name}.json")))
    {
        tex.front(k.line(0.0) - 25.0).save(&Path::new(&d).join(format!("{name}.png")));
    }
    let curve = |key: &str| -> Curve { t[key].as_array().into_iter().flatten().filter_map(|p| Some([p[0].as_f64()?, p[1].as_f64()?])).collect() };
    let paint = [curve("upper"), curve("lower")];
    let line = paint[0].iter().map(|p| [p[0], k.line(p[0])]).collect();
    Some(Outline { shape, paint, line })
}

/// A head's lip paint values: viewer 2's recipe, replaced by the kit's when `KITS` holds one.
fn paint_values(name: &str, recipes: &Value, kits: Option<&PathBuf>) -> head_paint::lips::Lips {
    let mut l = head_paint::lips::Lips::DEFAULT;
    for (k, s) in head_paint::lips::SLIDERS.iter().enumerate() {
        if let Some(v) = recipes["heads"][name][format!("lips_{}", s.id)].as_f64() {
            *l.field(k) = v;
        }
    }
    if let Some(dir) = kits
        && let Ok(text) = std::fs::read_to_string(dir.join(name).join("kit.json"))
    {
        let kit: Value = serde_json::from_str(&text).unwrap();
        for e in kit["paint"].as_array().into_iter().flatten() {
            let id = e[0].as_str().unwrap_or("");
            if let Some(k) = head_paint::lips::SLIDERS.iter().position(|s| format!("lips_{}", s.id) == id) {
                *l.field(k) = e[1].as_f64().unwrap_or(0.0);
            }
        }
    }
    l
}

/// The lip paint's layout: its triangles and the mesh vertex of each layout vertex.
fn layout() -> (Vec<[u32; 3]>, Vec<usize>) {
    let dir = Path::new("/Users/david/.claude/tools/likeness-fit/hq/paint/live/layout");
    let u32s = |f: &str| -> Vec<u32> { std::fs::read(dir.join(f)).unwrap().as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c)).collect() };
    (u32s("tris.u32").as_chunks::<3>().0.to_vec(), u32s("vmap.u32").into_iter().map(|v| v as usize).collect())
}

/// Our outlines of one head: the shape on the build, the paint as the lip paint draws it with the head's values.
fn our_outline(frame: &Frame, opening: &Opening, tris: &[[u32; 3]], lay: &(Vec<[u32; 3]>, Vec<usize>), dir: &Path, name: &str, lips: &head_paint::lips::Lips) -> Outline {
    let raw = common::triples_f32(&dir.join(format!("{name}.bin")));
    let p: Vec<V3> = raw.iter().map(|q| frame.local(*q)).collect();
    let pts = opening.points(&p);
    let halves = [pts.iter().map(|q| q[0]).fold(f64::NEG_INFINITY, f64::max), -pts.iter().map(|q| q[0]).fold(f64::INFINITY, f64::min)];
    let shape = shape_outline(&p, tris, halves, &|x| opening.line(&p, x));
    let mut pts_sorted = pts.clone();
    pts_sorted.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let line = pts_sorted.iter().map(|q| [q[0], q[1]]).collect();
    let paint = head_paint::lips::LipHead::new(&raw, &lay.0, &lay.1).map_or([Vec::new(), Vec::new()], |head| painted(frame, &head, lips));
    Outline { shape, paint, line }
}

/// The painted upper and lower borders the lip paint draws on `head` with `lips`, from one corner to the other, in the head frame.
fn painted(frame: &Frame, head: &head_paint::lips::LipHead, lips: &head_paint::lips::Lips) -> [Curve; 2] {
    let shape = head_paint::lips::LipShape::new(lips, head);
    let m = head.frame;
    let r = head_paint::lips::RADIUS_MM;
    [&shape.upper, &shape.lower].map(|c| {
        let mut curve: Curve = c
            .iter()
            .enumerate()
            .filter_map(|(i, &v)| {
                let u = shape.u0 + i as f64 * head_paint::lips::STEP_MM;
                if u < shape.corners[0][0] || u > shape.corners[1][0] {
                    return None;
                }
                let (x, z) = (r * (u / r).sin(), r * (u / r).cos() - r);
                let q = frame.local([0, 1, 2].map(|k| (m.origin[k] + m.across[k] * x + m.forward[k] * z + m.up[k] * v) / 1000.0));
                Some([q[0], q[1]])
            })
            .collect();
        curve.sort_by(|a, b| a[0].total_cmp(&b[0]));
        curve
    })
}

/// The painted border's sliders that `FIT_PAINT` moves.
const BORDER_SLIDERS: [&str; 10] = ["upper_mm", "lower_mm", "width_mm", "bow_mm", "bow_width_mm", "bow_peaks", "corner_point_mm", "taper_up", "taper_lo", "roll_hold"];

/// The painted border's sliders fitted on one head's shape to KOTOR's traced outline: each slider is stepped up and down in turn, from
/// a quarter of its range down to a fiftieth, keeping what lowers the paint's largest miss plus twice its median miss.
fn fit_border(frame: &Frame, raw: &[V3], lay: &(Vec<[u32; 3]>, Vec<usize>), kotor: &[Curve; 2], start: head_paint::lips::Lips) -> (head_paint::lips::Lips, f64, f64) {
    let Some(head) = head_paint::lips::LipHead::new(raw, &lay.0, &lay.1) else { return (start, f64::NAN, f64::NAN) };
    let cost = |l: &head_paint::lips::Lips| -> f64 {
        let c = compare(kotor, &painted(frame, &head, l));
        let (a, b) = (c["largest"].as_f64().unwrap_or(1e3), c["median"].as_f64().unwrap_or(1e3));
        a + 2.0 * b
    };
    let ks: Vec<usize> = BORDER_SLIDERS.iter().map(|id| head_paint::lips::SLIDERS.iter().position(|s| s.id == *id).expect("slider")).collect();
    let mut l = start;
    let before = cost(&l);
    let mut best = before;
    for frac in [0.25, 0.1, 0.05, 0.02] {
        for _ in 0..30 {
            let mut moved = false;
            for &k in &ks {
                let s = &head_paint::lips::SLIDERS[k];
                for d in [1.0, -1.0] {
                    let old = *l.field(k);
                    *l.field(k) = (old + d * frac * (s.max - s.min)).clamp(s.min, s.max);
                    let c = cost(&l);
                    if c < best - 1e-6 {
                        best = c;
                        moved = true;
                        break;
                    }
                    *l.field(k) = old;
                }
            }
            if !moved {
                break;
            }
        }
    }
    (l, before, best)
}

fn mirrored(o: &Outline) -> Outline {
    let flip = |c: &Curve| -> Curve {
        let mut m: Curve = c.iter().map(|p| [-p[0], p[1]]).collect();
        m.sort_by(|a, b| a[0].total_cmp(&b[0]));
        m
    };
    Outline { shape: [flip(&o.shape[0]), flip(&o.shape[1])], paint: [flip(&o.paint[0]), flip(&o.paint[1])], line: flip(&o.line) }
}

/// One half of an outline, x >= 0 (the head's left) or x <= 0, mirrored onto x >= 0.
fn half(o: &Outline, left: bool) -> Outline {
    let take = |c: &Curve| -> Curve {
        let mut m: Curve = c.iter().filter(|p| if left { p[0] >= 0.0 } else { p[0] <= 0.0 }).map(|p| [p[0].abs(), p[1]]).collect();
        m.sort_by(|a, b| a[0].total_cmp(&b[0]));
        m
    };
    Outline { shape: [take(&o.shape[0]), take(&o.shape[1])], paint: [take(&o.paint[0]), take(&o.paint[1])], line: take(&o.line) }
}

/// The largest miss of two outlines' halves (shape or paint), the two borders compared as open curves.
fn half_gap(a: &[Curve; 2], b: &[Curve; 2]) -> f64 {
    let mut worst: f64 = 0.0;
    for k in 0..2 {
        if a[k].len() < 2 || b[k].len() < 2 {
            return f64::NAN;
        }
        worst = worst.max(farthest(&a[k], &b[k]).0).max(farthest(&b[k], &a[k]).0);
    }
    worst
}

fn curve_json(c: &Curve) -> Value {
    json!(c.iter().map(|p| [(p[0] * 100.0).round() / 100.0, (p[1] * 100.0).round() / 100.0]).collect::<Vec<_>>())
}

fn outline_json(o: &Outline) -> Value {
    json!({ "shape_upper": curve_json(&o.shape[0]), "shape_lower": curve_json(&o.shape[1]), "paint_upper": curve_json(&o.paint[0]), "paint_lower": curve_json(&o.paint[1]), "line": curve_json(&o.line) })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: r148_lip_front <label=build dir> ...");
        std::process::exit(2);
    }
    let (mark_shape, mark_paint) = (env("MARK_SHAPE", 3.5), env("MARK_PAINT", 2.5));
    let uv_dir = std::env::var("KOTOR_UV").ok().map(PathBuf::from);
    let traced = common::json_tolerant(Path::new(&std::env::var("TRACED").expect("TRACED")));
    let kits = std::env::var("KITS").ok().map(PathBuf::from);
    let frame = Frame::load();
    let opening = Opening::load();
    let kotor_lips = common::json_tolerant(&common::data().join("makehuman_test/mouth/mouth13/values/lips_kotor_m13.json"));
    let recipes = common::json_tolerant(&common::data().join("paint/live/recipes.json"));
    let tris = common::skin_triangles();
    let lay = layout();
    let names: Vec<String> = match std::env::var("HEADS") {
        Ok(s) if !s.is_empty() => s.split(',').map(str::to_string).collect(),
        _ => common::heads(),
    };
    let kotor: Vec<Option<Outline>> = common::par_map(&names, |name| {
        let k = KLips::of(&kotor_lips[name.as_str()])?;
        kotor_outline(&frame, uv_dir.as_ref(), &traced, name, &k)
    });
    // FIT_PAINT=<file> with one build dir: fits each KITS head's painted border to KOTOR's traced outline on that build, writes the
    // fitted values as "fit <head> before -> after: id=v,..." lines, and reads the build with them
    let mut fitted: std::collections::HashMap<String, head_paint::lips::Lips> = std::collections::HashMap::new();
    if let (Ok(file), Some(dir)) = (std::env::var("FIT_PAINT"), args.first().and_then(|a| a.split_once('=')).map(|(_, d)| PathBuf::from(d))) {
        let mut lines = Vec::new();
        for (name, k) in names.iter().zip(&kotor) {
            let Some(k) = k else { continue };
            if !kits.as_ref().is_some_and(|d| d.join(name).join("kit.json").exists()) {
                continue;
            }
            let raw = common::triples_f32(&dir.join(format!("{name}.bin")));
            let (l, before, after) = fit_border(&frame, &raw, &lay, &k.paint, paint_values(name, &recipes, kits.as_ref()));
            let vals: Vec<String> = BORDER_SLIDERS.iter().map(|id| {
                let i = head_paint::lips::SLIDERS.iter().position(|s| s.id == *id).unwrap();
                format!("lips_{id}={:.3}", l.values()[i])
            }).collect();
            lines.push(format!("fit {name} {before:.2} -> {after:.2}: {}", vals.join(",")));
            fitted.insert(name.clone(), l);
        }
        println!("{}", lines.join("\n"));
        std::fs::write(&file, lines.join("\n") + "\n").unwrap();
    }
    let mut out = serde_json::Map::new();
    let mut curves = serde_json::Map::new();
    for (name, k) in names.iter().zip(&kotor) {
        if let Some(k) = k {
            curves.insert(format!("kotor/{name}"), outline_json(k));
        }
    }
    for a in &args {
        let (label, dir) = a.split_once('=').map(|(l, d)| (l.to_string(), PathBuf::from(d))).unwrap_or((a.clone(), PathBuf::from(a)));
        let is_kotor = dir.to_str() == Some("kotor");
        let rows: Vec<(String, Option<(Outline, Value)>)> = common::par_map(&names.iter().cloned().zip(kotor.iter()).collect::<Vec<_>>(), |(name, k)| {
            let Some(k) = k else { return (name.clone(), None) };
            let ours = if is_kotor { mirrored(k) } else { our_outline(&frame, &opening, &tris, &lay, &dir, name, &fitted.get(name).copied().unwrap_or_else(|| paint_values(name, &recipes, kits.as_ref()))) };
            let line_miss: Vec<f64> = k.line.iter().filter_map(|p| Some(at(&ours.line, p[0]) - p[1]).filter(|m| m.is_finite())).collect();
            let line_largest = line_miss.iter().cloned().fold(0.0f64, |m, x| if x.abs() > m.abs() { x } else { m });
            let paint_on_shape = compare(&ours.shape, &ours.paint);
            let rec = json!({
                "shape": compare(&k.shape, &ours.shape),
                "paint": compare(&k.paint, &ours.paint),
                "line": { "largest": line_largest, "median": nanmedian(&line_miss.iter().map(|x| x.abs()).collect::<Vec<_>>()) },
                "our_paint_off_our_shape": paint_on_shape,
            });
            (name.clone(), Some((ours, rec)))
        });
        let f = |v: &Value, p: &[&str]| -> f64 {
            let mut x = v;
            for k in p {
                x = &x[*k];
            }
            x.as_f64().unwrap_or(f64::NAN)
        };
        println!(
            "{label}: {:<20} {:>7} {:>7} {:>7} {:>7} | {:>7} {:>7} {:>7} {:>7} {:>11} | {:>6} | {:>7}",
            "head", "shape", "up", "low", "corner", "paint", "up", "low", "median", "corner w,h", "line", "p-s"
        );
        let mut per = serde_json::Map::new();
        let mut flagged = Vec::new();
        let (mut ls, mut lp, mut ms, mut mp) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (name, row) in rows {
            let Some((ours, rec)) = row else {
                println!("{name:<20} no KOTOR outline");
                continue;
            };
            curves.insert(format!("{label}/{name}"), outline_json(&ours));
            let (s, p) = (&rec["shape"], &rec["paint"]);
            let cw = |v: &Value| -> String {
                let c = &v["corners"];
                format!("{:+.1},{:+.1}", 0.5 * (c[0][0].as_f64().unwrap_or(f64::NAN) + c[1][0].as_f64().unwrap_or(f64::NAN)), 0.5 * (c[0][1].as_f64().unwrap_or(f64::NAN) + c[1][1].as_f64().unwrap_or(f64::NAN)))
            };
            println!(
                "{name:<20} {:>7.2} {:>+7.2} {:>+7.2} {:>7} | {:>7.2} {:>+7.2} {:>+7.2} {:>7.2} {:>11} | {:>+6.2} | {:>7.2}",
                f(s, &["largest"]),
                f(s, &["upper", "largest"]),
                f(s, &["lower", "largest"]),
                cw(s),
                f(p, &["largest"]),
                f(p, &["upper", "largest"]),
                f(p, &["lower", "largest"]),
                f(p, &["median"]),
                cw(p),
                f(&rec, &["line", "largest"]),
                f(&rec, &["our_paint_off_our_shape", "largest"]),
            );
            ls.push(f(s, &["largest"]));
            lp.push(f(p, &["largest"]));
            ms.push(f(s, &["median"]));
            mp.push(f(p, &["median"]));
            if f(s, &["largest"]) > mark_shape || f(p, &["largest"]) > mark_paint {
                flagged.push(name.clone());
            }
            per.insert(name, rec);
        }
        println!(
            "{label}: largest miss on a typical head, shape {:.2} mm and paint {:.2} mm; median miss, shape {:.2} mm and paint {:.2} mm",
            nanmedian(&ls),
            nanmedian(&lp),
            nanmedian(&ms),
            nanmedian(&mp)
        );
        println!("{label}: {} of {} heads flagged (largest miss over {mark_shape} mm on the shape or {mark_paint} mm on the paint): {}", flagged.len(), per.len(), flagged.join(", "));
        if is_kotor {
            // check 3: each head's right half against every head's left half, paint and shape
            let halves: Vec<Option<(Outline, Outline)>> = kotor.iter().map(|k| k.as_ref().map(|k| (half(k, true), half(k, false)))).collect();
            for (what, pick) in [("paint", 1usize), ("shape", 0)] {
                let mut own = 0;
                let mut total = 0;
                let mut self_gaps = Vec::new();
                let mut other_gaps = Vec::new();
                for (i, hi) in halves.iter().enumerate() {
                    let Some((_, right)) = hi else { continue };
                    let mut best = (f64::INFINITY, usize::MAX);
                    for (j, hj) in halves.iter().enumerate() {
                        let Some((left, _)) = hj else { continue };
                        let g = if pick == 1 { half_gap(&right.paint, &left.paint) } else { half_gap(&right.shape, &left.shape) };
                        if !g.is_finite() {
                            continue;
                        }
                        if i == j {
                            self_gaps.push(g);
                        } else {
                            other_gaps.push(g);
                        }
                        if g < best.0 {
                            best = (g, j);
                        }
                    }
                    if best.1 != usize::MAX {
                        total += 1;
                        if best.1 == i {
                            own += 1;
                        }
                    }
                }
                println!(
                    "proof, {what}: a head's right half against its own left half, largest miss {:.2} mm on a typical head; against another head's {:.2} mm; the nearest left half is its own for {own} of {total} heads",
                    nanmedian(&self_gaps),
                    nanmedian(&other_gaps)
                );
            }
        }
        out.insert(label, json!({ "flagged": flagged, "heads": per }));
    }
    if let Ok(p) = std::env::var("OUT") {
        std::fs::write(p, serde_json::to_string(&json!({ "readings": out, "curves": curves })).unwrap()).unwrap();
    }
}
