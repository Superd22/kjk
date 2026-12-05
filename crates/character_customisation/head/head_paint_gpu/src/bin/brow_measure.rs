//! Readings of the brows in skin pictures of the paint's layout, such as KOTOR's texture carried into the layout and kjk's painted skin.
//! Each picture is read in two boxes, one round each brow, and all of it is in the texture, so the light of the game plays no part.
//!
//! The brow is where the skin is on average at least 6 L* darker than the skin round it, both blurred: the brow over 6 texels, the skin
//! round it over 40 texels, leaving out the dark texels themselves. In that area the readings are:
//!
//! - **Bare skin**: the share of texels within 6 L* of the skin round them.
//! - **Hair**: the share of texels at least 20 L* darker than the skin round them.
//! - **Tint between the hairs**: how much darker than the skin round it the lightest tenth of the brow's texels are, in L*. Skin drawn
//!   bare between the hairs gives about 0. A soft tint under the hairs gives more.
//! - **Hair spread**: the standard deviations of L* and of a* and b* over the hair texels, so how much the hairs differ in darkness and
//!   in colour.
//! - **Fine contrast**: the standard deviation of L* less its 2-texel blur, over the brow, so how strongly single hairs stand out from
//!   what is next to them.
//! - **Skin** and **lit**: the mean L* of the skin round the brow, and the share of the brow's texels at least 3 L* lighter than it, as
//!   light catches a hair.
//! - **Hair colour**: the mean L*, a* and b* of the hair texels.
//! - **Along a hair**: the mean change of L* between hair texels two texels apart along the brow, against two texels across it.
//!
//! With `--shape` it reads the brow's shape instead, in texels of a 2048 picture. Each column's darkness is the skin round it less the
//! picture blurred over 2 texels, averaged over the 17 columns round it. Walking down a column from the forehead, the brow is the
//! first stretch of rows at least 4 L* darker than the skin that reaches 8 L*, so the lid's lines under it are left out. A stretch
//! that starts at the box's top is the scalp's hair, and is skipped. Texels within 8 texels of a hole are left out, as the hole's
//! edge is dark. Its middle
//! is the mean of its rows weighted by their darkness, and its thickness is its total darkness over its darkness at the darkest point,
//! smoothed over 7 rows, so that skin between the hairs does not cut the brow short. The brow is the longest run of columns that hold one, allowing gaps
//! of 6 columns. The readings, the mean of both brows:
//!
//! - **inner** and **outer**: how far the brow's inner and outer ends are from the middle of the picture, in columns.
//! - **mid**: the middle of the brow's rows at 10%, 30%, 50%, 70% and 90% of the way from its inner end to its outer end.
//! - **thick**: the brow's thickness at the same five places.
//! - **span**: the number of the brow's stretch of rows at the same five places, so how far its faint edges reach.
//! - **up** and **down**: how many rows the brow's upper and lower edges take to go from a quarter to three quarters of its darkest
//!   point, smoothed over 7 rows, over its middle 80%. A groomed brow has crisp edges and small numbers.
//! - **peak**: where the brow's middle is highest, as a share of the way from its inner end.
//! - **dark**: the mean darkness of the brow's stretch of rows over its middle 80%, in L*, and **chroma**, the mean colour strength of its texels
//!   at least 20 L* darker than the skin.
//!
//! With `--draw <dir>` it also writes `<dir>/<name>.png`, the brows with the shape readings' upper and lower edges in green.
//!
//! With `--left` it reads only the brow on the picture's left, for a picture whose other brow is hidden by a hole or a marking.
//!
//! Usage: `brow_measure [--shape] [--left] [--draw <dir>] <name=picture>...`. Grey texels (KOTOR's holes) are left out.

fn lab(p: [u8; 3]) -> [f64; 3] {
    let lin = |c: u8| {
        let c = c as f64 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    let [r, g, b] = p.map(lin);
    let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
    let f = |t: f64| {
        if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 }
    };
    [116.0 * f(y) - 16.0, 500.0 * (f(x) - f(y)), 200.0 * (f(y) - f(z))]
}

/// A box blur of `v` over `r` texels, counting only texels where `keep` holds.
fn blur(v: &[f64], keep: &[bool], w: usize, h: usize, r: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; w * h];
    let (mut sum, mut n) = (vec![0.0; (w + 1) * (h + 1)], vec![0.0; (w + 1) * (h + 1)]);
    for y in 0..h {
        for x in 0..w {
            let (a, c) = if keep[y * w + x] { (v[y * w + x], 1.0) } else { (0.0, 0.0) };
            let k = (y + 1) * (w + 1) + x + 1;
            sum[k] = a + sum[k - 1] + sum[k - w - 1] - sum[k - w - 2];
            n[k] = c + n[k - 1] + n[k - w - 1] - n[k - w - 2];
        }
    }
    for y in 0..h {
        for x in 0..w {
            let (x0, x1, y0, y1) = (x.saturating_sub(r), (x + r + 1).min(w), y.saturating_sub(r), (y + r + 1).min(h));
            let at = |t: &Vec<f64>| t[y1 * (w + 1) + x1] - t[y0 * (w + 1) + x1] - t[y1 * (w + 1) + x0] + t[y0 * (w + 1) + x0];
            let c = at(&n);
            if c > 0.0 {
                out[y * w + x] = at(&sum) / c;
            }
        }
    }
    out
}

fn sd(v: &[f64]) -> f64 {
    let m = v.iter().sum::<f64>() / v.len().max(1) as f64;
    (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / v.len().max(1) as f64).sqrt()
}

/// The shape readings of one brow in its box (see `--shape`), with `inward` true when the brow's inner end is at the box's right.
fn shape(l: &[[f64; 3]], skin: &[f64], fine_ref: &[f64], w: usize, h: usize, inward: bool, marks: &mut Vec<(usize, usize)>) -> Option<[f64; 23]> {
    let dark_at = |x: usize, y: usize| {
        let k = y * w + x;
        (!skin[k].is_nan() && !fine_ref[k].is_nan()).then(|| (skin[k] - fine_ref[k]).max(0.0))
    };
    let cols: Vec<Vec<Option<f64>>> = (0..w).map(|x| (0..h).map(|y| dark_at(x, y)).collect()).collect();
    let column = |x: usize| -> Vec<f64> {
        let (a, b) = (x.saturating_sub(8), (x + 9).min(w));
        (0..h)
            .map(|y| {
                let v: Vec<f64> = (a..b).filter_map(|c| cols[c][y]).collect();
                if v.len() * 2 < b - a { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 }
            })
            .collect()
    };
    let bands: Vec<Option<(f64, f64, f64, f64, f64, f64)>> = (0..w)
        .map(|x| {
            let c = column(x);
            let mut from = 0;
            let (a, b) = loop {
                let first = from + c[from..].iter().position(|&d| d >= 8.0)?;
                let (mut a, mut b) = (first, first);
                while a > 0 && c[a - 1] >= 4.0 {
                    a -= 1;
                }
                while b + 1 < h && c[b + 1] >= 4.0 {
                    b += 1;
                }
                if a > 0 {
                    break (a, b);
                }
                from = b + 1;
                if from >= h {
                    return None;
                }
            };
            let smooth = |y: usize| (y.saturating_sub(3)..(y + 4).min(h)).map(|r| c[r]).sum::<f64>() / ((y + 4).min(h) - y.saturating_sub(3)) as f64;
            let max = (a..=b).map(smooth).fold(0.0, f64::max);
            let sum = c[a..=b].iter().sum::<f64>();
            let mid = (a..=b).map(|y| y as f64 * c[y]).sum::<f64>() / sum;
            let up = (a..=b).find(|&y| smooth(y) >= 0.75 * max).unwrap_or(a) as f64 - (a..=b).find(|&y| smooth(y) >= 0.25 * max).unwrap_or(a) as f64;
            let down =
                (a..=b).rev().find(|&y| smooth(y) >= 0.25 * max).unwrap_or(b) as f64 - (a..=b).rev().find(|&y| smooth(y) >= 0.75 * max).unwrap_or(b) as f64;
            Some((mid, sum / max, sum / (b - a + 1) as f64, (b - a + 1) as f64, up, down))
        })
        .collect();
    let (mut best, mut run, mut gap) = ((0, 0), None::<usize>, 0);
    for x in 0..w {
        if bands[x].is_some() {
            let s = *run.get_or_insert(x);
            gap = 0;
            if x - s > best.1 - best.0 {
                best = (s, x);
            }
        } else if run.is_some() {
            gap += 1;
            if gap > 6 {
                run = None;
            }
        }
    }
    let (a, b) = best;
    if b - a < 40 {
        return None;
    }
    for x in a..=b {
        if let Some((m, t, ..)) = bands[x] {
            marks.push((x, (m - t / 2.0).max(0.0) as usize));
            marks.push((x, ((m + t / 2.0) as usize).min(h - 1)));
        }
    }
    let at = |t: f64| {
        if inward { b as f64 - t * (b - a) as f64 } else { a as f64 + t * (b - a) as f64 }
    };
    let near = |t: f64| -> (f64, f64, f64) {
        let x = at(t).round() as usize;
        let found: Vec<(f64, f64, f64, f64, f64, f64)> = (x.saturating_sub(6)..(x + 7).min(w)).filter_map(|c| bands[c]).collect();
        let n = found.len().max(1) as f64;
        (found.iter().map(|f| f.0).sum::<f64>() / n, found.iter().map(|f| f.1).sum::<f64>() / n, found.iter().map(|f| f.3).sum::<f64>() / n)
    };
    let places = [0.1, 0.3, 0.5, 0.7, 0.9];
    let mids = places.map(|t| near(t).0);
    let thicks = places.map(|t| near(t).1);
    let spans = places.map(|t| near(t).2);
    let peak =
        (0..=50).map(|k| k as f64 / 50.0).filter(|&t| bands[at(t).round() as usize].is_some()).min_by(|&p, &q| near(p).0.total_cmp(&near(q).0)).unwrap_or(0.5);
    let inner = (0..=40).map(|k| 0.1 + k as f64 * 0.02).filter_map(|t| bands[at(t).round() as usize]).map(|f| f.2).collect::<Vec<_>>();
    let dark = inner.iter().sum::<f64>() / inner.len().max(1) as f64;
    let body: Vec<(f64, f64, f64, f64, f64, f64)> = (0..=40).map(|k| 0.1 + k as f64 * 0.02).filter_map(|t| bands[at(t).round() as usize]).collect();
    let edges = [body.iter().map(|f| f.4).sum::<f64>(), body.iter().map(|f| f.5).sum::<f64>()].map(|e| e / body.len().max(1) as f64);
    let mut chroma = (0.0f64, 0.0f64);
    for x in a..=b {
        if let Some((m, t, ..)) = bands[x] {
            for y in ((m - t / 2.0).max(0.0) as usize)..((m + t / 2.0) as usize).min(h) {
                let k = y * w + x;
                if !skin[k].is_nan() && skin[k] - l[k][0] >= 20.0 {
                    chroma = (chroma.0 + l[k][1].hypot(l[k][2]), chroma.1 + 1.0);
                }
            }
        }
    }
    let (inner_x, outer_x) = if inward { (b, a) } else { (a, b) };
    Some([
        inner_x as f64,
        outer_x as f64,
        mids[0],
        mids[1],
        mids[2],
        mids[3],
        mids[4],
        thicks[0],
        thicks[1],
        thicks[2],
        thicks[3],
        thicks[4],
        peak,
        dark,
        chroma.0 / chroma.1.max(1.0),
        0.0,
        spans[0],
        spans[1],
        spans[2],
        spans[3],
        spans[4],
        edges[0],
        edges[1],
    ])
}

fn main() {
    let shape_only = std::env::args().any(|a| a == "--shape");
    let draw = std::env::args().skip_while(|a| a != "--draw").nth(1);
    let boxes: &[(usize, usize)] = if std::env::args().any(|a| a == "--left") { &[(320, 470)] } else { &[(320, 470), (1168, 470)] };
    if shape_only {
        println!(
            "{:<14} {:>6} {:>6} {:>31} {:>31} {:>5} {:>5} {:>6} {:>31} {:>5} {:>5}",
            "picture", "inner", "outer", "mid (10 30 50 70 90%)", "thick (10 30 50 70 90%)", "peak", "dark", "chroma", "span (10 30 50 70 90%)", "up", "down"
        );
    } else {
        println!(
            "{:<14} {:>7} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>7} {:>6} {:>6} {:>6} {:>5} {:>5}",
            "picture", "texels", "bare", "hair", "tint", "sdL", "sda", "sdb", "fine", "along", "across", "skin", "lit", "hairL", "a", "b"
        );
    }
    for arg in std::env::args().skip(1).filter(|a| a.contains('=')) {
        let (name, path) = arg.split_once('=').expect("name=picture");
        let im = image::open(path).expect("a picture").to_rgb8();
        let im = image::imageops::resize(&im, 2048, 2048, image::imageops::FilterType::Triangle);
        let mut rows = Vec::new();
        let mut shapes = Vec::new();
        let mut drawn = im.clone();
        for &(x0, y0) in boxes {
            let (w, h) = (560usize, 230usize);
            let px: Vec<[u8; 3]> = (0..w * h).map(|k| im.get_pixel((x0 + k % w) as u32, (y0 + k / w) as u32).0).collect();
            let l: Vec<[f64; 3]> = px.iter().map(|&p| lab(p)).collect();
            let grey: Vec<bool> = px.iter().map(|p| (p[0] as i32 - p[1] as i32).abs() < 5 && (p[1] as i32 - p[2] as i32).abs() < 5 && p[0] > 90).collect();
            let ll: Vec<f64> = l.iter().map(|c| c[0]).collect();
            let all: Vec<bool> = grey.iter().map(|g| !g).collect();
            let first = blur(&ll, &all, w, h, 40);
            let light: Vec<bool> = (0..w * h).map(|k| all[k] && ll[k] > first[k] - 4.0).collect();
            let skin = blur(&ll, &light, w, h, 40);
            let near = blur(&ll, &all, w, h, 6);
            let fine_ref = blur(&ll, &all, w, h, 2);
            if shape_only {
                let mut marks = Vec::new();
                let holes: Vec<f64> = grey.iter().map(|&g| if g { 1.0 } else { 0.0 }).collect();
                let near_hole = blur(&holes, &vec![true; w * h], w, h, 8);
                let away: Vec<f64> = fine_ref.iter().zip(&near_hole).map(|(&f, &n)| if n > 0.0 { f64::NAN } else { f }).collect();
                let found = shape(&l, &skin, &away, w, h, x0 < 1024, &mut marks);
                if draw.is_some() {
                    for (x, y) in marks {
                        drawn.put_pixel((x0 + x) as u32, (y0 + y) as u32, image::Rgb([0, 255, 0]));
                    }
                }
                if let Some(mut s) = found {
                    s[0] = (1024.0 - (x0 as f64 + s[0])).abs();
                    s[1] = (1024.0 - (x0 as f64 + s[1])).abs();
                    for v in &mut s[2..7] {
                        *v += y0 as f64;
                    }
                    shapes.push(s);
                }
                continue;
            }
            let brow: Vec<bool> = (0..w * h).map(|k| all[k] && skin[k] - near[k] > 6.0 && !skin[k].is_nan()).collect();
            let idx: Vec<usize> = (0..w * h).filter(|&k| brow[k]).collect();
            let drop: Vec<f64> = idx.iter().map(|&k| skin[k] - ll[k]).collect();
            let bare = drop.iter().filter(|&&d| d < 6.0).count() as f64 / idx.len().max(1) as f64;
            let hair_k: Vec<usize> = idx.iter().copied().filter(|&k| skin[k] - ll[k] >= 20.0).collect();
            let hair = hair_k.len() as f64 / idx.len().max(1) as f64;
            let mut sorted = drop.clone();
            sorted.sort_by(f64::total_cmp);
            let tint = sorted.get(sorted.len() / 10).copied().unwrap_or(0.0);
            let sdl = sd(&hair_k.iter().map(|&k| ll[k]).collect::<Vec<_>>());
            let sda = sd(&hair_k.iter().map(|&k| l[k][1]).collect::<Vec<_>>());
            let sdb = sd(&hair_k.iter().map(|&k| l[k][2]).collect::<Vec<_>>());
            let fine = sd(&idx.iter().filter(|&&k| !fine_ref[k].is_nan()).map(|&k| ll[k] - fine_ref[k]).collect::<Vec<_>>());
            let step = |dx: isize, dy: isize| {
                let d: Vec<f64> = hair_k
                    .iter()
                    .filter_map(|&k| {
                        let (x, y) = ((k % w) as isize + dx, (k / w) as isize + dy);
                        (x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h && brow[y as usize * w + x as usize]).then(|| (ll[k] - ll[y as usize * w + x as usize]).abs())
                    })
                    .collect();
                d.iter().sum::<f64>() / d.len().max(1) as f64
            };
            let skin_l = idx.iter().map(|&k| skin[k]).sum::<f64>() / idx.len().max(1) as f64;
            let lit = drop.iter().filter(|&&d| d < -3.0).count() as f64 / idx.len().max(1) as f64;
            let mean = |c: usize| hair_k.iter().map(|&k| l[k][c]).sum::<f64>() / hair_k.len().max(1) as f64;
            rows.push([idx.len() as f64, bare, hair, tint, sdl, sda, sdb, fine, step(2, 0), step(0, 2), skin_l, lit, mean(0), mean(1), mean(2)]);
        }
        if let Some(dir) = &draw {
            image::imageops::crop_imm(&drawn, 300, 440, 1448, 300).to_image().save(format!("{dir}/{name}.png")).expect("the drawn picture");
        }
        if shape_only {
            let m: Vec<f64> = (0..23).map(|c| shapes.iter().map(|r| r[c]).sum::<f64>() / shapes.len().max(1) as f64).collect();
            let five = |a: usize| (a..a + 5).map(|k| format!("{:>6.1}", m[k])).collect::<String>();
            println!(
                "{:<14} {:>6.0} {:>6.0} {} {} {:>5.2} {:>5.1} {:>6.1} {} {:>5.1} {:>5.1}",
                name,
                m[0],
                m[1],
                five(2),
                five(7),
                m[12],
                m[13],
                m[14],
                five(16),
                m[21],
                m[22]
            );
            continue;
        }
        let m: Vec<f64> = (0..15).map(|c| rows.iter().map(|r| r[c]).sum::<f64>() / rows.len() as f64).collect();
        println!(
            "{:<14} {:>7.0} {:>6.2} {:>6.2} {:>6.1} {:>6.1} {:>6.1} {:>6.1} {:>6.2} {:>6.1} {:>7.1} {:>6.1} {:>6.2} {:>6.1} {:>5.1} {:>5.1}",
            name, m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8], m[9], m[10], m[11], m[12], m[13], m[14]
        );
    }
}
