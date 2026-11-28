//! Reading 126, the lower lip's forward reach (`compare_catalog/gaps/lowlip_reach.py`).
//!
//! Usage: `r126_lowlip_reach <label=build dir> ...`, env `OUT` (json), `PROOF=1`, and `KOTOR_CACHE_DIR` to read and write KOTOR's cache
//! somewhere other than `<catalog>/_kotor`.

#[path = "../lowlip_common/mod.rs"]
mod common;

use common::stats::{fixed, mean, median, percentile, signed};
use common::{Frame, J, Lips, Opening, V3, XKEYS, XS};
use head_readings::io;
use std::collections::HashMap;
use std::path::PathBuf;

type Columns = [Option<f64>; 5];

/// How far the lower lip's crest stands behind the upper lip's crest on each column. A column whose landmarks cannot be found reads None.
fn columns(z_of: impl Fn(f64) -> Vec<f64>, line: impl Fn(f64) -> f64) -> Columns {
    let mut out = [None; 5];
    for (k, &x) in XS.iter().enumerate() {
        out[k] = common::measure(&z_of(x), line(x))
            .ok()
            .flatten()
            .map(|m| m.set_back);
    }
    out
}

/// The mean of a - b over the columns both read, or None under two.
fn gap(a: &Columns, b: &Columns) -> Option<f64> {
    let d: Vec<f64> = (0..5).filter_map(|k| Some(a[k]? - b[k]?)).collect();
    (d.len() >= 2).then(|| mean(&d))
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
    dir.join("lowlip_reach_kotor.json")
}

fn columns_json(c: &Columns) -> J {
    J::obj(XKEYS.iter().zip(c).map(|(k, c)| (*k, J::opt(*c))).collect())
}

impl Kotor {
    fn from_json(names: &[String], v: &serde_json::Value) -> Kotor {
        let mut k = Kotor {
            names: Vec::new(),
            columns: HashMap::new(),
            marks: HashMap::new(),
            noise: HashMap::new(),
            broken: v["broken"].as_f64(),
        };
        for h in names {
            let Some(c) = v["columns"].get(h) else {
                continue;
            };
            k.names.push(h.clone());
            let mut cols = [None; 5];
            for (i, key) in XKEYS.iter().enumerate() {
                cols[i] = c[*key].as_f64();
            }
            k.columns.insert(h.clone(), cols);
            k.marks.insert(h.clone(), v["marks"][h].as_f64());
            k.noise.insert(h.clone(), v["noise"][h].as_f64());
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
    let (mut marks, mut noise, mut pairs) = (HashMap::new(), HashMap::new(), Vec::new());
    for h in &with_lips {
        let v: Vec<f64> = with_lips
            .iter()
            .filter(|o| *o != h)
            .filter_map(|o| gap(&columns[h], &columns[o]))
            .map(f64::abs)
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
        let side = |s: f64| -> Vec<f64> {
            [5.0, 10.0]
                .iter()
                .filter_map(|x| columns[h][XS.iter().position(|&c| c == s * x).expect("column")])
                .collect()
        };
        let (right, left) = (side(1.0), side(-1.0));
        noise.insert(
            h.clone(),
            if right.is_empty() || left.is_empty() {
                None
            } else {
                Some((mean(&right) - mean(&left)).abs())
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
        println!(
            "KOTOR: left half against right {} mm (90th percentile {}); off mark median {} mm; broken mark {} mm",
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
            let g = gap(&c, &k.columns[*h]);
            let mut r = Row {
                columns: c,
                signed: g,
                flags: Vec::new(),
                broken: Vec::new(),
            };
            if let Some(g) = g {
                let way = if g < 0.0 {
                    "too far forward"
                } else {
                    "too far back"
                };
                if let Some(mark) = k.marks[*h]
                    && g.abs() > mark
                {
                    r.flags.push(format!(
                        "lower lip {} mm {way} (mark {})",
                        fixed(g.abs(), 1),
                        fixed(mark, 1)
                    ));
                }
                let broken = k.broken.expect("broken mark");
                if g.abs() > broken {
                    r.broken.push(format!(
                        "lower lip {} mm {way} (broken mark {})",
                        fixed(g.abs(), 1),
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
                broken.push(((*h).clone(), r.broken.clone(), r.signed.expect("signed")));
            }
        }
        let signeds: Vec<f64> = rows.iter().filter_map(|r| r.signed).collect();
        let absolute: Vec<f64> = signeds.iter().map(|s| s.abs()).collect();
        let summary = J::obj(vec![(
            "reach",
            J::obj(vec![
                ("median", J::Num(median(&absolute))),
                ("off", J::Int(flags.len() as i64)),
                ("broken", J::Int(broken.len() as i64)),
            ]),
        )]);
        println!(
            "{lab}: reach gap median {} mm, signed median {} mm (negative: too far forward)",
            fixed(median(&absolute), 2),
            signed(median(&signeds), 2)
        );
        broken.sort_by(|a, b| a.2.total_cmp(&b.2));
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
