//! The lash bands (`head_eyes::lash`) of the head built from the kit: one per eye, grown from the front edge of the skin's own upper
//! lid (`skin_lids`) and shaped by the lash sliders, as viewer 2 builds them. Each hangs from its eye's lid bone as the lid's edge does,
//! and as the lid closes it gets shorter toward its root: `Band::shut` holds each vertex's move at full close, which kjk adds in share
//! of the lid bone's turn (`Band::at`).
//!
//! The bands are built in each eye's own frame (`skin_lids::EyeFrame`) and moved into the KOTOR head model's space.

use crate::Kit;
use crate::lids::Frame;
use head_eyes::lash::cards::{self, Card, build_cards};
use head_eyes::lash::hairs::{self, Look, build_hairs};
use head_eyes::lash::{Edge, Sliders, build};
use head_eyes::lid::CLIP_TURN_DEG;
use head_eyes::lid_close::{MARGIN, Rings, hooded, rig, turned};

type V3 = [f64; 3];

/// How far from an eye's centre the skin is read for its band, in mm of the head frame, as viewer 2 reads it.
const NEAR: f64 = 40.0;
/// The strands per mm along the lid (viewer 2's Strand density on a new head), and how many strands one width of the strands' picture
/// holds (`kjk_head`'s `lash.png`): a vertex's first texture coordinate is its place along the band in widths of the picture.
pub const STRAND_DENSITY: f64 = 5.0;
pub const PICTURE_STRANDS: f64 = 8.0;

/// A lash drawn in place of the band, a prototype to compare with it.
#[derive(Clone, Copy, Debug)]
pub enum Style {
    /// Single hairs (`head_eyes::lash::hairs`).
    Hairs(Look),
    /// Strips carrying a picture of wisps (`head_eyes::lash::cards`).
    Cards(Card),
}

/// The lash `KJK_LASH` asks for in place of the band: `woman`, `man` or `bastila` for the strips of wisps, `woman-hairs` or `man-hairs` for
/// single hairs.
pub fn hair_look() -> Option<Style> {
    match std::env::var("KJK_LASH").ok()?.as_str() {
        "woman" => Some(Style::Cards(Card::from_values(&cards::WOMAN))),
        "man" => Some(Style::Cards(Card::from_values(&cards::MAN))),
        "bastila" => Some(Style::Cards(Card::from_values(&cards::BASTILA))),
        "woman-hairs" => Some(Style::Hairs(hairs::WOMAN)),
        "man-hairs" => Some(Style::Hairs(hairs::MAN)),
        _ => None,
    }
}

/// A number from 0 to 1 that looks random and is the same for the same `i` and `salt`.
fn hash(i: u64, salt: u64) -> f64 {
    let mut x = i.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 29;
    (x >> 11) as f64 / (1u64 << 53) as f64
}

/// How many wisps one width of the wisps' picture holds.
const WISPS: u64 = 45;

/// The picture the lash's strips are drawn with, `size` texels wide and tall, tiling across: overlapping wisps spread evenly across it, each
/// moved a little at random, that grow from a solid
/// root line (the bottom rows), each thickest at its root and coming to a point, leaning and waving a little, and reaching from half
/// to all of the way up. Their colour goes from `root`'s at the bottom to `tip`'s at the top. RGBA, rows from the top.
/// `mascara` from 0 to 1 makes the wisps up to 2.5 times as thick and twice as many, and the root line up to three times as tall.
/// The picture holds two such pictures, each half as tall: the upper strips' in the bottom rows, and the lower strip's in the top
/// rows. The lower strip's has no root line, its wisps are 70% as thick, and it keeps from a tenth of the wisps (`lower_density` 0)
/// to all of them (1).
pub fn wisp_picture(size: [u32; 2], root: [u8; 3], tip: [u8; 3], mascara: f64, lower_density: f64) -> Vec<u8> {
    let half = [size[0], size[1] / 2];
    let mut out = wisp_half(half, root, tip, mascara, Some(lower_density));
    out.extend(wisp_half(half, root, tip, mascara, None));
    out
}

/// One half of `wisp_picture`, `size` texels wide and tall: the lower strip's wisps when `lower` gives its density.
fn wisp_half(size: [u32; 2], root: [u8; 3], tip: [u8; 3], mascara: f64, lower: Option<f64>) -> Vec<u8> {
    let [w, h] = size.map(|x| x as usize);
    let (wf, hf) = (w as f64, h as f64);
    let mut cover = vec![0.0f64; w * h];
    let mut shade = vec![1.0f64; w * h];
    let kept = lower.map_or(1.0, |d| 0.1 + 0.9 * d.clamp(0.0, 1.0));
    let wisps = (WISPS as f64 * (1.0 + mascara) * kept).round().max(1.0) as u64;
    let thick = if lower.is_some() { 0.7 } else { 1.0 };
    for k in 0..wisps {
        let x0 = (k as f64 + 0.9 * (hash(k, 1) - 0.5)) / wisps as f64 * wf;
        let reach = 0.5 + 0.44 * hash(k, 2);
        let lean = (hash(k, 3) - 0.35) * 0.6 * hf;
        let half_root = (5.0 + 5.0 * hash(k, 4)) * (1.0 + 1.5 * mascara) * thick;
        let (wave, phase) = (2.0 + 4.0 * hash(k, 5), 6.3 * hash(k, 6));
        let tone = 0.8 + 0.35 * hash(k, 7);
        for j in 0..h {
            let v = 1.0 - (j as f64 + 0.5) / hf;
            if v > reach {
                continue;
            }
            let f = v / reach;
            let centre = x0 + lean * v + wave * (6.0 * v + phase).sin() * v;
            let half = half_root * (1.0 - f).powf(0.8);
            for dx in (-(half.ceil() as i64) - 1)..=(half.ceil() as i64 + 1) {
                let x = centre.floor() + dx as f64;
                let a = (half + 0.5 - (x + 0.5 - centre).abs()).clamp(0.0, 1.0);
                let i = j * w + (x as i64).rem_euclid(w as i64) as usize;
                if a > cover[i] {
                    cover[i] = a;
                    shade[i] = tone;
                }
            }
        }
    }
    let mut out = Vec::with_capacity(w * h * 4);
    for j in 0..h {
        let v = 1.0 - (j as f64 + 0.5) / hf;
        let base = if lower.is_some() { 0.0 } else { 1.0 - ((v - 0.04 * (1.0 + 2.0 * mascara)) / (0.1 * (1.0 + 2.0 * mascara))).clamp(0.0, 1.0) };
        for i in 0..w {
            let a = cover[j * w + i].max(base);
            let t = shade[j * w + i];
            out.extend([0, 1, 2].map(|k| ((f64::from(root[k]) + (f64::from(tip[k]) - f64::from(root[k])) * v) * t).round().clamp(0.0, 255.0) as u8));
            out.push((a * 255.0).round() as u8);
        }
    }
    out
}

/// The picture the single hairs are drawn with, `size` texels wide and tall: across each hair (the first texture coordinate) it is
/// solid in the middle and clear at the sides, so the cut-out leaves a round hair, and toward the tip (the top rows) it goes from
/// `root`'s colour to `tip`'s and clears over the last fifth. RGBA, rows from the top.
pub fn hair_picture(size: [u32; 2], root: [u8; 3], tip: [u8; 3]) -> Vec<u8> {
    let [w, h] = size;
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for j in 0..h {
        let s = 1.0 - (f64::from(j) + 0.5) / f64::from(h);
        for i in 0..w {
            let u = 2.0 * (f64::from(i) + 0.5) / f64::from(w) - 1.0;
            let fade = ((s - 0.8) / 0.2).clamp(0.0, 1.0);
            let alpha = (1.0 - u * u) * (1.0 - fade * fade * (3.0 - 2.0 * fade));
            out.extend([0, 1, 2].map(|k| (f64::from(root[k]) + (f64::from(tip[k]) - f64::from(root[k])) * s).round() as u8));
            out.push((alpha * 255.0).round() as u8);
        }
    }
    out
}

/// Both eyes' bands, in the KOTOR head model's space.
#[derive(Debug, Clone, Default)]
pub struct Band {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// Each vertex's place on the strands: how far along the band from its inner end, in widths of the strands' picture, and 0 at the
    /// root to 1 at the free edge. On the skirt: how dark it is, 1 at the band's root and 0 at its top edge and its ends, and 0.
    pub uv: Vec<[f32; 2]>,
    pub triangles: Vec<u32>,
    /// Each vertex's weight on its eye's lid bone.
    pub lid_weights: Vec<f32>,
    /// Each vertex's move toward its section's root when the lid is fully closed.
    pub shut: Vec<[f32; 3]>,
    /// Each vertex's nearest vertex of the head on the upper lid's edge, whose other bones it takes.
    pub skin_at: Vec<usize>,
    /// How many of the vertices are the first eye's ("L"), whose bone is `eyellid`.
    pub first: usize,
}

impl Band {
    /// The vertices with the first eye's lid closed by `shares[0]` of its turn and the other's by `shares[1]`, before the bones turn
    /// them.
    pub fn at(&self, shares: [f32; 2]) -> Vec<[f32; 3]> {
        (self.positions.iter().zip(&self.shut).enumerate())
            .map(|(i, (p, m))| {
                let f = shares[usize::from(i >= self.first)].clamp(0.0, 1.0);
                [0, 1, 2].map(|k| p[k] + m[k] * f)
            })
            .collect()
    }
}

impl Kit {
    /// The lash sliders' values among `values`, or None when the kit has no lash.
    pub fn lash_sliders(&self, values: &[f32]) -> Option<Sliders> {
        let first = self.meta.lash?;
        let v: Vec<f64> = (0..head_eyes::lash::COUNT).map(|k| values.get(first + k).map_or(f64::NAN, |x| f64::from(*x))).collect();
        Some(Sliders::from_values(&v))
    }

    /// The lash the head draws at `values`: the one `KJK_LASH` asks for, or else the strips of wisps shaped by the card sliders among
    /// `values` when the kit has them, or else None for the band.
    pub fn lash_style(&self, values: &[f32]) -> Option<Style> {
        hair_look().or_else(|| {
            let first = self.meta.cards?;
            let v: Vec<f64> = (0..cards::COUNT).map(|k| values.get(first + k).map_or(f64::NAN, |x| f64::from(*x))).collect();
            Some(Style::Cards(Card::from_values(&v)))
        })
    }

    /// Both eyes' bands on the head whose vertices are `world` (viewer 2's frame), shaped by the lash sliders among `values`, and their
    /// skirts: the strips on the lid's skin above the bands' roots, which blend the band into the skin and do not shorten as the lid
    /// closes. None when the kit has no lash or no eyeballs, or when the lash is too thin to build.
    pub fn band(&self, world: &[V3], values: &[f32]) -> Option<(Band, Band)> {
        let sliders = self.lash_sliders(values)?;
        if self.lid_frame.len() != 13 || self.eyeball_centres.len() != 6 || self.eyeball_radii.len() != 6 {
            return None;
        }
        let frame = Frame::of(&self.lid_frame);
        let rings = Rings::both();
        let (mut out, mut skirt) = (Band::default(), Band::default());
        for e in 0..2 {
            let eye = self.eye_frame(world, &frame, e);
            let r = &rings[usize::from(eye.mx < 0.0)];
            if r.at.iter().flatten().flatten().any(|&i| i >= world.len()) {
                return None;
            }
            let pts = hooded(r, &world.iter().map(|&p| eye.to(&frame, p)).collect::<Vec<_>>(), eye.radii);
            let lid = rig(r, &|i| pts[i], eye.radii);
            let shut = turned(&pts, &lid, CLIP_TURN_DEG);
            let near = |p: &V3| p[0] * p[0] + p[1] * p[1] + p[2] * p[2] < NEAR * NEAR;
            let tris = self.head_triangles.as_chunks::<3>().0;
            let open_skin: Vec<[V3; 3]> = tris.iter().map(|t| t.map(|i| pts[i as usize])).filter(|t| t.iter().all(near)).collect();
            let shut_skin: Vec<[V3; 3]> =
                tris.iter().filter(|t| t.iter().all(|&i| near(&pts[i as usize]))).map(|t| t.map(|i| shut[i as usize])).collect();
            let partway: Vec<(f64, Vec<[V3; 3]>)> = [0.25, 0.5, 0.75]
                .iter()
                .map(|&share| {
                    let at = turned(&pts, &lid, share * CLIP_TURN_DEG);
                    (share, tris.iter().filter(|t| t.iter().all(|&i| near(&pts[i as usize]))).map(|t| t.map(|i| at[i as usize])).collect())
                })
                .collect();
            let edge = Edge::read(r, &|i| pts[i], &lid, &open_skin, &shut_skin, eye.radii).with_blink(&partway);
            let band = match self.lash_style(values) {
                Some(Style::Hairs(look)) => build_hairs(&edge, &look),
                Some(Style::Cards(card)) => build_cards(&edge, &card),
                None => build(&edge, &sliders),
            };
            if band.positions.is_empty() {
                continue;
            }
            let back = |q: V3| self.point(eye.back(&frame, q));
            let towards = |q: V3, d: V3| {
                let (a, b) = (back(q), back([q[0] + d[0], q[1] + d[1], q[2] + d[2]]));
                [0, 1, 2].map(|k| b[k] - a[k])
            };
            let edge_vertices: Vec<usize> = (0..r.upper.len()).filter(|&s| r.upper[s]).map(|s| r.at[MARGIN][s][0]).collect();
            let base = out.positions.len() as u32;
            let normals = band.normals(&band.positions);
            for (k, q) in band.positions.iter().enumerate() {
                out.positions.push(back(*q));
                out.shut.push(towards(*q, band.shut[k]));
                let n = towards(*q, normals[k]);
                let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-12);
                out.normals.push(n.map(|x| x / l));
                if band.hairs {
                    // hairs and strips hang from the rim vertex nearest their glued root, with the rim's own weight there
                    let glue = band.glue[k];
                    out.lid_weights.push(band.weights[k] as f32);
                    out.skin_at.push(if glue.share < 0.5 { glue.from } else { glue.to });
                } else {
                    out.lid_weights.push(band.weights[k] as f32);
                    out.skin_at.push(nearest(&pts, &edge_vertices, *q));
                }
                let u = if band.hairs { band.strands[k][0] } else { band.strands[k][0] * STRAND_DENSITY / PICTURE_STRANDS };
                out.uv.push([u as f32, band.strands[k][1] as f32]);
            }
            let skirt_base = skirt.positions.len() as u32;
            for (k, q) in band.skirt.positions.iter().enumerate() {
                skirt.positions.push(back(*q));
                skirt.shut.push([0.0; 3]);
                let n = towards(*q, [0.0, 0.0, 1.0]);
                let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-12);
                skirt.normals.push(n.map(|x| x / l));
                skirt.lid_weights.push(band.skirt.weights[k] as f32);
                skirt.uv.push([band.skirt.fade[k] as f32, 0.0]);
                skirt.skin_at.push(nearest(&pts, &edge_vertices, *q));
            }
            skirt.triangles.extend(band.skirt.triangles.iter().flat_map(|t| if eye.mx > 0.0 { *t } else { [t[0], t[2], t[1]] }.map(|i| skirt_base + i)));
            // the mirrored eye's triangles turn the other way round
            out.triangles.extend(band.triangles.iter().flat_map(|t| if eye.mx > 0.0 { *t } else { [t[0], t[2], t[1]] }.map(|i| base + i)));
            if e == 0 {
                out.first = out.positions.len();
                skirt.first = skirt.positions.len();
            }
        }
        (!out.positions.is_empty()).then_some((out, skirt))
    }
}

/// Of the vertices `of`, the one nearest `q` seen from the front.
fn nearest(pts: &[V3], of: &[usize], q: V3) -> usize {
    let gap = |v: usize| (pts[v][0] - q[0]).powi(2) + (pts[v][1] - q[1]).powi(2);
    of.iter().copied().min_by(|&a, &b| gap(a).total_cmp(&gap(b))).unwrap_or(0)
}
