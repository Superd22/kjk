//! One closed rock surface from KOTOR's cliff slabs, for the shape stage
//! (`surface_shape`). KOTOR builds a cliff from slabs that overlap like
//! shingles, each an open sheet; pushing them one by one shows their
//! edges as grooves and steps. Here every slab is measured into a sparse
//! grid of distances, and the surface `reach` metres in front of them is
//! taken with surface nets: slabs that lie less than twice `reach` apart
//! become one wall. Both of its sides are kept, each moved back by `reach`,
//! and each new triangle takes its room, its mesh and its UVs from the slab
//! nearest to it.

use std::collections::HashMap;

use bevy::math::{Vec2, Vec3};

use crate::surface_shape::Face;

/// The cells of a block along each side.
const BLOCK: i32 = 16;
const CELLS: usize = (BLOCK * BLOCK * BLOCK) as usize;

/// Distances from the slabs, in blocks of cells `cell` metres across,
/// stored only near the slabs.
struct Distances {
    cell: f32,
    blocks: HashMap<(i32, i32, i32), Box<[f32; CELLS]>>,
}

impl Distances {
    fn split(v: (i32, i32, i32)) -> ((i32, i32, i32), usize) {
        let b = (v.0.div_euclid(BLOCK), v.1.div_euclid(BLOCK), v.2.div_euclid(BLOCK));
        let l = (v.0.rem_euclid(BLOCK), v.1.rem_euclid(BLOCK), v.2.rem_euclid(BLOCK));
        (b, (l.0 + BLOCK * (l.1 + BLOCK * l.2)) as usize)
    }

    fn get(&self, v: (i32, i32, i32)) -> f32 {
        let (b, i) = Self::split(v);
        self.blocks.get(&b).map_or(f32::MAX, |block| block[i])
    }

    fn lower(&mut self, v: (i32, i32, i32), d: f32) {
        let (b, i) = Self::split(v);
        let block = self.blocks.entry(b).or_insert_with(|| Box::new([f32::MAX; CELLS]));
        if d < block[i] {
            block[i] = d;
        }
    }

    fn at(&self, v: (i32, i32, i32)) -> Vec3 {
        Vec3::new(v.0 as f32, v.1 as f32, v.2 as f32) * self.cell
    }
}

/// A slab triangle: its corners, its face's front (as KOTOR's normals
/// say), and which face and triangle of the input it is.
struct Slab {
    corners: [Vec3; 3],
    front: Vec3,
    face: usize,
    tri: usize,
}

/// Where a shell triangle came from: the input face whose slab lies
/// nearest to it.
pub struct ShellPiece {
    pub face: usize,
    pub mesh: Face,
}

/// The rock surface `reach` metres in front of `faces` (the game's world),
/// built on cells `cell` metres across and moved back by `reach`, cut into
/// one piece for each input face that has a triangle nearest to it.
pub fn shell(faces: &[Face], cell: f32, reach: f32) -> Vec<ShellPiece> {
    let mut slabs = Vec::new();
    for (f, face) in faces.iter().enumerate() {
        for (t, tri) in face.indices.chunks_exact(3).enumerate() {
            let corners = [tri[0], tri[1], tri[2]].map(|v| Vec3::from(face.positions[v as usize]));
            let mut n = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
            let stored: Vec3 = [tri[0], tri[1], tri[2]]
                .iter()
                .map(|&v| Vec3::from(face.normals.get(v as usize).copied().unwrap_or([0.0, 0.0, 1.0])))
                .sum();
            if n.dot(stored) < 0.0 {
                n = -n;
            }
            if n.length_squared() < 1e-12 {
                continue;
            }
            slabs.push(Slab { corners, front: n.normalize(), face: f, tri: t });
        }
    }

    // Each cell's distance to the nearest slab, out to two cells past
    // `reach`.
    let band = reach + 2.0 * cell;
    let mut distances = Distances { cell, blocks: HashMap::new() };
    let to_cell = |p: Vec3| ((p.x / cell).floor() as i32, (p.y / cell).floor() as i32, (p.z / cell).floor() as i32);
    for slab in &slabs {
        let [a, b, c] = slab.corners;
        let lo = to_cell(a.min(b).min(c) - Vec3::splat(band));
        let hi = to_cell(a.max(b).max(c) + Vec3::splat(band));
        for x in lo.0..=hi.0 + 1 {
            for y in lo.1..=hi.1 + 1 {
                for z in lo.2..=hi.2 + 1 {
                    let v = (x, y, z);
                    let p = distances.at(v);
                    // A quick test on the slab's plane first.
                    if (p - a).dot(slab.front).abs() > band {
                        continue;
                    }
                    let d = crate::surface_shape::point_triangle_distance(p, slab.corners);
                    if d <= band {
                        distances.lower(v, d);
                    }
                }
            }
        }
    }

    let facing = crate::surface_shape::Facing::new(faces, 2.0);
    // The slabs, sorted into cubes, to find the one nearest to a point.
    let near_cell = (reach * 4.0).max(1.0);
    let mut near: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
    let cube = |p: Vec3| ((p.x / near_cell).floor() as i32, (p.y / near_cell).floor() as i32, (p.z / near_cell).floor() as i32);
    for (s, slab) in slabs.iter().enumerate() {
        let [a, b, c] = slab.corners;
        let (lo, hi) = (cube(a.min(b).min(c)), cube(a.max(b).max(c)));
        for x in lo.0..=hi.0 {
            for y in lo.1..=hi.1 {
                for z in lo.2..=hi.2 {
                    near.entry((x, y, z)).or_default().push(s);
                }
            }
        }
    }
    let nearest = |p: Vec3| -> Option<(usize, f32)> {
        let (x, y, z) = cube(p);
        let mut best: Option<(usize, f32)> = None;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    for &s in near.get(&(x + dx, y + dy, z + dz)).map_or(&[][..], |v| v.as_slice()) {
                        let d = crate::surface_shape::point_triangle_distance(p, slabs[s].corners);
                        if best.is_none_or(|(_, b)| d < b) {
                            best = Some((s, d));
                        }
                    }
                }
            }
        }
        best
    };

    // Surface nets: a vertex in each cell whose corners lie on both sides
    // of `reach`, at the mean of the crossings on its edges.
    let inside = |d: f32| d < reach;
    let corner_offsets: [(i32, i32, i32); 8] =
        [(0, 0, 0), (1, 0, 0), (0, 1, 0), (1, 1, 0), (0, 0, 1), (1, 0, 1), (0, 1, 1), (1, 1, 1)];
    let edges: [(usize, usize); 12] =
        [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)];
    let mut vertex_of: HashMap<(i32, i32, i32), u32> = HashMap::new();
    let mut positions: Vec<Vec3> = Vec::new();
    let mut keys: Vec<_> = distances.blocks.keys().copied().collect();
    keys.sort();
    // Every cell of the stored blocks, and the cells one step below them
    // that lie in no stored block, whose corners reach into the blocks.
    let mut cells = Vec::new();
    for &(bx, by, bz) in &keys {
        for z in -1..BLOCK {
            for y in -1..BLOCK {
                for x in -1..BLOCK {
                    let v = (bx * BLOCK + x, by * BLOCK + y, bz * BLOCK + z);
                    let margin = x < 0 || y < 0 || z < 0;
                    if margin && distances.blocks.contains_key(&Distances::split(v).0) {
                        continue;
                    }
                    cells.push(v);
                }
            }
        }
    }
    cells.sort();
    cells.dedup();
    for &v in &cells {
            let d: [f32; 8] = corner_offsets.map(|o| distances.get((v.0 + o.0, v.1 + o.1, v.2 + o.2)));
            let ins = d.map(inside);
            if ins.iter().all(|&i| i) || ins.iter().all(|&i| !i) {
                continue;
            }
            let mut sum = Vec3::ZERO;
            let mut n = 0.0;
            for (i, j) in edges {
                if ins[i] != ins[j] {
                    let (di, dj) = (d[i].min(reach + 2.0 * cell), d[j].min(reach + 2.0 * cell));
                    let t = ((reach - di) / (dj - di)).clamp(0.0, 1.0);
                    let (oi, oj) = (corner_offsets[i], corner_offsets[j]);
                    let pi = Vec3::new(oi.0 as f32, oi.1 as f32, oi.2 as f32);
                    let pj = Vec3::new(oj.0 as f32, oj.1 as f32, oj.2 as f32);
                    sum += pi.lerp(pj, t);
                    n += 1.0;
                }
            }
            vertex_of.insert(v, positions.len() as u32);
            positions.push(distances.at(v) + sum / n * cell);
    }

    // A quad across each cell edge whose ends lie on both sides, turned to
    // face out of the rock.
    let mut quads: Vec<[u32; 4]> = Vec::new();
    for &v in &cells {
            let d0 = distances.get(v);
            for axis in 0..3 {
                let w = match axis {
                    0 => (v.0 + 1, v.1, v.2),
                    1 => (v.0, v.1 + 1, v.2),
                    _ => (v.0, v.1, v.2 + 1),
                };
                let d1 = distances.get(w);
                if inside(d0) == inside(d1) {
                    continue;
                }
                // The four cells around the edge from v to w.
                let around: [(i32, i32, i32); 4] = match axis {
                    0 => [(0, 0, 0), (0, -1, 0), (0, -1, -1), (0, 0, -1)],
                    1 => [(0, 0, 0), (0, 0, -1), (-1, 0, -1), (-1, 0, 0)],
                    _ => [(0, 0, 0), (-1, 0, 0), (-1, -1, 0), (0, -1, 0)],
                };
                let ids: Option<Vec<u32>> = around
                    .iter()
                    .map(|o| vertex_of.get(&(v.0 + o.0, v.1 + o.1, v.2 + o.2)).copied())
                    .collect();
                let Some(ids) = ids else {
                    continue;
                };
                let mut q = [ids[0], ids[1], ids[2], ids[3]];
                // Out of the rock is towards the end that is not inside.
                let mut out = Vec3::ZERO;
                out[axis] = if inside(d0) { 1.0 } else { -1.0 };
                let [a, b, c] = [q[0], q[1], q[2]].map(|i| positions[i as usize]);
                if (b - a).cross(c - a).dot(out) < 0.0 {
                    q.reverse();
                }
                quads.push(q);
            }
    }

    // Each quad as two triangles; a triangle is kept when it faces the way
    // its nearest slab faces, and goes to that slab's face.
    let mut pieces: HashMap<usize, (Face, HashMap<u32, u32>)> = HashMap::new();
    for q in quads {
        for tri in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
            let [a, b, c] = tri.map(|i| positions[i as usize]);
            let n = (b - a).cross(c - a);
            if n.length_squared() < 1e-12 {
                continue;
            }
            let middle = (a + b + c) / 3.0;
            let Some((s, _)) = nearest(middle) else {
                continue;
            };
            let slab = &slabs[s];
            // The side kept is the one that faces the way the rock around
            // it faces, over 2 m, not the way one slab faces: where slabs
            // overlap, the nearest one may face another way.
            // Both sides are kept: dropping the side that faces away cut
            // holes wherever the choice flipped, and the renderer hides a
            // side seen from behind anyway. The facing only tells which
            // side is the front, for the move back below.
            let front_side = n.dot(facing.at(middle, slab.front)) > 0.0;
            let (piece, index_of) = pieces.entry(slab.face).or_insert_with(|| (Face::default(), HashMap::new()));
            for i in tri {
                let j = *index_of.entry(i).or_insert_with(|| {
                    let p = positions[i as usize];
                    let source = &faces[slab.face];
                    let (uv1, uv2) = uvs_at(p, slab, source);
                    // Back by `reach`, to where KOTOR's slab stood; the back
                    // side, which faces the other way, moves behind the slab.
                    let out = if front_side { slab.front } else { -slab.front };
                    piece.positions.push((p - out * reach).to_array());
                    piece.normals.push(out.to_array());
                    piece.uv1.push(uv1);
                    piece.uv2.push(uv2);
                    piece.positions.len() as u32 - 1
                });
                piece.indices.push(j);
            }
        }
    }
    let mut out: Vec<ShellPiece> = pieces.into_iter().map(|(face, (mesh, _))| ShellPiece { face, mesh }).collect();
    out.sort_by_key(|p| p.face);
    out
}

/// The UVs of `source`'s triangle `slab.tri` at the point of it nearest to
/// `p`.
fn uvs_at(p: Vec3, slab: &Slab, source: &Face) -> ([f32; 2], [f32; 2]) {
    let [a, b, c] = slab.corners;
    let n = (b - a).cross(c - a);
    let q = p - n.normalize_or_zero() * (p - a).dot(n.normalize_or_zero());
    let area = n.length().max(1e-9);
    let wa = ((b - q).cross(c - q)).dot(n) / (area * area);
    let wb = ((c - q).cross(a - q)).dot(n) / (area * area);
    let (wa, wb) = (wa.clamp(0.0, 1.0), wb.clamp(0.0, 1.0));
    let wc = (1.0 - wa - wb).max(0.0);
    let sum = (wa + wb + wc).max(1e-6);
    let w = [wa / sum, wb / sum, wc / sum];
    let idx = &source.indices[slab.tri * 3..slab.tri * 3 + 3];
    let mix = |uv: &[[f32; 2]]| {
        if uv.len() != source.positions.len() {
            return [0.0; 2];
        }
        let s = idx.iter().zip(w).fold(Vec2::ZERO, |s, (&i, w)| s + Vec2::from(uv[i as usize]) * w);
        s.to_array()
    };
    (mix(&source.uv1), mix(&source.uv2))
}
