//! Reading 127, the lip colour on the lower lip. For each head, at 7 columns across the middle of the mouth (3 mm apart, from 9 mm left to
//! 9 mm right of the middle), the band of the lower lip's red part runs from 0.75 mm under the line between the lips down to the lower lip's
//! bottom edge. The edge is read on the side profile of the build: the crest is the point furthest in front of the straight line from the
//! line between the lips to the profile 16 mm lower, the fold over the chin is the point furthest behind that line under the crest, and the
//! edge is the lowest point under the crest that has fallen back no more than half of the way from the crest's depth to the fold's. The
//! cover is the share of that band, seen from the front, that carries the lip colour (a* under -20). The head's reading is the mean over
//! the 7 columns, and its worst column.
//! Usage: r127_lower_lip_cover <out json> <label>=<lipread dir>:<builds dir> ...

#[allow(dead_code)]
#[path = "../r117_upper_lip_cover/geo.rs"]
mod geo;
#[path = "../r117_upper_lip_cover/jsonw.rs"]
mod jsonw;

use geo::*;
use jsonw::J;
use std::path::{Path, PathBuf};

const XS: [f64; 7] = [-9.0, -6.0, -3.0, 0.0, 3.0, 6.0, 9.0];

/// The height of the lower lip's bottom edge at x, and of the line between the lips (None for the edge when the profile has no fold).
fn wbottom(h: &mut Head, x: f64) -> (Option<f64>, f64) {
    let (y, z) = h.wprofile(x);
    let yo = h.wopen(x);
    let g = arange(yo, yo - 16.01, -0.25);
    let zi: Vec<f64> = g.iter().map(|&v| interp(v, &y, &z)).collect();
    let zs = smooth(&zi, 0.5);
    let n = g.len();
    let (dv, dw) = (g[n - 1] - g[0], zs[n - 1] - zs[0]);
    let ln = dv.hypot(dw);
    let sign = if dv > 0.0 { 1.0 } else if dv < 0.0 { -1.0 } else { 0.0 };
    let ahead: Vec<f64> = (0..n).map(|i| ((zs[i] - zs[0]) * dv - (g[i] - g[0]) * dw) / ln * sign).collect();
    let mut c = 4;
    for k in 5..n - 1 {
        if ahead[k] > ahead[c] {
            c = k;
        }
    }
    let mut f = c;
    for k in c + 1..n {
        if ahead[k] < ahead[f] {
            f = k;
        }
    }
    if ahead[c] - ahead[f] < 0.5 {
        return (None, yo);
    }
    let floor = ahead[c] - 0.5 * (ahead[c] - ahead[f]);
    let mut i = c;
    while i < f && ahead[i + 1] >= floor {
        i += 1;
    }
    (Some(g[i]), yo)
}

fn cover(s: &[[f64; 6]], h: &mut Head, x: f64) -> (Option<f64>, Option<f64>) {
    let (ye, yo) = wbottom(h, x);
    let ye = match ye {
        Some(ye) if yo - ye >= 1.5 => ye,
        _ => return (None, None),
    };
    let (ys, rows) = column(s, h.origin, x, ye - 1.0, yo + 1.0);
    if rows.is_empty() {
        return (None, Some(yo - ye));
    }
    let band: Vec<[f64; 6]> = ys.iter().zip(&rows).filter(|(y, _)| **y < yo - 0.75 && **y >= ye).map(|(_, r)| *r).collect();
    if band.len() < 2 {
        return (None, Some(yo - ye));
    }
    (Some(green_share(&band)), Some(yo - ye))
}

struct Res {
    mean: Option<f64>,
    worst: Option<f64>,
    cols: Vec<Option<f64>>,
    heights: Vec<Option<f64>>,
}

fn read_head(sh: &Shared, ld: &Path, bd: &Path, h: &str) -> Res {
    let s = samples(&ld.join(format!("{h}.bin")));
    let mut head = Head::new(sh, bd, h);
    let cols: Vec<(Option<f64>, Option<f64>)> = XS.iter().map(|&x| cover(&s, &mut head, x)).collect();
    let cs: Vec<f64> = cols.iter().filter_map(|c| c.0).collect();
    Res {
        mean: (!cs.is_empty()).then(|| cs.iter().sum::<f64>() / cs.len() as f64),
        worst: cs.iter().copied().reduce(f64::min),
        cols: cols.iter().map(|c| c.0).collect(),
        heights: cols.iter().map(|c| c.1).collect(),
    }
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
        let rows: Vec<Res> = std::thread::scope(|sc| {
            let hs: Vec<_> = names.chunks(per).map(|ch| {
                let (sh, ld, bd) = (&sh, &ld, &bd);
                sc.spawn(move || ch.iter().map(|h| read_head(sh, ld, bd, h)).collect::<Vec<_>>())
            }).collect();
            hs.into_iter().flat_map(|t| t.join().unwrap()).collect()
        });
        let mut ms: Vec<(&String, f64)> = names.iter().zip(&rows).filter_map(|(h, r)| r.mean.map(|m| (h, m))).collect();
        let mut vals: Vec<f64> = ms.iter().map(|t| t.1).collect();
        let under = ms.iter().filter(|t| t.1 < 0.85).count();
        ms.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        let list: Vec<String> = ms.iter().filter(|t| t.1 < 0.85).map(|t| format!("{} {}", t.0, pct(t.1))).collect();
        println!("{label}: {} heads; typical head {}; under 85%: {under} ({})", vals.len(), pct(median(&mut vals)), list.join(", "));
        let heads = names.iter().zip(&rows).map(|(h, r)| {
            (h.clone(), J::Obj(vec![
                ("mean".into(), J::opt(r.mean)),
                ("worst".into(), J::opt(r.worst)),
                ("columns".into(), J::Arr(r.cols.iter().map(|&c| J::opt(c)).collect())),
                ("height_mm".into(), J::Arr(r.heights.iter().map(|&c| J::opt(c)).collect())),
            ]))
        }).collect();
        out.push((label.to_string(), J::Obj(heads)));
    }
    std::fs::write(&args[1], J::Obj(out).dump()).unwrap();
}
