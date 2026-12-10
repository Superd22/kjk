//! mark_layers <base.png> <lip_outline.json> <face> <out.png> <mark.png>
//!
//! Makes one mark layer of the painted skin (`head_live::paint`): how a Gemini picture of a face with a mark (freckles, a scar, moles)
//! differs from the picture of the same face that Gemini painted it over. Each texel holds the log2 of the ratio of the mark picture's
//! colour to the base picture's, in sRGB, as 0.5 plus half of it, as the age pictures hold their change. The painter multiplies the
//! skin's linear colour by that ratio to the power 2.2, so a mark darkens or reddens dark skin in the same proportion as light skin.
//!
//! Gemini repaints the whole picture a little when it adds a mark, so a change smaller than `NOISE` is dropped, with a soft edge up to
//! `KEPT`. The source face still wore its own lips, so its change on them and `MOUTH_MARGIN` round them is not the skin's: it is filled
//! in from the change of the skin round the mouth, within `FILL_REACH`. Then the lips that every shipped face wears, at the mean outline
//! of `lip_outline.json`, are left out, with `MEAN_MARGIN` and a fade of `MEAN_FADE`, so the baked lips stay clean under any layer and the
//! skin round them changes like the rest of the face.
use image::{Rgb, RgbImage};
use serde_json::Value;

/// A change in log2 of the colour ratio below which a texel is Gemini's repaint and not the mark.
const NOISE: f32 = 0.05;
/// A change in log2 of the colour ratio from which a texel is wholly the mark.
const KEPT: f32 = 0.12;
/// How far round each texel the change is measured before it is compared with `NOISE`, in texels.
const SPREAD: i32 = 2;
/// How far past the face's lip outline the layer is left out, and over how many more texels it fades back in.
const MOUTH_MARGIN: f32 = 14.0;
const MOUTH_FADE: f32 = 8.0;
/// How far round the source face's lips the skin's change is read to fill them in, in texels.
const FILL_REACH: i32 = 32;
/// How far past the mean lip outline the layer is left out, and over how many more texels it fades back in.
const MEAN_MARGIN: f32 = 1.0;
const MEAN_FADE: f32 = 4.0;

type Line = Vec<[f32; 2]>;

fn line(v: &Value) -> Line {
    v.as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap() as f32, p[1].as_f64().unwrap() as f32]).collect()
}

/// The height of `l` at column `x`, between its points, or at its nearest end.
fn height_at(l: &Line, x: f32) -> f32 {
    if x <= l[0][0] {
        return l[0][1];
    }
    for w in l.windows(2) {
        if x <= w[1][0] {
            let t = (x - w[0][0]) / (w[1][0] - w[0][0]).max(1e-3);
            return w[0][1] + (w[1][1] - w[0][1]) * t;
        }
    }
    l[l.len() - 1][1]
}

/// How much of the layer is kept at texel `(x, y)` near the lips that lie between `top` and `bottom`: 0 on the lips and within
/// `MOUTH_MARGIN` of them, 1 from `MOUTH_FADE` further out.
fn mouth_keep(x: f32, y: f32, top: &Line, bottom: &Line) -> f32 {
    lip_keep(x, y, top, bottom, MOUTH_MARGIN, MOUTH_FADE)
}

/// How much is kept at texel `(x, y)` near the lips between `top` and `bottom`: 0 on them and within `margin`, 1 from `fade` further out.
fn lip_keep(x: f32, y: f32, top: &Line, bottom: &Line, margin: f32, fade: f32) -> f32 {
    let (left, right) = (top[0][0].min(bottom[0][0]), top[top.len() - 1][0].max(bottom[bottom.len() - 1][0]));
    let across = (left - x).max(x - right).max(0.0);
    let (y0, y1) = (height_at(top, x), height_at(bottom, x));
    let down = (y0 - y).max(y - y1).max(0.0);
    let d = across.hypot(down);
    ((d - margin) / fade).clamp(0.0, 1.0)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() != 6 {
        eprintln!("mark_layers <base.png> <lip_outline.json> <face> <out.png> <mark.png>");
        std::process::exit(2);
    }
    let base = image::open(&a[1]).unwrap().to_rgb8();
    let outlines: Value = serde_json::from_slice(&std::fs::read(&a[2]).unwrap()).unwrap();
    let face = &outlines["faces"][a[3].as_str()];
    let (top, bottom) = (line(&face["ridge"]), line(&face["border"]));
    let mean = &outlines["mean of the good faces"];
    let (mean_top, mean_bottom) = (line(&mean["ridge"]), line(&mean["border"]));
    let mark = image::open(&a[5]).unwrap().to_rgb8();
    assert_eq!(mark.dimensions(), base.dimensions(), "the mark picture and its base must be the same size");
    let (w, h) = base.dimensions();
    let change: Vec<[f32; 3]> = base
        .pixels()
        .zip(mark.pixels())
        .map(|(b, m)| [0, 1, 2].map(|k| ((f32::from(m.0[k]) + 1.0) / (f32::from(b.0[k]) + 1.0)).log2()))
        .collect();
    let size: Vec<f32> = change.iter().map(|c| c.iter().fold(0f32, |s, v| s.max(v.abs()))).collect();
    // The change with Gemini's repaint dropped, and how much of each texel is the skin's own and not the source face's lips.
    let mut kept = vec![[0f32; 3]; change.len()];
    let mut skin = vec![0f32; change.len()];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let mut sum = 0.0;
            let mut n = 0.0;
            for dy in -SPREAD..=SPREAD {
                for dx in -SPREAD..=SPREAD {
                    let (qx, qy) = (x + dx, y + dy);
                    if qx >= 0 && qy >= 0 && qx < w as i32 && qy < h as i32 {
                        sum += size[(qy as u32 * w + qx as u32) as usize];
                        n += 1.0;
                    }
                }
            }
            let t = ((sum / n - NOISE) / (KEPT - NOISE)).clamp(0.0, 1.0);
            let k = (y as u32 * w + x as u32) as usize;
            kept[k] = change[k].map(|v| v * t * t * (3.0 - 2.0 * t));
            skin[k] = mouth_keep(x as f32, y as f32, &top, &bottom);
        }
    }
    let mut out = RgbImage::from_pixel(w, h, Rgb([128, 128, 128]));
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let k = (y as u32 * w + x as u32) as usize;
            let mut c = kept[k];
            if skin[k] < 1.0 {
                let (mut sum, mut weight) = ([0f32; 3], 0f32);
                for dy in (-FILL_REACH..=FILL_REACH).step_by(2) {
                    for dx in (-FILL_REACH..=FILL_REACH).step_by(2) {
                        let (qx, qy) = (x + dx, y + dy);
                        if qx >= 0 && qy >= 0 && qx < w as i32 && qy < h as i32 {
                            let q = (qy as u32 * w + qx as u32) as usize;
                            (0..3).for_each(|j| sum[j] += skin[q] * kept[q][j]);
                            weight += skin[q];
                        }
                    }
                }
                let fill = if weight > 0.0 { sum.map(|v| v / weight) } else { [0.0; 3] };
                c = [0, 1, 2].map(|j| skin[k] * c[j] + (1.0 - skin[k]) * fill[j]);
            }
            let keep = lip_keep(x as f32, y as f32, &mean_top, &mean_bottom, MEAN_MARGIN, MEAN_FADE);
            if keep <= 0.0 {
                continue;
            }
            let byte = |v: f32| ((0.5 + 0.5 * (v * keep).clamp(-1.0, 1.0)) * 255.0).round() as u8;
            out.put_pixel(x as u32, y as u32, Rgb(c.map(byte)));
        }
    }
    out.save(&a[4]).unwrap();
}
