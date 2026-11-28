//! Reading 128, two hard-edged nose faults: the ridge across the nose's tip and the notch at its root. Both compare our build with the nose
//! solve's target for the same head (KOTOR's skin fitted with our own mesh), so both sides have the same triangles and the same scale.
//! The "tip ridge" reading takes each vertex's relief, its offset from the skin smoothed by 12 rounds of Laplacian smoothing, along the
//! normal. The reading is the 98th percentile of |ours - KOTOR's| over the tip zone.
//! The "root notch" reading casts the middle profile and the lines 4 mm to each side every 0.25 mm and smooths them at 1 mm. The reading is
//! the sharpest concave bend (1/mm) from 10 mm under the eyes' line to 4 mm over it, ours minus KOTOR's.
//! It is the same reading as compare_catalog/gaps/nose_bumps.py.
//! Usage: r128_nose_bumps <label=build dir> ...   env OUT (json), PROOF=1
//! KOTOR's side is cached in <catalog>/_kotor/nose_bumps_kotor.json, which `KOTOR_CACHE` can point elsewhere.

#[path = "../sections_common/mod.rs"]
mod common;

use common::*;
use head_readings::io;
use std::collections::HashMap;
use std::path::PathBuf;

const ZONES: [&str; 2] = ["tip ridge", "root notch"];
const FLOOR: [f64; 2] = [0.3, 0.02];
const UNIT: [&str; 2] = ["mm", "/mm"];

/// The mean of each vertex's neighbours: row i of W holds 1/degree at every neighbour of vertex i.
struct Smoother {
    nbrs: Vec<Vec<usize>>,
    w: Vec<f64>,
}

impl Smoother {
    fn new(n: usize, t: &[[usize; 3]]) -> Smoother {
        let mut nbrs = vec![Vec::new(); n];
        for t in t {
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                nbrs[t[a]].push(t[b]);
                nbrs[t[b]].push(t[a]);
            }
        }
        for l in nbrs.iter_mut() {
            l.sort_unstable();
            l.dedup();
        }
        let w = nbrs.iter().map(|l| 1.0 / (if l.is_empty() { 1 } else { l.len() }) as f64).collect();
        Smoother { nbrs, w }
    }

    fn apply(&self, s: &[P3]) -> Vec<P3> {
        (0..s.len())
            .map(|i| {
                let mut a = [0.0; 3];
                for &j in &self.nbrs[i] {
                    for c in 0..3 {
                        a[c] += self.w[i] * s[j][c];
                    }
                }
                a
            })
            .collect()
    }
}

/// Each vertex's offset from the skin smoothed by 12 rounds, along the vertex normal (a ridge is above 0), in mm.
fn relief(v: &[P3], t: &[[usize; 3]], w: &Smoother) -> Vec<f64> {
    let mut s = v.to_vec();
    for _ in 0..12 {
        let m = w.apply(&s);
        for i in 0..s.len() {
            for c in 0..3 {
                s[i][c] += 0.5 * (m[i][c] - s[i][c]);
            }
        }
    }
    let fns: Vec<P3> = t.iter().map(|t| cross(sub(v[t[1]], v[t[0]]), sub(v[t[2]], v[t[0]]))).collect();
    let mut n = vec![[0.0; 3]; v.len()];
    for k in 0..3 {
        for (t, f) in t.iter().zip(&fns) {
            for c in 0..3 {
                n[t[k]][c] += f[c];
            }
        }
    }
    (0..v.len())
        .map(|i| {
            let len = (n[i][0] * n[i][0] + n[i][1] * n[i][1] + n[i][2] * n[i][2]).sqrt() + 1e-12;
            let d = sub(v[i], s[i]);
            d[0] * (n[i][0] / len) + d[1] * (n[i][1] / len) + d[2] * (n[i][2] / len)
        })
        .collect()
}

/// z of the frontmost skin at x = x0 for each height y, by casting rays along -z (NaN where there is none).
fn profile(v: &[P3], t: &[[usize; 3]], x0: f64, ys: &[f64]) -> Vec<f64> {
    struct Tri {
        a: P3,
        b: P3,
        c: P3,
        d: f64,
    }
    let tris: Vec<Tri> = t
        .iter()
        .filter_map(|t| {
            let (a, b, c) = (v[t[0]], v[t[1]], v[t[2]]);
            let d = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
            (d.abs() > 1e-9).then_some(Tri { a, b, c, d })
        })
        .collect();
    ys.iter()
        .map(|&y| {
            let mut best = f64::NAN;
            for Tri { a, b, c, d } in &tris {
                let w0 = ((b[1] - c[1]) * (x0 - c[0]) + (c[0] - b[0]) * (y - c[1])) / d;
                let w1 = ((c[1] - a[1]) * (x0 - c[0]) + (a[0] - c[0]) * (y - c[1])) / d;
                if w0 >= 0.0 && w1 >= 0.0 && 1.0 - w0 - w1 >= 0.0 {
                    let z = w0 * a[2] + w1 * b[2] + (1.0 - w0 - w1) * c[2];
                    if best.is_nan() || z > best {
                        best = z;
                    }
                }
            }
            best
        })
        .collect()
}

/// `np.interp` of xs over the known points (xp rising), held at the ends.
fn interp(xs: &[f64], xp: &[f64], fp: &[f64]) -> Vec<f64> {
    xs.iter()
        .map(|&x| {
            if x <= xp[0] {
                return fp[0];
            }
            let n = xp.len();
            if x >= xp[n - 1] {
                return fp[n - 1];
            }
            let j = xp.partition_point(|&p| p <= x) - 1;
            let slope = (fp[j + 1] - fp[j]) / (xp[j + 1] - xp[j]);
            slope * (x - xp[j]) + fp[j]
        })
        .collect()
}

/// `scipy.ndimage.gaussian_filter1d(z, sigma)` with its defaults: a kernel of 4 sigma on each side, the ends mirrored.
fn gaussian(z: &[f64], sigma: f64) -> Vec<f64> {
    let r = (4.0 * sigma + 0.5) as i64;
    let mut k: Vec<f64> = (-r..=r).map(|x| (-0.5 / (sigma * sigma) * (x * x) as f64).exp()).collect();
    let total: f64 = k.iter().sum();
    k.iter_mut().for_each(|x| *x /= total);
    let n = z.len() as i64;
    let at = |mut i: i64| {
        while i < 0 || i >= n {
            i = if i < 0 { -i - 1 } else { 2 * n - 1 - i };
        }
        z[i as usize]
    };
    (0..n)
        .map(|i| {
            let mut s = at(i) * k[r as usize];
            for o in 1..=r {
                s += (at(i - o) + at(i + o)) * k[(r + o) as usize];
            }
            s
        })
        .collect()
}

/// `np.gradient` of values `dx` apart.
fn gradient(f: &[f64], dx: f64) -> Vec<f64> {
    let n = f.len();
    let mut g = vec![0.0; n];
    g[0] = (f[1] - f[0]) / dx;
    g[n - 1] = (f[n - 1] - f[n - 2]) / dx;
    for i in 1..n - 1 {
        g[i] = (f[i + 1] - f[i - 1]) / (2.0 * dx);
    }
    g
}

/// The sharpest concave bend (1/mm) of the profile from 10 mm under the eyes' line to 4 mm over it.
fn notch(v: &[P3], t: &[[usize; 3]], ey: f64) -> f64 {
    let (start, stop) = (ey - 14.0, ey + 8.0);
    let n = ((stop - start) / 0.25).ceil() as usize;
    let ys: Vec<f64> = (0..n).map(|i| start + i as f64 * 0.25).collect();
    let mut best = -9.0f64;
    for x0 in [0.0, -4.0, 4.0] {
        let z = profile(v, t, x0, &ys);
        if z.iter().all(|x| x.is_nan()) {
            continue;
        }
        let known: Vec<usize> = (0..n).filter(|&i| !z[i].is_nan()).collect();
        let z = interp(&ys, &known.iter().map(|&i| ys[i]).collect::<Vec<_>>(), &known.iter().map(|&i| z[i]).collect::<Vec<_>>());
        let c = gradient(&gradient(&gaussian(&z, 4.0), 0.25), 0.25);
        for i in 0..n {
            if ys[i] >= ey - 10.0 && ys[i] <= ey + 4.0 {
                best = best.max(c[i]);
            }
        }
    }
    best
}

fn f32s_as_f64(path: &std::path::Path) -> Vec<f64> {
    io::f32s(path).into_iter().map(f64::from).collect()
}

fn triples(v: Vec<f64>) -> Vec<P3> {
    v.as_chunks::<3>().0.to_vec()
}

type Marks = [HashMap<String, f64>; 2];

/// KOTOR's side: per head the nose solve's target, its relief, its notch and the marks.
struct Kotor {
    zone: Vec<usize>,
    relief: HashMap<String, Vec<f64>>,
    notch: HashMap<String, f64>,
    marks: Marks,
    broken: [f64; 2],
}

fn tip_gap(a: &[f64], b: &[f64], zone: &[usize]) -> f64 {
    percentile(&zone.iter().map(|&i| (a[i] - b[i]).abs()).collect::<Vec<_>>(), 98.0)
}

fn setup(sh: &Shared, w: &Smoother) -> Kotor {
    let names = &sh.heads;
    let r3 = data_dir().join("makehuman_test/inputs/rebuild3/targets");
    let meta = io::json(&r3.join("meta.json"));
    let nm = meta["merged"].as_u64().unwrap() as usize;
    assert_eq!(nm, sh.first.len(), "the targets are not on our merged vertices");
    let nm3 = nm * 3;
    let x: Vec<Vec<f64>> = names.iter().map(|h| f32s_as_f64(&r3.join(format!("{h}.f32")))).collect();
    let mut root = vec![0.0; nm3];
    for xh in &x {
        for i in 0..nm3 {
            root[i] += xh[nm3 + i];
        }
    }
    root.iter_mut().for_each(|r| *r /= names.len() as f64);
    let wt: Vec<f64> = (0..nm)
        .map(|i| {
            let w = ((root[3 * i + 1] + 8.0) / 6.0).clamp(0.0, 1.0);
            w * w * (3.0 - 2.0 * w)
        })
        .collect();
    let tg: Vec<Vec<P3>> = names
        .iter()
        .zip(&x)
        .map(|(h, xh)| {
            let clean = f32s_as_f64(&r3.join(format!("{h}.clean.f32")));
            triples((0..nm3).map(|i| wt[i / 3] * xh[i] + (1.0 - wt[i / 3]) * clean[i]).collect())
        })
        .collect();
    let mut mean = vec![[0.0; 3]; nm];
    for t in &tg {
        for i in 0..nm {
            for c in 0..3 {
                mean[i][c] += t[i][c];
            }
        }
    }
    mean.iter_mut().for_each(|m| m.iter_mut().for_each(|x| *x /= names.len() as f64));
    let lm: Vec<serde_json::Value> = names.iter().map(|h| landmarks(h)).collect();
    let tip: Vec<f64> = (0..3).map(|c| median(&lm.iter().map(|l| l["nose tip"][c].as_f64().unwrap()).collect::<Vec<_>>())).collect();
    let zmeta = meta["zone"].as_array().unwrap();
    let zone: Vec<usize> = (0..nm)
        .filter(|&i| {
            let d = sub(mean[i], [tip[0], tip[1], tip[2]]);
            zmeta[i].as_f64().unwrap() > 0.5 && (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() < 11.0 && mean[i][1] > tip[1] - 6.0
        })
        .collect();
    let rk = par_map(&tg, |t| relief(t, &sh.tris, w));
    let ey = |i: usize| lm[i]["eyes"][1].as_f64().unwrap();
    let path = std::env::var("KOTOR_CACHE").map_or_else(|_| catalog_dir().join("_kotor/nose_bumps_kotor.json"), PathBuf::from);
    let (nk, marks, pairs): (HashMap<String, f64>, Marks, [Vec<f64>; 2]);
    if path.exists() {
        let k = io::json(&path);
        let get = |v: &serde_json::Value| -> HashMap<String, f64> { v.as_object().unwrap().iter().map(|(h, x)| (h.clone(), x.as_f64().unwrap())).collect() };
        nk = get(&k["notch"]);
        marks = [get(&k["marks"][ZONES[0]]), get(&k["marks"][ZONES[1]])];
        let list = |v: &serde_json::Value| -> Vec<f64> { v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect() };
        pairs = [list(&k["pairs"][ZONES[0]]), list(&k["pairs"][ZONES[1]])];
    } else {
        let nks: Vec<f64> = par_map(&(0..names.len()).collect::<Vec<_>>(), |&i| notch(&tg[i], &sh.tris, ey(i)));
        let (mut m0, mut m1) = (HashMap::new(), HashMap::new());
        let (mut p0, mut p1) = (Vec::new(), Vec::new());
        for (i, h) in names.iter().enumerate() {
            let (mut d_tip, mut d_root) = (Vec::new(), Vec::new());
            for (o, _) in names.iter().enumerate().filter(|(o, _)| *o != i) {
                d_tip.push(tip_gap(&rk[i], &rk[o], &zone));
                d_root.push((nks[i] - nks[o]).abs());
            }
            m0.insert(h.clone(), FLOOR[0].max(d_tip.iter().copied().fold(f64::INFINITY, f64::min)));
            m1.insert(h.clone(), FLOOR[1].max(d_root.iter().copied().fold(f64::INFINITY, f64::min)));
            p0.extend(d_tip);
            p1.extend(d_root);
        }
        nk = names.iter().cloned().zip(nks).collect();
        let obj = |m: &HashMap<String, f64>| J::Obj(names.iter().map(|h| (h.clone(), J::Num(m[h]))).collect());
        let arr = |v: &[f64]| J::Arr(v.iter().map(|&x| J::Num(x)).collect());
        let out = J::Obj(vec![
            ("notch".into(), obj(&nk)),
            ("marks".into(), J::Obj(vec![(ZONES[0].into(), obj(&m0)), (ZONES[1].into(), obj(&m1))])),
            ("pairs".into(), J::Obj(vec![(ZONES[0].into(), arr(&p0)), (ZONES[1].into(), arr(&p1))])),
        ]);
        std::fs::write(&path, out.dump()).unwrap();
        marks = [m0, m1];
        pairs = [p0, p1];
    }
    Kotor {
        zone,
        relief: names.iter().cloned().zip(rk).collect(),
        notch: nk,
        marks,
        broken: [median(&pairs[0]), median(&pairs[1])],
    }
}

struct Row {
    gap: [f64; 2],
    flags: Vec<String>,
    broken: Vec<String>,
}

fn main() {
    let sh = Shared::load();
    let names = &sh.heads;
    let w = Smoother::new(sh.first.len(), &sh.tris);
    let k = setup(&sh, &w);
    if std::env::var("PROOF").is_ok_and(|v| !v.is_empty()) {
        let nv: Vec<f64> = names.iter().map(|h| k.notch[h]).collect();
        let m = |z: usize| median(&names.iter().map(|h| k.marks[z][h]).collect::<Vec<_>>());
        println!(
            "KOTOR: tip zone {} vertices; notch median {:.3}/mm; off marks median {:.2} mm and {:.3}/mm; broken marks {:.2} mm and {:.3}/mm",
            k.zone.len(),
            median(&nv),
            m(0),
            m(1),
            k.broken[0],
            k.broken[1]
        );
    }
    let mut out = vec![("broken_mark".to_string(), J::Obj(ZONES.iter().zip(k.broken).map(|(z, b)| (z.to_string(), J::Num(b))).collect()))];
    for arg in std::env::args().skip(1) {
        let (lab, d) = arg.split_once('=').expect("label=build dir");
        let d = PathBuf::from(d);
        if let Ok(dump) = std::env::var("TIP_DUMP") {
            let mut acc = vec![(0.0, 0.0); k.zone.len()];
            for h in names {
                let v = sh.build(&d, h);
                let r = relief(&v, &sh.tris, &w);
                for (j, &i) in k.zone.iter().enumerate() {
                    acc[j].0 += (r[i] - k.relief[h][i]).abs() / names.len() as f64;
                    acc[j].1 += (r[i] - k.relief[h][i]) / names.len() as f64;
                }
                if *h == std::env::var("TIP_HEAD").unwrap_or("pmha01".into()) {
                    let rows: Vec<String> = k.zone.iter().map(|&i| format!("{i} {} {} {} {:.3} {:.3}", v[i][0], v[i][1], v[i][2], r[i], k.relief[h][i])).collect();
                    std::fs::write(format!("{dump}_{lab}.txt"), rows.join("\n")).unwrap();
                }
            }
            let mut ord: Vec<usize> = (0..acc.len()).collect();
            ord.sort_by(|&a, &b| acc[b].0.total_cmp(&acc[a].0));
            for &j in ord.iter().take(12) {
                println!("  {lab} tip vertex {}: mean |ours - KOTOR| {:.2} mm, mean ours - KOTOR {:+.2} mm", k.zone[j], acc[j].0, acc[j].1);
            }
        }
        let rows: Vec<Row> = par_map(names, |h| {
            let v = sh.build(&d, h);
            let g = [tip_gap(&relief(&v, &sh.tris, &w), &k.relief[h], &k.zone), notch(&v, &sh.tris, landmarks(h)["eyes"][1].as_f64().unwrap()) - k.notch[h]];
            let (mut flags, mut broken) = (Vec::new(), Vec::new());
            for z in 0..2 {
                if g[z] > k.marks[z][h] {
                    flags.push(format!("{} {:.2} {} past KOTOR's (mark {:.2})", ZONES[z], g[z], UNIT[z], k.marks[z][h]));
                }
                if g[z] > k.broken[z] {
                    broken.push(format!("{} {:.2} {} past KOTOR's (broken mark {:.2})", ZONES[z], g[z], UNIT[z], k.broken[z]));
                }
            }
            Row { gap: g, flags, broken }
        });
        let count = |z: usize, f: fn(&Row) -> &Vec<String>| rows.iter().filter(|r| f(r).iter().any(|x| x.starts_with(&format!("{} ", ZONES[z])))).count();
        let med: Vec<f64> = (0..2).map(|z| median(&rows.iter().map(|r| r.gap[z]).collect::<Vec<_>>())).collect();
        let rj = J::Obj(names.iter().zip(&rows).map(|(h, r)| {
            (h.clone(), J::Obj(vec![
                ("gap".into(), J::Obj(ZONES.iter().zip(r.gap).map(|(z, g)| (z.to_string(), J::Num(g))).collect())),
                ("flags".into(), J::strs(&r.flags)),
                ("broken".into(), J::strs(&r.broken)),
            ]))
        }).collect());
        let sj = J::Obj((0..2).map(|z| {
            (ZONES[z].to_string(), J::Obj(vec![
                ("median".into(), J::Num(med[z])),
                ("off".into(), J::Num(count(z, |r| &r.flags) as f64)),
                ("broken".into(), J::Num(count(z, |r| &r.broken) as f64)),
            ]))
        }).collect());
        out.push((lab.to_string(), rj));
        out.push((format!("{lab}/summary"), sj));
        println!("{lab}:");
        let place = |z: usize, head: &str| {
            let mut idx: Vec<usize> = (0..names.len()).collect();
            idx.sort_by(|&a, &b| (-rows[a].gap[z]).partial_cmp(&(-rows[b].gap[z])).unwrap());
            idx.iter().position(|&i| names[i] == head).unwrap_or_else(|| panic!("{head} is not among the heads")) + 1
        };
        for z in 0..2 {
            println!(
                "  {:11} ours minus KOTOR's, median {:+.3}; {} heads broken, {} off; pmha06 #{}, p_bastilah #{}",
                ZONES[z],
                med[z],
                count(z, |r| &r.broken),
                count(z, |r| &r.flags),
                place(z, "pmha06"),
                place(z, "p_bastilah")
            );
        }
        let pick = |f: fn(&Row) -> &Vec<String>| -> Vec<(String, Vec<String>)> {
            names.iter().zip(&rows).filter(|(_, r)| !f(r).is_empty()).map(|(h, r)| (h.clone(), f(r).clone())).collect()
        };
        report(&pick(|r| &r.flags), &pick(|r| &r.broken));
    }
    if let Ok(p) = std::env::var("OUT")
        && !p.is_empty()
    {
        std::fs::write(p, J::Obj(out).dump()).unwrap();
    }
}
