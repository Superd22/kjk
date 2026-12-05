//! The shapes the detections share: a mesh's topology with its seams joined, its neighbouring triangles and edges, and the pairs of
//! triangles that cut through each other.

use std::collections::{HashMap, HashSet};

pub type V3 = [f64; 3];
pub type Tri = [V3; 3];

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

pub fn unit(a: V3) -> V3 {
    scale(a, 1.0 / norm(a).max(1e-12))
}

/// A triangle's normal times twice its area.
pub fn area_normal(t: &Tri) -> V3 {
    cross(sub(t[1], t[0]), sub(t[2], t[0]))
}

/// The angle between two directions, in degrees.
pub fn angle(a: V3, b: V3) -> f64 {
    (dot(a, b) / (norm(a) * norm(b)).max(1e-30)).clamp(-1.0, 1.0).acos().to_degrees()
}

/// A mesh's triangles with the copies of a vertex along its seams joined: `group` gives each vertex the number of its place on the
/// surface, so that two triangles on either side of a seam are neighbours.
pub struct Topology {
    pub triangles: Vec<[u32; 3]>,
    pub group: Vec<u32>,
    /// Each pair of triangles that share an edge.
    pub neighbours: Vec<(u32, u32)>,
    /// Each edge once, by one vertex of each of its two ends.
    pub edges: Vec<[u32; 2]>,
    /// Per group, one of its vertices and the groups it shares an edge with, by one vertex each.
    pub first: Vec<u32>,
    pub around: Vec<Vec<u32>>,
    /// Per group, the triangles with a corner there.
    pub tris_of: Vec<Vec<u32>>,
    /// Per group, whether it lies on the mesh's open edge, an edge with one triangle only.
    pub open: Vec<bool>,
}

impl Topology {
    pub fn new(triangles: Vec<[u32; 3]>, group: Vec<u32>) -> Topology {
        let groups = group.iter().map(|&g| g as usize + 1).max().unwrap_or(0);
        let mut first = vec![u32::MAX; groups];
        for (v, &g) in group.iter().enumerate() {
            if first[g as usize] == u32::MAX {
                first[g as usize] = v as u32;
            }
        }
        let mut by_edge: HashMap<(u32, u32), Vec<u32>> = HashMap::new();
        for (t, tri) in triangles.iter().enumerate() {
            for k in 0..3 {
                let (a, b) = (group[tri[k] as usize], group[tri[(k + 1) % 3] as usize]);
                if a != b {
                    by_edge.entry((a.min(b), a.max(b))).or_default().push(t as u32);
                }
            }
        }
        let mut neighbours = Vec::new();
        let mut edges = Vec::new();
        let mut open = vec![false; groups];
        let mut around: Vec<HashSet<u32>> = vec![HashSet::new(); groups];
        let mut keys: Vec<_> = by_edge.into_iter().collect();
        keys.sort_unstable_by_key(|(k, _)| *k);
        for ((a, b), ts) in keys {
            edges.push([first[a as usize], first[b as usize]]);
            around[a as usize].insert(first[b as usize]);
            around[b as usize].insert(first[a as usize]);
            if let [s, t] = ts[..] {
                neighbours.push((s, t));
            }
            if ts.len() == 1 {
                open[a as usize] = true;
                open[b as usize] = true;
            }
        }
        let around = around
            .into_iter()
            .map(|s| {
                let mut v: Vec<u32> = s.into_iter().collect();
                v.sort_unstable();
                v
            })
            .collect();
        let mut tris_of = vec![Vec::new(); groups];
        for (t, tri) in triangles.iter().enumerate() {
            for v in tri {
                let g = group[*v as usize] as usize;
                if tris_of[g].last() != Some(&(t as u32)) {
                    tris_of[g].push(t as u32);
                }
            }
        }
        Topology { triangles, group, neighbours, edges, first, around, tris_of, open }
    }

    /// A mesh whose vertices are each their own place.
    pub fn plain(triangles: Vec<[u32; 3]>, vertices: usize) -> Topology {
        Topology::new(triangles, (0..vertices as u32).collect())
    }

    /// Per group, the groups within `rings` edges of it, itself included.
    pub fn rings(&self, rings: usize) -> Vec<Vec<u32>> {
        (0..self.first.len())
            .map(|g| {
                if self.first[g] == u32::MAX {
                    return Vec::new();
                }
                let mut seen: std::collections::HashSet<u32> = std::collections::HashSet::from([g as u32]);
                let mut edge = vec![g as u32];
                for _ in 0..rings {
                    edge = edge.iter().flat_map(|&h| self.around[h as usize].iter().map(|&v| self.group[v as usize])).filter(|h| seen.insert(*h)).collect();
                }
                let mut out: Vec<u32> = seen.into_iter().collect();
                out.sort_unstable();
                out
            })
            .collect()
    }

    pub fn tri(&self, t: u32, pts: &[V3]) -> Tri {
        self.triangles[t as usize].map(|v| pts[v as usize])
    }

    /// Whether two triangles share a place on the surface.
    pub fn touch(&self, s: u32, t: u32) -> bool {
        let gs = self.triangles[s as usize].map(|v| self.group[v as usize]);
        self.triangles[t as usize].iter().any(|v| gs.contains(&self.group[*v as usize]))
    }
}

/// Whether the segment from `a` to `b` passes through the inside of triangle `t` (reading 152's test).
pub fn pierces(a: V3, b: V3, t: &Tri) -> bool {
    const EPS: f64 = 1e-6;
    let (e1, e2, d) = (sub(t[1], t[0]), sub(t[2], t[0]), sub(b, a));
    let h = cross(d, e2);
    let det = dot(e1, h);
    if det.abs() < 1e-12 {
        return false;
    }
    let s = sub(a, t[0]);
    let u = dot(s, h) / det;
    let q = cross(s, e1);
    let v = dot(d, q) / det;
    let w = dot(e2, q) / det;
    u > EPS && v > EPS && u + v < 1.0 - EPS && w > EPS && w < 1.0 - EPS
}

fn cut(a: &Tri, b: &Tri) -> bool {
    !apart(&bounds(a), &bounds(b)) && pierce_either(a, b)
}

fn pierce_either(a: &Tri, b: &Tri) -> bool {
    (0..3).any(|e| pierces(a[e], a[(e + 1) % 3], b) || pierces(b[e], b[(e + 1) % 3], a))
}

/// A triangle's box, its lowest and highest corner.
fn bounds(t: &Tri) -> [V3; 2] {
    [[0, 1, 2].map(|k| t[0][k].min(t[1][k]).min(t[2][k])), [0, 1, 2].map(|k| t[0][k].max(t[1][k]).max(t[2][k]))]
}

fn apart(a: &[V3; 2], b: &[V3; 2]) -> bool {
    (0..3).any(|k| a[1][k] < b[0][k] || b[1][k] < a[0][k])
}

/// The grid cell, in mm, that sorts triangles before they are tested against each other.
const CELL: f64 = 2.0;

fn cell_range(t: &Tri) -> ([i32; 3], [i32; 3]) {
    let lo = [0, 1, 2].map(|k| (t.iter().map(|p| p[k]).fold(f64::MAX, f64::min) / CELL).floor() as i32);
    let hi = [0, 1, 2].map(|k| (t.iter().map(|p| p[k]).fold(f64::MIN, f64::max) / CELL).floor() as i32);
    (lo, hi)
}

fn cells(t: &Tri) -> impl Iterator<Item = [i32; 3]> {
    let (lo, hi) = cell_range(t);
    (lo[0]..=hi[0]).flat_map(move |x| (lo[1]..=hi[1]).flat_map(move |y| (lo[2]..=hi[2]).map(move |z| [x, y, z])))
}

/// Triangles sorted into the cells of a box, each cell's list one after another in `items`.
struct Grid {
    lo: [i32; 3],
    size: [usize; 3],
    start: Vec<u32>,
    items: Vec<u32>,
}

impl Grid {
    /// The triangles `tris` that `keep` keeps, in the cells from `lo` to `hi`. A triangle reaching past the box is kept in the cells it
    /// has inside it.
    fn new(tris: &[Tri], keep: impl Fn(usize) -> bool, lo: [i32; 3], hi: [i32; 3]) -> Grid {
        let size = [0, 1, 2].map(|k| (hi[k] - lo[k] + 1).max(0) as usize);
        let mut count = vec![0u32; size[0] * size[1] * size[2] + 1];
        let g = Grid { lo, size, start: Vec::new(), items: Vec::new() };
        for (i, t) in tris.iter().enumerate() {
            if keep(i) {
                g.each(t, |c| count[c] += 1);
            }
        }
        let mut start = Vec::with_capacity(count.len());
        let mut sum = 0u32;
        for c in &count {
            start.push(sum);
            sum += c;
        }
        let mut fill = start.clone();
        let mut items = vec![0u32; sum as usize];
        for (i, t) in tris.iter().enumerate() {
            if keep(i) {
                g.each(t, |c| {
                    items[fill[c] as usize] = i as u32;
                    fill[c] += 1;
                });
            }
        }
        Grid { start, items, ..g }
    }

    /// `f` on the number of each cell of the box that `t` overlaps.
    fn each(&self, t: &Tri, mut f: impl FnMut(usize)) {
        let (lo, hi) = cell_range(t);
        let from = [0, 1, 2].map(|k| (lo[k] - self.lo[k]).max(0));
        let to = [0, 1, 2].map(|k| (hi[k] - self.lo[k]).min(self.size[k] as i32 - 1));
        for x in from[0]..=to[0] {
            for y in from[1]..=to[1] {
                for z in from[2]..=to[2] {
                    f((x as usize * self.size[1] + y as usize) * self.size[2] + z as usize);
                }
            }
        }
    }

    /// The triangles in the cells `t` overlaps, each once. `seen` holds, per triangle, the last `stamp` it was listed under.
    fn near(&self, t: &Tri, stamp: u32, seen: &mut [u32], out: &mut Vec<u32>) {
        out.clear();
        self.each(t, |c| {
            for &j in &self.items[self.start[c] as usize..self.start[c + 1] as usize] {
                if seen[j as usize] != stamp {
                    seen[j as usize] = stamp;
                    out.push(j);
                }
            }
        });
    }
}

fn finite(t: &Tri) -> bool {
    t.iter().flatten().all(|x| x.is_finite())
}

/// The pairs of a mesh's triangles that cut through each other, each pair once with the lower number first. Triangles that share a
/// place on the surface are not tested.
pub fn crossings(mesh: &Topology, pts: &[V3]) -> HashSet<(u32, u32)> {
    crossings_of_moved(mesh, pts, &vec![true; mesh.triangles.len()])
}

/// The pairs of a mesh's triangles that cut through each other where at least one of the two is `moved`, as `crossings` finds them.
/// Only the triangles near the moved ones are sorted into the grid.
pub fn crossings_of_moved(mesh: &Topology, pts: &[V3], moved: &[bool]) -> HashSet<(u32, u32)> {
    let tris: Vec<Tri> = (0..mesh.triangles.len() as u32).map(|t| mesh.tri(t, pts)).collect();
    let (mut lo, mut hi) = ([i32::MAX; 3], [i32::MIN; 3]);
    for (t, _) in tris.iter().zip(moved).filter(|(t, m)| **m && finite(t)) {
        let (a, b) = cell_range(t);
        for k in 0..3 {
            lo[k] = lo[k].min(a[k]);
            hi[k] = hi[k].max(b[k]);
        }
    }
    let mut found = HashSet::new();
    if lo[0] > hi[0] {
        return found;
    }
    let grid = Grid::new(&tris, |i| finite(&tris[i]), lo, hi);
    let boxes: Vec<[V3; 2]> = tris.iter().map(bounds).collect();
    let mut near: Vec<u32> = Vec::new();
    let mut seen = vec![u32::MAX; tris.len()];
    for (i, t) in tris.iter().enumerate() {
        if !moved[i] || !finite(t) {
            continue;
        }
        let i = i as u32;
        grid.near(t, i, &mut seen, &mut near);
        for &j in &near {
            if j == i || (moved[j as usize] && j < i) {
                continue;
            }
            if !apart(&boxes[i as usize], &boxes[j as usize]) && !mesh.touch(i, j) && pierce_either(t, &tris[j as usize]) {
                found.insert((i.min(j), i.max(j)));
            }
        }
    }
    found
}

/// The pairs of a triangle of `a` and a triangle of `b` that cut through each other.
pub fn crossings_between(a: &[Tri], b: &[Tri]) -> HashSet<(u32, u32)> {
    let mut grid: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
    for (i, t) in b.iter().enumerate() {
        for c in cells(t) {
            grid.entry(c).or_default().push(i as u32);
        }
    }
    let mut found = HashSet::new();
    for (i, t) in a.iter().enumerate() {
        for c in cells(t) {
            for &j in grid.get(&c).into_iter().flatten() {
                if !found.contains(&(i as u32, j)) && cut(t, &b[j as usize]) {
                    found.insert((i as u32, j));
                }
            }
        }
    }
    found
}
