//! The head's skin and eyeballs painted from its kit for kjk. The skin's paint starts again from scratch, in the order of the plan
//! `docs/research/2026-11-30-skin-look-in-kjk-plan.md`, and only its finished steps are painted (`fresh`). Today these are the base tone,
//! the skin picture's detail, the colours under the skin and the lips. The eyeballs are painted as viewer 2's live paint paints them
//! (`paint_live.js`), from the head's recipe, with the lid edges read from the eye curve's rim.
//!
//! The light from maps stays off because kjk does not read the maps yet. While they are on, each layer paints less of its own light into
//! the colour and leaves the rest to the maps, so kjk would draw the head without that light.
//!
//! The painter has a GPU device of its own (`head_paint_gpu::gpu::Gpu`). Each paint blocks until its pictures are read back, so a
//! caller that must not wait, such as kjk's frame, runs it on a thread of its own.

use crate::Kit;
use head_paint::controls::{Control, controls, recipe_from};
use head_paint::hair_groups::{GROUP_SLIDERS, GroupKind, HairGroup, HairGroups};
pub use head_paint::settings;
use head_paint::live::Layout;
use head_paint::paint::{Layers, Recipe};
use head_paint::skin::SkinColour;
use head_paint::zones::ColourZones;
use head_paint_gpu::eyeball::EyeballPainter;
use head_paint_gpu::gpu::Gpu;
use head_paint_gpu::layers::LayerInput;
use head_paint_gpu::layers::skin::zone_points;
use head_paint_gpu::painter::GpuPainter;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The skin's picture, square, in texels (`paint_live.js`'s FULL).
pub const SIZE: u32 = 2048;

/// The kit's pictures of the skin's detail and of the lips, and its hair groups, in the kit's folder.
pub const SKIN_DETAIL: &str = "paint_skin_detail.png";
pub const SKIN_LIPS: &str = "paint_skin_lips.png";
/// Clean-room OKLab base skin pack masks texture in `data/head/`.
pub const OKLAB_MASKS: &str = "oklab_masks.png";


/// The painted face of the KOTOR head `head` and its flush (`PAINTED_FACES`), or with `KJK_HEAD_FACE` the face it names. A head that is not
/// in the list takes the first face of its sex.
fn painted_face(head: &str, male: bool) -> (String, f32) {
    let listed = crate::skin_look::PAINTED_FACES.iter().find(|(name, _, _)| *name == head);
    let flush = listed.map_or(if male { 1.0 } else { 0.6 }, |(_, _, flush)| *flush);
    let face = settings::var("KJK_HEAD_FACE")
        .or_else(|| listed.map(|(_, face, _)| face.to_string()))
        .unwrap_or_else(|| if male { "m1" } else { "f1" }.to_string());
    (face, flush)
}

/// The sex of the kit's head, "male" or "female", from the KOTOR head it starts from, or with `KJK_HEAD_SEX` the one it names.
fn sex(kit: &Kit) -> String {
    settings::var("KJK_HEAD_SEX").unwrap_or_else(|| {
        if kit.meta.head.starts_with("pm") || kit.meta.head.starts_with("p_carth") || kit.meta.head.starts_with("p_cand") {
            "male".into()
        } else {
            "female".into()
        }
    })
}

/// The id of the painted face that the kit's head wears (`painted_face`).
pub fn face(kit: &Kit) -> String {
    painted_face(&kit.meta.head, sex(kit) == "male").0
}
pub use crate::HAIR_GROUPS;

/// The pictures of one paint, as RGBA bytes with rows from the top. A copy shares them.
#[derive(Clone)]
pub struct Painted {
    /// `SIZE` texels square.
    pub skin: Arc<Vec<u8>>,
    /// `eye_size` texels high and twice as wide, one eye in each half.
    pub eyes: Arc<Vec<u8>>,
    pub eye_size: u32,
    /// The skin's shading zones (`zone_map`), `ZONE_SIZE` texels square.
    pub zones: Arc<Vec<u8>>,
    /// Where the skin is thin enough to let light through (`thin_map`), `ZONE_SIZE` texels square.
    pub thin: Arc<Vec<u8>>,
    /// The skin for Classic lighting, `SIZE` texels square, while `KJK_HEAD_CLASSIC` is set (`head_paint::classic`).
    pub skin_classic: Option<Arc<Vec<u8>>>,
}

/// The zone map's picture, square, in texels. The zones are a few centimetres wide, so a small picture holds them.
pub const ZONE_SIZE: u32 = 256;

/// How many texels the zone map grows past the layout's patches, so that a sample at a patch's edge does not read the empty background.
const ZONE_GROWTH: usize = 4;

/// The skin picture `KJK_HEAD_SKIN` names, worn in place of the paint, so that a test can show a target such as a KOTOR head's texture
/// carried into our layout (`kotor_bake`). It is scaled to `SIZE` texels square.
fn skin_override() -> Option<Vec<u8>> {
    let path = settings::var("KJK_HEAD_SKIN")?;
    let picture = image::open(&path).ok()?.to_rgba8();
    let picture = image::imageops::resize(&picture, SIZE, SIZE, image::imageops::FilterType::CatmullRom);
    Some(picture.into_raw())
}

/// The definition layer's settings while `KJK_HEAD_DEFINITION` is set, as a test: empty for its start values, or
/// "dark,light,depth_min_mm,core_mm,band_mm,band_offset_mm,blur_mm", where an empty field keeps its start value.
fn definition_settings() -> Option<head_paint::definition::Definition> {
    let text = settings::var("KJK_HEAD_DEFINITION")?;
    let mut d = head_paint::definition::Definition::START;
    let fields = [&mut d.dark, &mut d.light, &mut d.depth_min_mm, &mut d.core_mm, &mut d.band_mm, &mut d.band_offset_mm, &mut d.blur_mm];
    for (field, value) in fields.into_iter().zip(text.split(',')) {
        if let Ok(v) = value.trim().parse() {
            *field = v;
        }
    }
    Some(d)
}

/// The grain layer's settings while `KJK_HEAD_GRAIN` is set, as a test: empty for its start values, or "speckle_mm,speckle_mix,speck_mm,
/// speck_size,smoothness,speck_mix,saturation,value", where an empty field keeps its start value.
fn grain_settings() -> Option<head_paint::grain::Grain> {
    let text = settings::var("KJK_HEAD_GRAIN")?;
    let mut g = head_paint::grain::Grain::START;
    let fields = [&mut g.speckle_mm, &mut g.speckle_mix, &mut g.speck_mm, &mut g.speck_size, &mut g.smoothness, &mut g.speck_mix, &mut g.saturation, &mut g.value];
    for (field, value) in fields.into_iter().zip(text.split(',')) {
        if let Ok(v) = value.trim().parse() {
            *field = v;
        }
    }
    Some(g)
}

/// The gloss layer's settings while `KJK_HEAD_GLOSS` is set, as a test: empty for its start values, or "grain_mm,height_mm,strength,
/// rough_low,rough_high,lip_rough,gain,light_up_deg,light_radius_deg,floor", where an empty field keeps its start value.
fn gloss_settings() -> Option<head_paint::gloss::Gloss> {
    let text = settings::var("KJK_HEAD_GLOSS")?;
    let mut g = head_paint::gloss::Gloss::START;
    let fields = [&mut g.grain_mm, &mut g.height_mm, &mut g.strength, &mut g.rough_low, &mut g.rough_high, &mut g.lip_rough, &mut g.gain, &mut g.light_up_deg, &mut g.light_radius_deg, &mut g.floor];
    for (field, value) in fields.into_iter().zip(text.split(',')) {
        if let Ok(v) = value.trim().parse() {
            *field = v;
        }
    }
    Some(g)
}

/// The paint controls that `text`, the setting `KJK_HEAD_PAINT`, sets over the kit's own values, as a test: "id=value" pairs separated
/// by commas.
fn paint_overrides(text: &str) -> Vec<(String, f64)> {
    text.split(',').filter_map(|pair| pair.split_once('=')).filter_map(|(id, v)| Some((id.trim().to_string(), v.trim().parse().ok()?))).collect()
}

fn gauss(d: f64, sigma: f64) -> f64 {
    (-d * d / (2.0 * sigma * sigma)).exp()
}

fn smooth_step(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn distance_to_segment(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let ab = sub(b, a);
    let t = (dot(sub(p, a), ab) / dot(ab, ab).max(1e-9)).clamp(0.0, 1.0);
    let d = sub(p, [a[0] + t * ab[0], a[1] + t * ab[1], a[2] + t * ab[2]]);
    dot(d, d).sqrt()
}

/// The shading zones at a point of the head in millimetres, from the skin layer's zone points (`zone_points`): the red of the cheeks, the
/// nose and the ears, the sockets round the eyes, the lips, and the jaw and the skin under it. They are placed as the skin layer places
/// its colour zones.
fn zones_at(p: [f64; 3], points: &[[f64; 3]]) -> [f64; 4] {
    let cheeks = gauss(dot(sub(p, points[0]), sub(p, points[0])).sqrt(), 13.0).max(gauss(dot(sub(p, points[1]), sub(p, points[1])).sqrt(), 13.0));
    let ears = gauss(dot(sub(p, points[2]), sub(p, points[2])).sqrt(), 14.0).max(gauss(dot(sub(p, points[3]), sub(p, points[3])).sqrt(), 14.0));
    let nose = gauss(distance_to_segment(p, points[6], points[7]), 6.0).max(gauss(dot(sub(p, points[7]), sub(p, points[7])).sqrt(), 9.0));
    let red = cheeks.max(ears).max(nose);
    let eye = distance_to_segment(p, points[10], points[11]).min(distance_to_segment(p, points[12], points[13]));
    let sockets = smooth_step(0.0, 4.0, eye) * gauss((eye - 4.0).max(0.0), 8.0);
    // The lips lie inside an ellipse through the mouth's corners, 7 mm high above and below the mouth line.
    let up = points[16];
    let corners = sub(points[9], points[8]);
    let half = (0.5 * dot(corners, corners).sqrt()).max(1.0);
    let centre = [0.5 * (points[8][0] + points[9][0]), 0.5 * (points[8][1] + points[9][1]), 0.5 * (points[8][2] + points[9][2])];
    let r = sub(p, centre);
    let x = dot(r, corners) / (2.0 * half * half);
    let y = dot(r, up);
    let lips = 1.0 - smooth_step(0.85, 1.1, (x * x + (y / 7.0) * (y / 7.0)).sqrt());
    // The jaw starts 18 mm below the mouth line and is whole from 35 mm below it.
    let jaw = 1.0 - smooth_step(-35.0, -18.0, y);
    [red, sockets, lips, jaw]
}

/// The skin where the nose meets the face, at a point of the head in millimetres, from the zone points (`zone_points`), as KOTOR's
/// painters mark it on light and dark heads alike (pmha04, pmba01, pfhb04). The nose's outer edge, where it meets the cheek, lies about
/// 10 mm off the nose's middle line at its root and 21 mm at its tip. The first value is where the pores fade: from 4 mm off the middle
/// line, which keeps the bridge's strip of pores, to about 3 mm past the edge. The second is the nose, which fades out over about 7 mm
/// across the edge. The third is the junction, the skin round the edge that KOTOR paints a little redder and darker: about 3.5 mm to
/// either side of it, strongest round the wings. The band paints only its redness. Its darkness comes from the painted light and shade
/// (`head_paint::light_shade`). None is a line: each fades over several millimetres. All end a little above the eyes'
/// line and at the mouth's corners.
fn nose_band(p: [f64; 3], points: &[[f64; 3]]) -> [f64; 3] {
    let (root, tip) = (points[6], points[7]);
    let along = sub(tip, root);
    let t = (dot(sub(p, root), along) / dot(along, along).max(1e-9)).clamp(0.0, 1.0);
    let middle = distance_to_segment(p, root, tip);
    let outer = 10.0 + 11.0 * t;
    let up = points[16];
    let below_eyes = 1.0 - smooth_step(-6.0, 0.0, dot(sub(p, points[14]), up));
    let above_mouth = smooth_step(-4.0, 2.0, dot(sub(p, mid3(points[8], points[9])), up));
    let kept = below_eyes * above_mouth;
    let band = smooth_step(3.0, 7.0, middle) * (1.0 - smooth_step(outer, outer + 3.0, middle));
    let nose = 1.0 - smooth_step(outer - 3.0, outer + 4.0, middle);
    let junction = gauss(middle - outer, 3.5) * (0.4 + 0.6 * t);
    [band * kept, nose * kept, junction * kept]
}

/// The pores at a point of the head in millimetres, from the zone points (`zone_points`), as a test of issue 66 ("Skin style"): which
/// of the two grain sizes it takes, from 0 for the fine one to 1 for the coarse one, how strongly its pores show, and the band along the
/// sides of the nose and over its wings that KOTOR's painters leave darker, redder and without pores. The coarse grain lies on the cheeks and the jaw, the fine one
/// on the forehead and the nose, as KOTOR's A4 texture has them. The pores fade out on the lips, the band and, partly, round the eyes.
fn pores_at(p: [f64; 3], points: &[[f64; 3]]) -> [f64; 3] {
    let [_, sockets, lips, jaw] = zones_at(p, points);
    let cheeks = gauss(dot(sub(p, points[0]), sub(p, points[0])).sqrt(), 22.0).max(gauss(dot(sub(p, points[1]), sub(p, points[1])).sqrt(), 22.0));
    let coarse = cheeks.max(jaw);
    let [band, _, _] = nose_band(p, points);
    let strength = (1.0 - lips) * (1.0 - band) * (1.0 - 0.6 * sockets);
    [coarse, strength, band]
}

fn mid3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]), 0.5 * (a[2] + b[2])]
}

/// The pores' map (`pores_at`) painted into the paint's layout, as RGBA bytes with rows from the top: green for the grain size, blue for
/// the pores' strength and alpha for the darker band along the nose. Its red is left for the thin skin's map, which kjk's head shader
/// reads from the same picture.
fn pore_map(kit: &Kit, head: &head_paint_gpu::head::PreparedHead, points: Option<Vec<[f64; 3]>>) -> Vec<u8> {
    let Some(points) = points else {
        return vec![0u8; 4 * (ZONE_SIZE * ZONE_SIZE) as usize];
    };
    let mm = |v: u32| head.positions[kit.paint_to_head[v as usize] as usize].map(|x| 1000.0 * x);
    layout_map(kit, |t, w| {
        let p = t.map(mm);
        let [coarse, strength, band] = pores_at([0, 1, 2].map(|k| w[0] * p[0][k] + w[1] * p[1][k] + w[2] * p[2][k]), &points);
        [0.0, coarse, strength, band]
    })
}

/// How strongly `KJK_HEAD_NOSE_SHADE` paints the band along the nose (`paint_nose_band`), as a test: 0 when it is not set, 1 for the
/// amounts below.
fn nose_shade() -> f64 {
    settings::var("KJK_HEAD_NOSE_SHADE").and_then(|t| t.trim().parse().ok()).unwrap_or(0.0)
}

/// How much the nose's saturation grows at full, and the junction's on top, as shares of the skin's own. KOTOR's light and dark heads
/// both paint the nose more saturated than the cheek at about the same lightness: pinker on light skin, more orange on dark skin.
const NOSE_SATURATION: f64 = 0.1;
const JUNCTION_SATURATION: f64 = 0.1;

/// The Classic bake's settings while `KJK_HEAD_CLASSIC` is set, as a test: empty for its start values, or the light all round as a share
/// of the key light. The grain follows `KJK_HEAD_BUMP`, as the shader's does, and is left out without it.
fn classic_bake() -> Option<head_paint::classic::Bake> {
    let text = settings::var("KJK_HEAD_CLASSIC")?;
    let mut bake = head_paint::classic::Bake::START;
    if let Ok(ambient) = text.trim().parse() {
        bake.ambient = ambient;
    }
    bake.grain = settings::var("KJK_HEAD_BUMP").map(|t| head_paint::classic::Grain::from_fields(&t));
    Some(bake)
}

/// The pore pits' settings while `KJK_HEAD_PITS` is set, as a test: empty for their start values, or "radius_mm,spacing_mm,dark,
/// saturation,shade,classic_dark", where an empty field keeps its start value.
fn pit_settings() -> Option<Pits> {
    let text = settings::var("KJK_HEAD_PITS")?;
    let mut s = Pits::START;
    let fields = [&mut s.radius_mm, &mut s.spacing_mm, &mut s.dark, &mut s.saturation, &mut s.shade, &mut s.classic_dark];
    for (field, value) in fields.into_iter().zip(text.split(',')) {
        if let Ok(v) = value.trim().parse() {
            *field = v;
        }
    }
    Some(s)
}

/// KOTOR's pores, painted as small separate pits: darker and a little more saturated than the skin round them. On pmha04's cheek in our
/// layout they are 0.4 to 0.5 mm across and 1.2 to 1.5 mm apart. Each pit is a ball round a point of a jittered grid in the head's own
/// space, `spacing_mm` wide, and the pit is where the ball cuts the skin. The pits are therefore round on the skin whatever the layout's
/// stretch, and their sizes vary, up to `radius_mm`, as a ball cuts the skin nearer or further from its middle. A grid of 1 mm with balls
/// of 0.3 mm gives about 0.6 pits per square millimetre, 0.47 mm across on average. The cheeks and the jaw take a grid a fifth wider,
/// as the pores' map picks the coarse grain there.
#[derive(Clone, Copy, Debug)]
struct Pits {
    radius_mm: f64,
    spacing_mm: f64,
    /// The share of the skin's value a pit's middle loses, and the share of saturation it gains on light skin. On KOTOR's light heads the
    /// pits are orange-red. On its dark heads they are only darker, in the skin's own hue. So the gain follows the median value of the
    /// skin where the pores show: whole above 0.65 and gone below 0.45. It is decided once for the head, because the painted light makes
    /// a dark head's nose and cheekbones as light as a light head's shade.
    dark: f64,
    saturation: f64,
    /// How much darker the pits are again in the Classic lighting skin (`head_paint::classic`), on dark skin only. KOTOR's pmba01 in
    /// Classic lighting has twice the fine detail on the cheek that our baked skin had without it.
    classic_dark: f64,
    /// How much the pits fade in the painted shade, from 0 for not at all to 1 for gone where the skin is half as light as the median of
    /// the skin where the pores show. KOTOR's pores show most where its painted light falls on the cheek and fade in its deep shade.
    shade: f64,
}

impl Pits {
    const START: Pits = Pits { radius_mm: 0.25, spacing_mm: 1.0, dark: 0.1, saturation: 0.6, shade: 0.0, classic_dark: 0.0 };
}

/// How much the point `p`, in millimetres, lies in a pit of a grid `spacing` wide, from 0 to 1, with an edge of about one texel.
fn pit_at(p: [f64; 3], spacing: f64, radius: f64) -> f64 {
    let cell = p.map(|x| (x / spacing).floor() as i64);
    let mut nearest = f64::MAX;
    for dz in -1..=1 {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let c = [cell[0] + dx, cell[1] + dy, cell[2] + dz];
                let mut h = (c[0] as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (c[1] as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ (c[2] as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
                let mut jitter = [0.0; 3];
                for j in &mut jitter {
                    h ^= h >> 29;
                    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
                    *j = (h >> 11) as f64 / (1u64 << 53) as f64;
                }
                let centre = [0, 1, 2].map(|k| (c[k] as f64 + jitter[k]) * spacing);
                let d = [0, 1, 2].map(|k| p[k] - centre[k]);
                nearest = nearest.min((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt());
            }
        }
    }
    1.0 - smooth_step(radius - 0.08, radius + 0.04, nearest)
}

/// Paints the pore pits (`Pits`) into `skin`, a `SIZE` picture of the paint's layout, for the head whose vertices are `world`. The pores'
/// map (`pores_at`) sets where they show, so they fade out on the lips, round the eyes and along the nose as the shader's grain does.
/// KOTOR's pores show mostly on the cheeks and the nose, so they are half as strong on the forehead and a fifth as strong on the jaw,
/// where they read as stubble.
fn paint_pits(skin: &mut [u8], kit: &Kit, world: &[[f64; 3]], points: &[[f64; 3]], pits: &Pits, dark_skin_only: bool) {
    let uv = kit.paint_uv.as_chunks::<2>().0;
    let triangles = kit.paint_triangles.as_chunks::<3>().0;
    let n = SIZE as usize;
    let mut texels = Vec::new();
    head_paint::live::rasterise(uv, triangles, n, |px| {
        let t = triangles[px.triangle as usize];
        let at = |k: usize| world[kit.paint_to_head[t[k] as usize] as usize].map(|x| 1000.0 * x);
        let p = [0, 1, 2].map(|c| (0..3).map(|k| px.barycentric[k] * at(k)[c]).sum::<f64>());
        let [coarse, strength, _] = pores_at(p, points);
        if strength > 0.0 {
            let [_, _, _, jaw] = zones_at(p, points);
            let forehead = smooth_step(15.0, 25.0, dot(sub(p, points[14]), points[16]));
            let strength = strength * (1.0 - 0.8 * jaw) * (1.0 - 0.5 * forehead);
            texels.push((px.x as usize, px.y as usize, p, coarse, strength));
        }
    });
    let mut values: Vec<f64> = texels
        .iter()
        .filter(|t| t.4 > 0.5)
        .map(|&(x, y, ..)| {
            let i = 4 * (y * n + x);
            f64::from(skin[i].max(skin[i + 1]).max(skin[i + 2])) / 255.0
        })
        .collect();
    values.sort_by(f64::total_cmp);
    let median = values.get(values.len() / 2).copied().unwrap_or(0.0);
    let light_skin = smooth_step(0.45, 0.65, median);
    let saturation = pits.saturation * light_skin;
    let dark = if dark_skin_only { pits.dark * (1.0 - light_skin) } else { pits.dark };
    if dark <= 0.0 && saturation <= 0.0 {
        return;
    }
    for (x, y, p, coarse, strength) in texels {
        let fine = pit_at(p, pits.spacing_mm, pits.radius_mm);
        let wide = pit_at(p, 1.2 * pits.spacing_mm, 1.2 * pits.radius_mm);
        let i = 4 * (y * n + x);
        let [h, sat, v] = head_paint::grain::rgb_to_hsv([0, 1, 2].map(|c| skin[i + c] as f64 / 255.0));
        let lit = smooth_step(0.5, 0.95, v / median.max(1e-6));
        let pit = strength * (fine + coarse * (wide - fine)) * (1.0 - pits.shade * (1.0 - lit));
        if pit <= 0.0 {
            continue;
        }
        let rgb = head_paint::grain::hsv_to_rgb([h, (sat * (1.0 + saturation * pit)).min(1.0), v * (1.0 - dark * pit)]);
        for c in 0..3 {
            skin[i + c] = (rgb[c].clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
}

/// Paints the band along the nose (`nose_band`) into `skin`, a `SIZE` picture of the paint's layout, for the head whose vertices are
/// `world`. It scales the skin's own saturation, so it keeps its look on light and dark skin.
fn paint_nose_band(skin: &mut [u8], kit: &Kit, world: &[[f64; 3]], points: &[[f64; 3]], shade: f64) {
    let uv = kit.paint_uv.as_chunks::<2>().0;
    let triangles = kit.paint_triangles.as_chunks::<3>().0;
    let n = SIZE as usize;
    head_paint::live::rasterise(uv, triangles, n, |px| {
        let t = triangles[px.triangle as usize];
        let at = |k: usize| world[kit.paint_to_head[t[k] as usize] as usize].map(|x| 1000.0 * x);
        let p = [0, 1, 2].map(|c| (0..3).map(|k| px.barycentric[k] * at(k)[c]).sum::<f64>());
        let [_, nose, junction] = nose_band(p, points);
        if nose <= 0.0 && junction <= 0.0 {
            return;
        }
        let i = 4 * (px.y as usize * n + px.x as usize);
        let [h, sat, v] = head_paint::grain::rgb_to_hsv([0, 1, 2].map(|c| skin[i + c] as f64 / 255.0));
        let sat = (sat * (1.0 + shade * (nose * NOSE_SATURATION + junction * JUNCTION_SATURATION))).min(1.0);
        let rgb = head_paint::grain::hsv_to_rgb([h, sat, v]);
        for c in 0..3 {
            skin[i + c] = (rgb[c].clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    });
}

/// The skin's shading zones painted into the paint's layout, as RGBA bytes with rows from the top: red for the cheeks, the nose and the
/// ears, green for the sockets round the eyes, blue for the lips and alpha for the jaw. kjk's head shader reads it to give each zone its
/// own shadow colour. The layout keeps each part of the face in the same place on every head, so the map is made once, from the first
/// head painted. It is empty on a mesh without the landmarks.
fn zone_map(kit: &Kit, head: &head_paint_gpu::head::PreparedHead, points: Option<Vec<[f64; 3]>>, lips: Option<&PaintedLips>) -> Vec<u8> {
    let Some(points) = points else {
        return vec![0u8; 4 * (ZONE_SIZE * ZONE_SIZE) as usize];
    };
    let mm = |v: u32| head.positions[kit.paint_to_head[v as usize] as usize].map(|x| 1000.0 * x);
    let uv = kit.paint_uv.as_chunks::<2>().0;
    layout_map(kit, |t, w| {
        let p = t.map(mm);
        let mut zones = zones_at([0, 1, 2].map(|k| w[0] * p[0][k] + w[1] * p[1][k] + w[2] * p[2][k]), &points);
        if let Some(lips) = lips {
            let at = t.map(|v| uv[v as usize]);
            let u = w[0] * at[0][0] + w[1] * at[1][0] + w[2] * at[2][0];
            let v = w[0] * at[0][1] + w[1] * at[1][1] + w[2] * at[2][1];
            zones[2] = lips.cover([u * LIP_PIXELS, (1.0 - v) * LIP_PIXELS], LIP_EDGE);
        }
        zones
    })
}

/// How strong a skin colour is at full strength when nothing says otherwise (`OklabSkin::with_colour`): a Chiss's blue.
const SKIN_CHROMA: f32 = 0.11;

/// How wide the face pictures are that `lip_outline.json` counts its pixels in.
const LIP_PIXELS: f64 = 2048.0;

/// The lips as the worn face's picture paints them (`lip_outline.json` in the kit's folder): its upper lip's ridge and its lower lip's
/// border, from one corner to the other, in pixels of the picture. The lip part takes its lips' paint from between them, so the skin's
/// lips zone is the same place and follows the part's shape.
struct PaintedLips {
    ridge: Vec<[f64; 2]>,
    border: Vec<[f64; 2]>,
}

impl PaintedLips {
    /// The lips of face `face` in the outlines at `path`, or their mean when that face's are not there.
    fn read(path: &Path, face: &str) -> Option<PaintedLips> {
        let kept: serde_json::Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
        let outline = kept["faces"].get(face).filter(|v| v["good"].as_bool() == Some(true)).unwrap_or(&kept["mean of the good faces"]);
        let line = |key: &str| -> Option<Vec<[f64; 2]>> { outline[key].as_array()?.iter().map(|p| Some([p[0].as_f64()?, p[1].as_f64()?])).collect() };
        Some(PaintedLips { ridge: line("ridge")?, border: line("border")? })
    }

    /// How much the place `at` of the picture lies on the lips: 1 between the ridge and the border, falling to 0 over `edge` pixels
    /// outside them.
    fn cover(&self, at: [f64; 2], edge: f64) -> f64 {
        let height = |line: &[[f64; 2]]| {
            line.windows(2).find(|w| w[0][0] <= at[0] && at[0] <= w[1][0]).map(|w| {
                let t = (at[0] - w[0][0]) / (w[1][0] - w[0][0]).max(1e-9);
                w[0][1] + (w[1][1] - w[0][1]) * t
            })
        };
        let (Some(top), Some(bottom)) = (height(&self.ridge), height(&self.border)) else {
            return 0.0;
        };
        let outside = (top - at[1]).max(at[1] - bottom).max(0.0);
        1.0 - (outside / edge).min(1.0)
    }

    /// The lips of `other`, a picture `size` texels square, put in place of those of `picture`. Both are painted at these lips, on
    /// lipless skin, so only the lips change.
    fn wear(&self, picture: &mut [u8], other: &[u8], size: u32) {
        let scale = f64::from(size) / LIP_PIXELS;
        let points = self.ridge.iter().chain(&self.border);
        let (low, high) = points.fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
        let texel = |v: f64| ((v * scale).max(0.0) as usize).min(size as usize - 1);
        for y in texel(low[1] - 2.0)..=texel(high[1] + 2.0) {
            for x in texel(low[0] - 2.0)..=texel(high[0] + 2.0) {
                let share = self.cover([(x as f64 + 0.5) / scale, (y as f64 + 0.5) / scale], 1.0);
                let at = 4 * (y * size as usize + x);
                for k in 0..3 {
                    let (a, b) = (f64::from(picture[at + k]), f64::from(other[at + k]));
                    picture[at + k] = (a + (b - a) * share).round() as u8;
                }
            }
        }
    }
}

/// Over how many pixels of the face picture the lips zone fades out past the painted lips.
const LIP_EDGE: f64 = 6.0;

/// The ear's vertices: where the Ears tab's "Position (down / up)" sliders move the skin up or down by at least 98% of their farthest,
/// the flap and the bowl. MakeHuman's targets for those sliders move the whole ear by one length.
fn ear_piece(kit: &Kit) -> Vec<bool> {
    let mut piece = vec![false; kit.start.len() / 3];
    for (m, s) in kit.movements.iter().zip(&kit.meta.sliders) {
        if s.tab != crate::EAR_TAB || !s.name.starts_with("Position (down / up)") {
            continue;
        }
        let up = |&(i, _): &&(u32, f32)| i % 3 == 1;
        let most = m.up.iter().filter(up).map(|(_, d)| d.abs()).fold(0.0f32, f32::max);
        for (i, d) in m.up.iter().filter(up) {
            if d.abs() >= 0.98 * most {
                piece[*i as usize / 3] = true;
            }
        }
    }
    piece
}

/// How far from an ear's root, in metres, its skin is thin at full: the rim of the flap is thin, the bowl near the root thicker.
const THIN_FROM_ROOT: f64 = 0.012;

/// Where the skin is thin, painted into the paint's layout as RGBA bytes with rows from the top. Red is 0 off the ears (`ear_piece`)
/// and at an ear's root, its vertices next to the head's skin. It rises with the distance from the root, to 1 at `THIN_FROM_ROOT`. kjk's
/// head shader reads it to let light scatter farther in the ears and shine through them from behind.
fn thin_map(kit: &Kit) -> Vec<u8> {
    let ear = ear_piece(kit);
    let mut root = vec![false; ear.len()];
    for t in kit.head_triangles.as_chunks::<3>().0 {
        if t.iter().any(|&v| !ear[v as usize]) {
            for &v in t.iter().filter(|&&v| ear[v as usize]) {
                root[v as usize] = true;
            }
        }
    }
    let at = |v: usize| [0, 1, 2].map(|k| f64::from(kit.start[3 * v + k]));
    let roots: Vec<[f64; 3]> = (0..ear.len()).filter(|&v| root[v]).map(at).collect();
    let thin: Vec<f64> = (0..ear.len())
        .map(|v| {
            if !ear[v] || root[v] {
                return 0.0;
            }
            let p = at(v);
            let gap = roots.iter().map(|q| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()).fold(f64::MAX, f64::min);
            (gap / THIN_FROM_ROOT).min(1.0)
        })
        .collect();
    layout_map(kit, |t, w| {
        let at = t.map(|v| thin[kit.paint_to_head[v as usize] as usize]);
        [w[0] * at[0] + w[1] * at[1] + w[2] * at[2], 0.0, 0.0, 0.0]
    })
}

/// A `ZONE_SIZE` picture of the paint's layout, as RGBA bytes with rows from the top: each texel inside a layout triangle `t` takes
/// `value(t, w)`, `w` being the texel's weights on the triangle's corners, and the patches then grow `ZONE_GROWTH` texels past their edges.
fn layout_map(kit: &Kit, value: impl Fn([u32; 3], [f64; 3]) -> [f64; 4]) -> Vec<u8> {
    let n = ZONE_SIZE as usize;
    let mut texels = vec![0u8; 4 * n * n];
    let mut covered = vec![false; n * n];
    let uv = kit.paint_uv.as_chunks::<2>().0;
    for t in kit.paint_triangles.as_chunks::<3>().0 {
        let at = t.map(|v| [uv[v as usize][0] * n as f64, (1.0 - uv[v as usize][1]) * n as f64]);
        let area = (at[1][0] - at[0][0]) * (at[2][1] - at[0][1]) - (at[2][0] - at[0][0]) * (at[1][1] - at[0][1]);
        if area.abs() < 1e-12 {
            continue;
        }
        let low = |k: usize| (at[0][k].min(at[1][k]).min(at[2][k]).floor().max(0.0)) as usize;
        let high = |k: usize| (at[0][k].max(at[1][k]).max(at[2][k]).ceil().min(n as f64 - 1.0)) as usize;
        for row in low(1)..=high(1) {
            for column in low(0)..=high(0) {
                let (x, y) = (column as f64 + 0.5, row as f64 + 0.5);
                let w1 = ((x - at[0][0]) * (at[2][1] - at[0][1]) - (at[2][0] - at[0][0]) * (y - at[0][1])) / area;
                let w2 = ((at[1][0] - at[0][0]) * (y - at[0][1]) - (x - at[0][0]) * (at[1][1] - at[0][1])) / area;
                let w0 = 1.0 - w1 - w2;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let values = value(*t, [w0, w1, w2]);
                let at = row * n + column;
                texels[4 * at..4 * at + 4].copy_from_slice(&values.map(|z| (z.clamp(0.0, 1.0) * 255.0).round() as u8));
                covered[at] = true;
            }
        }
    }
    for _ in 0..ZONE_GROWTH {
        let before = covered.clone();
        for at in 0..n * n {
            if before[at] {
                continue;
            }
            let (row, column) = (at / n, at % n);
            let neighbour = [(0, 1), (2, 1), (1, 0), (1, 2)]
                .into_iter()
                .filter_map(|(dr, dc)| Some((row + dr).checked_sub(1)? * n + (column + dc).checked_sub(1)?))
                .find(|&k| k < n * n && before[k]);
            if let Some(k) = neighbour {
                texels.copy_within(4 * k..4 * k + 4, 4 * at);
                covered[at] = true;
            }
        }
    }
    texels
}

/// The layers of the paint from scratch. The base tone holds the tone, the skin picture's detail and the colours under the skin. The lips
/// start from the skin picture's own painted lips (`head_paint::lips`, "Texture lips"). The brows are the head's brow hair group
/// (`brow_group`).
pub const LAYERS: Layers =
    Layers { base_tone: true, shading: false, sheen: false, wrinkles: false, pores: false, eyes: false, lips: true, brows: true, facial_hair: false, maps: false };

/// `LAYERS`, with the old layers that `KJK_HEAD_LAYERS` names (ids of `head_paint::controls::GROUPS`, separated by commas) turned on, so
/// that a test can see them in kjk.
fn layers() -> Layers {
    let mut layers = LAYERS;
    let names = settings::var("KJK_HEAD_LAYERS").unwrap_or_else(String::new);
    for name in names.split(',') {
        match name.trim() {
            "shading" => layers.shading = true,
            "sheen" => layers.sheen = true,
            "wrinkles" => layers.wrinkles = true,
            "pores" => layers.pores = true,
            "eyes" => layers.eyes = true,
            "brows" => layers.brows = true,
            _ => {}
        }
    }
    layers
}

/// The brow's look on a head that had only the painted brow layer's sliders, as the painted brow's sliders `b` and the returned look of
/// its hairs (strands' width, packing and sheen). The brow keeps its line, thickness and colour. Its hairs are 1.5 times as long and
/// fine, with skin between them and a soft shadow under them, as KOTOR's are. Its hairs differ more from each other, and its upper edge
/// is ragged. A few hairs catch a little light, with a sheen of 0.1, as KOTOR's brows have almost no lit hairs. Near-black hair is
/// painted as KOTOR paints it on dark skin, where single dark hairs hardly show: a dark core under broader strands, with a sheen of up
/// to 0.3. Hair of lightness 4 or less gets all of that, hair of lightness 14 or more none, and the hair between gets a share.
fn brow_look(b: &mut head_paint::brows::Brows) -> [f64; 3] {
    let t = ((14.0 - b.lightness) / 10.0).clamp(0.0, 1.0);
    let dark = t * t * (3.0 - 2.0 * t);
    b.length_mm = (1.5 * b.length_mm).min(9.0);
    b.density = 0.85;
    b.tone_var = 0.9;
    b.shadow = 10.0;
    b.fill = 0.2 + 0.5 * dark;
    b.spill_mm = 1.8;
    [0.2 * dark, b.fill, 0.1 + 0.2 * dark]
}

/// The distance in millimetres between the brows' inner ends on a head with only the painted brow layer's sliders, about the middle of
/// KOTOR's player heads, which go from 15 mm to 39 mm.
const BROW_GAP_MM: f64 = 28.0;

/// The brows fitted to the KOTOR heads' own brows, by head name: the brow's controls (`head_paint::brows::Panel`) and its colour.
/// `brow_measure --shape` read the brows' line, thickness, ends and colour in KOTOR's texture and in our skin, and a fit moved the
/// painted brow's sliders until they agreed. `brow_refit` then found the controls that give each head the same brow.
const BROW_FITS: &str = include_str!("../data/brow_fits.json");

/// The KOTOR head `name`'s fitted brow (`BROW_FITS`), or `None` for a head with no fit. A control the fit leaves out takes the value
/// that the head's paint values `values` give it.
pub fn fitted_brow(name: &str, values: &[f64]) -> Option<HairGroup> {
    let fits: serde_json::Value = serde_json::from_str(BROW_FITS).expect("brow_fits.json");
    let own = fits["heads"][name].as_object()?;
    let mut b = recipe_from(values).brows;
    let look = brow_look(&mut b);
    let mut g = HairGroup::brow("Brows", &b, look, BROW_GAP_MM);
    for (id, value) in own {
        let k = GROUP_SLIDERS.iter().position(|s| s.id == id).unwrap_or_else(|| panic!("brow_fits.json: no group slider {id}"));
        g.values[k] = value.as_f64().expect("a number");
    }
    Some(g)
}

/// Gives the groups a brow when they have none, from the painted brow layer's sliders `brows`, with the brow's look (`brow_look`).
fn brow_group(groups: &mut HairGroups, brows: &head_paint::brows::Brows) {
    if !groups.groups.iter().any(|g| g.kind == GroupKind::Brow) {
        let mut b = *brows;
        let look = brow_look(&mut b);
        groups.groups.push(HairGroup::brow("Brows", &b, look, BROW_GAP_MM));
    }
}

/// Changes the brow by the group sliders that `text` names, as "id=value" pairs separated by commas, as `KJK_HEAD_BROW` sets them for
/// a test. The pair "style=<name>" gives the brow one of `head_paint::brows::STYLES` first, and the other pairs change it after. A name
/// may have "_" for its spaces.
fn brow_overrides(groups: &mut HairGroups, text: &str) {
    let Some(g) = groups.groups.iter_mut().find(|g| g.kind == GroupKind::Brow) else { return };
    let pairs: Vec<(&str, &str)> = text.split(',').filter_map(|pair| pair.split_once('=')).map(|(id, value)| (id.trim(), value.trim())).collect();
    for (_, name) in pairs.iter().filter(|(id, _)| *id == "style") {
        if let Some(style) = head_paint::brows::STYLES.iter().find(|s| s.name.eq_ignore_ascii_case(&name.replace('_', " "))) {
            g.set_brow_style(style);
        }
    }
    for (id, value) in pairs {
        let (Some(k), Ok(v)) = (GROUP_SLIDERS.iter().position(|s| s.id == id), value.parse()) else { continue };
        g.values[k] = v;
    }
}

/// Gives each brow the colour its colour choice asks for (`HairGroup::brow_colour_choice`): the hair colour `hair` of
/// `crate::hair_colour::HAIR_COLOURS` when it matches the hair, or a swatch. A brow that matches the hair keeps its own colour while
/// no hair colour is known.
fn brow_colours(groups: &mut HairGroups, hair: Option<usize>) {
    use crate::hair_colour::HAIR_COLOURS;
    for g in groups.groups.iter_mut().filter(|g| g.kind == GroupKind::Brow) {
        let colour = match g.brow_colour_choice() {
            0 => None,
            1 => hair.and_then(|k| HAIR_COLOURS.get(k)),
            k => HAIR_COLOURS.get(k - 2),
        };
        if let Some(c) = colour {
            g.set_brow_colour(c.brow, c.grey);
        }
    }
}

/// The value a control takes when the kit gives none: the colours under the skin start at `ColourZones::START`, and every other control
/// at its default.
fn start(c: &Control) -> f64 {
    let zones = ColourZones::START.values();
    head_paint::zones::SLIDERS.iter().position(|s| s.id == c.id).map_or(c.default, |k| zones[k])
}

/// The share of its recipe's skin picture detail the paint from scratch keeps. At the whole of it, without the old paint's light and
/// grain over it, the detail read as dirt on the forehead and the skull of every head in kjk.
const DETAIL_KEPT: f64 = 0.5;

/// The paint from scratch of a head whose recipe is `own`: its base tone, its eyeballs and its colours under the skin, half of the skin
/// picture's detail its recipe sets, and none of the old paint's light, colour zones or grain.
pub fn fresh(own: &Recipe) -> Recipe {
    let s = &own.skin;
    let skin = SkinColour { texture_detail: DETAIL_KEPT * s.texture_detail, texture_detail_colour: s.texture_detail_colour, texture_choice: s.texture_choice, ..SkinColour::NONE };
    Recipe { skin, ..*own }
}

pub struct Painter {
    gpu: Gpu,
    painter: GpuPainter,
    balls: EyeballPainter,
    /// One value per paint control, in `controls`' order.
    values: Vec<f64>,
    /// The kit's own values, which a control takes back when `KJK_HEAD_PAINT` stops setting it.
    own: Vec<f64>,
    /// The setting `KJK_HEAD_PAINT` as the values last took it.
    overrides: String,
    /// The hair groups without `KJK_HEAD_BROW`'s changes or the brow's colour, and that setting and the hair colour as the groups last
    /// took them.
    own_groups: HairGroups,
    brow_overrides: (String, Option<usize>),
    /// The designer's hair colour, a place in `crate::hair_colour::HAIR_COLOURS`, which `KJK_HEAD_HAIR_COLOUR` replaces for a test.
    hair_colour: Option<usize>,
    prepared: bool,
    /// The shape the zone map and the pores' map were made for.
    mapped: Vec<[f64; 3]>,
    /// The head at the kit's own values, the shape the painted face pictures were painted on (`eye_follow`).
    reference: Option<Vec<[f64; 3]>>,
    /// The Dark Side the next paints are at, from 0 to 1, which `KJK_HEAD_DARK_SIDE` replaces for a test (`set_dark_side`).
    dark_side: Option<f32>,
    /// The marks worn, each its id and strength (`wear_marks`), and the mark layers read so far, by id.
    marks: Vec<(String, f32)>,
    mark_layers: std::collections::HashMap<String, Option<(Vec<u8>, u32)>>,
    /// The zone map (`zone_map`), made at the first paint of a shape.
    zones: Option<Vec<u8>>,
    /// The thin skin's map (`thin_map`), made at the first paint.
    thin: Option<Vec<u8>>,
    /// The pores' map (`pore_map`), made at the first paint of a shape.
    pores: Option<Vec<u8>>,
    /// True when the 4 clean-room OKLab base textures were found and uploaded to the GPU painter.
    oklab_loaded: bool,
    /// How much of the painted face's blush and eye shadow shows (`painted_face`).
    flush: f32,
    /// The worn face's painted lips, which the zone map's lips follow when the painted skin is on.
    painted_lips: Option<PaintedLips>,
    /// True when the worn face's own pictures at 45 and 70 years give its age (`OklabPack::age_45`).
    face_ages: bool,
    /// The kit's folder and its head's sex, which the face's pictures are read by.
    folder: PathBuf,
    sex: String,
    /// The painted face the skin's pictures are of, and the face whose lips they wear, if not its own.
    worn: (String, Option<String>),
    /// The designer's look of the skin (`set_skin_look`), or None for the kit's own.
    look: Option<crate::skin_look::SkinLook>,
}

fn rgba(path: &Path) -> Result<(Vec<u8>, u32), String> {
    let picture = image::open(path).map_err(|e| format!("{}: {e}", path.display()))?.to_rgba8();
    let size = picture.width();
    Ok((picture.into_raw(), size))
}

/// The painted skin's pictures of face `face`, in the kit's `folder` for a head of sex `sex`, given to `painter`: its four skin tones,
/// wearing the lips of face `lips` when one is named, the masks, and its own changes to 45 and 70 years when it has them, else the sex's
/// weathered picture. Returns whether the pictures were found, and whether the face's own ages were.
fn load_face(painter: &mut GpuPainter, folder: &Path, sex: &str, face: &str, lips: Option<&str>) -> Result<(bool, bool), String> {
    let (p_w, p_m) = (folder.join(format!("oklab_{sex}_weather.png")), folder.join(OKLAB_MASKS));
    let found = |path: PathBuf| Some(path).filter(|p| p.exists());
    let tone = |name: &str| found(folder.join(format!("face_{face}_{name}.png")));
    let light = tone("light").or_else(|| found(folder.join(format!("oklab_{sex}_light.png"))));
    let loaded = if let (Some(light), true, true) = (light, p_w.exists(), p_m.exists()) {
        let dark = tone("dark").or_else(|| tone("medium")).or_else(|| found(folder.join(format!("oklab_{sex}_dark.png"))));
        let medium = tone("medium").or_else(|| dark.clone()).unwrap_or_else(|| light.clone());
        let (plain, dark) = (tone("plain").unwrap_or_else(|| light.clone()), dark.unwrap_or_else(|| light.clone()));
        let [l, p, md, d, w, m] = [&light, &plain, &medium, &dark, &p_w, &p_m].map(|path| rgba(path));
        let ((mut l, ln), (mut p, pn), (mut md, mdn), (mut d, dn), (w, wn), (m, mn)) = (l?, p?, md?, d?, w?, m?);
        // both faces must be baked at the mean of the faces' lips, and a face whose picture is missing leaves the face its own
        if let (Some(other), Some(lips)) = (lips, PaintedLips::read(&folder.join("lip_outline.json"), "")) {
            for (picture, size, name) in [(&mut l, ln, "light"), (&mut p, pn, "plain"), (&mut md, mdn, "medium"), (&mut d, dn, "dark")] {
                if let Ok((theirs, n)) = rgba(&folder.join(format!("face_{other}_{name}.png")))
                    && n == size
                {
                    lips.wear(picture, &theirs, size);
                }
            }
        }
        // the face's own change to 45 and to 70 years, when both are there, in place of the sex's weathered picture
        let ages = tone("age45_rate").zip(tone("age70_rate")).and_then(|(a, b)| Some((rgba(&a).ok()?, rgba(&b).ok()?)));
        let ((w, wn), age_45) = match &ages {
            Some(((a, an), (b, bn))) => ((b.clone(), *bn), Some((a.as_slice(), *an))),
            None => ((w, wn), None),
        };
        painter.set_oklab_skin_pack(&head_paint_gpu::painter::OklabPack {
            light: (&l, ln),
            plain: (&p, pn),
            medium: (&md, mdn),
            dark: (&d, dn),
            weather: (&w, wn),
            masks: (&m, mn),
            age_45,
        });
        (true, ages.is_some())
    } else {
        (false, false)
    };
    Ok(loaded)
}

/// The marks that `text` names, as "id=strength" pairs separated by commas, such as "moles=1,scar_cheek=0.5". An id is the name of a
/// mark layer `mark_<id>.png` in the kit's folder.
fn marks_of(text: &str) -> Vec<(String, f32)> {
    text.split(',')
        .filter_map(|pair| {
            let (id, strength) = pair.split_once('=')?;
            Some((id.trim().to_string(), strength.trim().parse().ok()?))
        })
        .collect()
}

/// Within `EYE_FOLLOW_INNER` of an eye's centre, the painted face pictures move with the eye, and their move fades out by
/// `EYE_FOLLOW_OUTER`, in metres of the head the pictures were painted on.
const EYE_FOLLOW_INNER: f64 = 0.016;
const EYE_FOLLOW_OUTER: f64 = 0.040;

/// How the painted face pictures follow the eyes of `world` (`head_paint_gpu::head::Follow`), with `reference` the head they were painted
/// on. Each eye's lids move and grow from the reference's, and the paint round the eye takes the same move and growth, so the painted
/// fold under the eye stays under the lower lid when a slider moves or sizes the eye. Where both eyes reach, their pushes share one
/// whole. With `KJK_HEAD_NO_FOLLOW` set, the pictures stay where they were painted.
fn eye_follow(reference: &[[f64; 3]], world: &[[f64; 3]], edge: head_paint::eyes::LidEdge) -> Option<head_paint_gpu::head::Follow> {
    let (before, after) = (head_paint::eyes::eye_shapes_on(reference, edge)?, head_paint::eyes::eye_shapes_on(world, edge)?);
    let moves: Vec<([f64; 3], [f64; 3], f64)> = before
        .iter()
        .zip(&after)
        .map(|(b, a)| {
            let points = |e: &head_paint::eyes::EyeShape| e.upper.iter().chain(&e.lower).map(|p| p.map(|x| x / 1000.0)).collect::<Vec<_>>();
            let (pb, pa) = (points(b), points(a));
            let mean = |ps: &[[f64; 3]]| [0, 1, 2].map(|k| ps.iter().map(|p| p[k]).sum::<f64>() / ps.len() as f64);
            let (cb, ca) = (mean(&pb), mean(&pa));
            let spread = |ps: &[[f64; 3]], c: [f64; 3]| ps.iter().map(|p| (0..3).map(|k| (p[k] - c[k]).powi(2)).sum::<f64>()).sum::<f64>().sqrt();
            (cb, ca, spread(&pa, ca) / spread(&pb, cb).max(1e-9))
        })
        .collect();
    let push = reference
        .iter()
        .map(|r| {
            let mut sum = [0.0; 3];
            let mut weight = 0.0;
            for (cb, ca, grow) in &moves {
                let d = (0..3).map(|k| (r[k] - cb[k]).powi(2)).sum::<f64>().sqrt();
                let t = ((EYE_FOLLOW_OUTER - d) / (EYE_FOLLOW_OUTER - EYE_FOLLOW_INNER)).clamp(0.0, 1.0);
                let w = t * t * (3.0 - 2.0 * t);
                for k in 0..3 {
                    sum[k] += w * (ca[k] + grow * (r[k] - cb[k]) - r[k]);
                }
                weight += w;
            }
            sum.map(|x| x / weight.max(1.0))
        })
        .collect();
    Some(head_paint_gpu::head::Follow { reference: reference.to_vec(), push })
}

impl Painter {
    /// A painter for the kit in `folder`, with its paint's layout, recipe, pictures and hair groups.
    pub fn new(kit: &Kit, folder: &Path) -> Result<Painter, String> {
        let gpu = Gpu::blocking()?;
        let layout = Layout {
            uv: kit.paint_uv.as_chunks::<2>().0.to_vec(),
            triangles: kit.paint_triangles.as_chunks::<3>().0.to_vec(),
            layout_to_mesh: kit.paint_to_head.iter().map(|&v| v as usize).collect(),
            mesh_triangles: kit.head_triangles.as_chunks::<3>().0.to_vec(),
        };
        let mut painter = GpuPainter::new(gpu.clone(), layout);
        painter.set_eye_edge(head_paint::eyes::LidEdge::Rim);
        if let Some(groups) = std::fs::read_to_string(folder.join(HAIR_GROUPS))
            .ok()
            .and_then(|t| head_paint::hair_groups::HairGroups::from_json(&t))
        {
            *painter.hair_groups_mut() = groups;
        }
        if folder.join(SKIN_DETAIL).exists() {
            let (detail, n) = rgba(&folder.join(SKIN_DETAIL))?;
            painter.set_skin_texture(&detail, n);
        }
        let (lips, n) = rgba(&folder.join(SKIN_LIPS))?;
        painter.set_lips_texture(&lips, n);
        let sex = sex(kit);
        let (face, flush) = painted_face(&kit.meta.head, sex == "male");
        let lips = settings::var("KJK_HEAD_LIPS");
        let (oklab_loaded, face_ages) = load_face(&mut painter, folder, &sex, &face, lips.as_deref())?;
        let own = |id: &str| kit.meta.paint.iter().find(|(k, _)| k == id).map(|(_, v)| *v);
        let values: Vec<f64> = controls().iter().map(|c| own(&c.id).unwrap_or_else(|| start(c))).collect();
        let balls = EyeballPainter::new(&gpu);
        let mut painter = Painter {
            gpu,
            painter,
            balls,
            own: values.clone(),
            values,
            overrides: String::new(),
            own_groups: HairGroups::default(),
            brow_overrides: (String::new(), None),
            hair_colour: None,
            prepared: false,
            mapped: Vec::new(),
            reference: None,
            dark_side: None,
            marks: Vec::new(),
            mark_layers: std::collections::HashMap::new(),
            zones: None,
            thin: None,
            pores: None,
            oklab_loaded,
            flush,
            painted_lips: oklab_loaded.then(|| PaintedLips::read(&folder.join("lip_outline.json"), &face)).flatten(),
            face_ages,
            folder: folder.to_path_buf(),
            sex,
            worn: (face, lips),
            look: None,
        };
        painter.follow_overrides();
        if settings::var("KJK_HEAD_BROWS").as_deref() != Some("painted") {
            let brows = recipe_from(&painter.own).brows;
            brow_group(painter.painter.hair_groups_mut(), &brows);
        }
        painter.own_groups = painter.painter.hair_groups_mut().clone();
        painter.follow_brow_overrides(true);
        Ok(painter)
    }

    /// The controls `KJK_HEAD_PAINT` sets, set again when the setting has changed since the last time, and the controls it no longer
    /// sets back at the kit's values. A control set by `set_control` keeps its value until the setting changes.
    fn follow_overrides(&mut self) {
        let text = settings::var("KJK_HEAD_PAINT").unwrap_or_else(String::new);
        if text == self.overrides {
            return;
        }
        for (id, _) in paint_overrides(&self.overrides) {
            if let Some(k) = controls().iter().position(|c| c.id == id) {
                self.values[k] = self.own[k];
            }
        }
        for (id, value) in paint_overrides(&text) {
            self.set_control(&id, value);
        }
        self.overrides = text;
    }

    /// The brow changes `KJK_HEAD_BROW` sets and the brow's colour, made again on the head's own groups when the setting or the hair
    /// colour has changed since the last time, or when `always`.
    fn follow_brow_overrides(&mut self, always: bool) {
        let text = settings::var("KJK_HEAD_BROW").unwrap_or_else(String::new);
        let hair = settings::var("KJK_HEAD_HAIR_COLOUR").and_then(|name| crate::hair_colour::named(&name)).or(self.hair_colour);
        let now = (text, hair);
        if now == self.brow_overrides && !always {
            return;
        }
        let mut groups = self.own_groups.clone();
        brow_overrides(&mut groups, &now.0);
        brow_colours(&mut groups, hair);
        *self.painter.hair_groups_mut() = groups;
        self.brow_overrides = now;
    }

    /// The head's hair groups are the ones the JSON `text` holds (`crate::HAIR_GROUPS`) from the next paint on. It returns false,
    /// and keeps the groups, when the text holds none.
    pub fn set_hair_groups_json(&mut self, text: &str) -> bool {
        let Some(groups) = head_paint::hair_groups::HairGroups::from_json(text) else { return false };
        self.set_hair_groups(groups);
        true
    }

    /// The designer's hair colour, a place in `crate::hair_colour::HAIR_COLOURS`, from the next paint on.
    pub fn set_hair_colour(&mut self, hair: Option<usize>) {
        self.hair_colour = hair;
    }

    /// The skin's look from the next paint on, or the kit's own with None. A new face or new lips read their pictures at once; a face
    /// whose pictures are missing leaves the skin as it was. `KJK_HEAD_FACE` and `KJK_HEAD_LIPS` win over the look's face and lips.
    pub fn set_skin_look(&mut self, look: Option<&crate::skin_look::SkinLook>) {
        if self.look.as_ref() == look {
            return;
        }
        self.look = look.cloned();
        let Some(look) = look else { return };
        let face = settings::var("KJK_HEAD_FACE").unwrap_or_else(|| look.face.clone());
        let lips = settings::var("KJK_HEAD_LIPS").or_else(|| look.lips.clone());
        let worn = (face.clone(), lips.filter(|lips| *lips != face));
        if worn == self.worn {
            return;
        }
        if let Ok((true, face_ages)) = load_face(&mut self.painter, &self.folder, &self.sex, &worn.0, worn.1.as_deref()) {
            self.face_ages = face_ages;
            self.painted_lips = PaintedLips::read(&self.folder.join("lip_outline.json"), &worn.0);
            self.zones = None;
            self.worn = worn;
        }
    }

    /// The Dark Side of the next paints, from 0 to 1, or none with None. The main character's alignment sets it (`bake::DARK_STEPS`).
    pub fn set_dark_side(&mut self, dark_side: Option<f32>) {
        self.dark_side = dark_side;
    }

    /// The Dark Side's stages at `dark_side` as mark layers, each its id and strength: the sex's second stage up to half way, then on to
    /// its fourth stage at 1 (`mark_darkside2_<f or m>.png` and `mark_darkside4_<f or m>.png`). None when the layers are missing, and the
    /// painter's own Dark Side then changes the whole skin.
    fn dark_side_stages(&self, dark_side: f32) -> Vec<(String, f32)> {
        let sex = if self.sex == "male" { "m" } else { "f" };
        let ids = [format!("darkside2_{sex}"), format!("darkside4_{sex}")];
        if dark_side <= 0.0 || !ids.iter().all(|id| self.folder.join(format!("mark_{id}.png")).exists()) {
            return Vec::new();
        }
        let (second, fourth) = if dark_side <= 0.5 { (2.0 * dark_side, 0.0) } else { (2.0 - 2.0 * dark_side, 2.0 * dark_side - 1.0) };
        let [two, four] = ids;
        [(two, second), (four, fourth)].into_iter().filter(|(_, v)| *v > 0.0).collect()
    }

    /// Wears the marks `wanted` from the next paint on, each its mark layer (`mark_<id>.png`, made by the tool `mark_layers`) at its
    /// strength, the layers' changes added together. A mark whose layer is missing is left out.
    fn wear_marks(&mut self, wanted: Vec<(String, f32)>) {
        let wanted: Vec<(String, f32)> = wanted.into_iter().filter(|(_, strength)| *strength != 0.0).collect();
        if wanted == self.marks {
            return;
        }
        let mut sum: Option<(Vec<f32>, u32)> = None;
        for (id, strength) in &wanted {
            let folder = &self.folder;
            let layer = self.mark_layers.entry(id.clone()).or_insert_with(|| rgba(&folder.join(format!("mark_{id}.png"))).ok());
            let Some((picture, size)) = layer else { continue };
            let (total, _) = sum.get_or_insert_with(|| (vec![0.0; picture.len()], *size));
            if total.len() != picture.len() {
                continue;
            }
            for (t, &p) in total.iter_mut().zip(picture.iter()) {
                *t += strength * (f32::from(p) - 128.0);
            }
        }
        match sum {
            Some((total, size)) => {
                let bytes: Vec<u8> = total
                    .chunks(4)
                    .flat_map(|c| [c[0], c[1], c[2]].map(|v| (128.0 + v).round().clamp(0.0, 255.0) as u8).into_iter().chain([255]))
                    .collect();
                self.painter.set_marks(Some((&bytes, size)));
            }
            None => self.painter.set_marks(None),
        }
        self.marks = wanted;
    }

    /// Sets the paint control `id` to `value` for the next paint. It returns false when no control has that id.
    pub fn set_control(&mut self, id: &str, value: f64) -> bool {
        let Some(k) = controls().iter().position(|c| c.id == id) else { return false };
        self.values[k] = value;
        true
    }

    /// The head's hair groups are `groups` from the next paint on, in place of the kit's.
    pub fn set_hair_groups(&mut self, groups: head_paint::hair_groups::HairGroups) {
        self.own_groups = groups;
        self.follow_brow_overrides(true);
    }

    /// The skin and the eyeballs of the head whose vertices, in viewer 2's frame, are `world` (`Kit::world`).
    pub fn paint(&mut self, kit: &Kit, world: Vec<[f64; 3]>) -> Painted {
        self.follow_overrides();
        self.follow_brow_overrides(false);
        if self.mapped != world {
            self.mapped = world.clone();
            self.zones = None;
            self.pores = None;
        }
        let layers = layers();
        let mut recipe = fresh(&recipe_from(&self.values));
        let mut stages = Vec::new();
        if self.oklab_loaded && settings::var("KJK_HEAD_LEGACY_SKIN").is_none() {
            let test = |name: &str| settings::var(name).and_then(|s| s.parse::<f32>().ok());
            let look = self.look.as_ref();
            let mel = test("KJK_HEAD_MELANIN")
                .or(look.map(|l| l.tone))
                .unwrap_or(crate::skin_look::tone_of_melanin(recipe.base_tone.melanin as f32))
                .clamp(0.0, 1.0);
            let under = test("KJK_HEAD_UNDERTONE")
                .or(look.map(|l| l.undertone))
                .unwrap_or((recipe.base_tone.undertone_degrees / 15.0) as f32)
                .clamp(-1.0, 1.0);
            let age = test("KJK_HEAD_AGE")
                .or(look.map(|l| l.age))
                .unwrap_or_else(|| {
                    if layers.wrinkles {
                        (((recipe.wrinkles.age - 25.0) / 40.0).clamp(0.0, 1.0) * recipe.wrinkles.depth.clamp(0.0, 1.0)) as f32
                    } else {
                        0.0
                    }
                })
                .clamp(0.0, 1.0);
            let dark_side = settings::var("KJK_HEAD_DARK_SIDE").and_then(|s| s.parse::<f32>().ok()).or(self.dark_side).unwrap_or(0.0).clamp(0.0, 1.0);
            stages = self.dark_side_stages(dark_side);
            let mut oklab = head_paint::skin::OklabSkin {
                enabled: true,
                melanin: mel,
                undertone: under,
                age,
                dark_side,
                dark_side_stages: !stages.is_empty(),
                flush: test("KJK_HEAD_FLUSH").or(look.map(|l| l.flush)).unwrap_or(self.flush).clamp(0.0, 1.0),
                face_ages: self.face_ages,
                eye_shadow: test("KJK_HEAD_EYE_SHADOW").or(look.map(|l| l.eye_shadow)).unwrap_or(self.flush).clamp(0.0, 1.0),
                ..head_paint::skin::OklabSkin::OFF
            };
            if let Some(alien) = settings::var("KJK_HEAD_ALIEN") {
                oklab = oklab.with_alien(alien.trim());
            }
            let hue = test("KJK_HEAD_SKIN_HUE").or(look.map(|l| l.hue));
            let strength = test("KJK_HEAD_SKIN_COLOUR").or(look.map(|l| l.colour)).filter(|&strength| strength > 0.0);
            if let (Some(hue), Some(strength)) = (hue, strength) {
                oklab = oklab.with_colour(hue, strength, test("KJK_HEAD_SKIN_CHROMA").unwrap_or(SKIN_CHROMA));
            }
            recipe.skin.oklab = oklab;
        }
        let follow = if settings::var("KJK_HEAD_NO_FOLLOW").is_none() && self.oklab_loaded {
            let reference = self.reference.get_or_insert_with(|| kit.world(&kit.meta.values()));
            eye_follow(reference, &world, self.painter.eye_edge())
        } else {
            None
        };
        self.painter.set_head_following(world.clone(), follow.as_ref());
        let marks = settings::var("KJK_HEAD_MARKS").map(|text| marks_of(&text)).or_else(|| self.look.as_ref().map(|l| l.mark_layers()));
        self.wear_marks(marks.unwrap_or_default().into_iter().chain(stages).collect());
        if !self.prepared {
            pollster::block_on(self.painter.prepare(SIZE));
            self.prepared = true;
        }
        self.painter.paint(SIZE, &recipe, &layers);
        let mut skin = skin_override().unwrap_or_else(|| pollster::block_on(self.painter.read_rgba(SIZE)));
        if let Some(settings) = definition_settings() {
            let layout = Layout {
                uv: kit.paint_uv.as_chunks::<2>().0.to_vec(),
                triangles: kit.paint_triangles.as_chunks::<3>().0.to_vec(),
                layout_to_mesh: kit.paint_to_head.iter().map(|&v| v as usize).collect(),
                mesh_triangles: kit.head_triangles.as_chunks::<3>().0.to_vec(),
            };
            head_paint::definition::paint(&mut skin, &layout, &world, &settings);
        }
        if let Some(settings) = grain_settings() {
            let layout = Layout {
                uv: kit.paint_uv.as_chunks::<2>().0.to_vec(),
                triangles: kit.paint_triangles.as_chunks::<3>().0.to_vec(),
                layout_to_mesh: kit.paint_to_head.iter().map(|&v| v as usize).collect(),
                mesh_triangles: kit.head_triangles.as_chunks::<3>().0.to_vec(),
            };
            head_paint::grain::paint(&mut skin, &layout, &settings);
        }
        if let Some(settings) = gloss_settings() {
            let layout = Layout {
                uv: kit.paint_uv.as_chunks::<2>().0.to_vec(),
                triangles: kit.paint_triangles.as_chunks::<3>().0.to_vec(),
                layout_to_mesh: kit.paint_to_head.iter().map(|&v| v as usize).collect(),
                mesh_triangles: kit.head_triangles.as_chunks::<3>().0.to_vec(),
            };
            let painter = &self.painter;
            let lips = self.painted_lips.as_ref();
            let zones = self.zones.get_or_insert_with(|| {
                let head = painter.head().expect("the head was set");
                let input = LayerInput { recipe: &recipe, layers: &layers, head, new_head: true, hair_edit: None, hair_groups: &Default::default() };
                zone_map(kit, head, zone_points(&input), lips)
            });
            let (z, s) = (ZONE_SIZE as usize, SIZE as usize);
            let lips = |x: usize, y: usize| zones[4 * ((y * z / s) * z + x * z / s) + 2] as f64 / 255.0;
            head_paint::gloss::paint(&mut skin, &layout, &world, lips, &settings);
        }
        let painter = &self.painter;
        let pores = self
            .pores
            .get_or_insert_with(|| {
                let head = painter.head().expect("the head was set");
                let input = LayerInput { recipe: &recipe, layers: &layers, head, new_head: true, hair_edit: None, hair_groups: &Default::default() };
                pore_map(kit, head, zone_points(&input))
            })
            .clone();
        let shade = nose_shade();
        let pits = pit_settings();
        if shade > 0.0 || pits.is_some() {
            let painter = &self.painter;
            let head = painter.head().expect("the head was set");
            let input = LayerInput { recipe: &recipe, layers: &layers, head, new_head: true, hair_edit: None, hair_groups: &Default::default() };
            if let Some(points) = zone_points(&input) {
                if shade > 0.0 {
                    paint_nose_band(&mut skin, kit, &world, &points, shade);
                }
                if let Some(pits) = &pits {
                    paint_pits(&mut skin, kit, &world, &points, pits, false);
                }
            }
        }
        if let Some(path) = settings::var("KJK_HEAD_SKIN_DUMP") {
            let _ = image::save_buffer(path, &skin, SIZE, SIZE, image::ExtendedColorType::Rgba8);
        }
        let centres = head_paint::eyeball::iris_centres_on(&world, &recipe.eyes.ball, self.painter.eye_edge());
        self.balls.paint(&self.gpu, &recipe.eyes.ball, centres, head_paint::eyes::eyeball_radii(&world));
        let eyes = pollster::block_on(self.balls.read_rgba(&self.gpu));
        let painter = &self.painter;
        let lips = self.painted_lips.as_ref();
        let zones = self.zones.get_or_insert_with(|| {
            let head = painter.head().expect("the head was set");
            let input = LayerInput { recipe: &recipe, layers: &layers, head, new_head: true, hair_edit: None, hair_groups: &Default::default() };
            zone_map(kit, head, zone_points(&input), lips)
        });
        let zones = zones.clone();
        let mut thin = self.thin.get_or_insert_with(|| thin_map(kit)).clone();
        for (t, p) in thin.chunks_exact_mut(4).zip(pores.chunks_exact(4)) {
            t[1..4].copy_from_slice(&p[1..4]);
        }
        let skin_classic = classic_bake().map(|settings| {
            let layout = Layout {
                uv: kit.paint_uv.as_chunks::<2>().0.to_vec(),
                triangles: kit.paint_triangles.as_chunks::<3>().0.to_vec(),
                layout_to_mesh: kit.paint_to_head.iter().map(|&v| v as usize).collect(),
                mesh_triangles: kit.head_triangles.as_chunks::<3>().0.to_vec(),
            };
            let mut baked = head_paint::classic::bake(&skin, &layout, &world, &zones, &thin, ZONE_SIZE as usize, &settings);
            if let Some(pits) = pits.filter(|p| p.classic_dark > 0.0) {
                let painter = &self.painter;
                let head = painter.head().expect("the head was set");
                let input = LayerInput { recipe: &recipe, layers: &layers, head, new_head: true, hair_edit: None, hair_groups: &Default::default() };
                if let Some(points) = zone_points(&input) {
                    paint_pits(&mut baked, kit, &world, &points, &Pits { dark: pits.classic_dark, saturation: 0.0, ..pits }, true);
                }
            }
            if let Some(path) = settings::var("KJK_HEAD_SKIN_DUMP") {
                let mut path = std::path::PathBuf::from(path);
                path.set_extension("classic.png");
                let _ = image::save_buffer(path, &baked, SIZE, SIZE, image::ExtendedColorType::Rgba8);
            }
            baked
        });
        Painted {
            skin: Arc::new(skin),
            eyes: Arc::new(eyes),
            eye_size: self.balls.size(),
            zones: Arc::new(zones),
            thin: Arc::new(thin),
            skin_classic: skin_classic.map(Arc::new),
        }
    }
}
