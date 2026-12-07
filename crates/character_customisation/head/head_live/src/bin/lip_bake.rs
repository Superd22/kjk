//! lip_bake <source folder> <lip_outline.json> <face> <new face> <nolips.png> <mouth x y w h | auto> [tint]
//!
//! Makes every tone of a face whose skin is lipless and whose lips are painted inside the mean outline of the faces, so that the
//! lip part reads the same outline for every face. The lips are taken from the face's own picture, from its own outline, and
//! moved column by column: a point a share of the way across the mouth and a share of the way from one line to the next lands at
//! the same shares between the mean's lines. With `tint`, the mouth's box is blue and the lips are flat colours instead: the upper
//! lip green, the gap between the lips magenta and the lower lip yellow.
//!
//! The pictures shipped in `data/head` were baked from `data/head/lips_source`, which holds each face's four tones with its own lips
//! and the outlines of those lips. Gemini repainted each face without lips into `data/head/face_<id>_nolips_plain.png`. A face is
//! baked again with:
//!
//! ```text
//! LIPBAKE_FROM=data/head/lips_source/inner_outlines.json LIPBAKE_INNER=data/head/lips_source/inner_lips_mask.png LIPBAKE_FADE=3 \
//! LIPBAKE_OUT=data/head lip_bake data/head/lips_source data/head/lips_source/lip_outline.json <id> <id> \
//! data/head/face_<id>_nolips_plain.png auto
//! ```
//!
//! The settings it reads: `LIPBAKE_FROM` names a file of outlines to take the face's lips from in place of its own, `LIPBAKE_INNER`
//! the mask of the texels the inside of the mouth reads, `LIPBAKE_FADE` how many texels the lips fade over at their edge (1 when it is
//! not set), and `LIPBAKE_OUT` the folder the new pictures are written to (the source folder when it is not set). The face's entry in
//! `data/head/lip_outline.json` must then be the mean of the good faces.
use image::{imageops, ImageBuffer, Rgb, Rgb32FImage, RgbImage};
use serde_json::Value;

type Line = Vec<[f32; 2]>;

fn line(v: &Value) -> Line {
    v.as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap() as f32, p[1].as_f64().unwrap() as f32]).collect()
}

/// The outline's lines in order down the mouth: ridge, line, lower edge, border.
fn lines(v: &Value) -> [Line; 4] {
    ["ridge", "line", "lower edge", "border"].map(|k| line(&v[k]))
}

/// The place `t` of the way along a line of evenly spread points.
fn at(l: &Line, t: f32) -> [f32; 2] {
    let f = t.clamp(0.0, 1.0) * (l.len() - 1) as f32;
    let i = (f.floor() as usize).min(l.len() - 2);
    let u = f - i as f32;
    [l[i][0] + (l[i + 1][0] - l[i][0]) * u, l[i][1] + (l[i + 1][1] - l[i][1]) * u]
}

fn sample(img: &RgbImage, x: f32, y: f32) -> [f32; 3] {
    let (x0, y0) = (x.floor() as u32, y.floor() as u32);
    let (u, v) = (x - x0 as f32, y - y0 as f32);
    let p = |x, y| img.get_pixel(x, y).0.map(|c| c as f32);
    let (a, b, c, d) = (p(x0, y0), p(x0 + 1, y0), p(x0, y0 + 1), p(x0 + 1, y0 + 1));
    [0, 1, 2].map(|k| (a[k] * (1.0 - u) + b[k] * u) * (1.0 - v) + (c[k] * (1.0 - u) + d[k] * u) * v)
}

/// How far from each of the face's own mouth corners the lipless picture's crease is lifted, in pixels.
const CREASE_REACH: f32 = 45.0;

/// How far past the painted lips the skin is left out when the tones' skin is compared, in pixels.
const LIP_MARGIN: f32 = 10.0;

/// How widely the tones' skin is blurred when it is compared, in pixels.
const GAIN_BLUR: f32 = 40.0;

/// The mean colour of the texels of `img` that `keep` takes.
fn mean_of(img: &RgbImage, keep: impl Fn(u32, u32) -> bool) -> [f32; 3] {
    let (mut sum, mut n) = ([0f32; 3], 0f32);
    for (x, y, p) in img.enumerate_pixels() {
        if keep(x, y) {
            (0..3).for_each(|k| sum[k] += p.0[k] as f32);
            n += 1.0;
        }
    }
    sum.map(|s| s / n.max(1.0))
}

/// The inside of the mouth, where the mask's patches lie: the inner side of the lower lip, between the lip and the lower teeth, takes
/// the lower lip's colour a little darker, and the band under the upper lip takes a colour half way from the upper lip's to the inner
/// cheeks', so that it does not turn black where it crosses them in the mouth's shade. Each keeps its own fine grain.
fn paint_inside(img: &mut RgbImage, mask: &RgbImage, mean: &[Line; 4]) {
    let (left, right) = (mean[0][0][0], mean[0][mean[0].len() - 1][0]);
    let band = |x: u32, y: u32, top: usize, bottom: usize| {
        let t = (x as f32 - left) / (right - left);
        (0.15..=0.85).contains(&t) && (y as f32) > at(&mean[top], t)[1] + 2.0 && (y as f32) < at(&mean[bottom], t)[1] - 2.0
    };
    let upper = mean_of(img, |x, y| band(x, y, 0, 1));
    let lower = mean_of(img, |x, y| band(x, y, 2, 3));
    let kept = |x: u32, y: u32| mask.get_pixel(x, y).0[1] > 0;
    let cheeks = mean_of(img, |x, y| y >= 1930 && (480..1320).contains(&x) && kept(x, y));
    let patches: [([u32; 4], [f32; 3]); 2] = [
        ([150, 10, 450, 290], lower.map(|c| c * 0.8)),
        ([1780, 1630, 2010, 1710], [0, 1, 2].map(|k| 0.5 * (upper[k] + cheeks[k]))),
    ];
    let soft = imageops::blur(img, 6.0);
    for ([x0, y0, x1, y1], colour) in patches {
        for y in y0..y1 {
            for x in x0..x1 {
                if !kept(x, y) {
                    continue;
                }
                let (p, m) = (img.get_pixel(x, y).0, soft.get_pixel(x, y).0);
                let grain = [0, 1, 2].map(|k| (p[k] as f32 / (m[k] as f32).max(1.0)).clamp(0.8, 1.2));
                img.put_pixel(x, y, Rgb([0, 1, 2].map(|k| (colour[k] * grain[k]).round().clamp(0.0, 255.0) as u8)));
            }
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (dir, face, new) = (&a[1], &a[3], &a[4]);
    let outlines: Value = serde_json::from_slice(&std::fs::read(&a[2]).unwrap()).unwrap();
    // LIPBAKE_FROM names a file of outlines to take the face's lips from in place of its own in lip_outline.json
    let own = match std::env::var("LIPBAKE_FROM") {
        Ok(path) => lines(&serde_json::from_slice::<Value>(&std::fs::read(path).unwrap()).unwrap()[face.as_str()]),
        Err(_) => lines(&outlines["faces"][face.as_str()]),
    };
    let mean = lines(&outlines["mean of the good faces"]);
    let mut nolips = image::open(&a[5]).unwrap().to_rgb8();
    // The lipless picture keeps a faint crease where each of the face's own mouth corners was. A narrower mouth leaves that place on
    // the skin beside the lips, so the creases are lifted to the skin round them: within CREASE_REACH of a corner, a texel darker
    // than its neighbourhood takes the neighbourhood's colour.
    {
        let own = lines(&outlines["faces"][face.as_str()]);
        let corners = [own[0][0], own[0][own[0].len() - 1]];
        let r = CREASE_REACH as u32 + 30;
        for c in corners {
            let (x0, y0) = ((c[0] as u32).saturating_sub(r), (c[1] as u32).saturating_sub(r));
            let patch = imageops::crop_imm(&nolips, x0, y0, 2 * r, 2 * r).to_image();
            let around = imageops::blur(&patch, 14.0);
            for py in 0..2 * r {
                for px in 0..2 * r {
                    let d = ((x0 + px) as f32 - c[0]).hypot((y0 + py) as f32 - c[1]);
                    let share = 1.0 - (d / CREASE_REACH).clamp(0.0, 1.0);
                    if share <= 0.0 {
                        continue;
                    }
                    let (p, m) = (patch.get_pixel(px, py).0, around.get_pixel(px, py).0);
                    let lifted = [0, 1, 2].map(|k| {
                        let (p, m) = (p[k] as f32, m[k] as f32);
                        (p + (p.max(m) - p) * share).round() as u8
                    });
                    nolips.put_pixel(x0 + px, y0 + py, Rgb(lifted));
                }
            }
        }
    }
    // the box round the mouth that the lipless picture repaints: given, or with "auto" the texels where it differs from the plain tone
    let (mouth, rest) = if a[6] == "auto" {
        let plain = image::open(format!("{dir}/face_{face}_plain.png")).unwrap().to_rgb8();
        let (mut low, mut high) = ([u32::MAX; 2], [0u32; 2]);
        for (x, y, p) in nolips.enumerate_pixels() {
            let q = plain.get_pixel(x, y).0;
            if (0..3).map(|k| (p.0[k] as i32 - q[k] as i32).abs()).sum::<i32>() > 12 {
                (low, high) = ([low[0].min(x), low[1].min(y)], [high[0].max(x), high[1].max(y)]);
            }
        }
        ([low[0], low[1], high[0] - low[0] + 1, high[1] - low[1] + 1], 7)
    } else {
        ([6, 7, 8, 9].map(|i| a[i].parse::<u32>().unwrap()), 10)
    };
    eprintln!("{face}: the lipless picture repaints x {} y {} w {} h {}", mouth[0], mouth[1], mouth[2], mouth[3]);
    let tint = a.get(rest).is_some_and(|s| s == "tint");
    // LIPBAKE_INNER names the mask of the texels that the inside of the mouth reads (green above 0), from the lip part's side
    let inner = std::env::var("LIPBAKE_INNER").ok().filter(|_| !tint).map(|path| image::open(path).unwrap().to_rgb8());
    let (left, right) = (mean[0][0][0], mean[0][mean[0].len() - 1][0]);
    let (own_left, own_right) = (own[0][0][0], own[0][own[0].len() - 1][0]);
    for tone in ["light", "plain", "medium", "dark"] {
        let source = image::open(format!("{dir}/face_{face}_{tone}.png")).unwrap().to_rgb8();
        let mut img = source.clone();
        let [mx, my, mw, mh] = mouth;
        // How the tone's skin differs from the plain tone's at each place of the mouth's box, the lips left out: the ratio of the
        // two pictures' skin, each blurred over the skin only.
        let gain = {
            let plain = image::open(format!("{dir}/face_{face}_plain.png")).unwrap().to_rgb8();
            let painted = lines(&outlines["faces"][face.as_str()]);
            let on_lips = |x: f32, y: f32| {
                let t = (x - painted[0][0][0]) / (painted[0][painted[0].len() - 1][0] - painted[0][0][0]);
                (-0.05..=1.05).contains(&t) && y > at(&painted[0], t)[1] - LIP_MARGIN && y < at(&painted[3], t)[1] + LIP_MARGIN
            };
            let weigh = |img: &RgbImage| -> Rgb32FImage {
                ImageBuffer::from_fn(mw, mh, |px, py| {
                    let w = if on_lips((mx + px) as f32, (my + py) as f32) { 0.0 } else { 1.0 };
                    Rgb(img.get_pixel(mx + px, my + py).0.map(|c| c as f32 * w))
                })
            };
            let (tone_soft, plain_soft) = (imageops::blur(&weigh(&source), GAIN_BLUR), imageops::blur(&weigh(&plain), GAIN_BLUR));
            move |px: u32, py: u32| {
                let (a, b) = (tone_soft.get_pixel(px, py).0, plain_soft.get_pixel(px, py).0);
                [0, 1, 2].map(|k| a[k] / b[k].max(1e-3))
            }
        };
        let edge = (mw.min(mh) as f32 * 0.12).max(1.0);
        for py in 0..mh {
            for px in 0..mw {
                let d = [px, mw - 1 - px, py, mh - 1 - py].into_iter().min().unwrap() as f32;
                let t = (d / edge).clamp(0.0, 1.0);
                let t = t * t * (3.0 - 2.0 * t);
                let skin = if tint { [40.0, 80.0, 230.0] } else { nolips.get_pixel(mx + px, my + py).0.map(|c| c as f32) };
                let o = img.get_pixel_mut(mx + px, my + py);
                o.0 = [0, 1, 2].map(|k| (o.0[k] as f32 * (1.0 - t) + skin[k] * if tint { 1.0 } else { gain(px, py)[k] } * t).round().clamp(0.0, 255.0) as u8);
            }
        }
        let (top, bottom) = (mean[0].iter().map(|p| p[1]).fold(f32::MAX, f32::min), mean[3].iter().map(|p| p[1]).fold(f32::MIN, f32::max));
        // LIPBAKE_FADE is how many pixels the lips take to fade into the skin at the ridge and the border, centred on the outline
        let fade = std::env::var("LIPBAKE_FADE").ok().and_then(|f| f.parse::<f32>().ok()).unwrap_or(1.0).max(1.0);
        let reach = (fade / 2.0).ceil() as u32 + 2;
        let smooth = |d: f32| {
            let t = (d / fade + 0.5).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        for y in (top.floor() as u32 - reach)..=(bottom.ceil() as u32 + reach) {
            for x in (left.floor() as u32 - reach)..=(right.ceil() as u32 + reach) {
                let xf = x as f32 + 0.5;
                let t = ((xf - left) / (right - left)).clamp(0.0, 1.0);
                let ys = mean.each_ref().map(|l| at(l, t)[1]);
                let yf = y as f32 + 0.5;
                // a pixel's share of the lips: 1 inside, falling over `fade` pixels at the ridge, the border and the corners' ends
                // measured across the line, so a steep stretch near a corner fades as wide as a flat one
                let across = |l: &Line| {
                    let (a, b) = (at(l, t - 0.004), at(l, t + 0.004));
                    let slope = (b[1] - a[1]) / (b[0] - a[0]).abs().max(1e-3);
                    (1.0 + slope * slope).sqrt()
                };
                let cover = smooth((yf - ys[0]) / across(&mean[0]))
                    .min(smooth((ys[3] - yf) / across(&mean[3])))
                    .min(smooth(xf - left))
                    .min(smooth(right - xf));
                if cover <= 0.0 {
                    continue;
                }
                let band = if yf < ys[1] { 0 } else if yf < ys[2] { 1 } else { 2 };
                let share = ((yf - ys[band]) / (ys[band + 1] - ys[band]).max(1e-3)).clamp(0.0, 1.0);
                let colour = if tint {
                    [[40.0, 200.0, 40.0], [220.0, 40.0, 220.0], [230.0, 210.0, 40.0]][band]
                } else {
                    let sx = own_left + t * (own_right - own_left);
                    let (a, b) = (at(&own[band], t)[1], at(&own[band + 1], t)[1]);
                    sample(&source, sx, a + (b - a) * share)
                };
                let o = img.get_pixel_mut(x, y);
                o.0 = [0, 1, 2].map(|k| (o.0[k] as f32 * (1.0 - cover) + colour[k] * cover).round().clamp(0.0, 255.0) as u8);
            }
        }
        if let Some(mask) = &inner {
            paint_inside(&mut img, mask, &mean);
        }
        img.save(format!("{}/face_{new}_{tone}.png", std::env::var("LIPBAKE_OUT").unwrap_or_else(|_| dir.to_string()))).unwrap();
    }
}
