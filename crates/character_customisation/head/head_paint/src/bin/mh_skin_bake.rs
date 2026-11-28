//! Carries a MakeHuman skin texture into our head's texture layout, for the skin texture sliders (`head_paint::skin`). This is a tool for
//! making data and never ships.
//!
//! Our head's mesh is MakeHuman's head, cut out of its base mesh, with the same triangles in the same order. Each vertex keeps the point
//! of MakeHuman's own texture layout that it had there, so no fitting is needed: a pixel of our layout lies in one of our triangles with
//! some barycentric weights, and the same weights in the same triangle of MakeHuman's layout give the point of the skin texture to read.
//! The corners are taken from the mesh's triangles and not from the layout's vertices, because a vertex on one of MakeHuman's texture seams
//! has two copies with two different texture points.
//!
//! The tool writes two pictures of the 2,048-pixel layout, rows from the top as the GPU painter writes them:
//! - `<name>_colour.png`, the texture's colour as is, in sRGB;
//! - `<name>_detail.png`, the texture's detail: for each channel, log2 of the linear colour divided by the texture's local mean around the
//!   point, stored as 128 + 64 times that number. The local mean is a Gaussian of `--sigma-mm` millimetres of skin, taken over the head's
//!   part of MakeHuman's texture only, so the body and the background around it never leak in.
//!
//! With `--masks <dir>`, the folder of MPFB's CC0 region masks (`mpfb_lips.jpg`, `mpfb_eyelids.jpg` and `mpfb_inside-mouth.jpg`, in
//! MakeHuman's layout), the lips, the eye openings and the inside of the mouth count for nothing in the local mean, and the detail fades
//! to nothing over them, because our own lip and eye layers paint those parts. The mean is also taken again twice with less weight on
//! spots far from it, so a dark nostril or a stubble dot does not darken the skin's mean around it. Holes such as the nostrils are left
//! out of the detail too, and the detail's lightening, darkening and change of colour are held within the limits below.
//!
//! Usage: mh_skin_bake <live dir> <makehuman head.json> <skin png> <out dir> <name> [--sigma-mm <mm>] [--masks <dir>] [--preview]
//! The live dir holds `layout/uv.f64`, `layout/tris.u32` and `layout/mesh_tris.u32`. The head.json is `export_mh.py`'s, with `pos` in
//! metres, `uv` and `idx`, on the same 4,750 vertices as the layout's mesh.

use head_paint::pixel_map::{PixelMap, grow_over_seams, nearest_true};
use std::path::Path;

const RES: usize = 2048;
/// How far the colour of MakeHuman's head grows past the edges of its patches before it is read, in pixels of the skin texture, so that
/// a point on a patch's edge never reads the body or the background beside it.
const SOURCE_GROWTH: f64 = 6.0;
/// How far our layout's patches grow over their seams in the written pictures, in pixels, as the painter's finish pass does.
const SEAM_GROWTH: f64 = 8.0;
/// The detail's log2 ratio is stored as 128 + `DETAIL_SCALE` times it, so a byte holds ratios from a quarter to four times the mean.
const DETAIL_SCALE: f64 = 64.0;
/// The largest darkening and lightening the detail keeps, as powers of two: a spot is at most 1.6 times darker and 1.2 times lighter than
/// its mean. Lightening is held closer because MakeHuman's skins have light painted on the nose and the cheekbones, which on our lit head
/// reads as a pale grey patch.
const DETAIL_DARKEST: f64 = -0.7;
const DETAIL_LIGHTEST: f64 = 0.25;
/// The largest change of one channel against the spot's change of lightness, as a power of two, so that a spot may turn redder or browner
/// but never green, blue or grey.
const DETAIL_COLOUR_LIMIT: f64 = 0.12;
/// A spot darker than this share of its mean is a hole, such as a nostril, and the detail leaves it out with the skin around it.
const HOLE_SHARE: f64 = 0.5;
const HOLE_GROWTH_MM: f64 = 1.5;
/// The spread of the second and third means' weights: a spot whose lightness is 2^ROBUST_SPREAD times its mean gets e^-1 of the weight.
const ROBUST_SPREAD: f64 = 0.3;
/// The region masks and how far each is widened, in millimetres of skin, before it is left out of the mean and the detail. The lids' mask
/// is widened the most, because MakeHuman paints a dark socket round the eye, which our eye layer paints in its own place.
const MASKS: [(&str, f64); 3] = [("mpfb_lips.jpg", 2.0), ("mpfb_eyelids.jpg", 5.0), ("mpfb_inside-mouth.jpg", 2.0)];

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

fn bilinear(img: &[[f64; 3]], w: usize, h: usize, x: f64, y: f64) -> [f64; 3] {
    let (x, y) = ((x - 0.5).clamp(0.0, (w - 1) as f64), (y - 0.5).clamp(0.0, (h - 1) as f64));
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (fx, fy) = (x - x0 as f64, y - y0 as f64);
    let at = |xx: usize, yy: usize| img[yy * w + xx];
    std::array::from_fn(|c| {
        let top = at(x0, y0)[c] * (1.0 - fx) + at(x1, y0)[c] * fx;
        let bottom = at(x0, y1)[c] * (1.0 - fx) + at(x1, y1)[c] * fx;
        top * (1.0 - fy) + bottom * fy
    })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 6 {
        eprintln!("usage: mh_skin_bake <live dir> <makehuman head.json> <skin png> <out dir> <name> [--sigma-mm <mm>] [--preview]");
        std::process::exit(2);
    }
    let live = Path::new(&args[1]);
    let out = Path::new(&args[4]);
    let name = &args[5];
    let mut sigma_mm = 6.0;
    let mut preview = false;
    let mut masks: Option<String> = None;
    let mut k = 6;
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
            other => panic!("unknown argument {other}"),
        }
        k += 1;
    }
    std::fs::create_dir_all(out).expect("out dir");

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

    let skin = image::open(&args[3]).expect("skin png").to_rgb8();
    let (w, h) = (skin.width() as usize, skin.height() as usize);
    let colour: Vec<[f64; 3]> = skin.pixels().map(|p| [to_linear(p[0]), to_linear(p[1]), to_linear(p[2])]).collect();

    // The pixels of the skin texture that MakeHuman's head covers, and its scale in pixels per millimetre of skin, the median over its
    // triangles.
    assert_eq!(w, h, "the skin texture must be square");
    let head_map = PixelMap::new(&mh_uv, &mesh_triangles, w);
    let mut covered = vec![false; w * h];
    for p in &head_map.pixels {
        covered[p.y as usize * w + p.x as usize] = true;
    }
    // With the masks, the scale is the face's, from the triangles inside MPFB's face mask, because MakeHuman gives the face fewer pixels
    // per millimetre than the scalp.
    let face = masks.as_ref().map(|dir| image::open(Path::new(dir).join("mpfb_face.jpg")).expect("face mask").to_luma8());
    let mut scales: Vec<f64> = mesh_triangles
        .iter()
        .filter(|t| {
            face.as_ref().is_none_or(|m| {
                let c = t.iter().fold([0.0, 0.0], |a, &i| [a[0] + mh_uv[i as usize][0] / 3.0, a[1] + mh_uv[i as usize][1] / 3.0]);
                let (x, y) = (((c[0] * w as f64) as usize).min(w - 1), (((1.0 - c[1]) * h as f64) as usize).min(h - 1));
                m.get_pixel(x as u32, y as u32)[0] > 128
            })
        })
        .filter_map(|t| {
            let [a, b, c] = t.map(|i| pos_mm[i as usize]);
            let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let cr = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
            let area_mm = 0.5 * (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
            let [p, q, r] = t.map(|i| mh_uv[i as usize].map(|x| x * w as f64));
            let area_px = 0.5 * ((q[0] - p[0]) * (r[1] - p[1]) - (r[0] - p[0]) * (q[1] - p[1])).abs();
            (area_mm > 1e-6 && area_px > 1e-6).then(|| (area_px / area_mm).sqrt())
        })
        .collect();
    scales.sort_by(f64::total_cmp);
    let px_per_mm = scales[scales.len() / 2];
    let sigma_px = sigma_mm * px_per_mm;
    eprintln!("{name}: {w} x {h} skin texture, {} head pixels, {px_per_mm:.2} pixels per mm, local mean sigma {sigma_px:.1} pixels", head_map.pixels.len());

    // The share of each pixel that the detail keeps: 0 on the lips, the eye openings and the inside of the mouth, 1 on open skin.
    let keep: Vec<f64> = match &masks {
        None => vec![1.0; w * h],
        Some(dir) => {
            let mut region = vec![0.0f64; w * h];
            for (file, growth) in MASKS {
                let m = image::open(Path::new(dir).join(file)).expect("mask").to_luma8();
                assert_eq!((m.width() as usize, m.height() as usize), (w, h), "a mask must be as large as the skin texture");
                let r: Vec<f64> = m.pixels().map(|p| f64::from(p[0]) / 255.0).collect();
                let grown = masked_blur(&r.iter().map(|&x| [x; 3]).collect::<Vec<_>>(), &vec![1.0; w * h], w, h, growth * px_per_mm);
                for ((out, &x), g) in region.iter_mut().zip(&r).zip(&grown) {
                    *out = out.max(x.max(2.0 * g[0]).min(1.0));
                }
            }
            region.iter().map(|&r| 1.0 - r).collect()
        }
    };
    let luma = |c: &[f64; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let mut weight: Vec<f64> = covered.iter().zip(&keep).map(|(&c, &k)| f64::from(u8::from(c)) * k).collect();
    let base_weight = weight.clone();
    let mut mean = masked_blur(&colour, &weight, w, h, sigma_px);
    for _ in 0..2 {
        for at in 0..w * h {
            let r = (luma(&colour[at]).max(1e-4) / luma(&mean[at]).max(1e-4)).log2() / ROBUST_SPREAD;
            weight[at] = base_weight[at] * (-r * r).exp();
        }
        mean = masked_blur(&colour, &weight, w, h, sigma_px);
    }
    let hole: Vec<[f64; 3]> = (0..w * h).map(|at| [f64::from(u8::from(covered[at] && luma(&colour[at]) < HOLE_SHARE * luma(&mean[at]))); 3]).collect();
    let hole = masked_blur(&hole, &vec![1.0; w * h], w, h, HOLE_GROWTH_MM * px_per_mm);
    let keep: Vec<f64> = keep.iter().zip(&hole).map(|(&k, hl)| k * (1.0 - (3.0 * hl[0]).min(1.0))).collect();
    // Grow the head's colour and mean over the edges of its patches before reading them.
    let nearest = nearest_true(&covered, w, h);
    let grow = |img: &[[f64; 3]]| -> Vec<[f64; 3]> {
        (0..w * h)
            .map(|at| {
                if covered[at] || nearest[at] == u32::MAX {
                    return img[at];
                }
                let s = nearest[at] as usize;
                let (dx, dy) = ((at % w) as f64 - (s % w) as f64, (at / w) as f64 - (s / w) as f64);
                if (dx * dx + dy * dy).sqrt() <= SOURCE_GROWTH { img[s] } else { img[at] }
            })
            .collect()
    };
    let colour = grow(&colour);
    let mean = grow(&mean);
    let keep = grow(&keep.iter().map(|&k| [k; 3]).collect::<Vec<_>>());

    let map = PixelMap::new(&uv, &triangles, RES);
    let mut painted = vec![false; RES * RES];
    let mut colour_out = vec![0u8; 3 * RES * RES];
    let mut detail_out = vec![128u8; 3 * RES * RES];
    let mut preview_out = vec![0u8; 3 * RES * RES];
    for p in &map.pixels {
        let corners = mesh_triangles[p.triangle as usize].map(|i| mh_uv[i as usize]);
        let (mut u, mut v) = (0.0, 0.0);
        for (c, wt) in corners.iter().zip(p.barycentric) {
            u += wt * c[0];
            v += wt * c[1];
        }
        let (x, y) = (u * w as f64, (1.0 - v) * h as f64);
        let c = bilinear(&colour, w, h, x, y);
        let m = bilinear(&mean, w, h, x, y);
        let kept = bilinear(&keep, w, h, x, y)[0];
        let at = p.y as usize * RES + p.x as usize;
        painted[at] = true;
        let grey = (luma(&c).max(1e-4) / luma(&m).max(1e-4)).log2();
        for ch in 0..3 {
            colour_out[3 * at + ch] = to_srgb8(c[ch]);
            let own = (c[ch].max(1e-4) / m[ch].max(1e-4)).log2();
            let ratio = kept * (grey.clamp(DETAIL_DARKEST, DETAIL_LIGHTEST) + (own - grey).clamp(-DETAIL_COLOUR_LIMIT, DETAIL_COLOUR_LIMIT));
            detail_out[3 * at + ch] = (128.0 + DETAIL_SCALE * ratio).round().clamp(0.0, 255.0) as u8;
            // The detail on a flat mid grey, as the slider at 1 lays it over a flat skin.
            preview_out[3 * at + ch] = to_srgb8(0.2 * 2f64.powf(ratio));
        }
    }
    grow_over_seams(&mut colour_out, &painted, RES, SEAM_GROWTH);
    grow_over_seams(&mut detail_out, &painted, RES, SEAM_GROWTH);
    let save = |file: String, data: &[u8]| {
        image::save_buffer(out.join(&file), data, RES as u32, RES as u32, image::ExtendedColorType::Rgb8).unwrap_or_else(|e| panic!("{file}: {e}"));
    };
    save(format!("{name}_colour.png"), &colour_out);
    save(format!("{name}_detail.png"), &detail_out);
    if preview {
        grow_over_seams(&mut preview_out, &painted, RES, SEAM_GROWTH);
        save(format!("{name}_detail_on_grey.png"), &preview_out);
    }
}
