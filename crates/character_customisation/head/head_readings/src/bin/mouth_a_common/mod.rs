//! What the mouth readings 52, 53 and 54 share: the head frame, the lip paint's curves, the skin triangles, the front depth map and
//! the small numeric helpers, as `mouth_lib.py` and `mouth_mline.py` built them. Positions are in head-frame mm (x out to the head's
//! left, y up, z forward).

use head_readings::io;
use std::path::{Path, PathBuf};

pub const VC: usize = 4750;
pub const PX: f64 = 0.1;

pub type P3 = [f64; 3];

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME"))
}

pub fn data() -> PathBuf {
    home().join(".claude/tools/likeness-fit-data")
}

pub fn heads() -> Vec<String> {
    let v = io::json(&data().join("sliders/web/heads.json"));
    v.as_array().unwrap().iter().map(|h| h["name"].as_str().unwrap().to_string()).collect()
}

/// One of the lip paint's curves as sparse weights over the vertices, 43 points from one corner to the other.
pub type Curve = Vec<Vec<(usize, f64)>>;

pub fn anchors(name: &str) -> Curve {
    let path = match std::env::var("LIPS_RS") {
        Ok(p) => PathBuf::from(p),
        Err(_) => {
            let wt = std::env::var("WORKTREES").map(PathBuf::from).unwrap_or_else(|_| home().join("perso/kjk/.claude/worktrees"));
            wt.join("mh-mouth/crates/character_customisation/head/head_paint/src/lips.rs")
        }
    };
    let src = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let head = format!("pub const {name}: [Anchor; 43] = [");
    let start = src.find(&head).unwrap_or_else(|| panic!("{name} not in {}", path.display()));
    let block = &src[start..];
    let block = &block[..block.find("];").expect("end of the block")];
    let mut rows = Vec::new();
    for part in block.split("vertices: [").skip(1) {
        let (v, rest) = part.split_once("], weights: [").expect("weights");
        let w = rest.split_once(']').expect("end of weights").0;
        let v: Vec<usize> = v.split(", ").map(|x| x.parse().unwrap()).collect();
        let w: Vec<f64> = w.split(", ").map(|x| x.parse().unwrap()).collect();
        let mut row = vec![0.0; VC];
        for k in 0..3 {
            row[v[k]] += w[k];
        }
        rows.push(row.iter().enumerate().filter(|(_, w)| **w != 0.0).map(|(i, w)| (i, *w)).collect());
    }
    assert_eq!(rows.len(), 43, "{name}: {} anchors read, not 43", rows.len());
    rows
}

/// The two edges of the opening between the lips, and the line halfway between them.
pub struct Opening {
    pub upper: Curve,
    pub lower: Curve,
    pub mid: Curve,
}

pub fn opening() -> Opening {
    let (upper, lower) = (anchors("OPENING_UPPER"), anchors("OPENING_LOWER"));
    let mid = upper
        .iter()
        .zip(&lower)
        .map(|(u, l)| {
            let mut row = vec![0.0; VC];
            u.iter().for_each(|&(i, w)| row[i] += 0.5 * w);
            l.iter().for_each(|&(i, w)| row[i] += 0.5 * w);
            row.iter().enumerate().filter(|(_, w)| **w != 0.0).map(|(i, w)| (i, *w)).collect()
        })
        .collect();
    Opening { upper, lower, mid }
}

/// A row of weights times the positions, summed as numpy's dense product does: with fused multiply-adds, in two partial sums, one for
/// the vertices before 2,375 and one for the others.
pub fn dot(row: &[(usize, f64)], p: &[P3]) -> P3 {
    let mut s = [[0.0; 3]; 2];
    for &(i, w) in row {
        let part = &mut s[usize::from(i >= VC / 2)];
        for k in 0..3 {
            part[k] = w.mul_add(p[i][k], part[k]);
        }
    }
    [s[0][0] + s[1][0], s[0][1] + s[1][1], s[0][2] + s[1][2]]
}

/// `Frame::head`: from world metres to head-frame mm.
pub struct Frame {
    origin: P3,
    rot: [P3; 3],
    scale: f64,
}

impl Frame {
    pub fn load() -> Frame {
        let eyes = io::f64s(&data().join("sliders/input/base_eyes.bin"));
        let (e0, e1) = ([eyes[0], eyes[1], eyes[2]], [eyes[3], eyes[4], eyes[5]]);
        let origin = [(e0[0] + e1[0]) / 2.0, (e0[1] + e1[1]) / 2.0, (e0[2] + e1[2]) / 2.0];
        let mut x = [e0[0] - e1[0], e0[1] - e1[1], e0[2] - e1[2]];
        let apart = (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt();
        x.iter_mut().for_each(|v| *v /= apart);
        let mut y = [-x[1] * x[0], 1.0 - x[1] * x[1], -x[1] * x[2]];
        let yn = (y[0] * y[0] + y[1] * y[1] + y[2] * y[2]).sqrt();
        y.iter_mut().for_each(|v| *v /= yn);
        let mut z = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
        if z[2] < 0.0 {
            z.iter_mut().for_each(|v| *v = -*v);
        }
        Frame { origin, rot: [x, y, z], scale: 63.0 / apart }
    }

    pub fn local(&self, p: P3) -> P3 {
        let r = [p[0] - self.origin[0], p[1] - self.origin[1], p[2] - self.origin[2]];
        // numpy's matrix product fuses the multiply and the add, so the same rounding is needed to break ties between equal depths alike
        self.rot.map(|a| a[2].mul_add(r[2], a[1].mul_add(r[1], a[0] * r[0])) * self.scale)
    }

    /// A build's `<head>.bin` in head-frame mm.
    pub fn read_dir(&self, d: &Path, h: &str) -> Vec<P3> {
        io::f32s(&d.join(format!("{h}.bin"))).as_chunks::<3>().0.iter().map(|c| self.local([c[0] as f64, c[1] as f64, c[2] as f64])).collect()
    }
}

/// The triangles of the head whose three vertices are skin.
pub fn skin_triangles() -> Vec<[usize; 3]> {
    let sl = data().join("sliders");
    let skin = io::u8s(&sl.join("input/skin.bin"));
    io::u32s(&sl.join("web/triangles.bin"))
        .as_chunks::<3>()
        .0
        .iter()
        .map(|c| [c[0] as usize, c[1] as usize, c[2] as usize])
        .filter(|t| t.iter().all(|&v| skin[v] != 0))
        .collect()
}

/// KOTOR's head mesh in head-frame mm, and its triangles.
pub fn kotor_mesh(fr: &Frame, h: &str) -> (Vec<P3>, Vec<[usize; 3]>) {
    let input = data().join("sliders/input/heads").join(h);
    let v = io::f64s(&input.join("kotor_v.bin")).as_chunks::<3>().0.iter().map(|c| fr.local(*c)).collect();
    let f = io::u32s(&input.join("kotor_f.bin")).as_chunks::<3>().0.iter().map(|c| [c[0] as usize, c[1] as usize, c[2] as usize]).collect();
    (v, f)
}

/// The depth map of the front of the head round the mouth's middle `c`: the z of the frontmost surface per pixel, or -infinity where no
/// surface lies. Also the x and y of the map's left and top edges.
pub struct Depth {
    pub w: usize,
    pub h: usize,
    pub zb: Vec<f64>,
    pub x0: f64,
    pub y0: f64,
}

pub fn depth(p: &[P3], t: &[[usize; 3]], c: P3, half: f64) -> Depth {
    let w = (2.0 * (half + 4.0) / PX) as usize;
    let h = (24.0 / PX) as usize;
    let (x0, y0) = (c[0] - half - 4.0, c[1] + 12.0);
    let q: Vec<P3> = p.iter().map(|p| [(p[0] - x0) / PX, (y0 - p[1]) / PX, p[2]]).collect();
    let mut zb = vec![f64::NEG_INFINITY; w * h];
    let (wf, hf) = (w as f64, h as f64);
    for tri in t {
        let (a, b, cc) = (q[tri[0]], q[tri[1]], q[tri[2]]);
        let xmax = a[0].max(b[0]).max(cc[0]);
        let xmin = a[0].min(b[0]).min(cc[0]);
        let ymax = a[1].max(b[1]).max(cc[1]);
        let ymin = a[1].min(b[1]).min(cc[1]);
        let zmax = a[2].max(b[2]).max(cc[2]);
        if !(xmax >= 0.0 && xmin < wf && ymax >= 0.0 && ymin < hf && zmax > c[2] - 15.0) {
            continue;
        }
        let xa = xmin.floor().max(0.0) as usize;
        let xb = xmax.ceil().min(wf - 1.0) as usize;
        let ya = ymin.floor().max(0.0) as usize;
        let yb = ymax.ceil().min(hf - 1.0) as usize;
        let den = (b[1] - cc[1]) * (a[0] - cc[0]) + (cc[0] - b[0]) * (a[1] - cc[1]);
        if xb < xa || yb < ya || den.abs() < 1e-9 {
            continue;
        }
        for y in ya..=yb {
            let yy = y as f64 + 0.5;
            for x in xa..=xb {
                let xx = x as f64 + 0.5;
                let w0 = ((b[1] - cc[1]) * (xx - cc[0]) + (cc[0] - b[0]) * (yy - cc[1])) / den;
                let w1 = ((cc[1] - a[1]) * (xx - cc[0]) + (a[0] - cc[0]) * (yy - cc[1])) / den;
                let w2 = 1.0 - w0 - w1;
                if w0 >= -1e-6 && w1 >= -1e-6 && w2 >= -1e-6 {
                    let z = w0 * a[2] + w1 * b[2] + w2 * cc[2];
                    let s = &mut zb[y * w + x];
                    if z > *s {
                        *s = z;
                    }
                }
            }
        }
    }
    Depth { w, h, zb, x0, y0 }
}

/// `np.interp` for increasing `xs`: the end values (or `left` and `right`) outside the range.
pub fn interp(x: f64, xs: &[f64], ys: &[f64], left: f64, right: f64) -> f64 {
    let n = xs.len();
    if x > xs[n - 1] {
        return right;
    }
    if x < xs[0] {
        return left;
    }
    if n == 1 {
        return ys[0];
    }
    let j = xs.partition_point(|&v| v <= x).saturating_sub(1);
    if j >= n - 1 {
        return ys[n - 1];
    }
    let slope = (ys[j + 1] - ys[j]) / (xs[j + 1] - xs[j]);
    slope * (x - xs[j]) + ys[j]
}

/// `np.median`.
pub fn median(v: &[f64]) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = s.len();
    if n == 0 {
        return f64::NAN;
    }
    if n % 2 == 1 { s[n / 2] } else { (s[n / 2 - 1] + s[n / 2]) / 2.0 }
}

/// Python writes a nan as `nan`, Rust as `NaN`.
pub fn nan_text(s: String) -> String {
    s.replace("NaN", "nan")
}

/// The label and folder of each `label=dir` argument.
pub fn labelled(a: &str) -> (String, PathBuf) {
    let (l, d) = a.split_once('=').expect("label=dir");
    (l.to_string(), PathBuf::from(d))
}

/// KOTOR's lips, one entry per head (null when a head has none).
pub fn lips(path: &Path) -> serde_json::Value {
    io::json(path)
}
