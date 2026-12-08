//! A lip part built from numbers (https://github.com/Superd22/kjk/issues/59). `on_our_head` puts the part on our own head. The
//! example `lip_part` runs the commands below, which test the part on KOTOR's heads.
//!
//! `lip_part look <out folder> [head…]` draws the mouth of each of KOTOR's heads as its mesh has it, from the front, from three
//! quarters and from the side, with the mesh's edges and each vertex in the colour of the bone it follows.
//!
//! `lip_part fit <out folder> [head…]` finds, for each head, the numbers (`NAMES`) whose lip part lies nearest the head's own mouth,
//! and draws the head's mouth next to the same head wearing the part built from those numbers alone. It writes `numbers.json`.
//!
//! `lip_part bake <out.json> <head>` fits the same way, then writes the head's skin with a hole where its lips were and the part in
//! their place, in the head model's own arrays, with the head's own texture places and skin weights taken from the nearest point of
//! its own lips. The game shows it with `KJK_LIP_PART=<head>=<out.json>`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use vfs::resolver::{Resolver, TextureQuality};
use vfs::{DirIndex, Game};

type V3 = [f64; 3];

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn unit(a: V3) -> V3 {
    scale(a, 1.0 / dot(a, a).sqrt().max(1e-12))
}

fn data() -> PathBuf {
    std::env::var("LIKENESS_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").expect("HOME")).join(".claude/tools/likeness-fit-data"))
}

/// The bones KOTOR hangs a mouth on, and the colour a picture gives the vertices that follow each.
const BONES: [(&str, [u8; 3]); 6] = [
    ("f_um_g", [220, 40, 40]),
    ("f_llm_g", [40, 80, 230]),
    ("f_rlm_g", [40, 170, 230]),
    ("f_lmc_g", [30, 170, 60]),
    ("f_rmc_g", [130, 200, 40]),
    ("f_jaw_g", [230, 190, 30]),
];

/// A head's skin round its mouth, in the mouth's own frame and in millimetres: across (to the right of a picture from the front),
/// up, and forward out of the face, from the middle of the two mouth corner bones.
struct Mouth {
    name: String,
    points: Vec<V3>,
    /// The model's own normal at each vertex.
    normals: Vec<V3>,
    triangles: Vec<[usize; 3]>,
    /// The bone each vertex follows most.
    bone: Vec<String>,
    /// The mesh of the model each vertex came from, and its place in that mesh.
    source: Vec<(usize, usize)>,
    /// The frame in the model's space: its origin, then across, up and forward.
    frame: [V3; 4],
    model: asset_odyssey::model::ModelIr,
    /// The paint of the model's largest skinned mesh.
    paint: Option<image::RgbaImage>,
}

impl Mouth {
    fn read(resolver: &Resolver, name: &str) -> Result<Mouth, String> {
        let model = crate::viewer::model(resolver, name)?.ok_or(format!("no model {name}"))?;
        let largest = model.meshes.iter().filter(|m| m.skin.is_some()).max_by_key(|m| m.positions.len()).ok_or(format!("{name} has no skin"))?;
        let paint = largest.texture.as_ref().and_then(|t| crate::viewer::texture(resolver, t)).and_then(|t| {
            let t = t.decoded();
            image::RgbaImage::from_raw(t.width, t.height, t.mips.first()?.clone())
        });
        Mouth::of(name, model, paint, None)
    }

    /// The mouth of `model`. Its frame's origin is the middle of the two mouth corner bones, or of the two vertices `corners` of
    /// the model's first skinned mesh when they are given.
    fn of(name: &str, model: asset_odyssey::model::ModelIr, paint: Option<image::RgbaImage>, corners: Option<[usize; 2]>) -> Result<Mouth, String> {
        let place = |bone: &str| -> Result<V3, String> {
            let node = model.nodes.iter().find(|n| n.name.eq_ignore_ascii_case(bone)).ok_or(format!("{name} has no {bone}"))?;
            Ok([0, 1, 2].map(|r| f64::from(node.world[r][3])))
        };
        let (mut left, mut right) = (place("f_lmc_g")?, place("f_rmc_g")?);
        let (mut skin, mut slants, mut triangles, mut bone, mut source) = (Vec::<V3>::new(), Vec::<V3>::new(), Vec::new(), Vec::new(), Vec::new());
        for (at, mesh) in model.meshes.iter().enumerate().filter(|(_, m)| m.skin.is_some() && m.positions.len() > 200) {
            let s = mesh.skin.as_ref().unwrap();
            let m = &model.nodes[mesh.node].world;
            let first = skin.len();
            for (i, p) in mesh.positions.iter().enumerate() {
                skin.push([0, 1, 2].map(|r| (0..3).map(|c| f64::from(m[r][c]) * f64::from(p[c])).sum::<f64>() + f64::from(m[r][3])));
                let normal = mesh.normals.get(i).copied().unwrap_or([0.0, 0.0, 1.0]);
                slants.push([0, 1, 2].map(|r| (0..3).map(|c| f64::from(m[r][c]) * f64::from(normal[c])).sum::<f64>()));
                let strongest = (0..4).max_by(|&a, &b| s.vertex_weights[i][a].total_cmp(&s.vertex_weights[i][b])).unwrap();
                let joint = s.joints.get(usize::from(s.vertex_joints[i][strongest])).copied().unwrap_or(0);
                bone.push(model.nodes[joint].name.to_ascii_lowercase());
                source.push((at, i));
            }
            triangles.extend(mesh.indices.as_chunks::<3>().0.iter().map(|t| t.map(|i| first + i as usize)));
        }
        if skin.is_empty() {
            return Err(format!("{name} has no skin"));
        }
        if let Some([a, b]) = corners {
            (left, right) = (skin[a], skin[b]);
        }
        let origin = scale(add(left, right), 0.5);
        let centre = scale(skin.iter().fold([0.0; 3], |c, p| add(c, *p)), 1.0 / skin.len() as f64);
        let up = [0.0, 0.0, 1.0];
        let out = sub(origin, centre);
        let forward = unit(sub(out, scale(up, dot(out, up))));
        let across = cross(up, forward);
        let points = skin.iter().map(|p| scale([dot(sub(*p, origin), across), dot(sub(*p, origin), up), dot(sub(*p, origin), forward)], 1000.0)).collect();
        let normals = slants.iter().map(|n| unit([dot(*n, across), dot(*n, up), dot(*n, forward)])).collect();
        Ok(Mouth { name: name.into(), points, normals, triangles, bone, source, frame: [origin, across, up, forward], model, paint })
    }
}

/// A picture's camera: where the right of the picture, its top and the viewer are, in the mouth's frame.
#[derive(Clone, Copy)]
struct View {
    right: V3,
    up: V3,
    toward: V3,
}

impl View {
    /// The camera turned `degrees` about the up axis from the front, toward the head's left side.
    fn turned(degrees: f64) -> View {
        let (s, c) = degrees.to_radians().sin_cos();
        View { right: [c, 0.0, -s], up: [0.0, 1.0, 0.0], toward: [s, 0.0, c] }
    }
}

const PIXELS_PER_MM: f64 = 10.0;
/// Half the width and half the height of what a picture shows, in millimetres.
const SHOWN: [f64; 2] = [38.0, 30.0];
const LIGHT: V3 = [-0.35, 0.55, 0.76];
const CLAY: [f64; 3] = [205.0, 198.0, 190.0];

struct Canvas {
    picture: image::RgbImage,
    depth: Vec<f64>,
    view: View,
}

impl Canvas {
    fn new(view: View) -> Canvas {
        let (w, h) = ((2.0 * SHOWN[0] * PIXELS_PER_MM) as u32, (2.0 * SHOWN[1] * PIXELS_PER_MM) as u32);
        Canvas { picture: image::RgbImage::from_pixel(w, h, image::Rgb([32, 34, 40])), depth: vec![f64::MIN; (w * h) as usize], view }
    }

    /// Where `p` falls in the picture, in pixels, and how near the viewer it is.
    fn place(&self, p: V3) -> V3 {
        [(dot(p, self.view.right) + SHOWN[0]) * PIXELS_PER_MM, (SHOWN[1] - dot(p, self.view.up)) * PIXELS_PER_MM, dot(p, self.view.toward)]
    }

    fn set(&mut self, x: i64, y: i64, depth: f64, colour: [u8; 3]) {
        let (w, h) = (i64::from(self.picture.width()), i64::from(self.picture.height()));
        if x < 0 || y < 0 || x >= w || y >= h {
            return;
        }
        let at = (y * w + x) as usize;
        if depth >= self.depth[at] {
            self.depth[at] = depth;
            self.picture.put_pixel(x as u32, y as u32, image::Rgb(colour));
        }
    }

    /// A triangle in clay, lit from the upper left: smooth from its corners' `normals`, or flat without them.
    fn fill(&mut self, t: [V3; 3], normals: Option<[V3; 3]>, tint: [f64; 3], keep: impl Fn(V3) -> bool) {
        let mut flat = unit(cross(sub(t[1], t[0]), sub(t[2], t[0])));
        if dot(flat, self.view.toward) < 0.0 {
            flat = scale(flat, -1.0);
        }
        let shade = |normal: V3| tint.map(|c| (c * (0.3 + 0.7 * dot(normal, unit(LIGHT)).max(0.0))).round().clamp(0.0, 255.0) as u8);
        let [a, b, c] = t.map(|p| self.place(p));
        let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if den.abs() < 1e-9 {
            return;
        }
        let (lo_x, hi_x) = (a[0].min(b[0]).min(c[0]).floor() as i64, a[0].max(b[0]).max(c[0]).ceil() as i64);
        let (lo_y, hi_y) = (a[1].min(b[1]).min(c[1]).floor() as i64, a[1].max(b[1]).max(c[1]).ceil() as i64);
        for y in lo_y.max(0)..=hi_y.min(i64::from(self.picture.height()) - 1) {
            for x in lo_x.max(0)..=hi_x.min(i64::from(self.picture.width()) - 1) {
                let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                let w0 = ((b[1] - c[1]) * (px - c[0]) + (c[0] - b[0]) * (py - c[1])) / den;
                let w1 = ((c[1] - a[1]) * (px - c[0]) + (a[0] - c[0]) * (py - c[1])) / den;
                let w2 = 1.0 - w0 - w1;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                if keep(add(add(scale(t[0], w0), scale(t[1], w1)), scale(t[2], w2))) {
                    let normal = normals.map_or(flat, |n| unit(add(add(scale(n[0], w0), scale(n[1], w1)), scale(n[2], w2))));
                    self.set(x, y, w0 * a[2] + w1 * b[2] + w2 * c[2], shade(normal));
                }
            }
        }
    }

    /// A line over the surface, a little nearer the viewer than the surface it lies on.
    fn line(&mut self, a: V3, b: V3, colour: [u8; 3]) {
        let (a, b) = (self.place(a), self.place(b));
        let steps = (b[0] - a[0]).abs().max((b[1] - a[1]).abs()).ceil().max(1.0) as usize;
        for i in 0..=steps {
            let t = i as f64 / steps as f64;
            self.set((a[0] + t * (b[0] - a[0])) as i64, (a[1] + t * (b[1] - a[1])) as i64, a[2] + t * (b[2] - a[2]) + 0.15, colour);
        }
    }

    fn dot(&mut self, p: V3, colour: [u8; 3]) {
        let p = self.place(p);
        for dy in -2..=2 {
            for dx in -2..=2 {
                self.set(p[0] as i64 + dx, p[1] as i64 + dy, p[2] + 0.3, colour);
            }
        }
    }
}

/// The three cameras every sheet uses: the front, three quarters, and the side.
fn views() -> [View; 3] {
    [View::turned(0.0), View::turned(40.0), View::turned(90.0)]
}

/// `pictures` side by side.
fn row(pictures: &[image::RgbImage]) -> image::RgbImage {
    let (w, h) = (pictures.iter().map(|p| p.width() + 6).sum::<u32>() - 6, pictures.iter().map(image::RgbImage::height).max().unwrap());
    let mut sheet = image::RgbImage::from_pixel(w, h, image::Rgb([0, 0, 0]));
    let mut x = 0;
    for p in pictures {
        image::imageops::replace(&mut sheet, p, i64::from(x), 0);
        x += p.width() + 6;
    }
    sheet
}

fn look(out: &Path, mouth: &Mouth) {
    let near = |p: &V3| p[0].abs() < 45.0 && p[1].abs() < 40.0 && p[2] > -40.0;
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (p, b) in mouth.points.iter().zip(&mouth.bone) {
        if near(p) {
            *counts.entry(b).or_default() += 1;
        }
    }
    eprintln!("{}: {counts:?}", mouth.name);
    let pictures: Vec<image::RgbImage> = views()
        .iter()
        .map(|&view| {
            let mut canvas = Canvas::new(view);
            for t in mouth.triangles.iter().filter(|t| t.iter().any(|&i| near(&mouth.points[i]))) {
                let corners = t.map(|i| mouth.points[i]);
                canvas.fill(corners, None, CLAY, |_| true);
            }
            for t in mouth.triangles.iter().filter(|t| t.iter().any(|&i| near(&mouth.points[i]))) {
                for k in 0..3 {
                    canvas.line(mouth.points[t[k]], mouth.points[t[(k + 1) % 3]], [70, 66, 62]);
                }
            }
            for (p, b) in mouth.points.iter().zip(&mouth.bone).filter(|(p, _)| near(p)) {
                if let Some((_, colour)) = BONES.iter().find(|(n, _)| n == b) {
                    canvas.dot(*p, *colour);
                }
            }
            canvas.picture
        })
        .collect();
    let path = out.join(format!("look_{}.png", mouth.name));
    row(&pictures).save(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

/// The side of a square of a mouth's height map, in millimetres, and half the map's width and height.
const CELL: f64 = 0.5;
const MAPPED: [f64; 2] = [48.0, 26.0];

/// How far forward a mouth's skin stands at each place of a picture from the front.
struct Field {
    w: usize,
    h: usize,
    z: Vec<f64>,
    /// The skin's normal at each place, when the field was made with normals.
    normal: Vec<V3>,
}

impl Field {
    fn of(points: &[V3], triangles: &[[usize; 3]], normals: Option<&[V3]>) -> Field {
        let (w, h) = ((2.0 * MAPPED[0] / CELL) as usize, (2.0 * MAPPED[1] / CELL) as usize);
        let mut field = Field { w, h, z: vec![f64::MIN; w * h], normal: if normals.is_some() { vec![[0.0, 0.0, 1.0]; w * h] } else { Vec::new() } };
        for t in triangles {
            let [a, b, c] = t.map(|i| [(points[i][0] + MAPPED[0]) / CELL, (points[i][1] + MAPPED[1]) / CELL, points[i][2]]);
            if a[2].max(b[2]).max(c[2]) < -45.0 {
                continue;
            }
            let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
            if den.abs() < 1e-9 {
                continue;
            }
            let (lo_x, hi_x) = (a[0].min(b[0]).min(c[0]).floor().max(0.0) as usize, (a[0].max(b[0]).max(c[0]).ceil().max(0.0) as usize).min(w));
            let (lo_y, hi_y) = (a[1].min(b[1]).min(c[1]).floor().max(0.0) as usize, (a[1].max(b[1]).max(c[1]).ceil().max(0.0) as usize).min(h));
            for y in lo_y..hi_y {
                for x in lo_x..hi_x {
                    let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                    let w0 = ((b[1] - c[1]) * (px - c[0]) + (c[0] - b[0]) * (py - c[1])) / den;
                    let w1 = ((c[1] - a[1]) * (px - c[0]) + (a[0] - c[0]) * (py - c[1])) / den;
                    let w2 = 1.0 - w0 - w1;
                    if w0 < -1e-9 || w1 < -1e-9 || w2 < -1e-9 {
                        continue;
                    }
                    let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                    if z > field.z[y * w + x] {
                        field.z[y * w + x] = z;
                        if let Some(n) = normals {
                            field.normal[y * w + x] = unit(add(add(scale(n[t[0]], w0), scale(n[t[1]], w1)), scale(n[t[2]], w2)));
                        }
                    }
                }
            }
        }
        field
    }

    /// Where the square `(x, y)`'s middle is.
    fn middle(x: usize, y: usize) -> [f64; 2] {
        [(x as f64 + 0.5) * CELL - MAPPED[0], (y as f64 + 0.5) * CELL - MAPPED[1]]
    }

    /// How far forward the skin stands at `p`, from the squares round it that have skin.
    fn at(&self, p: [f64; 2]) -> f64 {
        let (fx, fy) = ((p[0] + MAPPED[0]) / CELL - 0.5, (p[1] + MAPPED[1]) / CELL - 0.5);
        let (x0, y0) = (fx.floor(), fy.floor());
        let (mut sum, mut weight) = (0.0, 0.0);
        for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            let (x, y) = (x0 + dx, y0 + dy);
            if x < 0.0 || y < 0.0 || x >= self.w as f64 || y >= self.h as f64 {
                continue;
            }
            let z = self.z[y as usize * self.w + x as usize];
            let share = (1.0 - (fx - x).abs()) * (1.0 - (fy - y).abs());
            if z > f64::MIN && share > 0.0 {
                sum += share * z;
                weight += share;
            }
        }
        if weight > 0.0 { sum / weight } else { 0.0 }
    }

    /// Whether the skin reaches the square `p` lies in.
    fn covers(&self, p: [f64; 2]) -> bool {
        let (x, y) = (((p[0] + MAPPED[0]) / CELL).floor(), ((p[1] + MAPPED[1]) / CELL).floor());
        x >= 0.0 && y >= 0.0 && x < self.w as f64 && y < self.h as f64 && self.z[y as usize * self.w + x as usize] > f64::MIN
    }

    /// The skin's normal at `p`.
    fn normal_at(&self, p: [f64; 2]) -> V3 {
        let x = (((p[0] + MAPPED[0]) / CELL) as usize).min(self.w - 1);
        let y = (((p[1] + MAPPED[1]) / CELL) as usize).min(self.h - 1);
        self.normal[y * self.w + x]
    }
}

/// The numbers a lip part is built from. All are millimetres, but "Cupid's bow width" (a share of half the mouth's width) and
/// the two "ends" (how late a lip thins toward the corners) and "Lower lip roll" (how far forward the lower lip's lower border
/// stands, as a share of the lower lip's fullness) and "Upper lip overhang" (how far forward the upper lip's lower edge stands, as
/// a share of the upper lip's fullness).
const NAMES: [&str; 14] = [
    "Mouth width",
    "Mouth curve",
    "Upper lip height",
    "Lower lip height",
    "Upper lip fullness",
    "Lower lip fullness",
    "Cupid's bow",
    "Cupid's bow width",
    "Mouth corners",
    "Upper lip ends",
    "Mouth line",
    "Lower lip ends",
    "Lower lip roll",
    "Upper lip overhang",
];
/// What every part shares, whatever its numbers, follows the numbers: the style of the lips.
const STYLE: [&str; 2] = ["crest", "curve power"];
/// What the head round the part gives: where the mouth is on the face, and the fold between the lower lip and the chin.
const ROUND: [&str; 4] = ["height", "depth", "chin fold depth", "chin fold drop"];
const N: usize = 20;
const START: [f64; N] = [25.0, 8.0, 6.0, 8.0, 5.0, 5.0, 1.0, 0.25, 0.0, 2.5, 0.5, 2.5, 0.82, 0.34, 0.31, 1.66, 0.0, 0.0, 1.0, 3.5];
const LEAST: [f64; N] = [14.0, 0.0, 1.0, 2.0, 0.0, 0.0, 0.0, 0.12, -6.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.05, 1.2, -8.0, -30.0, -8.0, 1.5];
const MOST: [f64; N] = [36.0, 24.0, 11.0, 15.0, 14.0, 14.0, 4.0, 0.5, 6.0, 6.0, 5.0, 6.0, 1.2, 1.2, 0.8, 4.0, 8.0, 30.0, 12.0, 8.0];
/// The style's places among the numbers. A fit leaves them as they start, at the middle of what KOTOR's heads have, unless asked.
const FIXED: std::ops::Range<usize> = 14..16;
const HEIGHT: usize = 16;
const DEPTH: usize = 17;

fn names() -> impl Iterator<Item = &'static str> {
    NAMES.into_iter().chain(STYLE).chain(ROUND)
}

/// Where a part's outer rows lie.
#[derive(Clone, Copy)]
enum Edge {
    /// On a zone that does not depend on the numbers, of this half width: what a fit compares. Between the zone's upper edge and
    /// the upper lip's ridge, one more row lies on the head's skin at a place that does not depend on the numbers either.
    Zone(f64),
    /// A little above the upper lip's ridge and under the lower lip's border: what a picture shows.
    Tight,
}

/// A lip part: rows of points across the mouth (the skin above the upper lip, its ridge, its lower edge, the line between the lips,
/// a row round the lower lip's top, the lower lip's furthest forward row, a row round its front, its lower border, the fold under it), which meet in one point at each corner.
struct Part {
    points: Vec<V3>,
    /// The normal at each corner of each triangle: the head's own where the corner lies on the head's skin, and elsewhere the mean
    /// of the faces round the point that lie on the same side of the upper lip's lower edge and of the line between the lips. Those
    /// two rows are hard edges, as KOTOR's heads have them.
    normals: Vec<[V3; 3]>,
    /// The triangles, each wound so that `cross(c - a, b - a)` points out of the face.
    triangles: Vec<[usize; 3]>,
    /// The part's outline as a picture from the front has it.
    outline: Vec<[f64; 2]>,
    /// The points of each row, from one corner to the other.
    rows: Vec<Vec<usize>>,
    /// The upper of the two rows each triangle lies between.
    strips: Vec<usize>,
}

impl Part {
    /// How high and how far forward row `r` is at `x` across the mouth.
    fn row_at(&self, r: usize, x: f64) -> [f64; 2] {
        let row = &self.rows[r];
        let at = row.windows(2).find(|w| self.points[w[1]][0] >= x).unwrap_or(&row[row.len() - 2..]);
        let (a, b) = (self.points[at[0]], self.points[at[1]]);
        let t = ((x - a[0]) / (b[0] - a[0]).max(1e-9)).clamp(0.0, 1.0);
        [a[1] + t * (b[1] - a[1]), a[2] + t * (b[2] - a[2])]
    }
}

/// Where a head's own model keeps hard edges round its lips: the points at which it holds two normals. KOTOR's heads have such an
/// edge along the line between the lips and along the lower lip's lower border, and some have one along the upper lip's ridge.
#[derive(Default)]
struct Marks {
    /// Half the distance between the two corners of the mouth, and their height and how far forward they stand.
    corners: Option<V3>,
    /// The line's points that follow the upper lip's bone: the upper lip's lower edge.
    edge: Vec<V3>,
    /// The line's other points: where the lower lip begins.
    line: Vec<V3>,
    border: Vec<V3>,
    ridge: Vec<V3>,
    /// How far from the middle of the mouth the peaks of the Cupid's bow lie, as a share of half the mouth's width, where a
    /// picture of the lips tells it. A fit then starts from it, and holds it if the number is not free.
    bow: Option<f64>,
}

impl Marks {
    fn read(mouth: &Mouth) -> Marks {
        let near: Vec<usize> = (0..mouth.points.len()).filter(|&i| mouth.points[i][0].abs() < 40.0 && mouth.points[i][1].abs() < 22.0 && mouth.points[i][2] > -30.0).collect();
        let same = |a: V3, b: V3| dot(sub(a, b), sub(a, b)) < 1e-4;
        let mut hard: Vec<(V3, bool, bool)> = Vec::new();
        for &i in &near {
            let p = mouth.points[i];
            if near.iter().any(|&j| j != i && same(p, mouth.points[j]) && dot(mouth.normals[i], mouth.normals[j]) < 0.94) && !hard.iter().any(|(q, ..)| same(*q, p)) {
                hard.push((p, mouth.bone[i].ends_with("mc_g"), mouth.bone[i] == "f_um_g"));
            }
        }
        let mut marks = Marks::default();
        let side = |sign: f64| hard.iter().filter(|(p, corner, _)| *corner && p[0] * sign > 0.0).max_by(|a, b| a.0[0].abs().total_cmp(&b.0[0].abs())).map(|(p, ..)| *p);
        let (Some(left), Some(right)) = (side(-1.0), side(1.0)) else { return marks };
        let corner = [(right[0] - left[0]) / 2.0, (left[1] + right[1]) / 2.0, (left[2] + right[2]) / 2.0];
        marks.corners = Some(corner);
        // in the middle, the line between the lips lies between the lowest point that follows the upper lip's bone and the highest
        // that follows a lower lip's bone
        let middle = |bones: &[&str]| -> Vec<f64> {
            near.iter().filter(|&&i| mouth.points[i][0].abs() < 5.0 && mouth.points[i][2] > corner[2] && bones.contains(&mouth.bone[i].as_str())).map(|&i| mouth.points[i][1]).collect()
        };
        let (above, below) = (middle(&["f_um_g"]).into_iter().fold(f64::MAX, f64::min), middle(&["f_llm_g", "f_rlm_g"]).into_iter().fold(f64::MIN, f64::max));
        let deepest = if above < f64::MAX && below > f64::MIN { (above + below) / 2.0 } else { corner[1] };
        let line_at = |x: f64| corner[1] + (deepest - corner[1]) * (1.0 - (x / corner[0]).powi(2));
        let within = |p: &V3| p[0].abs() < corner[0] - 0.5;
        let on_line = |upper: bool| hard.iter().filter(|(p, _, up)| within(p) && *up == upper && (p[1] - line_at(p[0])).abs() < 2.2).map(|(p, ..)| *p).collect();
        (marks.edge, marks.line) = (on_line(true), on_line(false));
        let inner: Vec<V3> = hard.iter().map(|(p, ..)| *p).filter(within).collect();
        // of the hard points under the line, the border's are those with no other within 3 mm across that lies higher, and the same
        // upside down for the ridge's
        let first = |below: bool| -> Vec<V3> {
            let sign = if below { -1.0 } else { 1.0 };
            let off = |p: &V3| sign * (p[1] - line_at(p[0]));
            let reach = if below { 15.0 } else { 12.0 };
            let all: Vec<V3> = inner.iter().copied().filter(|p| off(p) >= 2.2 && off(p) < reach).collect();
            all.iter().copied().filter(|p| !all.iter().any(|q| (q[0] - p[0]).abs() < 3.0 && off(q) < off(p) - 1.5 * (1.0 + (q[0] - p[0]).abs()))).collect()
        };
        marks.border = first(true);
        marks.ridge = first(false);
        marks
    }

    /// Whether the head has a hard edge along its upper lip's ridge, along the line between its lips, and along its lower lip's
    /// lower border.
    fn sharp(&self) -> [bool; 3] {
        [self.ridge.len() >= 3, self.line.len() + self.edge.len() >= 3, self.border.len() >= 3]
    }

    /// The same for a part: the line's hard edge lies along the upper lip's lower edge, or (`deep`) behind it, where the lower lip
    /// begins.
    fn sharp_on_part(&self, deep: bool) -> [bool; 4] {
        let [ridge, line, border] = self.sharp();
        [ridge, line && !deep, line, border]
    }
}

/// The places across the mouth that have a column of points, from -1 at one corner to 1 at the other: the middle, the two peaks of
/// the Cupid's bow, and seven more between each peak and its corner, so that the lips' outline bends smoothly toward the corners.
/// One more lies half way between the middle and each peak. The middle follows both lower lip bones half each and the peaks one
/// each, and with nothing between them a smile pulled the lower lip's top edge into a V.
fn stations(bow_width: f64) -> Vec<f64> {
    let mut half = vec![bow_width / 2.0, bow_width];
    half.extend((1..=7).map(|k| bow_width + (1.0 - bow_width) * f64::from(k) / 8.0));
    half.push(1.0);
    half.iter().rev().map(|s| -s).chain([0.0]).chain(half.iter().copied()).collect()
}

const ROWS: usize = 11;
/// How far round each half of the lower lip, from the line between the lips to its crest and from its crest to its border, the
/// row between them lies: the point at 45° on a quarter ellipse. With the crest as its only row in front, a full lower lip was a
/// tent, and its creases bent into chevrons at the crest.
const LIP_ROUND: f64 = std::f64::consts::FRAC_1_SQRT_2;
const FLAT: f64 = 0.25;
/// How much narrower than the head's own a mouth must be, from its middle to a corner and in millimetres, for the pit of the
/// head's own mouth corner to be gone from the skin beside it.
const CORNER_GONE: f64 = 4.0;
/// How far over and under the head's own mouth corner its skin lies clear of the corner's pit, in millimetres.
const PIT: f64 = 4.0;

fn part(n: &[f64; N], skin: &Field, edge: Edge, sharp: [bool; 4]) -> Part {
    part_on(n, n, skin, edge, sharp)
}

/// How high the fold under the lower lip of numbers `n` lies, at `s` of the way from the middle of the mouth to a corner.
fn fold_height(n: &[f64; N], s: f64) -> f64 {
    let thin = 1.0 - ((s - FLAT) / (1.0 - FLAT)).max(0.0).powf(n[11]);
    n[16] - n[8] * (1.0 - s * s) - (n[3] + n[19]) * thin
}

/// The part with the numbers `n` on a head whose own lips have the numbers `own`.
///
/// The fold under the lower lip is never narrower than the head's own mouth. So when the lips are made narrower, the skin under
/// them keeps its width, and the skin beside them lies between the mouth's corner and the fold's, which stays where the head's
/// own corner was.
///
/// A zone's lower edge lies as much lower as the fold lies under the head's own fold. With the mouth's corners raised or the
/// lower lip made taller, the fold came to lie under the zone's edge, and the skin between them folded over.
fn part_on(n: &[f64; N], own: &[f64; N], skin: &Field, edge: Edge, sharp: [bool; 4]) -> Part {
    let [width, curve, upper, lower, upper_full, lower_full, bow, bow_width, corners, ends, line, lower_ends, style_border, style_edge, style_crest, style_curve, height, depth, fold_depth, fold_drop] = *n;
    let fold_width = width.max(own[0]);
    let us = stations(bow_width);
    let columns = us.len();
    let mut points: Vec<V3> = Vec::new();
    let mut rows = vec![vec![0usize; columns]; ROWS];
    let zone = stations(0.25);
    for (i, &u) in us.iter().enumerate() {
        let s = u.abs();
        let x = width * u;
        let base = depth - curve * s.powf(style_curve);
        let lip_line = height - corners * (1.0 - s * s);
        // the lower lip keeps its full height over the middle quarter of the mouth
        let (upper_thin, thin) = (1.0 - s.powf(ends), 1.0 - ((s - FLAT) / (1.0 - FLAT)).max(0.0).powf(lower_ends));
        let past_peak = ((s - bow_width) / (1.0 - bow_width)).max(0.0);
        let lower_edge = lip_line + 0.01 + line * (1.0 - s * s);
        // a Cupid's bow deeper than the upper lip is tall stops short of the upper lip's lower edge
        let full = lip_line + upper * (1.0 - past_peak.powf(ends));
        let ridge = full - (bow * (1.0 - s / bow_width).max(0.0)).min((full - lower_edge - THINNEST).max(0.0));
        let border = lip_line - lower * thin;
        let inner = [
            [x, ridge, base + upper_full * upper_thin],
            [x, lower_edge, base + style_edge * upper_full * upper_thin],
            [x, lip_line, base],
            [x, lip_line - (1.0 - LIP_ROUND) * style_crest * lower * thin, base + LIP_ROUND * lower_full * thin],
            [x, lip_line - style_crest * lower * thin, base + lower_full * thin],
            [x, lip_line - (style_crest + LIP_ROUND * (1.0 - style_crest)) * lower * thin, base + (style_border + LIP_ROUND * (1.0 - style_border)) * lower_full * thin],
            [x, border, base + style_border * lower_full * thin],
            [fold_width * u, border - fold_drop * thin, depth - curve * (fold_width * s / width).powf(style_curve) + fold_depth * thin],
        ];
        let on_skin = |p: [f64; 2]| [p[0], p[1], skin.at(p)];
        let mut outer: Vec<V3> = match edge {
            Edge::Zone(half) => {
                let (x, s) = (half * zone[i], zone[i].abs());
                let lower = (fold_height(own, s) - fold_height(n, s)).max(0.0);
                vec![on_skin([x, 3.0 + 14.5 * (1.0 - s.powi(3))]), on_skin([x, 1.5 + 10.5 * (1.0 - s.powi(4))]), on_skin([x, -3.0 - 16.5 * (1.0 - s.powi(3)) - lower])]
            }
            Edge::Tight => {
                let off = if s < 1.0 { 3.0 } else { 1.8 };
                vec![on_skin([x, ridge + off]), on_skin([x, border - off])]
            }
        };
        let bottom = outer.pop().unwrap();
        rows[0][i] = points.len();
        rows[1][i] = points.len() + outer.len() - 1;
        points.extend(outer);
        if s < 1.0 {
            let kept = if matches!(edge, Edge::Tight) { 7 } else { 8 };
            for (r, p) in inner.iter().enumerate() {
                rows[r + 2][i] = points.len() - usize::from(r >= kept);
                if r < kept {
                    points.push(*p);
                }
            }
        } else {
            for row in &mut rows[2..=9] {
                row[i] = points.len();
            }
            points.push(inner[2]);
            if matches!(edge, Edge::Zone(_)) {
                // Beside a narrower mouth, the fold's corner rises out of the pit of the head's own mouth corner, to the skin
                // over and under its own place. The skin over and under the zone's corner lay 3 mm further back, and the fold's
                // corner sank into a crease there.
                let own = depth - curve * (fold_width / width).powf(style_curve);
                let fold_x = fold_width * u;
                let level = (skin.at([fold_x, lip_line + PIT]) + skin.at([fold_x, lip_line - PIT])) / 2.0;
                let out = ((fold_width - width) / CORNER_GONE).clamp(0.0, 1.0);
                rows[9][i] = points.len();
                points.push([fold_x, lip_line, own + (level - own) * out]);
            }
        }
        rows[10][i] = points.len();
        points.push(bottom);
    }
    let mut triangles = Vec::new();
    // the side of the hard edges each triangle lies on: the skin above the ridge, the upper lip, under the upper lip, the lower lip,
    // and the skin under its border. Each hard edge the head has starts a new side.
    let mut sides: Vec<usize> = Vec::new();
    let mut strips: Vec<usize> = Vec::new();
    let [sharp_ridge, ..] = sharp;
    let side_of = |r: usize| match r {
        0..=1 => 0,
        2 => sharp[..1].iter().filter(|s| **s).count(),
        3 => sharp[..2].iter().filter(|s| **s).count(),
        4..=7 => sharp[..3].iter().filter(|s| **s).count(),
        _ => sharp.iter().filter(|s| **s).count(),
    };
    for r in 0..ROWS - 1 {
        for i in 0..columns - 1 {
            let (a, b, c, d) = (rows[r][i], rows[r][i + 1], rows[r + 1][i], rows[r + 1][i + 1]);
            let pair = if i < columns / 2 { [[a, b, c], [b, d, c]] } else { [[a, b, d], [a, d, c]] };
            for t in pair.into_iter().filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]) {
                triangles.push(t);
                sides.push(side_of(r));
                strips.push(r);
            }
        }
    }
    // past each corner, one more point on the skin closes the part
    let mut outline: Vec<[f64; 2]> = Vec::new();
    // A zone's rim must bulge nowhere inward, so that a head's skin can be cut along it. So the point past a corner lies no
    // further out than where the rim's upper and lower rows, drawn on, would meet its height.
    let ends_at = |i: usize, side: f64| {
        let next = if i == 0 { 1 } else { i - 1 };
        let middle = (points[rows[0][i]][1] + points[rows[10][i]][1]) / 2.0;
        let reach = |row: usize| {
            let (end, before) = (points[rows[row][i]], points[rows[row][next]]);
            (end[1] - middle) * (end[0] - before[0]) / (before[1] - end[1])
        };
        let past = match edge {
            Edge::Zone(_) => 4.0f64.min(0.9 * reach(0).abs().min(reach(10).abs())),
            Edge::Tight => 2.5,
        };
        [points[rows[0][i]][0] + side * past, middle]
    };
    let (left, right) = (ends_at(0, -1.0), ends_at(columns - 1, 1.0));
    // a tight part's rim bulges nowhere inward, so that a head's skin can be cut along it, nor does a zone's lower edge that lies
    // lower than its own
    let lowered = matches!(edge, Edge::Zone(_)) && (0..columns).any(|i| fold_height(own, zone[i].abs()) > fold_height(n, zone[i].abs()));
    if matches!(edge, Edge::Tight) || lowered {
        let rims: &[(usize, f64)] = if lowered { &[(10, -1.0)] } else { &[(0, 1.0), (10, -1.0)] };
        for &(row, sign) in rims {
            let along: Vec<[f64; 2]> = [left].into_iter().chain(rows[row].iter().map(|&p| [points[p][0], points[p][1]])).chain([right]).collect();
            let mut chain: Vec<[f64; 2]> = Vec::new();
            for p in &along {
                while chain.len() >= 2 {
                    let (o, a) = (chain[chain.len() - 2], chain[chain.len() - 1]);
                    if sign * ((a[0] - o[0]) * (p[1] - o[1]) - (a[1] - o[1]) * (p[0] - o[0])) < 0.0 {
                        break;
                    }
                    chain.pop();
                }
                chain.push(*p);
            }
            for &at in &rows[row] {
                let x = points[at][0];
                let span = chain.windows(2).find(|w| w[1][0] >= x).expect("the rim spans the row");
                let y = span[0][1] + (span[1][1] - span[0][1]) * (x - span[0][0]) / (span[1][0] - span[0][0]).max(1e-9);
                points[at] = [x, y, skin.at([x, y])];
            }
        }
    }
    let mut on_skin: Vec<usize> = rows[0].iter().chain(&rows[1]).chain(&rows[10]).copied().collect();
    for (i, end) in [(0, left), (columns - 1, right)] {
        let at = points.len();
        on_skin.push(at);
        points.push([end[0], end[1], skin.at(end)]);
        // the skin past the mouth's corner reaches the fold's corner, and the skin over the lips closes what lies between the two
        let (corner, fold) = (rows[8][i], rows[9][i]);
        for r in 0..ROWS - 1 {
            let (above, below) = (rows[r][i], if rows[r + 1][i] == corner { fold } else { rows[r + 1][i] });
            if above == below || (above == corner && fold != corner) {
                continue;
            }
            let mut closing = vec![[at, above, below]];
            if rows[r + 1][i] == corner && fold != corner {
                closing.push([above, corner, fold]);
            }
            for [a, b, c] in closing {
                triangles.push(if i == 0 { [a, b, c] } else { [a, c, b] });
                sides.push(side_of(r));
                strips.push(r);
            }
        }
    }
    let mut normals = Vec::new();
    if !skin.normal.is_empty() {
        let mut sums = vec![[[0.0; 3]; 5]; points.len()];
        // Each face counts at a point for the angle it has there. Counted for its size, or once per triangle, the faces of
        // the row under the mouth's middle column outweigh those over it, since that column's squares are cut the other way,
        // and a full lip shows a dark seam down its middle.
        for (t, &side) in triangles.iter().zip(&sides) {
            let face = unit(cross(sub(points[t[2]], points[t[0]]), sub(points[t[1]], points[t[0]])));
            for k in 0..3 {
                let (to, fro) = (unit(sub(points[t[(k + 1) % 3]], points[t[k]])), unit(sub(points[t[(k + 2) % 3]], points[t[k]])));
                sums[t[k]][side] = add(sums[t[k]][side], scale(face, dot(to, fro).clamp(-1.0, 1.0).acos()));
            }
        }
        // KOTOR's ridge is a mild hard edge: the lip's normal there leans half way to the smooth one
        if sharp_ridge {
            for &i in &rows[2] {
                sums[i][1] = add(unit(sums[i][1]), unit(add(sums[i][0], sums[i][1])));
            }
        }
        // Toward the corners the fold lies right under the lower lip's border, and the skin turns from the lip's front to the
        // wall under it within a fraction of a millimetre, which reads as a hard edge. Without a hard edge there, the border and
        // the fold both face half way between the two, so that the turn is spread over the lip and over the skin under it.
        if !sharp[3] {
            let side = side_of(8);
            for i in 0..columns {
                let (border, fold) = (rows[8][i], rows[9][i]);
                if border != fold && rows[7][i] != border {
                    let between = add(unit(sums[border][side]), unit(sums[fold][side]));
                    (sums[border][side], sums[fold][side]) = (between, between);
                }
            }
        }
        for &i in &on_skin {
            sums[i] = [skin.normal_at([points[i][0], points[i][1]]); 5];
        }
        // no hard edge passes the mouth's corners, nor the fold's corners in the skin beside them
        for i in [0, columns - 1] {
            for corner in [rows[8][i], rows[9][i]] {
                sums[corner] = [sums[corner].iter().fold([0.0; 3], |sum, side| add(sum, *side)); 5];
            }
        }
        normals = triangles.iter().zip(&sides).map(|(t, &side)| t.map(|i| unit(sums[i][side]))).collect();
    }
    outline.push(left);
    outline.extend(rows[0].iter().map(|&p| [points[p][0], points[p][1]]));
    outline.push(right);
    outline.extend(rows[10].iter().rev().map(|&p| [points[p][0], points[p][1]]));
    Part { points, normals, triangles, outline, rows, strips }
}

fn inside(outline: &[[f64; 2]], p: [f64; 2]) -> bool {
    let mut odd = false;
    for (i, a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            odd = !odd;
        }
    }
    odd
}

/// The squares of a height map that lie inside `outline`.
fn squares(skin: &Field, outline: &[[f64; 2]]) -> Vec<usize> {
    (0..skin.w * skin.h).filter(|&at| skin.z[at] > f64::MIN && inside(outline, Field::middle(at % skin.w, at / skin.w))).collect()
}

/// How much a millimetre per millimetre of difference in the skin's slope counts for in a fit, in millimetres.
const SLOPE: f64 = 3.0;

/// How far forward of the head's own skin the part of numbers `n` stands at each of `squares`, in millimetres, and then how much
/// steeper it climbs there, up the face and across it.
fn gaps(n: &[f64; N], skin: &Field, edge: Edge, squares: &[usize], marks: &Marks) -> (Vec<f64>, Vec<f64>) {
    let built = part(n, skin, edge, [false; 4]);
    let field = Field::of(&built.points, &built.triangles, None);
    let stands = squares.iter().map(|&at| if field.z[at] > f64::MIN { (field.z[at] - skin.z[at]).clamp(-8.0, 8.0) } else { 0.0 }).collect();
    let mut slopes = Vec::with_capacity(2 * squares.len());
    for step in [skin.w, 1] {
        for &at in squares {
            let slope = |f: &Field| {
                if at < step || at + step >= f.z.len() || f.z[at - step] == f64::MIN || f.z[at + step] == f64::MIN {
                    return None;
                }
                Some(((f.z[at + step] - f.z[at - step]) / (2.0 * CELL)).clamp(-2.5, 2.5))
            };
            slopes.push(match (slope(&field), slope(skin)) {
                (Some(a), Some(b)) => SLOPE * (a - b) * if step == 1 { 0.5 } else { 1.0 },
                _ => 0.0,
            });
        }
    }
    // each hard edge of the head's own lips should lie on the part's row of the same name
    if let Some(corner) = marks.corners {
        let own = built.points[built.rows[4][built.rows[4].len() - 1]];
        slopes.extend([0, 1, 2].map(|k| MARK * (own[k] - corner[k])));
    }
    for (row, points) in [(2, &marks.ridge), (3, &marks.edge), (4, &marks.line), (8, &marks.border)] {
        for p in points {
            let at = built.row_at(row, p[0]);
            slopes.extend([MARK * (at[0] - p[1]), MARK * (at[1] - p[2])]);
        }
    }
    (stands, slopes)
}

/// How much a millimetre between one of the head's hard edge points and the part's row counts for in a fit, in millimetres.
const MARK: f64 = 20.0;

fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    for i in 0..n {
        let pivot = (i..n).max_by(|&x, &y| a[x][i].abs().total_cmp(&a[y][i].abs())).unwrap();
        a.swap(i, pivot);
        b.swap(i, pivot);
        for r in i + 1..n {
            let f = a[r][i] / a[i][i];
            for c in i..n {
                a[r][c] -= f * a[i][c];
            }
            b[r] -= f * b[i];
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        x[i] = (b[i] - (i + 1..n).map(|c| a[i][c] * x[c]).sum::<f64>()) / a[i][i];
    }
    x
}

/// The numbers whose part lies nearest the head's skin over the zone, and the root mean square of what is left, in millimetres.
fn fit(skin: &Field, half: f64, free: &[usize], marks: &Marks) -> ([f64; N], f64, bool) {
    let edge = Edge::Zone(half);
    let mut first = START;
    first[0] = half - 5.0;
    first[DEPTH] = skin.at([0.0, 0.0]) - 4.0;
    if let Some(corner) = marks.corners {
        (first[0], first[HEIGHT]) = (corner[0], corner[1]);
    }
    if let Some(bow) = marks.bow {
        first[7] = bow.clamp(LEAST[7], MOST[7]);
    }
    let squares = squares(skin, &part(&first, skin, edge, [false; 4]).outline);
    // a fit can settle with the part's rows on the wrong folds of the skin, so it starts from several mouths and keeps the nearest
    // On some heads the hard edge of the line lies at the upper lip's lower edge, and on others deep in the mouth, behind an upper
    // lip that hangs in front of it. A fit tries both and keeps the nearer.
    let deep = Marks { corners: marks.corners, edge: Vec::new(), line: marks.line.iter().chain(&marks.edge).copied().collect(), border: marks.border.clone(), ridge: marks.ridge.clone(), bow: marks.bow };
    let mut best: Option<([f64; N], f64, f64, bool)> = None;
    for marks in [marks, &deep] {
        for (upper, line, lower) in [(6.0, 0.5, 8.0), (8.0, 3.0, 8.0), (4.0, 0.3, 6.0), (9.0, 1.0, 11.0), (5.0, 2.0, 5.0), (3.0, 0.2, 9.0)] {
            let mut start = first;
            (start[2], start[10], start[3]) = (upper, line, lower);
            let (n, cost, left) = fit_from(skin, edge, &squares, free, start, marks);
            if std::env::var_os("LIP_TRACE").is_some() {
                eprintln!("   {} from upper {upper} line {line} lower {lower}: cost {cost:.0}, upper lip height {:.1}, mouth line {:.1}, overhang {:.2}", if marks.edge.is_empty() { "deep" } else { "edge" }, n[2], n[10], n[13]);
            }
            if best.is_none_or(|b| cost < b.1) {
                best = Some((n, cost, left, marks.edge.is_empty()));
            }
        }
        if marks.edge.is_empty() {
            break;
        }
    }
    let (n, _, left, deep) = best.unwrap();
    (n, left, deep)
}

fn fit_from(skin: &Field, edge: Edge, squares: &[usize], free: &[usize], mut n: [f64; N], marks: &Marks) -> ([f64; N], f64, f64) {
    let all = |n: &[f64; N]| {
        let (mut stands, slopes) = gaps(n, skin, edge, squares, marks);
        stands.extend(slopes);
        stands
    };
    let cost = |n: &[f64; N]| all(n).iter().map(|g| g * g).sum::<f64>();
    let (mut now, mut damping) = (cost(&n), 1.0);
    for _ in 0..60 {
        let here = all(&n);
        let slopes: Vec<Vec<f64>> = free
            .iter()
            .map(|&k| {
                let step = if k == 7 || (12..16).contains(&k) { 0.03 } else { 0.3 };
                let (mut up, mut down) = (n, n);
                up[k] = (n[k] + step).min(MOST[k]);
                down[k] = (n[k] - step).max(LEAST[k]);
                let (a, b) = (all(&up), all(&down));
                a.iter().zip(&b).map(|(a, b)| (a - b) / (up[k] - down[k])).collect()
            })
            .collect();
        let mut moved = false;
        for _ in 0..8 {
            let a: Vec<Vec<f64>> = (0..free.len())
                .map(|i| (0..free.len()).map(|j| slopes[i].iter().zip(&slopes[j]).map(|(x, y)| x * y).sum::<f64>() * if i == j { 1.0 + damping } else { 1.0 } + if i == j { 1e-6 } else { 0.0 }).collect())
                .collect();
            let b: Vec<f64> = (0..free.len()).map(|i| -slopes[i].iter().zip(&here).map(|(x, y)| x * y).sum::<f64>()).collect();
            let step = solve(a, b);
            let mut tried = n;
            for (i, &k) in free.iter().enumerate() {
                tried[k] = (n[k] + step[i]).clamp(LEAST[k], MOST[k]);
            }
            let then = cost(&tried);
            if then < now {
                (n, now, damping, moved) = (tried, then, (damping / 3.0).max(1e-4), true);
                break;
            }
            damping *= 4.0;
        }
        if !moved {
            break;
        }
    }
    let stands = gaps(&n, skin, edge, squares, &Marks::default()).0;
    (n, now, (stands.iter().map(|g| g * g).sum::<f64>() / squares.len() as f64).sqrt())
}

/// A head's mouth as it is, or wearing `worn`, from the three cameras: smooth as the game shades it, or with flat faces and the
/// mesh's edges drawn (`wires`).
fn sheet(mouth: &Mouth, worn: Option<&Part>, wires: bool) -> image::RgbImage {
    let near = |p: &V3| p[0].abs() < 60.0 && p[1].abs() < 50.0 && p[2] > -60.0;
    // a hole a little smaller than the part, so that the head's skin laps under the part's rim
    let hole: Option<Vec<[f64; 2]>> = worn.map(|part| {
        let n = part.outline.len() as f64;
        let middle = part.outline.iter().fold([0.0, 0.0], |c, p| [c[0] + p[0] / n, c[1] + p[1] / n]);
        part.outline.iter().map(|p| [middle[0] + (p[0] - middle[0]) * 0.98, middle[1] + (p[1] - middle[1]) * 0.96]).collect()
    });
    let pictures: Vec<image::RgbImage> = views()
        .iter()
        .map(|&view| {
            let mut canvas = Canvas::new(view);
            let own: Vec<[usize; 3]> = mouth.triangles.iter().copied().filter(|t| t.iter().any(|&i| near(&mouth.points[i]))).collect();
            for t in &own {
                let normals = (!wires).then(|| t.map(|i| mouth.normals[i]));
                canvas.fill(t.map(|i| mouth.points[i]), normals, CLAY, |p| hole.as_ref().is_none_or(|hole| p[2] < -30.0 || !inside(hole, [p[0], p[1]])));
            }
            if let Some(part) = worn {
                for (k, t) in part.triangles.iter().enumerate() {
                    canvas.fill(t.map(|i| part.points[i]), (!wires).then(|| part.normals[k]), CLAY, |_| true);
                }
            }
            if wires {
                let (points, triangles) = worn.map_or((&mouth.points, &own), |part| (&part.points, &part.triangles));
                for t in triangles {
                    for k in 0..3 {
                        canvas.line(points[t[k]], points[t[(k + 1) % 3]], [70, 66, 62]);
                    }
                }
            }
            canvas.picture
        })
        .collect();
    row(&pictures)
}

/// The point of triangle `t` nearest `p`, as its shares of the triangle's corners.
fn closest(p: V3, t: [V3; 3]) -> [f64; 3] {
    let (ab, ac, ap) = (sub(t[1], t[0]), sub(t[2], t[0]), sub(p, t[0]));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return [1.0, 0.0, 0.0];
    }
    let bp = sub(p, t[1]);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return [0.0, 1.0, 0.0];
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return [1.0 - v, v, 0.0];
    }
    let cp = sub(p, t[2]);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return [0.0, 0.0, 1.0];
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return [1.0 - w, 0.0, w];
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return [0.0, 1.0 - w, w];
    }
    let den = 1.0 / (va + vb + vc);
    [1.0 - vb * den - vc * den, vb * den, vc * den]
}

/// A corner of a piece of a triangle: where it is in a picture from the front, and its shares of the triangle's three corners.
type Corner = ([f64; 2], [f64; 3]);

/// `polygon` cut by the line from `a` to `b`: what lies on its left, and what lies on its right.
fn cut(polygon: &[Corner], a: [f64; 2], b: [f64; 2]) -> (Vec<Corner>, Vec<Corner>) {
    let side = |p: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for (i, p) in polygon.iter().enumerate() {
        let q = polygon[(i + 1) % polygon.len()];
        let (dp, dq) = (side(p.0), side(q.0));
        if dp >= 0.0 {
            left.push(*p);
        }
        if dp <= 0.0 {
            right.push(*p);
        }
        if dp * dq < 0.0 {
            let t = dp / (dp - dq);
            let between = ([p.0[0] + t * (q.0[0] - p.0[0]), p.0[1] + t * (q.0[1] - p.0[1])], [0, 1, 2].map(|k| p.1[k] + t * (q.1[k] - p.1[k])));
            left.push(between);
            right.push(between);
        }
    }
    (left, right)
}

fn area(polygon: &[Corner]) -> f64 {
    (0..polygon.len()).map(|i| polygon[i].0[0] * polygon[(i + 1) % polygon.len()].0[1] - polygon[(i + 1) % polygon.len()].0[0] * polygon[i].0[1]).sum::<f64>().abs() / 2.0
}

/// A mesh's arrays as a patch of a head model holds them.
#[derive(Default)]
struct Arrays {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uv1: Vec<[f32; 2]>,
    indices: Vec<u32>,
    joints: Vec<[u16; 4]>,
    weights: Vec<[f32; 4]>,
}

impl Arrays {
    fn json(&self) -> serde_json::Value {
        serde_json::json!({ "positions": self.positions, "normals": self.normals, "uv1": self.uv1, "indices": self.indices, "joints": self.joints, "weights": self.weights })
    }
}

/// Writes the head's main skin mesh with a hole where the part goes, and the part, for the game to show (`KJK_LIP_PART`). `worn` is
/// the part to show and `fitted` the part with the head's own numbers. Each point of `worn` takes the paint and the skin weights
/// that the same point of `fitted` finds on the head, so that a part with changed numbers carries the head's paint with it.
fn bake(out: &Path, mouth: &Mouth, worn: &Part, fitted: &Part) {
    let baked = baked(mouth, worn, None, &places(mouth, fitted, [8, 16], false), None, None);
    let mut skin = baked.skin;
    skin.indices = baked.seam.into_iter().chain(baked.untouched).collect();
    let mut patch = skin.json();
    patch["node"] = serde_json::json!(baked.node);
    patch["vertices"] = serde_json::json!(baked.vertices);
    patch["part"] = baked.part.json();
    std::fs::write(out, serde_json::to_string(&patch).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", out.display()));
}

/// How far behind a part's front a triangle of the skin inside the part's outline must lie to be kept, in millimetres.
const DEEP: f64 = 1.5;

/// How much of the way toward the planes of its triangle's corners a place inside a triangle of a lip part is drawn.
const ROUND_BY: f64 = 0.75;

/// How far the head's skin laps under a lip part's rim, in millimetres.
const LAP: f64 = 0.6;
/// How far behind the line between the lips, in millimetres, the inside of the head's mouth follows a moved line in full, and from
/// how far behind it stays where it is.
const FOLLOWS: [f64; 2] = [6.0, 16.0];
/// The same for how far over or under the line the inside of the mouth lies.
const BESIDE: [f64; 2] = [5.0, 11.0];

/// How far under the line of a picture's mouth corners the paint of the skin beside a narrower mouth lies, as a share of how
/// far out it lies.
const UNDER_CREASE: f64 = 0.35;

/// How far outside a face's painted lips the paint of the skin next to the part's lips lies at least, in the texture's own units.
const CLEAR: f64 = 10.0 / OUTLINE_PIXELS;

/// A head's skin cut open for a part, and the part.
struct Baked {
    /// The skin's own vertices, then those the cut added.
    skin: Arrays,
    /// The skin's triangles that the cut left as they were, and those it made, as indices into `skin`.
    untouched: Vec<u32>,
    seam: Vec<u32>,
    part: Arrays,
    /// The name of the skin mesh's node and how many vertices the mesh had.
    node: String,
    vertices: usize,
    /// For each of `skin`'s vertices, the skin's own vertices it was made from and their shares.
    from: Vec<Vec<(usize, f64)>>,
    /// How far each of the skin's own vertices lies behind the part's line between the lips, in millimetres, and whether it lies
    /// inside the part's outline seen from the front and more than `IN_MOUTH` behind the part.
    behind: Vec<f64>,
    in_hole: Vec<bool>,
}

/// Where `part`'s line between the lips lies at `x` across the mouth: its height and how far forward it is.
fn line_of(part: &Part, x: f64) -> [f64; 2] {
    let line: Vec<V3> = part.rows[4].iter().map(|&i| part.points[i]).collect();
    let x = x.clamp(line[0][0], line[line.len() - 1][0]);
    let span = line.windows(2).find(|w| w[1][0] >= x).unwrap();
    let along = (x - span[0][0]) / (span[1][0] - span[0][0]).max(1e-9);
    [span[0][1] + (span[1][1] - span[0][1]) * along, span[0][2] + (span[1][2] - span[0][2]) * along]
}

/// The lip that point `point` of `part` follows in a triangle of strip `strip`: the upper lip (false), the lower lip (true), or
/// the skin as it lies there.
fn lip_of(part: &Part, point: usize, strip: usize) -> Option<bool> {
    let on = |row: usize| part.rows[row].contains(&point);
    match () {
        () if on(2) && on(8) => None,
        () if on(4) => Some(strip >= 4),
        () if on(2) || on(3) => Some(false),
        () if (5..=8).any(on) => Some(true),
        () => None,
    }
}

/// How many small triangles each side of a triangle of strip `strip` is cut into for its paint. The two strips between the lips
/// take the second of `fine`, since two patches of the texture meet on them.
fn finer(fine: [usize; 2], strip: usize) -> usize {
    if strip == 3 || strip == 4 { fine[1] } else { fine[0] }
}

/// The small triangles of a triangle whose sides are cut into `finer`: each one's corners, counted in steps along two sides.
fn small(finer: usize) -> Vec<[(usize, usize); 3]> {
    let mut all = Vec::new();
    for i in 0..finer {
        for j in 0..finer - i {
            all.push([(i, j), (i + 1, j), (i, j + 1)]);
            if i + j + 1 < finer {
                all.push([(i + 1, j), (i + 1, j + 1), (i, j + 1)]);
            }
        }
    }
    all
}

/// A place on a head's skin: three of its vertices and the share of each.
type Place = [(usize, f64); 3];

/// The lips as a face's picture paints them, in the texture's own units: the upper lip's ridge, the line between the lips, the
/// lower lip's upper edge and its border, each from the picture's left corner of the mouth to its right corner.
#[derive(Clone)]
pub(crate) struct Outline {
    ridge: Vec<[f64; 2]>,
    line: Vec<[f64; 2]>,
    /// Where the painted lower lip begins, just under the line.
    lower: Vec<[f64; 2]>,
    border: Vec<[f64; 2]>,
    /// How far along the ridge the two peaks of the painted Cupid's bow lie, from 0 at the picture's left corner to 1 at its right.
    peaks: [f64; 2],
}

impl Outline {
    /// How far from the middle of the mouth the painted Cupid's bow peaks lie, as a share of half the mouth's width: the mean of
    /// the two.
    fn bow(&self) -> f64 {
        self.peaks[1] - self.peaks[0]
    }

    /// How far along the painted lips the column of a part lies that is `across` the part, from 0 at the picture's left corner
    /// to 1 at its right, when the part's Cupid's bow peaks lie `bow` from its middle, as a share of half its width. The painted
    /// peaks lie on the part's peaks, and the paint between is spread evenly.
    fn along(&self, across: f64, bow: f64) -> f64 {
        let from_middle = (2.0 * across - 1.0).abs();
        let peak = if across < 0.5 { 0.5 - self.peaks[0] } else { self.peaks[1] - 0.5 };
        let painted = if from_middle <= bow { from_middle / bow * peak } else { peak + (from_middle - bow) / (1.0 - bow) * (0.5 - peak) };
        if across < 0.5 { 0.5 - painted } else { 0.5 + painted }
    }

    /// The place `along` of the way from `line`'s first point to its last, counted in points.
    fn at(line: &[[f64; 2]], along: f64) -> [f64; 2] {
        let at = along.clamp(0.0, 1.0) * (line.len() - 1) as f64;
        let (a, b) = (line[at.floor() as usize], line[(at.floor() as usize + 1).min(line.len() - 1)]);
        [a[0] + (b[0] - a[0]) * at.fract(), a[1] + (b[1] - a[1]) * at.fract()]
    }
}

/// The painted lips of each face's picture, and their mean (`lip_outline.json` in the kit's folder).
pub(crate) struct Outlines {
    faces: BTreeMap<String, Outline>,
    mean: Outline,
}

impl Outlines {
    /// The outlines kept in `path`, which gives them in pixels of a picture `OUTLINE_PIXELS` wide. A face whose outline is not
    /// marked as good is left out. The lines of an outline are made to meet at the corners.
    pub(crate) fn read(path: &Path) -> Result<Outlines, String> {
        let wrong = || format!("{} is not a file of lip outlines", path.display());
        let kept: serde_json::Value = serde_json::from_slice(&std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?).map_err(|e| format!("{}: {e}", path.display()))?;
        let line = |v: &serde_json::Value| -> Option<Vec<[f64; 2]>> {
            let points: Vec<[f64; 2]> = v.as_array()?.iter().map(|p| Some([p[0].as_f64()? / OUTLINE_PIXELS, p[1].as_f64()? / OUTLINE_PIXELS])).collect::<Option<_>>()?;
            (points.len() >= 3).then_some(points)
        };
        let outline = |v: &serde_json::Value| -> Option<Outline> {
            let (mut ridge, mut line_, mut border) = (line(&v["ridge"])?, line(&v["line"])?, line(&v["border"])?);
            let mut lower = line(&v["lower edge"]).unwrap_or_else(|| line_.clone());
            let corners = line(&v["corners"]).filter(|c| c.len() == 2).unwrap_or_else(|| vec![line_[0], line_[line_.len() - 1]]);
            for points in [&mut ridge, &mut line_, &mut lower, &mut border] {
                let last = points.len() - 1;
                (points[0], points[last]) = (corners[0], corners[1]);
            }
            // each peak of the Cupid's bow is the ridge's highest point between a fifth and a half of the way across, on its side
            let last = (ridge.len() - 1) as f64;
            let peak = |from: f64, to: f64| {
                let within = (0..ridge.len()).filter(|&i| (from..=to).contains(&(i as f64 / last)));
                within.min_by(|&a, &b| ridge[a][1].total_cmp(&ridge[b][1])).map_or((from + to) / 2.0, |i| i as f64 / last)
            };
            let peaks = [peak(0.2, 0.45), peak(0.55, 0.8)];
            Some(Outline { ridge, line: line_, lower, border, peaks })
        };
        let faces = kept["faces"].as_object().ok_or_else(wrong)?.iter().filter(|(_, v)| v["good"].as_bool() == Some(true)).filter_map(|(face, v)| Some((face.clone(), outline(v)?))).collect();
        Ok(Outlines { faces, mean: outline(&kept["mean of the good faces"]).ok_or_else(wrong)? })
    }

    /// The painted lips of face `face`, or the mean of the faces when that face's outline is not known.
    pub(crate) fn of(&self, face: &str) -> &Outline {
        self.faces.get(face).unwrap_or(&self.mean)
    }

    /// The mean of the faces' painted lips.
    pub(crate) fn mean(&self) -> &Outline {
        &self.mean
    }
}

/// How far above the painted line between the lips the dark crease of a painted mouth reaches, in the texture's own units.
const CREASE: f64 = 6.0 / OUTLINE_PIXELS;

/// How wide the picture is that `lip_outline.json` counts its pixels in.
const OUTLINE_PIXELS: f64 = 2048.0;

/// Where the place `uv` of the texture lies on the mouth's skin, if a triangle near the mouth is painted there.
fn on_skin(mouth: &Mouth, uv: [f64; 2]) -> Option<V3> {
    mouth.triangles.iter().find_map(|t| {
        let p = t.map(|i| mouth.points[i]);
        if !p.iter().any(|p| p[0].abs() < 45.0 && p[1].abs() < 35.0 && p[2] > -30.0) {
            return None;
        }
        let c = t.map(|i| mouth.model.meshes[mouth.source[i].0].uv1[mouth.source[i].1].map(f64::from));
        let den = (c[1][1] - c[2][1]) * (c[0][0] - c[2][0]) + (c[2][0] - c[1][0]) * (c[0][1] - c[2][1]);
        if den.abs() < 1e-12 {
            return None;
        }
        let u = ((c[1][1] - c[2][1]) * (uv[0] - c[2][0]) + (c[2][0] - c[1][0]) * (uv[1] - c[2][1])) / den;
        let v = ((c[2][1] - c[0][1]) * (uv[0] - c[2][0]) + (c[0][0] - c[2][0]) * (uv[1] - c[2][1])) / den;
        let w = 1.0 - u - v;
        (u >= -1e-9 && v >= -1e-9 && w >= -1e-9).then(|| add(add(scale(p[0], u), scale(p[1], v)), scale(p[2], w)))
    })
}

/// How a part's lips take a face's painted lips: the face's outline, how far across the mouth each column of the part's points
/// lies on it, from 0 at one corner to 1 at the other, and how far down the painted lower lip its crest lies.
struct Painted<'a> {
    outline: &'a Outline,
    /// The mean of the faces' painted lips, which the part's places on the head's skin were found with, and how far from its
    /// middle the Cupid's bow peaks of the part lay that they were found with.
    mean: &'a Outline,
    kept_bow: f64,
    across: Vec<f64>,
    /// How far from the part's middle its Cupid's bow peaks lie, as a share of half its width.
    bow: f64,
    /// How wide the head's own mouth is from its middle to a corner, in millimetres.
    own_width: f64,
    crest: f64,
}

/// Where a lip part lies on a head's own skin. A part with other numbers takes its paint and its skin weights from the same
/// places, so that it carries the head's paint with it.
pub(crate) struct Places {
    /// How finely the part's triangles are cut for their paint (`finer`).
    fine: [usize; 2],
    /// The place whose skin weights each point of the part takes, for each lip it follows (`lip_of`).
    held: BTreeMap<(usize, Option<bool>), Place>,
    /// The place whose paint each corner of each small triangle takes, in the order `baked` makes them.
    paint: Vec<[Place; 3]>,
    /// The skin's triangles that other skin hides from the front.
    hidden: std::collections::BTreeSet<[usize; 3]>,
    /// How many vertices the skin has.
    vertices: usize,
}

/// Where the part `fitted`, which has the head's own numbers, lies on the head's skin.
///
/// The part takes the head's paint as a picture from the front shows it. Each of its triangles is cut into small ones. A small
/// one takes the paint of the skin that a ray from the front meets first at its place: skin of the upper lip for the upper lip
/// and what lies under it, skin of the lower lip for the lower lip and its top, any skin for the rest. Where no such skin is
/// met, it takes the paint of the nearest. All three of its corners are painted on one patch of the texture.
///
/// The part's points take the head's skin weights. A point of the ridge or of the upper lip's edge follows the upper lip, and a
/// point of the crest or of the border the lower lip. A point of the line between the lips follows both: the upper lip in the
/// triangles over it, the lower lip in the triangles under it, which is where the mouth opens. The corners of the mouth and
/// the points on the skin follow the skin as it lies there.
///
/// On a skin whose face and lips are painted on one patch of the texture (`one_patch`), all the paint comes from that patch, the
/// largest round the mouth.
fn places(mouth: &Mouth, fitted: &Part, fine: [usize; 2], one_patch: bool) -> Places {
    let model = &mouth.model;
    let mut counts: BTreeMap<usize, usize> = BTreeMap::new();
    for (mesh, _) in &mouth.source {
        *counts.entry(*mesh).or_default() += 1;
    }
    let main = *counts.iter().max_by_key(|(_, n)| **n).expect("a skin mesh").0;
    let first = mouth.source.iter().position(|(mesh, _)| *mesh == main).unwrap();
    let mesh = &model.meshes[main];
    let skin = mesh.skin.as_ref().unwrap();
    let count = mesh.positions.len();
    let at = |local: usize| mouth.points[first + local];
    let triangles: Vec<[usize; 3]> = mesh.indices.as_chunks::<3>().0.iter().map(|t| t.map(|i| i as usize)).collect();

    // each of the skin's vertices' share of the jaw and the bones it carries: what the lower lip follows
    let carried: Vec<bool> = (0..model.nodes.len())
        .map(|b| {
            let mut at = Some(b);
            while let Some(i) = at {
                if model.nodes[i].name.eq_ignore_ascii_case("f_jaw_g") {
                    return true;
                }
                at = model.nodes[i].parent;
            }
            false
        })
        .collect();
    let jaw: Vec<f64> = (0..count).map(|v| (0..4).filter(|&k| skin.joints.get(usize::from(skin.vertex_joints[v][k])).is_some_and(|&j| carried[j])).map(|k| f64::from(skin.vertex_weights[v][k])).sum()).collect();
    // Which lip a triangle of the skin belongs to. Its vertices' share of the jaw's bones counts for the lower lip, and their share
    // of the upper lip's bone for the upper lip. Near a corner of the mouth both lips follow the corner's bone alone, so there the
    // triangle's place decides: under the part's line between the lips, or over it.
    let upper_share: Vec<f64> = (0..count).map(|v| (0..4).filter(|&k| skin.joints.get(usize::from(skin.vertex_joints[v][k])).is_some_and(|&j| model.nodes[j].name.eq_ignore_ascii_case("f_um_g"))).map(|k| f64::from(skin.vertex_weights[v][k])).sum()).collect();
    let is_lower = |t: &[usize; 3]| -> bool {
        let (lower, upper) = (t.iter().map(|&i| jaw[i]).sum::<f64>() / 3.0, t.iter().map(|&i| upper_share[i]).sum::<f64>() / 3.0);
        if (lower - upper).abs() > 0.05 {
            return lower > upper;
        }
        let centre = scale(t.iter().fold([0.0; 3], |c, &i| add(c, at(i))), 1.0 / 3.0);
        centre[1] < line_of(fitted, centre[0])[0]
    };
    // Two triangles are painted on one patch of the texture if they share a vertex, or two vertices at one place of the skin and
    // one place of the texture, which is how a model keeps a hard edge. Paint must not be spread from one patch to another.
    let mut patch_of: Vec<usize> = (0..count).collect();
    fn root(patch_of: &mut [usize], mut v: usize) -> usize {
        while patch_of[v] != v {
            patch_of[v] = patch_of[patch_of[v]];
            v = patch_of[v];
        }
        v
    }
    for t in &triangles {
        let a = root(&mut patch_of, t[0]);
        for &v in &t[1..] {
            let b = root(&mut patch_of, v);
            patch_of[b] = a;
        }
    }
    let mut placed: BTreeMap<([i64; 3], [i64; 2]), usize> = BTreeMap::new();
    for v in 0..count {
        let key = (at(v).map(|x| (x * 1000.0).round() as i64), mesh.uv1[v].map(|x| (f64::from(x) * 20000.0).round() as i64));
        let other = *placed.entry(key).or_insert(v);
        let (a, b) = (root(&mut patch_of, other), root(&mut patch_of, v));
        patch_of[b] = a;
    }
    /// What a triangle of the head's skin round the mouth is: its vertices, whether it is the lower lip's, its patch of the texture,
    /// and whether it lies inside the mouth.
    struct Near {
        t: [usize; 3],
        lower: bool,
        patch: usize,
        inside: bool,
    }
    let mut near: Vec<Near> = triangles
        .iter()
        .filter(|t| t.iter().any(|&i| at(i)[0].abs() < 45.0 && at(i)[1].abs() < 35.0 && at(i)[2] > -30.0))
        .map(|t| Near { t: *t, lower: is_lower(t), patch: root(&mut patch_of, t[0]), inside: false })
        .collect();
    let faces_front = |t: &[usize; 3]| t.iter().map(|&i| mouth.normals[first + i][2]).sum::<f64>() > 0.15;
    // where a ray from the front at `p` meets a triangle: how far forward, and the shares of its three vertices
    let met = |t: &[usize; 3], p: [f64; 2]| -> Option<(f64, [f64; 3])> {
        let c = t.map(at);
        let den = (c[1][1] - c[2][1]) * (c[0][0] - c[2][0]) + (c[2][0] - c[1][0]) * (c[0][1] - c[2][1]);
        if den.abs() < 1e-9 {
            return None;
        }
        let u = ((c[1][1] - c[2][1]) * (p[0] - c[2][0]) + (c[2][0] - c[1][0]) * (p[1] - c[2][1])) / den;
        let v = ((c[2][1] - c[0][1]) * (p[0] - c[2][0]) + (c[0][0] - c[2][0]) * (p[1] - c[2][1])) / den;
        let w = 1.0 - u - v;
        (u >= -1e-9 && v >= -1e-9 && w >= -1e-9).then(|| (u * c[0][2] + v * c[1][2] + w * c[2][2], [u, v, w]))
    };
    // A triangle lies inside the mouth if it faces away from the front, or if skin of its own lip stands more than a millimetre in
    // front of it: gums, teeth and the walls of the mouth. A triangle is hidden if any skin stands in front of it, which adds the
    // top of a lower lip under the upper lip.
    let behind = |k: usize, same_lip: bool| -> bool {
        let corners = near[k].t.map(at);
        let centre = scale(corners.iter().fold([0.0; 3], |c, p| add(c, *p)), 1.0 / 3.0);
        !faces_front(&near[k].t) || near.iter().filter(|o| !same_lip || o.lower == near[k].lower).filter_map(|o| met(&o.t, [centre[0], centre[1]])).any(|(z, _)| z > centre[2] + 1.0)
    };
    let inside_mouth: Vec<bool> = (0..near.len()).map(|k| behind(k, true)).collect();
    let hidden: BTreeMap<[usize; 3], bool> = (0..near.len()).map(|k| (near[k].t, behind(k, false))).collect();
    for (entry, inside) in near.iter_mut().zip(inside_mouth) {
        entry.inside = inside;
    }
    bevy::log::debug!(target: "ui", head = %mouth.name, inside = near.iter().filter(|n| n.inside).count(), near = near.len(), "triangles round the mouth that lie inside it");
    let mut patch_size: BTreeMap<usize, usize> = BTreeMap::new();
    for n in &near {
        *patch_size.entry(n.patch).or_default() += 1;
    }
    // The skin a ray from the front at `p` meets first, on that lip if one is given and on `patch` of the texture if one is given.
    // Where two patches lie on each other, as under a lip that a model folds with a few triangles of their own, the larger is met.
    let front = |p: [f64; 2], lower: Option<bool>, patch: Option<usize>| -> Option<(usize, Vec<(usize, f64)>)> {
        let met: Vec<(f64, usize, Vec<(usize, f64)>)> = near
            .iter()
            .filter(|n| !n.inside && lower.is_none_or(|l| l == n.lower) && patch.is_none_or(|p| p == n.patch))
            .filter_map(|n| met(&n.t, p).map(|(z, share)| (z, n.patch, vec![(n.t[0], share[0]), (n.t[1], share[1]), (n.t[2], share[2])])))
            .collect();
        let first = met.iter().map(|m| m.0).fold(f64::MIN, f64::max);
        met.into_iter().filter(|m| m.0 > first - 0.3).max_by(|a, b| patch_size[&a.1].cmp(&patch_size[&b.1]).then(a.0.total_cmp(&b.0))).map(|(_, patch, shares)| (patch, shares))
    };
    // the point of the head's skin nearest `p`, with the same choices
    let nearest = |p: V3, lower: Option<bool>, patch: Option<usize>| -> (usize, Vec<(usize, f64)>) {
        let (mut best, mut found, mut shares) = (f64::MAX, 0, Vec::new());
        for n in near.iter().filter(|n| !n.inside && lower.is_none_or(|l| l == n.lower) && patch.is_none_or(|p| p == n.patch)) {
            let corners = n.t.map(at);
            let share = closest(p, corners);
            let q = (0..3).fold([0.0; 3], |q, j| add(q, scale(corners[j], share[j])));
            let d = dot(sub(q, p), sub(q, p));
            if d < best {
                (best, found, shares) = (d, n.patch, vec![(n.t[0], share[0]), (n.t[1], share[1]), (n.t[2], share[2])]);
            }
        }
        (found, shares)
    };

    let place_of = |shares: Vec<(usize, f64)>| -> Place { [shares[0], shares[1], shares[2]] };
    let main = one_patch.then(|| patch_size.iter().max_by_key(|(_, size)| **size).map_or(0, |(patch, _)| *patch));
    let mut held: BTreeMap<(usize, Option<bool>), Place> = BTreeMap::new();
    for (t, &strip) in fitted.triangles.iter().zip(&fitted.strips) {
        for &point in t {
            let lip = lip_of(fitted, point, strip);
            let p = fitted.points[point];
            held.entry((point, lip)).or_insert_with(|| {
                place_of(match lip {
                    Some(_) => nearest(p, lip, None).1,
                    None => front([p[0], p[1]], None, main).map_or_else(|| nearest(p, None, main).1, |met| met.1),
                })
            });
        }
    }
    if std::env::var("LIP_WEIGHTS").is_ok() {
        let bones = |shares: &[(usize, f64)]| -> String {
            let mut by: BTreeMap<String, f64> = BTreeMap::new();
            for (v, w) in shares {
                for k in 0..4 {
                    let joint = skin.joints.get(usize::from(skin.vertex_joints[*v][k])).copied().unwrap_or(0);
                    *by.entry(model.nodes[joint].name.to_ascii_lowercase()).or_default() += w * f64::from(skin.vertex_weights[*v][k]);
                }
            }
            by.into_iter().filter(|(_, w)| *w > 0.02).map(|(name, w)| format!("{name} {w:.2}")).collect::<Vec<_>>().join(", ")
        };
        for (row, lip) in [(3, Some(false)), (4, Some(false)), (4, Some(true)), (5, Some(true)), (6, Some(true)), (7, Some(true)), (8, Some(true))] {
            for &point in &fitted.rows[row] {
                if let Some(shares) = held.get(&(point, lip)) {
                    let p = fitted.points[point];
                    eprintln!("  row {row} {} x {:6.1} y {:5.1} z {:5.1}: {}", if lip == Some(true) { "lower" } else { "upper" }, p[0], p[1], p[2], bones(shares));
                }
            }
        }
    }
    let winds: f64 = near.iter().map(|n| dot(cross(sub(at(n.t[1]), at(n.t[0])), sub(at(n.t[2]), at(n.t[0]))), mouth.normals[first + n.t[0]])).sum();
    let order = if winds > 0.0 { [0, 2, 1] } else { [0, 1, 2] };
    let mut paint = Vec::new();
    for (t, &strip) in fitted.triangles.iter().zip(&fitted.strips) {
        // the lips' own strips keep to their lip; the skin over the ridge and under the border is the head's skin as it lies there
        let lower = (2..=7).contains(&strip).then_some(strip >= 4);
        let finer = finer(fine, strip);
        let was = |(i, j): (usize, usize)| -> V3 {
            let (a, b) = (i as f64 / finer as f64, j as f64 / finer as f64);
            let share = [1.0 - a - b, a, b];
            (0..3).fold([0.0; 3], |s, c| add(s, scale(fitted.points[t[order[c]]], share[c])))
        };
        for corners in small(finer) {
            let corners = corners.map(was);
            let centre = scale(corners.iter().fold([0.0; 3], |c, p| add(c, *p)), 1.0 / 3.0);
            let patch = main.unwrap_or_else(|| front([centre[0], centre[1]], lower, None).map_or_else(|| nearest(centre, lower, None).0, |met| met.0));
            paint.push(corners.map(|was| place_of(front([was[0], was[1]], lower, Some(patch)).map_or_else(|| nearest(was, lower, Some(patch)).1, |met| met.1))));
        }
    }
    Places { fine, held, paint, hidden: hidden.into_iter().filter(|(_, hidden)| *hidden).map(|(t, _)| t).collect(), vertices: count }
}

/// The head's skin that shows from the front: its triangles that face the front and that `hidden` does not list.
struct Shown<'a> {
    mouth: &'a Mouth,
    /// The place of the skin mesh's first vertex among the mouth's points.
    first: usize,
    triangles: Vec<[usize; 3]>,
}

impl Shown<'_> {
    fn of<'a>(mouth: &'a Mouth, hidden: &std::collections::BTreeSet<[usize; 3]>) -> Shown<'a> {
        let mut counts: BTreeMap<usize, usize> = BTreeMap::new();
        for (mesh, _) in &mouth.source {
            *counts.entry(*mesh).or_default() += 1;
        }
        let main = *counts.iter().max_by_key(|(_, n)| **n).expect("a skin mesh").0;
        let first = mouth.source.iter().position(|(mesh, _)| *mesh == main).unwrap();
        let count = mouth.model.meshes[main].positions.len();
        let triangles = mouth
            .triangles
            .iter()
            .filter(|t| t.iter().all(|i| (first..first + count).contains(i)))
            .map(|t| t.map(|i| i - first))
            .filter(|t| !hidden.contains(t) && t.iter().map(|&i| mouth.normals[first + i][2]).sum::<f64>() > 0.15 && t.iter().any(|&i| mouth.points[first + i][2] > -30.0))
            .collect();
        Shown { mouth, first, triangles }
    }

    /// The skin a ray from the front meets first at `p`.
    fn at(&self, p: [f64; 2]) -> Option<Place> {
        let mut met: Option<(f64, Place)> = None;
        for t in &self.triangles {
            let c = t.map(|i| self.mouth.points[self.first + i]);
            if c.iter().all(|c| c[0] < p[0]) || c.iter().all(|c| c[0] > p[0]) || c.iter().all(|c| c[1] < p[1]) || c.iter().all(|c| c[1] > p[1]) {
                continue;
            }
            let den = (c[1][1] - c[2][1]) * (c[0][0] - c[2][0]) + (c[2][0] - c[1][0]) * (c[0][1] - c[2][1]);
            if den.abs() < 1e-9 {
                continue;
            }
            let u = ((c[1][1] - c[2][1]) * (p[0] - c[2][0]) + (c[2][0] - c[1][0]) * (p[1] - c[2][1])) / den;
            let v = ((c[2][1] - c[0][1]) * (p[0] - c[2][0]) + (c[0][0] - c[2][0]) * (p[1] - c[2][1])) / den;
            let w = 1.0 - u - v;
            let z = u * c[0][2] + v * c[1][2] + w * c[2][2];
            if u >= -1e-9 && v >= -1e-9 && w >= -1e-9 && met.as_ref().is_none_or(|(front, _)| z > *front) {
                met = Some((z, [(t[0], u), (t[1], v), (t[2], w)]));
            }
        }
        met.map(|(_, place)| place)
    }
}

/// Where the points of `part` that lie on the head's skin are on it now: the two rows over the lips, the rim under them and the
/// two points past the corners. A part whose zone is not the one its kept places were found with takes these places for those
/// points. Each is the skin a ray from the front meets first, of the skin that `hidden` does not list.
fn found_on_skin(mouth: &Mouth, hidden: &std::collections::BTreeSet<[usize; 3]>, part: &Part) -> BTreeMap<usize, Place> {
    let shown = Shown::of(mouth, hidden);
    let points = part.rows[0].iter().chain(&part.rows[1]).chain(&part.rows[10]).copied().chain([part.points.len() - 2, part.points.len() - 1]);
    points.filter_map(|point| shown.at([part.points[point][0], part.points[point][1]]).map(|place| (point, place))).collect()
}

/// The head's skin cut open for the part `worn`, and the part, which takes its paint and its skin weights from `places`. With
/// `found`, the part's points on the skin take those places instead (`found_on_skin`), and the two strips of skin take their
/// paint from their points' places.
///
/// With `painted`, the part's lips take the paint of a face's painted lips instead: the ridge takes the painted ridge, the upper
/// lip's lower edge takes the top of the painted crease, the line takes the painted line, and the lower border takes the painted
/// border. Only the two outer strips,
/// which lie on the skin, keep the paint of their places.
fn baked(mouth: &Mouth, worn: &Part, own: Option<&Part>, places: &Places, painted: Option<&Painted>, found: Option<&BTreeMap<usize, Place>>) -> Baked {
    let model = &mouth.model;
    let mut counts: BTreeMap<usize, usize> = BTreeMap::new();
    for (mesh, _) in &mouth.source {
        *counts.entry(*mesh).or_default() += 1;
    }
    let main = *counts.iter().max_by_key(|(_, n)| **n).expect("a skin mesh").0;
    let first = mouth.source.iter().position(|(mesh, _)| *mesh == main).unwrap();
    let mesh = &model.meshes[main];
    let skin = mesh.skin.as_ref().unwrap();
    let count = mesh.positions.len();
    let at = |local: usize| mouth.points[first + local];
    let triangles: Vec<[usize; 3]> = mesh.indices.as_chunks::<3>().0.iter().map(|t| t.map(|i| i as usize)).collect();

    // what a point between vertices of the mesh takes from them
    let mixed = |shares: &[(usize, f64)]| -> ([f32; 3], [f32; 3], [f32; 2], [u16; 4], [f32; 4]) {
        let sum3 = |of: &dyn Fn(usize) -> [f32; 3]| shares.iter().fold([0.0f64; 3], |s, (v, w)| [0, 1, 2].map(|k| s[k] + w * f64::from(of(*v)[k])));
        let position = sum3(&|v| mesh.positions[v]).map(|x| x as f32);
        let normal = unit(sum3(&|v| mesh.normals[v])).map(|x| x as f32);
        let uv = shares.iter().fold([0.0f64; 2], |s, (v, w)| [0, 1].map(|k| s[k] + w * f64::from(mesh.uv1[*v][k]))).map(|x| x as f32);
        let mut slots: BTreeMap<u16, f64> = BTreeMap::new();
        for (v, w) in shares {
            for k in 0..4 {
                *slots.entry(skin.vertex_joints[*v][k]).or_default() += w * f64::from(skin.vertex_weights[*v][k]);
            }
        }
        let mut strongest: Vec<(u16, f64)> = slots.into_iter().filter(|(_, w)| *w > 0.0).collect();
        strongest.sort_by(|a, b| b.1.total_cmp(&a.1));
        strongest.truncate(4);
        let total: f64 = strongest.iter().map(|s| s.1).sum();
        let (mut joints, mut weights) = ([strongest[0].0; 4], [0.0f32; 4]);
        for (k, (slot, w)) in strongest.iter().enumerate() {
            (joints[k], weights[k]) = (*slot, (w / total) as f32);
        }
        (position, normal, uv, joints, weights)
    };

    // the part's points go back into the mesh's own space: out of the mouth's frame, then out of the mesh's node
    let [origin, across, up, forward] = mouth.frame;
    let world = &model.nodes[mesh.node].world;
    let (turn, shift) = ([0, 1, 2].map(|r| [0, 1, 2].map(|c| f64::from(world[r][c]))), [0, 1, 2].map(|r| f64::from(world[r][3])));
    let into_node = |v: V3| [0, 1, 2].map(|c| (0..3).map(|r| turn[r][c] * v[r]).sum::<f64>());
    let direction = |v: V3| into_node(add(add(scale(across, v[0]), scale(up, v[1])), scale(forward, v[2])));
    let place_in_node = |p: V3| into_node(sub(add(origin, scale(add(add(scale(across, p[0]), scale(up, p[1])), scale(forward, p[2])), 0.001)), shift));
    let back = place_in_node(at(0)).map(|x| x as f32);
    assert!((0..3).all(|k| (back[k] - mesh.positions[0][k]).abs() < 1e-4), "the mesh's node turns and moves its vertices and no more");

    // The hole: the part's rim, wound to the left and drawn in by `LAP`, so that the head's skin laps under the part. The lap is
    // narrow, because the skin it keeps shows in front of a part that lies behind the skin's own shape.
    let mut rim = worn.outline.clone();
    let turn: f64 = (0..rim.len()).map(|i| rim[i][0] * rim[(i + 1) % rim.len()][1] - rim[(i + 1) % rim.len()][0] * rim[i][1]).sum();
    if turn < 0.0 {
        rim.reverse();
    }
    let inward = |from: [f64; 2], to: [f64; 2]| -> [f64; 2] {
        let along = [to[0] - from[0], to[1] - from[1]];
        let length = (along[0] * along[0] + along[1] * along[1]).sqrt().max(1e-9);
        [-along[1] / length, along[0] / length]
    };
    let hole: Vec<[f64; 2]> = (0..rim.len())
        .map(|i| {
            let (before, here, after) = (rim[(i + rim.len() - 1) % rim.len()], rim[i], rim[(i + 1) % rim.len()]);
            let (a, b) = (inward(before, here), inward(here, after));
            let both = [a[0] + b[0], a[1] + b[1]];
            let by = LAP * 2.0 / (both[0] * both[0] + both[1] * both[1]).max(0.5);
            [here[0] + both[0] * by, here[1] + both[1] * by]
        })
        .collect();

    // A vertex added on an edge of a cut triangle must also be added to the triangle on the other side of that edge, or the two
    // come apart when the bones move. An edge is known by the places of its two ends, since a model doubles its vertices along
    // hard edges and where patches of the texture meet.
    type End = [i64; 3];
    let end = |v: usize| -> End { at(v).map(|x| (x * 1000.0).round() as i64) };
    let mut added: BTreeMap<(End, End), Vec<f64>> = BTreeMap::new();
    let mut whole: Vec<[usize; 3]> = Vec::new();

    let mut cut_skin = Arrays { positions: mesh.positions.clone(), normals: mesh.normals.clone(), uv1: mesh.uv1.clone(), indices: Vec::new(), joints: skin.vertex_joints.clone(), weights: skin.vertex_weights.clone() };
    let mut from: Vec<Vec<(usize, f64)>> = (0..count).map(|v| vec![(v, 1.0)]).collect();
    let (mut dropped, mut split) = (0, 0);
    // the front of a part's lips alone: under the strips of skin round them, the head's skin has no inner side to keep
    let front_of = |part: &Part| {
        let of_lips: Vec<[usize; 3]> = part.triangles.iter().zip(&part.strips).filter(|(_, strip)| (2..=7).contains(*strip)).map(|(t, _)| *t).collect();
        Field::of(&part.points, &of_lips, None)
    };
    let front = front_of(worn);
    let own_front = own.map(front_of);
    // The whole part, with its strips of skin. A piece of the head's own mouth that stands in front of it, inside its outline, is
    // dropped. Under a small lower lip, a piece of the head's inner lower lip beside a corner stood there and showed as a dash of
    // lip colour.
    let all_of_it = Field::of(&worn.points, &worn.triangles, None);
    let in_front = |p: V3| all_of_it.covers([p[0], p[1]]) && p[2] > all_of_it.at([p[0], p[1]]);
    let deep = |front: &Field, p: V3| front.covers([p[0], p[1]]) && p[2] < front.at([p[0], p[1]]) - DEEP;
    // The head's own lips have their line where `own`'s is. Behind a part whose line lies elsewhere, the inside of the head's mouth
    // follows the line: each place moves as the line does at the same share of the way across the mouth. What lies deeper, or
    // further over or under the line, moves less. The insides of the nostrils stay.
    let line = |part: &Part| -> Vec<V3> { part.rows[4].iter().map(|&i| part.points[i]).collect() };
    let lines = own.map(|own| (line(own), line(worn)));
    let follows = |p: V3| -> V3 {
        let Some((from, to)) = &lines else { return [0.0; 3] };
        let on = |line: &[V3], x: f64| {
            let span = line.windows(2).find(|w| w[1][0] >= x).unwrap_or(&line[line.len() - 2..]);
            let along = ((x - span[0][0]) / (span[1][0] - span[0][0]).max(1e-9)).clamp(0.0, 1.0);
            add(span[0], scale(sub(span[1], span[0]), along))
        };
        let ends = |line: &[V3]| (line[0][0], line[line.len() - 1][0]);
        let ((a, b), (c, d)) = (ends(from), ends(to));
        let share = ((p[0] - a) / (b - a)).clamp(0.0, 1.0);
        let (old, new) = (on(from, a + share * (b - a)), on(to, c + share * (d - c)));
        let near = |far: f64, [all, none]: [f64; 2]| {
            let near = 1.0 - ((far - all) / (none - all)).clamp(0.0, 1.0);
            near * near * (3.0 - 2.0 * near)
        };
        scale(sub(new, old), near(old[2] - p[2], FOLLOWS) * near((p[1] - old[1]).abs(), BESIDE))
    };
    let mut followed: BTreeMap<usize, u32> = BTreeMap::new();
    for t in &triangles {
        let corners = t.map(at);
        if corners.iter().all(|p| p[2] < -30.0) || corners.iter().all(|p| !inside(&hole, [p[0], p[1]]) && (p[0].abs() > 45.0 || p[1].abs() > 35.0)) {
            whole.push(*t);
            continue;
        }
        // What lies well behind the front of the head's own lips stays whole: the lips' inner sides and the walls of the mouth,
        // which show when the mouth opens and close the gap between the part's lips and the inside of the mouth. So does what is
        // hidden behind the lips, but for what stands in front of the part's line.
        let centre = scale(corners.iter().fold([0.0; 3], |c, p| add(c, *p)), 1.0 / 3.0);
        let hidden = places.hidden.contains(t);
        if hidden || deep(own_front.as_ref().unwrap_or(&front), centre) {
            let by = t.map(|v| follows(at(v)));
            let centre = add(centre, scale(by.iter().fold([0.0; 3], |sum, by| add(sum, *by)), 1.0 / 3.0));
            let inside_hole = inside(&hole, [centre[0], centre[1]]);
            if inside_hole && in_front(centre) || hidden && inside_hole && centre[2] > line_of(worn, centre[0])[1] && !deep(&front, centre) {
                dropped += 1;
            } else if by.iter().any(|by| dot(*by, *by) > 1e-4) {
                for (v, by) in t.iter().zip(by) {
                    let at = *followed.entry(*v).or_insert_with(|| {
                        let by = direction(by);
                        cut_skin.positions.push([0, 1, 2].map(|k| mesh.positions[*v][k] + (by[k] * 0.001) as f32));
                        cut_skin.normals.push(mesh.normals[*v]);
                        cut_skin.uv1.push(mesh.uv1[*v]);
                        cut_skin.joints.push(skin.vertex_joints[*v]);
                        cut_skin.weights.push(skin.vertex_weights[*v]);
                        from.push(vec![(*v, 1.0)]);
                        (cut_skin.positions.len() - 1) as u32
                    });
                    cut_skin.indices.push(at);
                }
            } else {
                whole.push(*t);
            }
            continue;
        }
        let mut rest: Vec<Corner> = (0..3).map(|k| ([corners[k][0], corners[k][1]], [0, 1, 2].map(|j| f64::from(u8::from(j == k))))).collect();
        let mut pieces: Vec<Vec<Corner>> = Vec::new();
        for i in 0..hole.len() {
            let (left, right) = cut(&rest, hole[i], hole[(i + 1) % hole.len()]);
            if right.len() >= 3 && area(&right) > 1e-6 {
                pieces.push(right);
            }
            rest = left;
            if rest.len() < 3 || area(&rest) < 1e-6 {
                rest.clear();
                break;
            }
        }
        // a triangle the hole does not reach stays whole
        if rest.is_empty() {
            whole.push(*t);
            continue;
        }
        if pieces.is_empty() {
            dropped += 1;
        } else {
            split += 1;
        }
        for piece in pieces {
            let added: Vec<u32> = piece
                .iter()
                .map(|(_, shares)| {
                    if let Some(k) = (0..3).find(|&k| shares[k] < 1e-9 && shares[(k + 1) % 3] > 1e-6 && shares[(k + 2) % 3] > 1e-6) {
                        let (a, b) = (t[(k + 1) % 3], t[(k + 2) % 3]);
                        let (key, along) = if end(a) < end(b) { ((end(a), end(b)), shares[(k + 2) % 3]) } else { ((end(b), end(a)), shares[(k + 1) % 3]) };
                        added.entry(key).or_default().push(along);
                    }
                    let (position, normal, uv, joints, weights) = mixed(&[(t[0], shares[0]), (t[1], shares[1]), (t[2], shares[2])]);
                    cut_skin.positions.push(position);
                    cut_skin.normals.push(normal);
                    cut_skin.uv1.push(uv);
                    cut_skin.joints.push(joints);
                    cut_skin.weights.push(weights);
                    from.push(vec![(t[0], shares[0]), (t[1], shares[1]), (t[2], shares[2])]);
                    (cut_skin.positions.len() - 1) as u32
                })
                .collect();
            for v in 1..added.len() - 1 {
                cut_skin.indices.extend([added[0], added[v], added[v + 1]]);
            }
        }
    }
    // the triangles left whole take the vertices added on their edges
    fn shared(corners: [[f64; 3]; 3], on: [Vec<[f64; 3]>; 3], out: &mut Vec<[[f64; 3]; 3]>) {
        let Some(k) = (0..3).find(|&k| !on[k].is_empty()) else {
            out.push(corners);
            return;
        };
        let (a, b, c) = (corners[k], corners[(k + 1) % 3], corners[(k + 2) % 3]);
        let m = on[k][0];
        shared([a, m, c], [Vec::new(), Vec::new(), on[(k + 2) % 3].clone()], out);
        shared([m, b, c], [on[k][1..].to_vec(), on[(k + 1) % 3].clone(), Vec::new()], out);
    }
    let (mut mended, mut untouched) = (0, Vec::new());
    for t in &whole {
        let on: [Vec<[f64; 3]>; 3] = [0, 1, 2].map(|k| {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let forward = end(a) < end(b);
            let mut alongs: Vec<f64> = added.get(&if forward { (end(a), end(b)) } else { (end(b), end(a)) }).cloned().unwrap_or_default().into_iter().map(|x| if forward { x } else { 1.0 - x }).collect();
            alongs.sort_by(f64::total_cmp);
            alongs.dedup_by(|x, y| (*x - *y).abs() < 1e-7);
            alongs
                .into_iter()
                .map(|x| {
                    let mut share = [0.0; 3];
                    (share[k], share[(k + 1) % 3]) = (1.0 - x, x);
                    share
                })
                .collect()
        });
        if on.iter().all(Vec::is_empty) {
            untouched.extend(t.map(|i| i as u32));
            continue;
        }
        mended += 1;
        let mut small = Vec::new();
        shared([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], on, &mut small);
        for corners in small {
            for shares in corners {
                if let Some(k) = (0..3).find(|&k| shares[k] > 1.0 - 1e-9) {
                    cut_skin.indices.push(t[k] as u32);
                    continue;
                }
                let (position, normal, uv, joints, weights) = mixed(&[(t[0], shares[0]), (t[1], shares[1]), (t[2], shares[2])]);
                cut_skin.positions.push(position);
                cut_skin.normals.push(normal);
                cut_skin.uv1.push(uv);
                cut_skin.joints.push(joints);
                cut_skin.weights.push(weights);
                from.push(vec![(t[0], shares[0]), (t[1], shares[1]), (t[2], shares[2])]);
                cut_skin.indices.push((cut_skin.positions.len() - 1) as u32);
            }
        }
    }
    bevy::log::debug!(target: "ui", head = %mouth.name, dropped, cut = split, mended, of = triangles.len(), "the skin's triangles at the lip part's hole");

    // the skin's triangles wind one way round their normals, and the part's must wind the same
    let near: Vec<&[usize; 3]> = triangles.iter().filter(|t| t.iter().any(|&i| at(i)[0].abs() < 45.0 && at(i)[1].abs() < 35.0 && at(i)[2] > -30.0)).collect();
    let winds: f64 = near.iter().map(|t| dot(cross(sub(at(t[1]), at(t[0])), sub(at(t[2]), at(t[0]))), mouth.normals[first + t[0]])).sum();
    let order = if winds > 0.0 { [0, 2, 1] } else { [0, 1, 2] };

    // The small triangles share the points' skin weights out between their corners, so that the part stays in one piece when the
    // bones move.
    let held = |point: usize, lip: Option<bool>| found.filter(|_| lip.is_none()).and_then(|found| found.get(&point)).or_else(|| places.held.get(&(point, lip)));
    let on_skin = |point: usize| held(point, None).map(|place| mixed(place).2);
    // each point's place on the texture, and the place a point of the line takes in the triangles of the lower lip
    // how far the paint of a point next to the lips is moved from its own place
    let mut moved: BTreeMap<usize, [f32; 2]> = BTreeMap::new();
    let point_uv: Option<(Vec<[f32; 2]>, BTreeMap<usize, [f32; 2]>)> = painted.map(|painted| {
        // the picture's left may be either end of the part's rows
        let ends = (on_skin(worn.rows[0][0]), on_skin(worn.rows[0][worn.rows[0].len() - 1]));
        let turned = matches!(ends, (Some(a), Some(b)) if a[0] > b[0]);
        let mut all: Vec<[f32; 2]> = (0..worn.points.len()).map(|point| on_skin(point).unwrap_or_default()).collect();
        let mut under = BTreeMap::new();
        for row in 2..=8 {
            for (i, &point) in worn.rows[row].iter().enumerate() {
                let across = painted.across.get(i).copied().unwrap_or(0.5);
                let along = painted.outline.along(if turned { 1.0 - across } else { across }, painted.bow);
                let (ridge, line, border) = (Outline::at(&painted.outline.ridge, along), Outline::at(&painted.outline.line, along), Outline::at(&painted.outline.border, along));
                let rise = ((ridge[0] - line[0]).powi(2) + (ridge[1] - line[1]).powi(2)).sqrt().max(1e-9);
                let top = Outline::at(&painted.outline.lower, along);
                if row == 4 {
                    under.insert(point, top.map(|x| x as f32));
                }
                // The lower lip's paint is laid over its rows by the distance along the lip's surface. Laid by height, a full lower
                // lip's long top took too little of it and its front too much, and the creases bent into chevrons at the crest.
                let down = |to: usize| -> f64 {
                    let steps = |end: usize| (4..end).map(|r| sub(worn.points[worn.rows[r + 1][i]], worn.points[worn.rows[r][i]])).map(|d| dot(d, d).sqrt()).sum::<f64>();
                    let whole = steps(8);
                    let fixed = [(1.0 - LIP_ROUND) * painted.crest, painted.crest, painted.crest + LIP_ROUND * (1.0 - painted.crest)];
                    if whole > 1e-6 { steps(to) / whole } else { fixed[to - 5] }
                };
                let uv = match row {
                    2 => ridge,
                    // what lies under the upper lip, between its lower edge and the line, takes the dark crease that a picture
                    // paints just above the line
                    3 => [0, 1].map(|k| line[k] + (ridge[k] - line[k]) * (CREASE / rise).min(0.5)),
                    4 => line,
                    5..=7 => {
                        let share = down(row);
                        [0, 1].map(|k| top[k] + (border[k] - top[k]) * share)
                    }
                    _ => border,
                };
                all[point] = uv.map(|x| x as f32);
            }
        }
        // A face paints its lips a little higher or lower, wider or narrower than the mean of the faces, which the part's
        // places on our skin were found with. So the skin next to the lips, over the ridge and at the fold under the lower
        // lip, takes its paint as far from its place as the face's painted lips lie from the mean's there.
        for (row, face, mean) in [(1, &painted.outline.ridge, &painted.mean.ridge), (9, &painted.outline.border, &painted.mean.border)] {
            for (i, &point) in worn.rows[row].iter().enumerate() {
                let across = painted.across.get(i).copied().unwrap_or(0.5);
                let across = if turned { 1.0 - across } else { across };
                let (face, mean) = (Outline::at(face, painted.outline.along(across, painted.bow)), Outline::at(mean, painted.mean.along(across, painted.kept_bow)));
                let mut by = [0, 1].map(|k| face[k] - mean[k]);
                // and it lies at least `CLEAR` outside the face's painted lips, where they are as tall as that
                let line = Outline::at(&painted.outline.line, painted.outline.along(across, painted.bow));
                let out = [face[0] - line[0], face[1] - line[1]];
                let tall = (out[0] * out[0] + out[1] * out[1]).sqrt();
                if tall > 1e-9 {
                    let outside = (0..2).map(|k| (f64::from(all[point][k]) + by[k] - face[k]) * out[k] / tall).sum::<f64>();
                    let short = CLEAR.min(tall) - outside;
                    if short > 0.0 {
                        by = [0, 1].map(|k| by[k] + short * out[k] / tall);
                    }
                }
                let by = by.map(|x| x as f32);
                moved.insert(point, by);
                all[point] = [all[point][0] + by[0], all[point][1] + by[1]];
            }
        }
        // Beside a mouth narrower than the head's own, the fold lies further out than the lower lip's border over it. Its paint
        // lies as much further out on the picture, on plain skin, and not on the painted mouth's corner. It also lies a little
        // lower, clear of the crease that a picture draws on from the corner.
        let ends = (painted.outline.line[0], painted.outline.line[painted.outline.line.len() - 1]);
        let across = [ends.1[0] - ends.0[0], ends.1[1] - ends.0[1]];
        for (i, &fold) in worn.rows[9].iter().enumerate() {
            let out = (worn.points[fold][0] - worn.points[worn.rows[8][i]][0]) / (2.0 * painted.own_width) * if turned { -1.0 } else { 1.0 };
            if out.abs() > 1e-9 {
                let by = [across[0] * out - across[1] * out.abs() * UNDER_CREASE, across[1] * out + across[0] * out.abs() * UNDER_CREASE].map(|x| x as f32);
                all[fold] = [all[fold][0] + by[0], all[fold][1] + by[1]];
                let whole = moved.entry(fold).or_default();
                *whole = [whole[0] + by[0], whole[1] + by[1]];
            }
        }
        (all, under)
    });
    // The way each point faces, with no hard edge: what the part's surface is rounded by. Each triangle counts for the angle it
    // has at the point, as in the part's own normals.
    let mut facing = vec![[0.0; 3]; worn.points.len()];
    let mut lower_facing = vec![[0.0; 3]; worn.points.len()];
    for ((t, normals), &strip) in worn.triangles.iter().zip(&worn.normals).zip(&worn.strips) {
        for k in 0..3 {
            let (to, fro) = (unit(sub(worn.points[t[(k + 1) % 3]], worn.points[t[k]])), unit(sub(worn.points[t[(k + 2) % 3]], worn.points[t[k]])));
            let normal = scale(normals[k], dot(to, fro).clamp(-1.0, 1.0).acos());
            facing[t[k]] = add(facing[t[k]], normal);
            if strip >= 4 {
                lower_facing[t[k]] = add(lower_facing[t[k]], normal);
            }
        }
    }
    let facing: Vec<V3> = facing.into_iter().map(unit).collect();
    // Along the line between the lips, the top of the lower lip faces as the lower lip alone does there. Rounded by the way both
    // lips face, it stays flat, and a full lower lip is a tent with a ridge along its crest.
    let line = &worn.rows[4][1..worn.rows[4].len() - 1];
    let facing_in = |point: usize, strip: usize| if strip >= 4 && line.contains(&point) { unit(lower_facing[point]) } else { facing[point] };
    // Along the part's rim, each small corner is the head's own skin at its place: where it lies, how it faces and the bones it
    // follows. The head's skin laps under the rim by `LAP` only, and a rim that followed its few points' bones came off the skin
    // when the mouth opened.
    let shown = Shown::of(mouth, &places.hidden);
    let on_rim: Vec<bool> = worn.points.iter().map(|p| worn.outline.iter().any(|o| (o[0] - p[0]).abs() < 1e-6 && (o[1] - p[1]).abs() < 1e-6)).collect();
    let mut seats: BTreeMap<[i64; 2], Option<Place>> = BTreeMap::new();
    let mut lips = Arrays::default();
    let mut painted: Vec<usize> = Vec::new();
    let mut paint = places.paint.iter();
    for (k, t) in worn.triangles.iter().enumerate() {
        let strip = worn.strips[k];
        let finer = finer(places.fine, strip);
        // the lips' own paint, which the skin's two outer strips do not take, unless their places were found for this part
        let own = point_uv.as_ref().filter(|_| (1..=8).contains(&strip) || found.is_some());
        let mut step = |(i, j): (usize, usize)| -> (V3, V3, Vec<(usize, f64)>, Option<[f32; 2]>, [f32; 2], Option<Place>) {
            let (a, b) = (i as f64 / finer as f64, j as f64 / finer as f64);
            let share = [1.0 - a - b, a, b];
            let flat = (0..3).fold([0.0; 3], |s, c| add(s, scale(worn.points[t[order[c]]], share[c])));
            let seat = (0..3).all(|c| share[c] < 1e-9 || on_rim[t[order[c]]]).then(|| *seats.entry([flat[0], flat[1]].map(|x| (x * 1000.0).round() as i64)).or_insert_with(|| shown.at([flat[0], flat[1]]))).flatten();
            // A place inside a triangle is drawn toward the three planes that pass through the triangle's corners and face as
            // the corners do. The part's few flat triangles then make a round surface, and a full lip is no tent.
            let p = (0..3).fold(flat, |p, c| {
                let (corner, facing) = (worn.points[t[order[c]]], facing_in(t[order[c]], strip));
                add(p, scale(facing, ROUND_BY * share[c] * dot(sub(corner, flat), facing)))
            });
            let normal = (0..3).fold([0.0; 3], |s, c| add(s, scale(worn.normals[k][order[c]], share[c])));
            let follows = (0..3).flat_map(|c| held(t[order[c]], lip_of(worn, t[order[c]], strip)).expect("a place for each point").iter().map(move |(v, w)| (*v, w * share[c]))).filter(|(_, w)| *w > 0.0).collect();
            let uv = own.map(|(uv, under)| {
                let of = |point: usize| under.get(&point).filter(|_| strip >= 4).unwrap_or(&uv[point]);
                [0, 1].map(|k| (0..3).map(|c| share[c] * f64::from(of(t[order[c]])[k])).sum::<f64>() as f32)
            });
            // the strips of skin keep the paint of their places, moved as far as the paint of their points is
            let moved = [0, 1].map(|k| (0..3).map(|c| share[c] * f64::from(moved.get(&t[order[c]]).map_or(0.0, |by| by[k]))).sum::<f64>() as f32);
            (p, unit(normal), follows, uv, moved, seat)
        };
        for corners in small(finer) {
            let taken = paint.next().expect("a place for each small triangle");
            for ((p, normal, follows, own, moved, seat), place) in corners.map(&mut step).into_iter().zip(taken) {
                let uv = own.unwrap_or_else(|| {
                    let uv = mixed(place).2;
                    [uv[0] + moved[0], uv[1] + moved[1]]
                });
                let (position, normal, joints, weights) = match seat {
                    Some(seat) => {
                        let (position, normal, _, joints, weights) = mixed(&seat);
                        (position, normal, joints, weights)
                    }
                    None => {
                        let (_, _, _, joints, weights) = mixed(&follows);
                        (place_in_node(p).map(|x| x as f32), unit(direction(normal)).map(|x| x as f32), joints, weights)
                    }
                };
                lips.positions.push(position);
                lips.normals.push(normal);
                lips.uv1.push(uv);
                lips.joints.push(joints);
                lips.weights.push(weights);
                lips.indices.push((lips.positions.len() - 1) as u32);
            }
            painted.push(strip);
        }
    }
    // LIP_UV names a picture to draw of the head's paint round the mouth, with the places the part's triangles take on it
    if let (Ok(path), Some(paint)) = (std::env::var("LIP_UV"), &mouth.paint) {
        let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
        for uv in &lips.uv1 {
            for k in 0..2 {
                (low[k], high[k]) = (low[k].min(uv[k] - 0.02), high[k].max(uv[k] + 0.02));
            }
        }
        let zoom = 1000.0 / (high[0] - low[0]);
        let (w, h) = (1000u32, ((high[1] - low[1]) * zoom) as u32);
        let flipped = std::env::var("LIP_UV_FLIP").is_ok();
        let mut picture = image::RgbImage::from_fn(w, h, |x, y| {
            let (u, v) = (low[0] + x as f32 / zoom, low[1] + y as f32 / zoom);
            let v = if flipped { 1.0 - v } else { v };
            let p = paint.get_pixel(((u.rem_euclid(1.0)) * paint.width() as f32) as u32 % paint.width(), ((v.rem_euclid(1.0)) * paint.height() as f32) as u32 % paint.height());
            image::Rgb([p.0[0], p.0[1], p.0[2]])
        });
        let mut stroke = |a: [f32; 2], b: [f32; 2], tint: [u8; 3]| {
            let (a, b) = ([(a[0] - low[0]) * zoom, (a[1] - low[1]) * zoom], [(b[0] - low[0]) * zoom, (b[1] - low[1]) * zoom]);
            let steps = ((b[0] - a[0]).abs().max((b[1] - a[1]).abs()) as usize).max(1);
            for s in 0..=steps {
                let t = s as f32 / steps as f32;
                let (x, y) = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
                if x >= 0.0 && y >= 0.0 && (x as u32) < w && (y as u32) < h {
                    picture.put_pixel(x as u32, y as u32, image::Rgb(tint));
                }
            }
        };
        for t in &near {
            for k in 0..3 {
                stroke(mesh.uv1[t[k]], mesh.uv1[t[(k + 1) % 3]], [90, 90, 90]);
            }
        }
        const TINTS: [[u8; 3]; 10] = [[255, 255, 255], [255, 255, 255], [255, 220, 0], [255, 0, 255], [0, 255, 255], [0, 160, 255], [0, 255, 0], [0, 160, 0], [60, 120, 255], [255, 255, 255]];
        for (k, &strip) in painted.iter().enumerate() {
            for c in 0..3 {
                stroke(lips.uv1[3 * k + c], lips.uv1[3 * k + (c + 1) % 3], TINTS[strip]);
            }
        }
        picture.save(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    }
    bevy::log::debug!(target: "ui", head = %mouth.name, triangles = worn.triangles.len(), points = worn.points.len(), painted = painted.len(), "the lip part's triangles");
    let seam = std::mem::take(&mut cut_skin.indices);
    let behind = (0..count).map(|v| line_of(worn, at(v)[0])[1] - at(v)[2]).collect();
    let in_hole = (0..count).map(|v| inside(&hole, [at(v)[0], at(v)[1]]) && all_of_it.covers([at(v)[0], at(v)[1]]) && all_of_it.at([at(v)[0], at(v)[1]]) - at(v)[2] > IN_MOUTH).collect();
    Baked { skin: cut_skin, untouched, seam, part: lips, node: model.nodes[mesh.node].name.clone(), vertices: count, from, behind, in_hole }
}

/// Our own head's lips: the lip numbers fitted to them, whether the hard edge of their line lies deep in the mouth, and where the
/// part with those numbers lies on our skin. Every head made from our kit shares its skin's vertices, so these are found once on
/// the kit's own head and kept in the kit's folder (`lips.json`).
pub(crate) struct OurLips {
    numbers: [f64; N],
    deep: bool,
    places: Places,
}

impl OurLips {
    /// The lips kept in `path`.
    pub(crate) fn read(path: &Path) -> Result<OurLips, String> {
        let wrong = || format!("{} is not a file of our lips", path.display());
        let kept: serde_json::Value = serde_json::from_slice(&std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?).map_err(|e| format!("{}: {e}", path.display()))?;
        let floats = |v: &serde_json::Value| -> Option<Vec<f64>> { v.as_array()?.iter().map(serde_json::Value::as_f64).collect() };
        let numbers: [f64; N] = floats(&kept["numbers"]).and_then(|n| n.try_into().ok()).ok_or_else(wrong)?;
        let place = |n: &[f64]| -> Place { [0, 1, 2].map(|k| (n[2 * k] as usize, n[2 * k + 1])) };
        let lists = |name: &str, len: usize| -> Result<Vec<Vec<f64>>, String> {
            kept[name].as_array().ok_or_else(wrong)?.iter().map(|v| floats(v).filter(|n| n.len() == len).ok_or_else(wrong)).collect()
        };
        let held = lists("held", 8)?.iter().map(|n| ((n[0] as usize, [None, Some(false), Some(true)][(n[1] as usize).min(2)]), place(&n[2..]))).collect();
        let paint = lists("paint", 18)?.iter().map(|n| [0, 1, 2].map(|c| place(&n[6 * c..]))).collect();
        let hidden = lists("hidden", 3)?.iter().map(|n| [0, 1, 2].map(|k| n[k] as usize)).collect();
        let fine = floats(&kept["fine"]).filter(|f| f.len() == 2).ok_or_else(wrong)?;
        let vertices = kept["vertices"].as_u64().ok_or_else(wrong)? as usize;
        Ok(OurLips { numbers, deep: kept["deep"].as_bool().ok_or_else(wrong)?, places: Places { fine: [fine[0] as usize, fine[1] as usize], held, paint, hidden, vertices } })
    }

    /// Keeps the lips in `path`.
    pub(crate) fn write(&self, path: &Path) -> Result<(), String> {
        let share = |w: f64| (w * 1e5).round() / 1e5;
        let place = |p: &Place| -> Vec<f64> { p.iter().flat_map(|(v, w)| [*v as f64, share(*w)]).collect() };
        let held: Vec<Vec<f64>> = (self.places.held.iter()).map(|((point, lip), p)| [vec![*point as f64, match lip { None => 0.0, Some(false) => 1.0, Some(true) => 2.0 }], place(p)].concat()).collect();
        let paint: Vec<Vec<f64>> = self.places.paint.iter().map(|corners| corners.iter().flat_map(place).collect()).collect();
        let kept = serde_json::json!({
            "about": "Our own head's lips, found on the kit's own head by the game while KJK_HEAD_LIPS_OUT names this file (crates/game/src/lip_part.rs). numbers: the lip numbers fitted to our lips. held: for a point of the lip part and the lip it follows (0 the skin, 1 the upper lip, 2 the lower lip), three vertices of our skin and their shares, whose skin weights the point takes. paint: for each small triangle of the part, three such places per corner, whose place on the texture the corner takes. hidden: our skin's triangles that other skin hides from the front.",
            "numbers": self.numbers.map(|n| (n * 1e4).round() / 1e4),
            "deep": self.deep,
            "fine": self.places.fine,
            "vertices": self.places.vertices,
            "held": held,
            "paint": paint,
            "hidden": self.places.hidden,
        });
        std::fs::write(path, serde_json::to_string(&kept).map_err(|e| e.to_string())?).map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// How far under our skin's upper lip's lower edge the part's line between the lips lies, and how far behind it, in millimetres.
const MEETING: [f64; 2] = [0.3, 1.0];

/// How tall the upper lip stays at least under the dip of its Cupid's bow, in millimetres.
const THINNEST: f64 = 0.5;

/// How finely our own lip part's triangles are cut for their paint (`finer`).
const OUR_FINE: [usize; 2] = [4, 4];

/// The numbers that seat the lips on a head: how wide its mouth is, how it curves and where its corners stand, then where the
/// part stands on the face. Each head made from our kit takes its own, and its lips' shape from the lip numbers.
const SEAT: [usize; 7] = [0, 1, 8, 16, 17, 18, 19];

/// Our head's mouth, its skin as a height map, half the width of the lip part's zone on it, and where its lips' edges lie.
/// `worn` is the head model our head hangs from and `skin` our skin's mesh on it. `landmarks` is `rig_lips.json`, which lists our
/// skin's vertices at the mouth's corners.
///
/// Our skin is smooth where a lip's ridge and border should be, so its shape alone does not tell where they are. With `painted`,
/// the lips as the faces' pictures paint them, the part's ridge and lower border are held on the painted ones.
fn our_mouth(worn: &asset_odyssey::model::ModelIr, skin: &asset_odyssey::model::MeshIr, landmarks: &serde_json::Value, painted: Option<&Outline>) -> Result<(Mouth, Field, f64, Marks), String> {
    let list = |name: &str| -> Vec<usize> { landmarks[name].as_array().into_iter().flatten().filter_map(|v| v.as_u64()).map(|v| v as usize).collect() };
    let corners = list("corners");
    let [a, b] = corners[..] else { return Err("the landmarks name no two corners".into()) };
    let model = asset_odyssey::model::ModelIr { meshes: vec![skin.clone()], animations: Vec::new(), ..worn.clone() };
    // LIP_UV_PAINT names the picture of our skin that LIP_UV draws the part's places on
    let paint = std::env::var("LIP_UV_PAINT").ok().and_then(|path| image::open(path).ok()).map(|picture| picture.to_rgba8());
    let mouth = Mouth::of("our head", model, paint, Some([a, b]))?;
    let field = Field::of(&mouth.points, &mouth.triangles, Some(&mouth.normals));
    let reach = mouth.points[a][0].abs().max(mouth.points[b][0].abs());
    // Our skin's upper lip hangs in front of a gap, through which the teeth show, and its lower lip begins behind that gap. The
    // part's lips meet: its upper lip's lower edge lies where our skin's upper lip ends as a picture from the front shows it, and
    // its line lies just under and behind that edge. A column of the skin is read from under the gap upward.
    let mut meeting: Vec<[V3; 2]> = Vec::new();
    let mut x = -(reach - 2.0);
    while x <= reach - 2.0 {
        let column: Vec<(f64, f64)> = (-6..=12).map(|k| f64::from(k) * 0.5).map(|y| (y, field.at([x, y]))).filter(|(_, z)| *z > f64::MIN).collect();
        if let Some(&(gap, deep)) = column.iter().min_by(|a, b| a.1.total_cmp(&b.1)) {
            let front = column.iter().filter(|(y, _)| *y > gap && *y <= gap + 4.0).map(|(_, z)| *z).fold(deep, f64::max);
            if let Some(&(y, z)) = column.iter().find(|(y, z)| *y > gap && *z > deep + 0.6 * (front - deep)) {
                meeting.push([[x, y, z], [x, y - MEETING[0], z - MEETING[1]]]);
            }
        }
        x += 2.0;
    }
    let mut marks = Marks { corners: Some([reach, 0.0, 0.0]), edge: meeting.iter().map(|m| m[0]).collect(), line: meeting.iter().map(|m| m[1]).collect(), ..Marks::default() };
    if let Some(painted) = painted {
        let on_lips = |line: &[[f64; 2]], within: f64| -> Vec<V3> { line.iter().filter_map(|uv| on_skin(&mouth, *uv)).filter(|p| p[0].abs() < within).collect() };
        // The part's lower border is held on the painted one but for its last tenth at each corner, so that the part's lower
        // lip is as full toward the corners as the faces paint it, and no painted lip is left on the skin under it.
        (marks.ridge, marks.border) = (on_lips(&painted.ridge, reach - 2.0), on_lips(&painted.border, 0.9 * reach));
        marks.bow = Some(painted.bow());
    }
    if std::env::var("LIP_WEIGHTS").is_ok() {
        eprintln!("  the upper lip's lower edge on our skin: {}", marks.edge.iter().map(|p| format!("({:.0} {:.1} {:.1})", p[0], p[1], p[2])).collect::<Vec<_>>().join(" "));
    }
    Ok((mouth, field, reach + 5.0, marks))
}

/// Our own lips, found on the head whose skin's mesh is `skin` (`our_mouth`): the numbers are fitted to its lips, and the part
/// with those numbers is placed on its skin. This takes a few seconds.
pub(crate) fn our_lips(worn: &asset_odyssey::model::ModelIr, skin: &asset_odyssey::model::MeshIr, landmarks: &serde_json::Value, painted: Option<&Outline>) -> Result<OurLips, String> {
    let (mouth, field, half, marks) = our_mouth(worn, skin, landmarks, painted)?;
    // our skin is too smooth to tell where the peaks of its Cupid's bow are, so the painted ones are kept
    let free: Vec<usize> = (0..N).filter(|k| !FIXED.contains(k) && (*k != 7 || marks.bow.is_none())).collect();
    let (numbers, left, deep) = fit(&field, half, &free, &marks);
    bevy::log::debug!(target: "ui", left, numbers = %names().zip(&numbers).map(|(name, v)| format!("{name} {v:.2}")).collect::<Vec<_>>().join(", "), "the lip numbers fitted to our head");
    let fitted = part(&numbers, &field, Edge::Zone(half), [false, !deep, true, true]);
    Ok(OurLips { numbers, deep, places: places(&mouth, &fitted, OUR_FINE, true) })
}

/// The lip numbers that the lip sliders' `values` ask for (`head_live::lips::SLIDERS`), as `on_our_head` takes them.
pub(crate) fn wanted_of(values: &[f32]) -> serde_json::Value {
    let mut set = serde_json::Map::new();
    let mut by = serde_json::Map::new();
    for (lip, value) in head_live::lips::SLIDERS.iter().zip(values) {
        let into = if lip.moves { &mut by } else { &mut set };
        into.insert(lip.name.into(), serde_json::json!(f64::from(*value)));
    }
    set.insert("by".into(), by.into());
    set.into()
}

/// Our own head's skin with the lip part on it: the triangles of `skin` to keep, and the mesh to draw with it (`our_mouth`). The
/// part has the shape of `lips`' numbers and is seated on this head (`SEAT`). Then each number that `wanted` names takes its
/// value there. The part carries our skin's weights from `lips`' places, and the paint of the face's painted lips, or without them our
/// skin's paint from the same places. `painted` is the face's painted lips, then the mean of every face's, which `lips` was found
/// with.
pub(crate) fn on_our_head(
    worn: &asset_odyssey::model::ModelIr,
    skin: &asset_odyssey::model::MeshIr,
    landmarks: &serde_json::Value,
    wanted: &serde_json::Value,
    lips: &OurLips,
    painted: Option<(&Outline, &Outline)>,
) -> Result<(Vec<u32>, asset_odyssey::model::MeshIr, MouthShade), String> {
    if lips.places.vertices != skin.positions.len() {
        return Err(format!("our lips were found on a skin of {} vertices, and this one has {}", lips.places.vertices, skin.positions.len()));
    }
    let (mouth, field, half, marks) = our_mouth(worn, skin, landmarks, painted.map(|(_, mean)| mean))?;
    let edge = Edge::Zone(half);
    let zone = squares(&field, &part(&lips.numbers, &field, edge, [false; 4]).outline);
    // Seating the lips takes most of the time, and most changes of a head's shape leave the skin round its mouth as it was. So the
    // seats of the last few skins are kept, each under the heights of its skin round the mouth.
    static SEATS: std::sync::Mutex<Vec<(u64, [f64; N])>> = std::sync::Mutex::new(Vec::new());
    let key = {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        field.z.iter().for_each(|z| z.to_bits().hash(&mut hasher));
        lips.numbers.iter().for_each(|n| n.to_bits().hash(&mut hasher));
        hasher.finish()
    };
    let kept = SEATS.lock().ok().and_then(|seats| seats.iter().find(|(of, _)| *of == key).map(|(_, own)| *own));
    let own = kept.unwrap_or_else(|| {
        let (own, ..) = fit_from(&field, edge, &zone, &SEAT, lips.numbers, &marks);
        if let Ok(mut seats) = SEATS.lock() {
            seats.truncate(15);
            seats.insert(0, (key, own));
        }
        own
    });
    let deep = lips.deep;
    let mut changed = own;
    for (k, name) in names().enumerate() {
        if let Some(value) = wanted[name].as_f64() {
            changed[k] = value;
        }
    }
    let hard: Vec<bool> = wanted["hard edges"].as_array().map(|list| list.iter().map(|v| v.as_bool().unwrap_or(false)).collect()).unwrap_or_default();
    // our skin's paint already shades the lower lip's border softly, and a hard edge there shows the part's few straight sides
    let sharp = if let [ridge, edge, line, border] = hard[..] { [ridge, edge, line, border] } else { [false, !deep, true, false] };
    // the Cupid's bow is as wide as the face paints it, unless another width is wanted
    if let (Some((face, _)), None) = (painted, wanted[NAMES[7]].as_f64()) {
        changed[7] = face.bow().clamp(LEAST[7], MOST[7]);
    }
    // a number that `wanted` lists under "by" moves by that much from what this head has (`head_live::lips::Lip::moves`)
    for (k, name) in names().enumerate() {
        if let Some(by) = wanted["by"][name].as_f64() {
            changed[k] = (changed[k] + by).clamp(LEAST[k], MOST[k]);
        }
    }
    // A mouth made narrower or wider keeps the curve of this head's face: its corners move along it. A wanted "Mouth curve"
    // bends the mouth itself.
    if wanted[NAMES[1]].as_f64().is_none() {
        changed[1] = own[1] * (changed[0] / own[0]).powf(own[15]);
    }
    // A mouth wider than the head's own takes a zone as much wider, and lips whose fold lies lower take a zone as much lower. The
    // places on the skin of such a zone's rim are found for it.
    let wider = (changed[0] - own[0]).max(0.0);
    let shown = part_on(&changed, &own, &field, Edge::Zone(half + wider), sharp);
    let own_part = (changed != own).then(|| part_on(&own, &own, &field, edge, sharp));
    let moved_rim = own_part.as_ref().is_some_and(|own| own.outline.iter().zip(&shown.outline).any(|(a, b)| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() > 1e-6));
    let found = moved_rim.then(|| found_on_skin(&mouth, &lips.places.hidden, &shown));
    let painted = painted.map(|(outline, mean)| Painted { outline, mean, kept_bow: lips.numbers[7], across: stations(changed[7]).iter().map(|s| (s + 1.0) / 2.0).collect(), bow: changed[7], own_width: own[0], crest: lips.numbers[14] });
    let baked = baked(&mouth, &shown, own_part.as_ref(), &lips.places, painted.as_ref(), found.as_ref());
    // one mesh: the pieces of skin along the cut, with only the vertices they use, then the part
    let mut made = skin.clone();
    let bound = made.skin.as_mut().expect("a skinned mesh");
    let mut arrays = Arrays::default();
    let mut moved: BTreeMap<u32, u32> = BTreeMap::new();
    // The rig's list leaves out the back of the mouth. Inside the part's outline the face's own skin is cut away, so what is left
    // there behind the line between the lips is the inside of the mouth too. So is all the skin joined to either across vertices
    // that lie deeper than where the darkening starts and are hidden behind the skin's own front: the floor of the mouth under the
    // tongue and the throat. The cheeks beside a mouth made wider lie behind its line too, but they are the skin's front.
    let mut inside: Vec<bool> = baked.in_hole.clone();
    for v in landmarks["inside"].as_array().into_iter().flatten().filter_map(|v| v.as_u64()) {
        if let Some(inside) = inside.get_mut(v as usize) {
            *inside = true;
        }
    }
    let mut next: Vec<Vec<usize>> = vec![Vec::new(); baked.vertices];
    for t in skin.indices.as_chunks::<3>().0 {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            next[a].push(b);
            next[b].push(a);
        }
    }
    let mut todo: Vec<usize> = (0..baked.vertices).filter(|&v| inside[v]).collect();
    while let Some(v) = todo.pop() {
        for &w in &next[v] {
            let p = mouth.points[w];
            let hidden = field.covers([p[0], p[1]]) && field.at([p[0], p[1]]) - p[2] > HIDDEN;
            if !inside[w] && baked.behind[w] > MOUTH_DARK[0] && hidden {
                inside[w] = true;
                todo.push(w);
            }
        }
    }
    let dark = |v: usize| if inside[v] { smoothstep(MOUTH_DARK[0], MOUTH_DARK[1], baked.behind[v]) } else { 0.0 };
    let tint = |dark: f64| -> [f32; 4] {
        let [r, g, b] = MOUTH_DEEP.map(|deep| (1.0 + (deep - 1.0) * dark) as f32);
        [r, g, b, 1.0]
    };
    let mut patch_tints = Vec::new();
    for i in baked.seam {
        let at = *moved.entry(i).or_insert_with(|| {
            let v = i as usize;
            // A piece of the inside of the head's mouth that follows a moved line lies close behind the part's lips. It darkens from
            // the line on, or the skin's own mouth corner shows as a light sliver across a mouth made wider, and as spikes at the far
            // corner of an open mouth.
            let followed = v >= baked.vertices && baked.from[v].len() == 1;
            let shade = |of: usize| if followed && inside[of] { smoothstep(0.0, FOLLOWED_DARK, baked.behind[of]) } else { dark(of) };
            patch_tints.push(tint(baked.from[v].iter().map(|(of, share)| share * shade(*of)).sum()));
            arrays.positions.push(baked.skin.positions[v]);
            arrays.normals.push(baked.skin.normals[v]);
            arrays.uv1.push(baked.skin.uv1[v]);
            arrays.joints.push(baked.skin.joints[v]);
            arrays.weights.push(baked.skin.weights[v]);
            (arrays.positions.len() - 1) as u32
        });
        arrays.indices.push(at);
    }
    let first = arrays.positions.len() as u32;
    arrays.positions.extend(baked.part.positions);
    arrays.normals.extend(baked.part.normals);
    arrays.uv1.extend(baked.part.uv1);
    arrays.joints.extend(baked.part.joints);
    arrays.weights.extend(baked.part.weights);
    arrays.indices.extend(baked.part.indices.iter().map(|i| first + i));
    (made.positions, made.normals, made.uv1, made.indices) = (arrays.positions, arrays.normals, arrays.uv1, arrays.indices);
    if !made.uv2.is_empty() {
        made.uv2.resize(made.positions.len(), [0.0; 2]);
    }
    (bound.vertex_joints, bound.vertex_weights) = (arrays.joints, arrays.weights);
    patch_tints.resize(made.positions.len(), tint(0.0));
    let shade = MouthShade { skin: (0..baked.vertices).map(|v| tint(dark(v))).collect(), patch: patch_tints };
    Ok((baked.untouched, made, shade))
}

/// The colour each vertex of our skin and of the lip part's mesh is multiplied by, so that the inside of the mouth is dark, as
/// KOTOR's mouths are painted. A vertex of the inside of the mouth (`inside` in `rig_lips.json`, any vertex inside the part's
/// outline, and the skin joined to them deeper in the mouth) darkens with its depth behind the part's line between the lips, as
/// viewer 2 darkened it (`head_rig::shade`).
#[derive(Clone, Debug, Default)]
pub(crate) struct MouthShade {
    pub(crate) skin: Vec<[f32; 4]>,
    pub(crate) patch: Vec<[f32; 4]>,
}

/// The colour of the inside of the mouth at full darkness, and the depths behind the line between the lips where it starts to
/// darken and where it is fully dark, in millimetres. They are `head_rig::shade`'s.
const MOUTH_DEEP: [f64; 3] = [0.16, 0.06, 0.06];
const MOUTH_DARK: [f64; 2] = [2.0, 9.0];
/// The depth behind the line between the lips at which a piece of the inside of the mouth that follows a moved line is fully dark,
/// in millimetres. It starts to darken at the line.
const FOLLOWED_DARK: f64 = 2.5;
/// How far behind the part a vertex of the skin inside the part's outline must lie to be the inside of the mouth, in millimetres.
/// The skin under the part's rim lies within about 1 mm of it.
const IN_MOUTH: f64 = 3.0;
/// How far behind the skin's front, seen from the front, a vertex of the skin must lie to be taken into the inside of the mouth
/// from the inside next to it, in millimetres.
const HIDDEN: f64 = 1.5;

fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Half the distance between the two mouth corner bones is not kept, so the zone's half width comes from the skin: the vertices
/// that follow a corner bone lie at the corners.
fn half_width(mouth: &Mouth) -> f64 {
    let reach = |bone: &str| {
        let xs: Vec<f64> = mouth.points.iter().zip(&mouth.bone).filter(|(p, b)| *b == bone && p[1].abs() < 12.0).map(|(p, _)| p[0].abs()).collect();
        xs.iter().sum::<f64>() / xs.len().max(1) as f64
    };
    (reach("f_lmc_g") + reach("f_rmc_g")) / 2.0 + 5.0
}

/// KOTOR's own heads that have a free fit, the list every head check uses, without the mods' heads.
fn heads() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(data().join("mhonly/kfit/mh0"))
        .expect("free fits")
        .filter_map(|e| e.ok()?.path().file_stem()?.to_str().map(String::from))
        .filter(|n| n != "report" && !n.starts_with("mod_"))
        .collect();
    names.sort();
    names
}

/// Each of `names`' mouths, from KOTOR 2 if it has the head and from KOTOR 1 otherwise, or from KOTOR 1 alone (`LIP_GAME=k1`): the
/// two games do not keep a head they share in the same meshes.
fn mouths(names: &[String]) -> Vec<Mouth> {
    let discovery = vfs::discover(|var| std::env::var(var).ok());
    let games: &[Game] = if std::env::var("LIP_GAME").is_ok_and(|g| g == "k1") { &[Game::Kotor1] } else { &[Game::Kotor2, Game::Kotor1] };
    let resolvers: Vec<Resolver> = games
        .iter()
        .map(|&game| {
            let index = DirIndex::of_install(discovery.get(game).expect("install")).expect("index");
            Resolver::base(game, &index, TextureQuality::Low).expect("resolver")
        })
        .collect();
    names
        .iter()
        .filter_map(|name| {
            resolvers.iter().find_map(|r| Mouth::read(r, name).inspect_err(|e| eprintln!("{e}")).ok())
        })
        .collect()
}

/// The tool's commands (`cargo run --release -p game --example lip_part`), with the arguments after the tool's name.
pub fn cli(args: Vec<String>) {
    match args.first().map(String::as_str) {
        Some("look") if args.len() >= 2 => {
            let out = Path::new(&args[1]);
            std::fs::create_dir_all(out).expect("out folder");
            let chosen = if args.len() > 2 { args[2..].to_vec() } else { heads() };
            for mouth in mouths(&chosen) {
                look(out, &mouth);
            }
        }
        Some("edges") if args.len() >= 2 => {
            // each head's mouth as the game shades it, with a red dot on every point where the model keeps two normals
            let out = Path::new(&args[1]);
            std::fs::create_dir_all(out).expect("out folder");
            for mouth in mouths(&args[2..]) {
                let near = |p: &V3| p[0].abs() < 45.0 && p[1].abs() < 40.0 && p[2] > -40.0;
                let mut canvas = Canvas::new(View::turned(0.0));
                for t in mouth.triangles.iter().filter(|t| t.iter().any(|&i| near(&mouth.points[i]))) {
                    canvas.fill(t.map(|i| mouth.points[i]), Some(t.map(|i| mouth.normals[i])), CLAY, |_| true);
                }
                let close: Vec<usize> = (0..mouth.points.len()).filter(|&i| near(&mouth.points[i])).collect();
                let mut split = 0;
                for &i in &close {
                    let hard = close.iter().any(|&j| {
                        let d = sub(mouth.points[i], mouth.points[j]);
                        j != i && dot(d, d) < 1e-4 && dot(mouth.normals[i], mouth.normals[j]) < 0.94
                    });
                    if hard {
                        split += 1;
                        canvas.dot(mouth.points[i], [230, 40, 40]);
                    }
                }
                eprintln!("{}: {split} of the {} points near the mouth keep two normals", mouth.name, close.len());
                let mut listed: Vec<(V3, String)> = Vec::new();
                for &i in &close {
                    let p = mouth.points[i];
                    let hard = close.iter().any(|&j| {
                        let d = sub(p, mouth.points[j]);
                        j != i && dot(d, d) < 1e-4 && dot(mouth.normals[i], mouth.normals[j]) < 0.94
                    });
                    if hard && p[1] > -20.0 && p[1] < 16.0 && !listed.iter().any(|(q, b)| dot(sub(*q, p), sub(*q, p)) < 1e-4 && *b == mouth.bone[i]) {
                        listed.push((p, mouth.bone[i].clone()));
                    }
                }
                listed.sort_by(|a, b| b.0[1].total_cmp(&a.0[1]));
                for (p, b) in listed {
                    eprintln!("   x {:6.1}  y {:6.1}  z {:6.1}  {b}", p[0], p[1], p[2]);
                }
                let path = out.join(format!("edges_{}.png", mouth.name));
                canvas.picture.save(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            }
        }
        Some("bake") if args.len() == 3 => {
            let free: Vec<usize> = (0..N).filter(|k| !FIXED.contains(k)).collect();
            for mouth in mouths(&args[2..]) {
                let skin = Field::of(&mouth.points, &mouth.triangles, Some(&mouth.normals));
                let marks = Marks::read(&mouth);
                let (n, _, deep) = fit(&skin, half_width(&mouth), &free, &marks);
                eprintln!("{}: {}", mouth.name, names().zip(&n).map(|(name, v)| format!("{name} {v:.2}")).collect::<Vec<_>>().join(", "));
                let worn = part(&n, &skin, Edge::Tight, marks.sharp_on_part(deep));
                bake(Path::new(&args[1]), &mouth, &worn, &worn);
            }
        }
        Some("ends") if args.len() == 4 => {
            // The head with each number in turn at the low end and at the high end of its range, the others its own. The part is
            // the wide one that reaches a fixed zone round the mouth, so that the head's own lips never show beside changed ones.
            let out = Path::new(&args[1]);
            std::fs::create_dir_all(out).expect("out folder");
            let ranges: BTreeMap<String, [f64; 2]> = serde_json::from_slice(&std::fs::read(&args[2]).expect("ranges")).expect("ranges");
            let free: Vec<usize> = (0..N).filter(|k| !FIXED.contains(k)).collect();
            for mouth in mouths(&args[3..]) {
                let skin = Field::of(&mouth.points, &mouth.triangles, Some(&mouth.normals));
                let marks = Marks::read(&mouth);
                let half = half_width(&mouth);
                let (n, _, deep) = fit(&skin, half, &free, &marks);
                let own = part(&n, &skin, Edge::Zone(half), marks.sharp_on_part(deep));
                bake(&out.join(format!("{}_own.json", mouth.name)), &mouth, &own, &own);
                for (k, name) in NAMES.iter().enumerate() {
                    for (end, label) in ranges[*name].iter().zip(["low", "high"]) {
                        let mut changed = n;
                        changed[k] = *end;
                        eprintln!("{}: {name} from {:.2} to {end:.2}", mouth.name, n[k]);
                        bake(&out.join(format!("{}_{k}_{label}.json", mouth.name)), &mouth, &part_on(&changed, &n, &skin, Edge::Zone(half), marks.sharp_on_part(deep)), &own);
                    }
                }
            }
        }
        Some("fit") if args.len() >= 2 => {
            let out = Path::new(&args[1]);
            std::fs::create_dir_all(out).expect("out folder");
            let chosen = if args.len() > 2 { args[2..].to_vec() } else { heads() };
            let free: Vec<usize> = match std::env::var("LIP_FREE") {
                Ok(list) => list.split(',').map(|k| k.parse().expect("a number's index")).collect(),
                Err(_) => (0..N).filter(|k| !FIXED.contains(k)).collect(),
            };
            let mut report = serde_json::Map::new();
            for mouth in mouths(&chosen) {
                let skin = Field::of(&mouth.points, &mouth.triangles, Some(&mouth.normals));
                let half = half_width(&mouth);
                let marks = Marks::read(&mouth);
                eprintln!("{}: its model keeps hard edges at {} points of the ridge, {} of the line and {} of the border{}", mouth.name, marks.ridge.len(), marks.line.len() + marks.edge.len(), marks.border.len(), if marks.corners.is_none() { ", and none at the corners" } else { "" });
                let (n, left, deep) = fit(&skin, half, &free, &marks);
                let worn = part(&n, &skin, Edge::Tight, marks.sharp_on_part(deep));
                let tight = gaps(&n, &skin, Edge::Tight, &squares(&skin, &worn.outline), &Marks::default()).0;
                let over_lips = (tight.iter().map(|g| g * g).sum::<f64>() / tight.len().max(1) as f64).sqrt();
                eprintln!("{}: {left:.2} mm over the zone, {over_lips:.2} mm over the lips, {}", mouth.name, names().zip(&n).map(|(name, v)| format!("{name} {v:.2}")).collect::<Vec<_>>().join(", "));
                let (own, rebuilt) = (sheet(&mouth, None, false), sheet(&mouth, Some(&worn), false));
                // how different the two look: the mean difference of brightness, out of 255, over the pixels the part changes at all
                let changed: Vec<f64> = own.pixels().zip(rebuilt.pixels()).map(|(a, b)| (f64::from(a.0[0]) - f64::from(b.0[0])).abs()).filter(|d| *d > 0.0).collect();
                let look = changed.iter().sum::<f64>() / changed.len().max(1) as f64;
                eprintln!("{}: the rebuilt mouth's pictures differ from its own by {look:.1} of 255", mouth.name);
                for (label, picture) in [("own", own), ("part", rebuilt), ("part_wires", sheet(&mouth, Some(&worn), true)), ("own_wires", sheet(&mouth, None, true))] {
                    let path = out.join(format!("{}_{label}.png", mouth.name));
                    picture.save(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                }
                let mut entry = serde_json::Map::new();
                for (name, v) in names().zip(&n) {
                    entry.insert(name.into(), serde_json::json!((v * 100.0).round() / 100.0));
                }
                entry.insert("hard edges".into(), serde_json::json!(marks.sharp()));
                entry.insert("hard edge points".into(), serde_json::json!([marks.ridge.len(), marks.line.len() + marks.edge.len(), marks.border.len()]));
                entry.insert("look gap".into(), serde_json::json!((look * 10.0).round() / 10.0));
                entry.insert("gap over the zone".into(), serde_json::json!((left * 100.0).round() / 100.0));
                entry.insert("gap over the lips".into(), serde_json::json!((over_lips * 100.0).round() / 100.0));
                report.insert(mouth.name.clone(), entry.into());
            }
            std::fs::write(out.join("numbers.json"), serde_json::to_string_pretty(&report).unwrap() + "\n").expect("numbers.json");
        }
        _ => eprintln!("lip_part look <out folder> [head…] | lip_part fit <out folder> [head…] | lip_part bake <out.json> <head> | lip_part ends <out folder> <ranges.json> <head>"),
    }
}
