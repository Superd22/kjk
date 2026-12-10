//! Loaders for the files the readings read. Each fails loudly with the path when a file is missing or has the wrong size.

use std::path::Path;

fn bytes(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Little-endian float32 values, such as a build's positions (`<head>.bin`, `<head>.full.bin`).
pub fn f32s(path: &Path) -> Vec<f32> {
    bytes(path).chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect()
}

/// Little-endian float64 values.
pub fn f64s(path: &Path) -> Vec<f64> {
    bytes(path).chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect()
}

/// Little-endian uint32 values, such as triangles (`full_tris.bin`).
pub fn u32s(path: &Path) -> Vec<u32> {
    bytes(path).chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect()
}

/// Raw bytes, such as a mask with one byte per vertex.
pub fn u8s(path: &Path) -> Vec<u8> {
    bytes(path)
}

/// A JSON file.
pub fn json(path: &Path) -> serde_json::Value {
    serde_json::from_slice(&bytes(path)).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// An OBJ file's vertices and triangles (the first index of each face corner, from 0).
pub fn obj(path: &Path) -> (Vec<[f64; 3]>, Vec<[u32; 3]>) {
    let text = String::from_utf8(bytes(path)).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let (mut v, mut t) = (Vec::new(), Vec::new());
    for l in text.lines() {
        let mut w = l.split_whitespace();
        match w.next() {
            Some("v") => {
                let p: Vec<f64> = w.take(3).map(|x| x.parse().unwrap()).collect();
                v.push([p[0], p[1], p[2]]);
            }
            Some("f") => {
                let f: Vec<u32> = w.take(3).map(|x| x.split('/').next().unwrap().parse::<u32>().unwrap() - 1).collect();
                t.push([f[0], f[1], f[2]]);
            }
            _ => {}
        }
    }
    (v, t)
}
