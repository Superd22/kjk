//! Reading 129, the upper lip pulled up under the nose. Seen from the side, the upper lip of a broken head runs straight up from the line
//! between the lips into the nose, so the lip is short and its roll is gone, and the dark skin under the nose shows where the lip should be.
//!
//! On each of three columns (x of -5, 0 and 5 mm), the middle profile gives the nose's base (the point deepest behind the line from the
//! nose's tip to the line between the lips), the line between the lips and the upper lip's crest (the point furthest in front of the line
//! from the nose's base to the line between the lips), as readings 120 and 126 find them. The upper lip's height is the nose's base's
//! height above the line between the lips. The upper lip's roll is how far its crest stands in front of the line from the nose's base to
//! the line between the lips. A head's values are the means over the columns that read.
//!
//! Each measure's mark follows readings 120 and 126. A head is off when its gap to its own KOTOR head is larger than the gap from that
//! KOTOR head to the nearest other KOTOR head, with a floor (1 mm for the height, 0.5 mm for the roll). It is broken when the gap is larger
//! than the median gap between two KOTOR heads. Only the lip that is too short or too flat is flagged, since that is the fault.
//!
//! Usage: `r129_upper_lip <label=build dir> ...`, env `OUT` (json), and `KOTOR_CACHE_DIR` to read and write KOTOR's cache somewhere other
//! than `<catalog>/_kotor`.

#[path = "../lowlip_common/mod.rs"]
mod common;

use common::stats::{fixed, median};
use common::{Frame, J, Lips, Opening, V3, ys};
use head_readings::io;
use std::collections::HashMap;
use std::path::PathBuf;

const COLS: [f64; 3] = [-5.0, 0.0, 5.0];
const NAMES: [&str; 2] = ["height", "roll"];
const FLOOR: [f64; 2] = [1.0, 0.5];

type Two = [Option<f64>; 2];

/// The upper lip's height and roll on one column's profile, or None when its landmarks cannot be found.
fn lip(z: &[f64], line_y: f64) -> Option<[f64; 2]> {
    let l = std::panic::catch_unwind(|| common::landmarks(z, line_y)).ok()?.ok()?;
    let (ul, line) = (l.upper_lip, l.line);
    // the nose's base as landmarks() finds it: the point deepest behind the line from the tip to the line between the lips
    let tip = (0..common::YS_LEN)
        .filter(|&i| (-60.0..=-20.0).contains(&ys(i)) && !z[i].is_nan())
        .max_by(|&a, &b| z[a].total_cmp(&z[b]))?;
    let tip = [ys(tip), z[tip]];
    let mut base: Option<([f64; 2], f64)> = None;
    for (i, &zi) in z.iter().enumerate() {
        if !(ys(i) > line[0] && ys(i) < tip[0]) || zi.is_nan() {
            continue;
        }
        let t = (ys(i) - tip[0]) / (line[0] - tip[0]);
        let depth = tip[1] + t * (line[1] - tip[1]) - zi;
        if base.is_none_or(|(_, d)| depth > d) {
            base = Some(([ys(i), zi], depth));
        }
    }
    let base = base?.0;
    let t = (ul[0] - base[0]) / (line[0] - base[0]);
    let roll = ul[1] - (base[1] + t * (line[1] - base[1]));
    Some([base[0] - line[0], roll])
}

fn head_values(z_of: impl Fn(f64) -> Vec<f64>, line: impl Fn(f64) -> f64) -> Two {
    let got: Vec<[f64; 2]> = COLS.iter().filter_map(|&x| lip(&z_of(x), line(x))).collect();
    if got.len() < 2 {
        return [None, None];
    }
    let n = got.len() as f64;
    [Some(got.iter().map(|g| g[0]).sum::<f64>() / n), Some(got.iter().map(|g| g[1]).sum::<f64>() / n)]
}

struct Kotor {
    values: HashMap<String, Two>,
    marks: HashMap<String, Two>,
    broken: Two,
}

fn cache_path() -> PathBuf {
    let dir = std::env::var("KOTOR_CACHE_DIR").map_or_else(|_| common::catalog().join("_kotor"), PathBuf::from);
    dir.join("upper_lip_kotor.json")
}

fn two_json(t: &Two) -> J {
    J::obj(NAMES.iter().zip(t).map(|(k, v)| (*k, J::opt(*v))).collect())
}

fn two_from(v: &serde_json::Value) -> Two {
    [v[NAMES[0]].as_f64(), v[NAMES[1]].as_f64()]
}

fn kotor_side(names: &[String], frame: &Frame, lips: &Lips) -> Kotor {
    let file = cache_path();
    if file.exists() {
        let v = io::json(&file);
        let read = |key: &str| -> HashMap<String, Two> { names.iter().filter_map(|h| v[key].get(h).map(|x| (h.clone(), two_from(x)))).collect() };
        return Kotor { values: read("values"), marks: read("marks"), broken: two_from(&v["broken"]) };
    }
    let with: Vec<String> = names.iter().filter(|h| lips.has(h)).cloned().collect();
    let vals = common::par_map(&with, |h| {
        let (v, f) = common::kotor_mesh(frame, h);
        head_values(|x| common::profile(&v, &f, x), |x| lips.line(h, x))
    });
    let values: HashMap<String, Two> = with.iter().cloned().zip(vals).collect();
    let mut marks = HashMap::new();
    let mut pairs: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
    for h in &with {
        let mut m = [None, None];
        for k in 0..2 {
            let Some(a) = values[h][k] else { continue };
            let gaps: Vec<f64> = with.iter().filter(|o| *o != h).filter_map(|o| values[o][k]).map(|b| (a - b).abs()).collect();
            pairs[k].extend(&gaps);
            if !gaps.is_empty() {
                m[k] = Some(FLOOR[k].max(gaps.iter().copied().fold(f64::INFINITY, f64::min)));
            }
        }
        marks.insert(h.clone(), m);
    }
    let broken = [0, 1].map(|k| (!pairs[k].is_empty()).then(|| median(&pairs[k])));
    let j = J::obj(vec![
        ("values", J::obj(with.iter().map(|h| (h.clone(), two_json(&values[h]))).collect())),
        ("marks", J::obj(with.iter().map(|h| (h.clone(), two_json(&marks[h]))).collect())),
        ("broken", two_json(&broken)),
    ]);
    std::fs::write(&file, j.render()).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    Kotor { values, marks, broken }
}

fn main() {
    let frame = Frame::load();
    let opening = Opening::load();
    let lips = Lips::load();
    let ft = common::skin_triangles();
    let names = common::heads();
    let k = kotor_side(&names, &frame, &lips);
    let kv: Vec<f64> = k.values.values().filter_map(|t| t[0]).collect();
    let kr: Vec<f64> = k.values.values().filter_map(|t| t[1]).collect();
    println!(
        "KOTOR: upper lip height median {} mm, roll median {} mm; broken marks {} mm and {} mm",
        fixed(median(&kv), 1),
        fixed(median(&kr), 2),
        fixed(k.broken[0].unwrap_or(f64::NAN), 2),
        fixed(k.broken[1].unwrap_or(f64::NAN), 2)
    );
    let mut out: Vec<(String, J)> = vec![("broken_mark".into(), two_json(&k.broken))];
    for arg in std::env::args().skip(1) {
        let (lab, dir) = arg.split_once('=').expect("label=build dir");
        let dir = PathBuf::from(dir);
        let todo: Vec<&String> = names.iter().filter(|h| k.values.contains_key(*h)).collect();
        let rows: Vec<(Two, Vec<String>, Vec<String>)> = common::par_map(&todo, |h| {
            let p: Vec<V3> = common::read_dir(&frame, &dir, h);
            let ours = head_values(|x| common::profile(&p, &ft, x), |x| opening.line(&p, x));
            let (mut flags, mut broken) = (Vec::new(), Vec::new());
            for kk in 0..2 {
                let (Some(a), Some(b)) = (ours[kk], k.values[*h][kk]) else { continue };
                // only the lip that is too short or too flat
                let short = b - a;
                if short <= 0.0 {
                    continue;
                }
                let what = if kk == 0 { "upper lip shorter" } else { "upper lip's roll flatter" };
                if let Some(m) = k.marks[*h][kk]
                    && short > m
                {
                    flags.push(format!("{what} by {} mm (mark {})", fixed(short, 1), fixed(m, 1)));
                }
                if let Some(m) = k.broken[kk]
                    && short > m
                {
                    broken.push(format!("{what} by {} mm (broken mark {})", fixed(short, 1), fixed(m, 1)));
                }
            }
            (ours, flags, broken)
        });
        let join = |pick: &dyn Fn(&(Two, Vec<String>, Vec<String>)) -> &Vec<String>| -> (usize, String) {
            let v: Vec<String> = todo.iter().zip(&rows).filter(|(_, r)| !pick(r).is_empty()).map(|(h, r)| format!("{h} ({})", pick(r).join(", "))).collect();
            (v.len(), v.join("; "))
        };
        let (nb, tb) = join(&|r| &r.2);
        let (nf, tf) = join(&|r| &r.1);
        let hs: Vec<f64> = rows.iter().filter_map(|r| r.0[0]).collect();
        println!("{lab}: upper lip height median {} mm", fixed(median(&hs), 1));
        println!("  {nb} heads broken: {tb}");
        println!("  {nf} heads flagged: {tf}");
        let rows_json = J::obj(
            todo.iter()
                .zip(&rows)
                .map(|(h, r)| {
                    (
                        (*h).clone(),
                        J::obj(vec![("ours", two_json(&r.0)), ("kotor", two_json(&k.values[*h])), ("flags", J::strs(&r.1)), ("broken", J::strs(&r.2))]),
                    )
                })
                .collect(),
        );
        out.push((
            format!("{lab}/summary"),
            J::obj(vec![("upper lip", J::obj(vec![("median", J::Num(median(&hs))), ("off", J::Int(nf as i64)), ("broken", J::Int(nb as i64))]))]),
        ));
        out.push((lab.to_string(), rows_json));
    }
    if let Ok(path) = std::env::var("OUT")
        && !path.is_empty()
    {
        std::fs::write(&path, J::Obj(out).render()).unwrap_or_else(|e| panic!("{path}: {e}"));
    }
}
