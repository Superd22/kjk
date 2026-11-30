//! Reading 27, the roughness of the top of the face, zone by zone, against KOTOR's own heads. It replaces makehuman_test/top_rough.py of the
//! mh-mouth worktree and takes the same arguments, the same environment and writes the same file and text.
//!
//! The reading sees the skin as the viewer shades it. Each vertex has the mean normal of its triangles, and the normal changes evenly across
//! each triangle. KOTOR's large triangles are therefore shaded as broad smooth planes, and its facet edges do not show as creases.
//! Each surface is sampled every STEP (0.7) mm, each sample with its drawn normal. At each probe, the normals within R (3) mm are fitted by a
//! field that changes evenly across the patch, and the probe's roughness is the root mean square angle between the drawn normals and that
//! field, in degrees.
//!
//! The probes are KOTOR's own skin, sampled every PROBE (1.5) mm, so every build of a head is read at the same places. On our builds each probe
//! moves to the nearest point of our skin. Probes within OPEN_KEEP (4) mm of the eye's opening are left out, and so are probes above the head's
//! hairline less 3 mm. The zones are named by place in the head frame (see `zone_of`).
//!
//! Usage: r27_top_rough <out.json> <label=full build dir> ...   (KOTOR is added as "kotor"), or
//!        r27_top_rough --table <out.json> [ref label] [labels...] to print the tables again from a saved reading.
//! BAR_STRIP (the brow bar's strip, off in the scorecard) is not ported: the binary stops when it is set to anything but 0.

#[path = "../rough_common/mod.rs"]
mod common;

use std::collections::HashMap;
use std::path::PathBuf;

use common::*;

const ZONES: [&str; 5] = ["upper lid skin", "lower lid skin", "brow", "glabella", "forehead"];

struct Params {
    step: f64,
    probe: f64,
    r: f64,
    open_keep: f64,
    ratio: f64,
}

impl Params {
    fn from_env() -> Self {
        Self {
            step: env_f64("STEP", 0.7),
            probe: env_f64("PROBE", 1.5),
            r: env_f64("R", 3.0),
            open_keep: env_f64("OPEN_KEEP", 4.0),
            ratio: env_f64("RATIO", 1.5),
        }
    }
}

/// The zone of a point in the head frame (mm, the eyes' line at y = 0, the eyes' centres about 31.5 mm from the middle), or None.
/// Upper lid skin: 15 to 50 mm from the middle, from the eyes' line to 11 mm over it. Lower lid skin: 15 to 50 mm from the middle, from
/// 20 mm under the eyes' line to the line. Brow: 13 to 55 mm from the middle, from 11 to 28 mm over the line. Glabella: within 13 mm of the
/// middle, from 4 to 30 mm over the line. Forehead: within 55 mm of the middle, from 28 mm over the line up to the hairline. The first of
/// these, in the order glabella, upper lid, lower lid, brow, forehead, that holds the point is its zone.
fn zone_of(p: V3) -> Option<usize> {
    let (x, y) = (p[0].abs(), p[1]);
    if x < 13.0 && y > 4.0 && y < 30.0 {
        Some(3)
    } else if (15.0..50.0).contains(&x) && (0.0..11.0).contains(&y) {
        Some(0)
    } else if (15.0..50.0).contains(&x) && (-20.0..0.0).contains(&y) {
        Some(1)
    } else if (13.0..55.0).contains(&x) && (11.0..28.0).contains(&y) {
        Some(2)
    } else if x < 55.0 && y >= 28.0 {
        Some(4)
    } else {
        None
    }
}

/// The samples of the face's front: within 62 mm of the middle, over 26 mm under the eyes' line and in front of 15 mm behind it.
fn front(s: Samples) -> (Vec<V3>, Vec<V3>) {
    let (mut p, mut n) = (Vec::new(), Vec::new());
    for (q, m) in s.p.into_iter().zip(s.n) {
        if q[0].abs() < 62.0 && q[1] > -26.0 && q[2] > -15.0 {
            p.push(q);
            n.push(m);
        }
    }
    (p, n)
}

/// The height over the eyes' line of head h's hairline at x. A head with no hairline file takes the median of the others, and a bald head
/// (a file with no points) is cut nowhere.
struct HairlineOf {
    own: Option<Option<Hairline>>,
    others: Vec<Hairline>,
}

impl HairlineOf {
    fn new(h: &str) -> Self {
        let own = Hairline::load(h);
        let others = if own.is_none() { Hairline::all() } else { Vec::new() };
        Self { own, others }
    }

    fn at(&self, x: f64) -> f64 {
        match &self.own {
            Some(Some(l)) => l.at(x),
            Some(None) => f64::INFINITY,
            None => median(&self.others.iter().map(|l| l.at(x)).collect::<Vec<_>>()),
        }
    }
}

type Row = Vec<(String, [Option<f64>; 5])>;

fn read_head(h: &str, srcs: &[(String, PathBuf)], meshes: &HashMap<PathBuf, Mesh>, frame: &Frame, pa: &Params) -> Row {
    let (kv, kt) = kotor(h);
    let (ks, kn) = front(sample(&kv, &kt, pa.step, None));
    let probes: Vec<V3> = thin(&ks, pa.probe).into_iter().map(|i| ks[i]).collect();
    let first = &srcs[0].1;
    let vref: Vec<V3> = f32_points(&first.join(format!("{h}.full.bin"))).into_iter().map(|p| frame.local(p)).collect();
    let op = opening(&vref, &meshes[first]);
    let optree = KdTree::new(&op);
    let hair = HairlineOf::new(h);
    let mut pr = Vec::new();
    let mut z = Vec::new();
    for p in probes {
        if optree.nearest(p).1 > pa.open_keep
            && p[1] < hair.at(p[0]) - 3.0
            && let Some(k) = zone_of(p)
        {
            pr.push(p);
            z.push(k);
        }
    }
    let zone_means = |r: &[f64]| -> [Option<f64>; 5] {
        let mut out = [None; 5];
        for (k, o) in out.iter_mut().enumerate() {
            let v: Vec<f64> = r.iter().zip(&z).filter(|&(_, &zk)| zk == k).map(|(&x, _)| x).collect();
            if v.len() > 3 {
                *o = Some(nanmean(&v));
            }
        }
        out
    };
    let mut row: Row = vec![("kotor".into(), zone_means(&rough(&ks, &kn, &pr, pa.r, 200, false)))];
    for (lab, bdir) in srcs {
        let mesh = &meshes[bdir];
        let v: Vec<V3> = f32_points(&bdir.join(format!("{h}.full.bin"))).into_iter().map(|p| frame.local(p)).collect();
        let f: Vec<[usize; 3]> = mesh.tris.iter().filter(|t| t.iter().all(|&i| mesh.skin[i])).copied().collect();
        let (s, sn) = front(sample(&v, &f, pa.step, None));
        // each probe moves to the nearest point of our skin
        let tree = KdTree::new(&s);
        let moved: Vec<V3> = pr.iter().map(|&p| s[tree.nearest(p).0]).collect();
        row.push((lab.clone(), zone_means(&rough(&s, &sn, &moved, pa.r, 200, false))));
    }
    row
}

fn cell(x: Option<f64>) -> String {
    x.map_or_else(|| "-".to_string(), |v| fixed(v, 3))
}

fn value(rows: &[(String, Row)], h: usize, lab: &str, k: usize) -> Option<f64> {
    rows[h].1.iter().find(|(l, _)| l == lab).and_then(|(_, v)| v[k])
}

/// The medians, and per zone the heads rougher than KOTOR, than ref, and than both, by RATIO times. A head fails on roughness only where it
/// is rougher than both KOTOR and viewer 2 (ref).
fn tables(rows: &[(String, Row)], labs: &[String], reference: &str, pa: &Params) {
    println!("\nShading roughness (degrees, within {} mm), median over the heads", pystr(pa.r));
    println!("| Zone | {} |", labs.join(" | "));
    println!("{}|", "|---".repeat(labs.len() + 1));
    for (k, zn) in ZONES.iter().enumerate() {
        let cells: Vec<String> = labs
            .iter()
            .map(|lab| {
                let v: Vec<f64> = (0..rows.len())
                    .filter_map(|h| match (value(rows, h, lab, k), value(rows, h, "kotor", k)) {
                        (Some(a), Some(_)) => Some(a),
                        _ => None,
                    })
                    .collect();
                fixed(if v.is_empty() { f64::NAN } else { median(&v) }, 3)
            })
            .collect();
        println!("| {zn} | {} |", cells.join(" | "));
    }
    let ratio = pystr(pa.ratio);
    println!("\nHeads rougher than KOTOR by {ratio} times / rougher than {reference} by {ratio} times / rougher than both (the fail count)");
    println!("| Zone | {} |", labs[1..].join(" | "));
    println!("{}|", "|---".repeat(labs.len()));
    for (k, zn) in ZONES.iter().enumerate() {
        let mut cells = Vec::new();
        let mut n = 0;
        for lab in &labs[1..] {
            let (mut a_n, mut b_n, mut both) = (0, 0, 0);
            n = 0;
            for h in 0..rows.len() {
                let (Some(x), Some(kk)) = (value(rows, h, lab, k), value(rows, h, "kotor", k)) else { continue };
                n += 1;
                let a = x > pa.ratio * kk;
                let b = value(rows, h, reference, k).is_some_and(|rf| x > pa.ratio * rf);
                a_n += a as usize;
                b_n += b as usize;
                both += (a && b) as usize;
            }
            cells.push(format!("{a_n} / {b_n} / {both}"));
        }
        println!("| {zn} | {} |   ({n} heads)", cells.join(" | "));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: r27_top_rough <out.json> <label=full build dir> ...   or   --table <out.json> [ref label] [labels...]");
        std::process::exit(2);
    }
    if env_f64("BAR_STRIP", 0.0) != 0.0 {
        eprintln!("BAR_STRIP is not ported to the Rust reading; run top_rough.py for it");
        std::process::exit(2);
    }
    let pa = Params::from_env();
    if args[1] == "--table" {
        let d = read_saved(&PathBuf::from(&args[2]));
        let rows_j = d["rows"].as_object().expect("rows");
        let reference = args.get(3).cloned().unwrap_or_else(|| "viewer2".into());
        let first = rows_j.values().next().expect("a head").as_object().expect("a row");
        let labs: Vec<String> = std::iter::once("kotor".to_string())
            .chain(if args.len() > 4 { args[4..].to_vec() } else { first.keys().filter(|l| *l != "kotor").cloned().collect() })
            .collect();
        let rows: Vec<(String, Row)> = rows_j
            .iter()
            .map(|(h, r)| {
                let row = r
                    .as_object()
                    .expect("a row")
                    .iter()
                    .map(|(lab, v)| {
                        let mut a = [None; 5];
                        for (k, x) in v.as_array().expect("zone values").iter().enumerate() {
                            a[k] = x.as_f64();
                        }
                        (lab.clone(), a)
                    })
                    .collect();
                (h.clone(), row)
            })
            .collect();
        tables(&rows, &labs, &reference, &pa);
        return;
    }
    let out_f = &args[1];
    let srcs: Vec<(String, PathBuf)> = args[2..]
        .iter()
        .map(|a| {
            let (l, d) = a.split_once('=').unwrap_or_else(|| panic!("{a} is not label=dir"));
            (l.to_string(), PathBuf::from(d))
        })
        .collect();
    let frame = Frame::load();
    let mut meshes = HashMap::new();
    for (_, d) in &srcs {
        meshes.entry(d.clone()).or_insert_with(|| load_mesh(d));
    }
    let theads: Vec<String> =
        heads().into_iter().filter(|h| data().join("top_face_v4_inputs/link9/targets_l").join(format!("{h}_target.obj")).exists()).collect();
    let rows: Vec<(String, Row)> = par_map(theads.len(), |i| (theads[i].clone(), read_head(&theads[i], &srcs, &meshes, &frame, &pa)));
    let mut json = format!("{{\"zones\": [{}], \"R\": {}, \"rows\": {{\n", ZONES.iter().map(|z| json_str(z)).collect::<Vec<_>>().join(", "), json_num(pa.r));
    for (n, (h, row)) in rows.iter().enumerate() {
        println!("{h} {}", row.iter().map(|(lab, v)| format!("{lab}:{}", v.iter().map(|&x| cell(x)).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(" "));
        let cols: Vec<String> =
            row.iter().map(|(lab, v)| format!("{}: [{}]", json_str(lab), v.iter().map(|&x| json_opt(x)).collect::<Vec<_>>().join(", "))).collect();
        json += &format!("{}: {{{}}}{}\n", json_str(h), cols.join(", "), if n + 1 < rows.len() { "," } else { "" });
    }
    json += "}}\n";
    std::fs::write(out_f, json).unwrap_or_else(|e| panic!("{out_f}: {e}"));
    let mut labs = vec!["kotor".to_string()];
    labs.extend(srcs.iter().map(|s| s.0.clone()));
    tables(&rows, &labs, &srcs[0].0, &pa);
}
