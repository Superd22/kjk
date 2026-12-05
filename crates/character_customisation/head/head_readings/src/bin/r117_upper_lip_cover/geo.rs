//! The mouth's geometry for the two lip colour readings: the origin of the mouth on a build, the front profile of its skin along a column,
//! the line between the lips and the upper lip's crest. Everything is in millimetres of the world frame of the build.

use head_readings::io;
use std::path::{Path, PathBuf};

pub const VC: usize = 4750;

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME"))
}

pub fn data() -> PathBuf {
    home().join(".claude/tools/likeness-fit-data")
}

/// The 43 weights rows of one of the lip paint's curves in `lips.rs`, as dense rows over the 4,750 vertices.
pub fn anchors(name: &str) -> Vec<Vec<f64>> {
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
        rows.push(row);
    }
    assert_eq!(rows.len(), 43, "{name}: {} anchors read, not 43", rows.len());
    rows
}

fn apply(w: &[f64], p: &[[f64; 3]]) -> [f64; 3] {
    let mut o = [0.0; 3];
    for (v, &wv) in w.iter().enumerate() {
        if wv != 0.0 {
            for k in 0..3 {
                o[k] += wv * p[v][k];
            }
        }
    }
    o
}

/// What every head shares: the skin triangles, the curves of the opening between the lips.
pub struct Shared {
    pub skin_tris: Vec<[usize; 3]>,
    pub ou: Vec<Vec<f64>>,
    pub ol: Vec<Vec<f64>>,
    pub mid: Vec<Vec<f64>>,
}

impl Shared {
    pub fn load() -> Shared {
        let d = data().join("sliders");
        let t = io::u32s(&d.join("web/triangles.bin"));
        let skin: Vec<bool> = io::u8s(&d.join("input/skin.bin")).iter().map(|&b| b != 0).collect();
        let skin_tris = t.as_chunks::<3>().0.iter().map(|c| [c[0] as usize, c[1] as usize, c[2] as usize]).filter(|t| t.iter().all(|&v| skin[v])).collect();
        let ou = anchors("OPENING_UPPER");
        let ol = anchors("OPENING_LOWER");
        let mid = ou.iter().zip(&ol).map(|(a, b)| a.iter().zip(b).map(|(x, y)| 0.5 * (x + y)).collect()).collect();
        Shared { skin_tris, ou, ol, mid }
    }
}

/// One build: its vertices in mm, the origin of the mouth (the middle of the line between the lips) and, once asked for, the skin samples.
pub struct Head<'a> {
    pub sh: &'a Shared,
    pub p: Vec<[f64; 3]>,
    pub origin: [f64; 3],
    ws: Option<Vec<[f64; 3]>>,
}

impl<'a> Head<'a> {
    pub fn new(sh: &'a Shared, bdir: &Path, h: &str) -> Head<'a> {
        let f = io::f32s(&bdir.join(format!("{h}.bin")));
        let p: Vec<[f64; 3]> = f.as_chunks::<3>().0.iter().map(|c| [c[0] as f64 * 1000.0, c[1] as f64 * 1000.0, c[2] as f64 * 1000.0]).collect();
        assert_eq!(p.len(), VC, "{h}.bin has {} vertices", p.len());
        let a = apply(&sh.ou[21], &p);
        let b = apply(&sh.ol[21], &p);
        let origin = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]), 0.5 * (a[2] + b[2])];
        Head { sh, p, origin, ws: None }
    }

    /// The frontmost z per y bin of the column at x (mm from the origin), over the skin samples.
    pub fn wprofile(&mut self, x: f64) -> (Vec<f64>, Vec<f64>) {
        let (half, dv) = (0.6, 0.25);
        let o = self.origin;
        if self.ws.is_none() {
            let n = 6;
            let mut out = Vec::new();
            for t in &self.sh.skin_tris {
                let (a, b, c) = (self.p[t[0]], self.p[t[1]], self.p[t[2]]);
                let cen = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0, (a[2] + b[2] + c[2]) / 3.0];
                if !((cen[0] - o[0]).abs() < 40.0 && (cen[1] - o[1]).abs() < 30.0 && cen[2] > o[2] - 20.0) {
                    continue;
                }
                for i in 0..=n {
                    for j in 0..=(n - i) {
                        let mut q = [0.0; 3];
                        for k in 0..3 {
                            q[k] = a[k] + (b[k] - a[k]) * i as f64 / n as f64 + (c[k] - a[k]) * j as f64 / n as f64;
                        }
                        out.push(q);
                    }
                }
            }
            self.ws = Some(out);
        }
        let mut best: std::collections::BTreeMap<i64, f64> = std::collections::BTreeMap::new();
        for s in self.ws.as_ref().unwrap() {
            if (s[0] - o[0] - x).abs() < half {
                let k = ((s[1] - o[1]) / dv).round_ties_even() as i64;
                let e = best.entry(k).or_insert(f64::NEG_INFINITY);
                if s[2] > *e {
                    *e = s[2];
                }
            }
        }
        (best.keys().map(|&k| k as f64 * dv).collect(), best.values().copied().collect())
    }

    /// The height of the line between the lips (world y over the origin) at x over the origin.
    pub fn wopen(&self, x: f64) -> f64 {
        let c: Vec<[f64; 3]> = self.sh.mid.iter().map(|w| {
            let a = apply(w, &self.p);
            [a[0] - self.origin[0], a[1] - self.origin[1], a[2] - self.origin[2]]
        }).collect();
        let mut i: Vec<usize> = (0..c.len()).collect();
        i.sort_by(|&a, &b| c[a][0].partial_cmp(&c[b][0]).unwrap());
        let xp: Vec<f64> = i.iter().map(|&k| c[k][0]).collect();
        let fp: Vec<f64> = i.iter().map(|&k| c[k][1]).collect();
        interp(x, &xp, &fp)
    }
}

/// numpy.interp for one x.
pub fn interp(x: f64, xp: &[f64], fp: &[f64]) -> f64 {
    let n = xp.len();
    if x <= xp[0] {
        return fp[0];
    }
    if x >= xp[n - 1] {
        return fp[n - 1];
    }
    let j = xp.partition_point(|&v| v <= x) - 1;
    let slope = (fp[j + 1] - fp[j]) / (xp[j + 1] - xp[j]);
    slope * (x - xp[j]) + fp[j]
}

/// numpy.arange(start, stop, step).
pub fn arange(start: f64, stop: f64, step: f64) -> Vec<f64> {
    let n = ((stop - start) / step).ceil().max(0.0) as usize;
    (0..n).map(|i| start + i as f64 * step).collect()
}

/// The gaussian smoothing the readings use: a kernel of 9 samples 0.25 mm apart with the given sigma, over the series padded with its end values.
pub fn smooth(z: &[f64], sigma: f64) -> Vec<f64> {
    let mut k: Vec<f64> = (-4..=4).map(|i| (-0.5 * ((i as f64 * 0.25 / sigma) * (i as f64 * 0.25 / sigma))).exp()).collect();
    let s: f64 = k.iter().sum();
    k.iter_mut().for_each(|v| *v /= s);
    let n = z.len();
    (0..n).map(|i| (0..9).map(|j| z[(i + j).saturating_sub(4).min(n - 1)] * k[j]).sum()).collect()
}

/// numpy.gradient with a spacing of h.
pub fn gradient(f: &[f64], h: f64) -> Vec<f64> {
    let n = f.len();
    (0..n)
        .map(|i| if i == 0 { (f[1] - f[0]) / h } else if i == n - 1 { (f[n - 1] - f[n - 2]) / h } else { (f[i + 1] - f[i - 1]) / (2.0 * h) })
        .collect()
}

/// The a* of CIE Lab of an sRGB colour with channels 0 to 255.
pub fn lab_a(rgb: &[f64]) -> f64 {
    let c: Vec<f64> = rgb.iter().map(|v| {
        let v = v / 255.0;
        if v > 0.04045 { ((v + 0.055) / 1.055).powf(2.4) } else { v / 12.92 }
    }).collect();
    let m = [[0.4124, 0.3576, 0.1805], [0.2126, 0.7152, 0.0722], [0.0193, 0.1192, 0.9505]];
    let w = [0.95047, 1.0, 1.08883];
    let f = |i: usize| {
        let xyz = (m[i][0] * c[0] + m[i][1] * c[1] + m[i][2] * c[2]) / w[i];
        if xyz > 0.008856 { xyz.cbrt() } else { 7.787 * xyz + 16.0 / 116.0 }
    };
    500.0 * (f(0) - f(1))
}

/// The upper lip's crest at x: the height of the crest, of the nose's base, of the line between the lips, and of the crest's top edge.
pub fn wcrest(h: &mut Head, x: f64) -> (f64, f64, f64, f64) {
    let (y, z) = h.wprofile(x);
    let yo = h.wopen(x);
    let g = arange(yo, yo + 30.0, 0.25);
    let zi: Vec<f64> = g.iter().map(|&v| interp(v, &y, &z)).collect();
    let zs = smooth(&zi, 0.5);
    let sl = gradient(&zs, 0.25);
    let nb = (0..g.len()).find(|&i| g[i] > yo + 6.0 && sl[i] > 1.2).unwrap_or(g.len() - 1);
    let (a, b) = ([g[0], zs[0]], [g[nb], zs[nb]]);
    let ln = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    let t = [(b[0] - a[0]) / ln, (b[1] - a[1]) / ln];
    let d: Vec<f64> = (0..=nb).map(|i| (zs[i] - a[1]) * t[0] - (g[i] - a[0]) * t[1]).collect();
    let mut i = 4;
    for k in 5..d.len() {
        if d[k] > d[i] {
            i = k;
        }
    }
    let mut j = i;
    while j < nb && d[j + 1] >= d[i] - 0.5 {
        j += 1;
    }
    (g[i], g[nb], yo, g[j])
}

/// The lip colour samples of one page read: x, y, z in mm and the colour of every point seen from the front.
pub fn samples(path: &Path) -> Vec<[f64; 6]> {
    io::f32s(path).as_chunks::<6>().0.iter().map(|c| [c[0] as f64 * 1000.0, c[1] as f64 * 1000.0, c[2] as f64 * 1000.0, c[3] as f64, c[4] as f64, c[5] as f64]).collect()
}

/// The rows of the samples in a column (within 0.5 mm of x over the origin) and between two heights, with the frontmost row of each
/// 0.25 mm bin: the height of each bin over the origin and its row.
pub fn column(s: &[[f64; 6]], o: [f64; 3], x: f64, lo: f64, hi: f64) -> (Vec<f64>, Vec<[f64; 6]>) {
    let mut best: std::collections::BTreeMap<i64, [f64; 6]> = std::collections::BTreeMap::new();
    for r in s {
        if (r[0] - o[0] - x).abs() < 0.5 && r[1] - o[1] > lo && r[1] - o[1] < hi {
            let k = ((r[1] - o[1]) / 0.25).round_ties_even() as i64;
            match best.get(&k) {
                Some(b) if r[2] <= b[2] => {}
                _ => {
                    best.insert(k, *r);
                }
            }
        }
    }
    (best.keys().map(|&k| k as f64 * 0.25).collect(), best.into_values().collect())
}

/// The share of rows whose a* is under -20 (the flat green marker of the lip colour).
pub fn green_share(rows: &[[f64; 6]]) -> f64 {
    rows.iter().filter(|r| lab_a(&r[3..6]) < -20.0).count() as f64 / rows.len() as f64
}

pub fn median(v: &mut [f64]) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { 0.5 * (v[n / 2 - 1] + v[n / 2]) }
}

pub fn pct(x: f64) -> String {
    format!("{:.0}%", x * 100.0)
}
