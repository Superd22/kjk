//! Reading 120, the lower lip's fullness (`compare_catalog/gaps/lowlip_full.py`).
//!
//! Usage: `r120_lowlip_full <label=build dir> ...`, env `OUT` (json), `PROOF=1`, and `KOTOR_CACHE_DIR` to read and write KOTOR's cache
//! somewhere other than `<catalog>/_kotor`.

#[path = "../lowlip_common/mod.rs"]
mod common;

use common::stats::{fixed, median, nanmedian, percentile, signed};
use common::{Frame, J, Lips, Opening, V3, XKEYS, XS};
use head_readings::io;
use std::collections::HashMap;
use std::path::PathBuf;

/// A column where KOTOR's fold lies less than this far behind the lower lip's crest is left out of KOTOR's fullness.
const NOFOLD: f64 = 2.0;

type Column = Option<(f64, f64)>;
type Columns = [Column; 5];

fn columns(z_of: impl Fn(f64) -> Vec<f64>, line: impl Fn(f64) -> f64) -> Columns {
    let mut out = [None; 5];
    for (k, &x) in XS.iter().enumerate() {
        let m = common::measure(&z_of(x), line(x)).expect("ValueError");
        out[k] = m.map(|m| (m.round, m.depth));
    }
    out
}

fn full(c: &Columns) -> [f64; 5] {
    c.map(|c| c.map_or(f64::NAN, |c| c.0))
}

fn kfull(c: &Columns) -> [f64; 5] {
    c.map(|c| match c {
        Some((r, d)) if d >= NOFOLD => r,
        _ => f64::NAN,
    })
}

/// The mean |a - b| and the signed mean over the columns both read. With `flat_missing`, a column that a misses and b reads counts as 0 in a.
fn gap(a: &[f64; 5], b: &[f64; 5], flat_missing: bool) -> Option<(f64, f64)> {
    let mut a = *a;
    if flat_missing {
        for k in 0..5 {
            if a[k].is_nan() && !b[k].is_nan() {
                a[k] = 0.0;
            }
        }
    }
    let both: Vec<usize> = (0..5)
        .filter(|&k| !a[k].is_nan() && !b[k].is_nan())
        .collect();
    if both.len() < 2 {
        return None;
    }
    let n = both.len() as f64;
    Some((
        both.iter().map(|&k| (a[k] - b[k]).abs()).sum::<f64>() / n,
        both.iter().map(|&k| a[k] - b[k]).sum::<f64>() / n,
    ))
}

struct Kotor {
    names: Vec<String>,
    columns: HashMap<String, Columns>,
    marks: HashMap<String, Option<f64>>,
    noise: HashMap<String, Option<f64>>,
    broken: Option<f64>,
}

fn cache_path() -> PathBuf {
    let dir = std::env::var("KOTOR_CACHE_DIR")
        .map_or_else(|_| common::catalog().join("_kotor"), PathBuf::from);
    dir.join("lowlip_full_kotor.json")
}

fn column_json(c: &Column) -> J {
    c.map_or(J::Null, |(r, d)| {
        J::obj(vec![("round", J::Num(r)), ("depth", J::Num(d))])
    })
}

fn columns_json(c: &Columns) -> J {
    J::obj(
        XKEYS
            .iter()
            .zip(c)
            .map(|(k, c)| (*k, column_json(c)))
            .collect(),
    )
}

impl Kotor {
    fn from_json(names: &[String], v: &serde_json::Value) -> Kotor {
        let num = |x: &serde_json::Value| x.as_f64();
        let mut k = Kotor {
            names: Vec::new(),
            columns: HashMap::new(),
            marks: HashMap::new(),
            noise: HashMap::new(),
            broken: num(&v["broken"]),
        };
        for h in names {
            let Some(c) = v["columns"].get(h) else {
                continue;
            };
            k.names.push(h.clone());
            let mut cols = [None; 5];
            for (i, key) in XKEYS.iter().enumerate() {
                let cell = &c[*key];
                cols[i] = (!cell.is_null()).then(|| {
                    (
                        cell["round"].as_f64().expect("round"),
                        cell["depth"].as_f64().expect("depth"),
                    )
                });
            }
            k.columns.insert(h.clone(), cols);
            k.marks.insert(h.clone(), num(&v["marks"][h]));
            k.noise.insert(h.clone(), num(&v["noise"][h]));
        }
        k
    }

    fn to_json(&self) -> J {
        let by_name = |m: &HashMap<String, Option<f64>>| {
            J::obj(
                self.names
                    .iter()
                    .map(|h| (h.clone(), J::opt(m[h])))
                    .collect(),
            )
        };
        J::obj(vec![
            (
                "columns",
                J::obj(
                    self.names
                        .iter()
                        .map(|h| (h.clone(), columns_json(&self.columns[h])))
                        .collect(),
                ),
            ),
            ("marks", by_name(&self.marks)),
            ("noise", by_name(&self.noise)),
            ("broken", J::opt(self.broken)),
        ])
    }
}

fn kotor_side(names: &[String], frame: &Frame, lips: &Lips) -> Kotor {
    let file = cache_path();
    if file.exists() {
        return Kotor::from_json(names, &io::json(&file));
    }
    let with_lips: Vec<String> = names.iter().filter(|h| lips.has(h)).cloned().collect();
    let cols = common::par_map(&with_lips, |h| {
        let (v, f) = common::kotor_mesh(frame, h);
        columns(|x| common::profile(&v, &f, x), |x| lips.line(h, x))
    });
    let columns: HashMap<String, Columns> = with_lips.iter().cloned().zip(cols).collect();
    let fulls: HashMap<&String, [f64; 5]> = columns.iter().map(|(h, c)| (h, kfull(c))).collect();
    let (mut marks, mut noise, mut pairs) = (HashMap::new(), HashMap::new(), Vec::new());
    for h in &with_lips {
        let v: Vec<f64> = with_lips
            .iter()
            .filter(|o| *o != h)
            .filter_map(|o| gap(&fulls[h], &fulls[o], false))
            .map(|g| g.0)
            .collect();
        pairs.extend(&v);
        marks.insert(
            h.clone(),
            if v.is_empty() {
                None
            } else {
                Some(1.0f64.max(v.iter().copied().fold(f64::INFINITY, f64::min)))
            },
        );
        let a = fulls[h];
        let any_missing = [0, 1, 3, 4].iter().any(|&k| a[k].is_nan());
        noise.insert(
            h.clone(),
            if any_missing {
                None
            } else {
                Some(((a[0] - a[4]).abs() + (a[1] - a[3]).abs()) / 2.0)
            },
        );
    }
    let broken = if pairs.is_empty() {
        None
    } else {
        Some(median(&pairs))
    };
    let k = Kotor {
        names: with_lips,
        columns,
        marks,
        noise,
        broken,
    };
    std::fs::write(&file, k.to_json().render())
        .unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    k
}

struct Row {
    columns: Columns,
    gap: Option<f64>,
    signed: Option<f64>,
    flags: Vec<String>,
    broken: Vec<String>,
}

fn join_flags(f: &[(String, Vec<String>)]) -> String {
    f.iter()
        .map(|(h, w)| format!("{h} ({})", w.join(", ")))
        .collect::<Vec<_>>()
        .join("; ")
}

fn main() {
    let frame = Frame::load();
    let opening = Opening::load();
    let lips = Lips::load();
    let ft = common::skin_triangles();
    let names = common::heads();
    let k = kotor_side(&names, &frame, &lips);
    if std::env::var("PROOF").is_ok_and(|p| !p.is_empty()) {
        let nz: Vec<f64> = k.noise.values().flatten().copied().collect();
        let mk: Vec<f64> = k.marks.values().flatten().copied().collect();
        let mid: Vec<f64> = k.columns.values().map(|c| kfull(c)[2]).collect();
        println!(
            "KOTOR: fullness median {} mm in the middle; left against right {} mm (90th percentile {}); off mark median {} mm; broken mark {} mm",
            fixed(nanmedian(&mid), 2),
            fixed(median(&nz), 2),
            fixed(percentile(&nz, 90.0), 2),
            fixed(median(&mk), 2),
            fixed(k.broken.expect("broken mark"), 2)
        );
    }
    let mut out: Vec<(String, J)> = vec![
        (
            "kotor_mark".into(),
            J::obj(
                k.names
                    .iter()
                    .map(|h| (h.clone(), J::opt(k.marks[h])))
                    .collect(),
            ),
        ),
        ("broken_mark".into(), J::opt(k.broken)),
    ];
    for arg in std::env::args().skip(1) {
        let (lab, dir) = arg.split_once('=').expect("label=build dir");
        let dir = PathBuf::from(dir);
        let todo: Vec<&String> = names
            .iter()
            .filter(|h| k.columns.contains_key(*h))
            .collect();
        let rows: Vec<Row> = common::par_map(&todo, |h| {
            let p: Vec<V3> = common::read_dir(&frame, &dir, h);
            let c = columns(|x| common::profile(&p, &ft, x), |x| opening.line(&p, x));
            let g = gap(&full(&c), &kfull(&k.columns[*h]), true);
            let mut r = Row {
                columns: c,
                gap: g.map(|g| g.0),
                signed: g.map(|g| g.1),
                flags: Vec::new(),
                broken: Vec::new(),
            };
            if let Some((g, s)) = g {
                let way = if s < 0.0 { "flatter" } else { "fuller" };
                if let Some(mark) = k.marks[*h]
                    && g > mark
                {
                    r.flags.push(format!(
                        "fullness {} mm {way} (mark {})",
                        fixed(g, 1),
                        fixed(mark, 1)
                    ));
                }
                let broken = k.broken.expect("broken mark");
                if g > broken {
                    r.broken.push(format!(
                        "fullness {} mm {way} (broken mark {})",
                        fixed(g, 1),
                        fixed(broken, 1)
                    ));
                }
            }
            r
        });
        let (mut flags, mut broken) = (Vec::new(), Vec::new());
        for (h, r) in todo.iter().zip(&rows) {
            if !r.flags.is_empty() {
                flags.push(((*h).clone(), r.flags.clone()));
            }
            if !r.broken.is_empty() {
                broken.push(((*h).clone(), r.broken.clone(), r.gap.expect("gap")));
            }
        }
        let gaps: Vec<f64> = rows.iter().filter_map(|r| r.gap).collect();
        let signeds: Vec<f64> = rows.iter().filter_map(|r| r.signed).collect();
        let summary = J::obj(vec![(
            "fullness",
            J::obj(vec![
                ("median", J::Num(median(&gaps))),
                ("off", J::Int(flags.len() as i64)),
                ("broken", J::Int(broken.len() as i64)),
            ]),
        )]);
        println!(
            "{lab}: fullness gap median {} mm, signed median {} mm (negative: flatter than KOTOR)",
            fixed(median(&gaps), 2),
            signed(median(&signeds), 2)
        );
        broken.sort_by(|a, b| b.2.total_cmp(&a.2));
        let broken_text: Vec<(String, Vec<String>)> = broken
            .iter()
            .map(|(h, w, _)| (h.clone(), w.clone()))
            .collect();
        println!(
            "  {} heads broken: {}",
            broken.len(),
            join_flags(&broken_text)
        );
        println!("  {} heads flagged: {}", flags.len(), join_flags(&flags));
        let rows_json = J::obj(
            todo.iter()
                .zip(&rows)
                .map(|(h, r)| {
                    (
                        (*h).clone(),
                        J::obj(vec![
                            ("columns", columns_json(&r.columns)),
                            ("gap", J::opt(r.gap)),
                            ("signed", J::opt(r.signed)),
                            ("flags", J::strs(&r.flags)),
                            ("broken", J::strs(&r.broken)),
                        ]),
                    )
                })
                .collect(),
        );
        out.push((lab.to_string(), rows_json));
        out.push((format!("{lab}/summary"), summary));
    }
    if let Ok(path) = std::env::var("OUT")
        && !path.is_empty()
    {
        std::fs::write(&path, J::Obj(out).render()).unwrap_or_else(|e| panic!("{path}: {e}"));
    }
}
