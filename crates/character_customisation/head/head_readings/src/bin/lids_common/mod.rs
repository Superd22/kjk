//! What the upper lid piece readings share: KOTOR's lid pieces, eyeballs and skin round each eye, read from viewer 2's KOTOR meshes, and
//! the measures of a lid piece seen from the front, from above and from the side, open and closed.
//!
//! Everything is in one eye's frame, in head-frame mm: the origin at KOTOR's eyeball centre (`targets_w`), x toward the temple, y up and
//! z forward. Our head is put in the same frame, with KOTOR's eyeball centre as its origin too, so a piece is compared with KOTOR's where
//! it stands in the face.
//!
//! A scene is the skin, the eyeball and the lid piece as triangles. It is drawn from the front into a depth map of PX mm pixels, and each
//! pixel keeps its front-most surface. The white is where the eyeball is front-most with the lid left out. The piece's front outline is
//! where the piece is front-most. The piece's outline from above is made from the same pixels: each pixel where the piece shows is a point
//! of the piece's surface, and the outline from above is, for each 0.1 mm column across the eye, the span of depths of those points. The
//! outline from the side is, for each row, the span of their depths. Those two outlines cover the part of the piece a person sees, and
//! leave out the part buried under the skin, which differs freely between heads.

#![allow(dead_code)]

use head_readings::io;
use image::{Rgb, RgbImage};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub type P3 = [f64; 3];
pub type Tri = [P3; 3];

/// The depth map's pixel and half width, in mm.
pub const PX: f64 = 0.05;
pub const HALF: f64 = 22.0;
/// The cell of the outlines from above and from the side, in mm.
pub const CELL: f64 = 0.1;
/// A piece of KOTOR's eyeball counts only when its corners lie, on average, within this share of the eyeball's radius of its centre.
const BALL_PIECE_REACH: f64 = 1.3;
/// The outlines from above and from the side keep depths from Z0 - HALF to Z0 + HALF, in mm: a lash edge can stand 25 mm in front of
/// the eye's centre.
pub const Z0: f64 = 10.0;
/// The turn of KOTOR's lid bone from rest to closed in the body clips, in degrees (`head_eyes::piece::CLIP_TURN_DEG`).
pub const CLIP_TURN_DEG: f64 = 34.0;
/// How far from the eyeball's centre a face triangle's corner may lie for the views from above, in mm.
pub const WIDE: f64 = 40.0;
/// A lid pivot further than this from its eyeball's centre, in mm, is a mesh fault: the game swings that lid off the eye.
pub const PIVOT_FAULT_MM: f64 = 10.0;

pub const NONE: u8 = 0;
pub const SKIN: u8 = 1;
pub const BALL: u8 = 2;
pub const LID: u8 = 3;

pub fn data_dir() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME")).join(".claude/tools/likeness-fit-data")
}

pub fn served() -> PathBuf {
    std::env::var("SERVED").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(head_readings::viewer2::ROOT).join("viewer2"))
}

pub fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: P3, b: P3) -> P3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn scale(a: P3, s: f64) -> P3 {
    a.map(|x| x * s)
}
pub fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn norm(a: P3) -> f64 {
    dot(a, a).sqrt()
}

/// The map from the kit's metres to the head frame in mm (`top_a_common::Frame::head`).
#[derive(Clone, Copy)]
pub struct Frame {
    pub origin: P3,
    pub rows: [P3; 3],
    pub scale: f64,
}

impl Frame {
    pub fn head() -> Frame {
        let e = io::f64s(&data_dir().join("sliders/input/base_eyes.bin"));
        let (e0, e1) = ([e[0], e[1], e[2]], [e[3], e[4], e[5]]);
        let origin = scale(add(e0, e1), 0.5);
        let x = sub(e0, e1);
        let apart = norm(x);
        let x = scale(x, 1.0 / apart);
        let y = [-x[1] * x[0], 1.0 - x[1] * x[1], -x[1] * x[2]];
        let y = scale(y, 1.0 / norm(y));
        let mut z = cross(x, y);
        if z[2] < 0.0 {
            z = scale(z, -1.0);
        }
        Frame { origin, rows: [x, y, z], scale: 63.0 / apart }
    }

    pub fn local(&self, p: P3) -> P3 {
        let d = sub(p, self.origin);
        self.rows.map(|r| dot(r, d) * self.scale)
    }

    pub fn dir(&self, d: P3) -> P3 {
        self.rows.map(|r| dot(r, d))
    }

    pub fn world(&self, l: P3) -> P3 {
        (0..3).fold(self.origin, |s, k| add(s, scale(self.rows[k], l[k] / self.scale)))
    }
}

/// A turn of `p` by `deg` about the line through `c` along the unit `axis` (right-handed).
pub fn turn(p: P3, c: P3, axis: P3, deg: f64) -> P3 {
    let (s, co) = deg.to_radians().sin_cos();
    let v = sub(p, c);
    let r = add(add(scale(v, co), scale(cross(axis, v), s)), scale(axis, dot(axis, v) * (1.0 - co)));
    add(c, r)
}

/// One eye's frame: head-frame mm to the eye's (origin `c`, x toward the temple).
#[derive(Clone, Copy)]
pub struct EyeFrame {
    pub c: P3,
    /// +1 when the temple lies toward the head frame's +x.
    pub mx: f64,
}

impl EyeFrame {
    pub fn to(&self, p: P3) -> P3 {
        [(p[0] - self.c[0]) * self.mx, p[1] - self.c[1], p[2] - self.c[2]]
    }
    pub fn tri(&self, t: &Tri) -> Tri {
        t.map(|p| self.to(p))
    }
    pub fn back(&self, q: P3) -> P3 {
        [q[0] * self.mx + self.c[0], q[1] + self.c[1], q[2] + self.c[2]]
    }
}

/// KOTOR's side of one eye, in the eye's frame (mm).
pub struct KotorEye {
    pub frame: EyeFrame,
    /// The face's triangles round the eye (the connected piece with most triangles within 30 mm), its eyeball and its lid piece at rest.
    pub skin: Vec<Tri>,
    /// The face's triangles with any corner within `WIDE` mm of the eyeball's centre: the brow's large triangles, which `skin` leaves
    /// out, hide the piece seen from above.
    pub skin_wide: Vec<Tri>,
    pub ball: Vec<Tri>,
    pub lid: Vec<Tri>,
    /// The lid piece closed: turned by `CLIP_TURN_DEG` about its pivot, the front going down.
    pub lid_closed: Vec<Tri>,
    /// The pivot in the eye's frame, its distance from the eyeball's centre, and whether it is the lid node's own (false: the mod heads,
    /// which have no node, and the faulty pivots, where the eyeball's centre stands in).
    pub pivot: P3,
    pub pivot_off_mm: f64,
    pub own_pivot: bool,
    pub radius: f64,
    /// The closing turn in the head frame: the pivot, the axis and the signed angle in degrees.
    pub turn_head: (P3, P3, f64),
}

pub struct Kotor {
    pub frame: Frame,
    parts: Value,
    pivots: Value,
    exceptions: Value,
}

fn floats(b64: &str) -> Vec<f32> {
    use base64::Engine;
    let b = base64::engine::general_purpose::STANDARD.decode(b64).expect("base64");
    b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect()
}

fn arr(v: &Value) -> P3 {
    [v[0].as_f64().unwrap(), v[1].as_f64().unwrap(), v[2].as_f64().unwrap()]
}

impl Kotor {
    pub fn load() -> Kotor {
        let served = served();
        Kotor {
            frame: Frame::head(),
            parts: io::json(&served.join("kotor_eye_tris.json")),
            pivots: io::json(&data_dir().join("lids/kotor_lid_pivots.json")),
            exceptions: io::json(&data_dir().join("top_face_v4_inputs/link8/eye_exceptions.json")),
        }
    }

    pub fn heads(&self) -> Vec<String> {
        let mut h: Vec<String> = self.parts.as_object().unwrap().keys().cloned().collect();
        h.sort();
        if let Ok(only) = std::env::var("HEADS") {
            let keep: Vec<&str> = only.split(',').collect();
            h.retain(|x| keep.contains(&x.as_str()));
        }
        h
    }

    pub fn is_not_learned(&self, h: &str) -> bool {
        self.exceptions["not_learned"].get(h).is_some()
    }

    /// Both eyes ("left" is the eye at the head frame's +x, as `kotor_white` names them).
    pub fn eyes(&self, h: &str) -> [KotorEye; 2] {
        let fr = self.frame;
        let head = io::json(&served().join("data/heads").join(format!("{h}.json")));
        let white = io::json(&data_dir().join("top_face_v4_inputs/link8/targets_w").join(format!("{h}.json")));
        let mats = head["kotor"]["materials"].as_array().unwrap();
        let mut skin: Vec<Tri> = Vec::new();
        let mut ball: Vec<Tri> = Vec::new();
        let mut lids: Vec<Tri> = Vec::new();
        for (mi, m) in mats.iter().enumerate() {
            let pos = floats(m["pos"].as_str().unwrap());
            let set = |k: &str| -> Vec<usize> {
                self.parts[h][mi][k].as_array().map(|a| a.iter().map(|x| x.as_u64().unwrap() as usize).collect()).unwrap_or_default()
            };
            let (lid, bl) = (set("lid"), set("ball"));
            for (t, c) in pos.chunks_exact(9).enumerate() {
                let tri = [0, 1, 2].map(|k| fr.local([c[3 * k] as f64, c[3 * k + 1] as f64, c[3 * k + 2] as f64]));
                if bl.contains(&t) {
                    ball.push(tri);
                } else if lid.contains(&t) {
                    lids.push(tri);
                } else {
                    skin.push(tri);
                }
            }
        }
        let piece = pieces(&skin);
        let lid_pieces = self.exceptions["lid_pieces"].get(h).is_some();
        let pv = &self.pivots[h];
        let axis_head = {
            let a = fr.dir(arr(&pv["axis"]));
            scale(a, 1.0 / norm(a))
        };
        ["left", "right"].map(|side| {
            let mx = if side == "left" { 1.0 } else { -1.0 };
            let b = &white[side]["ball"];
            let centre = fr.local(arr(&b["centre"]));
            let radius = b["radius"].as_f64().unwrap() * fr.scale;
            let ef = EyeFrame { c: centre, mx };
            let on_side = |t: &Tri| (t[0][0] + t[1][0] + t[2][0]) / 3.0 * mx > 0.0;
            let centroid = |t: &Tri| scale(add(add(t[0], t[1]), t[2]), 1.0 / 3.0);
            // the face is the piece with the most triangles within 30 mm of the eyeball's centre
            let face = {
                let mut count = std::collections::BTreeMap::new();
                for (t, pc) in skin.iter().zip(&piece) {
                    if norm(sub(centroid(t), centre)) < 30.0 {
                        *count.entry(*pc).or_insert(0usize) += 1;
                    }
                }
                *count.iter().max_by_key(|(p, n)| (**n, std::cmp::Reverse(**p))).unwrap().0
            };
            let near = |t: &Tri| norm(sub(centroid(t), centre)) < 32.0;
            let eye_skin: Vec<Tri> = skin.iter().zip(&piece).filter(|(t, pc)| **pc == face && near(t)).map(|(t, _)| ef.tri(t)).collect();
            let wide = |t: &Tri| t.iter().any(|p| norm(sub(*p, centre)) < WIDE);
            let skin_wide: Vec<Tri> = skin.iter().zip(&piece).filter(|(t, pc)| **pc == face && wide(t)).map(|(t, _)| ef.tri(t)).collect();
            // the eyeball's pieces that lie on its sphere: on pfhc02 a strand of hair is drawn with the eyeball's material, and it
            // would count as white seen from the front
            let side_ball: Vec<Tri> = ball.iter().filter(|t| on_side(t)).copied().collect();
            let ball_piece = pieces(&side_ball);
            let on_sphere = |p: usize| {
                let ds: Vec<f64> = side_ball.iter().zip(&ball_piece).filter(|(_, q)| **q == p).flat_map(|(t, _)| t.map(|c| norm(sub(c, centre)))).collect();
                (ds.iter().sum::<f64>() / ds.len() as f64) < BALL_PIECE_REACH * radius
            };
            let eye_ball: Vec<Tri> = side_ball.iter().zip(&ball_piece).filter(|(_, p)| on_sphere(**p)).map(|(t, _)| ef.tri(t)).collect();
            let mut lid: Vec<Tri> = lids.iter().filter(|t| on_side(t)).copied().collect();
            if lid_pieces {
                // Keanu's other pieces in front of his eyeball are his lid (eye_exceptions.json)
                for (t, pc) in skin.iter().zip(&piece) {
                    if *pc != face && on_side(t) && near(t) {
                        let c = centroid(t);
                        let d = norm(sub(c, centre));
                        if d < radius + 4.0 && c[2] > centre[2] {
                            lid.push(*t);
                        }
                    }
                }
            }
            let node = pv.get(lid_node(pv, mx, &fr));
            let (pivot_head, own) = match node {
                Some(p) => (fr.local(arr(p)), true),
                None => (centre, false),
            };
            let off = norm(sub(pivot_head, centre));
            let (pivot_head, own) = if off > PIVOT_FAULT_MM { (centre, false) } else { (pivot_head, own) };
            // the closing turn's sign: the front of the lid goes down
            let front = lid.iter().flat_map(|t| t.iter()).copied().fold([0.0, 0.0, f64::NEG_INFINITY], |a, p| if p[2] > a[2] { p } else { a });
            let sign = if turn(front, pivot_head, axis_head, 10.0)[1] < front[1] { 1.0 } else { -1.0 };
            let closed: Vec<Tri> = lid.iter().map(|t| t.map(|p| turn(p, pivot_head, axis_head, sign * CLIP_TURN_DEG))).collect();
            KotorEye {
                frame: ef,
                skin: eye_skin,
                skin_wide,
                ball: eye_ball,
                lid: lid.iter().map(|t| ef.tri(t)).collect(),
                lid_closed: closed.iter().map(|t| ef.tri(t)).collect(),
                pivot: ef.to(pivot_head),
                pivot_off_mm: off,
                own_pivot: own,
                radius,
                turn_head: (pivot_head, axis_head, sign * CLIP_TURN_DEG),
            }
        })
    }
}

/// The name of the lid node on the eye at the head frame's `mx` side: the one of `eyellid` and `eyerlid` that lies on that side.
fn lid_node(pv: &Value, mx: f64, fr: &Frame) -> &'static str {
    for name in ["eyellid", "eyerlid"] {
        if let Some(p) = pv.get(name) {
            let ball = if name == "eyellid" { "eyela" } else { "eyera" };
            // a faulty lid node can lie on the wrong side, so its eyeball node decides
            let q = pv.get(ball).unwrap_or(p);
            if fr.local(arr(q))[0] * mx > 0.0 {
                return name;
            }
        }
    }
    "none"
}

/// Each triangle's connected piece, joining triangles that share a corner's place.
pub fn pieces(tris: &[Tri]) -> Vec<usize> {
    let key = |p: P3| p.map(|x| (x * 1e3).round() as i64);
    let mut id = std::collections::HashMap::new();
    let corners: Vec<[usize; 3]> = tris
        .iter()
        .map(|t| {
            t.map(|p| {
                let n = id.len();
                *id.entry(key(p)).or_insert(n)
            })
        })
        .collect();
    let mut up: Vec<usize> = (0..id.len()).collect();
    fn find(up: &mut [usize], mut a: usize) -> usize {
        while up[a] != a {
            up[a] = up[up[a]];
            a = up[a];
        }
        a
    }
    for c in &corners {
        for k in 1..3 {
            let (a, b) = (find(&mut up, c[0]), find(&mut up, c[k]));
            up[a] = b;
        }
    }
    corners.iter().map(|c| find(&mut up, c[0])).collect()
}

/// A depth map seen from the front over x and y in [-HALF, HALF], keeping each pixel's front-most surface and its label.
#[derive(Clone)]
pub struct Depth {
    pub n: usize,
    pub half: f64,
    pub z: Vec<f64>,
    pub label: Vec<u8>,
}

impl Depth {
    pub fn new() -> Depth {
        Depth::wide(HALF)
    }

    /// A depth map over [-half, half].
    pub fn wide(half: f64) -> Depth {
        let n = (2.0 * half / PX) as usize;
        Depth { n, half, z: vec![f64::NEG_INFINITY; n * n], label: vec![NONE; n * n] }
    }

    /// The pixel's centre: column i from the left (x), row j from the top (y down).
    pub fn xy(&self, i: usize, j: usize) -> [f64; 2] {
        [-self.half + (i as f64 + 0.5) * PX, self.half - (j as f64 + 0.5) * PX]
    }

    pub fn tri(&mut self, t: &Tri, label: u8) {
        let half = self.half;
        let col = |x: f64| (x + half) / PX - 0.5;
        let row = |y: f64| (half - y) / PX - 0.5;
        let x0 = t.iter().map(|p| col(p[0])).fold(f64::MAX, f64::min);
        let x1 = t.iter().map(|p| col(p[0])).fold(f64::MIN, f64::max);
        let y0 = t.iter().map(|p| row(p[1])).fold(f64::MAX, f64::min);
        let y1 = t.iter().map(|p| row(p[1])).fold(f64::MIN, f64::max);
        let n = self.n as f64;
        if x1 < 0.0 || y1 < 0.0 || x0 > n || y0 > n {
            return;
        }
        let [a, b, c] = *t;
        let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if den.abs() < 1e-12 {
            return;
        }
        for j in (y0.ceil().max(0.0) as usize)..=(y1.floor().min(n - 1.0) as usize) {
            for i in (x0.ceil().max(0.0) as usize)..=(x1.floor().min(n - 1.0) as usize) {
                let [x, y] = self.xy(i, j);
                let w0 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
                let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
                let w2 = 1.0 - w0 - w1;
                if w0 >= -1e-9 && w1 >= -1e-9 && w2 >= -1e-9 {
                    let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                    let k = j * self.n + i;
                    if z > self.z[k] {
                        self.z[k] = z;
                        self.label[k] = label;
                    }
                }
            }
        }
    }

    pub fn scene(skin: &[Tri], ball: &[Tri], lid: &[Tri]) -> Depth {
        let mut d = Depth::new();
        for t in skin {
            d.tri(t, SKIN);
        }
        for t in ball {
            d.tri(t, BALL);
        }
        for t in lid {
            d.tri(t, LID);
        }
        d
    }
}

impl Default for Depth {
    fn default() -> Self {
        Self::new()
    }
}

/// A mask on a square grid of `cell` mm over [-half, half] in both directions: `a` across (columns), `b` up (rows from the top).
#[derive(Clone)]
pub struct Grid {
    pub n: usize,
    pub cell: f64,
    pub half: f64,
    pub on: Vec<bool>,
}

impl Grid {
    pub fn new(cell: f64, half: f64) -> Grid {
        let n = (2.0 * half / cell).round() as usize;
        Grid { n, cell, half, on: vec![false; n * n] }
    }
    pub fn index(&self, a: f64, b: f64) -> Option<usize> {
        let i = ((a + self.half) / self.cell).floor();
        let j = ((self.half - b) / self.cell).floor();
        if i < 0.0 || j < 0.0 || i >= self.n as f64 || j >= self.n as f64 {
            return None;
        }
        Some(j as usize * self.n + i as usize)
    }
    pub fn centre(&self, k: usize) -> [f64; 2] {
        let (i, j) = (k % self.n, k / self.n);
        [-self.half + (i as f64 + 0.5) * self.cell, self.half - (j as f64 + 0.5) * self.cell]
    }
    pub fn area(&self) -> f64 {
        self.on.iter().filter(|&&x| x).count() as f64 * self.cell * self.cell
    }
    /// The length of the mask's outline, in mm: cell edges between on and off.
    pub fn perimeter(&self) -> f64 {
        let n = self.n;
        let mut edges = 0usize;
        for j in 0..n {
            for i in 0..n {
                if !self.on[j * n + i] {
                    continue;
                }
                let off = |ii: i64, jj: i64| ii < 0 || jj < 0 || ii >= n as i64 || jj >= n as i64 || !self.on[jj as usize * n + ii as usize];
                for (di, dj) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    if off(i as i64 + di, j as i64 + dj) {
                        edges += 1;
                    }
                }
            }
        }
        // a staircase overstates a slanted outline by up to 4/pi on average
        edges as f64 * self.cell * std::f64::consts::PI / 4.0
    }
}

/// How two masks on the same grid compare: their areas, the overlap over the union, and the width of the band they disagree on (the
/// area of their difference over the mean of their outlines' lengths), in mm.
#[derive(Clone, Copy, Debug, Default)]
pub struct Compare {
    pub area_a: f64,
    pub area_b: f64,
    pub iou: f64,
    pub band_mm: f64,
}

pub fn compare(a: &Grid, b: &Grid) -> Compare {
    let (mut both, mut either) = (0usize, 0usize);
    for k in 0..a.on.len() {
        if a.on[k] && b.on[k] {
            both += 1;
        }
        if a.on[k] || b.on[k] {
            either += 1;
        }
    }
    let c2 = a.cell * a.cell;
    let diff = (either - both) as f64 * c2;
    let len = 0.5 * (a.perimeter() + b.perimeter());
    Compare {
        area_a: a.area(),
        area_b: b.area(),
        iou: if either > 0 { both as f64 / either as f64 } else { 1.0 },
        band_mm: if len > 0.0 { diff / len } else { 0.0 },
    }
}

/// One state of a piece (open or closed) seen from the front, from above and from the side.
pub struct Look {
    /// Where the piece is front-most, seen from the front (x across, y up), on CELL mm cells.
    pub front: Grid,
    /// The visible piece seen from above (x across, z - Z0 up the picture, toward the front) and from the temple's side (z - Z0 across,
    /// toward the front, y up), each column or row filled between the depths the piece shows at.
    pub top: Grid,
    pub side: Grid,
    /// The piece's front edge seen from above: per CELL column across the eye, its front-most depth (NaN where the piece does not show).
    pub edge: Vec<f64>,
    /// The white that still shows, as a share of the white with no piece.
    pub white_left: f64,
}

/// The white with no piece: where the eyeball is front-most, joined to the eye's middle.
pub fn white(skin: &[Tri], ball: &[Tri]) -> (Depth, Vec<bool>) {
    let d = Depth::scene(skin, ball, &[]);
    let n = d.n;
    let raw: Vec<bool> = d.label.iter().map(|&l| l == BALL).collect();
    // the largest patch of eyeball pixels within 18 mm of the eye's middle
    let mut seen = vec![false; n * n];
    let mut best: Vec<usize> = Vec::new();
    for s in 0..n * n {
        if !raw[s] || seen[s] {
            continue;
        }
        let [x, y] = d.xy(s % n, s / n);
        if x.hypot(y) > 18.0 {
            continue;
        }
        let mut stack = vec![s];
        seen[s] = true;
        let mut patch = Vec::new();
        while let Some(k) = stack.pop() {
            patch.push(k);
            let (i, j) = (k % n, k / n);
            for (di, dj) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
                let (ii, jj) = (i as i64 + di, j as i64 + dj);
                if ii < 0 || jj < 0 || ii >= n as i64 || jj >= n as i64 {
                    continue;
                }
                let q = jj as usize * n + ii as usize;
                if raw[q] && !seen[q] {
                    seen[q] = true;
                    stack.push(q);
                }
            }
        }
        if patch.len() > best.len() {
            best = patch;
        }
    }
    let mut w = vec![false; n * n];
    for k in best {
        w[k] = true;
    }
    (d, w)
}

/// How far from the white a piece's pixel may lie and still start the part of the piece that counts, in mm.
pub const REACH: f64 = 3.0;

/// The pixels within about REACH of the white (on a depth map of n by n pixels), where the part of a piece that counts may start.
pub fn near_white(n: usize, white_mask: &[bool]) -> Vec<bool> {
    let r = (REACH / PX).ceil() as i64;
    // the white grown by REACH, row by row with a square, which is close enough for a seed
    let mut near = vec![false; n * n];
    let mut col_near = vec![false; n * n];
    for j in 0..n {
        for i in 0..n {
            if white_mask[j * n + i] {
                for jj in (j as i64 - r).max(0)..=(j as i64 + r).min(n as i64 - 1) {
                    col_near[jj as usize * n + i] = true;
                }
            }
        }
    }
    for j in 0..n {
        let mut last: i64 = -1_000_000;
        let mut next = vec![i64::MAX; n];
        let mut nx = i64::MAX;
        for i in (0..n).rev() {
            if col_near[j * n + i] {
                nx = i as i64;
            }
            next[i] = nx;
        }
        for i in 0..n {
            if col_near[j * n + i] {
                last = i as i64;
            }
            if i as i64 - last <= r || next[i] - i as i64 <= r {
                near[j * n + i] = true;
            }
        }
    }
    near
}

/// The pixels where the piece shows and that join the eye: the piece's front-most pixels joined, through other such pixels, to one
/// within REACH of the white. Bits of a piece that show through gaps in KOTOR's face far from the eye (under the brow) are left out.
pub fn lid_shown(d: &Depth, white_mask: &[bool]) -> Vec<bool> {
    let n = d.n;
    let near = near_white(n, white_mask);
    let mut keep = vec![false; n * n];
    let mut stack: Vec<usize> = (0..n * n).filter(|&k| d.label[k] == LID && near[k]).collect();
    for &k in &stack {
        keep[k] = true;
    }
    while let Some(k) = stack.pop() {
        let (i, j) = ((k % n) as i64, (k / n) as i64);
        for dj in -1..=1 {
            for di in -1..=1 {
                let (ii, jj) = (i + di, j + dj);
                if ii < 0 || jj < 0 || ii >= n as i64 || jj >= n as i64 {
                    continue;
                }
                let q = jj as usize * n + ii as usize;
                if !keep[q] && d.label[q] == LID {
                    keep[q] = true;
                    stack.push(q);
                }
            }
        }
    }
    keep
}

/// How a piece looks in one state, against the white with no piece.
pub fn look(skin: &[Tri], ball: &[Tri], lid: &[Tri], white_mask: &[bool]) -> Look {
    look_at(&Depth::scene(skin, ball, lid), white_mask)
}

/// How a piece looks in a scene already drawn.
pub fn look_at(d: &Depth, white_mask: &[bool]) -> Look {
    let n = d.n;
    let mut front = Grid::new(CELL, HALF);
    let mut top_lo = vec![f64::INFINITY; front.n];
    let mut top_hi = vec![f64::NEG_INFINITY; front.n];
    let mut side_lo = vec![f64::INFINITY; front.n];
    let mut side_hi = vec![f64::NEG_INFINITY; front.n];
    let (mut white_n, mut left_n) = (0usize, 0usize);
    let shown = lid_shown(d, white_mask);
    for k in 0..n * n {
        if white_mask[k] {
            white_n += 1;
            if d.label[k] == BALL {
                left_n += 1;
            }
        }
        if !shown[k] {
            continue;
        }
        let [x, y] = d.xy(k % n, k / n);
        let z = d.z[k];
        if let Some(c) = front.index(x, y) {
            front.on[c] = true;
        }
        let col = ((x + HALF) / CELL).floor() as usize;
        let row = ((HALF - y) / CELL).floor() as usize;
        if col < front.n {
            top_lo[col] = top_lo[col].min(z);
            top_hi[col] = top_hi[col].max(z);
        }
        if row < front.n {
            side_lo[row] = side_lo[row].min(z);
            side_hi[row] = side_hi[row].max(z);
        }
    }
    let mut top = Grid::new(CELL, HALF);
    let mut side = Grid::new(CELL, HALF);
    for c in 0..front.n {
        if top_hi[c] > f64::NEG_INFINITY {
            let x = -HALF + (c as f64 + 0.5) * CELL;
            let mut z = top_lo[c];
            while z <= top_hi[c] + 1e-9 {
                if let Some(k) = top.index(x, z - Z0) {
                    top.on[k] = true;
                }
                z += CELL;
            }
        }
        if side_hi[c] > f64::NEG_INFINITY {
            let y = HALF - (c as f64 + 0.5) * CELL;
            let mut z = side_lo[c];
            while z <= side_hi[c] + 1e-9 {
                if let Some(k) = side.index(z - Z0, y) {
                    side.on[k] = true;
                }
                z += CELL;
            }
        }
    }
    let edge = top_hi.iter().map(|&z| if z > f64::NEG_INFINITY { z } else { f64::NAN }).collect();
    Look { front, top, side, edge, white_left: if white_n > 0 { left_n as f64 / white_n as f64 } else { 1.0 } }
}

/// Numbers of a piece at rest, per 0.1 mm column across the white, in the white's middle 60%.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rest {
    /// How far the piece's front-most point stands in front of the white's top edge, in mm (median, then the largest).
    pub ahead_of_white: f64,
    pub ahead_of_white_max: f64,
    /// How far the piece's front-most point stands in front of the skin just above the piece, in mm (median).
    pub ahead_of_skin: f64,
    /// How far the piece's front-most point stands in front of the skin at the opening's upper edge with no piece (the skin just above
    /// the white), in mm (median). Unlike `ahead_of_skin` its reference does not move with the piece.
    pub ahead_of_rim: f64,
    /// How far the piece's top, where it goes under the skin, lies behind that skin, in mm (median): positive when the piece sits inside
    /// the opening.
    pub inside: f64,
    /// How far the piece hangs over the white, from the white's top edge down to the piece's lowest point, in mm (median).
    pub hang: f64,
    /// The piece's depth from the front (front-most minus back-most visible point), in mm (median): the lash ridge's thickness.
    pub depth: f64,
    /// The white's width and height, in mm.
    pub white_w: f64,
    pub white_h: f64,
}

pub fn median(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(f64::total_cmp);
    let m = v.len() / 2;
    if v.len() % 2 == 1 { v[m] } else { 0.5 * (v[m - 1] + v[m]) }
}

pub fn rest(skin: &[Tri], ball: &[Tri], lid: &[Tri], white_depth: &Depth, white_mask: &[bool]) -> Rest {
    rest_at(&Depth::scene(skin, ball, lid), white_depth, white_mask)
}

/// The numbers at rest in a scene already drawn.
pub fn rest_at(d: &Depth, white_depth: &Depth, white_mask: &[bool]) -> Rest {
    let n = d.n;
    let shown = lid_shown(d, white_mask);
    // the white's columns: its top edge's row and depth
    let mut w_top = vec![usize::MAX; n];
    let mut w_bot = vec![0usize; n];
    let (mut x_lo, mut x_hi) = (usize::MAX, 0usize);
    for j in 0..n {
        for i in 0..n {
            if white_mask[j * n + i] {
                if w_top[i] == usize::MAX {
                    w_top[i] = j;
                }
                w_bot[i] = j;
                x_lo = x_lo.min(i);
                x_hi = x_hi.max(i);
            }
        }
    }
    if x_lo > x_hi {
        return Rest::default();
    }
    let white_h = (0..n).filter(|&i| w_top[i] != usize::MAX).map(|i| (w_bot[i] - w_top[i] + 1) as f64 * PX).fold(0.0, f64::max);
    let (a, b) = (x_lo + (x_hi - x_lo) / 5, x_hi - (x_hi - x_lo) / 5);
    let (mut ahead_w, mut ahead_s, mut inside, mut hang, mut depth) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut ahead_r = Vec::new();
    for i in a..=b {
        if w_top[i] == usize::MAX {
            continue;
        }
        let zw = white_depth.z[w_top[i] * n + i];
        // the piece's pixels in this column
        let rows: Vec<usize> = (0..n).filter(|&j| shown[j * n + i]).collect();
        if rows.is_empty() {
            continue;
        }
        let zs: Vec<f64> = rows.iter().map(|&j| d.z[j * n + i]).collect();
        let zf = zs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let zb = zs.iter().copied().fold(f64::INFINITY, f64::min);
        ahead_w.push(zf - zw);
        depth.push(zf - zb);
        // the skin just above the white, with no piece: the first skin pixel up the column from the white's top
        if let Some(j) = (0..w_top[i]).rev().take((1.0 / PX) as usize).find(|&j| white_depth.label[j * n + i] == SKIN) {
            ahead_r.push(zf - white_depth.z[j * n + i]);
        }
        // the piece's top in the column, and the skin just above it
        let jt = *rows.iter().min().unwrap();
        let jb = *rows.iter().max().unwrap();
        hang.push((jb as f64 - w_top[i] as f64) * PX);
        if jt > 0 && d.label[(jt - 1) * n + i] == SKIN {
            let zs_above = d.z[(jt - 1) * n + i];
            ahead_s.push(zf - zs_above);
            inside.push(zs_above - d.z[jt * n + i]);
        }
    }
    let max_w = ahead_w.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    Rest {
        ahead_of_white: median(&mut ahead_w),
        ahead_of_white_max: max_w,
        ahead_of_skin: median(&mut ahead_s),
        ahead_of_rim: median(&mut ahead_r),
        inside: median(&mut inside),
        hang: median(&mut hang),
        depth: median(&mut depth),
        white_w: (x_hi - x_lo + 1) as f64 * PX,
        white_h,
    }
}

/// Everything measured of one piece on one eye.
pub struct Measured {
    pub open: Look,
    pub closed: Look,
    pub rest: Rest,
    pub white_area: f64,
}

pub fn measure(skin: &[Tri], ball: &[Tri], lid: &[Tri], lid_closed: &[Tri]) -> Measured {
    let w = White::new(skin, ball);
    w.measure(skin, ball, lid, lid_closed)
}

/// The white with no piece, kept to measure several pieces on the same eye.
pub struct White {
    pub depth: Depth,
    pub mask: Vec<bool>,
    pub area: f64,
}

impl White {
    pub fn new(skin: &[Tri], ball: &[Tri]) -> White {
        let (depth, mask) = white(skin, ball);
        let area = mask.iter().filter(|&&x| x).count() as f64 * PX * PX;
        White { depth, mask, area }
    }

    /// How a piece looks on this eye, drawn over the skin and eyeball already drawn: much faster than `measure` when
    /// many pieces are tried on one eye.
    pub fn look(&self, lid: &[Tri]) -> Look {
        let mut d = self.depth.clone();
        for t in lid {
            d.tri(t, LID);
        }
        look_at(&d, &self.mask)
    }

    pub fn measure(&self, skin: &[Tri], ball: &[Tri], lid: &[Tri], lid_closed: &[Tri]) -> Measured {
        let open = Depth::scene(skin, ball, lid);
        Measured {
            open: look_at(&open, &self.mask),
            closed: look(skin, ball, lid_closed, &self.mask),
            rest: rest_at(&open, &self.depth, &self.mask),
            white_area: self.area,
        }
    }
}

/// A picture of two masks on one grid, cropped to `half_crop` mm round `centre`: grey where both, red only `a`, blue only `b`.
pub fn picture(a: &Grid, b: &Grid, centre: [f64; 2], half_crop: f64, px: u32) -> RgbImage {
    let mut img = RgbImage::from_pixel(px, px, Rgb([255, 255, 255]));
    for v in 0..px {
        for u in 0..px {
            let x = centre[0] - half_crop + (u as f64 + 0.5) / px as f64 * 2.0 * half_crop;
            let y = centre[1] + half_crop - (v as f64 + 0.5) / px as f64 * 2.0 * half_crop;
            let (ia, ib) = (a.index(x, y).is_some_and(|k| a.on[k]), b.index(x, y).is_some_and(|k| b.on[k]));
            let c = match (ia, ib) {
                (true, true) => [110, 110, 110],
                (true, false) => [220, 40, 40],
                (false, true) => [40, 90, 230],
                _ => {
                    let grid = (x.rem_euclid(5.0) < 0.06) || (y.rem_euclid(5.0) < 0.06);
                    if grid { [225, 225, 225] } else { [255, 255, 255] }
                }
            };
            img.put_pixel(u, v, Rgb(c));
        }
    }
    img
}

pub fn write_json(path: &Path, v: &Value) {
    std::fs::write(path, serde_json::to_vec_pretty(v).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

/// A triangle to draw in a picture: its corners, their texture coordinates, its picture (an index into the textures, or none for a
/// flat colour) and that colour.
#[derive(Clone)]
pub struct Paint {
    pub t: Tri,
    pub uv: [[f64; 2]; 3],
    pub tex: Option<usize>,
    pub colour: [f64; 3],
}

/// A camera for pictures: the eye's frame turned by `yaw` about y (toward the temple positive) and then `pitch` about x (looking down
/// positive), seen orthographically over `half` mm round `centre`.
#[derive(Clone, Copy)]
pub struct Camera {
    pub yaw: f64,
    pub pitch: f64,
    pub centre: P3,
    pub half: f64,
    /// Triangles with a corner nearer the camera than this, in mm in front of `centre`, are not drawn: a cut that clears hair and the
    /// temple out of a side view.
    pub near: f64,
}

impl Camera {
    pub fn view(&self, p: P3) -> P3 {
        let q = sub(p, self.centre);
        let (sy, cy) = self.yaw.to_radians().sin_cos();
        let a = [cy * q[0] - sy * q[2], q[1], sy * q[0] + cy * q[2]];
        let (sp, cp) = self.pitch.to_radians().sin_cos();
        [a[0], cp * a[1] - sp * a[2], sp * a[1] + cp * a[2]]
    }
}

/// Draws the triangles into a picture `px` pixels wide, lit from the camera's front and a little above, both faces of each triangle.
pub fn render(tris: &[Paint], textures: &[image::RgbImage], cam: Camera, px: u32) -> RgbImage {
    let n = px as usize;
    let mut z = vec![f64::NEG_INFINITY; n * n];
    let mut img = RgbImage::from_pixel(px, px, Rgb([40, 44, 52]));
    let light = {
        let l = [0.25, 0.45, 1.0];
        scale(l, 1.0 / norm(l))
    };
    let s = px as f64 / (2.0 * cam.half);
    for p in tris {
        let v = p.t.map(|q| cam.view(q));
        if v.iter().any(|q| q[2] > cam.near) {
            continue;
        }
        let nrm = cross(sub(v[1], v[0]), sub(v[2], v[0]));
        let ln = norm(nrm);
        if ln < 1e-12 {
            continue;
        }
        let lit = 0.35 + 0.65 * (dot(nrm, light) / ln).abs();
        let sc = v.map(|q| [(q[0] + cam.half) * s - 0.5, (cam.half - q[1]) * s - 0.5, q[2]]);
        let (x0, x1) = (sc.iter().map(|q| q[0]).fold(f64::MAX, f64::min), sc.iter().map(|q| q[0]).fold(f64::MIN, f64::max));
        let (y0, y1) = (sc.iter().map(|q| q[1]).fold(f64::MAX, f64::min), sc.iter().map(|q| q[1]).fold(f64::MIN, f64::max));
        if x1 < 0.0 || y1 < 0.0 || x0 > n as f64 || y0 > n as f64 {
            continue;
        }
        let [a, b, c] = sc;
        let den = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
        if den.abs() < 1e-12 {
            continue;
        }
        for j in (y0.ceil().max(0.0) as usize)..=(y1.floor().min(n as f64 - 1.0) as usize) {
            for i in (x0.ceil().max(0.0) as usize)..=(x1.floor().min(n as f64 - 1.0) as usize) {
                let (x, y) = (i as f64, j as f64);
                let w0 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / den;
                let w1 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / den;
                let w2 = 1.0 - w0 - w1;
                if w0 < -1e-9 || w1 < -1e-9 || w2 < -1e-9 {
                    continue;
                }
                let d = w0 * a[2] + w1 * b[2] + w2 * c[2];
                let k = j * n + i;
                if d <= z[k] {
                    continue;
                }
                z[k] = d;
                let col = match p.tex {
                    Some(t) => {
                        let tex = &textures[t];
                        let u = w0 * p.uv[0][0] + w1 * p.uv[1][0] + w2 * p.uv[2][0];
                        let vv = w0 * p.uv[0][1] + w1 * p.uv[1][1] + w2 * p.uv[2][1];
                        let (tw, th) = (tex.width() as f64, tex.height() as f64);
                        let tx = (u.rem_euclid(1.0) * tw).clamp(0.0, tw - 1.0) as u32;
                        let ty = ((1.0 - vv.rem_euclid(1.0)) * th).clamp(0.0, th - 1.0) as u32;
                        let c = tex.get_pixel(tx, ty).0;
                        [c[0] as f64, c[1] as f64, c[2] as f64]
                    }
                    None => p.colour,
                };
                img.put_pixel(i as u32, j as u32, Rgb(col.map(|c| (c * lit).clamp(0.0, 255.0) as u8)));
            }
        }
    }
    img
}

/// KOTOR's head as pictures see it: every triangle with its texture, in the head frame (mm), the textures, and which triangles are
/// each eye's lid ("left" eye first) and eyeball.
pub struct KotorPaint {
    pub tris: Vec<Paint>,
    pub textures: Vec<RgbImage>,
    pub lid: Vec<bool>,
    pub ball: Vec<bool>,
    /// Whether each triangle is the face's skin (the connected piece of skin with most triangles near the eyes): hair and other pieces
    /// are not.
    pub face: Vec<bool>,
}

impl Kotor {
    pub fn paint(&self, h: &str) -> KotorPaint {
        let fr = self.frame;
        let served = served();
        let head = io::json(&served.join("data/heads").join(format!("{h}.json")));
        let mats = head["kotor"]["materials"].as_array().unwrap();
        let mut out = KotorPaint { tris: Vec::new(), textures: Vec::new(), lid: Vec::new(), ball: Vec::new(), face: Vec::new() };
        for (mi, m) in mats.iter().enumerate() {
            let pos = floats(m["pos"].as_str().unwrap());
            let uv = floats(m["uv"].as_str().unwrap());
            let tex = m["texture"].as_str().and_then(|t| image::open(served.join("data/tex").join(t)).ok()).map(|i| i.to_rgb8());
            let ti = tex.map(|t| {
                out.textures.push(t);
                out.textures.len() - 1
            });
            let set = |k: &str| -> Vec<usize> {
                self.parts[h][mi][k].as_array().map(|a| a.iter().map(|x| x.as_u64().unwrap() as usize).collect()).unwrap_or_default()
            };
            let (lid, bl) = (set("lid"), set("ball"));
            for (t, c) in pos.chunks_exact(9).enumerate() {
                let tri = [0, 1, 2].map(|k| fr.local([c[3 * k] as f64, c[3 * k + 1] as f64, c[3 * k + 2] as f64]));
                let u = [0, 1, 2].map(|k| [uv[6 * t + 2 * k] as f64, uv[6 * t + 2 * k + 1] as f64]);
                out.tris.push(Paint { t: tri, uv: u, tex: ti, colour: [180.0, 180.0, 180.0] });
                out.lid.push(lid.contains(&t));
                out.ball.push(bl.contains(&t));
            }
        }
        let skin: Vec<usize> = (0..out.tris.len()).filter(|&k| !out.lid[k] && !out.ball[k]).collect();
        let tris: Vec<Tri> = skin.iter().map(|&k| out.tris[k].t).collect();
        let piece = pieces(&tris);
        let white = io::json(&data_dir().join("top_face_v4_inputs/link8/targets_w").join(format!("{h}.json")));
        let centre = fr.local(arr(&white["left"]["ball"]["centre"]));
        let mut count = std::collections::BTreeMap::new();
        for (t, pc) in tris.iter().zip(&piece) {
            if norm(sub(scale(add(add(t[0], t[1]), t[2]), 1.0 / 3.0), centre)) < 30.0 {
                *count.entry(*pc).or_insert(0usize) += 1;
            }
        }
        let face = count.iter().max_by_key(|(p, n)| (**n, std::cmp::Reverse(**p))).map(|(p, _)| *p);
        out.face = vec![false; out.tris.len()];
        for (k, pc) in skin.iter().zip(&piece) {
            out.face[*k] = Some(*pc) == face;
        }
        out
    }
}

/// Where the plane x = `x` (eye frame) cuts the triangles, as segments in (z, y).
pub fn section(tris: &[Tri], x: f64) -> Vec<[[f64; 2]; 2]> {
    let mut out = Vec::new();
    for t in tris {
        let mut pts = Vec::new();
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            if (a[0] - x) * (b[0] - x) < 0.0 {
                let s = (x - a[0]) / (b[0] - a[0]);
                pts.push([a[2] + s * (b[2] - a[2]), a[1] + s * (b[1] - a[1])]);
            }
        }
        if pts.len() == 2 {
            out.push([pts[0], pts[1]]);
        }
    }
    out
}

/// A picture of sections: each list of segments in its colour, over [-half, half] mm round `centre` (z across toward the front on the
/// right, y up), with a 5 mm grid.
pub fn section_picture(parts: &[(Vec<[[f64; 2]; 2]>, [u8; 3])], centre: [f64; 2], half: f64, px: u32) -> RgbImage {
    let mut img = RgbImage::from_pixel(px, px, Rgb([255, 255, 255]));
    let s = px as f64 / (2.0 * half);
    let to = |p: [f64; 2]| [(p[0] - centre[0] + half) * s, (centre[1] + half - p[1]) * s];
    for v in 0..px {
        for u in 0..px {
            let x = centre[0] - half + (u as f64 + 0.5) / s;
            let y = centre[1] + half - (v as f64 + 0.5) / s;
            if x.rem_euclid(5.0) < 0.5 / s * 2.0 || y.rem_euclid(5.0) < 0.5 / s * 2.0 {
                img.put_pixel(u, v, Rgb([228, 228, 228]));
            }
        }
    }
    for (segs, colour) in parts {
        for sg in segs {
            let (a, b) = (to(sg[0]), to(sg[1]));
            let steps = ((b[0] - a[0]).hypot(b[1] - a[1]) * 2.0).ceil().max(1.0) as usize;
            for k in 0..=steps {
                let t = k as f64 / steps as f64;
                let (x, y) = (a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]));
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let (px_, py_) = (x as i64 + dx, y as i64 + dy);
                        if px_ >= 0 && py_ >= 0 && (px_ as u32) < px && (py_ as u32) < px {
                            img.put_pixel(px_ as u32, py_ as u32, Rgb(*colour));
                        }
                    }
                }
            }
        }
    }
    img
}

/// Our side of one eye: the skin round it, the eyeball and its surface points, in the eye's own frame (origin at our eyeball's centre),
/// and the opening read from them.
pub struct OurEye {
    pub frame: EyeFrame,
    pub skin: Vec<Tri>,
    /// The skin with any corner within `WIDE` mm, for the views from above.
    pub skin_wide: Vec<Tri>,
    pub ball: Vec<Tri>,
    pub ball_points: Vec<P3>,
    /// The eyeball's radii across, up and forward.
    pub radii: P3,
    pub opening: Option<head_eyes::lid::Opening>,
}

impl OurEye {
    /// Our piece at rest and closed, moved into another eye frame (KOTOR's, to compare).
    pub fn lid_in(&self, lid: &head_eyes::lid::Lid, to: &EyeFrame) -> (Vec<Tri>, Vec<Tri>) {
        let mv = |p: P3| to.to(self.frame.back(p));
        let closed = lid.turned(lid.closed_turn);
        let tris = |pos: &[P3]| -> Vec<Tri> { lid.triangles.iter().map(|t| t.map(|i| mv(pos[i as usize]))).collect() };
        (tris(&lid.positions), tris(&closed))
    }

    pub fn moved(&self, tris: &[Tri], to: &EyeFrame) -> Vec<Tri> {
        tris.iter().map(|t| t.map(|p| to.to(self.frame.back(p)))).collect()
    }
}

/// Our two eyes on a head built by viewer 2's kit, "left" (the head frame's +x) first.
pub fn our_eyes(kit: &head_readings::viewer2::Kit, h: &str, fr: &Frame) -> [OurEye; 2] {
    let raw: Vec<P3> = kit.build(h).chunks_exact(3).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
    our_eyes_of(kit, &raw, &raw, fr)
}

/// Our two eyes with the eyeballs fitted to the head `raw` (metres) and the skin taken from `shown`, the same head with its skin
/// moved: a closed lid must not move the eyeball.
pub fn our_eyes_of(kit: &head_readings::viewer2::Kit, raw: &[P3], shown: &[P3], fr: &Frame) -> [OurEye; 2] {
    let local: Vec<P3> = shown.iter().map(|&p| fr.local(p)).collect();
    let tris: Vec<[u32; 3]> = kit.triangles().chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    let balls = head_readings::eyeballs::ellipsoids(raw);
    let mut eyes: Vec<OurEye> = balls
        .iter()
        .map(|el| {
            let centre = fr.local(el.centre);
            let mx = if centre[0] > 0.0 { 1.0 } else { -1.0 };
            let ef = EyeFrame { c: centre, mx };
            let skin: Vec<Tri> = tris
                .iter()
                .map(|t| t.map(|i| local[i as usize]))
                .filter(|t| t.iter().all(|p| norm(sub(*p, centre)) < head_eyes::lid::SKIN_REACH))
                .map(|t| ef.tri(&t))
                .collect();
            let skin_wide: Vec<Tri> = tris
                .iter()
                .map(|t| t.map(|i| local[i as usize]))
                .filter(|t| t.iter().any(|p| norm(sub(*p, centre)) < WIDE))
                .map(|t| ef.tri(&t))
                .collect();
            let pts: Vec<P3> = el.points().iter().map(|&p| ef.to(fr.local(p))).collect();
            let ball = head_eyes::lid::ball_triangles(&pts);
            let ball_points: Vec<P3> = pts.iter().step_by(2).copied().collect();
            let opening = head_eyes::lid::opening(&skin, &ball);
            OurEye { frame: ef, skin, skin_wide, ball, ball_points, radii: el.radii.map(|r| r * fr.scale), opening }
        })
        .collect();
    if eyes[0].frame.mx < 0.0 {
        eyes.swap(0, 1);
    }
    let b = eyes.pop().unwrap();
    let a = eyes.pop().unwrap();
    [a, b]
}

/// How our piece compares with KOTOR's on one eye.
#[derive(Clone, Copy, Debug, Default)]
pub struct Score {
    pub front: Compare,
    pub top: Compare,
    pub side: Compare,
    pub closed: Compare,
    /// How far apart the front edges seen from above lie, in mm: the mean over the columns where both pieces show.
    pub edge_mm: f64,
    /// How far each lash edge stands in front of the skin at the opening's upper edge, ours and KOTOR's, in mm.
    pub ahead_ours: f64,
    pub ahead_kotor: f64,
    /// The share of the white each closed piece covers, ours and KOTOR's.
    pub cover_ours: f64,
    pub cover_kotor: f64,
    /// For the proof: whether the plan seen from above fails, and its largest miss along the front edge, in mm.
    pub above_flag: bool,
    pub above_miss: f64,
}

pub fn score(ours: &Measured, kotor: &Measured) -> Score {
    Score {
        front: compare(&ours.open.front, &kotor.open.front),
        top: compare(&ours.open.top, &kotor.open.top),
        side: compare(&ours.open.side, &kotor.open.side),
        closed: compare(&ours.closed.front, &kotor.closed.front),
        edge_mm: {
            let d: Vec<f64> = ours.open.edge.iter().zip(&kotor.open.edge).filter(|(a, b)| a.is_finite() && b.is_finite()).map(|(a, b)| (a - b).abs()).collect();
            if d.is_empty() { 0.0 } else { d.iter().sum::<f64>() / d.len() as f64 }
        },
        ahead_ours: ours.rest.ahead_of_rim,
        ahead_kotor: kotor.rest.ahead_of_rim,
        cover_ours: 1.0 - ours.closed.white_left,
        cover_kotor: 1.0 - kotor.closed.white_left,
        above_flag: false,
        above_miss: f64::NAN,
    }
}

/// The pass marks: the outlines' bands at rest in mm (the closed outline is printed but does not fail: KOTOR's closed pieces spread past
/// the opening as they like, and what counts closed is the cover), the lash edge's difference in mm, and how much less of the white the closed piece may
/// cover than KOTOR's.
pub const MARK_FRONT: f64 = 0.75;
pub const MARK_TOP: f64 = 1.0;
pub const MARK_SIDE: f64 = 1.0;
pub const MARK_EDGE: f64 = 1.0;
pub const MARK_AHEAD: f64 = 1.0;
pub const MARK_COVER: f64 = 0.1;
/// The largest miss along the outline seen from above that passes, in mm, and how much more than KOTOR's own piece on our head it may
/// miss by.
pub const MARK_ABOVE_MISS: f64 = 1.5;
pub const SLACK_ABOVE_MISS: f64 = 0.75;

/// How much wider than KOTOR's own piece on our head an outline's band may be and still pass, in mm: about the readings' noise.
pub const SLACK: f64 = 0.35;

/// The reasons an eye fails, empty when it passes. `abs` is our piece on our head against KOTOR's piece on KOTOR's head, `rel` our piece
/// against KOTOR's piece put on our head, and `base` KOTOR's piece on our head against KOTOR's on KOTOR's: what our skin and eyeball
/// alone change. An outline passes when its band is under the mark or no wider than `base`'s plus `SLACK`. The lash edge is judged
/// against KOTOR's piece on our head, whose edge stands where KOTOR's does in the face, and only on heads where KOTOR's lash edge
/// shows; the cover against KOTOR's own.
pub fn fails_against(abs: &Score, rel: &Score, base: &Score) -> Vec<&'static str> {
    let mut out = Vec::new();
    let over = |a: f64, b: f64, mark: f64| a > mark.max(b + SLACK);
    if over(abs.front.band_mm, base.front.band_mm, MARK_FRONT) {
        out.push("front");
    }
    if over(abs.top.band_mm, base.top.band_mm, MARK_TOP) {
        out.push("top");
    }
    if over(abs.side.band_mm, base.side.band_mm, MARK_SIDE) {
        out.push("side");
    }
    if over(abs.edge_mm, base.edge_mm, MARK_EDGE) {
        out.push("edge");
    }
    // only where KOTOR's lash edge shows on KOTOR's own head; a piece that does not show stands nowhere
    if abs.ahead_kotor.is_finite() {
        let a = |x: f64| if x.is_nan() { 0.0 } else { x };
        if (a(rel.ahead_ours) - a(rel.ahead_kotor)).abs() > MARK_AHEAD {
            out.push("ahead");
        }
    }
    if abs.cover_ours < abs.cover_kotor - MARK_COVER {
        out.push("cover");
    }
    out
}

impl Score {
    /// The reasons this eye fails, empty when it passes.
    pub fn fails(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.front.band_mm > MARK_FRONT {
            out.push("front");
        }
        if self.top.band_mm > MARK_TOP {
            out.push("top");
        }
        if self.side.band_mm > MARK_SIDE {
            out.push("side");
        }
        if self.edge_mm > MARK_EDGE {
            out.push("edge");
        }
        let a = |x: f64| if x.is_nan() { 0.0 } else { x };
        if (a(self.ahead_ours) - a(self.ahead_kotor)).abs() > MARK_AHEAD {
            out.push("ahead");
        }
        if self.cover_ours < self.cover_kotor - MARK_COVER {
            out.push("cover");
        }
        out
    }

    /// One number for the fit: the bands and the misses in mm, with the cover's shortfall weighted.
    pub fn cost(&self) -> f64 {
        let a = |x: f64| if x.is_nan() { 0.0 } else { x };
        self.front.band_mm
            + self.top.band_mm
            + self.side.band_mm
            + 0.5 * self.closed.band_mm
            + self.edge_mm
            + 0.5 * (a(self.ahead_ours) - a(self.ahead_kotor)).abs()
            + 10.0 * (self.cover_kotor - self.cover_ours).max(0.0)
    }
}

/// The plan's half width, in mm: the widest pieces run about 25 mm toward the temple.
pub const PLAN_HALF: f64 = 30.0;
/// A patch of the piece seen from above smaller than this, in mm², is a speck, and is left out.
const ABOVE_SPECK: f64 = 0.25;

/// A piece seen from above: its plan, straight down, of the part that stands in front of the face's skin. Seen straight down with the
/// whole head, the skull hides the eye, so the plan leaves the skin out and keeps the piece where it stands out of the face, which is the
/// piece's own shape and where it leaves the skin.
#[derive(Clone)]
pub struct Above {
    /// The plan on CELL mm cells: x across toward the temple, Z0 - z up the picture, so that the front of the face is at the bottom, as
    /// a camera above the head sees it.
    pub mask: Grid,
    /// Per CELL column across the eye, the plan's lowest Z0 - z (its front edge), NaN where the piece does not stand out.
    pub edge: Vec<f64>,
}

/// The plan of the part of a piece that stands in front of the skin and the eyeball, drawn from the front.
pub fn above(skin: &[Tri], ball: &[Tri], lid: &[Tri]) -> Above {
    above_on(&above_front(skin, ball), lid)
}

/// The skin and the eyeball drawn from the front for `above_on`, kept to read several pieces on the same eye.
pub fn above_front(skin: &[Tri], ball: &[Tri]) -> Depth {
    let mut front = Depth::wide(PLAN_HALF);
    for t in skin {
        front.tri(t, SKIN);
    }
    for t in ball {
        front.tri(t, BALL);
    }
    front
}

/// The plan of a piece seen from above, over the skin and eyeball `above_front` drew.
pub fn above_on(front: &Depth, lid: &[Tri]) -> Above {
    let n = front.n;
    let skin_z = |x: f64, y: f64| -> f64 {
        let i = ((x + PLAN_HALF) / PX).floor();
        let j = ((PLAN_HALF - y) / PX).floor();
        if i < 0.0 || j < 0.0 || i >= n as f64 || j >= n as f64 {
            return f64::NEG_INFINITY;
        }
        front.z[j as usize * n + i as usize]
    };
    // the plan on PX pixels: x across, Z0 - z up
    let mut on = vec![false; n * n];
    let mut mark = |p: P3| {
        if p[2] <= skin_z(p[0], p[1]) {
            return;
        }
        let i = ((p[0] + PLAN_HALF) / PX).floor();
        let j = ((PLAN_HALF - (Z0 - p[2])) / PX).floor();
        if i >= 0.0 && j >= 0.0 && i < n as f64 && j < n as f64 {
            on[j as usize * n + i as usize] = true;
        }
    };
    for t in lid {
        // the triangle filled in the plan, its height read at each pixel; a face seen edge on from above leaves only its edges, which
        // are walked too
        let q = t.map(|p| [(p[0] + PLAN_HALF) / PX - 0.5, (PLAN_HALF - (Z0 - p[2])) / PX - 0.5]);
        let den = (q[1][1] - q[2][1]) * (q[0][0] - q[2][0]) + (q[2][0] - q[1][0]) * (q[0][1] - q[2][1]);
        if den.abs() > 1e-9 {
            let (i0, i1) = (q.iter().map(|p| p[0]).fold(f64::MAX, f64::min).ceil().max(0.0), q.iter().map(|p| p[0]).fold(f64::MIN, f64::max).floor().min(n as f64 - 1.0));
            let (j0, j1) = (q.iter().map(|p| p[1]).fold(f64::MAX, f64::min).ceil().max(0.0), q.iter().map(|p| p[1]).fold(f64::MIN, f64::max).floor().min(n as f64 - 1.0));
            if i0 <= i1 && j0 <= j1 {
                for j in j0 as usize..=j1 as usize {
                    for i in i0 as usize..=i1 as usize {
                        let (x, y) = (i as f64, j as f64);
                        let w0 = ((q[1][1] - q[2][1]) * (x - q[2][0]) + (q[2][0] - q[1][0]) * (y - q[2][1])) / den;
                        let w1 = ((q[2][1] - q[0][1]) * (x - q[2][0]) + (q[0][0] - q[2][0]) * (y - q[2][1])) / den;
                        let w2 = 1.0 - w0 - w1;
                        if w0 >= -1e-9 && w1 >= -1e-9 && w2 >= -1e-9 {
                            mark(add(add(scale(t[0], w0), scale(t[1], w1)), scale(t[2], w2)));
                        }
                    }
                }
            }
        }
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let m = ((norm(sub(a, b)) / (0.7 * PX)).ceil() as usize).max(1);
            for u in 0..=m {
                mark(add(a, scale(sub(b, a), u as f64 / m as f64)));
            }
        }
    }
    // without the specks
    let mut keep = vec![false; n * n];
    let mut seen = vec![false; n * n];
    let speck = (ABOVE_SPECK / (PX * PX)) as usize;
    for s in 0..n * n {
        if !on[s] || seen[s] {
            continue;
        }
        seen[s] = true;
        let mut stack = vec![s];
        let mut patch = Vec::new();
        while let Some(k) = stack.pop() {
            patch.push(k);
            let (i, j) = ((k % n) as i64, (k / n) as i64);
            for dj in -1..=1 {
                for di in -1..=1 {
                    let (ii, jj) = (i + di, j + dj);
                    if ii < 0 || jj < 0 || ii >= n as i64 || jj >= n as i64 {
                        continue;
                    }
                    let q = jj as usize * n + ii as usize;
                    if !seen[q] && on[q] {
                        seen[q] = true;
                        stack.push(q);
                    }
                }
            }
        }
        if patch.len() >= speck {
            for k in patch {
                keep[k] = true;
            }
        }
    }
    let mut mask = Grid::new(CELL, PLAN_HALF);
    let mut edge = vec![f64::NAN; mask.n];
    for k in 0..n * n {
        if !keep[k] {
            continue;
        }
        let [x, b] = front.xy(k % n, k / n);
        if let Some(c) = mask.index(x, b) {
            mask.on[c] = true;
        }
        let col = ((x + PLAN_HALF) / CELL).floor() as usize;
        if col < edge.len() && !(edge[col] <= b) {
            edge[col] = b;
        }
    }
    Above { mask, edge }
}

/// The cells of a mask on its outline: on, with a 4-neighbour off.
fn outline_cells(g: &Grid) -> Vec<usize> {
    let n = g.n;
    (0..n * n)
        .filter(|&k| {
            if !g.on[k] {
                return false;
            }
            let (i, j) = (k % n, k / n);
            i == 0 || j == 0 || i == n - 1 || j == n - 1 || !g.on[k - 1] || !g.on[k + 1] || !g.on[k - n] || !g.on[k + n]
        })
        .collect()
}

/// The largest miss between two masks' outlines, in mm: the largest distance from a cell of one mask's outline lying outside the other
/// mask to the other mask, taken both ways. Also where it is across the eye (x, mm). Zero when both are empty, and infinite when only
/// one is.
pub fn largest_miss(a: &Grid, b: &Grid) -> (f64, f64) {
    let (oa, ob) = (outline_cells(a), outline_cells(b));
    if oa.is_empty() && ob.is_empty() {
        return (0.0, f64::NAN);
    }
    if oa.is_empty() || ob.is_empty() {
        return (f64::NAN, f64::NAN);
    }
    let mut worst = (0.0, f64::NAN);
    for (from, other, to) in [(&oa, b, &ob), (&ob, a, &oa)] {
        let to_pts: Vec<[f64; 2]> = to.iter().map(|&k| other.centre(k)).collect();
        for &k in from.iter() {
            if other.on[k] {
                continue;
            }
            let p = a.centre(k);
            let d = to_pts.iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, f64::min);
            if d > worst.0 {
                worst = (d, p[0]);
            }
        }
    }
    worst
}

/// The largest miss between two front edges (per CELL column, NaN where the piece does not show), in mm: the largest distance from a
/// point of one edge to the nearest point of the other, taken both ways, so that an end that runs on past the other's counts. Also where
/// it is across the eye (x, mm).
pub fn edge_miss(a: &[f64], b: &[f64]) -> (f64, f64) {
    let half = a.len() as f64 * CELL / 2.0;
    let pts = |e: &[f64]| -> Vec<[f64; 2]> { e.iter().enumerate().filter(|(_, v)| v.is_finite()).map(|(c, v)| [-half + (c as f64 + 0.5) * CELL, *v]).collect() };
    let (pa, pb) = (pts(a), pts(b));
    if pa.is_empty() && pb.is_empty() {
        return (0.0, f64::NAN);
    }
    // when only one piece stands out of the face, the band says how much
    if pa.is_empty() || pb.is_empty() {
        return (f64::NAN, f64::NAN);
    }
    let mut worst = (0.0, f64::NAN);
    for (from, to) in [(&pa, &pb), (&pb, &pa)] {
        for p in from.iter() {
            let d = to.iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, f64::min);
            if d > worst.0 {
                worst = (d, p[0]);
            }
        }
    }
    worst
}

/// How two pieces compare seen from above.
#[derive(Clone, Copy, Debug, Default)]
pub struct AboveScore {
    /// The band the plans disagree on, in mm.
    pub band: f64,
    /// The largest miss along the front edges, from one end of the piece to the other, in mm, and where it is across the eye (x, mm).
    pub miss: f64,
    pub miss_x: f64,
    /// The largest miss along the whole outlines, back included, in mm.
    pub miss_outline: f64,
    /// The plans' widths across the eye, from end to end, in mm.
    pub span: [f64; 2],
}

pub fn above_score(a: &Above, b: &Above) -> AboveScore {
    let (miss, miss_x) = edge_miss(&a.edge, &b.edge);
    let span = |e: &[f64]| e.iter().filter(|v| v.is_finite()).count() as f64 * CELL;
    AboveScore { band: compare(&a.mask, &b.mask).band_mm, miss, miss_x, miss_outline: largest_miss(&a.mask, &b.mask).0, span: [span(&a.edge), span(&b.edge)] }
}

