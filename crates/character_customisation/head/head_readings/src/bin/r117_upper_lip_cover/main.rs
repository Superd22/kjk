//! Reading 117, the lip colour on the upper lip. For each head and each page, at 7 columns across the middle of the mouth (3 mm apart, from
//! 9 mm left to 9 mm right of the middle), the band of the upper lip's red part runs from 0.75 mm above the line between the lips up to the
//! upper lip's crest (or, for the "edge" reading, up to the top of the crest). The cover is the share of that band, seen from the front,
//! that carries the lip colour. The head's reading is the mean over the 7 columns, and its worst column.
//! Usage: r117_upper_lip_cover <out json> <label>=<lipread dir>:<builds dir> ...

mod geo;
mod jsonw;

use geo::*;
use jsonw::J;
use std::path::{Path, PathBuf};

const XS: [f64; 7] = [-9.0, -6.0, -3.0, 0.0, 3.0, 6.0, 9.0];

fn cover(s: &[[f64; 6]], h: &mut Head, x: f64, to_edge: bool) -> (Option<f64>, f64) {
    let (mut yc, _nb, yo, ye) = wcrest(h, x);
    if to_edge {
        yc = ye;
    }
    let o = h.origin;
    let (ys, rows) = column(s, o, x, yo - 1.0, yc + 1.0);
    if rows.is_empty() || yc - yo < 1.5 {
        return (None, yc - yo);
    }
    let band: Vec<[f64; 6]> = ys.iter().zip(&rows).filter(|(y, _)| **y > yo + 0.75 && **y <= yc).map(|(_, r)| *r).collect();
    if band.len() < 2 {
        return (None, yc - yo);
    }
    (Some(green_share(&band)), yc - yo)
}

struct Res {
    mean: Option<f64>,
    worst: Option<f64>,
    cols: Vec<Option<f64>>,
    heights: Vec<f64>,
}

fn read_head(sh: &Shared, ld: &Path, bd: &Path, h: &str) -> [Res; 2] {
    let s = samples(&ld.join(format!("{h}.bin")));
    let mut head = Head::new(sh, bd, h);
    [false, true].map(|to_edge| {
        let cols: Vec<(Option<f64>, f64)> = XS.iter().map(|&x| cover(&s, &mut head, x, to_edge)).collect();
        let cs: Vec<f64> = cols.iter().filter_map(|c| c.0).collect();
        Res {
            mean: (!cs.is_empty()).then(|| cs.iter().sum::<f64>() / cs.len() as f64),
            worst: cs.iter().copied().reduce(f64::min),
            cols: cols.iter().map(|c| c.0).collect(),
            heights: cols.iter().map(|c| c.1).collect(),
        }
    })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let sh = Shared::load();
    let mut out = Vec::new();
    for arg in &args[2..] {
        let (label, rest) = arg.split_once('=').expect("label=lipread dir:builds dir");
        let (ld, bd) = rest.split_once(':').expect("lipread dir:builds dir");
        let (ld, bd) = (PathBuf::from(ld), PathBuf::from(bd));
        let mut names: Vec<String> = std::fs::read_dir(&ld).unwrap().filter_map(|e| e.ok()?.file_name().into_string().ok()).filter(|f| f.ends_with(".bin")).collect();
        names.sort();
        let names: Vec<String> = names.iter().map(|f| f[..f.len() - 4].to_string()).collect();
        let per = names.len().div_ceil(std::thread::available_parallelism().map_or(4, |n| n.get())).max(1);
        let rows: Vec<[Res; 2]> = std::thread::scope(|sc| {
            let hs: Vec<_> = names.chunks(per).map(|ch| {
                let (sh, ld, bd) = (&sh, &ld, &bd);
                sc.spawn(move || ch.iter().map(|h| read_head(sh, ld, bd, h)).collect::<Vec<_>>())
            }).collect();
            hs.into_iter().flat_map(|t| t.join().unwrap()).collect()
        });
        for (k, key) in ["crest", "edge"].iter().enumerate() {
            let mut ms: Vec<f64> = rows.iter().filter_map(|r| r[k].mean).collect();
            let (a, b) = (ms.iter().filter(|&&m| m < 0.8).count(), ms.iter().filter(|&&m| m < 0.6).count());
            println!("{label} to the {key}: {} heads; typical head {}; under 80%: {a}; under 60%: {b}", ms.len(), pct(median(&mut ms)));
        }
        let heads = names.iter().zip(&rows).map(|(h, r)| {
            let one = |r: &Res| J::Obj(vec![
                ("mean".into(), J::opt(r.mean)),
                ("worst".into(), J::opt(r.worst)),
                ("columns".into(), J::Arr(r.cols.iter().map(|&c| J::opt(c)).collect())),
                ("height_mm".into(), J::Arr(r.heights.iter().map(|&c| J::Num(c)).collect())),
            ]);
            (h.clone(), J::Obj(vec![("crest".into(), one(&r[0])), ("edge".into(), one(&r[1]))]))
        }).collect();
        out.push((label.to_string(), J::Obj(heads)));
    }
    std::fs::write(&args[1], J::Obj(out).dump()).unwrap();
}
