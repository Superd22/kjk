//! Reading 116, the skin roughness of the whole head, zone by zone, against KOTOR's own heads. It replaces makehuman_test/skin_rough.py of the
//! skin-smooth-2 worktree and takes the same arguments, the same environment and writes the same file and text.
//!
//! The reading sees the skin as the viewer shades it: each vertex has the mean normal of its triangles (welded across the layout's seams),
//! and the normal changes evenly across each triangle. At each probe, the drawn normals within R mm are fitted by a field that changes
//! evenly across the patch, and the probe's roughness is the root mean square angle between the drawn normals and that field, in degrees.
//! It reads at two sizes: R_FINE (3) mm for small creases, and R_BROAD (7) mm for the shallow dents and ridges 8 to 20 mm across. A zone's
//! value is the mean, and the median, over its probes.
//!
//! The zones are given on the shared base's merged vertices (`base_zones`). A sample of our skin takes the zone of its vertex (a finer
//! triangle's new vertex, its parent's), and a sample of KOTOR's skin the zone of the nearest vertex of our build of that head. Left out
//! everywhere: the hidden insides, the ear's flap and the skin within OPEN_KEEP (4) mm of the eye's opening. On KOTOR's haired heads
//! (decision 71's list), the skull zones are not read, and the forehead is read only below the hairline less 3 mm. On every KOTOR head, the
//! samples more than OFF_SKIN (6) mm from our build of that head are left out, because they are modelled hair, a cap or a beard.
//!
//! Usage: r116_skin_rough <out.json> <label=full build dir> ...   (KOTOR is read as "kotor")
//!        r116_skin_rough --table <out.json> [labels...]
//! Environment: STEP, PROBE, R_FINE, R_BROAD, OPEN_KEEP, MARGIN, OFF_SKIN, RATIO and PCT as in skin_rough.py; HEADS (comma separated),
//! KOTOR_FROM (an earlier out.json that gives KOTOR's rows), PROCS (the threads), SAVE_VERTS (a folder for each build's per-vertex
//! roughness, <dir>/<label>/<head>.npy, R_BROAD then R_FINE).

#[path = "../rough_common/mod.rs"]
mod common;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use common::*;
use head_readings::io;

const ZONES: [&str; 14] = [
    "forehead",
    "brows",
    "temple",
    "side of the skull",
    "top of the skull",
    "back of the skull",
    "round the eye",
    "cheek",
    "jaw",
    "chin",
    "round the mouth",
    "nose",
    "neck",
    "under the eye",
];
const SKULL_ZONES: [usize; 4] = [2, 3, 4, 5];
/// The zones of plain skin, where KOTOR is smooth: forehead, temple, side, top and back of the skull, cheek, jaw, chin and neck.
const SKIN_ZONES: [usize; 9] = [0, 2, 3, 4, 5, 7, 8, 9, 12];
const SIZES: [&str; 4] = ["fine_med", "broad_med", "fine", "broad"];

struct Params {
    step: f64,
    probe: f64,
    r_fine: f64,
    r_broad: f64,
    open_keep: f64,
    margin: f64,
    off_skin: f64,
    ratio: f64,
    pct: f64,
}

impl Params {
    fn from_env() -> Self {
        Self {
            step: env_f64("STEP", 1.0),
            probe: env_f64("PROBE", 2.0),
            r_fine: env_f64("R_FINE", 3.0),
            r_broad: env_f64("R_BROAD", 7.0),
            open_keep: env_f64("OPEN_KEEP", 4.0),
            margin: env_f64("MARGIN", 6.0),
            off_skin: env_f64("OFF_SKIN", 6.0),
            ratio: env_f64("RATIO", 1.3),
            pct: env_f64("PCT", 75.0),
        }
    }
}

/// One build's reading of a head: per size, the value of each of the 14 zones (None where a zone has 5 probes or fewer).
#[derive(Clone)]
struct Reads {
    broad: Vec<Option<f64>>,
    fine: Vec<Option<f64>>,
    broad_med: Vec<Option<f64>>,
    fine_med: Vec<Option<f64>>,
}

impl Reads {
    fn size(&self, name: &str) -> &[Option<f64>] {
        match name {
            "broad" => &self.broad,
            "fine" => &self.fine,
            "broad_med" => &self.broad_med,
            "fine_med" => &self.fine_med,
            _ => unreachable!(),
        }
    }
}

type Row = Vec<(String, Reads)>;

// ---------- the zones of the shared base ----------

/// The base's world positions, the merged vertices' first copies, and their group.
struct Base {
    first: Vec<usize>,
    group: Vec<usize>,
    /// Each of the 4,750 vertices' zone in the base's own naming.
    zone_names: Vec<String>,
    world: Vec<V3>,
}

fn load_base() -> Base {
    let manifest = io::json(&need(input().join("manifest.json")));
    let names: Vec<String> = manifest["zones"].as_array().expect("zones").iter().map(|z| z.as_str().expect("a zone name").to_string()).collect();
    let z = io::u8s(&need(input().join("zone.bin")));
    let world = f32_points(&need(web().join("base.bin")));
    assert_eq!(world.len(), 4750, "base.bin has {} points", world.len());
    let e = io::f64s(&need(input().join("base_eyes.bin")));
    let eyes = [[e[0], e[1], e[2]], [e[3], e[4], e[5]]];
    let skin: Vec<bool> = io::u8s(&need(input().join("skin.bin"))).iter().map(|&b| b != 0).collect();
    let lm = io::u32s(&need(input().join("landmarks.bin")));
    let (ey, ez) = ((eyes[0][1] + eyes[1][1]) / 2.0, (eyes[0][2] + eyes[1][2]) / 2.0);
    let chin_y = lm.iter().map(|&i| world[i as usize][1]).fold(f64::INFINITY, f64::min);
    let mut out: Vec<String> = z.iter().map(|&k| if k > 0 { names[k as usize - 1].clone() } else { String::new() }).collect();
    // each rule takes only the vertices still without a zone
    for (i, b) in world.iter().enumerate() {
        if !out[i].is_empty() {
            continue;
        }
        let near_eye = dist(*b, eyes[0]).min(dist(*b, eyes[1]));
        out[i] = if near_eye < 0.014 {
            "eye area"
        } else if b[1] < chin_y - 0.01 {
            "neck"
        } else if b[0].abs() > 0.062 && b[1] < ey + 0.01 && b[2] < ez - 0.05 {
            "ears and sides"
        } else {
            "skull and back"
        }
        .to_string();
    }
    for (i, s) in skin.iter().enumerate() {
        if !s {
            out[i] = "hidden".to_string();
        }
    }
    let first = io::u32s(&need(input().join("first.bin"))).iter().map(|&i| i as usize).collect();
    let group = io::u32s(&need(input().join("group.bin"))).iter().map(|&i| i as usize).collect();
    Base { first, group, zone_names: out, world }
}

/// Each merged vertex's zone index in ZONES, or -1 for skin that is not read (the ear's flap, the hidden insides).
fn base_zones(base: &Base, frame: &Frame, pa: &Params) -> Vec<i32> {
    let n0 = base.first.len();
    let zs: Vec<&str> = base.first.iter().map(|&i| base.zone_names[i].as_str()).collect();
    let b: Vec<V3> = base.first.iter().map(|&i| frame.local(base.world[i])).collect();
    let ear: Vec<bool> = b.iter().map(|p| p[0].abs() > 50.0 && p[1] > -45.0 && p[1] < 22.0 && p[2] > -118.0 && p[2] < -62.0).collect();
    let mut out = vec![-1i32; n0];
    for i in 0..n0 {
        out[i] = match zs[i] {
            "forehead" => 0,
            "brows" => 1,
            "around the eyes" | "eye area" => 6,
            "cheeks" => 7,
            "jaw" => 8,
            "chin" => 9,
            "mouth" => 10,
            "nose" => 11,
            "neck" => 12,
            _ => out[i],
        };
    }
    let skull_or_ear = |z: &str| z == "skull and back" || z == "ears and sides";
    for i in 0..n0 {
        let (x, y, z) = (b[i][0].abs(), b[i][1], b[i][2]);
        if (skull_or_ear(zs[i]) || zs[i] == "forehead") && y > 0.0 && y < 45.0 && z > -55.0 && z < -8.0 && x > 38.0 {
            out[i] = 2;
        }
        if skull_or_ear(zs[i]) && y > -10.0 && y < 60.0 && z <= -55.0 && z > -120.0 && x > 45.0 && !ear[i] {
            out[i] = 3;
        }
        if skull_or_ear(zs[i]) && y >= 60.0 && out[i] < 0 {
            out[i] = 4;
        }
        if skull_or_ear(zs[i]) && z <= -120.0 && y > -50.0 && y < 60.0 {
            out[i] = 5;
        }
        // the skin below the ear and behind the jaw reads with the jaw
        if skull_or_ear(zs[i]) && (-65.0..=-35.0).contains(&y) && z > -112.0 && z < -75.0 && x > 30.0 && !ear[i] {
            out[i] = 8;
        }
        if ear[i] || zs[i] == "hidden" {
            out[i] = -1;
        }
    }
    // the skin zones leave out the skin within MARGIN mm of a feature's own edges (the nose, the mouth, the eye's own area, the ear's flap),
    // which are deliberate turns and would read as roughness
    let feat: Vec<V3> = (0..n0).filter(|&i| matches!(zs[i], "nose" | "mouth" | "eye area") || ear[i]).map(|i| b[i]).collect();
    let ftree = KdTree::new(&feat);
    for i in 0..n0 {
        if SKIN_ZONES.contains(&(out[i].max(0) as usize)) && out[i] >= 0 && ftree.nearest(b[i]).1 < pa.margin {
            out[i] = -1;
        }
    }
    // the skin under the eye: the part of "round the eye" more than 8 mm below the eye's middle, clear of the nose by MARGIN and of the eye's
    // own area by 3 mm, and in front of the socket's lining behind the eyeball (z over -4 mm)
    let nose: Vec<V3> = (0..n0).filter(|&i| zs[i] == "nose").map(|i| b[i]).collect();
    let eye_area: Vec<V3> = (0..n0).filter(|&i| zs[i] == "eye area").map(|i| b[i]).collect();
    let (ntree, etree) = (KdTree::new(&nose), KdTree::new(&eye_area));
    for i in 0..n0 {
        if zs[i] == "around the eyes" && b[i][1] < -8.0 && b[i][2] > -4.0 && ntree.nearest(b[i]).1 > pa.margin && etree.nearest(b[i]).1 > 3.0 {
            out[i] = 13;
        }
    }
    out
}

// ---------- our meshes and KOTOR's ----------

/// The triangles on welded vertices: copies at one place (the layout's seams) become one vertex, the one of the lowest index, as the
/// viewer welds their normals.
fn weld(v: &[V3], t: &[[usize; 3]]) -> Vec<[usize; 3]> {
    let mut first_of: FxMap<(i64, i64, i64), usize> = FxMap::default();
    let key = |p: &V3| ((p[0] * 1e4).round_ties_even() as i64, (p[1] * 1e4).round_ties_even() as i64, (p[2] * 1e4).round_ties_even() as i64);
    for (i, p) in v.iter().enumerate() {
        first_of.entry(key(p)).or_insert(i);
    }
    let map: Vec<usize> = v.iter().map(|p| first_of[&key(p)]).collect();
    t.iter().map(|tri| [map[tri[0]], map[tri[1]], map[tri[2]]]).collect()
}

/// Our viewer mesh of a head: its samples with their zones and normals, and the opening's edge points.
struct Ours {
    v: Vec<V3>,
    f: Vec<[usize; 3]>,
    vz: Vec<i32>,
    s: Vec<V3>,
    sn: Vec<V3>,
    sz: Vec<i32>,
    op: Vec<V3>,
}

struct Shared {
    frame: Frame,
    bz: Vec<i32>,
    group: Vec<usize>,
    haired: Vec<String>,
    pa: Params,
}

fn ours(sh: &Shared, bdir: &Path, mesh: &Mesh, h: &str) -> Ours {
    let vz: Vec<i32> = (0..mesh.skin.len())
        .map(|i| if i < 4750 { sh.bz[sh.group[i]] } else { sh.bz[sh.group[mesh.parents[i - 4750][0]]] })
        .collect();
    let v: Vec<V3> = f32_points(&bdir.join(format!("{h}.full.bin"))).into_iter().map(|p| sh.frame.local(p)).collect();
    let op = opening(&v, mesh);
    let f = weld(&v, &mesh.tris.iter().filter(|t| t.iter().all(|&i| mesh.skin[i])).copied().collect::<Vec<_>>());
    let s = sample(&v, &f, sh.pa.step, Some(&vz));
    Ours { v, f, vz, s: s.p, sn: s.n, sz: s.tag, op }
}

/// KOTOR's samples of a head with their zones (the zone of the nearest vertex of our build) and which of them are read.
fn kotor_samples(sh: &Shared, h: &str, g: &Ours) -> (Vec<V3>, Vec<V3>, Vec<i32>, Vec<bool>) {
    let (kv, kt) = kotor(h);
    let kt = weld(&kv, &kt);
    let sm = sample(&kv, &kt, sh.pa.step, None);
    let (s, sn) = (sm.p, sm.n);
    let mut u: Vec<usize> = g.f.iter().flatten().copied().collect();
    u.sort_unstable();
    u.dedup();
    let gn = vnormals(&g.v, &g.f);
    let gv: Vec<V3> = u.iter().map(|&i| g.v[i]).collect();
    let tree = KdTree::new(&gv);
    let optree = KdTree::new(&g.op);
    let hair = Hairline::load(h).flatten();
    let haired = sh.haired.iter().any(|x| x == h);
    let mut sz = Vec::with_capacity(s.len());
    let mut keep = Vec::with_capacity(s.len());
    for p in &s {
        let (i, d) = tree.nearest(*p);
        let gi = u[i];
        let z = g.vz[gi];
        sz.push(z);
        // KOTOR's modelled hair, caps and beards stand outside the skin: samples more than OFF_SKIN (6) mm outside our build of the head
        // (along its normal), or more than 15 mm from it either way, are left out
        let out = dot(sub(*p, g.v[gi]), gn[gi]);
        let mut k = z >= 0 && out < sh.pa.off_skin && d < 15.0 && optree.nearest(*p).1 > sh.pa.open_keep;
        if haired {
            k = k && !SKULL_ZONES.contains(&(z.max(0) as usize)) && p[1] < hair.as_ref().map_or(f64::INFINITY, |l| l.at(p[0])) - 3.0;
        }
        keep.push(k);
    }
    (s, sn, sz, keep)
}

// ---------- the reading ----------

fn read_zones(s: &[V3], sn: &[V3], sz: &[i32], keep: &[bool], r: f64, pa: &Params) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let pr: Vec<usize> = thin(s, pa.probe).into_iter().filter(|&i| keep[i]).collect();
    let pts: Vec<V3> = pr.iter().map(|&i| s[i]).collect();
    let kmax = (s.len() as f64).min(4.0 * (r / pa.step).powi(2) * 1.3 + 20.0) as usize;
    let rr = rough(s, sn, &pts, r, kmax, true);
    let (mut mean, mut med) = (Vec::new(), Vec::new());
    for k in 0..ZONES.len() {
        let v: Vec<f64> = pr.iter().zip(&rr).filter(|&(&i, _)| sz[i] == k as i32).map(|(_, &x)| x).collect();
        if v.len() > 5 {
            mean.push(Some(nanmean(&v)));
            med.push(Some(nanmedian(&v)));
        } else {
            mean.push(None);
            med.push(None);
        }
    }
    (mean, med)
}

/// The zones' mean and median roughness at both sizes.
fn read_all(s: &[V3], sn: &[V3], sz: &[i32], keep: &[bool], pa: &Params) -> Reads {
    let (broad, broad_med) = read_zones(s, sn, sz, keep, pa.r_broad, pa);
    let (fine, fine_med) = read_zones(s, sn, sz, keep, pa.r_fine, pa);
    Reads { broad, fine, broad_med, fine_med }
}

fn write_npy(path: &Path, rows: usize, cols: usize, data: &[f64]) {
    let mut header = format!("{{'descr': '<f8', 'fortran_order': False, 'shape': ({rows}, {cols}), }}");
    while (10 + header.len() + 1) % 64 != 0 {
        header.push(' ');
    }
    header.push('\n');
    let mut out = b"\x93NUMPY\x01\x00".to_vec();
    out.extend((header.len() as u16).to_le_bytes());
    out.extend(header.as_bytes());
    for x in data {
        out.extend(x.to_le_bytes());
    }
    std::fs::write(path, out).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

fn one(sh: &Shared, srcs: &[(String, PathBuf)], meshes: &HashMap<PathBuf, Mesh>, save: Option<&Path>, no_kotor: bool, h: &str) -> Row {
    let mut row: Row = Vec::new();
    let mut guide: Option<Ours> = None;
    for (lab, bdir) in srcs {
        let o = ours(sh, bdir, &meshes[bdir], h);
        let optree = KdTree::new(&o.op);
        let keep: Vec<bool> = o.s.iter().zip(&o.sz).map(|(p, &z)| z >= 0 && optree.nearest(*p).1 > sh.pa.open_keep).collect();
        row.push((lab.clone(), read_all(&o.s, &o.sn, &o.sz, &keep, &sh.pa)));
        if let Some(dir) = save {
            let d = dir.join(lab);
            std::fs::create_dir_all(&d).expect("the SAVE_VERTS folder");
            let mut data = rough(&o.s, &o.sn, &o.v, sh.pa.r_broad, o.s.len().min((4.0 * (sh.pa.r_broad / sh.pa.step).powi(2) * 1.3 + 20.0) as usize), true);
            data.extend(rough(&o.s, &o.sn, &o.v, sh.pa.r_fine, o.s.len().min((4.0 * (sh.pa.r_fine / sh.pa.step).powi(2) * 1.3 + 20.0) as usize), true));
            write_npy(&d.join(format!("{h}.npy")), 2, o.v.len(), &data);
        }
        if guide.is_none() {
            guide = Some(o);
        }
    }
    if !no_kotor {
        let (s, sn, sz, keep) = kotor_samples(sh, h, guide.as_ref().expect("a build is given"));
        row.push(("kotor".into(), read_all(&s, &sn, &sz, &keep, &sh.pa)));
    }
    row
}

// ---------- the printout and the saved file ----------

fn reads_json(r: &Reads) -> String {
    let arr = |v: &[Option<f64>]| format!("[{}]", v.iter().map(|&x| json_opt(x)).collect::<Vec<_>>().join(", "));
    format!("{{\"broad\": {}, \"fine\": {}, \"broad_med\": {}, \"fine_med\": {}}}", arr(&r.broad), arr(&r.fine), arr(&r.broad_med), arr(&r.fine_med))
}

fn reads_from_json(v: &serde_json::Value) -> Reads {
    let arr = |k: &str| -> Vec<Option<f64>> { v[k].as_array().unwrap_or_else(|| panic!("no {k} in a saved row")).iter().map(|x| x.as_f64()).collect() };
    Reads { broad: arr("broad"), fine: arr("fine"), broad_med: arr("broad_med"), fine_med: arr("fine_med") }
}

fn get<'a>(row: &'a Row, lab: &str) -> &'a Reads {
    &row.iter().find(|(l, _)| l == lab).unwrap_or_else(|| panic!("no {lab} in a row")).1
}

/// The mark of each zone: KOTOR's ceiling, the PCT percentile of KOTOR's heads in that zone, times RATIO. None with 5 heads or fewer.
fn marks(rows: &[(String, Row)], size: &str, pa: &Params) -> Vec<Option<f64>> {
    (0..ZONES.len())
        .map(|k| {
            let v: Vec<f64> = rows.iter().filter_map(|(_, r)| get(r, "kotor").size(size)[k]).collect();
            if v.len() > 5 {
                let p = if v.iter().any(|x| x.is_nan()) { f64::NAN } else { percentile(&v, pa.pct) };
                Some(pa.ratio * p)
            } else {
                None
            }
        })
        .collect()
}

fn tables(rows: &[(String, Row)], labs: Option<Vec<String>>, r: [f64; 2], pa: &Params) {
    let labs: Vec<String> = labs.unwrap_or_else(|| rows[0].1.iter().map(|(l, _)| l.clone()).collect());
    let labs: Vec<String> = std::iter::once("kotor".to_string()).chain(labs.into_iter().filter(|l| l != "kotor")).collect();
    for size in SIZES {
        let rad = if size.starts_with("broad") { r[0] } else { r[1] };
        let m = marks(rows, size, pa);
        let what = if size.ends_with("med") { "the zone's median" } else { "the zone's mean" };
        println!(
            "\nRoughness within {} mm ({size}: {what}), degrees: the median over the heads, and the heads over the mark (KOTOR percentile {} times {})",
            pystr(rad),
            pystr(pa.pct),
            pystr(pa.ratio)
        );
        println!("| Zone | mark | {} |", labs.join(" | "));
        println!("{}|", "|---".repeat(labs.len() + 2));
        for (k, z) in ZONES.iter().enumerate() {
            let cells: Vec<String> = labs
                .iter()
                .map(|lab| {
                    let v: Vec<f64> = rows.iter().filter_map(|(_, r)| get(r, lab).size(size)[k]).collect();
                    if v.is_empty() {
                        return "-".to_string();
                    }
                    let n = match m[k] {
                        Some(mk) if mk != 0.0 => v.iter().filter(|&&x| x > mk).count(),
                        _ => 0,
                    };
                    format!("{} ({n}/{})", fixed(median(&v), 2), v.len())
                })
                .collect();
            let mark = match m[k] {
                Some(mk) if mk != 0.0 => fixed(mk, 2),
                _ => "-".to_string(),
            };
            println!("| {z} | {mark} | {} |", cells.join(" | "));
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: r116_skin_rough <out.json> <label=full build dir> ...   or   --table <out.json> [labels...]");
        std::process::exit(2);
    }
    let pa = Params::from_env();
    if args[1] == "--table" {
        let d = read_saved(&PathBuf::from(&args[2]));
        let r = d["R"].as_array().expect("R");
        let r = [r[0].as_f64().expect("R"), r[1].as_f64().expect("R")];
        let rows: Vec<(String, Row)> = d["rows"]
            .as_object()
            .expect("rows")
            .iter()
            .map(|(h, row)| (h.clone(), row.as_object().expect("a row").iter().map(|(l, v)| (l.clone(), reads_from_json(v))).collect()))
            .collect();
        tables(&rows, if args.len() > 3 { Some(args[3..].to_vec()) } else { None }, r, &pa);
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
    let hs: Vec<String> = match std::env::var("HEADS") {
        Ok(v) if !v.is_empty() => v.split(',').map(str::to_string).collect(),
        _ => heads(),
    };
    // KOTOR_FROM=<earlier out.json> takes KOTOR's rows from an earlier reading instead of reading KOTOR again
    let old = std::env::var("KOTOR_FROM").ok().filter(|v| !v.is_empty()).map(|p| read_saved(&PathBuf::from(p)));
    let frame = Frame::load();
    let base = load_base();
    let bz = base_zones(&base, &frame, &pa);
    let mut haired: Vec<String> = std::fs::read_dir(need(data().join("top_face_v4_inputs/bald/ref")))
        .expect("the bald references")
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().to_string_lossy().strip_suffix("_ref.bin").map(str::to_string))
        .collect();
    haired.sort();
    let sh = Shared { frame, bz, group: base.group, haired, pa };
    let mut meshes = HashMap::new();
    for (_, d) in &srcs {
        meshes.entry(d.clone()).or_insert_with(|| load_mesh(d));
    }
    let save = std::env::var("SAVE_VERTS").ok().filter(|v| !v.is_empty()).map(PathBuf::from);
    let mut rows: Vec<(String, Row)> = par_map(hs.len(), |i| (hs[i].clone(), one(&sh, &srcs, &meshes, save.as_deref(), old.is_some(), &hs[i])));
    if let Some(old) = &old {
        for (h, row) in &mut rows {
            let k = &old["rows"][h.as_str()]["kotor"];
            assert!(!k.is_null(), "{h} has no KOTOR row in KOTOR_FROM");
            row.push(("kotor".into(), reads_from_json(k)));
        }
    }
    let r = [sh.pa.r_broad, sh.pa.r_fine];
    let mut json = format!(
        "{{\n\"zones\": [{}],\n\"R\": [{}, {}],\n\"rows\": {{\n",
        ZONES.iter().map(|z| json_str(z)).collect::<Vec<_>>().join(", "),
        json_num(r[0]),
        json_num(r[1])
    );
    for (n, (h, row)) in rows.iter().enumerate() {
        let cols: Vec<String> = row.iter().map(|(l, v)| format!("{}: {}", json_str(l), reads_json(v))).collect();
        json += &format!("{}: {{{}}}{}\n", json_str(h), cols.join(", "), if n + 1 < rows.len() { "," } else { "" });
    }
    json += "}\n}\n";
    std::fs::write(out_f, json).unwrap_or_else(|e| panic!("{out_f}: {e}"));
    tables(&rows, None, r, &sh.pa);
}
