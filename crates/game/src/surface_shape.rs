//! The surface system's shape stage: a room mesh of a rock texture is
//! subdivided and pushed by a rock field when the area loads, so a cliff
//! drawn with a few large flat triangles gets blocks, fractures and ledges
//! in its outline. The rock's entry in `surface/materials.toml`
//! (`surface_walls`) sets it; a rock without `shape_depth_m` keeps KOTOR's
//! mesh.
//!
//! The field depends only on the place in the game's world, so two meshes
//! that share an edge would agree on it. The push still fades to nothing
//! towards a mesh's open edges, where it meets the floor, another texture
//! or another room, so those seams never move and no gap opens.

use std::collections::HashMap;

use asset_odyssey::model::MeshIr;
use bevy::math::{Mat4, Vec3};

/// How a rock is reshaped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    /// How far the rock may sink behind KOTOR's face, in metres.
    pub depth_m: f32,
    /// How far it may stand out in front of it, in metres.
    pub out_m: f32,
    /// The size of the blocks the fractures cut, in metres.
    pub block_m: f32,
    /// How strongly the rock steps into ledges, from 0 to 1.
    pub ledges: f32,
    /// The longest edge after subdivision, in metres.
    pub edge_m: f32,
    /// Over how many metres from an open edge the push fades in.
    pub fade_m: f32,
}

/// The subdivided and pushed copy of `part`, whose vertices `to_game`
/// takes into the game's world, or none when it has no triangles to push.
pub fn reshape(part: &MeshIr, to_game: Mat4, shape: &Shape) -> Option<MeshIr> {
    if part.indices.len() < 3 || part.positions.is_empty() {
        return None;
    }
    let mesh = push(Work::from(part), to_game, shape);
    let mut out = part.clone();
    out.positions = mesh.positions;
    out.normals = mesh.normals;
    out.uv1 = mesh.uv1;
    out.uv2 = mesh.uv2;
    out.indices = mesh.indices;
    Some(out)
}

/// `mesh` subdivided and pushed (`reshape`).
fn push(mut mesh: Work, to_game: Mat4, shape: &Shape) -> Work {
    mesh.subdivide(shape.edge_m.max(0.05), to_game);
    let from_game = to_game.inverse();
    let game: Vec<Vec3> = mesh.positions.iter().map(|p| to_game.transform_point3(Vec3::from(*p))).collect();
    // Vertices at one place (KOTOR splits them along UV seams) share one
    // key, one normal and one push.
    let keys: Vec<(i64, i64, i64)> = game.iter().map(|p| place_key(*p)).collect();
    // The faces' normals, turned to agree with the normals KOTOR stored,
    // so the rock sinks behind the face the player sees.
    let normal_to_game = to_game.inverse().transpose();
    let mut normal_at: HashMap<(i64, i64, i64), Vec3> = HashMap::new();
    for tri in mesh.indices.chunks_exact(3) {
        let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        let mut n = (game[b] - game[a]).cross(game[c] - game[a]);
        let stored: Vec3 = [a, b, c]
            .iter()
            .map(|&v| normal_to_game.transform_vector3(Vec3::from(mesh.normals[v])))
            .sum();
        if n.dot(stored) < 0.0 {
            n = -n;
        }
        for v in [a, b, c] {
            *normal_at.entry(keys[v]).or_insert(Vec3::ZERO) += n;
        }
    }
    let open = open_edge_points(&mesh.indices, &keys, &game);
    let mut moved: HashMap<(i64, i64, i64), Vec3> = HashMap::new();
    for (v, p) in game.iter().enumerate() {
        let key = keys[v];
        let to = *moved.entry(key).or_insert_with(|| {
            let n = normal_at.get(&key).copied().unwrap_or(Vec3::Z).normalize_or_zero();
            let edge = open.iter().map(|q| q.distance(*p)).fold(f32::MAX, f32::min);
            let fade = smoothstep(0.0, shape.fade_m.max(0.01), edge);
            *p + n * field(*p, shape) * fade
        });
        mesh.positions[v] = from_game.transform_point3(to).to_array();
    }
    // The pushed rock's own normals, smooth across each place.
    let moved_game: Vec<Vec3> = mesh.positions.iter().map(|p| to_game.transform_point3(Vec3::from(*p))).collect();
    let mut smooth: HashMap<(i64, i64, i64), Vec3> = HashMap::new();
    for tri in mesh.indices.chunks_exact(3) {
        let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        let mut n = (moved_game[b] - moved_game[a]).cross(moved_game[c] - moved_game[a]);
        let was = normal_at.get(&keys[a]).copied().unwrap_or(Vec3::Z);
        if n.dot(was) < 0.0 {
            n = -n;
        }
        for v in [a, b, c] {
            *smooth.entry(keys[v]).or_insert(Vec3::ZERO) += n;
        }
    }
    let to_local_normal = from_game.inverse().transpose();
    mesh.normals = keys
        .iter()
        .map(|k| {
            let n = smooth.get(k).copied().unwrap_or(Vec3::Z).normalize_or_zero();
            to_local_normal.transform_vector3(n).normalize_or_zero().to_array()
        })
        .collect();
    mesh
}

/// The rock field at `p` (the game's world, metres): how far the face
/// moves along its normal there, from `-depth_m` to `out_m`. Fracture
/// planes cut the rock into blocks about `block_m` across; each block is a
/// plane of its own, set back and tilted at random, with a crack along its
/// border. Ledges step it along a slightly tilted bedding.
pub fn field(p: Vec3, shape: &Shape) -> f32 {
    let cell = shape.block_m.max(0.1);
    let q = p / cell;
    let base = q.floor();
    let (mut d1, mut d2) = (f32::MAX, f32::MAX);
    let mut nearest = Vec3::ZERO;
    for x in -1..=1 {
        for y in -1..=1 {
            for z in -1..=1 {
                let c = base + Vec3::new(x as f32, y as f32, z as f32);
                let at = c + hash3(c);
                let d = at.distance(q);
                if d < d1 {
                    d2 = d1;
                    d1 = d;
                    nearest = c;
                } else if d < d2 {
                    d2 = d;
                }
            }
        }
    }
    let h = hash3(nearest + Vec3::splat(17.0));
    // The block's own face: set back by a random amount and tilted.
    let tilt = (h - Vec3::splat(0.5)) * 0.9;
    let face = h.x * 0.7 + tilt.dot(q - (nearest + hash3(nearest))) * 0.5;
    // The crack between two blocks.
    let crack = 1.0 - smoothstep(0.0, 0.12, d2 - d1);
    // Ledges along a bedding tilted a few degrees.
    let bed = (p.z + 0.12 * p.x + 0.05 * p.y) / (cell * 0.45);
    let step = bed - bed.floor();
    let ledge = shape.ledges * (smoothstep(0.75, 0.95, step) - 0.5);
    let n = (face + 0.35 * ledge - 0.6 * crack).clamp(-1.0, 1.0);
    // -1 sinks the rock fully, 1 brings it fully out.
    if n < 0.0 { n * shape.depth_m } else { n * shape.out_m }
}

fn hash3(c: Vec3) -> Vec3 {
    let h = |a: f32, b: f32, d: f32| {
        let s = (c.x * a + c.y * b + c.z * d).sin() * 43758.547;
        s - s.floor()
    };
    Vec3::new(h(127.1, 311.7, 74.7), h(269.5, 183.3, 246.1), h(113.5, 271.9, 124.6))
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A place rounded to the millimetre.
fn place_key(p: Vec3) -> (i64, i64, i64) {
    let r = |v: f32| (v * 1000.0).round() as i64;
    (r(p.x), r(p.y), r(p.z))
}

/// Points along the mesh's open edges (edges of one triangle only, by
/// place), every 25 cm, to measure how far a vertex is from them.
fn open_edge_points(indices: &[u32], keys: &[(i64, i64, i64)], game: &[Vec3]) -> Vec<Vec3> {
    let mut count: HashMap<((i64, i64, i64), (i64, i64, i64)), (u32, usize, usize)> = HashMap::new();
    for tri in indices.chunks_exact(3) {
        for (a, b) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
            let (a, b) = (a as usize, b as usize);
            let key = if keys[a] < keys[b] { (keys[a], keys[b]) } else { (keys[b], keys[a]) };
            count.entry(key).or_insert((0, a, b)).0 += 1;
        }
    }
    let mut points = Vec::new();
    for (n, a, b) in count.into_values() {
        if n != 1 {
            continue;
        }
        let (pa, pb) = (game[a], game[b]);
        let steps = (pa.distance(pb) / 0.25).ceil().max(1.0) as usize;
        for i in 0..=steps {
            points.push(pa.lerp(pb, i as f32 / steps as f32));
        }
    }
    points
}

/// A mesh being subdivided: its vertices' attributes and its triangles.
struct Work {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uv1: Vec<[f32; 2]>,
    uv2: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl Work {
    fn from(part: &MeshIr) -> Work {
        let n = part.positions.len();
        Work {
            positions: part.positions.clone(),
            normals: if part.normals.len() == n { part.normals.clone() } else { vec![[0.0, 0.0, 1.0]; n] },
            uv1: if part.uv1.len() == n { part.uv1.clone() } else { vec![[0.0; 2]; n] },
            uv2: if part.uv2.len() == n { part.uv2.clone() } else { vec![[0.0; 2]; n] },
            indices: part.indices.clone(),
        }
    }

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
        let m = self.positions.len() as u32 - 1;
        made.insert(key, m);
        m
    }

    /// Splits triangles until no edge is longer than `edge_m` in the game's
    /// world. Each pass splits the longest edge of every triangle that is
    /// too long, and the longest edge of every triangle next to a split
    /// edge (Rivara's rule), so no triangle is left with a vertex on its
    /// side.
    fn subdivide(&mut self, edge_m: f32, to_game: Mat4) {
        let scale = to_game.transform_vector3(Vec3::X).length().max(1e-6);
        let limit = edge_m / scale;
        for _ in 0..24 {
            let len = |w: &Work, a: u32, b: u32| Vec3::from(w.positions[a as usize]).distance(Vec3::from(w.positions[b as usize]));
            let edge_key = |w: &Work, a: u32, b: u32| {
                let (ka, kb) = (place_key(Vec3::from(w.positions[a as usize])), place_key(Vec3::from(w.positions[b as usize])));
                if ka < kb { (ka, kb) } else { (kb, ka) }
            };
            // Each triangle, turned so its longest edge comes first.
            let tris: Vec<[u32; 3]> = self
                .indices
                .chunks_exact(3)
                .map(|t| {
                    let l = [len(self, t[0], t[1]), len(self, t[1], t[2]), len(self, t[2], t[0])];
                    let i = if l[0] >= l[1] && l[0] >= l[2] { 0 } else if l[1] >= l[2] { 1 } else { 2 };
                    [t[i], t[(i + 1) % 3], t[(i + 2) % 3]]
                })
                .collect();
            let mut marked = std::collections::HashSet::new();
            for t in &tris {
                if len(self, t[0], t[1]) > limit {
                    marked.insert(edge_key(self, t[0], t[1]));
                }
            }
            if marked.is_empty() {
                break;
            }
            // Rivara's rule: a triangle with any marked edge splits its
            // longest edge too.
            loop {
                let mut more = false;
                for t in &tris {
                    let longest = edge_key(self, t[0], t[1]);
                    if marked.contains(&longest) {
                        continue;
                    }
                    if marked.contains(&edge_key(self, t[1], t[2])) || marked.contains(&edge_key(self, t[2], t[0])) {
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
                if !marked.contains(&edge_key(self, v0, v1)) {
                    out.extend_from_slice(&[v0, v1, v2]);
                    continue;
                }
                let m = self.middle(v0, v1, &mut made);
                let right = marked.contains(&edge_key(self, v1, v2));
                let left = marked.contains(&edge_key(self, v2, v0));
                if right {
                    let n = self.middle(v1, v2, &mut made);
                    out.extend_from_slice(&[m, v1, n, m, n, v2]);
                } else {
                    out.extend_from_slice(&[m, v1, v2]);
                }
                if left {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> Work {
        let uv = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        Work {
            positions: vec![[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 0.0, 4.0], [0.0, 0.0, 4.0]],
            normals: vec![[0.0, -1.0, 0.0]; 4],
            uv1: uv.clone(),
            uv2: uv,
            indices: vec![0, 1, 2, 0, 2, 3],
        }
    }

    #[test]
    fn subdivides_to_the_edge_and_keeps_the_border() {
        let shape = Shape { depth_m: 0.5, out_m: 0.1, block_m: 1.5, ledges: 0.3, edge_m: 0.5, fade_m: 1.0 };
        let out = push(square(), Mat4::IDENTITY, &shape);
        for t in out.indices.chunks_exact(3) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let d = Vec3::from(out.positions[a as usize]).distance(Vec3::from(out.positions[b as usize]));
                assert!(d < 0.55, "edge {d}");
            }
        }
        // The square's border does not move.
        for p in &out.positions {
            let on_border = p[0].abs() < 1e-4 || (p[0] - 4.0).abs() < 1e-4 || p[2].abs() < 1e-4 || (p[2] - 4.0).abs() < 1e-4;
            if on_border {
                assert!(p[1].abs() < 1e-4, "{p:?}");
            }
        }
        assert!(out.positions.iter().any(|p| p[1].abs() > 0.01));
    }

    #[test]
    fn the_field_stays_in_its_range() {
        let shape = Shape { depth_m: 0.6, out_m: 0.1, block_m: 1.5, ledges: 0.3, edge_m: 0.25, fade_m: 1.0 };
        for i in 0..2000 {
            let p = Vec3::new(i as f32 * 0.37, (i as f32 * 0.11).sin() * 5.0, i as f32 * 0.07);
            let f = field(p, &shape);
            assert!((-0.6..=0.1).contains(&f), "{f}");
        }
    }
}
