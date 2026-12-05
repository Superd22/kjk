//! Reading 118, lips shut in B M P. Does the mouth open and close cleanly in lip sync? Reads the skins of each head at rest and held in
//! each lip-sync shape of the talk clip, against a reference read (viewer 2):
//! - crossed: the lips pass through each other. Along the middle of the opening (its points 12 to 30 of 43), the lip paint's upper edge sinks
//!   under its lower edge by more than 0.3 mm beyond where it lies at rest;
//! - turned: skin triangles of the mouth and 10 mm round it whose normal turned by more than 90 degrees against the head at rest, leaving
//!   out the slit (triangles with a corner within 1.5 mm of the opening);
//! - open: the opening's height in the middle, in each shape;
//! - overlap: how far the lips already pass each other at rest in the middle of the mouth.
//!
//! A head is flagged when, over all its shapes, it turns more than TURN_MARGIN (2) triangles more than the reference head does, crosses in a
//! shape where the reference does not, overlaps by more than 0.5 mm at rest, or opens less than half as wide.
//! Usage: r118_lips_shut_bmp <reference dir> <label=dir> ...   env OUT (json of every reading)

mod mouth;

use mouth::*;
use std::collections::BTreeMap;
use std::path::Path;

/// One shape of a head: what the readings say of it.
struct Pose {
    overlap: f64,
    cross: f64,
    turned: i64,
    open: f64,
}

/// The poses of one head, in the order of the page read's file.
type Head = Vec<(String, Pose)>;

fn read(m: &Mouth, d: &Path, h: &str) -> Head {
    let poses = read_poses(&d.join(format!("{h}.json")));
    let rest = &poses.iter().find(|p| p.0 == "rest").expect("a rest pose").1;
    let r = m.kit(rest);
    let n0 = m.normals(&r);
    let g0: Vec<f64> = m.gap_y(&r).iter().map(|v| v.min(0.0)).collect();
    let g0min = g0.iter().copied().fold(f64::INFINITY, f64::min);
    poses.iter().map(|(s, v)| {
        let p = m.kit(v);
        let g = m.gap_y(&p);
        let cross = g0.iter().zip(&g).map(|(a, b)| a - b).fold(f64::NEG_INFINITY, f64::max);
        let n = m.normals(&p);
        let turned = n.iter().zip(&n0).filter(|(a, b)| a[0] * b[0] + a[1] * b[1] + a[2] * b[2] < 0.0).count() as i64;
        (s.clone(), Pose { overlap: -g0min, cross, turned, open: m.open_mid(&p) })
    }).collect()
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { 0.5 * (v[n / 2 - 1] + v[n / 2]) }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let m = Mouth::load();
    let turn_margin: i64 = std::env::var("TURN_MARGIN").map_or(2, |v| v.parse().unwrap());
    let rows: Vec<(String, String)> = args[2..].iter().map(|a| { let (l, d) = a.split_once('=').unwrap(); (l.to_string(), d.to_string()) }).collect();
    let heads = heads();
    let read_all = |d: &str| -> Vec<(String, Head)> {
        let names: Vec<&String> = heads.iter().filter(|h| Path::new(d).join(format!("{h}.json")).exists()).collect();
        let per = names.len().div_ceil(std::thread::available_parallelism().map_or(4, |n| n.get())).max(1);
        std::thread::scope(|sc| {
            let hs: Vec<_> = names.chunks(per).map(|ch| {
                let m = &m;
                sc.spawn(move || ch.iter().map(|h| ((*h).clone(), read(m, Path::new(d), h))).collect::<Vec<_>>())
            }).collect();
            hs.into_iter().flat_map(|t| t.join().unwrap()).collect()
        })
    };
    let mut all: Vec<(String, Vec<(String, Head)>)> = vec![("reference".into(), read_all(&args[1]))];
    for (l, d) in &rows {
        all.push((l.clone(), read_all(d)));
    }
    let refm: BTreeMap<&str, &Head> = all[0].1.iter().map(|(h, x)| (h.as_str(), x)).collect();
    for (lab, set) in &all {
        let mut flags = Vec::new();
        for (h, x) in set {
            let rf = refm.get(h.as_str()).copied();
            let mut why = Vec::new();
            for (s, p) in x {
                let rcross = rf.map_or(0.0, |r| r.iter().find(|q| q.0 == *s).unwrap_or_else(|| panic!("{h}: no pose {s} in the reference")).1.cross);
                if p.cross > 0.3 && rcross <= 0.3 {
                    why.push(format!("{s} crossed {:.1} mm", p.cross));
                }
            }
            let tn: i64 = x.iter().map(|q| q.1.turned).sum();
            let tr: i64 = rf.map_or(0, |r| r.iter().map(|q| q.1.turned).sum());
            if tn > tr + turn_margin {
                why.push(format!("turned {tn} against {tr}"));
            }
            let rest = &x.iter().find(|q| q.0 == "rest").unwrap().1;
            if rest.overlap > 0.5 {
                why.push(format!("lips overlap {:.1} mm at rest", rest.overlap));
            }
            let wide = x.iter().map(|q| q.1.open).fold(f64::NEG_INFINITY, f64::max);
            if let Some(r) = rf
                && wide < 0.5 * r.iter().map(|q| q.1.open).fold(f64::NEG_INFINITY, f64::max)
            {
                why.push(format!("opens only {wide:.1} mm"));
            }
            if !why.is_empty() {
                why.truncate(4);
                flags.push(format!("{h}: {}", why.join(", ")));
            }
        }
        let allm: Vec<&Pose> = set.iter().flat_map(|(_, x)| x.iter().map(|q| &q.1)).collect();
        let mut wides: Vec<f64> = set.iter().map(|(_, x)| x.iter().map(|q| q.1.open).fold(f64::NEG_INFINITY, f64::max)).collect();
        println!(
            "{lab}: {} heads, {} poses; crossed in {} poses, triangles turned in {}; widest opening median {:.1} mm; {} heads flagged",
            set.len(), allm.len(), allm.iter().filter(|p| p.cross > 0.3).count(), allm.iter().filter(|p| p.turned > 0).count(), median(&mut wides), flags.len()
        );
        for f in flags.iter().take(12) {
            println!("  {f}");
        }
    }
    if let Ok(out) = std::env::var("OUT") {
        let mut s = String::from("{");
        for (i, (lab, set)) in all.iter().enumerate() {
            if i > 0 {
                s.push_str(", ");
            }
            s.push_str(&format!("\"{lab}\": {{"));
            for (j, (h, x)) in set.iter().enumerate() {
                if j > 0 {
                    s.push_str(", ");
                }
                s.push_str(&format!("\"{h}\": {{"));
                for (k, (sh, p)) in x.iter().enumerate() {
                    if k > 0 {
                        s.push_str(", ");
                    }
                    s.push_str(&format!("\"{sh}\": {{\"overlap\": {:?}, \"cross\": {:?}, \"turned\": {}, \"open\": {:?}}}", p.overlap, p.cross, p.turned, p.open));
                }
                s.push('}');
            }
            s.push('}');
        }
        s.push('}');
        std::fs::write(out, s).unwrap();
    }
}
