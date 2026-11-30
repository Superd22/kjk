//! The readings of makehuman_test/skull_measure.py (reading 78): the outline from above at six heights, the bulges over five regions and the
//! rough size of the skull, on KOTOR's heads and on builds. The report (reading 78's second step) uses the same constants.
#![allow(dead_code)]

use crate::ckdtree::CkdTree;
use crate::data::{self, Merged, V3};
use crate::geom::*;
use crate::json::J;
use crate::npy::{self, round_to};
use std::collections::HashMap;
use std::path::PathBuf;

pub const CENTRE_Z: f64 = -40.0;
pub const EAR_Z: f64 = -80.0;
pub const PARTS: [(&str, f64, f64); 3] = [("front", 0.0, 25.0), ("corner", 25.0, 60.0), ("side", 60.0, 111.0)];
pub const BULGE_R: f64 = 25.0;
pub const REGIONS: [&str; 5] = ["temple", "side over the ear", "top", "back", "below the ear"];
pub const PLANES: [&str; 6] = ["brow", "eyes", "cheekbone", "nose base", "mouth", "jaw"];
pub const ROUGH: [&str; 4] = ["width", "length", "height", "back slope"];

/// The rays' angles in radians, from -110 to 110 degrees every 2 degrees.
pub fn ang() -> Vec<f64> {
    (0..111).map(|i| (-110.0 + 2.0 * i as f64).to_radians()).collect()
}

/// The region of each point of the bulge reading by its place in the head frame (0 outside them, else the index into REGIONS plus one).
fn region(p: V3) -> u8 {
    let (x, y, z) = (p[0].abs(), p[1], p[2]);
    let ear = x > 50.0 && y > -45.0 && y < 22.0 && z > -118.0 && z < -62.0;
    let mut out = 0;
    if y > 0.0 && y < 45.0 && z > -55.0 && z < -8.0 && x > 38.0 {
        out = 1;
    }
    if y > -10.0 && y < 60.0 && z <= -55.0 && z > -120.0 && x > 45.0 && !ear {
        out = 2;
    }
    if y >= 60.0 && out == 0 {
        out = 3;
    }
    if z <= -120.0 && y > -50.0 && y < 60.0 {
        out = 4;
    }
    if (-65.0..=-35.0).contains(&y) && z > -112.0 && z < -75.0 && x > 30.0 && !ear {
        out = 5;
    }
    out
}

/// The heights of the six planes of each head (skull_measure.heights), from the landmarks of KOTOR's middle profile.
pub struct Heights(HashMap<String, Landmarks>);

impl Heights {
    /// The landmarks file of the readings, or the landmarks computed from KOTOR's raw meshes where it is missing.
    pub fn load(names: &[String]) -> Heights {
        let file = data::data_dir().join("makehuman_test/skull/readings/skull_kotor_landmarks.json");
        let mut map = HashMap::new();
        if file.exists() {
            let d = crate::json::load(&file);
            for h in names {
                let l = &d[h];
                map.insert(h.clone(), Landmarks { subnasale: crate::json::f(&l["subnasale"]), mouth: crate::json::f(&l["mouth"]), menton: crate::json::f(&l["menton"]) });
            }
        } else {
            for h in names {
                let (kv, kt) = data::kotor_raw(h);
                map.insert(h.clone(), landmarks(&kv, &kt));
            }
        }
        Heights(map)
    }

    pub fn of(&self, h: &str) -> Vec<(&'static str, f64)> {
        let l = &self.0[h];
        vec![("brow", 12.0), ("eyes", 0.0), ("cheekbone", 0.35 * l.subnasale), ("nose base", l.subnasale), ("mouth", l.mouth), ("jaw", 0.5 * (l.mouth + l.menton))]
    }
}

/// The outline's radii at height y, and the segments they come from.
pub fn outline(v: &[V3], t: &[[usize; 3]], y: f64, ang: &[f64]) -> (Vec<f64>, Vec<Seg>) {
    let seg = slice_segments(v, t, y);
    let r = radial(&seg, [0.0, CENTRE_Z], ang);
    (r, seg)
}

/// The points where the rays end, in (x, z).
pub fn ray_points(r: &[f64], ang: &[f64]) -> Vec<[f64; 2]> {
    r.iter().zip(ang).map(|(&r, &a)| [a.sin() * r, CENTRE_Z + a.cos() * r]).collect()
}

/// The half width in front of the ear's root and the front's depth, from an outline's segments.
pub fn proportions(seg: &[Seg]) -> (f64, f64) {
    if seg.is_empty() {
        return (f64::NAN, f64::NAN);
    }
    let pts: Vec<[f64; 2]> = seg.iter().flat_map(|s| [s[0], s[1]]).filter(|p| p[1] > EAR_Z).collect();
    if pts.is_empty() {
        return (f64::NAN, f64::NAN);
    }
    let w = pts.iter().map(|p| p[0].abs()).fold(f64::NEG_INFINITY, f64::max);
    let front_at = |x0: f64| -> f64 {
        let mut best = f64::NAN;
        for s in seg {
            let (a, b) = (s[0], s[1]);
            for sg in [1.0, -1.0] {
                let (xa, xb) = (sg * a[0], sg * b[0]);
                if (xa - x0) * (xb - x0) <= 0.0 && xa != xb {
                    let z = a[1] + (x0 - xa) / (xb - xa) * (b[1] - a[1]);
                    if best.is_nan() || z > best {
                        best = z;
                    }
                }
            }
        }
        best
    };
    (w, front_at(0.5 * w) - front_at(0.8 * w))
}

/// The bulge reading at points every 3 mm over the skin: the points, their height over the local mean in mm, and their regions.
pub struct Bulge {
    pub q: Vec<V3>,
    pub h: Vec<f64>,
    pub reg: Vec<u8>,
}

pub const CENTRE: V3 = [0.0, -20.0, -70.0];

pub fn bulge(pts: &[V3], which: &[u32], tri_normals: &[V3]) -> Bulge {
    let mut keys: Vec<([i64; 3], u32)> = pts.iter().enumerate().map(|(i, p)| ([0, 1, 2].map(|k| (p[k] / 3.0).round_ties_even() as i64), i as u32)).collect();
    keys.sort_unstable();
    let mut keep: Vec<usize> = Vec::new();
    let mut last: Option<[i64; 3]> = None;
    for (k, i) in &keys {
        if last != Some(*k) {
            keep.push(*i as usize);
            last = Some(*k);
        }
    }
    let mut q = Vec::new();
    let mut qn = Vec::new();
    let mut reg = Vec::new();
    for &i in &keep {
        let p = pts[i];
        let r = region(p);
        if r == 0 {
            continue;
        }
        let n = tri_normals[which[i] as usize];
        let s = dot(n, sub(p, CENTRE));
        let flip = if s > 0.0 { 1.0 } else if s < 0.0 { -1.0 } else { 0.0 };
        q.push(p);
        qn.push(n.map(|c| c * flip));
        reg.push(r);
    }
    let grid = Grid::new(pts.to_vec(), BULGE_R);
    let h: Vec<f64> = q
        .iter()
        .zip(&qn)
        .map(|(p, n)| {
            let mut sum = [0.0; 3];
            let mut count = 0usize;
            grid.ball(*p, BULGE_R, |i| {
                for (s, g) in sum.iter_mut().zip(grid.pts[i]) {
                    *s += g;
                }
                count += 1;
            });
            dot(*n, sub(*p, sum.map(|c| c / count as f64)))
        })
        .collect();
    Bulge { q, h, reg }
}

/// The rough skull: the width, the length, the height and the back's slope.
pub fn skull_rough(v: &[V3]) -> [f64; 4] {
    let mut width = f64::NAN;
    let mut wmax = f64::NEG_INFINITY;
    let mut top = f64::NEG_INFINITY;
    let mut back = f64::INFINITY;
    let mut fmax = f64::NEG_INFINITY;
    let mut have_f = false;
    let mut b: Vec<[f64; 2]> = Vec::new();
    for p in v {
        if p[1] > 45.0 && p[1] < 90.0 {
            wmax = wmax.max(p[0].abs());
        }
        if p[0].abs() < 30.0 {
            top = top.max(p[1]);
            if p[1] > -20.0 {
                back = back.min(p[2]);
            }
        }
        if p[0].abs() < 4.0 {
            if p[1] > 36.0 && p[1] < 44.0 {
                fmax = fmax.max(p[2]);
                have_f = true;
            }
            if p[2] < -100.0 && p[1] > 0.0 && p[1] < 60.0 {
                b.push([p[1], p[2]]);
            }
        }
    }
    if wmax.is_finite() {
        width = 2.0 * wmax;
    }
    let length = if have_f { fmax - back } else { f64::NAN };
    let mut slope = f64::NAN;
    if b.len() > 3 {
        let n = b.len() as f64;
        let my = b.iter().map(|p| p[0]).sum::<f64>() / n;
        let mz = b.iter().map(|p| p[1]).sum::<f64>() / n;
        let sxy: f64 = b.iter().map(|p| (p[0] - my) * (p[1] - mz)).sum();
        let sxx: f64 = b.iter().map(|p| (p[0] - my) * (p[0] - my)).sum();
        slope = (-(sxy / sxx)).atan().to_degrees();
    }
    [width, length, top, slope]
}

/// KOTOR's surface of a head sampled every 1 mm with its normals turned outward, to measure how far points stand outside it.
pub struct KSurf {
    surf: CkdTree,
    p: Vec<V3>,
    n: Vec<V3>,
    verts: CkdTree,
    filled: Option<Vec<bool>>,
}

impl KSurf {
    pub fn new(m: &Merged, dirs: &HashMap<String, PathBuf>, h: &str) -> KSurf {
        let (kv, kt, fl) = data::kotor_surface(m, dirs, h);
        let (p, which) = sample(&kv, &kt, 1.0);
        let tn = normals(&kv, &kt);
        let n: Vec<V3> = p
            .iter()
            .zip(&which)
            .map(|(p, &w)| {
                let n = tn[w as usize];
                let s = dot(n, sub(*p, CENTRE));
                let flip = if s > 0.0 { 1.0 } else if s < 0.0 { -1.0 } else { 0.0 };
                n.map(|c| c * flip)
            })
            .collect();
        KSurf { surf: CkdTree::new3(&p), p, n, verts: CkdTree::new3(&kv), filled: fl }
    }

    /// How far each point stands outside KOTOR's surface along its normal (mm), and whether the nearest KOTOR skin is filled.
    pub fn standoff(&self, q: &[V3]) -> (Vec<f64>, Vec<bool>) {
        let res: Vec<(f64, bool)> = q
            .iter()
            .map(|&p| {
            let (i, _) = self.surf.nearest(&p);
            let cp = self.p[i];
            let s = dot(sub(p, cp), self.n[i]);
            let f = match &self.filled {
                Some(fl) => fl[self.verts.nearest(&cp).0],
                None => false,
            };
            (s, f)
            })
            .collect();
        (res.iter().map(|r| r.0).collect(), res.iter().map(|r| r.1).collect())
    }
}

/// Each point's standoff minus the mean standoff of the points within `r` mm.
pub fn local(q: &[V3], s: &[f64], r: f64) -> Vec<f64> {
    let grid = Grid::new(q.to_vec(), r);
    s.iter()
        .zip(q)
        .map(|(sv, p)| {
            let mut sum = 0.0;
            let mut count = 0usize;
            grid.ball(*p, r, |i| {
                sum += s[i];
                count += 1;
            });
            sv - sum / count as f64
        })
        .collect()
}

fn round_all(a: &[f64], d: i32) -> Vec<f64> {
    a.iter().map(|&x| round_to(x, d)).collect()
}

/// What `read` needs besides the mesh: the head's name and heights, the marks of filled vertices, and the KOTOR surface for the stand-off.
pub struct Ctx<'a> {
    pub h: &'a str,
    pub heights: &'a Heights,
    pub filled: Option<&'a [bool]>,
    pub against: Option<&'a KSurf>,
    pub skip: Option<&'a [bool]>,
    /// Only the bulge and its stand-off are read (a KOTOR head against its nearest other head).
    pub bulge_only: bool,
}

/// Every reading of one head (skull_measure.read).
pub fn read(v: &[V3], t: &[[usize; 3]], c: &Ctx) -> J {
    let ang = ang();
    let mut out: Vec<(&str, J)> = Vec::new();
    if !c.bulge_only {
        let mut outline_j = Vec::new();
        let mut props_j = Vec::new();
        let mut filled_j = Vec::new();
        let mut z_j = Vec::new();
        for (nm, y) in c.heights.of(c.h) {
            let (r, seg) = outline(v, t, y, &ang);
            let (w, d) = proportions(&seg);
            let pp = ray_points(&r, &ang);
            if let Some(filled) = c.filled {
                let idx: Vec<usize> = (0..v.len()).filter(|&i| (v[i][1] - y).abs() < 6.0).collect();
                let mut fl = vec![false; r.len()];
                if !idx.is_empty() {
                    let tv = CkdTree::new2(&idx.iter().map(|&i| [v[i][0], v[i][2]]).collect::<Vec<_>>());
                    for (k, p) in pp.iter().enumerate() {
                        if r[k].is_finite() {
                            fl[k] = filled[idx[tv.nearest(p).0]];
                        }
                    }
                }
                filled_j.push((nm.to_string(), J::Bools(fl)));
            }
            z_j.push((nm.to_string(), J::Floats(pp.iter().map(|p| p[1]).collect())));
            outline_j.push((nm.to_string(), J::Floats(r)));
            props_j.push((nm.to_string(), J::Floats(vec![w, d])));
        }
        out.push(("outline", J::Obj(outline_j)));
        out.push(("props", J::Obj(props_j)));
        if c.filled.is_some() {
            out.push(("filled", J::Obj(filled_j)));
        }
        out.push(("z", J::Obj(z_j)));
    }
    let (pts, which) = sample(v, t, 1.0);
    let tn = normals(v, t);
    let mut b = bulge(&pts, &which, &tn);
    let vtree = CkdTree::new3(v);
    if let Some(skip) = c.skip {
        let keep: Vec<bool> = b.q.iter().map(|p| !skip[vtree.nearest(p).0]).collect();
        let pick = |k: &Vec<bool>, i: usize| k[i];
        let q: Vec<V3> = b.q.iter().enumerate().filter(|(i, _)| pick(&keep, *i)).map(|(_, p)| *p).collect();
        let h: Vec<f64> = b.h.iter().enumerate().filter(|(i, _)| keep[*i]).map(|(_, x)| *x).collect();
        let reg: Vec<u8> = b.reg.iter().enumerate().filter(|(i, _)| keep[*i]).map(|(_, x)| *x).collect();
        b = Bulge { q, h, reg };
    }
    let fq: Vec<bool> = match c.filled {
        Some(f) => b.q.iter().map(|p| f[vtree.nearest(p).0]).collect(),
        None => vec![false; b.q.len()],
    };
    let mut bj = vec![
        ("p", J::Points(b.q.iter().map(|p| p.map(|x| round_to(x, 2))).collect())),
        ("h", J::Floats(round_all(&b.h, 3))),
        ("region", J::Strs(b.reg.iter().map(|&r| REGIONS[r as usize - 1].to_string()).collect())),
        ("filled", J::Bools(fq)),
    ];
    if let Some(ks) = c.against {
        let (so, kf) = ks.standoff(&b.q);
        let lo = local(&b.q, &so, 40.0);
        bj.push(("standoff", J::Floats(round_all(&so, 3))));
        bj.push(("local", J::Floats(round_all(&lo, 3))));
        bj.push(("kfilled", J::Bools(kf)));
    }
    out.push(("bulge", J::obj(bj)));
    if !c.bulge_only {
        let r = skull_rough(&pts);
        out.push(("rough", J::obj(ROUGH.iter().zip(r).map(|(k, x)| (*k, J::Num(x))).collect())));
    }
    J::obj(out)
}

#[allow(unused)]
fn unused() {
    let _ = npy::mean(&[]);
}
