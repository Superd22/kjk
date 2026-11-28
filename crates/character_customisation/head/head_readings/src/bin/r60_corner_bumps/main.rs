//! Reading 60, the lumps at the mouth's corners (`makehuman_test/mouth_bump.py`).
//!
//! Usage: `r60_corner_bumps <KOTOR lips dump> <reference dir> <label=build dir> ...`, env `OUT` (json), `HEADS` (comma separated),
//! `LIMIT` (0.35) and `MARGIN` (0.15).

#[path = "../lowlip_common/mod.rs"]
mod common;

use common::stats::{fixed, median};
use common::{Frame, J, Opening, V3, par_map};
use head_readings::io;
use std::collections::HashMap;
use std::path::PathBuf;

const R0: f64 = 1.5;
const R1: f64 = 4.0;
const RW: f64 = 14.0;
const STEP: f64 = 0.35;

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

fn unit(a: V3) -> V3 {
    let n = norm(a);
    [a[0] / n, a[1] / n, a[2] / n]
}

/// Points over the triangles whose centre is within `RW + R1 + 1` mm of a corner, about `STEP` mm apart, with each one's triangle normal.
/// The points come in the order the Python script makes them: triangles grouped by how finely they are cut (the finest last), each
/// triangle's points row by row.
fn sample(p: &[V3], tris: &[[u32; 3]], corners: &[V3]) -> (Vec<V3>, Vec<V3>) {
    let mut kept: Vec<(usize, [V3; 3], V3)> = Vec::new();
    for t in tris {
        let [a, b, c] = [0, 1, 2].map(|k| p[t[k] as usize]);
        let centre = [0, 1, 2].map(|i| ((a[i] + b[i]) + c[i]) / 3.0);
        if !corners
            .iter()
            .any(|&cc| norm(sub(centre, cc)) < RW + R1 + 1.0)
        {
            continue;
        }
        let n = cross(sub(b, a), sub(c, a));
        let area = norm(n) / 2.0;
        let k = ((area / (STEP * STEP * 0.5)).sqrt().ceil() as usize).max(1);
        kept.push((k, [a, b, c], n));
    }
    kept.sort_by_key(|t| t.0);
    let (mut pts, mut nrm) = (Vec::new(), Vec::new());
    for (k, [a, b, c], n) in kept {
        let (ab, ac) = (sub(b, a), sub(c, a));
        let nn = {
            let d = 2.0 * (norm(n) / 2.0) + 1e-12;
            [n[0] / d, n[1] / d, n[2] / d]
        };
        for j in 0..=k {
            let v = j as f64 / k as f64;
            for i in 0..=(k - j) {
                let u = i as f64 / k as f64;
                pts.push([0, 1, 2].map(|d| a[d] + ab[d] * u + ac[d] * v));
                nrm.push(nn);
            }
        }
    }
    (pts, nrm)
}

/// The sample points in cubes `R1` mm wide, to find the ones within `R1` mm of a point.
struct Grid {
    cells: HashMap<[i64; 3], Vec<u32>>,
}

impl Grid {
    fn cell(p: V3) -> [i64; 3] {
        p.map(|c| (c / R1).floor() as i64)
    }

    fn new(s: &[V3]) -> Grid {
        let mut cells: HashMap<[i64; 3], Vec<u32>> = HashMap::new();
        for (i, &p) in s.iter().enumerate() {
            cells.entry(Grid::cell(p)).or_default().push(i as u32);
        }
        Grid { cells }
    }

    /// The indices of the points at most `R1` mm from `c`, smallest first.
    fn ball(&self, s: &[V3], c: V3) -> Vec<usize> {
        let at = Grid::cell(c);
        let mut out = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let Some(list) = self.cells.get(&[at[0] + dx, at[1] + dy, at[2] + dz]) else {
                        continue;
                    };
                    for &j in list {
                        let d = sub(s[j as usize], c);
                        if (d[0] * d[0] + d[1] * d[1]) + d[2] * d[2] <= R1 * R1 {
                            out.push(j as usize);
                        }
                    }
                }
            }
        }
        out.sort_unstable();
        out
    }
}

/// How much the skin stands out at one sample, in every direction: the smallest, over the four directions, of the sample's height above
/// the chord between the mean heights of the two opposite sectors of the ring round it. None when the ring is too thin or has an empty sector.
fn lump(s: &[V3], n: &[V3], i: usize, nb: &[usize]) -> Option<f64> {
    let mut nn = [0.0; 3];
    for &j in nb {
        for d in 0..3 {
            nn[d] += n[j][d];
        }
    }
    nn = nn.map(|c| c / nb.len() as f64);
    let mut nn = unit(nn);
    if nn[2] < 0.0 {
        nn = nn.map(|c| -c);
    }
    let e1 = unit(cross(nn, [0.0, 1.0, 0.0]));
    let e2 = cross(nn, e1);
    let mut sum = [0.0; 8];
    let mut count = [0usize; 8];
    let mut ring = 0;
    for &j in nb {
        let d = sub(s[j], s[i]);
        let (x, y, h) = (dot(d, e1), dot(d, e2), dot(d, nn));
        if x.hypot(y) > R0 {
            ring += 1;
            let sector =
                ((y.atan2(x) + std::f64::consts::PI) / (std::f64::consts::PI / 4.0)).floor() as i64;
            let k = sector.rem_euclid(8) as usize;
            sum[k] += h;
            count[k] += 1;
        }
    }
    if ring < 24 || count.iter().any(|&c| c < 2) {
        return None;
    }
    let hs: Vec<f64> = (0..8).map(|k| sum[k] / count[k] as f64).collect();
    Some(
        (0..4)
            .map(|k| -(hs[k] + hs[k + 4]) / 2.0)
            .fold(f64::INFINITY, f64::min),
    )
}

/// Per corner, the largest lump in mm.
fn bumps(p: &[V3], tris: &[[u32; 3]], corners: &[V3], line_y: f64) -> Vec<f64> {
    let (s, n) = sample(p, tris, corners);
    let grid = Grid::new(&s);
    corners
        .iter()
        .map(|&cc| {
            let mut best = 0.0f64;
            let near =
                (0..s.len()).filter(|&i| norm(sub(s[i], cc)) < RW && s[i][1] > line_y + R1 + 0.5);
            for i in near.step_by(2) {
                let nb = grid.ball(&s, s[i]);
                if nb.iter().map(|&j| s[j][1]).fold(f64::INFINITY, f64::min) < line_y + 0.5 {
                    continue;
                }
                if let Some(res) = lump(&s, &n, i, &nb)
                    && res > best
                {
                    best = res;
                }
            }
            best
        })
        .collect()
}

/// KOTOR's corners of one head from the lips dump: per side the corner's x, height and depth, and the height of the line between the lips.
struct KLips {
    corners: [V3; 2],
    line_y: f64,
}

fn klips(path: &std::path::Path) -> HashMap<String, KLips> {
    let all = io::json(path);
    let mut out = HashMap::new();
    for (name, l) in all.as_object().expect("lips") {
        if l.as_object().is_none_or(|o| o.is_empty()) {
            continue;
        }
        let f = |v: &serde_json::Value| v.as_f64().expect("number");
        let corner = |side: usize, sg: f64| -> V3 {
            let last = l["columns"][side]
                .as_array()
                .expect("side")
                .last()
                .expect("column");
            [
                sg * f(&l["halves"][side]),
                f(&last["line"][1]),
                f(&last["line"][0]),
            ]
        };
        out.insert(
            name.clone(),
            KLips {
                corners: [corner(0, 1.0), corner(1, -1.0)],
                line_y: f(&l["anchor"][1]),
            },
        );
    }
    out
}

fn ours(p: &[V3], skin: &[[u32; 3]], opening: &Opening) -> Vec<f64> {
    let o = opening.points(p);
    bumps(p, skin, &[o[0], o[o.len() - 1]], o[21][1])
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let limit: f64 = std::env::var("LIMIT").map_or(0.35, |s| s.parse().expect("LIMIT"));
    let margin: f64 = std::env::var("MARGIN").map_or(0.15, |s| s.parse().expect("MARGIN"));
    let hs: Vec<String> = match std::env::var("HEADS") {
        Ok(h) if !h.is_empty() => h.split(',').map(String::from).collect(),
        _ => common::heads(),
    };
    let frame = Frame::load();
    let lips = klips(&PathBuf::from(&args[0]));
    let opening = Opening::load();
    let skin = common::skin_triangles();

    let kot: Vec<Option<Vec<f64>>> = par_map(&hs, |h| {
        let l = lips.get(h)?;
        let (kv, kf) = common::kotor_mesh(&frame, h);
        Some(bumps(&kv, &kf, &l.corners, l.line_y))
    });
    let read = |dir: &str| -> Vec<Vec<f64>> {
        let dir = PathBuf::from(dir);
        par_map(&hs, |h| {
            ours(&common::read_dir(&frame, &dir, h), &skin, &opening)
        })
    };
    let reference = read(&args[1]);
    let top = |r: &[Vec<f64>]| median(&r.iter().map(|v| v[0].max(v[1])).collect::<Vec<_>>());
    let kmed = median(
        &kot.iter()
            .flatten()
            .map(|v| v[0].max(v[1]))
            .collect::<Vec<_>>(),
    );
    println!(
        "KOTOR: median {}; reference: median {}",
        fixed(kmed, 2),
        fixed(top(&reference), 2)
    );

    let mut flagged: Vec<(String, J)> = Vec::new();
    let mut labelled: Vec<(String, J)> = Vec::new();
    for a in &args[2..] {
        let (lab, d) = a.split_once('=').expect("label=build dir");
        let r = read(d);
        let mut bad: Vec<usize> = (0..hs.len())
            .filter(|&i| {
                (0..2).any(|s| {
                    let k = kot[i].as_ref().map_or(0.0, |k| k[s]);
                    r[i][s] > limit && r[i][s] > reference[i][s] + margin && r[i][s] > k + margin
                })
            })
            .collect();
        bad.sort_by(|&a, &b| r[b][0].max(r[b][1]).total_cmp(&r[a][0].max(r[a][1])));
        flagged.push((
            lab.to_string(),
            J::strs(&bad.iter().map(|&i| hs[i].clone()).collect::<Vec<_>>()),
        ));
        let list: Vec<String> = bad
            .iter()
            .take(14)
            .map(|&i| {
                let side = if r[i][0] >= r[i][1] { 0 } else { 1 };
                let k = kot[i].as_ref().map_or(0.0, |k| k[side]);
                format!(
                    "{} {} {} (v2 {}, K {})",
                    hs[i],
                    fixed(r[i][side], 2),
                    if side == 0 { "left" } else { "right" },
                    fixed(reference[i][side], 2),
                    fixed(k, 2)
                )
            })
            .collect();
        println!(
            "{lab}: median {}; {} heads flagged: {}",
            fixed(top(&r), 2),
            bad.len(),
            list.join(", ")
        );
        labelled.push((
            lab.to_string(),
            pairs(&hs, r.iter().map(|v| Some(v.clone())).collect()),
        ));
    }
    if let Ok(path) = std::env::var("OUT")
        && !path.is_empty()
    {
        let mut out = vec![
            ("kotor".to_string(), pairs(&hs, kot)),
            (
                "reference".to_string(),
                pairs(&hs, reference.into_iter().map(Some).collect()),
            ),
            ("flagged".to_string(), J::Obj(flagged)),
        ];
        out.extend(labelled);
        std::fs::write(&path, J::Obj(out).render()).unwrap_or_else(|e| panic!("{path}: {e}"));
    }
}

/// A JSON object of each head's two corner readings, or null for a head without them.
fn pairs(hs: &[String], r: Vec<Option<Vec<f64>>>) -> J {
    J::obj(
        hs.iter()
            .zip(r)
            .map(|(h, v)| {
                (
                    h.clone(),
                    v.map_or(J::Null, |v| J::Arr(v.into_iter().map(J::Num).collect())),
                )
            })
            .collect(),
    )
}
