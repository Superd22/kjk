//! The eyeball as an ellipsoid computed from the eye's opening.
//!
//! KOTOR's eyeball is a shallow cap that spans its painted opening from corner to corner. Ours is an ellipsoid whose centre is the eye
//! socket's (the mean of the eye's 8 eyeball-centre vertices, which only MakeHuman's eye sliders move) and whose axes are the head's
//! (+x, +y, +z). Only its three radii are fitted to the opening's edge loop each time the head's shape changes, so the white fills the
//! opening while the eye's place and the way it looks never follow the opening. It has no slider and no per-point push.
//!
//! The fit reads the skin round the eye seen from the front, as a depth map: the skin that may cover the eyeball (every triangle with
//! no hidden vertex), the hole where no such skin lies, which is the opening a viewer sees, and the skin's rim round that hole. The
//! surface is pulled to lie `Fit::clear` mm behind the rim, gently where it lies further back and hard where it would come through.
//! The skin up to `BAND` mm round the hole must stay at least `Fit::min_clear` in front of it, and the whole hole must lie inside its
//! outline seen from the front, so the white fills the opening from corner to corner. Last, the depth radius shrinks until no skin of
//! the band lies less than `Fit::min_clear` in front of it. The fit leans toward a sphere (`Fit::round`) where the rim alone
//! does not settle a radius.
//!
//! The points lie on `ball`'s grid of rings round the forward axis, each unit direction of the grid stretched by the three radii, so
//! `ball::triangles` and every reading that walks that grid read it as they read the sphere. The paint does not turn with the ellipsoid:
//! viewer 2 maps the eye's paint by each point's place seen from the front, and gaze slides the iris across the surface.

use crate::ball;
use crate::piece::V3;

/// How the ellipsoid is fitted. Lengths are in mm.
#[derive(Clone, Copy, Debug)]
pub struct Fit {
    /// How far behind each edge vertex the surface should lie.
    pub clear: f64,
    /// The least distance any edge vertex keeps in front of the surface, seen along the forward axis.
    pub min_clear: f64,
    /// How far past the hole's border the cap reaches, in mm seen from the front.
    pub cap_mm: f64,
    /// The weight that holds the three radii toward one another, against the edge loop's weight of 1 per vertex.
    pub round: f64,
    /// The weight that holds the depth radius toward the mean of the other two, on top of `round`.
    pub deep: f64,
}

impl Default for Fit {
    fn default() -> Fit {
        Fit { clear: 0.25, min_clear: 0.05, cap_mm: 1.0, round: 0.02, deep: 0.0 }
    }
}

/// An ellipsoid in metres: its centre, its three unit axes (across, up, forward) and its radius along each. Only its front cap is
/// drawn, just past the hole: in each of `SECTORS` directions round the forward axis seen from the front, the cap reaches `cap[k]` of
/// the way to the ellipsoid's outline, which is how far the hole reaches in that direction plus `Fit::cap_mm`. Behind the cap's rim the
/// surface runs back to the back pole as a cone, so no part of it reaches out past the opening under the skin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ellipsoid {
    pub centre: V3,
    pub axes: [V3; 3],
    pub radii: [f64; 3],
    pub cap: [f64; SECTORS],
}

/// The directions round the forward axis in which the cap's reach is kept, the first one along the across axis, counterclockwise
/// seen from the front.
pub const SECTORS: usize = 24;

/// How far past the hole's border the cap reaches, in mm seen from the front. Seen from three quarters, the corner shows deeper into
/// the opening than from the front, and a cap that stops just past the hole leaves the socket showing there.

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The eye's frame: the head's own axes.
const AXES: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// The skin round one eye seen from the front, as depth maps in the eye's frame (mm): the front-most skin that may cover the eyeball,
/// the hole where none does (the opening as a viewer sees it), the skin's rim round that hole, and the band of skin round the rim.
struct View {
    /// per pixel, the front-most skin's depth, or NaN where no skin lies
    depth: Vec<f64>,
    /// the rim: skin pixels next to the hole, as (x, y, depth)
    rim: Vec<V3>,
    /// skin pixels within `BAND` mm of the hole, as (x, y, depth)
    band: Vec<V3>,
    /// the hole's own border pixels, as (x, y)
    border: Vec<[f64; 2]>,
    /// the hole's centre and its half width and half height along the frame's axes
    centre: [f64; 2],
    half: [f64; 2],
}

/// Half the width of the window round the eye, and its pixel, in mm.
const HALF: f64 = 18.0;
const PX: f64 = 0.2;
/// How far round the hole the skin is kept clear of the eyeball, in mm.
const BAND: f64 = 4.0;
/// Skin this far behind the edge loop's mean, in mm, inside the opening counts as part of the hole.
const DEEP: f64 = 4.0;
/// How far the hole may reach past the edge loop's outline seen from the front, in mm.
const GROW: f64 = 1.5;

fn view(local: &[V3], tris: &[[u32; 3]], seen: &[bool], edge: &[u32], cut: f64) -> Option<View> {
    let n = (2.0 * HALF / PX) as usize;
    let mut depth = vec![f64::NAN; n * n];
    let ij = |x: f64| ((x + HALF) / PX - 0.5).floor() as i64;
    for (t, &ok) in tris.iter().zip(seen) {
        if !ok {
            continue;
        }
        let [a, b, c] = t.map(|v| local[v as usize]);
        if a[2].max(b[2]).max(c[2]) < cut {
            continue;
        }
        let (x0, x1) = (a[0].min(b[0]).min(c[0]), a[0].max(b[0]).max(c[0]));
        let (y0, y1) = (a[1].min(b[1]).min(c[1]), a[1].max(b[1]).max(c[1]));
        if x1 < -HALF || x0 > HALF || y1 < -HALF || y0 > HALF {
            continue;
        }
        let det = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
        if det.abs() < 1e-12 {
            continue;
        }
        for j in ij(y0).max(0)..=(ij(y1) + 1).min(n as i64 - 1) {
            let y = -HALF + (j as f64 + 0.5) * PX;
            for i in ij(x0).max(0)..=(ij(x1) + 1).min(n as i64 - 1) {
                let x = -HALF + (i as f64 + 0.5) * PX;
                let u = ((b[0] - x) * (c[1] - y) - (c[0] - x) * (b[1] - y)) / det;
                let v = ((c[0] - x) * (a[1] - y) - (a[0] - x) * (c[1] - y)) / det;
                let w = 1.0 - u - v;
                if u < -1e-9 || v < -1e-9 || w < -1e-9 {
                    continue;
                }
                let z = u * a[2] + v * b[2] + w * c[2];
                let d = &mut depth[j as usize * n + i as usize];
                if d.is_nan() || z > *d {
                    *d = z;
                }
            }
        }
    }
    // the hole: the pixels joined to the one nearest the edge loop's middle that show no skin, or skin more than DEEP behind the edge
    // loop's mean (skin of a lid folded back, which the eyeball must cover), inside the edge loop's outline seen from the front grown
    // by GROW
    let poly: Vec<[f64; 2]> = edge.iter().map(|&v| [local[v as usize][0], local[v as usize][1]]).collect();
    let inside = |x: f64, y: f64| -> bool {
        let mut c = false;
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            if (a[1] > y) != (b[1] > y) && x < a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                c = !c;
            }
        }
        c || poly.iter().zip(poly.iter().cycle().skip(1)).any(|(a, b)| {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let t = (((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
            (x - a[0] - t * dx).hypot(y - a[1] - t * dy) < GROW
        })
    };
    let at = |k: usize| [-HALF + ((k % n) as f64 + 0.5) * PX, -HALF + ((k / n) as f64 + 0.5) * PX];
    let open: Vec<bool> = (0..n * n).map(|k| (depth[k].is_nan() || depth[k] < -DEEP) && { let p = at(k); inside(p[0], p[1]) }).collect();
    let m = edge.iter().fold([0.0; 2], |s, &v| [s[0] + local[v as usize][0], s[1] + local[v as usize][1]]).map(|x| x / edge.len() as f64);
    let (ci, cj) = (ij(m[0]).clamp(0, n as i64 - 1) as usize, ij(m[1]).clamp(0, n as i64 - 1) as usize);
    let start = (0..n * n).filter(|&k| open[k]).min_by_key(|&k| {
        let (i, j) = ((k % n) as i64 - ci as i64, (k / n) as i64 - cj as i64);
        i * i + j * j
    })?;
    let mut hole = vec![false; n * n];
    hole[start] = true;
    let mut stack = vec![start];
    while let Some(k) = stack.pop() {
        let (i, j) = (k % n, k / n);
        if i == 0 || j == 0 || i == n - 1 || j == n - 1 {
            return None;
        }
        for q in [k - 1, k + 1, k - n, k + n] {
            if !hole[q] && open[q] {
                hole[q] = true;
                stack.push(q);
            }
        }
    }
    // the skin's distance from the hole in pixels, walked over the skin from the rim
    let mut dist = vec![u32::MAX; n * n];
    let mut queue = std::collections::VecDeque::new();
    let (mut rim, mut border) = (Vec::new(), Vec::new());
    for k in 0..n * n {
        let (i, j) = (k % n, k / n);
        if i == 0 || j == 0 || i == n - 1 || j == n - 1 {
            continue;
        }
        let near = [k - 1, k + 1, k - n, k + n];
        if hole[k] {
            if near.iter().any(|&q| !hole[q] && !depth[q].is_nan()) {
                border.push(at(k));
            }
        } else if !depth[k].is_nan() && !open[k] && near.iter().any(|&q| hole[q]) {
            dist[k] = 0;
            queue.push_back(k);
            let p = at(k);
            rim.push([p[0], p[1], depth[k]]);
        }
    }
    let far = (BAND / PX) as u32;
    let mut band = Vec::new();
    while let Some(k) = queue.pop_front() {
        let (i, j) = (k % n, k / n);
        if (i + j) % 2 == 0 {
            let p = at(k);
            band.push([p[0], p[1], depth[k]]);
        }
        if dist[k] >= far || i == 0 || j == 0 || i == n - 1 || j == n - 1 {
            continue;
        }
        for q in [k - 1, k + 1, k - n, k + n] {
            if dist[q] == u32::MAX && !depth[q].is_nan() && !hole[q] {
                dist[q] = dist[k] + 1;
                queue.push_back(q);
            }
        }
    }
    let hp: Vec<[f64; 2]> = (0..n * n).filter(|&k| hole[k]).map(at).collect();
    let (lo, hi) = hp.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(l, h), p| ([l[0].min(p[0]), l[1].min(p[1])], [h[0].max(p[0]), h[1].max(p[1])]));
    Some(View { depth, rim, band, border, centre: [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])], half: [0.5 * (hi[0] - lo[0]), 0.5 * (hi[1] - lo[1])] })
}

/// The surface's depth over (x, y) of the eye's frame, and the share of the way out to its outline seen from the front. `p` holds the
/// centre (mm, the socket's centre in the frame round the edge loop's mean) and the logs of the three radii.
fn surface(p: &[f64; 6], x: f64, y: f64) -> (Option<f64>, f64) {
    let r = [p[3].exp(), p[4].exp(), p[5].exp()];
    let (u, v) = ((x - p[0]) / r[0], (y - p[1]) / r[1]);
    let q = u * u + v * v;
    ((q < 1.0).then(|| p[2] + r[2] * (1.0 - q).sqrt()), q.sqrt())
}

/// The share of the way out to the outline, seen from the front, that the hole may reach.
const COVER: f64 = 0.97;

/// How strongly the eyeball is kept behind the skin and made to cover the hole, against the pull toward the rim.
const POKE_W: f64 = 30.0;
const COVER_W: f64 = 30.0;

/// The residuals of the fit, in mm: the rim's skin `clear` in front of the surface (pulled softly when the surface lies too far back
/// and hard when it comes through), the band's skin at least `min_clear` in front, the hole inside the outline seen from the front, and
/// the pulls toward a round shape.
fn residuals(p: &[f64; 6], v: &View, s: &Fit, out: &mut Vec<f64>) {
    out.clear();
    let r = [p[3].exp(), p[4].exp(), p[5].exp()];
    let mean = (r[0] * r[1] * r[2]).cbrt();
    let (wr, wp, wc) = (1.0 / (v.rim.len().max(1) as f64).sqrt(), POKE_W.sqrt() / (v.band.len().max(1) as f64).sqrt(), COVER_W.sqrt() / (v.border.len().max(1) as f64).sqrt());
    for q in &v.rim {
        out.push(match surface(p, q[0], q[1]) {
            (Some(z), _) => {
                let e = z - (q[2] - s.clear);
                wr * if e > 0.0 { POKE_W.sqrt() * e } else { e }
            }
            (None, o) => wr * POKE_W.sqrt() * (o - 1.0) * mean,
        });
    }
    for q in &v.band {
        out.push(match surface(p, q[0], q[1]) {
            (Some(z), _) => wp * (z - (q[2] - s.min_clear)).max(0.0),
            (None, _) => 0.0,
        });
    }
    for q in &v.border {
        let (_, o) = surface(p, q[0], q[1]);
        out.push(wc * (o - COVER).max(0.0) * mean);
    }
    let w = s.round.sqrt();
    out.push(w * (r[0] - r[1]));
    out.push(w * (r[1] - r[2]));
    out.push(w * (r[2] - r[0]));
    out.push(s.deep.sqrt() * (r[2] - 0.5 * (r[0] + r[1])));
}

/// Whether each triangle is skin that may cover the eyeball: none of its vertices is hidden (`hidden` holds 1 per hidden vertex).
pub fn seen(tris: &[[u32; 3]], hidden: &[u8]) -> Vec<bool> {
    tris.iter().map(|t| t.iter().all(|&v| hidden[v as usize] == 0)).collect()
}

/// Solves a small square system by Gaussian elimination with partial pivoting.
fn solve3(mut a: [[f64; 3]; 3], mut b: [f64; 3]) -> Option<[f64; 3]> {
    for c in 0..3 {
        let piv = (c..3).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[piv][c].abs() < 1e-15 {
            return None;
        }
        a.swap(c, piv);
        b.swap(c, piv);
        for r in c + 1..3 {
            let f = a[r][c] / a[c][c];
            for k in c..3 {
                a[r][k] -= f * a[c][k];
            }
            b[r] -= f * b[c];
        }
    }
    let mut x = [0.0; 3];
    for c in (0..3).rev() {
        x[c] = (b[c] - (c + 1..3).map(|k| a[c][k] * x[k]).sum::<f64>()) / a[c][c];
    }
    Some(x)
}

/// What the fit found, in mm: how far behind the rim's skin the surface lies (median and 90th percentile, 0 where it lies in front),
/// how far its front was drawn back to clear the band, and the share of the hole's border outside its outline.
#[derive(Clone, Copy, Debug, Default)]
pub struct Info {
    pub rim_gap: [f64; 2],
    pub moved_back: f64,
    pub uncovered: f64,
}

/// The socket's centre in metres: the mean of the eye's eyeball-centre vertices.
pub fn socket_centre(head: &[V3], ring: &[u32]) -> V3 {
    let n = ring.len() as f64;
    ring.iter().fold([0.0; 3], |m, &v| [0, 1, 2].map(|k| m[k] + head[v as usize][k] / n))
}

/// The ellipsoid of one eye, from the head's positions in metres, its triangles with whether each is skin that may cover the eyeball
/// (no hidden vertex), the opening's edge loop and the eye's eyeball-centre vertices. Returns None when the skin shows no hole round
/// the opening.
pub fn fit(head: &[V3], tris: &[[u32; 3]], seen: &[bool], edge: &[u32], ring: &[u32], s: &Fit) -> Option<(Ellipsoid, Info)> {
    let axes = AXES;
    let n = edge.len() as f64;
    let origin = edge.iter().fold([0.0; 3], |m, &v| [0, 1, 2].map(|k| m[k] + head[v as usize][k] / n));
    let c = socket_centre(head, ring).map(|x| x * 1000.0);
    let c = [0, 1, 2].map(|k| c[k] - 1000.0 * origin[k]);
    let local: Vec<V3> = head.iter().map(|p| axes.map(|a| 1000.0 * dot(sub(*p, origin), a))).collect();
    // skin more than CUT mm behind the opening (the back of the head, seen through the socket) is left out
    let view = view(&local, tris, seen, edge, -14.0)?;
    if std::env::var("ELLIPSOID_DEBUG").is_ok() {
        let n = (2.0 * HALF / PX) as usize;
        let mut img = String::new();
        for j in (0..n).rev().step_by(4) {
            for i in (0..n).step_by(2) {
                let d = view.depth[j * n + i];
                img.push(if d.is_nan() { '.' } else if d < -DEEP && false { 'o' } else if d > 0.0 { '#' } else if d > -5.0 { '+' } else { '-' });
            }
            img.push('\n');
        }
        eprintln!("hole centre {:?} half {:?}, rim {}, band {}, border {}\n{img}", view.centre, view.half, view.rim.len(), view.band.len(), view.border.len());
    }
    // the outline must reach the hole's farthest border round the fixed centre
    let far = view.border.iter().fold([0.0f64; 2], |m, q| [m[0].max((q[0] - c[0]).abs()), m[1].max((q[1] - c[1]).abs())]);
    let rim_z = {
        let mut z: Vec<f64> = view.rim.iter().map(|q| q[2]).collect();
        z.sort_by(f64::total_cmp);
        z[z.len() / 2]
    };
    let r0 = (rim_z - c[2]).max(far[0]).max(far[1]).clamp(6.0, 30.0);
    let mut p = [c[0], c[1], c[2], (far[0] / 0.9).max(r0).ln(), (far[1] / 0.9).max(r0).ln(), (rim_z - s.clear - c[2]).max(5.0).ln()];
    let (mut res, mut trial) = (Vec::new(), Vec::new());
    residuals(&p, &view, s, &mut res);
    let mut cost: f64 = res.iter().map(|x| x * x).sum();
    let mut lambda = 1e-2;
    for _ in 0..150 {
        let m = res.len();
        let mut jac = vec![[0.0; 3]; m];
        for k in 0..3 {
            let h = 1e-5;
            let (mut a, mut b) = (p, p);
            a[3 + k] += h;
            b[3 + k] -= h;
            let (mut ra, mut rb) = (Vec::new(), Vec::new());
            residuals(&a, &view, s, &mut ra);
            residuals(&b, &view, s, &mut rb);
            for i in 0..m {
                jac[i][k] = (ra[i] - rb[i]) / (2.0 * h);
            }
        }
        let mut jtj = [[0.0; 3]; 3];
        let mut jtr = [0.0; 3];
        for i in 0..m {
            for a in 0..3 {
                jtr[a] -= jac[i][a] * res[i];
                for b in 0..3 {
                    jtj[a][b] += jac[i][a] * jac[i][b];
                }
            }
        }
        let mut improved = false;
        for _ in 0..12 {
            let mut a = jtj;
            for k in 0..3 {
                a[k][k] = a[k][k] * (1.0 + lambda) + 1e-12;
            }
            let Some(step) = solve3(a, jtr) else { break };
            let mut np = p;
            for k in 0..3 {
                np[3 + k] += step[k];
            }
            for k in 3..6 {
                np[k] = np[k].clamp(5f64.ln(), 40f64.ln());
            }
            residuals(&np, &view, s, &mut trial);
            let c: f64 = trial.iter().map(|x| x * x).sum();
            if c < cost {
                improved = cost - c > 1e-10 * cost.max(1e-12);
                p = np;
                cost = c;
                std::mem::swap(&mut res, &mut trial);
                lambda = (lambda * 0.3).max(1e-9);
                break;
            }
            lambda *= 10.0;
        }
        if !improved {
            break;
        }
    }
    // the across and up radii grown together until the whole hole lies inside the outline seen from the front
    let reach = view.border.iter().map(|q| surface(&p, q[0], q[1]).1).fold(0.0, f64::max);
    if reach > COVER {
        p[3] += (reach / COVER).ln();
        p[4] += (reach / COVER).ln();
    }
    // the depth radius shrunk until the band's skin lies at least min_clear in front of the surface everywhere
    let front = p[5].exp();
    let depth = view.band.iter().filter_map(|q| surface(&p, q[0], q[1]).0.map(|z| ((q[2] - s.min_clear - p[2]) / ((z - p[2]) / front).max(1e-6)).max(1.0))).fold(front, f64::min);
    let back = front - depth;
    p[5] = depth.ln();
    let mut gaps: Vec<f64> = view.rim.iter().map(|q| surface(&p, q[0], q[1]).0.map_or(f64::INFINITY, |z| (q[2] - z).max(0.0))).collect();
    gaps.sort_by(f64::total_cmp);
    let pct = |f: f64| gaps[((gaps.len() - 1) as f64 * f) as usize];
    let uncovered = view.border.iter().filter(|q| surface(&p, q[0], q[1]).1 >= 1.0).count() as f64 / view.border.len().max(1) as f64;
    let _ = &view.depth;
    // the hole's reach in each sector, then the largest of each sector and its two neighbours, so the rim keeps clear of the hole
    let r = [p[3].exp(), p[4].exp(), p[5].exp()];
    let mut reach = [0.0f64; SECTORS];
    for q in &view.border {
        let (u, v) = ((q[0] - p[0]) / r[0], (q[1] - p[1]) / r[1]);
        let k = (((v.atan2(u) / std::f64::consts::TAU).rem_euclid(1.0) * SECTORS as f64) as usize).min(SECTORS - 1);
        // the border pixel moved cap_mm further out from the centre seen from the front
        let d = (q[0] - p[0]).hypot(q[1] - p[1]).max(1e-9);
        let (x, y) = (q[0] - p[0] + s.cap_mm * (q[0] - p[0]) / d, q[1] - p[1] + s.cap_mm * (q[1] - p[1]) / d);
        reach[k] = reach[k].max((x / r[0]).hypot(y / r[1]));
    }
    let cap: [f64; SECTORS] = std::array::from_fn(|k| {
        let m = reach[(k + SECTORS - 1) % SECTORS].max(reach[k]).max(reach[(k + 1) % SECTORS]);
        m.clamp(0.2, 1.0)
    });
    let centre = [0, 1, 2].map(|k| origin[k] + (p[0] * axes[0][k] + p[1] * axes[1][k] + p[2] * axes[2][k]) / 1000.0);
    Some((Ellipsoid { centre, axes, radii: r.map(|x| x / 1000.0), cap }, Info { rim_gap: [pct(0.5), pct(0.9)], moved_back: back, uncovered }))
}

impl Ellipsoid {
    /// The point of the surface along the unit direction `u` of the eye's frame (across, up, forward), on the unit sphere before the
    /// cap: a direction past the cap's rim is moved onto the cone from the rim to the back pole.
    pub fn capped(&self, u: V3) -> V3 {
        let q = u[0].hypot(u[1]);
        let (c, d) = if q > 1e-12 { (u[0] / q, u[1] / q) } else { (1.0, 0.0) };
        let reach = self.reach(d.atan2(c));
        let rim = reach.asin();
        let t = u[2].clamp(-1.0, 1.0).acos();
        if t <= rim {
            return u;
        }
        let s = (t - rim) / (std::f64::consts::PI - rim);
        [reach * (1.0 - s) * c, reach * (1.0 - s) * d, rim.cos() * (1.0 - s) - s]
    }

    /// The cap's reach at the angle `a` round the forward axis, from the across axis: straight between the middles of the sectors.
    pub fn reach(&self, a: f64) -> f64 {
        let x = (a / std::f64::consts::TAU).rem_euclid(1.0) * SECTORS as f64 - 0.5;
        let k = x.floor();
        let f = x - k;
        let i = (k as i64).rem_euclid(SECTORS as i64) as usize;
        self.cap[i] * (1.0 - f) + self.cap[(i + 1) % SECTORS] * f
    }

    /// The point of the surface along the unit direction `u` of the eye's frame (across, up, forward).
    pub fn at(&self, u: V3) -> V3 {
        let u = self.capped(u);
        [0, 1, 2].map(|k| self.centre[k] + (0..3).map(|a| self.radii[a] * u[a] * self.axes[a][k]).sum::<f64>())
    }

    /// The outward unit normal at the point along the unit direction `u` of the eye's frame.
    pub fn normal(&self, u: V3) -> V3 {
        let u = self.capped(u);
        let g = [u[0] / self.radii[0], u[1] / self.radii[1], u[2] / self.radii[2]];
        let n = [0, 1, 2].map(|k| (0..3).map(|a| g[a] * self.axes[a][k]).sum::<f64>());
        let l = dot(n, n).sqrt().max(1e-12);
        n.map(|x| x / l)
    }

    /// The surface's points on `ball`'s grid, ring after ring from the front pole, `ball::COLUMNS` per ring.
    pub fn points(&self) -> Vec<V3> {
        let mut p = Vec::with_capacity(ball::rings() * ball::COLUMNS);
        for i in 0..ball::rings() {
            for j in 0..ball::COLUMNS {
                p.push(self.at(ball::direction(i, j)));
            }
        }
        p
    }
}

