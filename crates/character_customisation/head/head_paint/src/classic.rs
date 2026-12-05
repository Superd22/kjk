//! The skin for Classic lighting (issue 66, "Skin style"): the look that kjk's head shader gives our skin under Enhanced lighting, baked
//! into the texture under a fixed light.
//!
//! Classic lighting draws the texture under KOTOR's fixed-function lamps: plain light that falls off with the cosine, times the texture.
//! Enhanced lighting shades our skin as a painter would (`skin_facing` in kjk's `odyssey.wgsl`): a soft red edge between light and shadow,
//! a broad lit plateau, a warm band along the edge, each zone's colour in the shadow, the ears letting light through, a darker outline,
//! and with `KJK_HEAD_BUMP` the grain's speckle, relief and glints. This bake works out both under one soft painter's light from the front
//! and above, with a little light all round, seen from the front. It divides the Enhanced light by the Classic light, so that Classic's own
//! lamps, which multiply the texture by their plain light, bring the skin back to the Enhanced look where they light it as the bake's light
//! does. Every constant below is the shader's and must change with it.

use crate::colour::{lab_to_srgb, srgb_to_lab};
use crate::live::{Layout, rasterise};

/// The settings of the bake.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bake {
    /// The light all round, as a share of the key light.
    pub ambient: f64,
    /// The key light's height above the front, and its radius seen from the head, in degrees.
    pub light_up_deg: f64,
    pub light_radius_deg: f64,
    /// The grain, as `KJK_HEAD_BUMP` sets it in the shader, or `None` when the shader has none.
    pub grain: Option<Grain>,
    /// What the baked skin is multiplied by. KOTOR's A4 and pmba01 in the character designer are 0.84 and 0.87 times as bright in Classic
    /// lighting as in Enhanced lighting. Without it, ours were 0.91 and 0.94 times, and A4's light skin looked overexposed.
    pub exposure: f64,
    /// How lit skin keeps the face's typical colour (the median of its lightness, a* and b*). On A4 the paint's light turned the cheek and
    /// the nose too light, pale and a little green, and Classic lighting showed it more than Enhanced. Over the 10 L* above the face's
    /// typical lightness, lit skin takes `keep_hue` of the way to the typical hue, at least the typical chroma, and only `highlight` of
    /// its lightness above the typical.
    pub keep_hue: f64,
    pub highlight: f64,
}

impl Bake {
    pub const START: Bake = Bake { ambient: 0.3, light_up_deg: 30.0, light_radius_deg: 35.0, grain: None, exposure: 0.93, keep_hue: 0.7, highlight: 0.6 };
}

/// The shader's grain (`OUR_SKIN_BUMP`), with the meanings of `KJK_HEAD_BUMP`'s fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grain {
    pub grain_mm: f64,
    pub bump_strength: f64,
    pub relief_gain: f64,
    pub spec_gain: f64,
    pub bump_mm: f64,
    pub speckle: f64,
    pub lip_rough: f64,
    pub coarse_mm: f64,
    pub sheen_spread: f64,
    pub rough_low: f64,
    pub rough_high: f64,
}

impl Grain {
    /// The shader's start values, in the order of `KJK_HEAD_BUMP`'s fields.
    pub const START: Grain = Grain {
        grain_mm: 0.8,
        bump_strength: 0.228,
        relief_gain: 1.0,
        spec_gain: 4.0,
        bump_mm: 1.0,
        speckle: 0.5,
        lip_rough: 0.3,
        coarse_mm: 1.15,
        sheen_spread: 0.0,
        rough_low: 0.0,
        rough_high: 1.0,
    };

    /// The grain from `KJK_HEAD_BUMP`'s text: its fields in thousandths, as the shader reads them, where an empty field keeps its start value.
    pub fn from_fields(text: &str) -> Grain {
        let mut g = Grain::START;
        let fields = [
            &mut g.grain_mm,
            &mut g.bump_strength,
            &mut g.relief_gain,
            &mut g.spec_gain,
            &mut g.bump_mm,
            &mut g.speckle,
            &mut g.lip_rough,
            &mut g.coarse_mm,
            &mut g.sheen_spread,
            &mut g.rough_low,
            &mut g.rough_high,
        ];
        for (field, value) in fields.into_iter().zip(text.split(',')) {
            if let Ok(v) = value.trim().parse::<f64>() {
                *field = v;
            }
        }
        g
    }
}

const SKIN_WRAP: [f64; 3] = [0.35, 0.1, 0.05];
const SKIN_LIT_FROM: f64 = 0.35;
const SKIN_FORM: f64 = 0.45;
const SKIN_BAND: [f64; 3] = [0.07, 0.025, 0.01];
const SKIN_BAND_WIDTH: f64 = 0.15;
const SKIN_JAW_SHIFT: f64 = 0.1;
const SKIN_SHADE: [f64; 3] = [1.06, 0.97, 0.92];
const SKIN_SHADE_RED: [f64; 3] = [1.14, 0.9, 0.9];
const SKIN_SHADE_SOCKETS: [f64; 3] = [1.04, 0.935, 0.99];
const SKIN_SHADE_LIPS: [f64; 3] = [1.22, 0.8, 0.84];
const SKIN_SHADE_JAW: [f64; 3] = [0.97, 1.01, 0.9];
const SKIN_RIM: [f64; 3] = [0.22, 0.3, 0.34];
const SKIN_RIM_POWER: f64 = 3.0;
const THIN_WRAP: f64 = 2.0;
const THIN_GLOW: [f64; 3] = [0.14, 0.04, 0.02];
const THIN_GLOW_REACH: f64 = 0.3;
const SKIN_UV_MM: f64 = 227.6;
const SKIN_F0: f64 = 0.04;
const SKIN_SPECKLE_CUT: [f64; 2] = [0.528, 0.544];
const SKIN_SPECKLE_HSV: [f64; 2] = [1.09, 0.81];

/// How many directions sample the key light's disc, on a sunflower spiral.
const LIGHT_SAMPLES: usize = 16;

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
    let l = dot(a, a).sqrt();
    if l > 1e-12 { scale(a, 1.0 / l) } else { a }
}
fn mix3(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}
fn smooth_step(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `skin_shadow_colour`: the colour each zone moves the skin's shadow toward. The zones are red (cheeks, nose, ears), green (round the
/// eyes), blue (lips) and alpha (jaw).
fn shadow_colour(z: [f64; 4]) -> [f64; 3] {
    let shade = mix3(SKIN_SHADE, SKIN_SHADE_RED, z[0]);
    let shade = mix3(shade, SKIN_SHADE_SOCKETS, z[1]);
    let shade = mix3(shade, SKIN_SHADE_JAW, z[3]);
    mix3(shade, SKIN_SHADE_LIPS, z[2])
}

/// `skin_facing`: how much of a lamp's light the skin takes, by colour, at a cosine `cosine`.
fn facing(cosine: f64, z: [f64; 4]) -> [f64; 3] {
    let c = cosine - SKIN_JAW_SHIFT * z[3];
    let plateau = smooth_step(-0.05, SKIN_LIT_FROM, c) * ((1.0 - SKIN_FORM) + SKIN_FORM * c.clamp(0.0, 1.0));
    let shade = mix3(shadow_colour(z), [1.0; 3], smooth_step(-0.1, SKIN_LIT_FROM - 0.1, c));
    [0, 1, 2].map(|k| {
        let w = SKIN_WRAP[k];
        let soft = (c + w).max(0.0);
        let wrapped = if c >= w { c } else { soft * soft / (4.0 * w) };
        let band = SKIN_BAND[k] * (-(c * c) / (2.0 * SKIN_BAND_WIDTH * SKIN_BAND_WIDTH)).exp();
        (wrapped.max(plateau) + band) * shade[k]
    })
}

/// `thin_facing`: the light thin skin takes beyond `facing`.
fn thin_facing(cosine: f64, thin: f64, facing: [f64; 3]) -> [f64; 3] {
    let glow = ((THIN_GLOW_REACH - cosine) / (1.0 + THIN_GLOW_REACH)).clamp(0.0, 1.0);
    [0, 1, 2].map(|k| {
        let w = SKIN_WRAP[k] * THIN_WRAP;
        let soft = (cosine + w).max(0.0);
        let wide = if cosine >= w { cosine } else { soft * soft / (4.0 * w) };
        thin * ((wide - facing[k]).max(0.0) + THIN_GLOW[k] * glow)
    })
}

/// `skin_hash`: a unit gradient for a lattice point.
fn hash(p: [i32; 2]) -> [f64; 2] {
    let m = [1_597_334_673u32, 3_812_015_801u32];
    let h = [(p[0] as u32).wrapping_mul(m[0]), (p[1] as u32).wrapping_mul(m[1])];
    let x = h[0] ^ h[1];
    let h = [x.wrapping_mul(m[0]), x.wrapping_mul(m[1])];
    let k = [f64::from(h[0] & 0xFFFF) / 65535.0, f64::from(h[1] & 0xFFFF) / 65535.0];
    let v = [k[0] * 2.0 - 1.0 + 1e-4, k[1] * 2.0 - 1.0];
    let l = (v[0] * v[0] + v[1] * v[1]).sqrt();
    [v[0] / l, v[1] / l]
}

/// `skin_gradient_noise`: Perlin's gradient noise, about -0.7 to 0.7.
fn gradient_noise(p: [f64; 2]) -> f64 {
    let c = [p[0].floor() as i32, p[1].floor() as i32];
    let f = [p[0] - p[0].floor(), p[1] - p[1].floor()];
    let u = f.map(|f| f * f * f * (f * (f * 6.0 - 15.0) + 10.0));
    let g = |dx: i32, dy: i32| {
        let h = hash([c[0] + dx, c[1] + dy]);
        h[0] * (f[0] - f64::from(dx)) + h[1] * (f[1] - f64::from(dy))
    };
    let (a, b, d, e) = (g(0, 0), g(1, 0), g(0, 1), g(1, 1));
    let ab = a + (b - a) * u[0];
    let de = d + (e - d) * u[0];
    ab + (de - ab) * u[1]
}

/// `skin_noise_at` for a texel a tenth of a millimetre wide, where every octave shows.
fn noise_at(uv: [f64; 2], grain: f64) -> f64 {
    let p = [uv[0] * SKIN_UV_MM / grain, uv[1] * SKIN_UV_MM / grain];
    let (mut sum, mut amplitude, mut scale) = (0.0, 1.0, 1.0);
    for k in 0..3 {
        sum += amplitude * gradient_noise([p[0] * scale + f64::from(k) * 17.0, p[1] * scale + f64::from(k) * 17.0]);
        amplitude *= 0.5;
        scale *= 2.0;
    }
    0.5 + 0.7 * sum / 1.75
}

fn noise(uv: [f64; 2], g: &Grain, coarse: f64) -> f64 {
    let fine = noise_at(uv, g.grain_mm);
    fine + (noise_at(uv, g.coarse_mm) - fine) * coarse
}

/// `skin_highlight`: a lamp's glint, GGX with Schlick's Fresnel.
fn highlight(n: [f64; 3], smooth_n: [f64; 3], to_light: [f64; 3], to_eye: [f64; 3], rough: f64, spread: f64) -> f64 {
    let nl = dot(n, to_light);
    if nl <= 0.0 {
        return 0.0;
    }
    let half_way = normalize(add(to_light, to_eye));
    let nh = dot(n, half_way).clamp(0.0, 1.0);
    let wide = (rough * rough + spread * spread).sqrt();
    let a2 = wide.powi(4);
    let q = nh * nh * (a2 - 1.0) + 1.0;
    let distribution = a2 / (std::f64::consts::PI * q * q);
    let fresnel = SKIN_F0 + (1.0 - SKIN_F0) * (1.0 - dot(half_way, to_eye).clamp(0.0, 1.0)).powi(5);
    let edge = smooth_step(0.1, 0.4, dot(smooth_n, to_eye));
    distribution * fresnel * 0.25 * nl * edge
}

/// `skin_speckle_colour`: the colour with its saturation and value scaled, keeping its hue.
fn speckle_colour(c: [f64; 3]) -> [f64; 3] {
    let top = c[0].max(c[1]).max(c[2]);
    c.map(|v| (top - (top - v) * SKIN_SPECKLE_HSV[0]).clamp(0.0, top) * SKIN_SPECKLE_HSV[1])
}

/// A picture of `side` texels square, as RGBA bytes with rows from the top, read with bilinear filtering at a point of a `n` texels
/// square picture, as values from 0 to 1.
fn sample(picture: &[u8], side: usize, n: usize, x: f64, y: f64) -> [f64; 4] {
    let (fx, fy) = (x * side as f64 / n as f64 - 0.5, y * side as f64 / n as f64 - 0.5);
    let (x0, y0) = (fx.floor(), fy.floor());
    let (tx, ty) = (fx - x0, fy - y0);
    let at = |x: f64, y: f64| {
        let (x, y) = ((x as i64).clamp(0, side as i64 - 1) as usize, (y as i64).clamp(0, side as i64 - 1) as usize);
        let i = 4 * (y * side + x);
        [0, 1, 2, 3].map(|k| f64::from(picture[i + k]) / 255.0)
    };
    let (a, b, c, d) = (at(x0, y0), at(x0 + 1.0, y0), at(x0, y0 + 1.0), at(x0 + 1.0, y0 + 1.0));
    [0, 1, 2, 3].map(|k| (a[k] * (1.0 - tx) + b[k] * tx) * (1.0 - ty) + (c[k] * (1.0 - tx) + d[k] * tx) * ty)
}

/// The skin for Classic lighting, from `rgba`, the painted skin, a square picture of the layout with rows from the top. `positions` are
/// the head's mesh vertices in metres, with y up and the face toward +z. `zones` and `thin` are kjk's zone map and thin skin's map
/// (`head_live::paint`), `side` texels square: the zones in the zone map's four channels, and in the thin map how thin the skin is (red),
/// which grain size it takes (green) and how strongly the pores show (blue).
pub fn bake(rgba: &[u8], layout: &Layout, positions: &[[f64; 3]], zones: &[u8], thin: &[u8], side: usize, settings: &Bake) -> Vec<u8> {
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
    let (across, above) = ([1.0, 0.0, 0.0], [0.0, up.cos(), -up.sin()]);
    let lights: Vec<[f64; 3]> = (0..LIGHT_SAMPLES)
        .map(|k| {
            let r = ((k as f64 + 0.5) / LIGHT_SAMPLES as f64).sqrt() * settings.light_radius_deg.to_radians().tan();
            let a = k as f64 * 2.399_963;
            normalize(add(centre, add(scale(across, r * a.cos()), scale(above, r * a.sin()))))
        })
        .collect();
    let eye = [0.0, 0.0, 1.0];
    let res = n as f64;
    let mut pixels = Vec::new();
    rasterise(&layout.uv, &layout.triangles, n, |p| pixels.push(p));
    // The face's typical colour: the median lightness and the median a* and b* of the painted skin, leaving out the lips.
    let (mut ls, mut a_s, mut b_s) = (Vec::new(), Vec::new(), Vec::new());
    for p in pixels.iter().step_by(7) {
        let (x, y) = (p.x as f64 + 0.5, p.y as f64 + 0.5);
        if sample(zones, side, n, x, y)[2] > 0.3 {
            continue;
        }
        let i = 4 * (p.y as usize * n + p.x as usize);
        let lab = srgb_to_lab([0, 1, 2].map(|k| f64::from(rgba[i + k]) / 255.0));
        ls.push(lab[0]);
        a_s.push(lab[1]);
        b_s.push(lab[2]);
    }
    let median = |v: &mut Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v.get(v.len() / 2).copied().unwrap_or(0.0)
    };
    let typical = [median(&mut ls), median(&mut a_s), median(&mut b_s)];
    let typical_chroma = typical[1].hypot(typical[2]);
    let baked_at = |p: &crate::pixel_map::Pixel| -> Option<[f64; 3]> {
        let t = layout.triangles[p.triangle as usize];
        let mesh = t.map(|i| layout.layout_to_mesh[i as usize]);
        let normal = normalize((0..3).fold([0.0; 3], |s, k| add(s, scale(normals[mesh[k]], p.barycentric[k]))));
        if !normal[0].is_finite() {
            return None;
        }
        let (x, y) = (p.x as f64 + 0.5, p.y as f64 + 0.5);
        let i = 4 * (p.y as usize * n + p.x as usize);
        let base = [0, 1, 2].map(|k| f64::from(rgba[i + k]) / 255.0);
        let z = sample(zones, side, n, x, y);
        let th = sample(thin, side, n, x, y);
        let (thinness, coarse, pores) = (th[0], th[1], th[2]);
        let (mut enhanced, mut classic) = ([0.0; 3], 0.0);
        for &l in &lights {
            let c = dot(normal, l);
            let f = facing(c, z);
            enhanced = add(enhanced, add(f, thin_facing(c, thinness, f)));
            classic += c.max(0.0);
        }
        let samples = LIGHT_SAMPLES as f64;
        let shadow = shadow_colour(z);
        let rim = (1.0 - dot(normal, eye).clamp(0.0, 1.0)).powf(SKIN_RIM_POWER);
        let light: [f64; 3] = [0, 1, 2].map(|k| ((settings.ambient * shadow[k] + enhanced[k] / samples).min(1.0)) * (1.0 - rim * SKIN_RIM[k]));
        let classic = (settings.ambient + classic / samples).min(1.0).max(0.05);
        let mut colour = [0, 1, 2].map(|k| light[k] * base[k]);
        if let Some(g) = &settings.grain {
            let lips = z[2];
            let at = t.map(|i| {
                let uv = layout.uv[i as usize];
                [uv[0] * res, res - uv[1] * res]
            });
            let corner = mesh.map(|m| scale(positions[m], 1000.0));
            let (e1, e2) = ([at[1][0] - at[0][0], at[1][1] - at[0][1]], [at[2][0] - at[0][0], at[2][1] - at[0][1]]);
            let det = e1[0] * e2[1] - e1[1] * e2[0];
            let (d1, d2) = (sub(corner[1], corner[0]), sub(corner[2], corner[0]));
            let along_x = scale(sub(scale(d1, e2[1]), scale(d2, e1[1])), 1.0 / det);
            let along_y = scale(sub(scale(d2, e1[0]), scale(d1, e2[0])), 1.0 / det);
            let gram = [dot(along_x, along_x), dot(along_x, along_y), dot(along_y, along_y)];
            let gdet = gram[0] * gram[2] - gram[1] * gram[1];
            let uv_of = |x: f64, y: f64| [x / res, y / res];
            let v = noise(uv_of(x, y), g, coarse);
            let mut bumped = normal;
            if det.abs() > 1e-12 && gdet.abs() > 1e-12 {
                let h = g.bump_mm * pores * (1.0 - lips);
                let gx = h * (noise(uv_of(x + 0.5, y), g, coarse) - noise(uv_of(x - 0.5, y), g, coarse));
                let gy = h * (noise(uv_of(x, y + 0.5), g, coarse) - noise(uv_of(x, y - 0.5), g, coarse));
                let wx = (gram[2] * gx - gram[1] * gy) / gdet;
                let wy = (gram[0] * gy - gram[1] * gx) / gdet;
                let slope = add(scale(along_x, wx), scale(along_y, wy));
                let slope = sub(slope, scale(normal, dot(slope, normal)));
                let full = normalize(sub(normal, slope));
                bumped = normalize(mix3(normal, full, g.bump_strength));
                let tilt = sub(bumped, scale(normal, dot(bumped, normal)));
                let most = 0.5;
                let tl = dot(tilt, tilt).sqrt();
                if tl > most {
                    bumped = normalize(add(scale(normal, (1.0 - most * most).sqrt()), scale(tilt, most / tl)));
                }
            }
            let rough = (g.rough_low + (g.rough_high - g.rough_low) * v).clamp(0.02, 1.0);
            let rough = 0.5 + (rough - 0.5) * pores;
            let rough = rough + (g.lip_rough - rough) * lips;
            let (mut relief, mut spec) = (0.0, 0.0);
            for &l in &lights {
                relief += dot(bumped, l).max(0.0) - dot(normal, l).max(0.0);
                spec += highlight(bumped, normal, l, eye, rough, g.sheen_spread);
            }
            let speckle = g.speckle * smooth_step(SKIN_SPECKLE_CUT[0], SKIN_SPECKLE_CUT[1], v) * pores * (1.0 - lips);
            let lit = colour.map(|c| c.max(0.0).powf(2.2));
            let speckled = mix3(lit, speckle_colour(lit), speckle);
            colour = [0, 1, 2].map(|k| speckled[k].powf(1.0 / 2.2) + g.relief_gain * relief / samples * base[k] + g.spec_gain * spec / samples);
        }
        // A colour past full is scaled down whole. Cutting each channel at full turned A4's lit skin pale and green, as its red stopped
        // while its green and blue still rose.
        let c = colour.map(|c| (c / classic * settings.exposure).max(0.0));
        let top = c[0].max(c[1]).max(c[2]);
        let c = if top > 1.0 { c.map(|v| v / top) } else { c };
        if z[2] > 0.3 {
            return Some(c);
        }
        let lab = srgb_to_lab(c);
        let lit = smooth_step(typical[0], typical[0] + 10.0, lab[0]);
        if lit <= 0.0 {
            return Some(c);
        }
        let chroma = lab[1].hypot(lab[2]);
        let chroma = chroma + (chroma.max(typical_chroma) - chroma) * lit;
        let (hue, want) = (lab[2].atan2(lab[1]), typical[2].atan2(typical[1]));
        let turn = (want - hue + std::f64::consts::PI).rem_euclid(2.0 * std::f64::consts::PI) - std::f64::consts::PI;
        let hue = hue + turn * settings.keep_hue * lit;
        let l = if lab[0] > typical[0] { typical[0] + (lab[0] - typical[0]) * (1.0 + (settings.highlight - 1.0) * lit) } else { lab[0] };
        Some(lab_to_srgb([l, chroma * hue.cos(), chroma * hue.sin()]).map(|v| v.clamp(0.0, 1.0)))
    };
    let threads = std::thread::available_parallelism().map_or(4, |c| c.get());
    let baked: Vec<Option<[f64; 3]>> = std::thread::scope(|scope| {
        let parts: Vec<_> = pixels
            .chunks(pixels.len().div_ceil(threads).max(1))
            .map(|part| scope.spawn(|| part.iter().map(baked_at).collect::<Vec<_>>()))
            .collect();
        parts.into_iter().flat_map(|part| part.join().expect("a bake thread")).collect()
    });
    let mut out = rgba.to_vec();
    for (p, c) in pixels.iter().zip(baked) {
        let Some(c) = c else { continue };
        let i = 4 * (p.y as usize * n + p.x as usize);
        for k in 0..3 {
            out[i + k] = (c[k] * 255.0).round() as u8;
        }
    }
    out
}
