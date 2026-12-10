//! The skin grain layer: a fine speckle and sparse specks in the skin's colour, as Kenny Praise's procedural skin shader builds them in
//! Blender ("How I Make Procedural Skin Shaders for Characters", 2026; issue 66, "Skin style"). Only the method and the values shown in the
//! video are taken. The code is our own.
//!
//! The layer makes a second version of the skin's own colour, more saturated and darker. Two patterns, both laid in the texture layout,
//! mix the skin toward it:
//! - the speckle: a fractal gradient noise of three octaves (each half as strong and twice as fine as the one before) whose coarsest
//!   octave is `speckle_mm` across and the others finer, cut hard between 0.532 and 0.544, so each texel is either in a speckle or not. It mixes by
//!   `speckle_mix`. The video's speckle is about 0.1 to 0.2 mm, which is one or two of our texels.
//! - the specks: a smooth nearest-point distance to a jittered grid of cells `speck_mm` wide, where the distance blends between nearby
//!   points (`smoothness` of a cell). A speck shows where the blended distance falls below `speck_size` of a cell, which happens mostly
//!   where several points lie close together, so the specks are sparse and of uneven size. They mix by `speck_mix`.

use crate::live::{Layout, rasterise};
use crate::noise::{gradient_noise, hash3, unit};

/// The settings of the grain layer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grain {
    /// The texels of the picture per millimetre of the face.
    pub texels_per_mm: f64,
    pub speckle_mm: f64,
    pub speckle_mix: f64,
    pub speck_mm: f64,
    pub speck_size: f64,
    pub smoothness: f64,
    pub speck_mix: f64,
    /// How much the second colour's saturation is multiplied by, and its value.
    pub saturation: f64,
    pub value: f64,
}

impl Grain {
    pub const START: Grain =
        Grain { texels_per_mm: 9.0, speckle_mm: 0.22, speckle_mix: 0.5, speck_mm: 1.0, speck_size: 0.05, smoothness: 1.0, speck_mix: 0.6, saturation: 1.3, value: 0.8 };
}

/// Where the speckle's ramp starts and ends, from the video.
const SPECKLE_CUT: (f64, f64) = (0.532, 0.544);

fn smooth_step(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A fractal gradient noise of three octaves at `p`, whose coarsest octave has a feature size of one unit, from about 0 to 1 around 0.5.
pub(crate) fn fractal(p: [f64; 2], seed: u64) -> f64 {
    let (mut sum, mut amplitude, mut total, mut scale) = (0.0, 1.0, 0.0, 1.0);
    for octave in 0..3 {
        sum += amplitude * gradient_noise([p[0] * scale, p[1] * scale, 0.5], seed + octave);
        total += amplitude;
        amplitude *= 0.5;
        scale *= 2.0;
    }
    0.5 + 0.5 * sum / total
}

/// The distance from `p` to the points of a jittered grid of unit cells, blended between nearby points by a polynomial smooth minimum
/// `smoothness` wide, in cells.
fn smooth_nearest(p: [f64; 2], smoothness: f64, seed: u64) -> f64 {
    let (cx, cy) = (p[0].floor() as i64, p[1].floor() as i64);
    let mut blended = 8.0;
    for j in -2..=2 {
        for i in -2..=2 {
            let h = hash3(cx + i, cy + j, 0, seed);
            let q = [(cx + i) as f64 + unit(h, 0), (cy + j) as f64 + unit(h, 16)];
            let d = ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt();
            let k = (0.5 + 0.5 * (blended - d) / smoothness).clamp(0.0, 1.0);
            blended = blended + k * (d - blended) - smoothness * k * (1.0 - k);
        }
    }
    blended
}

/// The hue, saturation and value of `c`, each from 0 to 1.
pub fn rgb_to_hsv(c: [f64; 3]) -> [f64; 3] {
    let max = c[0].max(c[1]).max(c[2]);
    let min = c[0].min(c[1]).min(c[2]);
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == c[0] {
        ((c[1] - c[2]) / d).rem_euclid(6.0)
    } else if max == c[1] {
        (c[2] - c[0]) / d + 2.0
    } else {
        (c[0] - c[1]) / d + 4.0
    };
    [h / 6.0, if max == 0.0 { 0.0 } else { d / max }, max]
}

/// The colour of hue, saturation and value `c`, each from 0 to 1.
pub fn hsv_to_rgb(c: [f64; 3]) -> [f64; 3] {
    let h = c[0].rem_euclid(1.0) * 6.0;
    let x = c[2] * c[1];
    let m = c[2] - x;
    let f = x * (1.0 - (h % 2.0 - 1.0).abs());
    let [r, g, b] = match h as u32 {
        0 => [x, f, 0.0],
        1 => [f, x, 0.0],
        2 => [0.0, x, f],
        3 => [0.0, f, x],
        4 => [f, 0.0, x],
        _ => [x, 0.0, f],
    };
    [r + m, g + m, b + m]
}

/// Paints the grain into `rgba`, a square picture of the layout with rows from the top, where the layout covers it.
pub fn paint(rgba: &mut [u8], layout: &Layout, settings: &Grain) {
    let n = ((rgba.len() / 4) as f64).sqrt() as usize;
    let mut covered = vec![false; n * n];
    rasterise(&layout.uv, &layout.triangles, n, |p| covered[p.y as usize * n + p.x as usize] = true);
    for y in 0..n {
        for x in 0..n {
            let i = y * n + x;
            if !covered[i] {
                continue;
            }
            let mm = [x as f64 / settings.texels_per_mm, y as f64 / settings.texels_per_mm];
            let speckle = fractal([mm[0] / settings.speckle_mm, mm[1] / settings.speckle_mm], 17);
            let speckle = settings.speckle_mix * smooth_step(SPECKLE_CUT.0, SPECKLE_CUT.1, speckle);
            let d = smooth_nearest([mm[0] / settings.speck_mm, mm[1] / settings.speck_mm], settings.smoothness, 29);
            let speck = settings.speck_mix * (1.0 - smooth_step(0.0, settings.speck_size, d));
            let skin = [0, 1, 2].map(|c| rgba[4 * i + c] as f64 / 255.0);
            let hsv = rgb_to_hsv(skin);
            let second = hsv_to_rgb([hsv[0], (hsv[1] * settings.saturation).min(1.0), hsv[2] * settings.value]);
            for c in 0..3 {
                let v = skin[c] + speckle * (second[c] - skin[c]);
                let v = v + speck * (second[c] - v);
                rgba[4 * i + c] = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
    }
}
