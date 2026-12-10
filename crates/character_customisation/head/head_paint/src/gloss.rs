//! The gloss layer: the skin's reflected light, baked into the texture under a fixed light, as Kenny Praise's procedural skin shader makes
//! it in Blender ("How I Make Procedural Skin Shaders for Characters", 2026; issue 66, "Skin style"). Only the method is taken.
//!
//! In the video the grain of the skin shows only where light is reflected toward the camera. The fine fractal noise of the colour speckle
//! also sets the roughness, so the reflection breaks up into small glossier and duller patches, and a weak bump from the same noise tilts
//! it. The matte light is left alone, so the grain never shows in the shade. On the lips a mask makes the skin glossier and flat.
//!
//! Classic lighting draws the texture under fixed-function lamps, which reflect nothing. So this layer works out, for every texel, the
//! reflection of one light from the front and above, seen from straight in front, as a KOTOR painter places a sheen. It lightens the paint by
//! that reflection. Each texel averages 2 × 2 samples, because the noise's finest octave is about one texel wide.

use crate::grain::fractal;
use crate::live::{Layout, rasterise};

/// The settings of the gloss layer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gloss {
    /// The texels of the picture per millimetre of the face.
    pub texels_per_mm: f64,
    /// The width of the noise's coarsest octave, in millimetres.
    pub grain_mm: f64,
    /// The bump's height over the noise's full range, in millimetres, and how much of its tilt the normal takes, as Blender's Bump strength.
    pub height_mm: f64,
    pub strength: f64,
    /// The roughness where the noise is 0 and where it is 1. The video's ramp goes from black to white.
    pub rough_low: f64,
    pub rough_high: f64,
    /// The roughness of the lips, where the bump is flat.
    pub lip_rough: f64,
    /// How much of the reflection is added to the paint, and the light's height above the line of sight, in degrees.
    pub gain: f64,
    pub light_up_deg: f64,
    /// The light's radius seen from the head, in degrees. The video's scene is lit by broad, soft light.
    pub light_radius_deg: f64,
    /// The reflection that is taken off before the gain. Away from the sheen, a roughness near 0.5 still reflects a little of a broad
    /// light. Baked into the texture, that would grey the whole face, so only the reflection above this floor is kept.
    pub floor: f64,
}

impl Gloss {
    pub const START: Gloss = Gloss {
        texels_per_mm: 9.0,
        grain_mm: 0.5,
        height_mm: 0.05,
        strength: 0.228,
        rough_low: 0.0,
        rough_high: 1.0,
        lip_rough: 0.3,
        gain: 1.0,
        light_up_deg: 30.0,
        light_radius_deg: 35.0,
        floor: 0.015,
    };
}

/// The reflectance of skin seen head on, for an index of refraction of 1.5 (Blender's default).
const F0: f64 = 0.04;

/// How many directions sample the light's disc, on a sunflower spiral.
const LIGHT_SAMPLES: usize = 16;

/// The seed of the colour speckle's noise in `grain`, so that the glossy patches lie on the speckle as they do in the video.
const NOISE_SEED: u64 = 17;

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: [f64; 3], s: f64) -> [f64; 3] {
    a.map(|x| x * s)
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn normalize(a: [f64; 3]) -> [f64; 3] {
    scale(a, 1.0 / dot(a, a).sqrt().max(1e-12))
}

/// The GGX reflection of a light along `l` seen along `v` on a surface with normal `n`, times the cosine of the light, for a roughness `r`.
fn reflection(n: [f64; 3], l: [f64; 3], v: [f64; 3], r: f64) -> f64 {
    let (nl, nv) = (dot(n, l), dot(n, v));
    if nl <= 0.0 || nv <= 0.0 {
        return 0.0;
    }
    let h = normalize(add(l, v));
    let (nh, vh) = (dot(n, h).max(0.0), dot(v, h).max(0.0));
    let a2 = (r * r).max(1e-3).powi(2);
    let d = a2 / (std::f64::consts::PI * (nh * nh * (a2 - 1.0) + 1.0).powi(2));
    let k = r * r / 2.0;
    let g = nl / (nl * (1.0 - k) + k) * nv / (nv * (1.0 - k) + k);
    let f = F0 + (1.0 - F0) * (1.0 - vh).powi(5);
    d * g * f / (4.0 * nl * nv) * nl
}

/// Paints the gloss into `rgba`, a square picture of the layout with rows from the top, for the head whose mesh vertices are `positions`
/// in metres, with y up and the face toward +z. `lips` gives the lip mask, from 0 to 1, at a texel's column and row.
pub fn paint(rgba: &mut [u8], layout: &Layout, positions: &[[f64; 3]], lips: impl Fn(usize, usize) -> f64 + Sync, settings: &Gloss) {
    let n = ((rgba.len() / 4) as f64).sqrt() as usize;
    let mut normals = vec![[0.0; 3]; positions.len()];
    for t in &layout.mesh_triangles {
        let p = t.map(|i| positions[i as usize]);
        let area = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        for &i in t {
            normals[i as usize] = add(normals[i as usize], area);
        }
    }
    let normals: Vec<[f64; 3]> = normals.into_iter().map(normalize).collect();
    let up = settings.light_up_deg.to_radians();
    let centre = [0.0, up.sin(), up.cos()];
    let (side, above) = ([1.0, 0.0, 0.0], [0.0, up.cos(), -up.sin()]);
    let lights: Vec<[f64; 3]> = (0..LIGHT_SAMPLES)
        .map(|k| {
            let r = ((k as f64 + 0.5) / LIGHT_SAMPLES as f64).sqrt() * settings.light_radius_deg.to_radians().tan();
            let a = k as f64 * 2.399_963;
            normalize(add(centre, add(scale(side, r * a.cos()), scale(above, r * a.sin()))))
        })
        .collect();
    let eye = [0.0, 0.0, 1.0];
    let res = n as f64;
    let per_mm = settings.texels_per_mm;
    let mut pixels = Vec::new();
    rasterise(&layout.uv, &layout.triangles, n, |p| pixels.push(p));
    let gloss_at = |p: &crate::pixel_map::Pixel| -> Option<f64> {
        let t = layout.triangles[p.triangle as usize];
        let mesh = t.map(|i| layout.layout_to_mesh[i as usize]);
        let corner = mesh.map(|m| scale(positions[m], 1000.0));
        let normal = normalize((0..3).fold([0.0; 3], |s, k| add(s, scale(normals[mesh[k]], p.barycentric[k]))));
        // How the head's surface moves, in millimetres, for one texel along the picture's columns and rows.
        let at = t.map(|i| {
            let uv = layout.uv[i as usize];
            [uv[0] * res, res - uv[1] * res]
        });
        let (e1, e2) = ([at[1][0] - at[0][0], at[1][1] - at[0][1]], [at[2][0] - at[0][0], at[2][1] - at[0][1]]);
        let det = e1[0] * e2[1] - e1[1] * e2[0];
        if det.abs() < 1e-12 {
            return None;
        }
        let (d1, d2) = (sub(corner[1], corner[0]), sub(corner[2], corner[0]));
        let along_x = scale(sub(scale(d1, e2[1]), scale(d2, e1[1])), 1.0 / det);
        let along_y = scale(sub(scale(d2, e1[0]), scale(d1, e2[0])), 1.0 / det);
        // The directions in which the height grows by one millimetre per millimetre of texels, on the surface.
        let gram = [dot(along_x, along_x), dot(along_x, along_y), dot(along_y, along_y)];
        let gdet = gram[0] * gram[2] - gram[1] * gram[1];
        if gdet.abs() < 1e-12 {
            return None;
        }
        let lip = lips(p.x as usize, p.y as usize).clamp(0.0, 1.0);
        let mut sum = 0.0;
        for (sx, sy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
            let (x, y) = (p.x as f64 + sx, p.y as f64 + sy);
            let noise = |x: f64, y: f64| fractal([x / per_mm / settings.grain_mm, y / per_mm / settings.grain_mm], NOISE_SEED);
            let v = noise(x, y);
            let h = settings.height_mm * (1.0 - lip);
            let gx = h * (noise(x + 0.5, y) - noise(x - 0.5, y));
            let gy = h * (noise(x, y + 0.5) - noise(x, y - 0.5));
            let wx = (gram[2] * gx - gram[1] * gy) / gdet;
            let wy = (gram[0] * gy - gram[1] * gx) / gdet;
            let slope = add(scale(along_x, wx), scale(along_y, wy));
            let slope = sub(slope, scale(normal, dot(slope, normal)));
            let bumped = normalize(sub(normal, slope));
            let tilted = normalize(add(scale(normal, 1.0 - settings.strength), scale(bumped, settings.strength)));
            let skin_rough = settings.rough_low + (settings.rough_high - settings.rough_low) * v.clamp(0.0, 1.0);
            let rough = skin_rough + lip * (settings.lip_rough - skin_rough);
            let rough = rough.clamp(0.02, 1.0);
            sum += lights.iter().map(|&l| reflection(tilted, l, eye, rough)).sum::<f64>() / LIGHT_SAMPLES as f64;
        }
        Some(settings.gain * (sum / 4.0 - settings.floor).max(0.0))
    };
    let threads = std::thread::available_parallelism().map_or(4, |c| c.get());
    let glosses: Vec<Option<f64>> = std::thread::scope(|scope| {
        let parts: Vec<_> = pixels
            .chunks(pixels.len().div_ceil(threads).max(1))
            .map(|part| scope.spawn(|| part.iter().map(gloss_at).collect::<Vec<_>>()))
            .collect();
        parts.into_iter().flat_map(|part| part.join().expect("a gloss thread")).collect()
    });
    for (p, gloss) in pixels.iter().zip(glosses) {
        let Some(gloss) = gloss else { continue };
        let i = 4 * (p.y as usize * n + p.x as usize);
        for c in 0..3 {
            let v = (rgba[i + c] as f64 / 255.0).powf(2.2) + gloss;
            rgba[i + c] = (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0).round() as u8;
        }
    }
}
