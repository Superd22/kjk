//! Carries the detail of MakeHuman skin textures into our head's texture layout, for the skin texture sliders (`head_paint::skin`). This
//! is a tool for making data and never ships.
//!
//! Our head's mesh is MakeHuman's head, cut out of its base mesh, with the same triangles in the same order. Each vertex keeps the point
//! of MakeHuman's own texture layout that it had there, so no fitting is needed: a pixel of our layout lies in one of our triangles with
//! some barycentric weights, and the same weights in the same triangle of MakeHuman's layout give the point of the skin texture to read.
//! The corners are taken from the mesh's triangles and not from the layout's vertices, because a vertex on one of MakeHuman's texture seams
//! has two copies with two different texture points.
//!
//! The detail of a skin is, for each channel, log2 of its linear colour divided by its local mean, a Gaussian of `--sigma-mm` millimetres
//! of skin taken over the head's part of MakeHuman's texture only. Some parts count for nothing in the mean, and the detail fades to
//! nothing over them, because our own layers paint them: the lips, the eye openings and the inside of the mouth (MPFB's CC0 region masks
//! `mpfb_lips.jpg`, `mpfb_eyelids.jpg` and `mpfb_inside-mouth.jpg` in `--masks`), and the inner faces of the lids. The mean is taken
//! again twice with less weight on spots far from it, so a dark nostril does not darken the skin's mean around it. Holes such as the
//! nostrils are left out of the detail.
//!
//! MakeHuman's skins also have light and shade painted in: a highlight down the nose, and shadows round the nose wings, in the inner eye
//! corners and under the brows. That light is not grey. The highlight is paler and less colourful, and the shadows are redder, so the
//! light cannot be told from pigment by its colour. But it sits in about the same place on every skin, because the skins were painted on
//! the same mesh, while each skin's blotches sit in places of their own. So the tool takes the median detail of every skin in the list,
//! texel by texel, smoothed over 1.5 mm, as a map of the painted light. Each skin's own strength of that light is fitted in windows of
//! 4 mm and removed (`without_light`). Where the painted light is strong, the detail keeps less of what is left, because it cannot be
//! told from light either. Last, the strongest spots are held softly (`hold`), so a detail made several times stronger never turns the
//! skin grey, raw or green. Our own shading and sheen paint the light on our heads.
//!
//! Usage: mh_skin_bake <live dir> <makehuman head.json> <skin list> <out dir> --masks <dir> [--sigma-mm <mm>] [--preview]
//! The live dir holds `layout/uv.f64`, `layout/tris.u32` and `layout/mesh_tris.u32`. The head.json is `export_mh.py`'s, with `pos` in
//! metres, `uv`, `idx` and `landmarks`, on the same 4,750 vertices as the layout's mesh. Each line of the skin list is a name and the
//! path of a skin picture. Every skin of the list counts in the map of the painted light. A skin named `-` only counts there. Any other is
//! written as `<out dir>/<name>_detail.png`: 128 + 64 times the detail without the painted light, rows from the top as the GPU painter
//! writes them. With `--preview`, the tool also writes each skin's detail on a flat grey, the light map on a flat grey, and
//! `regions_on_layout.png`, which shows the face mask in red and the share of the detail kept in green.
//!
//! Each named skin also gets `<out dir>/<name>_lips.png`, the skin's painted lips for the lip paint's "Texture lips": over MPFB's lips
//! mask, 128 + 64 times log2 of the lips' linear colour divided by the same local mean of the skin round them, with the painted light
//! kept, because the lips' light is part of their look. It falls to the neutral 128 over `LIPS_EDGE_MM` past the mask, and stays neutral
//! further than `LIPS_REACH_MM` from MakeHuman's mouth landmark, where a few hidden pieces of the head share the lips' texture points.

use head_paint::pixel_map::{PixelMap, grow_over_seams, nearest_true};
use std::path::Path;

const RES: usize = 2048;
/// How far the detail of MakeHuman's head grows past the edges of its patches before it is read, in pixels of the skin texture, so that
/// a point on a patch's edge never reads the body or the background beside it.
const SOURCE_GROWTH: f64 = 6.0;
/// How far our layout's patches grow over their seams in the written pictures, in pixels, as the painter's finish pass does.
const SEAM_GROWTH: f64 = 8.0;
/// The detail's log2 ratio is stored as 128 + `DETAIL_SCALE` times it, so a byte holds ratios from a quarter to four times the mean.
const DETAIL_SCALE: f64 = 64.0;
/// A spot darker than this share of its mean is a hole, such as a nostril, and the detail leaves it out with the skin around it.
const HOLE_SHARE: f64 = 0.5;
const HOLE_GROWTH_MM: f64 = 2.5;
/// The spread of the second and third means' weights: a spot whose lightness is 2^ROBUST_SPREAD times its mean gets e^-1 of the weight.
const ROBUST_SPREAD: f64 = 0.3;
/// The region masks and how far each is widened, in millimetres of skin, before it is left out of the mean and the detail. The lids' mask
/// is widened the most, because MakeHuman paints a dark socket round the eye, which our eye layer paints in its own place.
const MASKS: [(&str, f64); 3] = [("mpfb_lips.jpg", 2.0), ("mpfb_eyelids.jpg", 5.0), ("mpfb_inside-mouth.jpg", 2.0)];
/// The mask that makes the lips picture, and how far past it its colour fades out, in millimetres of skin. MPFB's inside of the mouth is
/// left out: it covers the mouth's hidden pieces, which the lip paint colours by their depth behind the lips.
const LIPS_MASKS: [&str; 1] = ["mpfb_lips.jpg"];
const LIPS_EDGE_MM: f64 = 1.0;
const LIPS_REACH_MM: f64 = 40.0;
/// The inner faces of the lids and the socket: the vertices within `SOCKET_REACH_MM` of MakeHuman's eye landmark, on the front of the
/// eye, that lie behind it. From 18 to 22 mm the count of such vertices stays at 184 per eye, because the socket is closed off by the
/// lids. MPFB's lid mask does not reach these pieces, and MakeHuman paints them red.
const SOCKET_REACH_MM: f64 = 20.0;
const SOCKET_GROWTH_MM: f64 = 1.0;
/// How many skins are read at once.
const THREADS: usize = 4;

fn bytes(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn f64s(path: &Path) -> Vec<f64> {
    bytes(path).as_chunks::<8>().0.iter().map(|c| f64::from_le_bytes(*c)).collect()
}

fn u32s(path: &Path) -> Vec<u32> {
    bytes(path).as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c)).collect()
}

fn to_linear(c: u8) -> f64 {
    let x = f64::from(c) / 255.0;
    if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
}

fn to_srgb8(x: f64) -> u8 {
    let x = x.clamp(0.0, 1.0);
    let s = if x <= 0.0031308 { 12.92 * x } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0).round() as u8
}

fn luma(c: &[f64; 3]) -> f64 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// A Gaussian blur of `values` (three channels per pixel) weighted by `weight`, separable, with the sum of the weights kept beside it so
/// that pixels of weight 0 do not darken their neighbours.
fn masked_blur(values: &[[f64; 3]], weight: &[f64], w: usize, h: usize, sigma: f64) -> Vec<[f64; 3]> {
    let r = (3.0 * sigma).ceil() as isize;
    let kernel: Vec<f64> = (-r..=r).map(|d| (-((d * d) as f64) / (2.0 * sigma * sigma)).exp()).collect();
    let mut a: Vec<[f64; 4]> = values.iter().zip(weight).map(|(v, &m)| [v[0] * m, v[1] * m, v[2] * m, m]).collect();
    let mut b = vec![[0.0; 4]; w * h];
    for (len, step, lines, line_step) in [(w, 1, h, w), (h, w, w, 1)] {
        for line in 0..lines {
            let base = line * line_step;
            for i in 0..len {
                let mut s = [0.0; 4];
                for (k, &g) in kernel.iter().enumerate() {
                    let j = i as isize + k as isize - r;
                    if j < 0 || j >= len as isize {
                        continue;
                    }
                    let v = a[base + j as usize * step];
                    for c in 0..4 {
                        s[c] += g * v[c];
                    }
                }
                b[base + i * step] = s;
            }
        }
        std::mem::swap(&mut a, &mut b);
    }
    a.iter().map(|s| if s[3] > 1e-9 { [s[0] / s[3], s[1] / s[3], s[2] / s[3]] } else { [0.0; 3] }).collect()
}

/// What every skin shares: MakeHuman's head in its texture layout, its scale, and the share of each pixel that the detail keeps.
struct Source {
    size: usize,
    px_per_mm: f64,
    /// The pixels the head covers, in order.
    covered: Vec<u32>,
    /// For each pixel of the texture, the place in `covered` of the covered pixel it reads: itself, or the nearest one within
    /// `SOURCE_GROWTH`; `u32::MAX` if there is none.
    slot: Vec<u32>,
    /// The share of each pixel that the detail keeps, before the holes: 0 on the lips, the eye openings and the inside of the mouth.
    region_keep: Vec<f64>,
}

/// One skin's detail at the covered pixels, as log2 ratios per channel, and the share of each that the detail keeps.
struct Detail {
    log: Vec<[f32; 3]>,
    keep: Vec<f32>,
}

impl Source {
    fn detail(&self, path: &Path, sigma_mm: f64) -> Detail {
        let n = self.size;
        let skin = image::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())).to_rgb8();
        assert_eq!((skin.width() as usize, skin.height() as usize), (n, n), "{}: every skin must be {n} pixels square", path.display());
        let colour: Vec<[f64; 3]> = skin.pixels().map(|p| [to_linear(p[0]), to_linear(p[1]), to_linear(p[2])]).collect();
        let mut is_covered = vec![false; n * n];
        for &at in &self.covered {
            is_covered[at as usize] = true;
        }
        let base_weight: Vec<f64> = self.region_keep.iter().zip(&is_covered).map(|(&k, &c)| if c { k } else { 0.0 }).collect();
        let sigma_px = sigma_mm * self.px_per_mm;
        let mut weight = base_weight.clone();
        let mut mean = masked_blur(&colour, &weight, n, n, sigma_px);
        for _ in 0..2 {
            for at in 0..n * n {
                let r = (luma(&colour[at]).max(1e-4) / luma(&mean[at]).max(1e-4)).log2() / ROBUST_SPREAD;
                weight[at] = base_weight[at] * (-r * r).exp();
            }
            mean = masked_blur(&colour, &weight, n, n, sigma_px);
        }
        let hole: Vec<[f64; 3]> = (0..n * n).map(|at| [f64::from(u8::from(is_covered[at] && luma(&colour[at]) < HOLE_SHARE * luma(&mean[at]))); 3]).collect();
        let hole = masked_blur(&hole, &vec![1.0; n * n], n, n, HOLE_GROWTH_MM * self.px_per_mm);
        let mut log = Vec::with_capacity(self.covered.len());
        let mut keep = Vec::with_capacity(self.covered.len());
        for &at in &self.covered {
            let at = at as usize;
            let (c, m) = (colour[at], mean[at]);
            log.push(std::array::from_fn(|ch| (c[ch].max(1e-4) / m[ch].max(1e-4)).log2() as f32));
            keep.push((self.region_keep[at] * (1.0 - (3.0 * hole[at][0]).min(1.0))) as f32);
        }
        Detail { log, keep }
    }

    /// The value of `values` (one per covered pixel) at a point of the texture in pixels, bilinear over the grown head.
    fn bilinear<const K: usize>(&self, values: &[[f32; K]], x: f64, y: f64) -> [f64; K] {
        let n = self.size;
        let (x, y) = ((x - 0.5).clamp(0.0, (n - 1) as f64), (y - 0.5).clamp(0.0, (n - 1) as f64));
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(n - 1), (y0 + 1).min(n - 1));
        let (fx, fy) = (x - x0 as f64, y - y0 as f64);
        let at = |xx: usize, yy: usize| -> [f64; K] {
            match self.slot[yy * n + xx] {
                u32::MAX => [0.0; K],
                s => values[s as usize].map(f64::from),
            }
        };
        let (a, b, c, d) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
        std::array::from_fn(|k| (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (c[k] * (1.0 - fx) + d[k] * fx) * fy)
    }
}

/// The light map is the median detail of every skin smoothed by a Gaussian of this many millimetres, which keeps the painted highlights and
/// shadows and averages away the blotches some skins share.
const LIGHT_SMOOTH_MM: f64 = 1.5;
/// Each skin's strength of the light is fitted in windows of this many millimetres.
const LIGHT_WINDOW_MM: f64 = 4.0;
/// The light map's strength, as a log2 ratio, below which the fit counts less: where the map is weaker than this, the skin's own detail is
/// mostly its blotches and the fitted strength falls toward 0.
const LIGHT_FLOOR: f64 = 0.04;
/// The most of the light map a skin's fitted strength may remove.
const LIGHT_GAIN_MAX: f64 = 2.0;
/// Where the painted light is strong, what is left after removing it cannot be told from light either, so the detail keeps less of it:
/// the share kept is 1 / (1 + (l / LIGHT_TRUST)^2), where l is the light map's change of lightness as an absolute log2 ratio. On the face
/// the light map's change is under 0.02 at half the texels and under 0.06 at nine tenths.
const LIGHT_TRUST: f64 = 0.08;

/// The detail's spots are held softly within these limits, as log2 ratios: its lightening, its darkening, and each channel's change against
/// the spot's lightness. A spot well inside them keeps its strength, and a spot beyond them bends toward the limit. The strongest spots of
/// a texture are where a doubled detail turns skin grey, raw or green, while most of the detail sits well inside the limits.
const HOLD_LIGHTER: f64 = 0.10;
const HOLD_DARKER: f64 = 0.18;
const HOLD_COLOUR: f64 = 0.04;

/// The detail of one texel held softly within the limits above.
fn hold(d: [f64; 3]) -> [f64; 3] {
    let soft = |x: f64, limit: f64| limit * (x / limit).tanh();
    let grey = luma(&d);
    let held = if grey >= 0.0 { soft(grey, HOLD_LIGHTER) } else { soft(grey, HOLD_DARKER) };
    d.map(|c| held + soft(c - grey, HOLD_COLOUR))
}

/// A skin's detail without the light painted into it, with the share kept in the fourth number, and the share of the detail's variance
/// that the light held, per channel.
///
/// The skin's strength of the light map is fitted per channel in windows of `LIGHT_WINDOW_MM`: the local least-squares scale of the map
/// against the skin's detail, held between 0 and `LIGHT_GAIN_MAX`. A skin that has a painted shadow where the map has one gets it removed,
/// and a skin that lacks it keeps its own skin there, without a pale trace of the map.
fn without_light(source: &Source, skin: &Detail, light: &[[f64; 3]], base_weight: &[f64]) -> (Vec<[f32; 4]>, [f64; 3]) {
    let n = source.size;
    let mut along = vec![[0.0; 3]; n * n];
    let mut power = vec![[0.0; 3]; n * n];
    for (i, &at) in source.covered.iter().enumerate() {
        for ch in 0..3 {
            along[at as usize][ch] = f64::from(skin.log[i][ch]) * light[i][ch];
            power[at as usize][ch] = light[i][ch] * light[i][ch];
        }
    }
    let sigma = LIGHT_WINDOW_MM * source.px_per_mm;
    let along = masked_blur(&along, base_weight, n, n, sigma);
    let power = masked_blur(&power, base_weight, n, n, sigma);
    let mut out = Vec::with_capacity(skin.log.len());
    let mut variance = [[0.0; 2]; 3];
    for (i, &at) in source.covered.iter().enumerate() {
        let at = at as usize;
        let trust = 1.0 / (1.0 + (luma(&light[i]) / LIGHT_TRUST).powi(2));
        let mut o = [skin.log[i][0], skin.log[i][1], skin.log[i][2], skin.keep[i] * trust as f32];
        for ch in 0..3 {
            let gain = (along[at][ch] / (power[at][ch] + LIGHT_FLOOR * LIGHT_FLOOR)).clamp(0.0, LIGHT_GAIN_MAX);
            let d = f64::from(skin.log[i][ch]);
            let unlit = d - gain * light[i][ch];
            o[ch] = unlit as f32;
            if skin.keep[i] > 0.9 {
                variance[ch][0] += d * d;
                variance[ch][1] += unlit * unlit;
            }
        }
        out.push(o);
    }
    (out, variance.map(|v| 1.0 - v[1] / v[0].max(1e-12)))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let usage = "usage: mh_skin_bake <live dir> <makehuman head.json> <skin list> <out dir> --masks <dir> [--sigma-mm <mm>] [--preview]";
    if args.len() < 5 {
        eprintln!("{usage}");
        std::process::exit(2);
    }
    let live = Path::new(&args[1]);
    let out = Path::new(&args[4]);
    let mut sigma_mm = 6.0;
    let mut preview = false;
    let mut masks: Option<String> = None;
    let mut k = 5;
    while k < args.len() {
        match args[k].as_str() {
            "--sigma-mm" => {
                sigma_mm = args[k + 1].parse().expect("--sigma-mm takes a number");
                k += 1;
            }
            "--masks" => {
                masks = Some(args[k + 1].clone());
                k += 1;
            }
            "--preview" => preview = true,
            other => panic!("unknown argument {other}; {usage}"),
        }
        k += 1;
    }
    let masks = masks.unwrap_or_else(|| panic!("--masks is needed; {usage}"));
    let masks = Path::new(&masks);
    std::fs::create_dir_all(out).expect("out dir");
    let list: Vec<(String, String)> = String::from_utf8(bytes(Path::new(&args[3])))
        .expect("skin list")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (name, path) = l.split_once(char::is_whitespace).unwrap_or_else(|| panic!("a skin list line is a name and a path: {l}"));
            (name.to_string(), path.trim().to_string())
        })
        .collect();

    let uv: Vec<[f64; 2]> = f64s(&live.join("layout/uv.f64")).chunks(2).map(|c| [c[0], c[1]]).collect();
    let triangles: Vec<[u32; 3]> = u32s(&live.join("layout/tris.u32")).chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
    let mesh_triangles: Vec<[u32; 3]> = u32s(&live.join("layout/mesh_tris.u32")).chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
    assert_eq!(triangles.len(), mesh_triangles.len(), "the layout and the mesh must have the same triangles");

    let head: serde_json::Value = serde_json::from_slice(&bytes(Path::new(&args[2]))).expect("head.json");
    let nums = |key: &str| -> Vec<f64> { head[key].as_array().expect(key).iter().map(|v| v.as_f64().unwrap()).collect() };
    let mh_uv: Vec<[f64; 2]> = nums("uv").chunks(2).map(|c| [c[0], c[1]]).collect();
    let pos_mm: Vec<[f64; 3]> = nums("pos").chunks(3).map(|c| [1000.0 * c[0], 1000.0 * c[1], 1000.0 * c[2]]).collect();
    let idx: Vec<u32> = nums("idx").iter().map(|&x| x as u32).collect();
    assert_eq!(idx.len(), 3 * mesh_triangles.len(), "head.json must hold the mesh's triangles");
    for (t, m) in idx.chunks(3).zip(&mesh_triangles) {
        assert_eq!(t, m, "head.json's triangles must be the layout's mesh triangles");
    }

    // The pixels of the skin texture that MakeHuman's head covers, and the face's scale in pixels per millimetre of skin: the median over
    // the triangles inside MPFB's face mask, because MakeHuman gives the face fewer pixels per millimetre than the scalp.
    let n = image::image_dimensions(&list[0].1).unwrap_or_else(|e| panic!("{}: {e}", list[0].1)).0 as usize;
    let head_map = PixelMap::new(&mh_uv, &mesh_triangles, n);
    let mut is_covered = vec![false; n * n];
    for p in &head_map.pixels {
        is_covered[p.y as usize * n + p.x as usize] = true;
    }
    let face = image::open(masks.join("mpfb_face.jpg")).expect("face mask").to_luma8();
    let mut scales: Vec<f64> = mesh_triangles
        .iter()
        .filter(|t| {
            let c = t.iter().fold([0.0, 0.0], |a, &i| [a[0] + mh_uv[i as usize][0] / 3.0, a[1] + mh_uv[i as usize][1] / 3.0]);
            let (x, y) = (((c[0] * n as f64) as usize).min(n - 1), (((1.0 - c[1]) * n as f64) as usize).min(n - 1));
            face.get_pixel(x as u32, y as u32)[0] > 128
        })
        .filter_map(|t| {
            let [a, b, c] = t.map(|i| pos_mm[i as usize]);
            let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let cr = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
            let area_mm = 0.5 * (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
            let [p, q, r] = t.map(|i| mh_uv[i as usize].map(|x| x * n as f64));
            let area_px = 0.5 * ((q[0] - p[0]) * (r[1] - p[1]) - (r[0] - p[0]) * (q[1] - p[1])).abs();
            (area_mm > 1e-6 && area_px > 1e-6).then(|| (area_px / area_mm).sqrt())
        })
        .collect();
    scales.sort_by(f64::total_cmp);
    let px_per_mm = scales[scales.len() / 2];
    eprintln!("{n} x {n} skins, {} head pixels, {px_per_mm:.2} pixels per mm, local mean sigma {:.1} pixels", head_map.pixels.len(), sigma_mm * px_per_mm);

    let mut region = vec![0.0f64; n * n];
    for (file, growth) in MASKS {
        let m = image::open(masks.join(file)).expect("mask").to_luma8();
        assert_eq!((m.width() as usize, m.height() as usize), (n, n), "a mask must be as large as the skins");
        let r: Vec<f64> = m.pixels().map(|p| f64::from(p[0]) / 255.0).collect();
        let grown = masked_blur(&r.iter().map(|&x| [x; 3]).collect::<Vec<_>>(), &vec![1.0; n * n], n, n, growth * px_per_mm);
        for ((out, &x), g) in region.iter_mut().zip(&r).zip(&grown) {
            *out = out.max(x.max(2.0 * g[0]).min(1.0));
        }
    }
    let socket: Vec<f64> = pos_mm
        .iter()
        .map(|v| {
            let inside = ["eyeL", "eyeR"].iter().any(|key| {
                let e: Vec<f64> = head["landmarks"][key].as_array().expect("eye landmark").iter().map(|x| 1000.0 * x.as_f64().unwrap()).collect();
                let d = ((v[0] - e[0]).powi(2) + (v[1] - e[1]).powi(2) + (v[2] - e[2]).powi(2)).sqrt();
                d < SOCKET_REACH_MM && v[2] < e[2]
            });
            f64::from(u8::from(inside))
        })
        .collect();
    let mut inner = vec![[0.0f64; 3]; n * n];
    for p in &head_map.pixels {
        let t = mesh_triangles[p.triangle as usize];
        let e: f64 = t.iter().zip(p.barycentric).map(|(&i, w)| w * socket[i as usize]).sum();
        inner[p.y as usize * n + p.x as usize] = [e; 3];
    }
    let grown = masked_blur(&inner, &vec![1.0; n * n], n, n, SOCKET_GROWTH_MM * px_per_mm);
    for ((out, e), g) in region.iter_mut().zip(&inner).zip(&grown) {
        *out = out.max(e[0].max(2.0 * g[0]).min(1.0));
    }
    let covered: Vec<u32> = (0..n * n).filter(|&at| is_covered[at]).map(|at| at as u32).collect();
    let mut place = vec![u32::MAX; n * n];
    for (i, &at) in covered.iter().enumerate() {
        place[at as usize] = i as u32;
    }
    let nearest = nearest_true(&is_covered, n, n);
    let slot: Vec<u32> = (0..n * n)
        .map(|at| {
            if is_covered[at] {
                return place[at];
            }
            if nearest[at] == u32::MAX {
                return u32::MAX;
            }
            let s = nearest[at] as usize;
            let (dx, dy) = ((at % n) as f64 - (s % n) as f64, (at / n) as f64 - (s / n) as f64);
            if (dx * dx + dy * dy).sqrt() <= SOURCE_GROWTH { place[s] } else { u32::MAX }
        })
        .collect();
    let source = Source { size: n, px_per_mm, covered, slot, region_keep: region.iter().map(|&r| 1.0 - r).collect() };
    let mut lips_region = vec![0.0f64; n * n];
    for file in LIPS_MASKS {
        let m = image::open(masks.join(file)).expect("mask").to_luma8();
        // The masks are JPEG pictures, whose faint noise away from the mask would spread the lips' colour over the whole head.
        let r: Vec<[f64; 3]> = m.pixels().map(|p| [((f64::from(p[0]) / 255.0 - 0.1) / 0.8).clamp(0.0, 1.0); 3]).collect();
        let grown = masked_blur(&r, &vec![1.0; n * n], n, n, LIPS_EDGE_MM * px_per_mm);
        for ((out, x), g) in lips_region.iter_mut().zip(&r).zip(&grown) {
            *out = out.max(x[0].max(2.0 * g[0]).min(1.0));
        }
    }

    let mut details: Vec<Option<Detail>> = (0..list.len()).map(|_| None).collect();
    for (chunk, slots) in list.chunks(THREADS).zip(details.chunks_mut(THREADS)) {
        std::thread::scope(|s| {
            for ((_, path), slot) in chunk.iter().zip(slots.iter_mut()) {
                let source = &source;
                s.spawn(move || *slot = Some(source.detail(Path::new(path), sigma_mm)));
            }
        });
    }
    let details: Vec<Detail> = details.into_iter().map(Option::unwrap).collect();

    // The light map: the median detail of every skin, texel by texel and channel by channel, smoothed.
    let mut median = vec![[0.0f64; 3]; n * n];
    let mut column = vec![0f32; details.len()];
    for (i, &at) in source.covered.iter().enumerate() {
        for ch in 0..3 {
            for (c, d) in column.iter_mut().zip(&details) {
                *c = d.log[i][ch] * d.keep[i];
            }
            column.sort_by(f32::total_cmp);
            let mid = column.len() / 2;
            median[at as usize][ch] = f64::from(if column.len() % 2 == 1 { column[mid] } else { 0.5 * (column[mid - 1] + column[mid]) });
        }
    }
    let base_weight: Vec<f64> = (0..n * n).map(|at| if is_covered[at] { source.region_keep[at] } else { 0.0 }).collect();
    let light_full = masked_blur(&median, &base_weight, n, n, LIGHT_SMOOTH_MM * px_per_mm);
    let light: Vec<[f64; 3]> = source.covered.iter().map(|&at| light_full[at as usize]).collect();
    {
        let mut v: Vec<f64> = light.iter().zip(&source.covered).filter(|(_, at)| face.get_pixel(**at % n as u32, **at / n as u32)[0] > 128).map(|(l, _)| luma(l).abs()).collect();
        v.sort_by(f64::total_cmp);
        let q = |f: f64| v[((v.len() - 1) as f64 * f) as usize];
        eprintln!("light map lightness on the face, absolute log2: 50% {:.3} 90% {:.3} 99% {:.3} max {:.3}", q(0.5), q(0.9), q(0.99), q(1.0));
    }

    let map = PixelMap::new(&uv, &triangles, RES);
    let points: Vec<(usize, f64, f64)> = map
        .pixels
        .iter()
        .map(|p| {
            let corners = mesh_triangles[p.triangle as usize].map(|i| mh_uv[i as usize]);
            let (mut u, mut v) = (0.0, 0.0);
            for (c, wt) in corners.iter().zip(p.barycentric) {
                u += wt * c[0];
                v += wt * c[1];
            }
            (p.y as usize * RES + p.x as usize, u * n as f64, (1.0 - v) * n as f64)
        })
        .collect();
    let mouth: Vec<f64> = head["landmarks"]["mouth"].as_array().expect("mouth landmark").iter().map(|x| 1000.0 * x.as_f64().unwrap()).collect();
    let near_mouth: Vec<bool> = map
        .pixels
        .iter()
        .map(|p| {
            let t = mesh_triangles[p.triangle as usize];
            let mut q = [0.0; 3];
            for (&i, w) in t.iter().zip(p.barycentric) {
                for k in 0..3 {
                    q[k] += w * pos_mm[i as usize][k];
                }
            }
            ((q[0] - mouth[0]).powi(2) + (q[1] - mouth[1]).powi(2) + (q[2] - mouth[2]).powi(2)).sqrt() < LIPS_REACH_MM
        })
        .collect();
    let mut painted = vec![false; RES * RES];
    for &(at, _, _) in &points {
        painted[at] = true;
    }
    let save = |file: String, mut data: Vec<u8>| {
        grow_over_seams(&mut data, &painted, RES, SEAM_GROWTH);
        image::save_buffer(out.join(&file), &data, RES as u32, RES as u32, image::ExtendedColorType::Rgb8).unwrap_or_else(|e| panic!("{file}: {e}"));
    };
    if preview {
        let mut light_out = vec![0u8; 3 * RES * RES];
        let light32: Vec<[f32; 3]> = light.iter().map(|l| l.map(|x| x as f32)).collect();
        for &(at, x, y) in &points {
            let l = source.bilinear(&light32, x, y);
            for ch in 0..3 {
                light_out[3 * at + ch] = to_srgb8(0.2 * 2f64.powf(l[ch]));
            }
        }
        save("painted_light_on_grey.png".into(), light_out);
        let mut region_out = vec![0u8; 3 * RES * RES];
        let face_keep: Vec<[f32; 2]> = source.covered.iter().map(|&at| [f32::from(u8::from(face.get_pixel(at % n as u32, at / n as u32)[0] > 128)), source.region_keep[at as usize] as f32]).collect();
        for &(at, x, y) in &points {
            let r = source.bilinear(&face_keep, x, y);
            region_out[3 * at] = (255.0 * r[0]) as u8;
            region_out[3 * at + 1] = (255.0 * r[1]) as u8;
        }
        save("regions_on_layout.png".into(), region_out);
    }
    for ((name, _), detail) in list.iter().zip(&details) {
        if name == "-" {
            continue;
        }
        let (unlit, removed) = without_light(&source, detail, &light, &base_weight);
        eprintln!("{name}: the light removed {:.0}% {:.0}% {:.0}% of the detail's variance in red, green and blue", 100.0 * removed[0], 100.0 * removed[1], 100.0 * removed[2]);
        let mut detail_out = vec![128u8; 3 * RES * RES];
        let mut preview_out = vec![0u8; 3 * RES * RES];
        let mut spread = [0f64; 2];
        for &(at, x, y) in &points {
            let v = source.bilinear(&unlit, x, y);
            let held = hold([v[0], v[1], v[2]]);
            for ch in 0..3 {
                let ratio = v[3] * held[ch];
                detail_out[3 * at + ch] = (128.0 + DETAIL_SCALE * ratio).round().clamp(0.0, 255.0) as u8;
                preview_out[3 * at + ch] = to_srgb8(0.2 * 2f64.powf(ratio));
            }
            spread[0] += 1.0;
            spread[1] += (v[3] * luma(&held)).powi(2);
        }
        eprintln!("{name}: lightness detail sd {:.3} (log2)", (spread[1] / spread[0]).sqrt());
        save(format!("{name}_detail.png"), detail_out);
        let lips: Vec<[f32; 4]> = detail.log.iter().zip(&source.covered).map(|(l, &at)| [l[0], l[1], l[2], lips_region[at as usize] as f32]).collect();
        let mut lips_out = vec![128u8; 3 * RES * RES];
        for (&(at, x, y), _) in points.iter().zip(&near_mouth).filter(|(_, near)| **near) {
            let v = source.bilinear(&lips, x, y);
            for ch in 0..3 {
                lips_out[3 * at + ch] = (128.0 + DETAIL_SCALE * v[3] * v[ch]).round().clamp(0.0, 255.0) as u8;
            }
        }
        save(format!("{name}_lips.png"), lips_out);
        if preview {
            save(format!("{name}_detail_on_grey.png"), preview_out);
        }
    }
}
