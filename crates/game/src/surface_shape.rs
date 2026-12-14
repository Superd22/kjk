//! The surface system's shape stage: `kjk reshape-walls` gives a rock's
//! room faces the shape of the rock. Each face of a rock texture is split
//! into small triangles, every vertex is pushed along the face's normal by
//! the rock's own height maps, sampled exactly as the shader samples them
//! (`wall_surface` in `odyssey.wesl`), and the result is simplified to a
//! set error with meshoptimizer. So the wall's outline and its picture
//! agree. The walls are written as `rooms/<room>.glb` replacements
//! (`replacement`), and the game only loads them.
//!
//! The push fades to nothing towards the edges where the rock ends (where
//! it meets the floor, a ceiling or another texture), so those seams never
//! move. It stands out of KOTOR's face only a little near the walkmesh,
//! and more far from it.

use std::collections::{HashMap, HashSet};

use bevy::math::{Vec2, Vec3};

/// How a rock is reshaped (the rock's `shape_*` keys in
/// `surface/materials.toml`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    /// How far the large picture's height moves the face either way, in
    /// metres.
    pub macro_depth_m: f32,
    /// How far the rock picture's height moves it either way, in metres.
    pub depth_m: f32,
    /// How far soft bulges and hollows 2 to 6 m across move it either way,
    /// in metres.
    pub field_m: f32,
    /// How far the rock may stand out in front of KOTOR's face near the
    /// walkmesh, in metres.
    pub out_m: f32,
    /// How far it may stand out where it is `clear_m` or more from the
    /// walkmesh, in metres.
    pub out_far_m: f32,
    pub clear_m: f32,
    /// The longest edge before simplification, in metres.
    pub edge_m: f32,
    /// How far, in metres, the simplified rock may stray from the pushed
    /// one.
    pub error_m: f32,
    /// Over how many metres from the rock's edges the push fades in.
    pub fade_m: f32,
    /// How far apart KOTOR's slabs may lie and still become one rock
    /// surface (`surface_shell`), in metres; 0 keeps the slabs.
    pub merge_m: f32,
}

/// A picture's height (its alpha), shrunk and so blurred, to sample
/// between vertices a few centimetres apart.
pub struct HeightPicture {
    size: usize,
    texels: Vec<f32>,
}

impl HeightPicture {
    pub fn new(picture: &image::RgbaImage, size: u32) -> HeightPicture {
        let small = image::imageops::resize(picture, size, size, image::imageops::FilterType::Triangle);
        HeightPicture {
            size: size as usize,
            texels: small.pixels().map(|p| p[3] as f32 / 255.0).collect(),
        }
    }

    /// The height at `uv` (in repeats of the picture), between texels as
    /// the shader's linear sampler takes it.
    fn at(&self, uv: Vec2) -> f32 {
        let n = self.size as f32;
        let x = uv.x * n - 0.5;
        let y = uv.y * n - 0.5;
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let wrap = |v: f32| (v as i64).rem_euclid(self.size as i64) as usize;
        let t = |xi: f32, yi: f32| self.texels[wrap(yi) * self.size + wrap(xi)];
        let a = t(x0, y0) + (t(x0 + 1.0, y0) - t(x0, y0)) * fx;
        let b = t(x0, y0 + 1.0) + (t(x0 + 1.0, y0 + 1.0) - t(x0, y0 + 1.0)) * fx;
        a + (b - a) * fy
    }

    /// The height at `uv` with hex tiling, as the shader's `wall_hex`
    /// samples the picture.
    fn hex(&self, uv: Vec2, hex: f32, turn: f32, contrast: f32) -> f32 {
        use std::f32::consts::{PI, TAU};
        if turn < 0.0 {
            return self.at(uv);
        }
        let k = 1.0 / hex.max(0.05);
        let g = uv * k;
        let skewed = Vec2::new(g.x, -0.577_350_27 * g.x + 1.154_700_5 * g.y);
        let base = skewed.floor();
        let fr = skewed - base;
        let fz = 1.0 - fr.x - fr.y;
        let s = if -fz >= 0.0 { 1.0 } else { 0.0 };
        let s2 = 2.0 * s - 1.0;
        let bary = [-fz * s2, s - fr.y * s2, s - fr.x * s2];
        let verts = [base + Vec2::new(s, s), base + Vec2::new(s, 1.0 - s), base + Vec2::new(1.0 - s, s)];
        let fract = |x: f32| x - x.floor();
        let mut heights = [0.0f32; 3];
        for (i, v) in verts.iter().enumerate() {
            let centre = Vec2::new(v.x, 0.5 * v.x + 0.866_025_4 * v.y) / k;
            let mut angle = (v.x * v.y).abs() + (v.x + v.y).abs() + PI;
            angle -= TAU * (angle / TAU).floor();
            if angle > PI {
                angle -= TAU;
            }
            angle *= turn;
            let (sn, cs) = angle.sin_cos();
            let shift = Vec2::new(
                fract(v.dot(Vec2::new(127.1, 311.7)).sin() * 43_758.547),
                fract(v.dot(Vec2::new(269.5, 183.3)).sin() * 43_758.547),
            );
            let q = uv - centre;
            let st = Vec2::new(q.x * cs + q.y * sn, -q.x * sn + q.y * cs) + centre + shift;
            heights[i] = self.at(st);
        }
        let mut w = [0.0f32; 3];
        for i in 0..3 {
            let lift = 1.0 + (heights[i] - 1.0) * (0.9 * contrast / 7.0);
            w[i] = (bary[i] * lift).max(0.0).powf(contrast);
        }
        let sum = (w[0] + w[1] + w[2]).max(1e-6);
        (w[0] * heights[0] + w[1] * heights[1] + w[2] * heights[2]) / sum
    }
}

/// The rock's height maps and how the shader lays them on the walls.
pub struct RockHeights {
    pub rock: HeightPicture,
    /// The rock picture's repeats per metre, its hexagons' size, and their
    /// turn (under 0 for no hex tiling).
    pub tile: f32,
    pub hex: f32,
    pub turn: f32,
    pub sharpness: f32,
    pub height_blend: f32,
    /// The large picture and its repeats per metre.
    pub large: Option<(HeightPicture, f32)>,
}

impl RockHeights {
    /// The rock picture's and the large picture's heights (0 to 1) at `p`
    /// on a face whose normal is `n`, both in Bevy's space (Y up), as
    /// `wall_layer` blends its three projections. The large picture's is
    /// 0.5 when the rock has none.
    pub fn at(&self, p: Vec3, n: Vec3) -> (f32, f32) {
        let s = Vec3::new(sign(n.x), sign(n.y), sign(n.z));
        let slope = Vec3::new(
            n.x.abs().powf(self.sharpness),
            n.y.abs().powf(self.sharpness),
            n.z.abs().powf(self.sharpness),
        );
        let layer = |picture: &HeightPicture, tile: f32, hex: f32, turn: f32, contrast: f32| {
            let q = p * tile;
            let h = [
                picture.hex(Vec2::new(-s.x * q.z, -q.y), hex, turn, contrast),
                picture.hex(Vec2::new(q.x, s.y * q.z) + Vec2::new(0.37, 0.71), hex, turn, contrast),
                picture.hex(Vec2::new(s.z * q.x, -q.y) + Vec2::new(0.53, 0.19), hex, turn, contrast),
            ];
            let w = [
                slope.x * (self.height_blend * h[0]).exp2(),
                slope.y * (self.height_blend * h[1]).exp2(),
                slope.z * (self.height_blend * h[2]).exp2(),
            ];
            let sum = (w[0] + w[1] + w[2]).max(1e-5);
            (w[0] * h[0] + w[1] * h[1] + w[2] * h[2]) / sum
        };
        let rock = layer(&self.rock, self.tile, self.hex, self.turn, 7.0);
        let large = self
            .large
            .as_ref()
            .map_or(0.5, |(picture, tile)| layer(picture, *tile, 1.0, 0.1 * self.turn, 2.0));
        (rock, large)
    }
}

fn sign(v: f32) -> f32 {
    if v >= 0.0 { 1.0 } else { -1.0 }
}

/// One rock face mesh in the game's world (Z up, metres).
#[derive(Clone, Debug, Default)]
pub struct Face {
    pub positions: Vec<[f32; 3]>,
    /// KOTOR's normals, to tell which side of the face is its front.
    pub normals: Vec<[f32; 3]>,
    pub uv1: Vec<[f32; 2]>,
    pub uv2: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
    /// A number for each vertex that names the part of the input it came
    /// from, when the caller gives one (`surface_shell`); empty otherwise.
    pub tags: Vec<u32>,
}

/// The game's world (Z up) to Bevy's (Y up), as `scene::game_to_bevy`.
fn to_bevy(p: Vec3) -> Vec3 {
    Vec3::new(p.x, p.z, -p.y)
}

/// A place rounded to the millimetre.
type Key = (i64, i64, i64);

fn place_key(p: Vec3) -> Key {
    let r = |v: f32| (v * 1000.0).round() as i64;
    (r(p.x), r(p.y), r(p.z))
}

/// Points every 10 cm along the edges where the rock meets something else:
/// the edges that only one triangle of all `faces` together has, where they
/// lie within `near_m` of a triangle of `others` (the walkmesh and the
/// rooms' other surfaces). KOTOR builds its cliffs from slabs that overlap
/// like shingles; a slab's edge that only tucks behind the next slab is
/// inside the rock and moves with it.
pub fn rock_edges(faces: &[Face], others: &[[Vec3; 3]], near_m: f32) -> Vec<Vec3> {
    let mut count: HashMap<(Key, Key), (u32, Vec3, Vec3)> = HashMap::new();
    for face in faces {
        for tri in face.indices.chunks_exact(3) {
            let corners = [tri[0], tri[1], tri[2]].map(|v| Vec3::from(face.positions[v as usize]));
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let (pa, pb) = (corners[a], corners[b]);
                let (ka, kb) = (place_key(pa), place_key(pb));
                let key = if ka < kb { (ka, kb) } else { (kb, ka) };
                count.entry(key).or_insert((0, pa, pb)).0 += 1;
            }
        }
    }
    let cell = near_m.max(0.5);
    let mut cubes: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
    for (t, corners) in others.iter().enumerate() {
        let lo = corners[0].min(corners[1]).min(corners[2]) - Vec3::splat(near_m);
        let hi = corners[0].max(corners[1]).max(corners[2]) + Vec3::splat(near_m);
        let (l, h) = (Grid::cube(lo, cell), Grid::cube(hi, cell));
        if (h.0 - l.0) as i64 * (h.1 - l.1) as i64 * (h.2 - l.2) as i64 > 20_000 {
            // A sky dome or another huge surface is never next to a wall.
            continue;
        }
        for x in l.0..=h.0 {
            for y in l.1..=h.1 {
                for z in l.2..=h.2 {
                    cubes.entry((x, y, z)).or_default().push(t);
                }
            }
        }
    }
    let meets = |p: Vec3| {
        cubes
            .get(&Grid::cube(p, cell))
            .is_some_and(|list| list.iter().any(|&t| point_triangle_distance(p, others[t]) < near_m))
    };
    let mut points = Vec::new();
    for (n, pa, pb) in count.into_values() {
        if n != 1 {
            continue;
        }
        let steps = (pa.distance(pb) / 0.1).ceil().max(1.0) as usize;
        for i in 0..=steps {
            let p = pa.lerp(pb, i as f32 / steps as f32);
            if meets(p) {
                points.push(p);
            }
        }
    }
    points
}

/// The distance from `p` to the triangle `t`.
pub fn point_triangle_distance(p: Vec3, t: [Vec3; 3]) -> f32 {
    let [a, b, c] = t;
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return p.distance(a);
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return p.distance(b);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return p.distance(a + ab * (d1 / (d1 - d3)));
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return p.distance(c);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return p.distance(a + ac * (d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return p.distance(b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6))));
    }
    let denom = 1.0 / (va + vb + vc);
    p.distance(a + ab * (vb * denom) + ac * (vc * denom))
}

/// Points about every 25 cm over the walkmesh's triangles (the game's
/// world).
pub fn walk_points(walk: &[[[f32; 3]; 3]]) -> Vec<Vec3> {
    let mut points = Vec::new();
    for tri in walk {
        let [a, b, c] = tri.map(Vec3::from);
        let longest = a.distance(b).max(b.distance(c)).max(c.distance(a));
        let n = (longest / 0.25).ceil().max(1.0) as usize;
        for i in 0..=n {
            for j in 0..=(n - i) {
                let (u, v) = (i as f32 / n as f32, j as f32 / n as f32);
                points.push(a + (b - a) * u + (c - a) * v);
            }
        }
    }
    points
}

/// Points sorted into cubes `cell` metres across, to find the nearest one
/// quickly.
pub struct Grid {
    cell: f32,
    cubes: HashMap<(i32, i32, i32), Vec<Vec3>>,
}

impl Grid {
    pub fn new(points: Vec<Vec3>, cell: f32) -> Grid {
        let mut cubes: HashMap<(i32, i32, i32), Vec<Vec3>> = HashMap::new();
        for p in points {
            cubes.entry(Self::cube(p, cell)).or_default().push(p);
        }
        Grid { cell, cubes }
    }

    fn cube(p: Vec3, cell: f32) -> (i32, i32, i32) {
        let c = (p / cell).floor();
        (c.x as i32, c.y as i32, c.z as i32)
    }

    /// The distance from `p` to the nearest point, or the cube's size when
    /// none is nearer.
    pub fn nearest(&self, p: Vec3) -> f32 {
        let (x, y, z) = Self::cube(p, self.cell);
        let mut best = self.cell;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if let Some(points) = self.cubes.get(&(x + dx, y + dy, z + dz)) {
                        for q in points {
                            best = best.min(q.distance(p));
                        }
                    }
                }
            }
        }
        best
    }
}

/// What the rock is pushed by: its heights, where it ends, where the
/// walkmesh is and which way its faces look.
pub struct Ground<'a> {
    pub heights: &'a RockHeights,
    pub edges: &'a Grid,
    pub walk: &'a Grid,
    pub facing: &'a Facing,
}

/// Which way the rock looks, blurred over `radius` metres of its faces, so
/// the push turns smoothly where KOTOR's large flat triangles meet instead
/// of creasing along their edges.
pub struct Facing {
    radius: f32,
    /// Points over the face triangles, each with its triangle's normal
    /// times its share of the area, sorted into cubes `radius` across.
    cubes: HashMap<(i32, i32, i32), Vec<(Vec3, Vec3)>>,
}

impl Facing {
    pub fn new(faces: &[Face], radius: f32) -> Facing {
        let mut cubes: HashMap<(i32, i32, i32), Vec<(Vec3, Vec3)>> = HashMap::new();
        for face in faces {
            for tri in face.indices.chunks_exact(3) {
                let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
                let [pa, pb, pc] = [a, b, c].map(|v| Vec3::from(face.positions[v]));
                let mut n = (pb - pa).cross(pc - pa) * 0.5;
                let stored: Vec3 = [a, b, c]
                    .iter()
                    .map(|&v| Vec3::from(face.normals.get(v).copied().unwrap_or([0.0, 0.0, 1.0])))
                    .sum();
                if n.dot(stored) < 0.0 {
                    n = -n;
                }
                // Points spread over the triangle, about 75 cm apart, each
                // with its share of the area.
                let longest = pa.distance(pb).max(pb.distance(pc)).max(pc.distance(pa));
                let k = (longest / 0.75).ceil().max(1.0) as usize;
                let share = n / (k * k) as f32;
                for i in 0..k {
                    for j in 0..(k - i) {
                        let (u, v) = ((i as f32 + 0.33) / k as f32, (j as f32 + 0.33) / k as f32);
                        let at = pa + (pb - pa) * u + (pc - pa) * v;
                        cubes.entry(Grid::cube(at, radius)).or_default().push((at, share));
                    }
                }
            }
        }
        Facing { radius, cubes }
    }

    /// The blurred direction at `p`, or `fallback` where no face is near.
    pub fn at(&self, p: Vec3, fallback: Vec3) -> Vec3 {
        let (x, y, z) = Grid::cube(p, self.radius);
        let mut sum = Vec3::ZERO;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if let Some(tris) = self.cubes.get(&(x + dx, y + dy, z + dz)) {
                        for (middle, n) in tris {
                            let t = (middle.distance(p) / self.radius).min(1.0);
                            let w = (1.0 - t * t) * (1.0 - t * t);
                            sum += *n * w;
                        }
                    }
                }
            }
        }
        let sum = sum + fallback * 1e-4;
        if sum.dot(fallback) <= 0.0 { fallback } else { sum.normalize_or(fallback) }
    }
}

/// `face` split, pushed and simplified (the game's world).
pub fn reshape(face: &Face, shape: &Shape, ground: &Ground) -> Face {
    let mut mesh = weld(face);
    mesh.subdivide(shape.edge_m.max(0.03));
    let game: Vec<Vec3> = mesh.positions.iter().map(|p| Vec3::from(*p)).collect();
    let normals = smooth_normals(&game, &mesh.indices, Some(&mesh.normals));
    for (v, p) in game.iter().enumerate() {
        let n = ground.facing.at(*p, normals[v]);
        // The edges' points lie 10 cm apart, so a vertex on an edge may be
        // up to 5 cm from the nearest one.
        let fade = smoothstep(0.06, shape.fade_m.max(0.07), ground.edges.nearest(*p));
        let clear = smoothstep(0.3, shape.clear_m.max(0.31), ground.walk.nearest(*p));
        let out = shape.out_m + (shape.out_far_m - shape.out_m) * clear;
        let push = |at: Vec3| {
            let (rock, large) = ground.heights.at(to_bevy(at), to_bevy(n));
            let d = shape.field_m * (2.0 * soft_field(at) - 1.0)
                + shape.macro_depth_m * (2.0 * large - 1.0)
                + shape.depth_m * (2.0 * rock - 1.0);
            // An outward push eases into its limit instead of stopping flat.
            let d = if d > 0.0 && out > 0.0 { out * (d / out).tanh() } else { d.min(0.0) };
            d * fade
        };
        // The shader samples the rock where the pushed vertex stands, so the
        // height is taken there too: the push is measured again from where
        // the first one put it, twice, so the picture sits on its own shape.
        let mut d = push(*p);
        for _ in 0..2 {
            d = push(*p + n * d);
        }
        mesh.positions[v] = (*p + n * d).to_array();
        mesh.normals[v] = n.to_array();
    }
    // The normals of the dense pushed rock, which the simplified mesh
    // keeps, so its long flat triangles shade like the rock they stand for.
    let pushed: Vec<Vec3> = mesh.positions.iter().map(|p| Vec3::from(*p)).collect();
    mesh.normals = smooth_normals(&pushed, &mesh.indices, Some(&mesh.normals))
        .iter()
        .map(|n| n.to_array())
        .collect();
    // Each tagged part is simplified on its own, its edges held in place,
    // so the parts keep the same vertices where they meet; meshoptimizer
    // also works far better on parts than on one mesh of millions.
    let mut parts: HashMap<u32, Vec<u32>> = HashMap::new();
    for tri in mesh.indices.chunks_exact(3) {
        let t = [tri[0], tri[1], tri[2]].map(|v| mesh.tags.get(v as usize).copied().unwrap_or(0));
        let tag = if t[1] == t[2] { t[1] } else { t[0] };
        parts.entry(tag).or_default().extend_from_slice(tri);
    }
    let mut tags: Vec<u32> = parts.keys().copied().collect();
    tags.sort();
    // Each part gets vertices of its own, all with its tag.
    let mut out = Face::default();
    for tag in tags {
        let mut part = compact(&mesh, &parts[&tag]);
        let kept = simplify(&part.positions, &part.indices, shape.error_m);
        part.tags = vec![tag; part.positions.len()];
        let part = compact(&part, &kept);
        let base = out.positions.len() as u32;
        out.positions.extend(part.positions);
        out.normals.extend(part.normals);
        out.uv1.extend(part.uv1);
        out.uv2.extend(part.uv2);
        out.tags.extend(part.tags);
        out.indices.extend(part.indices.iter().map(|i| i + base));
    }
    out
}

/// Soft bulges and hollows 2 to 6 m across, from 0 to 1.
fn soft_field(p: Vec3) -> f32 {
    0.6 * noise3(p / 4.0) + 0.4 * noise3(p / 1.8 + Vec3::splat(3.7))
}

/// `face` with the vertices at one place made one (KOTOR splits them along
/// its UV seams, which the projected rock does not need).
fn weld(face: &Face) -> Face {
    let mut index_of: HashMap<Key, u32> = HashMap::new();
    let mut out = Face::default();
    let remap: Vec<u32> = (0..face.positions.len())
        .map(|v| {
            *index_of.entry(place_key(Vec3::from(face.positions[v]))).or_insert_with(|| {
                out.positions.push(face.positions[v]);
                out.normals.push(face.normals.get(v).copied().unwrap_or([0.0, 0.0, 1.0]));
                out.uv1.push(face.uv1.get(v).copied().unwrap_or([0.0; 2]));
                out.uv2.push(face.uv2.get(v).copied().unwrap_or([0.0; 2]));
                out.tags.push(face.tags.get(v).copied().unwrap_or(0));
                out.positions.len() as u32 - 1
            })
        })
        .collect();
    // Triangles that welding collapsed are left out.
    out.indices = face
        .indices
        .chunks_exact(3)
        .map(|t| [remap[t[0] as usize], remap[t[1] as usize], remap[t[2] as usize]])
        .filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0])
        .flatten()
        .collect();
    out
}

/// Each vertex's normal: its triangles' normals added by area, each turned
/// to agree with `stored` when given.
fn smooth_normals(positions: &[Vec3], indices: &[u32], stored: Option<&[[f32; 3]]>) -> Vec<Vec3> {
    let mut sum = vec![Vec3::ZERO; positions.len()];
    for tri in indices.chunks_exact(3) {
        let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        let mut n = (positions[b] - positions[a]).cross(positions[c] - positions[a]);
        if let Some(stored) = stored {
            let s = Vec3::from(stored[a]) + Vec3::from(stored[b]) + Vec3::from(stored[c]);
            if n.dot(s) < 0.0 {
                n = -n;
            }
        }
        for v in [a, b, c] {
            sum[v] += n;
        }
    }
    sum.iter().map(|n| n.normalize_or(Vec3::Z)).collect()
}

/// The triangles of `indices` simplified while the surface strays at most
/// `error_m` from them, the mesh's own edges held in place.
fn simplify(positions: &[[f32; 3]], indices: &[u32], error_m: f32) -> Vec<u32> {
    let bytes = meshopt::typed_to_bytes(positions);
    let Ok(adapter) = meshopt::VertexDataAdapter::new(bytes, std::mem::size_of::<[f32; 3]>(), 0) else {
        return indices.to_vec();
    };
    meshopt::simplify(
        indices,
        &adapter,
        0,
        error_m,
        meshopt::SimplifyOptions::LockBorder | meshopt::SimplifyOptions::ErrorAbsolute,
        None,
    )
}

/// `mesh` with only the vertices `indices` use.
fn compact(mesh: &Face, indices: &[u32]) -> Face {
    let mut new_index: HashMap<u32, u32> = HashMap::new();
    let mut out = Face::default();
    for &i in indices {
        let j = *new_index.entry(i).or_insert_with(|| {
            let i = i as usize;
            out.positions.push(mesh.positions[i]);
            out.normals.push(mesh.normals[i]);
            out.uv1.push(mesh.uv1[i]);
            out.uv2.push(mesh.uv2[i]);
            out.tags.push(mesh.tags.get(i).copied().unwrap_or(0));
            out.positions.len() as u32 - 1
        });
        out.indices.push(j);
    }
    out
}

impl Face {
    /// The vertex halfway between `a` and `b`, made once.
    fn middle(&mut self, a: u32, b: u32, made: &mut HashMap<(u32, u32), u32>) -> u32 {
        let key = if a < b { (a, b) } else { (b, a) };
        if let Some(&m) = made.get(&key) {
            return m;
        }
        let (a, b) = (a as usize, b as usize);
        let mid3 = |x: [f32; 3], y: [f32; 3]| [(x[0] + y[0]) * 0.5, (x[1] + y[1]) * 0.5, (x[2] + y[2]) * 0.5];
        let mid2 = |x: [f32; 2], y: [f32; 2]| [(x[0] + y[0]) * 0.5, (x[1] + y[1]) * 0.5];
        self.positions.push(mid3(self.positions[a], self.positions[b]));
        self.normals.push(mid3(self.normals[a], self.normals[b]));
        self.uv1.push(mid2(self.uv1[a], self.uv1[b]));
        self.uv2.push(mid2(self.uv2[a], self.uv2[b]));
        self.tags.push(self.tags[a]);
        let m = self.positions.len() as u32 - 1;
        made.insert(key, m);
        m
    }

    /// Splits triangles until no edge is longer than `edge_m`. Each pass
    /// splits the longest edge of every triangle that is too long, and the
    /// longest edge of every triangle next to a split edge (Rivara's rule),
    /// so no triangle is left with a vertex on its side.
    fn subdivide(&mut self, edge_m: f32) {
        let key = |a: u32, b: u32| if a < b { (a, b) } else { (b, a) };
        for _ in 0..40 {
            let len = |w: &Face, a: u32, b: u32| {
                Vec3::from(w.positions[a as usize]).distance(Vec3::from(w.positions[b as usize]))
            };
            let tris: Vec<[u32; 3]> = self
                .indices
                .chunks_exact(3)
                .map(|t| {
                    let l = [len(self, t[0], t[1]), len(self, t[1], t[2]), len(self, t[2], t[0])];
                    let i = if l[0] >= l[1] && l[0] >= l[2] { 0 } else if l[1] >= l[2] { 1 } else { 2 };
                    [t[i], t[(i + 1) % 3], t[(i + 2) % 3]]
                })
                .collect();
            let mut marked = HashSet::new();
            for t in &tris {
                if len(self, t[0], t[1]) > edge_m {
                    marked.insert(key(t[0], t[1]));
                }
            }
            if marked.is_empty() {
                break;
            }
            loop {
                let mut more = false;
                for t in &tris {
                    let longest = key(t[0], t[1]);
                    if !marked.contains(&longest)
                        && (marked.contains(&key(t[1], t[2])) || marked.contains(&key(t[2], t[0])))
                    {
                        marked.insert(longest);
                        more = true;
                    }
                }
                if !more {
                    break;
                }
            }
            let mut made = HashMap::new();
            let mut out = Vec::with_capacity(self.indices.len() * 2);
            for [v0, v1, v2] in tris {
                if !marked.contains(&key(v0, v1)) {
                    out.extend_from_slice(&[v0, v1, v2]);
                    continue;
                }
                let m = self.middle(v0, v1, &mut made);
                if marked.contains(&key(v1, v2)) {
                    let n = self.middle(v1, v2, &mut made);
                    out.extend_from_slice(&[m, v1, n, m, n, v2]);
                } else {
                    out.extend_from_slice(&[m, v1, v2]);
                }
                if marked.contains(&key(v2, v0)) {
                    let p = self.middle(v2, v0, &mut made);
                    out.extend_from_slice(&[v0, m, p, m, v2, p]);
                } else {
                    out.extend_from_slice(&[v0, m, v2]);
                }
            }
            self.indices = out;
        }
    }
}

fn hash3(c: Vec3) -> f32 {
    let s = (c.x * 127.1 + c.y * 311.7 + c.z * 74.7).sin() * 43_758.547;
    s - s.floor()
}

/// Value noise in three dimensions, from 0 to 1.
fn noise3(p: Vec3) -> f32 {
    let i = p.floor();
    let f = p - i;
    let u = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let v = |x: f32, y: f32, z: f32| hash3(i + Vec3::new(x, y, z));
    let x00 = v(0.0, 0.0, 0.0) + (v(1.0, 0.0, 0.0) - v(0.0, 0.0, 0.0)) * u.x;
    let x10 = v(0.0, 1.0, 0.0) + (v(1.0, 1.0, 0.0) - v(0.0, 1.0, 0.0)) * u.x;
    let x01 = v(0.0, 0.0, 1.0) + (v(1.0, 0.0, 1.0) - v(0.0, 0.0, 1.0)) * u.x;
    let x11 = v(0.0, 1.0, 1.0) + (v(1.0, 1.0, 1.0) - v(0.0, 1.0, 1.0)) * u.x;
    let y0 = x00 + (x10 - x00) * u.y;
    let y1 = x01 + (x11 - x01) * u.y;
    y0 + (y1 - y0) * u.z
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall() -> Face {
        Face {
            positions: vec![[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 0.0, 4.0], [0.0, 0.0, 4.0]],
            normals: vec![[0.0, -1.0, 0.0]; 4],
            uv1: vec![[0.0; 2]; 4],
            uv2: vec![[0.0; 2]; 4],
            indices: vec![0, 1, 2, 0, 2, 3],
            tags: vec![0; 4],
        }
    }

    fn heights() -> RockHeights {
        let mut picture = image::RgbaImage::new(64, 64);
        for (x, y, p) in picture.enumerate_pixels_mut() {
            p.0 = [0, 0, 0, ((x * 7 + y * 13) % 256) as u8];
        }
        RockHeights {
            rock: HeightPicture::new(&picture, 32),
            tile: 0.4,
            hex: 1.0,
            turn: 0.06,
            sharpness: 4.0,
            height_blend: 3.0,
            large: None,
        }
    }

    #[test]
    fn keeps_the_rock_edges_and_simplifies() {
        let shape = Shape {
            macro_depth_m: 0.0,
            depth_m: 0.1,
            field_m: 0.3,
            out_m: 0.1,
            out_far_m: 1.0,
            clear_m: 1.5,
            edge_m: 0.1,
            error_m: 0.02,
            fade_m: 0.4,
            merge_m: 0.0,
        };
        let face = wall();
        // The square stands on a floor along its bottom edge only.
        let floor = [[Vec3::new(-1.0, -2.0, 0.0), Vec3::new(5.0, -2.0, 0.0), Vec3::new(5.0, 2.0, 0.0)],
            [Vec3::new(-1.0, -2.0, 0.0), Vec3::new(5.0, 2.0, 0.0), Vec3::new(-1.0, 2.0, 0.0)]];
        let edges = Grid::new(rock_edges(std::slice::from_ref(&face), &floor, 0.2), 0.4);
        let walk = Grid::new(Vec::new(), 1.5);
        let facing = Facing::new(std::slice::from_ref(&face), 1.5);
        let h = heights();
        let out = reshape(&face, &shape, &Ground { heights: &h, edges: &edges, walk: &walk, facing: &facing });
        // The edge on the floor does not move.
        for p in &out.positions {
            if p[2].abs() < 1e-4 {
                assert!(p[1].abs() < 1e-4, "{p:?}");
            }
        }
        assert!(out.positions.iter().any(|p| p[1].abs() > 0.02));
        // The 0.1 m split makes 3,200 triangles or more; simplification
        // must remove some.
        assert!(out.indices.len() / 3 < 3000, "{}", out.indices.len() / 3);
    }

    #[test]
    fn hex_height_stays_in_the_picture_range() {
        let h = heights();
        for i in 0..500 {
            let p = Vec3::new(i as f32 * 0.13, (i as f32 * 0.07).sin() * 3.0, i as f32 * 0.05);
            let (rock, large) = h.at(p, Vec3::new(0.3, 0.2, -0.9).normalize());
            assert!((0.0..=1.0).contains(&rock), "{rock}");
            assert_eq!(large, 0.5);
        }
    }
}
