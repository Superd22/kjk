//! Smooths a change of the head mesh, for the from-scratch KOTOR-average base (`mhonly/kbase.py`).
//!
//! The base is MakeHuman's sex base plus the average change of the free fits. That change also carries what the fits copied from
//! KOTOR's coarse triangles and from the slit between its lips: dents and lumps a few millimetres wide round the mouth. Taubin
//! smoothing of the change (a step toward the mean of the neighbours, then a slightly larger step back) takes out that fine part and
//! keeps the broad shape, so the fine shape of the base comes from MakeHuman's base alone. Only the change is smoothed, never the shape.
//!
//! Usage: `smooth_change <dir>`. The folder holds `tris.u32` (the merged triangles), `d.f64` (the change of each merged vertex, x y z)
//! and `meta.json` (`{"rounds": n}`). Writes `out.f64`, the smoothed change. With `w.f64` (a weight from 0 to 1 per merged vertex),
//! each vertex takes that share of the smoothed change and keeps the rest of its own.

use std::path::Path;

fn read<T: Copy>(path: &Path, from: fn([u8; 8]) -> T, size: usize) -> Vec<T> {
    let b = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    b.chunks_exact(size)
        .map(|c| {
            let mut a = [0u8; 8];
            a[..size].copy_from_slice(c);
            from(a)
        })
        .collect()
}

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("folder"));
    let meta: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("meta.json")).expect("meta.json")).expect("meta.json");
    let rounds = meta["rounds"].as_u64().expect("rounds") as usize;
    let tris = read(&dir.join("tris.u32"), |a| u32::from_le_bytes([a[0], a[1], a[2], a[3]]) as usize, 4);
    let mut d: Vec<[f64; 3]> = read(&dir.join("d.f64"), f64::from_le_bytes, 8).chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    let n = d.len();
    let own = d.clone();
    let w: Vec<f64> = if dir.join("w.f64").exists() { read(&dir.join("w.f64"), f64::from_le_bytes, 8) } else { vec![1.0; n] };
    let mut nb: Vec<Vec<usize>> = vec![Vec::new(); n];
    for t in tris.chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if !nb[a].contains(&b) {
                nb[a].push(b);
            }
            if !nb[b].contains(&a) {
                nb[b].push(a);
            }
        }
    }
    for _ in 0..rounds {
        for lam in [0.5, -0.53] {
            let step: Vec<[f64; 3]> = (0..n)
                .map(|i| {
                    if nb[i].is_empty() {
                        return [0.0; 3];
                    }
                    let mut m = [0.0; 3];
                    for &j in &nb[i] {
                        for c in 0..3 {
                            m[c] += d[j][c];
                        }
                    }
                    let k = nb[i].len() as f64;
                    [0, 1, 2].map(|c| lam * (m[c] / k - d[i][c]))
                })
                .collect();
            for (p, s) in d.iter_mut().zip(&step) {
                for c in 0..3 {
                    p[c] += s[c];
                }
            }
        }
    }
    for ((p, o), w) in d.iter_mut().zip(&own).zip(&w) {
        for c in 0..3 {
            p[c] = w * p[c] + (1.0 - w) * o[c];
        }
    }
    let out: Vec<u8> = d.iter().flat_map(|p| p.iter().flat_map(|v| v.to_le_bytes())).collect();
    std::fs::write(dir.join("out.f64"), out).expect("out.f64");
}
