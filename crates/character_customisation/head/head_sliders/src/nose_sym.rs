//! The nose's symmetry pass (decision 79). Our head mesh's vertices are not laid out mirror-symmetrically, so a slider that slides
//! skin along the surface leaves the two sides of the nose different, although every slider is built symmetrical. After the sliders,
//! this pass moves each vertex of the nose a share of the way, along its normal, toward the mirror image of the other side's surface,
//! a few times over. Where a round turns a triangle over, as it can in the crease above the wing, the vertices there slide along the
//! skin until it faces the way it did. It adds no vertices and changes no stored data, and the same values give the same result on any head.
//!
//! It runs where the head is built (`SliderSet::build`) and where the solver measures it (`Evaluator::positions`), so the solve
//! measures the surface that is shown. It is off unless `NOSE_SYM=1` is set when the tools run, or when the browser module is built.

use crate::measure::Frame;
use crate::{V3, add, cross, dot, length, normalize, scale, sub};

/// The rounds of the pass, and the share of the gap each round closes.
const ROUNDS: usize = 4;
const SHARE: f64 = 0.5;
/// The most times a round's turned triangles are untangled.
const UNTANGLE: usize = 40;
/// Where the pass acts, in mm in the head's frame of the eyes (x across, y up from the eyes, z out): fully within these bounds, fading
/// to nothing over `FADE` mm beyond them. It stays below the eye line, and above the upper lip.
const X_FULL: f64 = 22.0;
const Y_TOP: f64 = -20.0;
const Y_BOTTOM: f64 = -56.0;
const Z_FRONT: f64 = 15.0;
const FADE: f64 = 5.0;
/// The size of the grid's cells that the nearest-triangle search uses (mm).
const CELL: f64 = 3.0;

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    static HELD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `f` with the pass off on this thread, for a tool that runs the pass itself once on a whole head built from parts.
#[cfg(not(target_arch = "wasm32"))]
pub fn held<R>(f: impl FnOnce() -> R) -> R {
    let was = HELD.with(|h| h.replace(true));
    let r = f();
    HELD.with(|h| h.set(was));
    r
}

pub fn on() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    if HELD.with(|h| h.get()) {
        return false;
    }
    if option_env!("NOSE_SYM_BUILD").is_some() {
        return true;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| std::env::var("NOSE_SYM").is_ok_and(|v| v == "1"))
    }
    #[cfg(target_arch = "wasm32")]
    {
        false
    }
}

fn smooth_step(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How much of the pass a point in the frame gets, from 0 to 1.
fn weight(q: V3) -> f64 {
    let wx = 1.0 - smooth_step((q[0].abs() - X_FULL) / FADE);
    let wy = (1.0 - smooth_step((q[1] - Y_TOP) / FADE)) * (1.0 - smooth_step((Y_BOTTOM - q[1]) / FADE));
    let wz = smooth_step((q[2] - Z_FRONT) / FADE);
    wx * wy * wz
}

/// The point of triangle (a, b, c) nearest to p.
fn nearest_on_triangle(p: V3, a: V3, b: V3, c: V3) -> V3 {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return add(a, scale(ab, d1 / (d1 - d3)));
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return add(a, scale(ac, d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return add(b, scale(sub(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6))));
    }
    let denom = 1.0 / (va + vb + vc);
    add(a, add(scale(ab, vb * denom), scale(ac, vc * denom)))
}

/// Applies the pass to `p` (metres, in the head's space), whose triangles are `triangles` (indices into `p`).
pub fn apply(p: &mut [V3], triangles: &[[u32; 3]]) {
    let frame = Frame::head();
    let mut local: Vec<V3> = p.iter().map(|&q| frame.local(q)).collect();
    let w: Vec<f64> = local.iter().map(|&q| weight(q)).collect();
    let moving: Vec<usize> = (0..p.len()).filter(|&i| w[i] > 0.0).collect();
    if moving.is_empty() {
        return;
    }
    // the triangles the mirrored points are looked up on: those within reach of the moving vertices
    let near = |q: V3| q[0].abs() < X_FULL + FADE + 4.0 && q[1] < Y_TOP + FADE + 4.0 && q[1] > Y_BOTTOM - FADE - 4.0 && q[2] > Z_FRONT - 4.0;
    let region: Vec<[u32; 3]> = triangles.iter().copied().filter(|t| t.iter().any(|&i| near(local[i as usize]))).collect();
    let face_normal = |t: &[u32; 3], q: &[V3]| {
        let [a, b, c] = t.map(|i| q[i as usize]);
        let n = cross(sub(b, a), sub(c, a));
        if length(n) == 0.0 { n } else { normalize(n) }
    };
    let first: Vec<V3> = region.iter().map(|t| face_normal(t, &local)).collect();
    let mut ring: Vec<Vec<usize>> = vec![Vec::new(); p.len()];
    for t in &region {
        for a in 0..3 {
            let (i, j) = (t[a] as usize, t[(a + 1) % 3] as usize);
            if !ring[i].contains(&j) {
                ring[i].push(j);
                ring[j].push(i);
            }
        }
    }
    // the pairs of the region's triangles that share an edge and met at under 45 degrees, which must not fold over each other
    let mut edges: std::collections::HashMap<(u32, u32), Vec<usize>> = std::collections::HashMap::new();
    for (k, t) in region.iter().enumerate() {
        for a in 0..3 {
            let (i, j) = (t[a], t[(a + 1) % 3]);
            edges.entry((i.min(j), i.max(j))).or_default().push(k);
        }
    }
    let pairs: Vec<[usize; 2]> = edges.values().filter(|f| f.len() == 2 && dot(first[f[0]], first[f[1]]) > 0.707).map(|f| [f[0], f[1]]).collect();
    for _ in 0..ROUNDS {
        // the vertex normals, from the region's triangles
        let mut normal = vec![[0.0; 3]; p.len()];
        for t in &region {
            let [a, b, c] = t.map(|i| local[i as usize]);
            let n = cross(sub(b, a), sub(c, a));
            for &i in t {
                normal[i as usize] = add(normal[i as usize], n);
            }
        }
        // a grid of the region's triangles over x and y, for the nearest-triangle search
        let key = |x: f64, y: f64| ((x / CELL).floor() as i64, (y / CELL).floor() as i64);
        let mut grid: std::collections::HashMap<(i64, i64), Vec<usize>> = std::collections::HashMap::new();
        for (k, t) in region.iter().enumerate() {
            let q = t.map(|i| local[i as usize]);
            let (x0, x1) = (q.iter().map(|v| v[0]).fold(f64::MAX, f64::min), q.iter().map(|v| v[0]).fold(f64::MIN, f64::max));
            let (y0, y1) = (q.iter().map(|v| v[1]).fold(f64::MAX, f64::min), q.iter().map(|v| v[1]).fold(f64::MIN, f64::max));
            let (a, b) = (key(x0, y0), key(x1, y1));
            for gx in a.0..=b.0 {
                for gy in a.1..=b.1 {
                    grid.entry((gx, gy)).or_default().push(k);
                }
            }
        }
        let moves: Vec<(usize, V3)> = moving
            .iter()
            .filter_map(|&i| {
                let n = normal[i];
                if length(n) == 0.0 {
                    return None;
                }
                let n = normalize(n);
                let q = local[i];
                let m = [-q[0], q[1], q[2]];
                let c = key(m[0], m[1]);
                let mut best: Option<(f64, V3)> = None;
                for gx in c.0 - 1..=c.0 + 1 {
                    for gy in c.1 - 1..=c.1 + 1 {
                        for &k in grid.get(&(gx, gy)).map(|v| v.as_slice()).unwrap_or(&[]) {
                            let [a, b, cc] = region[k].map(|j| local[j as usize]);
                            let s = nearest_on_triangle(m, a, b, cc);
                            let d = length(sub(s, m));
                            if best.is_none_or(|(bd, _)| d < bd) {
                                best = Some((d, s));
                            }
                        }
                    }
                }
                let (d, s) = best?;
                if d > 2.0 * CELL {
                    return None;
                }
                let s_back = [-s[0], s[1], s[2]];
                let gap = dot(sub(s_back, q), n);
                Some((i, scale(n, SHARE * w[i] * gap)))
            })
            .collect();
        for (i, d) in moves {
            local[i] = add(local[i], d);
        }
        // where a round turned a triangle over, its vertices and their neighbours slide along the skin toward their neighbours' middle
        // until it faces the way it did, which changes the layout there and not the shape
        for _ in 0..UNTANGLE {
            let now: Vec<V3> = region.iter().map(|t| face_normal(t, &local)).collect();
            let mut bad: Vec<usize> = (0..region.len()).filter(|&k| dot(now[k], first[k]) < 0.3).collect();
            bad.extend(pairs.iter().filter(|&&[a, b]| dot(now[a], now[b]) < 0.0).flat_map(|&[a, b]| [a, b]));
            if bad.is_empty() {
                break;
            }
            let mut near: Vec<usize> = bad.iter().flat_map(|&k| region[k].iter().flat_map(|&i| std::iter::once(i as usize).chain(ring[i as usize].iter().copied()))).filter(|&i| w[i] > 0.0).collect();
            near.sort_unstable();
            near.dedup();
            let mut normal = vec![[0.0; 3]; p.len()];
            for t in &region {
                let n = face_normal(t, &local);
                for &i in t {
                    normal[i as usize] = add(normal[i as usize], n);
                }
            }
            let slide: Vec<(usize, V3)> = near
                .iter()
                .filter(|&&i| !ring[i].is_empty() && length(normal[i]) > 0.0)
                .map(|&i| {
                    let mid = scale(ring[i].iter().fold([0.0; 3], |a, &j| add(a, local[j])), 1.0 / ring[i].len() as f64);
                    let l = sub(mid, local[i]);
                    let n = normalize(normal[i]);
                    (i, scale(sub(l, scale(n, dot(l, n))), 0.5))
                })
                .collect();
            for (i, d) in slide {
                local[i] = add(local[i], d);
            }
        }
    }
    for &i in &moving {
        p[i] = frame.world(local[i]);
    }
}
