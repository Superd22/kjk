//! The definition layer: the small creases of the head's own shape, drawn the way a painter draws them (issue 66, "Skin style").
//!
//! KOTOR's painted faces draw each small crease, such as the one round a nose wing, the corners of the mouth and the line under the lower
//! lid, as a crisp thin dark line with a lighter band on its lower side, which faces the light. Our shape terms (`ShapeMaps::form_mm`) are
//! worked out at the paint mesh's vertices, 4 to 5 mm apart, so on their own they paint soft smudges a few millimetres wide.
//!
//! This layer keeps only where the shape folds and how deep. It paints the 3 mm form's depth into the texture, blurs it, and finds the
//! middle line of each fold in the picture: a pixel lies on it when the depth is deeper than on either side across the fold, and the fold
//! is deeper than `depth_min_mm`. Lines shorter than `length_min_mm` are dropped. Each middle pixel then draws a dark core `core_mm` wide, and a lighter band `band_mm` wide whose middle
//! lies `band_offset_mm` below the core. "Below" is down the picture, since the layout keeps the face upright. The deeper the fold, the
//! darker its core and the lighter its band.

use crate::live::{Layout, rasterise};
use crate::shading::ShapeMaps;

/// How far from an edge of the layout a fold's middle line must lie, in millimetres. The eyes' openings are holes in the layout, and the
/// depth next to them finds scratches in the inner corners.
const EDGE_MM: f64 = 1.5;

/// The settings of the definition layer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Definition {
    /// The texels of the picture per millimetre of the face.
    pub texels_per_mm: f64,
    /// How much the depth is blurred before the middle lines are found, in millimetres.
    pub blur_mm: f64,
    /// The shallowest fold that is drawn, in millimetres of the 3 mm form.
    pub depth_min_mm: f64,
    /// The share of the skin's colour that the core takes away, per millimetre of depth.
    pub dark: f64,
    /// The share of the skin's colour that the band adds, per millimetre of depth.
    pub light: f64,
    /// The half widths of the core and of the band, in millimetres.
    pub core_mm: f64,
    pub band_mm: f64,
    /// How far below the core the band's middle lies, in millimetres.
    pub band_offset_mm: f64,
    /// The shortest line that is drawn, in millimetres. Shorter folds are specks, which a painter leaves out.
    pub length_min_mm: f64,
}

impl Definition {
    pub const START: Definition = Definition {
        texels_per_mm: 9.0,
        blur_mm: 1.0,
        depth_min_mm: 0.15,
        dark: 0.5,
        light: 0.15,
        core_mm: 0.35,
        band_mm: 0.6,
        band_offset_mm: 1.0,
        length_min_mm: 4.0,
    };
}

/// The middle pixels `(x, y, strength, across x, across y)` that belong to a line of at least `length_min` pixels, counting the pixels
/// that touch each other, diagonals included, as one line.
fn long_lines(
    middle: Vec<(usize, usize, f32, f32, f32)>,
    n: usize,
    length_min: f64,
) -> Vec<(usize, usize, f32, f32, f32)> {
    let mut at = std::collections::HashMap::with_capacity(middle.len());
    for (k, m) in middle.iter().enumerate() {
        at.insert(m.1 * n + m.0, k);
    }
    let mut line = vec![usize::MAX; middle.len()];
    let mut sizes = Vec::new();
    for start in 0..middle.len() {
        if line[start] != usize::MAX {
            continue;
        }
        let id = sizes.len();
        let mut stack = vec![start];
        line[start] = id;
        let mut size = 0;
        while let Some(k) = stack.pop() {
            size += 1;
            let (x, y) = (middle[k].0 as isize, middle[k].1 as isize);
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if let Some(&j) = at.get(&(((y + dy) * n as isize + x + dx) as usize))
                        && line[j] == usize::MAX
                    {
                        line[j] = id;
                        stack.push(j);
                    }
                }
            }
        }
        sizes.push(size);
    }
    middle
        .into_iter()
        .enumerate()
        .filter(|(k, _)| sizes[line[*k]] as f64 >= length_min)
        .map(|(_, m)| m)
        .collect()
}

/// A gaussian blur of `values` by `sigma` texels, where `mask` is 1, normalised by the blurred mask so the layout's edges keep their level.
fn blur(values: &[f32], mask: &[f32], n: usize, sigma: f64) -> Vec<f32> {
    let r = (3.0 * sigma).ceil() as isize;
    let kernel: Vec<f32> = (-r..=r)
        .map(|i| (-(i * i) as f64 / (2.0 * sigma * sigma)).exp() as f32)
        .collect();
    let pass = |src: &[f32], horizontal: bool| {
        let mut out = vec![0.0f32; n * n];
        for y in 0..n {
            for x in 0..n {
                let mut s = 0.0;
                for (k, w) in kernel.iter().enumerate() {
                    let o = k as isize - r;
                    let (xx, yy) = if horizontal {
                        (x as isize + o, y as isize)
                    } else {
                        (x as isize, y as isize + o)
                    };
                    if xx < 0 || yy < 0 || xx >= n as isize || yy >= n as isize {
                        continue;
                    }
                    s += w * src[yy as usize * n + xx as usize];
                }
                out[y * n + x] = s;
            }
        }
        out
    };
    let weighted: Vec<f32> = values.iter().zip(mask).map(|(v, m)| v * m).collect();
    let top = pass(&pass(&weighted, true), false);
    let bottom = pass(&pass(mask, true), false);
    top.iter()
        .zip(&bottom)
        .map(|(t, b)| if *b > 1e-4 { t / b } else { 0.0 })
        .collect()
}

fn sample(f: &[f32], n: usize, x: f64, y: f64) -> f32 {
    let (x0, y0) = (
        x.floor().clamp(0.0, (n - 2) as f64),
        y.floor().clamp(0.0, (n - 2) as f64),
    );
    let (fx, fy) = ((x - x0) as f32, (y - y0) as f32);
    let i = y0 as usize * n + x0 as usize;
    let top = f[i] * (1.0 - fx) + f[i + 1] * fx;
    let bottom = f[i + n] * (1.0 - fx) + f[i + n + 1] * fx;
    top * (1.0 - fy) + bottom * fy
}

/// Draws the creases of the head whose mesh vertices are `positions` (in metres) into `rgba`, a square picture of the layout with rows
/// from the top.
pub fn paint(rgba: &mut [u8], layout: &Layout, positions: &[[f64; 3]], settings: &Definition) {
    let n = ((rgba.len() / 4) as f64).sqrt() as usize;
    let maps = ShapeMaps::compute(positions, &layout.mesh_triangles);
    let depth: Vec<f64> = maps.form_mm.iter().map(|f| (-f[0]).max(0.0)).collect();
    let mut field = vec![0.0f32; n * n];
    let mut mask = vec![0.0f32; n * n];
    rasterise(&layout.uv, &layout.triangles, n, |p| {
        let t = layout.triangles[p.triangle as usize];
        let d: f64 = (0..3)
            .map(|i| p.barycentric[i] * depth[layout.layout_to_mesh[t[i] as usize]])
            .sum();
        let i = p.y as usize * n + p.x as usize;
        field[i] = d as f32;
        mask[i] = 1.0;
    });
    let field = blur(&field, &mask, n, settings.blur_mm * settings.texels_per_mm);
    let everywhere = vec![1.0f32; n * n];
    let inside = blur(&mask, &everywhere, n, EDGE_MM * settings.texels_per_mm);
    let core = settings.core_mm * settings.texels_per_mm;
    let band = settings.band_mm * settings.texels_per_mm;
    let offset = settings.band_offset_mm * settings.texels_per_mm;
    let reach = (offset + 2.5 * band).ceil() as isize;
    let mut dark = vec![0.0f32; n * n];
    let mut light = vec![0.0f32; n * n];
    let h = 2usize;
    let mut middle = Vec::new();
    for y in h..n - h {
        for x in h..n - h {
            let i = y * n + x;
            let f = field[i];
            if inside[i] < 0.99 || (f as f64) < settings.depth_min_mm {
                continue;
            }
            let fxx = (field[i + h] - 2.0 * f + field[i - h]) / (h * h) as f32;
            let fyy = (field[i + h * n] - 2.0 * f + field[i - h * n]) / (h * h) as f32;
            let fxy = (field[i + h * n + h] - field[i + h * n - h] - field[i - h * n + h]
                + field[i - h * n - h])
                / (4 * h * h) as f32;
            let mean = 0.5 * (fxx + fyy);
            let spread = (0.25 * (fxx - fyy) * (fxx - fyy) + fxy * fxy).sqrt();
            let across_curvature = mean - spread;
            if across_curvature >= 0.0 {
                continue;
            }
            let (mut ax, mut ay) = if fxy.abs() > 1e-9 {
                (across_curvature - fyy, fxy)
            } else if fxx < fyy {
                (1.0, 0.0)
            } else {
                (0.0, 1.0)
            };
            let len = (ax * ax + ay * ay).sqrt();
            (ax, ay) = (ax / len, ay / len);
            if ay < 0.0 {
                (ax, ay) = (-ax, -ay);
            }
            let (xf, yf) = (x as f64, y as f64);
            if f < sample(&field, n, xf + ax as f64, yf + ay as f64)
                || f < sample(&field, n, xf - ax as f64, yf - ay as f64)
            {
                continue;
            }
            middle.push((x, y, f - settings.depth_min_mm as f32, ax, ay));
        }
    }
    for (x, y, s, ax, ay) in long_lines(middle, n, settings.length_min_mm * settings.texels_per_mm)
    {
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let (xx, yy) = (x as isize + dx, y as isize + dy);
                if xx < 0 || yy < 0 || xx >= n as isize || yy >= n as isize {
                    continue;
                }
                let j = yy as usize * n + xx as usize;
                let across = dx as f32 * ax + dy as f32 * ay;
                let along = dx as f32 * -ay + dy as f32 * ax;
                let along_weight = (-(along * along) / 1.2).exp();
                let c = s * (-(across / core as f32).powi(2)).exp() * along_weight;
                dark[j] = dark[j].max(c);
                if across > 0.0 {
                    let b = s
                        * (-((across - offset as f32) / band as f32).powi(2)).exp()
                        * along_weight;
                    light[j] = light[j].max(b);
                }
            }
        }
    }
    for i in 0..n * n {
        if mask[i] == 0.0 || (dark[i] == 0.0 && light[i] == 0.0) {
            continue;
        }
        let a = (settings.dark as f32 * dark[i]).min(0.6);
        let b = (settings.light as f32 * light[i]).min(0.3);
        let tint = [0.8f32, 1.0, 1.1];
        for c in 0..3 {
            let v = rgba[4 * i + c] as f32 / 255.0;
            let v = v * (1.0 - a * tint[c]) * (1.0 + b);
            rgba[4 * i + c] = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
}
