//! Samples KOTOR's paint baked into our layout at every vertex of our fitted head, next to the head's shape there, for the study of the
//! colour that KOTOR paints on creases, ridges and the places of the face. This is an analysis tool and never ships.
//!
//! For each layout vertex it writes one row: the head's name, the mesh vertex, its layout point in pixels of the 2,048-pixel texture,
//! the vertex's position in millimetres, how far the vertex
//! stands out of the surface around it at 3, 7 and 20 mm (in millimetres, negative in a crease), the sky light within 25 mm, and the mean
//! Lab colour of the bake's painted pixels within 4 pixels of the vertex's layout point. A vertex with fewer than 20 painted pixels around
//! it gets no row.
//!
//! Usage: form_colour <live dir> <kotor texture dir> <out.csv> <name> ...
//! The live dir is the live paint's data folder, with `layout/uv.f64`, `layout/vmap.u32`, `layout/mesh_tris.u32` and `heads/<name>.f64`.

use head_paint::colour::srgb_to_lab;
use head_paint::shading::SKY_REACH;
use head_paint::surface::Surface;
use std::io::Write;
use std::path::Path;

const SCALES: [f64; 3] = [0.003, 0.007, 0.020];
const RADIUS: i64 = 4;
const MIN_PIXELS: usize = 20;

fn f64s(path: &Path) -> Vec<f64> {
    std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())).as_chunks::<8>().0.iter().map(|c| f64::from_le_bytes(*c)).collect()
}

fn u32s(path: &Path) -> Vec<u32> {
    std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())).as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c)).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 5 {
        eprintln!("Usage: form_colour <live dir> <kotor texture dir> <out.csv> <name> ...");
        std::process::exit(2);
    }
    let live = Path::new(&args[1]);
    let textures = Path::new(&args[2]);
    let uv: Vec<[f64; 2]> = f64s(&live.join("layout/uv.f64")).chunks(2).map(|c| [c[0], c[1]]).collect();
    let vmap = u32s(&live.join("layout/vmap.u32"));
    let triangles: Vec<[u32; 3]> = u32s(&live.join("layout/mesh_tris.u32")).chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
    let mut out = std::io::BufWriter::new(std::fs::File::create(&args[3]).expect("out"));
    writeln!(out, "head,vertex,px,py,x,y,z,h3,h7,h20,sky,L,a,b").unwrap();
    for name in &args[4..] {
        let positions: Vec<[f64; 3]> = f64s(&live.join(format!("heads/{name}.f64"))).chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
        let image = image::open(textures.join(format!("{name}_ours.jpg"))).unwrap_or_else(|e| panic!("{name}: {e}")).to_rgb8();
        let (w, h) = (image.width() as i64, image.height() as i64);
        let surface = Surface::new(&positions, &triangles);
        let mut rows = 0;
        for (k, point) in uv.iter().enumerate() {
            let m = vmap[k] as usize;
            if !surface.is_used(m) {
                continue;
            }
            let (cx, cy) = ((point[0] * w as f64) as i64, ((1.0 - point[1]) * h as f64) as i64);
            let (mut sum, mut n) = ([0.0; 3], 0usize);
            for dy in -RADIUS..=RADIUS {
                for dx in -RADIUS..=RADIUS {
                    let (x, y) = (cx + dx, cy + dy);
                    if x < 0 || y < 0 || x >= w || y >= h {
                        continue;
                    }
                    let p = image.get_pixel(x as u32, y as u32).0;
                    let grey = p.iter().all(|&c| (c as i32 - 123).abs() <= 3);
                    if grey || p.iter().all(|&c| c < 8) {
                        continue;
                    }
                    let lab = srgb_to_lab(p.map(|c| c as f64 / 255.0));
                    for c in 0..3 {
                        sum[c] += lab[c];
                    }
                    n += 1;
                }
            }
            if n < MIN_PIXELS {
                continue;
            }
            let lab = sum.map(|s| s / n as f64);
            let hs = SCALES.map(|s| 1000.0 * surface.bump(m, s));
            let sky = surface.horizon(m, SKY_REACH).sky().uniform;
            let p = positions[m].map(|v| 1000.0 * v);
            writeln!(out, "{name},{m},{cx},{cy},{:.2},{:.2},{:.2},{:.4},{:.4},{:.4},{:.4},{:.2},{:.2},{:.2}", p[0], p[1], p[2], hs[0], hs[1], hs[2], sky, lab[0], lab[1], lab[2]).unwrap();
            rows += 1;
        }
        eprintln!("{name}: {rows} rows");
    }
}
