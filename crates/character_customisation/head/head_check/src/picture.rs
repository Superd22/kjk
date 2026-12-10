//! The pictures of one fault, for David to say whether he reads it as broken too. The first shows the whole face from the front at a
//! normal distance, with a red ring round the fault. The next three show the fault close up from the front, from three quarters and
//! from the side, with its triangles in red and a red ring round its place. The skin is smoothly shaded, as the game shades it.
//!
//! A whole head's picture (`whole_head`) shows a broken head from the front, from three quarters and from the side with the eyes open,
//! plainly on the top row and with the skin of every fault, in any pose, tinted red on the bottom row.

use crate::geometry::{Tri, V3, add, area_normal, dot, norm, scale, sub, unit};
use crate::{Base, Fault, Head, Part};
use image::{Rgb, RgbImage};

const SIZE: u32 = 420;
/// Half the width the close-ups show, in mm, unless `CLOSE_UP_HALF` gives another, and half the width the whole face shows.
const HALF: f64 = 25.0;
const FACE_HALF: f64 = 120.0;
const SKIN: [f64; 3] = [205.0, 170.0, 150.0];
const EYE: [f64; 3] = [235.0, 235.0, 230.0];
const LASH: [f64; 3] = [60.0, 40.0, 50.0];
const MARK: [f64; 3] = [230.0, 30.0, 30.0];
const BACKGROUND: Rgb<u8> = Rgb([70, 74, 82]);
fn half() -> f64 {
    std::env::var("CLOSE_UP_HALF").ok().and_then(|h| h.parse().ok()).unwrap_or(HALF)
}

struct View {
    right: V3,
    up: V3,
    toward: V3,
    centre: V3,
    half: f64,
    near: f64,
}

impl View {
    /// A view from `yaw` degrees round the head from the front (+Y), the head's up being +Z.
    fn new(yaw: f64, centre: V3, half: f64, near: f64) -> View {
        let (s, c) = yaw.to_radians().sin_cos();
        View { right: [c, -s, 0.0], up: [0.0, 0.0, 1.0], toward: [s, c, 0.0], centre, half, near }
    }

    fn pixel(&self, p: V3) -> V3 {
        let d = sub(p, self.centre);
        let s = f64::from(SIZE) / (2.0 * self.half);
        [f64::from(SIZE) / 2.0 + dot(d, self.right) * s, f64::from(SIZE) / 2.0 - dot(d, self.up) * s, dot(d, self.toward)]
    }

    /// The light: from in front, a little above and to the left of the camera.
    fn light(&self) -> V3 {
        unit(add(add(self.toward, scale(self.up, 0.6)), scale(self.right, -0.4)))
    }
}

/// Triangle `t` drawn in `colour`, shaded by the normals at its corners.
fn draw(img: &mut RgbImage, depth: &mut [f64], v: &View, t: &Tri, normals: [V3; 3], colour: [f64; 3]) {
    let q = t.map(|p| v.pixel(p));
    if q.iter().any(|p| p[2] > v.near) {
        return;
    }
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
    let light = v.light();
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
                let n = unit(add(add(scale(normals[0], w0), scale(normals[1], w1)), scale(normals[2], w2)));
                let n = if dot(n, v.toward) < 0.0 { scale(n, -1.0) } else { n };
                let shade = 0.3 + 0.7 * dot(n, light).max(0.0);
                img.put_pixel(x, y, Rgb(colour.map(|c| (c * shade).clamp(0.0, 255.0) as u8)));
            }
        }
    }
}

/// Each skin vertex's normal: the faces round its place on the surface, so that the seams do not show.
fn skin_normals(base: &Base, pts: &[V3]) -> Vec<V3> {
    let mut sum = vec![[0.0; 3]; base.skin.first.len()];
    for (t, tri) in base.skin.triangles.iter().enumerate() {
        let n = area_normal(&base.skin.tri(t as u32, pts));
        for v in tri {
            let g = base.skin.group[*v as usize] as usize;
            sum[g] = add(sum[g], n);
        }
    }
    base.skin.group.iter().map(|&g| unit(sum[g as usize])).collect()
}

/// A red ring of `radius` pixels round the point `at` of the picture.
fn ring(img: &mut RgbImage, at: [f64; 2], radius: f64) {
    for a in 0..1440 {
        let a = f64::from(a).to_radians() / 4.0;
        for w in [0.0, 1.0, 2.0] {
            let (x, y) = (at[0] + (radius + w) * a.cos(), at[1] + (radius + w) * a.sin());
            if x >= 0.0 && y >= 0.0 && x < f64::from(SIZE) && y < f64::from(SIZE) {
                img.put_pixel(x as u32, y as u32, Rgb([255, 40, 40]));
            }
        }
    }
}

/// The whole face at a normal distance, then the three close-ups, side by side.
pub fn close_up(base: &Base, head: &Head, fault: &Fault) -> RgbImage {
    let posed = &head.poses[fault.pose];
    let marked = |part: Part| -> std::collections::HashSet<u32> { fault.marks.iter().filter(|m| m.0 == part).flat_map(|m| m.1.iter().copied()).collect() };
    let (skin_marks, eye_marks) = (marked(Part::Skin), marked(Part::Eyes));
    let normals = skin_normals(base, &posed.skin);
    let side = if fault.at[0] < 0.0 { 1.0 } else { -1.0 };
    // the whole face is centred across on the head's middle and up and down on the fault, so that the fault stays in the picture
    let views = [
        View::new(0.0, [0.0, fault.at[1], fault.at[2]], FACE_HALF, f64::INFINITY),
        View::new(0.0, fault.at, half(), f64::INFINITY),
        View::new(35.0 * side, fault.at, half(), f64::INFINITY),
        View::new(90.0 * side, fault.at, half(), f64::INFINITY),
    ];
    let mut out = RgbImage::from_pixel(SIZE * 4, SIZE, BACKGROUND);
    for (k, v) in views.iter().enumerate() {
        let mut img = RgbImage::from_pixel(SIZE, SIZE, BACKGROUND);
        let mut depth = vec![f64::NEG_INFINITY; (SIZE * SIZE) as usize];
        let whole = k == 0;
        for (t, tri) in base.skin.triangles.iter().enumerate() {
            let t = t as u32;
            let pts = base.skin.tri(t, &posed.skin);
            if whole || norm(sub(pts[0], fault.at)) < 4.0 * v.half {
                let colour = if skin_marks.contains(&t) && !whole { MARK } else { SKIN };
                draw(&mut img, &mut depth, v, &pts, tri.map(|i| normals[i as usize]), colour);
            }
        }
        for t in 0..base.eyes.triangles.len() as u32 {
            let pts = base.eyes.tri(t, &posed.eyes);
            let n = unit(area_normal(&pts));
            draw(&mut img, &mut depth, v, &pts, [n; 3], if eye_marks.contains(&t) && !whole { MARK } else { EYE });
        }
        if let Some((band, _, _)) = &head.built.lash
            && band.positions.len() == posed.lash.len()
        {
            for t in band.triangles.as_chunks::<3>().0 {
                let pts = t.map(|i| posed.lash[i as usize]);
                let n = unit(area_normal(&pts));
                draw(&mut img, &mut depth, v, &pts, [n; 3], LASH);
            }
        }
        // the ring is 16 mm across on the whole face and 5 mm across close up
        let p = v.pixel(fault.at);
        let mm = if whole { 8.0 } else { 2.5 };
        ring(&mut img, [p[0], p[1]], mm * f64::from(SIZE) / (2.0 * v.half));
        image::imageops::overlay(&mut out, &img, i64::from(k as u32 * SIZE), 0);
    }
    out
}

/// The skin, the eyeballs and the lash bands of `posed` drawn in `v`, the skin triangles in `tinted` in red.
fn render(base: &Base, head: &Head, posed: &crate::pose::Posed, v: &View, tinted: &std::collections::HashSet<u32>) -> RgbImage {
    let normals = skin_normals(base, &posed.skin);
    let mut img = RgbImage::from_pixel(SIZE, SIZE, BACKGROUND);
    let mut depth = vec![f64::NEG_INFINITY; (SIZE * SIZE) as usize];
    for (t, tri) in base.skin.triangles.iter().enumerate() {
        let pts = base.skin.tri(t as u32, &posed.skin);
        let colour = if tinted.contains(&(t as u32)) { [0.55 * SKIN[0] + 0.45 * MARK[0], 0.55 * SKIN[1] + 0.45 * MARK[1], 0.55 * SKIN[2] + 0.45 * MARK[2]] } else { SKIN };
        draw(&mut img, &mut depth, v, &pts, tri.map(|i| normals[i as usize]), colour);
    }
    for t in 0..base.eyes.triangles.len() as u32 {
        let pts = base.eyes.tri(t, &posed.eyes);
        let n = unit(area_normal(&pts));
        draw(&mut img, &mut depth, v, &pts, [n; 3], EYE);
    }
    if let Some((band, _, _)) = &head.built.lash
        && band.positions.len() == posed.lash.len()
    {
        for t in band.triangles.as_chunks::<3>().0 {
            let pts = t.map(|i| posed.lash[i as usize]);
            let n = unit(area_normal(&pts));
            draw(&mut img, &mut depth, v, &pts, [n; 3], LASH);
        }
    }
    img
}

/// A broken head whole, with the eyes open: from the front, from three quarters and from the side, plainly on the top row and with
/// the skin of every one of `faults` tinted red on the bottom row.
pub fn whole_head(base: &Base, head: &Head, faults: &[Fault]) -> RgbImage {
    let posed = &head.poses[0];
    let tinted: std::collections::HashSet<u32> = faults.iter().flat_map(|f| f.marks.iter().filter(|m| m.0 == Part::Skin).flat_map(|m| m.1.iter().copied())).collect();
    let (lo, hi) = posed.skin.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p[2]), hi.max(p[2])));
    let centre = [0.0, 0.0, (lo + hi) / 2.0];
    let half = (hi - lo) / 2.0 + 10.0;
    let none = std::collections::HashSet::new();
    let mut out = RgbImage::from_pixel(SIZE * 3, SIZE * 2, BACKGROUND);
    for (k, yaw) in [0.0, 35.0, 90.0].into_iter().enumerate() {
        let v = View::new(yaw, centre, half, f64::INFINITY);
        image::imageops::overlay(&mut out, &render(base, head, posed, &v, &none), i64::from(k as u32 * SIZE), 0);
        image::imageops::overlay(&mut out, &render(base, head, posed, &v, &tinted), i64::from(k as u32 * SIZE), i64::from(SIZE));
    }
    out
}
