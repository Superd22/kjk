//! Flags the spots where a paint change makes the skin look sick, by comparing two painted textures of the same head texel by texel. This
//! is a tool for checking the skin texture sliders and never ships.
//!
//! A texel is flagged when the change, in CIELAB, is one of these:
//! - ashen: at least `ASHEN_L` L* lighter while losing at least `ASHEN_CHROMA` of its chroma, a grey or bluish pale patch;
//! - red: at least `RED_A` a* redder, a raw or sore patch;
//! - dark: at least `DARK_L` L* darker, a dirty or bruised patch;
//! - cold: at least `COLD` less red (a*) or less yellow (b*), a green or blue cast that skin never has.
//!
//! Red and cold count only where the skin is at least `SEEN_L` L* light before or after the change. Colour in a nearly black texel, such
//! as the inside of a nostril, cannot be seen.
//!
//! Single flagged texels are grain and count for nothing. A patch is a group of touching flagged texels of at least `PATCH_TEXELS`, which
//! is about 2 mm across on the face at 2,048 pixels.
//!
//! Usage: skin_texture_reading <live dir> <shots dir> <base variant> <variant> <out dir> <head> ...
//!
//! It reads `<shots dir>/<head>_<variant>_tex.png` for both variants, prints one line per head, and writes `<out dir>/<head>_<variant>_flags.png`,
//! the variant's texture with its flagged patches painted by kind: ashen white, red in red, dark in black and cold in blue.

use head_paint::pigment::linear_to_lab;
use head_paint::pixel_map::PixelMap;
use std::path::Path;

const ASHEN_L: f64 = 6.0;
const ASHEN_CHROMA: f64 = 0.15;
const RED_A: f64 = 8.0;
const DARK_L: f64 = 12.0;
const COLD: f64 = 5.0;
const SEEN_L: f64 = 20.0;
const PATCH_TEXELS: usize = 40;

fn lab(p: &[u8]) -> [f64; 3] {
    let lin = |c: u8| {
        let x = f64::from(c) / 255.0;
        if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
    };
    linear_to_lab([lin(p[0]), lin(p[1]), lin(p[2])])
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 7 {
        eprintln!("usage: skin_texture_reading <live dir> <shots dir> <base variant> <variant> <out dir> <head> ...");
        std::process::exit(2);
    }
    let live = Path::new(&a[1]);
    let read = |p: &Path| std::fs::read(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let uv: Vec<[f64; 2]> = read(&live.join("layout/uv.f64")).as_chunks::<8>().0.iter().map(|c| f64::from_le_bytes(*c)).collect::<Vec<_>>().chunks(2).map(|c| [c[0], c[1]]).collect();
    let tris: Vec<[u32; 3]> = read(&live.join("layout/tris.u32")).as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c)).collect::<Vec<_>>().chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
    let out = Path::new(&a[5]);
    std::fs::create_dir_all(out).expect("out dir");
    let mut map_cache: Option<(usize, Vec<bool>)> = None;
    println!("head      ashen%  red%   dark%  cold%  patches  largest");
    for head in &a[6..] {
        let load = |v: &str| image::open(Path::new(&a[2]).join(format!("{head}_{v}_tex.png"))).unwrap_or_else(|e| panic!("{head} {v}: {e}")).to_rgb8();
        let (base, var) = (load(&a[3]), load(&a[4]));
        let n = base.width() as usize;
        if map_cache.as_ref().is_none_or(|(m, _)| *m != n) {
            let mut covered = vec![false; n * n];
            for p in PixelMap::new(&uv, &tris, n).pixels {
                covered[p.y as usize * n + p.x as usize] = true;
            }
            map_cache = Some((n, covered));
        }
        let covered = &map_cache.as_ref().unwrap().1;
        let mut kind = vec![0u8; n * n];
        let mut counts = [0usize; 4];
        let total = covered.iter().filter(|&&c| c).count().max(1);
        for at in 0..n * n {
            if !covered[at] {
                continue;
            }
            let (x, y) = ((at % n) as u32, (at / n) as u32);
            let (b, v) = (lab(&base.get_pixel(x, y).0), lab(&var.get_pixel(x, y).0));
            let (cb, cv) = (b[1].hypot(b[2]), v[1].hypot(v[2]));
            let k = if v[0] - b[0] >= ASHEN_L && cv <= (1.0 - ASHEN_CHROMA) * cb {
                1
            } else if v[1] - b[1] >= RED_A && b[0].max(v[0]) >= SEEN_L {
                2
            } else if b[0] - v[0] >= DARK_L {
                3
            } else if (b[1] - v[1] >= COLD || b[2] - v[2] >= COLD) && b[0].max(v[0]) >= SEEN_L {
                4
            } else {
                0
            };
            if k > 0 {
                kind[at] = k;
                counts[k as usize - 1] += 1;
            }
        }
        // Patches: groups of touching flagged texels.
        let mut seen = vec![false; n * n];
        let mut patches = 0;
        let mut largest = 0;
        let mut marked = var.clone();
        for start in 0..n * n {
            if kind[start] == 0 || seen[start] {
                continue;
            }
            let mut stack = vec![start];
            let mut group = Vec::new();
            seen[start] = true;
            while let Some(at) = stack.pop() {
                group.push(at);
                let (x, y) = (at % n, at / n);
                for (dx, dy) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
                    let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                    if nx < 0 || ny < 0 || nx >= n as i64 || ny >= n as i64 {
                        continue;
                    }
                    let j = ny as usize * n + nx as usize;
                    if kind[j] != 0 && !seen[j] {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
            if group.len() >= PATCH_TEXELS {
                patches += 1;
                largest = largest.max(group.len());
                for at in group {
                    let mark = [[255, 255, 255], [255, 0, 0], [0, 0, 0], [0, 80, 255]][kind[at] as usize - 1];
                    marked.put_pixel((at % n) as u32, (at / n) as u32, image::Rgb(mark));
                }
            }
        }
        let pc = |c: usize| 100.0 * c as f64 / total as f64;
        println!("{head:<9} {:6.2} {:6.2} {:6.2} {:6.2} {patches:8} {largest:8}", pc(counts[0]), pc(counts[1]), pc(counts[2]), pc(counts[3]));
        marked.save(out.join(format!("{head}_{}_flags.png", a[4]))).expect("flags png");
    }
}
