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
//! Usage: `brow_measure <name=picture>...`. Grey texels (KOTOR's holes) are left out.

fn lab(p: [u8; 3]) -> [f64; 3] {
    let lin = |c: u8| {
        let c = c as f64 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    let [r, g, b] = p.map(lin);
    let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
    let f = |t: f64| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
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

fn main() {
    println!("{:<14} {:>7} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>7} {:>6} {:>6} {:>6} {:>5} {:>5}", "picture", "texels", "bare", "hair", "tint", "sdL", "sda", "sdb", "fine", "along", "across", "skin", "lit", "hairL", "a", "b");
    for arg in std::env::args().skip(1) {
        let (name, path) = arg.split_once('=').expect("name=picture");
        let im = image::open(path).expect("a picture").to_rgb8();
        let im = image::imageops::resize(&im, 2048, 2048, image::imageops::FilterType::Triangle);
        let mut rows = Vec::new();
        for (x0, y0) in [(320usize, 470usize), (1168, 470)] {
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
        let m: Vec<f64> = (0..15).map(|c| rows.iter().map(|r| r[c]).sum::<f64>() / rows.len() as f64).collect();
        println!("{:<14} {:>7.0} {:>6.2} {:>6.2} {:>6.1} {:>6.1} {:>6.1} {:>6.1} {:>6.2} {:>6.1} {:>7.1} {:>6.1} {:>6.2} {:>6.1} {:>5.1} {:>5.1}", name, m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8], m[9], m[10], m[11], m[12], m[13], m[14]);
    }
}
