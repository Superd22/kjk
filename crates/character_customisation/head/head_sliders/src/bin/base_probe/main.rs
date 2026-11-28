#[path = "../base_build/mesh.rs"]
mod mesh;
use head_paint::lips::{OPENING_LOWER, OPENING_UPPER};
use mesh::*;
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let d = Path::new(&std::env::var("HOME").unwrap()).join(".claude/tools/likeness-fit-data");
    let m = Mesh::load(&d.join("sliders/input"));
    let full: Vec<P3> = if args[0].ends_with("base.bin") { points(&f64s(Path::new(&args[0]))) } else { f32s(Path::new(&args[0])).chunks_exact(3).map(|c| [c[0] as f64, c[1] as f64, c[2] as f64]).collect() };
    let fr = Frame::new(m.eyes);
    let pt = |a: &head_paint::folds::Anchor| fr.local((0..3).fold([0.0; 3], |s, k| add(s, scale(full[a.vertices[k] as usize], a.weights[k]))));
    for k in (0..10).chain(33..43) {
        let (u, l) = (pt(&OPENING_UPPER[k]), pt(&OPENING_LOWER[k]));
        println!("k{k:2} up {:7.2} {:7.2} {:7.2}  lo {:7.2} {:7.2} {:7.2}  gap y {:.2} z {:.2}", u[0], u[1], u[2], l[0], l[1], l[2], u[1] - l[1], u[2] - l[2]);
    }
    let x: Vec<P3> = m.merged(&full).iter().map(|&q| fr.local(q)).collect();
    let n = m.normals(&x);
    let c = pt(&OPENING_UPPER[0]);
    if let Some(xs) = std::env::var("SECTION").ok() {
        for xc in xs.split(',').map(|v| v.parse::<f64>().unwrap()) {
            println!("section x={xc}");
            let mut segs = Vec::new();
            for t in &m.tris {
                let p: Vec<P3> = t.iter().map(|&v| x[v]).collect();
                let mut pts = Vec::new();
                for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                    let (da, db) = (p[a][0] - xc, p[b][0] - xc);
                    if (da < 0.0) != (db < 0.0) {
                        let s = da / (da - db);
                        pts.push([p[a][1] + s * (p[b][1] - p[a][1]), p[a][2] + s * (p[b][2] - p[a][2])]);
                    }
                }
                let f = m.first[t[0]];
                let c = cross(sub(p[1], p[0]), sub(p[2], p[0]));
                let c = scale(c, 1.0 / norm(c));
                if pts.len() == 2 && (-75.0..-64.0).contains(&pts[0][0]) && pts[0][1] > 12.0 {
                    segs.push((pts[0], pts[1], c, m.mouth_bag[f]));
                }
            }
            segs.sort_by(|a, b| (a.0[0] + a.1[0]).total_cmp(&(b.0[0] + b.1[0])));
            for (a, b, c, bag) in segs {
                println!("  y {:7.2} z {:6.2} -> y {:7.2} z {:6.2}   n y {:5.2} z {:5.2} bag{}", a[0], a[1], b[0], b[1], c[1], c[2], bag as u8);
            }
        }
        return;
    }
    let r: f64 = args.get(1).map(|s| s.parse().unwrap()).unwrap_or(6.0);
    let mut v: Vec<usize> = (0..x.len()).filter(|&v| norm(sub(x[v], c)) < r).collect();
    v.sort_by(|&a, &b| x[a][0].total_cmp(&x[b][0]));
    println!("corner0 {:?}", c);
    for v in v {
        let f = m.first[v];
        println!("v{v:5} {:7.2} {:7.2} {:7.2} n {:5.2} {:5.2} {:5.2} skin{} line{} bag{} nb {:?}", x[v][0], x[v][1], x[v][2], n[v][0], n[v][1], n[v][2], m.skin[f] as u8, m.lip_line[f] as u8, m.mouth_bag[f] as u8, m.nb[v]);
    }
}
