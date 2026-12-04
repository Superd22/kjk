//! The close-up of one fault, for David to say whether he reads it as broken too: the head in the fault's pose from the front, from
//! three quarters and from the side, centred on the fault, with its triangles in red and a red ring round its place.

use crate::geometry::{Tri, V3, area_normal, dot, norm, sub, unit};
use crate::{Base, Fault, Head, Part};
use image::{Rgb, RgbImage};

const SIZE: u32 = 420;
/// Half the width the close-up shows, in mm, unless `CLOSE_UP_HALF` gives another.
const HALF: f64 = 14.0;

fn half() -> f64 {
    std::env::var("CLOSE_UP_HALF").ok().and_then(|h| h.parse().ok()).unwrap_or(HALF)
}
const SKIN: [f64; 3] = [205.0, 170.0, 150.0];
const EYE: [f64; 3] = [235.0, 235.0, 230.0];
const LASH: [f64; 3] = [60.0, 40.0, 50.0];
const MARK: [f64; 3] = [230.0, 30.0, 30.0];
/// How far in front of the fault, toward the camera, the close-up still draws, in mm: what lies further out would hide it.
const NEAR: f64 = 6.0;

struct View {
    right: V3,
    up: V3,
    toward: V3,
}

/// A view from `yaw` degrees round the head from the front (+Y), the head's up being +Z.
fn view(yaw: f64) -> View {
    let (s, c) = yaw.to_radians().sin_cos();
    let toward = [s, c, 0.0];
    let up = [0.0, 0.0, 1.0];
    let right = [c, -s, 0.0];
    View { right, up, toward }
}

fn draw(img: &mut RgbImage, depth: &mut [f64], v: &View, centre: V3, t: &Tri, colour: [f64; 3]) {
    let px = |p: V3| {
        let d = sub(p, centre);
        let s = f64::from(SIZE) / (2.0 * half());
        [f64::from(SIZE) / 2.0 + dot(d, v.right) * s, f64::from(SIZE) / 2.0 - dot(d, v.up) * s, dot(d, v.toward)]
    };
    let q = t.map(px);
    if q.iter().any(|p| p[2] > NEAR) {
        return;
    }
    let n = unit(area_normal(t));
    let light = 0.35 + 0.65 * dot(n, v.toward).abs();
    let [a, b, c] = q;
    let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
    if den.abs() < 1e-12 {
        return;
    }
    let lo = |k: usize| q.iter().map(|p| p[k]).fold(f64::MAX, f64::min).floor().max(0.0) as u32;
    let hi = |k: usize| q.iter().map(|p| p[k]).fold(f64::MIN, f64::max).ceil().min(f64::from(SIZE - 1)) as i64;
    let (x1, y1) = (hi(0), hi(1));
    if x1 < 0 || y1 < 0 {
        return;
    }
    for y in lo(1)..=y1 as u32 {
        for x in lo(0)..=x1 as u32 {
            let (fx, fy) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
            let w0 = ((b[1] - c[1]) * (fx - c[0]) + (c[0] - b[0]) * (fy - c[1])) / den;
            let w1 = ((c[1] - a[1]) * (fx - c[0]) + (a[0] - c[0]) * (fy - c[1])) / den;
            let w2 = 1.0 - w0 - w1;
            if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                continue;
            }
            let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
            let k = (y * SIZE + x) as usize;
            if z > depth[k] {
                depth[k] = z;
                img.put_pixel(x, y, Rgb(colour.map(|c| (c * light).clamp(0.0, 255.0) as u8)));
            }
        }
    }
}

/// The three views of `fault` side by side.
pub fn close_up(base: &Base, head: &Head, fault: &Fault) -> RgbImage {
    let posed = &head.poses[fault.pose];
    let marked = |part: Part| -> std::collections::HashSet<u32> { fault.marks.iter().filter(|m| m.0 == part).flat_map(|m| m.1.iter().copied()).collect() };
    let (skin_marks, eye_marks) = (marked(Part::Skin), marked(Part::Eyes));
    let side = if fault.at[0] < 0.0 { 1.0 } else { -1.0 };
    let mut out = RgbImage::from_pixel(SIZE * 3, SIZE, Rgb([30, 30, 34]));
    for (k, yaw) in [0.0, 35.0 * side, 90.0 * side].into_iter().enumerate() {
        let v = view(yaw);
        let mut img = RgbImage::from_pixel(SIZE, SIZE, Rgb([30, 30, 34]));
        let mut depth = vec![f64::NEG_INFINITY; (SIZE * SIZE) as usize];
        for t in 0..base.skin.triangles.len() as u32 {
            let tri = base.skin.tri(t, &posed.skin);
            if norm(sub(tri[0], fault.at)) < 4.0 * half() {
                draw(&mut img, &mut depth, &v, fault.at, &tri, if skin_marks.contains(&t) { MARK } else { SKIN });
            }
        }
        for t in 0..base.eyes.triangles.len() as u32 {
            draw(&mut img, &mut depth, &v, fault.at, &base.eyes.tri(t, &posed.eyes), if eye_marks.contains(&t) { MARK } else { EYE });
        }
        if let Some((band, _, _)) = &head.built.lash
            && band.positions.len() == posed.lash.len()
        {
            for t in band.triangles.as_chunks::<3>().0 {
                draw(&mut img, &mut depth, &v, fault.at, &t.map(|i| posed.lash[i as usize]), LASH);
            }
        }
        // the red ring round the fault's place, 2.5 mm across
        let r = 1.25 * f64::from(SIZE) / (2.0 * half());
        for a in 0..720 {
            let a = f64::from(a).to_radians() / 2.0;
            for w in [0.0, 1.0] {
                let (x, y) = (f64::from(SIZE) / 2.0 + (r + w) * a.cos(), f64::from(SIZE) / 2.0 + (r + w) * a.sin());
                if x >= 0.0 && y >= 0.0 && x < f64::from(SIZE) && y < f64::from(SIZE) {
                    img.put_pixel(x as u32, y as u32, Rgb([255, 40, 40]));
                }
            }
        }
        image::imageops::overlay(&mut out, &img, i64::from(k as u32 * SIZE), 0);
    }
    out
}
