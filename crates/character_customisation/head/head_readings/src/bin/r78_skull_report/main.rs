//! Reading 78, second step: the tables and the failing planes and regions of every build against its KOTOR head.
//!
//! The Rust port of makehuman_test/skull_report.py (mh-skull-2). It prints the same text and writes the same JSON (env JSON) as the Python
//! script. A plane fails when a build's gap to its own KOTOR head is larger than that head's gap to its nearest other KOTOR head there, with at
//! least 1 mm. A region fails its bulge reading when the build's stand-off from KOTOR's skin is larger than the 95th percentile of the
//! stand-offs between KOTOR's own heads read against their nearest other head. Skin that a bald reference filled is read with 4 mm more.
//!
//! Usage: r78_skull_report <kotor.json> [<pairs.json>] name=<build.json> ...   (env PROOF=1 prints the proofs, JSON=<out> saves the per-head
//! reading, NEAREST=<out> saves each KOTOR head's nearest other head by the outline, for r78_skull_measure pairs)

#[path = "../skull_outline_common/data.rs"]
mod data;
#[path = "../skull_outline_common/ckdtree.rs"]
mod ckdtree;
#[path = "../skull_outline_common/geom.rs"]
mod geom;
#[path = "../skull_outline_common/json.rs"]
mod json;
#[path = "../skull_outline_common/m78.rs"]
mod m78;
#[path = "../skull_outline_common/npy.rs"]
mod npy;

use json::J;
use m78::{ang, PLANES, REGIONS, ROUGH};
use std::collections::HashMap;
use std::path::PathBuf;

/// What a measure file holds of one head.
#[derive(Default)]
struct Hd {
    outline: Vec<Vec<f64>>,
    z: Vec<Vec<f64>>,
    filled: Option<Vec<Vec<bool>>>,
    props: Vec<[f64; 2]>,
    so: Vec<f64>,
    lo: Vec<f64>,
    reg: Vec<usize>,
    kf: Vec<bool>,
    rough: [f64; 4],
}

fn load(path: &str, names: &[String]) -> HashMap<String, Hd> {
    let d = json::load(&PathBuf::from(path));
    names
        .iter()
        .map(|h| {
            let x = &d[h];
            let mut hd = Hd::default();
            if x.get("outline").is_some() {
                hd.outline = PLANES.iter().map(|p| json::floats(&x["outline"][p])).collect();
                hd.z = PLANES.iter().map(|p| json::floats(&x["z"][p])).collect();
                hd.filled = x.get("filled").map(|f| PLANES.iter().map(|p| json::bools(&f[p])).collect());
                hd.props = PLANES.iter().map(|p| [json::f(&x["props"][p][0]), json::f(&x["props"][p][1])]).collect();
                for (i, k) in ROUGH.iter().enumerate() {
                    hd.rough[i] = json::f(&x["rough"][k]);
                }
            }
            let b = &x["bulge"];
            if b.get("standoff").is_some() {
                hd.so = json::floats(&b["standoff"]);
                hd.lo = json::floats(&b["local"]);
                hd.reg = json::strs(&b["region"]).iter().map(|r| REGIONS.iter().position(|g| g == r).unwrap()).collect();
                hd.kf = json::bools(&b["kfilled"]);
            }
            (h.clone(), hd)
        })
        .collect()
}

fn pyf(x: f64, prec: usize, sign: bool) -> String {
    if x.is_nan() {
        return if sign { "+nan".into() } else { "nan".into() };
    }
    if x.is_infinite() {
        return format!("{}{}", if x < 0.0 { "-" } else if sign { "+" } else { "" }, "inf");
    }
    if sign {
        format!("{x:+.prec$}")
    } else {
        format!("{x:.prec$}")
    }
}

fn median(a: &[f64]) -> f64 {
    if a.iter().any(|x| x.is_nan()) {
        f64::NAN
    } else {
        npy::median(a)
    }
}

fn mean_of(a: &[f64]) -> f64 {
    npy::mean(a)
}

type Gaps = Vec<[f64; 3]>;

struct Ctx {
    names: Vec<String>,
    k: HashMap<String, Hd>,
    part_of: [Vec<bool>; 3],
    valid: HashMap<String, Vec<Vec<bool>>>,
}

impl Ctx {
    /// The gaps of the radii rb (plane by ray) against KOTOR head h: per plane the front, the corner and the side, in mm.
    fn gaps(&self, rb: &[Vec<f64>], h: &str, signed: bool) -> Gaps {
        let kh = &self.k[h];
        (0..PLANES.len())
            .map(|pl| {
                let ok: Vec<bool> = (0..rb[pl].len()).map(|i| self.valid[h][pl][i] && rb[pl][i].is_finite()).collect();
                let d: Vec<f64> = rb[pl].iter().zip(&kh.outline[pl]).map(|(a, b)| a - b).collect();
                let mut row = [f64::NAN; 3];
                for (pi, m) in self.part_of.iter().enumerate() {
                    let sel: Vec<f64> = (0..d.len()).filter(|&i| ok[i] && m[i]).map(|i| if signed { d[i] } else { d[i].abs() }).collect();
                    if sel.len() >= 3 {
                        row[pi] = mean_of(&sel);
                    }
                }
                row
            })
            .collect()
    }
}

fn plane_gap(gp: &[f64]) -> f64 {
    let v: Vec<f64> = gp.iter().copied().filter(|x| x.is_finite()).collect();
    if v.is_empty() {
        f64::NAN
    } else {
        mean_of(&v)
    }
}

fn whole(g: &Gaps) -> f64 {
    let v: Vec<f64> = g.iter().flat_map(|r| r.iter().copied()).filter(|x| x.is_finite()).collect();
    if v.is_empty() {
        f64::NAN
    } else {
        mean_of(&v)
    }
}

/// Per region, the 95th percentile of the stand-off and of the local stand-off on real skin and on filled skin, None where fewer than 20 points.
type Stats = Vec<[Option<(f64, f64)>; 2]>;

fn standoff_stats(b: &Hd) -> Stats {
    (0..REGIONS.len())
        .map(|g| {
            [false, true].map(|fill| {
                let idx: Vec<usize> = (0..b.reg.len()).filter(|&i| b.reg[i] == g && b.kf[i] == fill).collect();
                if idx.len() >= 20 {
                    let so: Vec<f64> = idx.iter().map(|&i| b.so[i]).collect();
                    let lo: Vec<f64> = idx.iter().map(|&i| b.lo[i]).collect();
                    Some((npy::percentile(&so, 95.0), npy::percentile(&lo, 95.0)))
                } else {
                    None
                }
            })
        })
        .collect()
}

struct BulgeFail {
    real: Option<(f64, f64)>,
    filled: Option<(f64, f64)>,
    fail: bool,
}

fn bulge_fail(b: &Hd, smark: &[(f64, f64)]) -> Vec<BulgeFail> {
    let st = standoff_stats(b);
    (0..REGIONS.len())
        .map(|g| {
            let (r, f) = (st[g][0], st[g][1]);
            let mut fail = matches!(r, Some((o, l)) if o > smark[g].0 || l > smark[g].1);
            fail |= matches!(f, Some((o, l)) if o > smark[g].0 + 4.0 || l > smark[g].1 + 4.0);
            BulgeFail { real: r, filled: f, fail }
        })
        .collect()
}

fn stats_j(s: Option<(f64, f64)>) -> J {
    match s {
        Some((o, b)) => J::obj(vec![("out", J::Num(o)), ("bulge", J::Num(b))]),
        None => J::Null,
    }
}

fn gaps_j(g: &Gaps) -> J {
    J::obj(PLANES.iter().zip(g).map(|(pl, r)| (*pl, J::obj(vec![("front", J::Num(r[0])), ("corner", J::Num(r[1])), ("side", J::Num(r[2]))]))).collect())
}

fn dict_repr(items: &[(String, Vec<&str>)]) -> String {
    let parts: Vec<String> = items
        .iter()
        .map(|(h, v)| format!("'{h}': [{}]", v.iter().map(|g| format!("'{g}'")).collect::<Vec<_>>().join(", ")))
        .collect();
    format!("{{{}}}", parts.join(", "))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: r78_skull_report <kotor.json> [<pairs.json>] name=<build.json> ...");
        std::process::exit(2);
    }
    let names = data::heads();
    let haired = data::haired();
    let _ = &haired;
    let k = load(&args[0], &names);
    let has_pairs = args.len() > 1 && !args[1].contains('=');
    let pairs = if has_pairs { Some(load(&args[1], &names)) } else { None };
    let builds: Vec<(String, HashMap<String, Hd>)> = args[1 + has_pairs as usize..]
        .iter()
        .map(|a| {
            let (n, p) = a.split_once('=').unwrap();
            (n.to_string(), load(p, &names))
        })
        .collect();
    let pi = std::f64::consts::PI;
    let deg: Vec<f64> = ang().iter().map(|a| a.abs() * (180.0 / pi)).collect();
    let part_of: [Vec<bool>; 3] = [0, 1, 2].map(|i| {
        let (_, lo, hi) = m78::PARTS[i];
        deg.iter().map(|&d| d >= lo && d < hi).collect()
    });
    let mut valid = HashMap::new();
    for h in &names {
        let kh = &k[h];
        let v: Vec<Vec<bool>> = (0..PLANES.len())
            .map(|pl| {
                (0..kh.outline[pl].len())
                    .map(|i| {
                        let mut ok = kh.outline[pl][i].is_finite() && kh.z[pl][i] > m78::EAR_Z;
                        if let Some(f) = &kh.filled {
                            ok &= !f[pl][i];
                        }
                        if PLANES[pl] == "eyes" {
                            ok &= part_of[2][i];
                        }
                        ok
                    })
                    .collect()
            })
            .collect();
        valid.insert(h.clone(), v);
    }
    let cx = Ctx { names: names.clone(), k, part_of, valid };

    // KOTOR against KOTOR: the gap from each head to every other
    let kk: Vec<Vec<(usize, Gaps)>> = npy::par_map(&names, |h| {
        names.iter().enumerate().filter(|(_, o)| *o != h).map(|(oi, o)| (oi, cx.gaps(&cx.k[o].outline, h, false))).collect()
    });
    let mut nearest: Vec<(usize, Gaps)> = Vec::new();
    for row in kk {
        let mut best: Option<(usize, Gaps, f64)> = None;
        for (oi, g) in row {
            let w = whole(&g);
            // Python's min() keeps the first of equals and never replaces a NaN
            if best.as_ref().is_none_or(|b| w < b.2) {
                best = Some((oi, g, w));
            }
        }
        let b = best.unwrap();
        nearest.push((b.0, b.1));
    }
    if let Ok(path) = std::env::var("NEAREST") {
        J::Obj(names.iter().enumerate().map(|(i, h)| (h.clone(), J::Str(names[nearest[i].0].clone()))).collect()).save(&PathBuf::from(path));
    }

    let smark: Vec<(f64, f64)> = match &pairs {
        Some(p) => {
            let ps: Vec<Stats> = names.iter().map(|h| standoff_stats(&p[h])).collect();
            (0..REGIONS.len())
                .map(|g| {
                    let o: Vec<f64> = ps.iter().filter_map(|s| s[g][0].map(|x| x.0)).collect();
                    let b: Vec<f64> = ps.iter().filter_map(|s| s[g][0].map(|x| x.1)).collect();
                    (npy::percentile(&o, 95.0), npy::percentile(&b, 95.0))
                })
                .collect()
        }
        None => vec![(f64::NAN, f64::NAN); REGIONS.len()],
    };
    let rspread: Vec<f64> = (0..ROUGH.len()).map(|i| npy::nanstd(&names.iter().map(|h| cx.k[h].rough[i]).collect::<Vec<_>>())).collect();

    if std::env::var("PROOF").as_deref() == Ok("1") {
        let pairs = pairs.as_ref().expect("PROOF=1 needs the pairs file");
        println!("## Proof of the outline measure on KOTOR's heads");
        let ng: Vec<f64> = (0..names.len()).map(|i| whole(&nearest[i].1)).collect();
        let mn = ng.iter().copied().fold(f64::INFINITY, f64::min);
        let mx = ng.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        println!("gap from each KOTOR head to its nearest other KOTOR head: median {} mm, from {} to {}", pyf(median(&ng), 2, false), pyf(mn, 2, false), pyf(mx, 2, false));
        for (pl, pn) in PLANES.iter().enumerate() {
            let cells: Vec<String> = m78::PARTS
                .iter()
                .enumerate()
                .map(|(pi, p)| format!("{} {}", p.0, pyf(npy::nanmedian(&(0..names.len()).map(|i| nearest[i].1[pl][pi]).collect::<Vec<_>>()), 2, false)))
                .collect();
            println!("  {pn}: {}", cells.join(", "));
        }
        // the same skin read twice: the haired heads' raw mesh against their bald reference, on real skin
        let heights = m78::Heights::load(&names);
        let a = ang();
        let rr: Vec<f64> = npy::par_map(&haired, |h| {
            let (kv, kt) = data::kotor_raw(h);
            let rb: Vec<Vec<f64>> = heights.of(h).iter().map(|(_, y)| m78::outline(&kv, &kt, *y, &a).0).collect();
            whole(&cx.gaps(&rb, h, false))
        });
        println!(
            "the same skin read twice (raw mesh against bald reference, 21 haired heads): median {} mm, worst {}",
            pyf(median(&rr), 2, false),
            pyf(rr.iter().copied().fold(f64::NEG_INFINITY, f64::max), 2, false)
        );
        for (pl, pn) in PLANES.iter().enumerate() {
            let w: Vec<f64> = names.iter().map(|h| cx.k[h].props[pl][0]).collect();
            let d: Vec<f64> = names.iter().map(|h| cx.k[h].props[pl][1]).collect();
            println!(
                "  {pn}: half width {} mm (spread {}), front depth {} mm (spread {})",
                pyf(npy::nanmedian(&w), 1, false),
                pyf(npy::nanstd(&w), 1, false),
                pyf(npy::nanmedian(&d), 1, false),
                pyf(npy::nanstd(&d), 1, false)
            );
        }
        println!("## Bulge marks per region (mm, out / bulge: 95th percentile over each KOTOR head read against its nearest other)");
        for (g, gn) in REGIONS.iter().enumerate() {
            println!("  {gn}: {} / {}", pyf(smark[g].0, 2, false), pyf(smark[g].1, 2, false));
        }
        let kf: Vec<(String, Vec<&str>)> = names
            .iter()
            .map(|h| (h.clone(), bulge_fail(&pairs[h], &smark).iter().enumerate().filter(|(_, x)| x.fail).map(|(g, _)| REGIONS[g]).collect::<Vec<_>>()))
            .filter(|(_, v)| !v.is_empty())
            .collect();
        println!("KOTOR heads read against their nearest other that fail: {} {}", kf.len(), dict_repr(&kf));
        println!(
            "rough skull on KOTOR: {}",
            ROUGH
                .iter()
                .enumerate()
                .map(|(i, k)| format!(
                    "{k} median {} spread {}",
                    pyf(npy::nanmedian(&names.iter().map(|h| cx.k[h].rough[i]).collect::<Vec<_>>()), 1, false),
                    pyf(rspread[i], 1, false)
                ))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }

    let mut all: Vec<(String, J)> = Vec::new();
    for (name, b) in &builds {
        struct Per {
            gap: Gaps,
            signed: Gaps,
            whole: f64,
            fails: Vec<usize>,
            fails_cs: Vec<usize>,
            cs: f64,
            nearest: bool,
            bulge: Vec<BulgeFail>,
            bulge_fails: Vec<usize>,
            rough: [f64; 4],
        }
        let per: Vec<Per> = npy::par_map(&(0..names.len()).collect::<Vec<_>>(), |&hi| {
            let h = &names[hi];
            let g = cx.gaps(&b[h].outline, h, false);
            let gs = cx.gaps(&b[h].outline, h, true);
            let ng = &nearest[hi].1;
            let fails: Vec<usize> = (0..PLANES.len()).filter(|&pl| plane_gap(&g[pl]) > npy::pymax(1.0, plane_gap(&ng[pl]))).collect();
            let fails_cs: Vec<usize> = (0..PLANES.len()).filter(|&pl| plane_gap(&g[pl][1..]) > npy::pymax(1.0, plane_gap(&ng[pl][1..]))).collect();
            let d_own = whole(&g);
            let nearer = names.iter().filter(|o| *o != h).filter(|o| whole(&cx.gaps(&b[h].outline, o, false)) < d_own).count();
            let bf = bulge_fail(&b[h], &smark);
            let bulge_fails: Vec<usize> = bf.iter().enumerate().filter(|(_, x)| x.fail).map(|(g, _)| g).collect();
            let rough = [0, 1, 2, 3].map(|i| b[h].rough[i] - cx.k[h].rough[i]);
            let cs = npy::nanmean(&(0..PLANES.len()).flat_map(|pl| [g[pl][1], g[pl][2]]).collect::<Vec<_>>());
            Per { gap: g, signed: gs, whole: d_own, fails, fails_cs, cs, nearest: nearer == 0, bulge: bf, bulge_fails, rough }
        });
        println!("\n## {name}");
        println!("| Plane | Front | Corner | Side | Front, signed | Corner, signed | Side, signed | Heads failing | Heads failing on the corner and side |");
        println!("|---|---|---|---|---|---|---|---|---|");
        for (pl, pn) in PLANES.iter().enumerate() {
            let row: Vec<String> = (0..3).map(|p| pyf(npy::nanmedian(&per.iter().map(|x| x.gap[pl][p]).collect::<Vec<_>>()), 2, false)).collect();
            let srow: Vec<String> = (0..3).map(|p| pyf(npy::nanmedian(&per.iter().map(|x| x.signed[pl][p]).collect::<Vec<_>>()), 2, true)).collect();
            let nf = per.iter().filter(|x| x.fails.contains(&pl)).count();
            let nfc = per.iter().filter(|x| x.fails_cs.contains(&pl)).count();
            println!("| {pn} | {} | {} | {nf} | {nfc} |", row.join(" | "), srow.join(" | "));
        }
        println!(
            "corner and side {} mm; whole outline {} mm; own KOTOR outline nearest on {} of 57; heads with any failing part {}",
            pyf(median(&per.iter().map(|x| x.cs).collect::<Vec<_>>()), 2, false),
            pyf(median(&per.iter().map(|x| x.whole).collect::<Vec<_>>()), 2, false),
            per.iter().filter(|x| x.nearest).count(),
            per.iter().filter(|x| !x.fails.is_empty()).count()
        );
        println!(
            "bulges, heads failing per region: {}; any region {}",
            REGIONS.iter().enumerate().map(|(g, gn)| format!("{gn} {}", per.iter().filter(|x| x.bulge_fails.contains(&g)).count())).collect::<Vec<_>>().join(", "),
            per.iter().filter(|x| !x.bulge_fails.is_empty()).count()
        );
        let med = |g: usize, which: usize, filled: bool| -> String {
            let v: Vec<f64> = per
                .iter()
                .filter_map(|x| {
                    let s = if filled { x.bulge[g].filled } else { x.bulge[g].real };
                    s.map(|s| if which == 0 { s.0 } else { s.1 })
                })
                .collect();
            if v.is_empty() {
                "-".into()
            } else {
                pyf(median(&v), 1, false)
            }
        };
        println!(
            "stand-off per region, median over heads of out / bulge (mm), on real skin; on filled skin: {}",
            REGIONS
                .iter()
                .enumerate()
                .map(|(g, gn)| format!("{gn} {} / {}; {} / {}", med(g, 0, false), med(g, 1, false), med(g, 0, true), med(g, 1, true)))
                .collect::<Vec<_>>()
                .join(", ")
        );
        println!(
            "rough skull, median signed difference (mm or degrees) [KOTOR's spread]: {}",
            ROUGH
                .iter()
                .enumerate()
                .map(|(i, k)| format!("{k} {} [{}]", pyf(npy::nanmedian(&per.iter().map(|x| x.rough[i]).collect::<Vec<_>>()), 1, true), pyf(rspread[i], 1, false)))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let heads_j: Vec<(String, J)> = names
            .iter()
            .enumerate()
            .map(|(hi, h)| {
                let x = &per[hi];
                let idx_names = |v: &[usize]| J::Strs(v.iter().map(|&pl| PLANES[pl].to_string()).collect());
                let bulge_j = J::obj(
                    REGIONS
                        .iter()
                        .enumerate()
                        .map(|(g, gn)| (*gn, J::obj(vec![("real", stats_j(x.bulge[g].real)), ("filled", stats_j(x.bulge[g].filled)), ("fail", J::Bool(x.bulge[g].fail))])))
                        .collect(),
                );
                let props_j = J::obj(PLANES.iter().zip(&b[h].props).map(|(pl, p)| (*pl, J::Floats(p.to_vec()))).collect());
                let rough_j = J::obj(ROUGH.iter().zip(x.rough).map(|(k, v)| (*k, J::Num(v))).collect());
                (
                    h.clone(),
                    J::obj(vec![
                        ("gap", gaps_j(&x.gap)),
                        ("signed", gaps_j(&x.signed)),
                        ("whole", J::Num(x.whole)),
                        ("fails", idx_names(&x.fails)),
                        ("fails_cs", idx_names(&x.fails_cs)),
                        ("cs", J::Num(x.cs)),
                        ("nearest", J::Bool(x.nearest)),
                        ("bulge", bulge_j),
                        ("bulge_fails", J::Strs(x.bulge_fails.iter().map(|&g| REGIONS[g].to_string()).collect())),
                        ("rough", rough_j),
                        ("props", props_j),
                    ]),
                )
            })
            .collect();
        all.push((name.clone(), J::Obj(heads_j)));
    }
    if let Ok(path) = std::env::var("JSON") {
        J::Obj(all).save(&PathBuf::from(path));
    }
    let _ = &cx.names;
}
