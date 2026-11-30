//! Reading 146, KOTOR's upper lid pieces (step 0 of the lid piece work). On each of KOTOR's heads it measures both lid pieces,
//! `eyellid` and `eyerlid`, at rest and closed, as `lids_common` describes: the outline from the front, from above and from the side, the
//! area from the front, how far the piece stands in front of the opening and of the skin, how far it hangs over the white, how thick it
//! is from the front, and how much of the white still shows when it is closed. A piece is closed by turning it `CLIP_TURN_DEG` about its
//! own pivot (the lid node of the head's model) and the model's X axis, as the body clips turn it.
//!
//! It also gives the readings' noise: each head's left piece against its own right piece (mirrored), and whether each head's right piece
//! is nearest to its own left piece among every head's left pieces.
//!
//! Usage: `r146_kotor_lids <out dir>`. It writes `kotor_lids.json` (each head's numbers per eye) and `sheet_<n>.png` (each head's left
//! piece in red against its right in blue, grey where both: front open, front closed, from above and from the side). Env `HEADS`.

#[path = "lids_common/mod.rs"]
mod common;

use common::*;
use serde_json::{Value, json};
use std::path::PathBuf;

const ROWS_PER_SHEET: usize = 10;
const TILE: u32 = 200;

fn par_map<T: Send>(n: usize, job: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let slots: Vec<std::sync::Mutex<Option<T>>> = (0..n).map(|_| std::sync::Mutex::new(None)).collect();
    let threads = std::thread::available_parallelism().map_or(4, |c| c.get()).min(n.max(1));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= n {
                        break;
                    }
                    *slots[i].lock().unwrap() = Some(job(i));
                }
            });
        }
    });
    slots.into_iter().map(|m| m.into_inner().unwrap().unwrap()).collect()
}

fn eye_json(e: &KotorEye, m: &Measured) -> Value {
    json!({
        "pivot_off_mm": e.pivot_off_mm, "own_pivot": e.own_pivot, "pivot": e.pivot,
        "white_area": m.white_area, "white_w": m.rest.white_w, "white_h": m.rest.white_h,
        "front_area_open": m.open.front.area(), "front_area_closed": m.closed.front.area(),
        "top_area_open": m.open.top.area(), "side_area_open": m.open.side.area(),
        "top_area_closed": m.closed.top.area(), "side_area_closed": m.closed.side.area(),
        "cover_open": 1.0 - m.open.white_left, "cover_closed": 1.0 - m.closed.white_left,
        "ahead_of_white": m.rest.ahead_of_white, "ahead_of_white_max": m.rest.ahead_of_white_max,
        "ahead_of_skin": m.rest.ahead_of_skin, "inside": m.rest.inside, "hang": m.rest.hang, "depth": m.rest.depth,
    })
}

fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("usage: r146_kotor_lids <out dir>"));
    std::fs::create_dir_all(&out).unwrap();
    let kotor = Kotor::load();
    let heads = kotor.heads();
    let results = par_map(heads.len(), |i| {
        let h = &heads[i];
        let eyes = kotor.eyes(h);
        let ms = eyes.each_ref().map(|e| measure(&e.skin, &e.ball, &e.lid, &e.lid_closed));
        (eyes, ms)
    });
    let mut all = serde_json::Map::new();
    println!(
        "{:22} {:>5} {:>5} | {:>6} {:>6} {:>5} {:>5} | {:>5} {:>5} {:>5} {:>5} {:>5} | {:>5} {:>5} {:>5} | {:>5} {:>5}",
        "head", "pivL", "pivR", "frontO", "frontC", "covO", "covC", "aWh", "aSk", "insd", "hang", "dpth", "LRfr", "LRtop", "LRsd", "LRbF", "LRbT"
    );
    let mut lr = Vec::new();
    for (h, (eyes, ms)) in heads.iter().zip(&results) {
        let f = compare(&ms[0].open.front, &ms[1].open.front);
        let t = compare(&ms[0].open.top, &ms[1].open.top);
        let s = compare(&ms[0].open.side, &ms[1].open.side);
        let fc = compare(&ms[0].closed.front, &ms[1].closed.front);
        lr.push((h.clone(), f, t, s, fc));
        let mean = |g: &dyn Fn(&Measured) -> f64| 0.5 * (g(&ms[0]) + g(&ms[1]));
        println!(
            "{:22} {:5.1}{} {:5.1}{} | {:6.1} {:6.1} {:5.2} {:5.2} | {:5.2} {:5.2} {:5.2} {:5.2} {:5.2} | {:5.2} {:5.2} {:5.2} | {:5.2} {:5.2}",
            h,
            eyes[0].pivot_off_mm,
            if eyes[0].own_pivot { ' ' } else { '*' },
            eyes[1].pivot_off_mm,
            if eyes[1].own_pivot { ' ' } else { '*' },
            mean(&|m| m.open.front.area()),
            mean(&|m| m.closed.front.area()),
            mean(&|m| 1.0 - m.open.white_left),
            mean(&|m| 1.0 - m.closed.white_left),
            mean(&|m| m.rest.ahead_of_white),
            mean(&|m| m.rest.ahead_of_skin),
            mean(&|m| m.rest.inside),
            mean(&|m| m.rest.hang),
            mean(&|m| m.rest.depth),
            f.iou,
            t.iou,
            s.iou,
            f.band_mm,
            t.band_mm,
        );
        all.insert(
            h.clone(),
            json!({
                "left": eye_json(&eyes[0], &ms[0]), "right": eye_json(&eyes[1], &ms[1]),
                "left_vs_right": {
                    "front_open": {"iou": f.iou, "band_mm": f.band_mm}, "top_open": {"iou": t.iou, "band_mm": t.band_mm},
                    "side_open": {"iou": s.iou, "band_mm": s.band_mm}, "front_closed": {"iou": fc.iou, "band_mm": fc.band_mm},
                },
            }),
        );
    }
    // the noise: left against right on the same head, and right against every head's left
    let med = |v: Vec<f64>| {
        let mut v = v;
        median(&mut v)
    };
    let pairs: Vec<(usize, usize)> = (0..heads.len()).flat_map(|a| (0..heads.len()).map(move |b| (a, b))).collect();
    let cross = par_map(pairs.len(), |k| {
        let (a, b) = pairs[k];
        let (ma, mb) = (&results[a].1[1], &results[b].1[0]);
        (compare(&ma.open.front, &mb.open.front), compare(&ma.open.top, &mb.open.top), compare(&ma.open.side, &mb.open.side))
    });
    let mut own_nearest = [0usize; 3];
    let mut other = [Vec::new(), Vec::new(), Vec::new()];
    for a in 0..heads.len() {
        for (v, own) in own_nearest.iter_mut().enumerate() {
            let band = |b: usize| {
                let c = &cross[a * heads.len() + b];
                [c.0, c.1, c.2][v].band_mm
            };
            let best = (0..heads.len()).min_by(|&x, &y| band(x).total_cmp(&band(y))).unwrap();
            if best == a {
                *own += 1;
            }
            for b in 0..heads.len() {
                if b != a {
                    other[v].push(band(b));
                }
            }
        }
    }
    let names = ["front", "top", "side"];
    let mut noise = serde_json::Map::new();
    for v in 0..3 {
        let same = med(lr.iter().map(|x| [x.1, x.2, x.3][v].band_mm).collect());
        let diff = med(other[v].clone());
        println!(
            "{:6} band: same head left/right median {:.2} mm, different heads median {:.2} mm ({:.1} times); own left nearest for {} of {}",
            names[v],
            same,
            diff,
            diff / same,
            own_nearest[v],
            heads.len()
        );
        noise.insert(names[v].into(), json!({"same_head_band_mm": same, "other_heads_band_mm": diff, "own_nearest": own_nearest[v]}));
    }
    write_json(&out.join("kotor_lids.json"), &json!({"heads": all, "noise": noise}));
    // the sheets: each head's left piece (red) against its right (blue)
    for (s, chunk) in heads.chunks(ROWS_PER_SHEET).enumerate() {
        let mut sheet = image::RgbImage::from_pixel(4 * TILE + 180, chunk.len() as u32 * TILE, image::Rgb([255, 255, 255]));
        for (r, h) in chunk.iter().enumerate() {
            let i = heads.iter().position(|x| x == h).unwrap();
            let ms = &results[i].1;
            let tiles = [
                picture(&ms[0].open.front, &ms[1].open.front, [0.0, 4.0], 15.0, TILE),
                picture(&ms[0].closed.front, &ms[1].closed.front, [0.0, 0.0], 15.0, TILE),
                picture(&ms[0].open.top, &ms[1].open.top, [0.0, 10.0], 15.0, TILE),
                picture(&ms[0].open.side, &ms[1].open.side, [10.0, 4.0], 15.0, TILE),
            ];
            for (c, t) in tiles.iter().enumerate() {
                image::imageops::overlay(&mut sheet, t, 180 + c as i64 * TILE as i64, r as i64 * TILE as i64);
            }
            draw_text(&mut sheet, h, 4, r as u32 * TILE + TILE / 2);
        }
        sheet.save(out.join(format!("sheet_{s}.png"))).unwrap();
    }
}

/// A very small 3 by 5 pixel font, scaled by 2, for the heads' names.
fn draw_text(img: &mut image::RgbImage, text: &str, x: u32, y: u32) {
    const GLYPHS: &str = "abcdefghijklmnopqrstuvwxyz0123456789_";
    const BITS: [u16; 37] = [
        0x2bed, 0x6bae, 0x3923, 0x6b6e, 0x79a7, 0x79a4, 0x396b, 0x5bed, 0x7497, 0x126a, 0x5ad5, 0x4927, 0x5fed, 0x6b6d, 0x2b6a, 0x6ba4,
        0x2b79, 0x6bad, 0x388e, 0x7492, 0x5b6f, 0x5b52, 0x5bfd, 0x52a5, 0x5a92, 0x72a7, 0x2b6a, 0x2c97, 0x62a7, 0x620e, 0x5bc9, 0x798e,
        0x39ea, 0x7292, 0x2aaa, 0x2bc8, 0x0007,
    ];
    let mut cx = x;
    for ch in text.chars() {
        if let Some(g) = GLYPHS.find(ch.to_ascii_lowercase()) {
            let bits = BITS[g];
            for row in 0..5u32 {
                for col in 0..3u32 {
                    if bits >> (14 - (row * 3 + col)) & 1 == 1 {
                        for dy in 0..2 {
                            for dx in 0..2 {
                                let (px, py) = (cx + col * 2 + dx, y + row * 2 + dy);
                                if px < img.width() && py < img.height() {
                                    img.put_pixel(px, py, image::Rgb([0, 0, 0]));
                                }
                            }
                        }
                    }
                }
            }
        }
        cx += 8;
    }
}
