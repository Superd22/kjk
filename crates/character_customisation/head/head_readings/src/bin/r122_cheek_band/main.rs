//! Reading 122, the cheek and the back of the jaw beside the mouth, in level slices. It gives the same numbers as
//! `compare_catalog/gaps/cheek_band.py`.
//!
//! Level planes are cut every 2 mm in two bands, "upper lip" from KOTOR's nose base to its line between the lips, and "lower lip" from that
//! line to 20 mm under it. On each plane, rays every 2 degrees from a point 40 mm behind the eyes find the outermost skin, and the rays from
//! 25 to 111 degrees off straight ahead are read as far as 105 mm behind the eyes. Each side is read apart, in the world's orientation.
//! KOTOR's surface is its bald reference where it has one, and rays that land on the reference's fill are not read. Our build is read with
//! its ear flaps hidden. The gap of a band on a side is the mean distance between our radius and KOTOR's, with the signed mean. A side is
//! flagged when its gap is over the gap from that KOTOR head to its nearest other KOTOR head (at least 1 mm), and broken when it is over the
//! median gap between any two KOTOR heads.
//!
//! Usage: `r122_cheek_band <label=build dir> ...`, with the env `OUT` (json) and `PROOF=1`.
//! KOTOR's outlines and marks are cached in `<catalog>/_kotor/cheek_band_kotor.json`.

#[path = "../cheeks_common/mod.rs"]
mod common;

use common::*;
use std::path::Path;

const BACK_Z: f64 = -105.0;
const CENTRE: [f64; 2] = [0.0, -40.0];
const BANDS: [&str; 2] = ["upper lip", "lower lip"];
const SIDES: [&str; 2] = ["left", "right"];

fn grid() -> Vec<f64> {
    (0..39).map(|i| -112.0 + 2.0 * f64::from(i)).collect()
}

fn angles() -> Vec<f64> {
    (0..44).map(|i| (25.0 + 2.0 * f64::from(i)) * (std::f64::consts::PI / 180.0)).collect()
}

/// Per side, the radius of the outermost skin on each plane of the grid and each ray (NaN where none).
type Radii = [Vec<Vec<f64>>; 2];

/// The grid's planes in each band, cut at KOTOR head `h`'s own landmarks.
fn bands(h: &str) -> [Vec<bool>; 2] {
    let (nb, line) = (landmark(h, "nose base").expect("nose base")[1], landmark(h, "lip line").expect("lip line")[1]);
    let g = grid();
    [g.iter().map(|&y| y >= line && y <= nb).collect(), g.iter().map(|&y| y >= line - 20.0 && y <= line).collect()]
}

fn radii(shared: &Shared, v: &[P3], t: &Tris, filled: Option<&[bool]>) -> Radii {
    let w: Vec<P3> = v.iter().map(|&p| shared.frame.world(p)).collect();
    let near: Vec<P3> = filled.map_or_else(Vec::new, |f| w.iter().zip(f).filter(|(_, m)| **m).map(|(p, _)| *p).collect());
    let ang = angles();
    let mut out: Radii = [Vec::new(), Vec::new()];
    for &y in &grid() {
        let seg = slice_segments(&w, t, y);
        for (s, sg) in [1.0, -1.0].into_iter().enumerate() {
            let signed: Vec<f64> = ang.iter().map(|a| sg * a).collect();
            let mut r = radial(&seg, CENTRE, &signed);
            for (j, a) in ang.iter().enumerate() {
                if !r[j].is_finite() {
                    continue;
                }
                let (x, z) = (sg * a.sin() * r[j], CENTRE[1] + a.cos() * r[j]);
                // rays that end behind BACK_Z, or land on the reference's fill, are not read
                if z.is_nan() || z <= BACK_Z || near.iter().any(|q| ((q[0] - x).powi(2) + (q[1] - y).powi(2) + (q[2] - z).powi(2)).sqrt() < 3.0) {
                    r[j] = f64::NAN;
                }
            }
            out[s].push(r);
        }
    }
    out
}

/// KOTOR's surface of head `h`: the bald reference with its filled marks, or KOTOR's raw mesh.
fn read_kotor(shared: &Shared, h: &str) -> Radii {
    match shared.bald(h) {
        Some((r, real)) => {
            let fill: Vec<bool> = real.iter().map(|&b| !b).collect();
            radii(shared, &r, &shared.visible(&shared.hidden), Some(&fill))
        }
        None => {
            let (v, t) = shared.kotor_raw(h);
            radii(shared, &v, &t, None)
        }
    }
}

/// The mean gap and the signed mean gap over the masked planes and the rays both heads reach (None below 20 values).
fn gap(a: &[Vec<f64>], b: &[Vec<f64>], m: &[bool]) -> (Option<f64>, Option<f64>) {
    let d: Vec<f64> = (0..m.len()).filter(|&i| m[i]).flat_map(|i| a[i].iter().zip(&b[i]).filter(|(x, y)| x.is_finite() && y.is_finite()).map(|(x, y)| x - y).collect::<Vec<_>>()).collect();
    if d.len() < 20 {
        return (None, None);
    }
    (Some(mean(&d.iter().map(|x| x.abs()).collect::<Vec<_>>())), Some(mean(&d)))
}

struct KotorSide {
    outlines: Vec<Radii>,
    marks: Vec<[Option<f64>; 4]>,
    noise: Vec<[Option<f64>; 2]>,
    broken: [f64; 2],
}

fn key(s: usize, b: usize) -> String {
    format!("{}/{}", SIDES[s], BANDS[b])
}

/// The marks are stored in the order left/upper, right/upper, left/lower, right/lower.
fn mark_ix(s: usize, b: usize) -> usize {
    b * 2 + s
}

fn to_json(r: &Radii) -> J {
    J::obj(SIDES.iter().zip(r).map(|(s, rows)| (*s, J::Arr(rows.iter().map(|x| J::nums_nan_null(x)).collect()))).collect())
}

fn kotor_side(shared: &Shared, names: &[String]) -> KotorSide {
    let f = catalog_dir().join("_kotor/cheek_band_kotor.json");
    if f.exists() {
        return load_cache(&f, names);
    }
    let k: Vec<Radii> = par_map(names.len(), |i| read_kotor(shared, &names[i]));
    let (mut marks, mut noise, mut pairs) = (Vec::new(), Vec::new(), [Vec::new(), Vec::new()]);
    for (h, name) in names.iter().enumerate() {
        let (mut mk, mut nz) = ([None; 4], [None; 2]);
        for (b, m) in bands(name).iter().enumerate() {
            nz[b] = gap(&k[h][0], &k[h][1], m).0;
            for s in 0..2 {
                let v: Vec<f64> = (0..names.len()).filter(|&o| o != h).filter_map(|o| gap(&k[o][s], &k[h][s], m).0).collect();
                pairs[b].extend(v.iter().map(|&x| Some(x)));
                mk[mark_ix(s, b)] = v.iter().copied().reduce(f64::min).map(|m| m.max(1.0));
            }
        }
        marks.push(mk);
        noise.push(nz);
    }
    let br = broken_marks(&[(BANDS[0].to_string(), pairs[0].clone()), (BANDS[1].to_string(), pairs[1].clone())]);
    let broken = [br[BANDS[0]].unwrap(), br[BANDS[1]].unwrap()];
    let by_head = |f: &dyn Fn(usize) -> J| J::Obj(names.iter().enumerate().map(|(i, h)| (h.clone(), f(i))).collect());
    J::obj(vec![
        ("outlines", by_head(&|i| to_json(&k[i]))),
        ("marks", by_head(&|i| J::Obj((0..2).flat_map(|b| (0..2).map(move |s| (b, s))).map(|(b, s)| (key(s, b), J::opt(marks[i][mark_ix(s, b)]))).collect()))),
        ("noise", by_head(&|i| J::obj(vec![(BANDS[0], J::opt(noise[i][0])), (BANDS[1], J::opt(noise[i][1]))]))),
        ("broken", J::obj(vec![(BANDS[0], J::Num(broken[0])), (BANDS[1], J::Num(broken[1]))])),
    ])
    .save(&f);
    KotorSide { outlines: k, marks, noise, broken }
}

fn load_cache(f: &Path, names: &[String]) -> KotorSide {
    let d = json_lenient(f);
    let side = |v: &serde_json::Value| -> Vec<Vec<f64>> { v.as_array().unwrap().iter().map(nan_list).collect() };
    let outlines = names.iter().map(|h| [side(&d["outlines"][h]["left"]), side(&d["outlines"][h]["right"])]).collect();
    let marks = names.iter().map(|h| std::array::from_fn(|i| d["marks"][h][key(i % 2, i / 2)].as_f64())).collect();
    let noise = names.iter().map(|h| [d["noise"][h][BANDS[0]].as_f64(), d["noise"][h][BANDS[1]].as_f64()]).collect();
    KotorSide { outlines, marks, noise, broken: [d["broken"][BANDS[0]].as_f64().unwrap(), d["broken"][BANDS[1]].as_f64().unwrap()] }
}

struct Row {
    gap: [[Option<f64>; 2]; 2],
    signed: [[Option<f64>; 2]; 2],
    flags: Vec<String>,
    broken: Vec<String>,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let names = heads();
    let shared = Shared::load();
    let k = kotor_side(&shared, &names);
    if std::env::var("PROOF").is_ok_and(|v| !v.is_empty()) {
        for (b, band) in BANDS.iter().enumerate() {
            let nz: Vec<f64> = k.noise.iter().filter_map(|n| n[b]).collect();
            let mk: Vec<f64> = k.marks.iter().flat_map(|m| (0..2).filter_map(move |s| m[mark_ix(s, b)])).collect();
            println!(
                "{band}: KOTOR's left against its right, median {:.2} mm (90th percentile {:.2}); off mark median {:.2} mm; broken mark {:.2} mm",
                median(&nz),
                percentile(&nz, 90.0),
                median(&mk),
                k.broken[b]
            );
        }
    }
    let mut out = vec![
        (
            "kotor_mark".to_string(),
            J::Obj(
                names
                    .iter()
                    .enumerate()
                    .map(|(i, h)| (h.clone(), J::Obj((0..2).flat_map(|b| (0..2).map(move |s| (b, s))).map(|(b, s)| (key(s, b), J::opt(k.marks[i][mark_ix(s, b)]))).collect())))
                    .collect(),
            ),
        ),
        ("broken_mark".to_string(), J::obj(vec![(BANDS[0], J::Num(k.broken[0])), (BANDS[1], J::Num(k.broken[1]))])),
    ];
    for (lab, dir) in sources(&args) {
        let hid = shared.hidden_without_flaps();
        let t = shared.visible(&hid);
        let o: Vec<Radii> = par_map(names.len(), |i| radii(&shared, &shared.build(&dir, &names[i]), &t, None));
        let mut rows = Vec::new();
        for (i, h) in names.iter().enumerate() {
            let mut r = Row { gap: [[None; 2]; 2], signed: [[None; 2]; 2], flags: Vec::new(), broken: Vec::new() };
            let masks = bands(h);
            for (b, mask) in masks.iter().enumerate() {
                for (s, side) in o[i].iter().enumerate() {
                    let name = key(s, b);
                    let (g, sg) = gap(side, &k.outlines[i][s], mask);
                    r.gap[b][s] = g;
                    r.signed[b][s] = sg;
                    let (Some(g), Some(sg)) = (g, sg) else { continue };
                    let way = if sg < 0.0 { "thinner" } else { "fuller" };
                    if let Some(m) = k.marks[i][mark_ix(s, b)]
                        && g > m
                    {
                        r.flags.push(format!("{name} {} mm {way} (mark {})", fixed(g, 1), fixed(m, 1)));
                    }
                    if g > k.broken[b] {
                        r.broken.push(format!("{name} {} mm {way} (broken mark {})", fixed(g, 1), fixed(k.broken[b], 1)));
                    }
                }
            }
            rows.push(r);
        }
        let flags: Vec<(String, Vec<String>)> = names.iter().zip(&rows).filter(|(_, r)| !r.flags.is_empty()).map(|(h, r)| (h.clone(), r.flags.clone())).collect();
        let broken: Vec<(String, Vec<String>)> = names.iter().zip(&rows).filter(|(_, r)| !r.broken.is_empty()).map(|(h, r)| (h.clone(), r.broken.clone())).collect();
        let head_json = J::Obj(
            names
                .iter()
                .zip(&rows)
                .map(|(h, r)| {
                    let per = |v: &[[Option<f64>; 2]; 2]| J::Obj((0..2).flat_map(|b| (0..2).map(move |s| (b, s))).map(|(b, s)| (key(s, b), J::opt(v[b][s]))).collect());
                    (h.clone(), J::obj(vec![("gap", per(&r.gap)), ("signed", per(&r.signed)), ("flags", J::strs(&r.flags)), ("broken", J::strs(&r.broken))]))
                })
                .collect(),
        );
        let keys: Vec<(usize, usize, String)> = (0..2).flat_map(|b| (0..2).map(move |s| (b, s))).map(|(b, s)| (b, s, key(s, b))).collect();
        let summary: Vec<(&str, PartSummary)> = keys
            .iter()
            .map(|(b, s, name)| {
                let v: Vec<f64> = rows.iter().filter_map(|r| r.gap[*b][*s]).collect();
                (
                    name.as_str(),
                    PartSummary {
                        median: (!v.is_empty()).then(|| median(&v)),
                        off: count_named(&rows.iter().map(|r| &r.flags).collect::<Vec<_>>(), name),
                        broken: count_named(&rows.iter().map(|r| &r.broken).collect::<Vec<_>>(), name),
                    },
                )
            })
            .collect();
        out.push((lab.clone(), head_json));
        out.push((format!("{lab}/summary"), summary_json(&summary)));
        println!("{lab}:");
        for (b, s, name) in &keys {
            let mut v: Vec<(f64, &String)> = names.iter().zip(&rows).filter_map(|(h, r)| r.gap[*b][*s].map(|g| (g, h))).collect();
            v.sort_by(|x, y| y.0.total_cmp(&x.0).then_with(|| y.1.cmp(x.1)));
            let rank = v.iter().position(|(_, h)| *h == "pfhb04").expect("pfhb04 in the reading") + 1;
            let worst: Vec<String> = v.iter().take(6).map(|(x, h)| format!("{h} {}", fixed(*x, 1))).collect();
            println!("  {name:18} gap median {} mm; worst: {}; pfhb04 rank {rank}", fixed(median(&v.iter().map(|x| x.0).collect::<Vec<_>>()), 2), worst.join(", "));
        }
        report(&flags, &broken);
    }
    if let Some(path) = std::env::var("OUT").ok().filter(|p| !p.is_empty()) {
        J::Obj(out).save(Path::new(&path));
    }
}
