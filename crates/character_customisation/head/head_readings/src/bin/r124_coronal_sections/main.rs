//! Reading 124, the coronal sections: vertical cuts parallel to the face, seen from the front. Each head is cut at 7 depths set on its own
//! KOTOR landmarks, and at each cut the reach of the skin to the left and to the right is read every 1 mm of height. A part is a height
//! band round one of KOTOR's landmarks, crossed with the three cuts by the mouth or the three at the back of the jaw. Its gap is the mean
//! |our width - KOTOR's| over its cuts and heights. It is the same reading as compare_catalog/gaps/coronal.py.
//! Usage: r124_coronal_sections <label=build dir> ...   env OUT (json), PROOF=1
//! KOTOR's sections are cached in <catalog>/_kotor/coronal_kotor.json, which `KOTOR_CACHE` can point elsewhere.

#[path = "../sections_common/mod.rs"]
mod common;

use common::*;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;

const Y0: i64 = -135;
const NY: usize = 181;
const Z0: i64 = -125;
const NZ: usize = 171;
const BANDS: [&str; 7] = ["brow", "eyes", "cheekbone", "nose base", "lips", "jaw", "chin"];
const GROUPS: [(&str, [usize; 3]); 2] = [("by the mouth", [0, 1, 2]), ("at the back of the jaw", [4, 5, 6])];
/// At the back cuts, the heights over the ear's bottom (the ear's centre less 38 mm) are not read.
const EAR_BELOW: f64 = 38.0;

struct Part {
    name: String,
    band: usize,
    group: usize,
}

/// The 11 parts that are read (every band by the mouth, and four bands at the back of the jaw), or all 14 bands crossed with both groups,
/// which is what KOTOR's cached left against right holds.
fn parts(all: bool) -> Vec<Part> {
    let mut out = Vec::new();
    for (g, (gname, _)) in GROUPS.iter().enumerate() {
        for (b, bname) in BANDS.iter().enumerate() {
            if all || g == 0 || ["nose base", "lips", "jaw", "chin"].contains(bname) {
                out.push(Part { name: format!("{bname}, {gname}"), band: b, group: g });
            }
        }
    }
    out
}

/// A head's reach to the left and to the right at every height (rows from -135 mm) and depth (columns from -125 mm), NaN where there is none.
#[derive(Clone)]
struct Reach {
    left: Vec<f64>,
    right: Vec<f64>,
}

impl Reach {
    fn side(&self, s: usize) -> &[f64] {
        if s == 0 {
            &self.left
        } else {
            &self.right
        }
    }
}

fn reach(sh: &Shared, v: &[P3], tris: &[[usize; 3]]) -> Reach {
    let mut out = [vec![f64::NEG_INFINITY; NY * NZ], vec![f64::NEG_INFINITY; NY * NZ]];
    for t in tris {
        sample_tri(v[t[0]], v[t[1]], v[t[2]], 1.0, &mut |p| {
            let q = sh.frame.to_world(p);
            let iy = round_even(q[1]) - Y0;
            if iy < 0 || iy >= NY as i64 {
                return;
            }
            let zc = round_even(q[2]);
            for dz in -1..=1 {
                let iz = zc + dz - Z0;
                if iz < 0 || iz >= NZ as i64 {
                    continue;
                }
                let k = iy as usize * NZ + iz as usize;
                for (s, sg) in [(0, 1.0), (1, -1.0)] {
                    let x = sg * q[0];
                    if x > out[s][k] {
                        out[s][k] = x;
                    }
                }
            }
        });
    }
    let [mut l, mut r] = out;
    for x in l.iter_mut().chain(r.iter_mut()) {
        if !x.is_finite() {
            *x = f64::NAN;
        }
    }
    Reach { left: l, right: r }
}

/// The 7 cut depths of a head (mm, head frame), its height bands (low and high edge) and the height under which the back cuts are read.
struct Cuts {
    zs: [f64; 7],
    edges: [(f64, f64); 7],
    ear: f64,
}

fn cuts(h: &str, lips: &serde_json::Value) -> Cuts {
    let l = landmarks(h);
    let f = |k: &str, i: usize| l[k][i].as_f64().unwrap_or_else(|| panic!("{h}: no {k}[{i}]"));
    let cols = lips.get(h).and_then(|d| d["columns"].as_array()).filter(|c| !c.is_empty());
    let corner = match cols {
        Some(cols) => {
            let v: Vec<f64> = cols
                .iter()
                .map(|c| {
                    let mut best = &c.as_array().unwrap()[0];
                    for q in c.as_array().unwrap() {
                        if q["x"].as_f64().unwrap().abs() > best["x"].as_f64().unwrap().abs() {
                            best = q;
                        }
                    }
                    best["line"][0].as_f64().unwrap()
                })
                .collect();
            mean(&v)
        }
        None => f("lip line", 2) - 18.0,
    };
    let (start, stop) = (corner - 5.0, f("ear", 2));
    let step = (stop - start) / 6.0;
    let mut zs: [f64; 7] = std::array::from_fn(|i| i as f64 * step + start);
    zs[6] = stop;
    let (e, nb, line) = (f("eyes", 1), f("nose base", 1), f("lip line", 1));
    let cb = if l["chin bottom"].as_array().is_some_and(|a| !a.is_empty()) { f("chin bottom", 1) } else { line - 45.0 };
    let ys = [f("brow", 1), e, e + 0.35 * (nb - e), nb, line, 0.5 * (line + cb), cb + 5.0];
    let edges = std::array::from_fn(|k| (if k + 1 < 7 { 0.5 * (ys[k] + ys[k + 1]) } else { ys[k] - 5.0 }, if k > 0 { 0.5 * (ys[k] + ys[k - 1]) } else { ys[k] + 5.0 }));
    Cuts { zs, edges, ear: f("ear", 1) - EAR_BELOW }
}

/// The column of a reach at depth z.
fn col(z: f64) -> usize {
    let c = round_even(z) - Z0;
    (if c < 0 { c + NZ as i64 } else { c }) as usize
}

/// The heights of a part: inside its band, and under the ear's line for the back group.
fn rows(c: &Cuts, p: &Part) -> Vec<usize> {
    let (lo, hi) = c.edges[p.band];
    (0..NY).filter(|&r| {
        let y = (Y0 + r as i64) as f64;
        y >= lo && y <= hi && (p.group == 0 || y < c.ear)
    }).collect()
}

/// For each part, the gap (mean |difference|) and the signed gap (mean difference) of section A against section B, None under 8 samples.
fn part_gaps(a: &Reach, b: &Reach, c: &Cuts, ps: &[Part], mean_sides: bool) -> Vec<(Option<f64>, Option<f64>)> {
    ps.iter()
        .map(|p| {
            let rs = rows(c, p);
            let mut d = Vec::new();
            for &i in &GROUPS[p.group].1 {
                let k = col(c.zs[i]);
                if mean_sides {
                    for &r in &rs {
                        let at = |x: &Reach| 0.5 * (x.left[r * NZ + k] + x.right[r * NZ + k]);
                        d.push(at(a) - at(b));
                    }
                } else {
                    for s in 0..2 {
                        for &r in &rs {
                            d.push(a.side(s)[r * NZ + k] - b.side(s)[r * NZ + k]);
                        }
                    }
                }
            }
            d.retain(|x| !x.is_nan());
            if d.len() >= 8 {
                let abs: Vec<f64> = d.iter().map(|x| x.abs()).collect();
                (Some(mean(&abs)), Some(mean(&d)))
            } else {
                (None, None)
            }
        })
        .collect()
}

/// KOTOR's left reach against its right reach per part.
fn side_noise(k: &Reach, c: &Cuts, ps: &[Part]) -> Vec<Option<f64>> {
    ps.iter()
        .map(|p| {
            let rs = rows(c, p);
            let mut d = Vec::new();
            for &i in &GROUPS[p.group].1 {
                let kc = col(c.zs[i]);
                for &r in &rs {
                    d.push(k.left[r * NZ + kc] - k.right[r * NZ + kc]);
                }
            }
            d.retain(|x| !x.is_nan());
            (d.len() >= 8).then(|| mean(&d.iter().map(|x| x.abs()).collect::<Vec<_>>()))
        })
        .collect()
}

#[derive(Deserialize)]
struct Sec {
    left: Vec<Vec<Option<f64>>>,
    right: Vec<Vec<Option<f64>>>,
}

#[derive(Deserialize)]
struct Cache {
    sections: HashMap<String, Sec>,
    marks: HashMap<String, HashMap<String, Option<f64>>>,
    noise: HashMap<String, HashMap<String, Option<f64>>>,
    broken: HashMap<String, Option<f64>>,
    broken_per_side: HashMap<String, Option<f64>>,
}

/// KOTOR's side: every head's section, its off marks, its left against its right, and the broken marks.
struct Kotor {
    sections: HashMap<String, Reach>,
    marks: HashMap<String, Vec<Option<f64>>>,
    noise: HashMap<String, Vec<Option<f64>>>,
    broken: Vec<Option<f64>>,
    broken_per_side: Vec<Option<f64>>,
}

fn flat(m: &[Vec<Option<f64>>]) -> Vec<f64> {
    m.iter().flat_map(|r| r.iter().map(|x| x.unwrap_or(f64::NAN))).collect()
}

fn cache_path() -> PathBuf {
    std::env::var("KOTOR_CACHE").map_or_else(|_| catalog_dir().join("_kotor/coronal_kotor.json"), PathBuf::from)
}

fn kotor_side(sh: &Shared, ps: &[Part], cuts_of: &HashMap<String, Cuts>) -> Kotor {
    let path = cache_path();
    if path.exists() {
        let c: Cache = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let by_part = |m: &HashMap<String, Option<f64>>| ps.iter().map(|p| m[&p.name]).collect::<Vec<_>>();
        return Kotor {
            sections: c.sections.iter().map(|(h, s)| (h.clone(), Reach { left: flat(&s.left), right: flat(&s.right) })).collect(),
            marks: c.marks.iter().map(|(h, m)| (h.clone(), by_part(m))).collect(),
            noise: c.noise.iter().map(|(h, m)| (h.clone(), by_part(m))).collect(),
            broken: by_part(&c.broken),
            broken_per_side: by_part(&c.broken_per_side),
        };
    }
    let names = &sh.heads;
    let bald = Bald::load();
    let tris = visible_tris(sh, false);
    let reaches = par_map(names, |h| reach(sh, &bald.of(h), &tris));
    let k: HashMap<String, Reach> = names.iter().cloned().zip(reaches).collect();
    let mut pairs = vec![Vec::new(); ps.len()];
    let mut side_pairs = vec![Vec::new(); ps.len()];
    let mut marks = HashMap::new();
    let mut noise = HashMap::new();
    let (every, mut noise_all) = (parts(true), HashMap::new());
    for h in names {
        let c = &cuts_of[h];
        let (mut near, mut hit) = (vec![f64::INFINITY; ps.len()], vec![false; ps.len()]);
        for o in names.iter().filter(|o| *o != h) {
            let g = part_gaps(&k[o], &k[h], c, ps, true);
            let s = part_gaps(&k[o], &k[h], c, ps, false);
            for i in 0..ps.len() {
                pairs[i].push(g[i].0);
                side_pairs[i].push(s[i].0);
                if let Some(x) = g[i].0 {
                    near[i] = near[i].min(x);
                    hit[i] = true;
                }
            }
        }
        marks.insert(h.clone(), (0..ps.len()).map(|i| hit[i].then(|| near[i].max(1.0))).collect::<Vec<_>>());
        let all = side_noise(&k[h], c, &every);
        noise.insert(h.clone(), ps.iter().map(|p| all[every.iter().position(|e| e.name == p.name).unwrap()]).collect::<Vec<_>>());
        noise_all.insert(h.clone(), all);
    }
    let kotor = Kotor {
        sections: k,
        marks,
        noise,
        broken: pairs.iter().map(|v| broken_mark(v)).collect(),
        broken_per_side: side_pairs.iter().map(|v| broken_mark(v)).collect(),
    };
    let named = |v: &[Option<f64>]| J::Obj(ps.iter().zip(v).map(|(p, &x)| (p.name.clone(), J::opt(x))).collect());
    let per_head = |m: &HashMap<String, Vec<Option<f64>>>| J::Obj(names.iter().map(|h| (h.clone(), named(&m[h]))).collect());
    let sec = |r: &Reach| J::Obj(vec![("left".into(), grid(&r.left)), ("right".into(), grid(&r.right))]);
    let out = J::Obj(vec![
        ("sections".into(), J::Obj(names.iter().map(|h| (h.clone(), sec(&kotor.sections[h]))).collect())),
        ("marks".into(), per_head(&kotor.marks)),
        ("noise".into(), J::Obj(names.iter().map(|h| (h.clone(), J::Obj(every.iter().zip(&noise_all[h]).map(|(p, &x)| (p.name.clone(), J::opt(x))).collect()))).collect())),
        ("broken".into(), named(&kotor.broken)),
        ("broken_per_side".into(), named(&kotor.broken_per_side)),
    ]);
    std::fs::write(&path, out.dump()).unwrap();
    kotor
}

fn grid(v: &[f64]) -> J {
    J::Arr(v.chunks(NZ).map(|r| J::Arr(r.iter().map(|&x| J::opt((!x.is_nan()).then_some(x))).collect())).collect())
}

struct Row {
    gap: Vec<Option<f64>>,
    signed: Vec<Option<f64>>,
    per_side: Vec<Option<f64>>,
    cuts: [f64; 7],
    flags: Vec<String>,
    broken: Vec<String>,
}

fn main() {
    let sh = Shared::load();
    let ps = parts(false);
    let lips: serde_json::Value = head_readings::io::json(&data_dir().join("makehuman_test/mouth/values/lips_kotor.json"));
    let cuts_of: HashMap<String, Cuts> = sh.heads.iter().map(|h| (h.clone(), cuts(h, &lips))).collect();
    let names = &sh.heads;
    let k = kotor_side(&sh, &ps, &cuts_of);
    let fmt = |m: &[Option<f64>]| J::Obj(ps.iter().zip(m).map(|(p, &x)| (p.name.clone(), J::opt(x))).collect());
    if std::env::var("PROOF").is_ok_and(|v| !v.is_empty()) {
        println!("part: KOTOR's left against its right (median, 90th percentile) | off mark median | broken mark (mean of both sides) | broken mark per side");
        for (i, p) in ps.iter().enumerate() {
            let nz: Vec<f64> = names.iter().filter_map(|h| k.noise[h][i]).collect();
            let mk: Vec<f64> = names.iter().filter_map(|h| k.marks[h][i]).collect();
            println!("  {:38} {:5.2} {:5.2} | {:5.2} | {:5.2} | {:5.2}", p.name, median(&nz), percentile(&nz, 90.0), median(&mk), k.broken[i].unwrap(), k.broken_per_side[i].unwrap());
        }
    }
    let mut out = vec![
        ("kotor_mark".to_string(), J::Obj(names.iter().map(|h| (h.clone(), fmt(&k.marks[h]))).collect())),
        ("broken_mark".to_string(), fmt(&k.broken)),
    ];
    let tris = visible_tris(&sh, true);
    for arg in std::env::args().skip(1) {
        let (lab, d) = arg.split_once('=').expect("label=build dir");
        let d = PathBuf::from(d);
        let built = par_map(names, |h| reach(&sh, &sh.build(&d, h), &tris));
        let mut rowsr: Vec<Row> = Vec::new();
        for (h, o) in names.iter().zip(&built) {
            let c = &cuts_of[h];
            let g = part_gaps(o, &k.sections[h], c, &ps, true);
            let s = part_gaps(o, &k.sections[h], c, &ps, false);
            let mut r = Row { gap: g.iter().map(|x| x.0).collect(), signed: g.iter().map(|x| x.1).collect(), per_side: s.iter().map(|x| x.0).collect(), cuts: c.zs, flags: vec![], broken: vec![] };
            for (i, p) in ps.iter().enumerate() {
                let (Some(gap), Some(sg)) = g[i] else { continue };
                let way = if sg < 0.0 { "thinner" } else { "fuller" };
                if let Some(m) = k.marks[h][i]
                    && gap > m
                {
                    r.flags.push(format!("{} {gap:.1} mm {way} (mark {m:.1})", p.name));
                }
                let br = k.broken[i].unwrap();
                if gap > br {
                    r.broken.push(format!("{} {gap:.1} mm {way} (broken mark {br:.1})", p.name));
                }
            }
            rowsr.push(r);
        }
        let summary = ps.iter().enumerate().map(|(i, p)| {
            let v: Vec<f64> = rowsr.iter().filter_map(|r| r.gap[i]).collect();
            let starts = |w: &Vec<String>| w.iter().any(|x| x.starts_with(&format!("{} ", p.name)));
            let off = rowsr.iter().filter(|r| starts(&r.flags)).count();
            let broken = rowsr.iter().filter(|r| starts(&r.broken)).count();
            (p.name.clone(), (!v.is_empty()).then(|| median(&v)), off, broken)
        }).collect::<Vec<_>>();
        let rj = J::Obj(names.iter().zip(&rowsr).map(|(h, r)| {
            (h.clone(), J::Obj(vec![
                ("gap".into(), fmt(&r.gap)),
                ("signed".into(), fmt(&r.signed)),
                ("per side".into(), fmt(&r.per_side)),
                ("cuts".into(), J::Arr(r.cuts.iter().map(|&x| J::Num(x)).collect())),
                ("flags".into(), J::strs(&r.flags)),
                ("broken".into(), J::strs(&r.broken)),
            ]))
        }).collect());
        let sj = J::Obj(summary.iter().map(|(n, m, off, br)| {
            (n.clone(), J::Obj(vec![("median".into(), J::opt(*m)), ("off".into(), J::Num(*off as f64)), ("broken".into(), J::Num(*br as f64))]))
        }).collect());
        out.push((lab.to_string(), rj));
        out.push((format!("{lab}/summary"), sj));
        println!("{lab}: gap median per part (mm), broken heads");
        for (n, m, _, br) in &summary {
            println!("  {n:38} {:5.2}  {br}", m.unwrap_or(f64::NAN));
        }
        let pick = |f: fn(&Row) -> &Vec<String>| -> Vec<(String, Vec<String>)> {
            names.iter().zip(&rowsr).filter(|(_, r)| !f(r).is_empty()).map(|(h, r)| (h.clone(), f(r).clone())).collect()
        };
        report(&pick(|r| &r.flags), &pick(|r| &r.broken));
    }
    if let Ok(p) = std::env::var("OUT")
        && !p.is_empty()
    {
        std::fs::write(p, J::Obj(out).dump()).unwrap();
    }
}
