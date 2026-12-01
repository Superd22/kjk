//! Checks that the ears follow the head's sliders without tearing. For each slider at its low and its high end, the other sliders at the
//! head's own values, it builds the head from a kit that `kjk_head` wrote and measures every edge of the head's triangles that touches an
//! ear's flap against the same edge on the sex's base. It prints, per slider end, the most an edge is stretched and squeezed, and the
//! worst slider ends overall.
//!
//! `EDGES=inside|root|skin` measures only the edges inside the flaps, the edges from a flap to the head, or the head's own edges within
//! three rings of a flap, for comparison.
//!
//! `ear_check [<kit folder>] [<how many worst ends to list>]`, by default `kjk-artifacts/designer-head` and 12.

use std::collections::HashSet;
use std::path::PathBuf;

fn length(p: &[[f64; 3]], a: u32, b: u32) -> f64 {
    let (a, b) = (p[a as usize], p[b as usize]);
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let folder = PathBuf::from(args.next().unwrap_or(head_live::FOLDER.into()));
    let worst: usize = args.next().map_or(12, |n| n.parse().expect("how many worst ends"));
    let kit = head_live::Kit::read(&folder).unwrap_or_else(|e| panic!("{e}"));
    let ear: HashSet<u32> = kit.ear_members.iter().flatten().copied().collect();
    let kind = std::env::var("EDGES").unwrap_or("touching".into());
    let mut near: HashSet<u32> = ear.clone();
    for _ in 0..3 {
        let grown: Vec<u32> = kit.head_triangles.chunks(3).filter(|t| t.iter().any(|v| near.contains(v))).flatten().copied().collect();
        near.extend(grown);
    }
    let mut edges: Vec<(u32, u32)> = Vec::new();
    for t in kit.head_triangles.chunks(3) {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let (ea, eb) = (ear.contains(&a), ear.contains(&b));
            let keep = match kind.as_str() {
                "inside" => ea && eb,
                "root" => ea != eb,
                "skin" => !ea && !eb && near.contains(&a) && near.contains(&b),
                _ => ea || eb,
            };
            if a < b && keep {
                edges.push((a, b));
            }
        }
    }
    let base: Vec<[f64; 3]> = kit.start.as_chunks::<3>().0.iter().map(|p| p.map(f64::from)).collect();
    let rest: Vec<f64> = edges.iter().map(|&(a, b)| length(&base, a, b)).collect();
    let measure = |values: &[f32]| -> (f64, f64) {
        let world = kit.world(values);
        let mut most = (f64::MAX, 0.0f64);
        for (k, &(a, b)) in edges.iter().enumerate() {
            if rest[k] < 1e-6 {
                continue;
            }
            let r = length(&world, a, b) / rest[k];
            most = (most.0.min(r), most.1.max(r));
        }
        most
    };
    let own = kit.meta.values();
    let (lo, hi) = measure(&own);
    println!("{} ear vertices, {} edges touching them", ear.len(), edges.len());
    println!("at the head's own values: edges from {lo:.3} to {hi:.3} times their length on the base");
    let mut ends: Vec<(String, f64, f64)> = Vec::new();
    for (k, s) in kit.meta.sliders.iter().enumerate() {
        for (end, v) in [("low", s.low), ("high", s.high)] {
            let mut values = own.clone();
            values[k] = v;
            let (lo, hi) = measure(&values);
            ends.push((format!("{} / {} at its {end} end ({v})", s.tab, s.name), lo, hi));
        }
    }
    ends.sort_by(|a, b| (b.2 / b.1).total_cmp(&(a.2 / a.1)));
    println!("the {worst} worst slider ends, by the most stretched edge over the most squeezed:");
    for (name, lo, hi) in ends.iter().take(worst) {
        println!("  {name}: from {lo:.3} to {hi:.3}");
    }
    let (lo, hi) = ends.iter().fold((f64::MAX, 0.0f64), |m, e| (m.0.min(e.1), m.1.max(e.2)));
    println!("over all {} slider ends: from {lo:.3} to {hi:.3}", ends.len());
}
