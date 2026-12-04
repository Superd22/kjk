//! Measures the light and shade painted into the KOTOR player heads' textures, and fits the gains of the paint's light and shade terms
//! (`head_paint::light_shade`) to it. This is an analysis tool and never ships.
//!
//! The KOTOR textures are read as they were carried into our layout (`kotor_bake`), so a texel of every bake lies at the same vertex of our
//! mesh. At each layout vertex the tool takes the mean Lab colour of the bake's painted texels within 2 texels, and its difference from that
//! head's cheek. The target is the median of that difference over the heads. The terms are computed on each kit's own shape, and the gains
//! are fitted by least squares over every kit's face skin, leaving out the lids, the brows' hair and the lips.
//!
//! Usage: shade_measure <bake dir> <out dir> <kit folder> ... -- <head> ...
//! It prints the gains and how much of the target they explain, and writes pictures of the target, the fit and what is left.
//! With LIPS set, it measures the lips instead (`lip_report`): on every KOTOR head, and on our paint of every kit.

use head_paint::colour::srgb_to_lab;
use head_paint::light_shade::{NAMES, Places, ShadeLandmarks, TERMS, terms, vertex_normals};
use head_paint::paint::HeadDetail;
use head_paint::shading::ShapeMaps;
use std::path::{Path, PathBuf};

const PICTURE: u32 = 1024;

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: [f64; 3], b: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn length(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}
fn to_segment(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let ab = sub(b, a);
    let l2 = dot(ab, ab);
    let t = if l2 > 0.0 { (dot(sub(p, a), ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
    length(sub(p, add(a, ab, t)))
}
fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    if v.is_empty() { f64::NAN } else { v[v.len() / 2] }
}

/// One bake's mean Lab colour round a layout point, or `None` where fewer than half its texels are painted.
fn sample(bake: &image::RgbImage, uv: [f64; 2]) -> Option<[f64; 3]> {
    let n = bake.width() as i64;
    let (x, y) = ((uv[0] * n as f64) as i64, ((1.0 - uv[1]) * n as f64) as i64);
    let mut sum = [0.0; 3];
    let mut count = 0;
    for dy in -2..=2 {
        for dx in -2..=2 {
            let (px, py) = (x + dx, y + dy);
            if px < 0 || py < 0 || px >= n || py >= n {
                continue;
            }
            let c = bake.get_pixel(px as u32, py as u32).0;
            let (hi, lo) = (c.iter().max().copied().unwrap_or(0), c.iter().min().copied().unwrap_or(0));
            let grey = hi - lo < 6 && (90..170).contains(&c[0]);
            if grey || u32::from(c[0]) + u32::from(c[1]) + u32::from(c[2]) < 24 {
                continue;
            }
            let lab = srgb_to_lab(c.map(|v| f64::from(v) / 255.0));
            for k in 0..3 {
                sum[k] += lab[k];
            }
            count += 1;
        }
    }
    (count >= 13).then(|| sum.map(|s| s / f64::from(count)))
}

/// Solves (AᵀA + ridge) g = Aᵀb by Gaussian elimination.
fn least_squares(rows: &[([f64; TERMS], f64)], ridge: f64, used: &[bool; TERMS]) -> [f64; TERMS] {
    let mut m = [[0.0; TERMS + 1]; TERMS];
    for (a, b) in rows {
        for i in 0..TERMS {
            for j in 0..TERMS {
                m[i][j] += a[i] * a[j];
            }
            m[i][TERMS] += a[i] * b;
        }
    }
    for i in 0..TERMS {
        m[i][i] += ridge * rows.len() as f64;
        if !used[i] {
            m[i] = [0.0; TERMS + 1];
            m[i][i] = 1.0;
            for r in m.iter_mut() {
                if r[i] != 1.0 {
                    r[i] = 0.0;
                }
            }
        }
    }
    for c in 0..TERMS {
        let p = (c..TERMS).max_by(|&a, &b| m[a][c].abs().total_cmp(&m[b][c].abs())).unwrap_or(c);
        m.swap(c, p);
        let d = m[c][c];
        for k in 0..=TERMS {
            m[c][k] /= d;
        }
        for r in 0..TERMS {
            if r != c {
                let f = m[r][c];
                for k in 0..=TERMS {
                    m[r][k] -= f * m[c][k];
                }
            }
        }
    }
    std::array::from_fn(|i| m[i][TERMS])
}

struct Head {
    positions: Vec<[f64; 3]>,
    normals: Vec<[f64; 3]>,
    maps: ShapeMaps,
    lm: ShadeLandmarks,
    name: String,
    uv: Vec<[f64; 2]>,
    triangles: Vec<[u32; 3]>,
    layout_to_mesh: Vec<usize>,
    /// Per mesh vertex: the terms, whether it is face skin to fit, and its zone masks.
    terms: Vec<[f64; TERMS]>,
    skin: Vec<bool>,
    cheek: Vec<bool>,
    /// Per mesh vertex: across, up and forward from the eyes' middle, in millimetres.
    place: Vec<[f64; 3]>,
    /// Per mesh vertex: the colour zone it is measured in, by its place in `ZONES`, if any.
    zone: Vec<Option<usize>>,
    folder: PathBuf,
    mesh_triangles: Vec<[u32; 3]>,
}

/// The places where the colour zones are measured. Each is read against the cheek, and the cheek against the forehead.
const ZONES: [&str; 5] = ["cheek against forehead", "nose tip", "under the eyes", "jaw", "forehead"];

fn load(folder: &Path, at: &Places) -> Head {
    let kit = head_live::Kit::read(folder).unwrap_or_else(|e| panic!("{e}"));
    let positions = kit.world(&kit.meta.values());
    let uv: Vec<[f64; 2]> = kit.paint_uv.as_chunks::<2>().0.to_vec();
    let layout_triangles: Vec<[u32; 3]> = kit.paint_triangles.as_chunks::<3>().0.to_vec();
    let layout_to_mesh: Vec<usize> = kit.paint_to_head.iter().map(|&v| v as usize).collect();
    let mesh_triangles: Vec<[u32; 3]> = kit.head_triangles.as_chunks::<3>().0.to_vec();
    let detail = HeadDetail::new(&uv, &layout_triangles, &layout_to_mesh, &positions).expect("the head's landmarks");
    let lm = ShadeLandmarks::of(&detail).expect("the head's landmarks");
    let maps = ShapeMaps::compute(&positions, &mesh_triangles);
    let normals = vertex_normals(&positions, &mesh_triangles, &lm);
    let terms = terms(&positions, &normals, &maps, &lm, at);
    let f = lm.frame;
    let mouth = [0, 1, 2].map(|k| 0.5 * (lm.mouth_corner[0][k] + lm.mouth_corner[1][k]));
    let half_mouth = 0.5 * length(sub(lm.mouth_corner[1], lm.mouth_corner[0]));
    let eyes = [0, 1, 2].map(|k| 0.25 * (lm.eye_inner[0][k] + lm.eye_outer[0][k] + lm.eye_inner[1][k] + lm.eye_outer[1][k]));
    let cheeks = [0, 1].map(|s| add(add(lm.lower_lid[s], f.up, -17.0), f.out(s), 4.0));
    let mut skin = vec![false; positions.len()];
    let mut cheek = vec![false; positions.len()];
    let mut place = vec![[0.0; 3]; positions.len()];
    let mut zone = vec![None; positions.len()];
    for (i, p) in positions.iter().enumerate() {
        let p = p.map(|x| 1000.0 * x);
        let r = sub(p, eyes);
        let (x, y, z) = (dot(r, f.across), dot(r, f.up), dot(r, f.forward));
        place[i] = [x, y, z];
        let lids = (0..2).any(|s| to_segment(p, lm.eye_inner[s], lm.eye_outer[s]) < 4.5);
        let brows = (0..2).any(|s| to_segment(p, lm.brows[s][0], lm.brows[s][1]).min(to_segment(p, lm.brows[s][1], lm.brows[s][2])) < 4.0);
        let m = sub(p, mouth);
        let lips = dot(m, f.across).abs() < half_mouth + 2.0 && dot(m, f.up).abs() < 10.0;
        let nostrils = to_segment(p, lm.nose_wing[0], lm.nose_wing[1]) < 4.0 && dot(sub(p, lm.nose_tip), f.up) < 0.0;
        let face = y < 40.0 && y > -100.0 && z > -45.0 && x.abs() < 68.0 && normals[i][1].is_finite();
        skin[i] = face && !lids && !brows && !lips && !nostrils;
        cheek[i] = cheeks.iter().any(|c| length(sub(p, *c)) < 12.0);
        let under_eye = (0..2).any(|s| to_segment(p, add(lm.eye_inner[s], f.up, -9.0), add(lm.eye_outer[s], f.up, -9.0)) < 4.0) && !lids;
        let jaw_y = dot(sub(p, mouth), f.up);
        zone[i] = if cheek[i] {
            Some(0)
        } else if length(sub(p, lm.nose_tip)) < 6.0 {
            Some(1)
        } else if under_eye {
            Some(2)
        } else if (-35.0..-12.0).contains(&jaw_y) && (22.0..48.0).contains(&x.abs()) && normals[i][0].is_finite() {
            Some(3)
        } else if (22.0..38.0).contains(&y) && x.abs() < 18.0 {
            Some(4)
        } else {
            None
        };
    }
    Head { name: folder.file_name().map_or(String::new(), |n| n.to_string_lossy().into()), uv, triangles: layout_triangles, layout_to_mesh, terms, skin, cheek, place, positions, normals, maps, lm, zone, folder: folder.to_path_buf(), mesh_triangles }
}

/// Draws one value per mesh vertex over the layout's triangles into a grey picture, 128 at zero and `scale` grey steps per unit.
fn picture_of(head: &Head, values: &[Option<f64>], scale: f64, path: &Path) {
    let n = f64::from(PICTURE);
    let mut img = image::RgbImage::from_pixel(PICTURE, PICTURE, image::Rgb([0, 0, 60]));
    for t in &head.triangles {
        let Some(v) = t.map(|l| values[head.layout_to_mesh[l as usize]]).into_iter().collect::<Option<Vec<f64>>>() else { continue };
        let q = t.map(|l| [head.uv[l as usize][0] * n, (1.0 - head.uv[l as usize][1]) * n]);
        let (x0, x1) = (q.iter().map(|p| p[0]).fold(f64::MAX, f64::min).floor() as i64, q.iter().map(|p| p[0]).fold(f64::MIN, f64::max).ceil() as i64);
        let (y0, y1) = (q.iter().map(|p| p[1]).fold(f64::MAX, f64::min).floor() as i64, q.iter().map(|p| p[1]).fold(f64::MIN, f64::max).ceil() as i64);
        let d = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1]);
        if d.abs() < 1e-9 {
            continue;
        }
        for y in y0.max(0)..=y1.min(i64::from(PICTURE) - 1) {
            for x in x0.max(0)..=x1.min(i64::from(PICTURE) - 1) {
                let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                let b1 = ((px - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (py - q[0][1])) / d;
                let b2 = ((q[1][0] - q[0][0]) * (py - q[0][1]) - (px - q[0][0]) * (q[1][1] - q[0][1])) / d;
                let b0 = 1.0 - b1 - b2;
                if b0 < -1e-6 || b1 < -1e-6 || b2 < -1e-6 {
                    continue;
                }
                let g = (128.0 + scale * (b0 * v[0] + b1 * v[1] + b2 * v[2])).clamp(0.0, 255.0) as u8;
                img.put_pixel(x as u32, y as u32, image::Rgb([g, g, g]));
            }
        }
    }
    img.save(path).expect("a picture");
}

/// The mean Lab of each zone of a picture in the layout, on one head's zone masks.
fn zone_means(head: &Head, picture: &image::RgbImage) -> [Option<[f64; 3]>; ZONES.len()] {
    let mut sums = [([0.0; 3], 0usize); ZONES.len()];
    let mut seen = vec![false; head.terms.len()];
    for (l, uv) in head.uv.iter().enumerate() {
        let m = head.layout_to_mesh[l];
        let (Some(z), false) = (head.zone[m], seen[m]) else { continue };
        seen[m] = true;
        if let Some(c) = sample(picture, *uv) {
            for k in 0..3 {
                sums[z].0[k] += c[k];
            }
            sums[z].1 += 1;
        }
    }
    sums.map(|(s, n)| (n > 0).then(|| s.map(|v| v / n as f64)))
}

/// Prints each zone's contrast to the cheek (the cheek's to the forehead), as the change of L*, a* and b*, on every KOTOR head and on our
/// painted heads.
fn zone_report(heads: &[Head], names: &[String], pictures: &[image::RgbImage]) {
    let contrast = |m: &[Option<[f64; 3]>; ZONES.len()]| -> Vec<Option<[f64; 3]>> {
        (0..ZONES.len() - 1)
            .map(|z| {
                let (a, b) = if z == 0 { (m[0]?, m[4]?) } else { (m[z]?, m[0]?) };
                Some(sub(a, b))
            })
            .collect()
    };
    let show = |label: &str, c: &[Option<[f64; 3]>]| {
        let cells: Vec<String> = c.iter().map(|d| d.map_or("-".into(), |d| format!("{:+5.1} {:+5.1} {:+5.1}", d[0], d[1], d[2]))).collect();
        println!("zones {label:<14} {}", cells.join(" | "));
    };
    println!("zones {:<14} {}", "(dL da db)", ZONES[..4].join(" | "));
    let spread = |head: &Head, picture: &image::RgbImage| {
        let mut seen = vec![false; head.terms.len()];
        let mut v: [Vec<f64>; 3] = Default::default();
        for (l, uv) in head.uv.iter().enumerate() {
            let m = head.layout_to_mesh[l];
            if seen[m] || !head.skin[m] {
                continue;
            }
            seen[m] = true;
            if let Some(c) = sample(picture, *uv) {
                for k in 0..3 {
                    v[k].push(c[k]);
                }
            }
        }
        v.map(|x| {
            let n = x.len() as f64;
            let mean = x.iter().sum::<f64>() / n;
            (x.iter().map(|y| (y - mean).powi(2)).sum::<f64>() / n).sqrt()
        })
    };
    for (n, p) in names.iter().zip(pictures) {
        let m = face_mean(&heads[0], p);
        println!("face mean KOTOR {n:<4} L* {:.1} a* {:.1} b* {:.1}", m[0], m[1], m[2]);
        let s = spread(&heads[0], p);
        println!("spread KOTOR {n:<8} L* {:.1} a* {:.1} b* {:.1}", s[0], s[1], s[2]);
    }
    let mut all: Vec<Vec<Option<[f64; 3]>>> = Vec::new();
    for (n, p) in names.iter().zip(pictures) {
        let c = contrast(&zone_means(&heads[0], p));
        show(&format!("KOTOR {n}"), &c);
        all.push(c);
    }
    let median_of = |rows: &[&Vec<Option<[f64; 3]>>]| -> Vec<Option<[f64; 3]>> {
        (0..ZONES.len() - 1)
            .map(|z| {
                let mut ch: [Vec<f64>; 3] = Default::default();
                for r in rows {
                    if let Some(d) = r[z] {
                        for k in 0..3 {
                            ch[k].push(d[k]);
                        }
                    }
                }
                (!ch[0].is_empty()).then(|| [0, 1, 2].map(|k| median(&mut ch[k])))
            })
            .collect()
    };
    show("KOTOR median", &median_of(&all.iter().collect::<Vec<_>>()));
    show("KOTOR women", &median_of(&names.iter().zip(&all).filter(|(n, _)| n.starts_with("pf")).map(|(_, r)| r).collect::<Vec<_>>()));
    show("KOTOR men", &median_of(&names.iter().zip(&all).filter(|(n, _)| n.starts_with("pm")).map(|(_, r)| r).collect::<Vec<_>>()));
    if std::env::var("OURS").is_err() {
        return;
    }
    for h in heads {
        let [pattern, _] = head_paint::light_shade::patterns(&h.positions, &h.mesh_triangles, &h.maps, &h.lm);
        let mut sums = [(0.0, 0usize); ZONES.len()];
        for (m, z) in h.zone.iter().enumerate() {
            if let Some(z) = z {
                sums[*z].0 += pattern[m];
                sums[*z].1 += 1;
            }
        }
        let mean = sums.map(|(s, n)| s / n.max(1) as f64);
        println!("pattern {:<10} cheek-forehead {:+5.1} nose {:+5.1} under eyes {:+5.1} jaw {:+5.1}", h.name, mean[0] - mean[4], mean[1] - mean[0], mean[2] - mean[0], mean[3] - mean[0]);
        let kit = head_live::Kit::read(&h.folder).unwrap_or_else(|e| panic!("{e}"));
        let mut painter = head_live::paint::Painter::new(&kit, &h.folder).unwrap_or_else(|e| panic!("{e}"));
        let painted = painter.paint(&kit, kit.world(&kit.meta.values()));
        let size = head_live::paint::SIZE;
        let rgb: Vec<u8> = painted.skin.as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
        let picture = image::RgbImage::from_raw(size, size, rgb).expect("the skin");
        if std::env::var("SAVE").is_ok() {
            picture.save(std::env::temp_dir().join(format!("ours_{}.png", h.name))).expect("a picture");
        }
        show(&format!("ours {}", h.name), &contrast(&zone_means(h, &picture)));
        let sp = spread(h, &picture);
        println!("spread ours {:<8} L* {:.1} a* {:.1} b* {:.1}", h.name, sp[0], sp[1], sp[2]);
        let c = cheek_of(h, &picture);
        println!("cheek ours {:<9} L* {:.1} a* {:.1} b* {:.1}", h.name, c[0], c[1], c[2]);
        let m = face_mean(h, &picture);
        println!("face mean ours {:<5} L* {:.1} a* {:.1} b* {:.1}", h.name, m[0], m[1], m[2]);
        if let Ok(dir) = std::env::var("OURS_MAPS") {
            let mut lab: Vec<Option<[f64; 3]>> = vec![None; h.terms.len()];
            for (l, uv) in h.uv.iter().enumerate() {
                let m = h.layout_to_mesh[l];
                if lab[m].is_none() {
                    lab[m] = sample(&picture, *uv);
                }
            }
            let mut refs: Vec<f64> = (0..h.terms.len()).filter(|&m| h.cheek[m]).filter_map(|m| lab[m].map(|c| c[0])).collect();
            let cheek = median(&mut refs);
            let v: Vec<Option<f64>> = (0..h.terms.len()).map(|m| lab[m].filter(|_| h.skin[m]).map(|c| c[0] - cheek)).collect();
            picture_of(h, &v, 6.0, &Path::new(&dir).join(format!("ours_L_{}.png", h.name)));
        }
    }
}

/// Extra rows that hold the colour zones' L* contrasts to the target's: per kit, each zone's mean terms less the cheek's (the cheek's less
/// the forehead's) against the same difference of the target, scaled by the square root of `ZONE_WEIGHT` (300 by default), as if each
/// difference were that many points.
fn zone_rows(heads: &[Head], target: &[Option<[f64; 3]>]) -> Vec<([f64; TERMS], f64)> {
    let weight = std::env::var("ZONE_WEIGHT").ok().and_then(|w| w.parse::<f64>().ok()).unwrap_or(300.0).sqrt();
    let mut out = Vec::new();
    for h in heads {
        let mut sums = [([0.0; TERMS], 0.0, 0usize); ZONES.len()];
        for (m, z) in h.zone.iter().enumerate() {
            if let (Some(z), Some(t)) = (z, target[m]) {
                for k in 0..TERMS {
                    sums[*z].0[k] += h.terms[m][k];
                }
                sums[*z].1 += t[0];
                sums[*z].2 += 1;
            }
        }
        if sums.iter().any(|s| s.2 == 0) {
            continue;
        }
        let mean = sums.map(|(t, y, n)| (t.map(|v| v / n as f64), y / n as f64));
        for z in 0..ZONES.len() - 1 {
            let (a, b) = if z == 0 { (mean[0], mean[4]) } else { (mean[z], mean[0]) };
            out.push((std::array::from_fn(|k| weight * (a.0[k] - b.0[k])), weight * (a.1 - b.1)));
        }
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let split = args.iter().position(|a| a == "--").expect("shade_measure <bake dir> <out dir> <kit> ... -- <head> ...");
    let (bakes, out) = (PathBuf::from(&args[0]), PathBuf::from(&args[1]));
    std::fs::create_dir_all(&out).expect("the out dir");
    let at = Places::MEASURED;
    // Terms left out of the fit, by number, such as those that only pick up painted hair.
    let mut all = [true; TERMS];
    for k in std::env::var("DROP").ok().iter().flat_map(|d| d.split(',')).filter_map(|k| k.parse::<usize>().ok()) {
        all[k] = false;
    }
    let heads: Vec<Head> = args[2..split].iter().map(|f| load(Path::new(f), &at)).collect();
    let names = &args[split + 1..];
    let pictures: Vec<image::RgbImage> =
        names.iter().map(|n| image::open(bakes.join(format!("{n}_ours.jpg"))).unwrap_or_else(|e| panic!("{n}: {e}")).to_rgb8()).collect();
    if std::env::var("LIPS").is_ok() {
        lip_report(&heads, names, &pictures);
        return;
    }
    // Every kit shares the mesh and the layout, so the target is read once, on the first kit's layout and masks.
    let first = &heads[0];
    let vertices = first.terms.len();
    let mut per_head: Vec<Vec<Option<[f64; 3]>>> = Vec::new();
    for (n, bake) in names.iter().zip(&pictures) {
        let mut lab: Vec<Option<[f64; 3]>> = vec![None; vertices];
        for (l, uv) in first.uv.iter().enumerate() {
            let m = first.layout_to_mesh[l];
            if lab[m].is_none() {
                lab[m] = sample(bake, *uv);
            }
        }
        let mut refs: [Vec<f64>; 3] = Default::default();
        for m in 0..vertices {
            if let (true, Some(c)) = (first.cheek[m], lab[m]) {
                for k in 0..3 {
                    refs[k].push(c[k]);
                }
            }
        }
        let cheek = [0, 1, 2].map(|k| median(&mut refs[k]));
        println!("{n}: cheek L* {:.1} a* {:.1} b* {:.1}", cheek[0], cheek[1], cheek[2]);
        per_head.push(lab.iter().map(|c| c.map(|c| sub(c, cheek))).collect());
    }
    for (n, h) in names.iter().zip(&per_head) {
        let v: Vec<Option<f64>> = h.iter().zip(&first.skin).map(|(d, &s)| d.filter(|_| s).map(|d| d[0])).collect();
        picture_of(first, &v, 4.0, &out.join(format!("head_{n}.png")));
    }
    let target: Vec<Option<[f64; 3]>> = (0..vertices)
        .map(|m| {
            let mut ch: [Vec<f64>; 3] = Default::default();
            for h in &per_head {
                if let Some(d) = h[m] {
                    for k in 0..3 {
                        ch[k].push(d[k]);
                    }
                }
            }
            (ch[0].len() * 3 >= 2 * names.len()).then(|| [0, 1, 2].map(|k| median(&mut ch[k])))
        })
        .collect();
    let mut rows = Vec::new();
    for h in &heads {
        for m in 0..vertices {
            if let (true, Some(t)) = (h.skin[m], target[m]) {
                rows.push((h.terms[m], t[0]));
            }
        }
    }
    let mut bins = [0usize; 12];
    for m in 0..vertices {
        if let (true, Some(t)) = (first.skin[m], target[m]) {
            let b = ((t[0] + 50.0) / 5.0).clamp(0.0, 11.0) as usize;
            bins[b] += 1;
            if t[0] < -25.0 {
                let q = first.place[m];
                eprintln!("dark {:.0} at across {:.0} up {:.0} forward {:.0}", t[0], q[0], q[1], q[2]);
            }
        }
    }
    println!("target L* by 5 from -50: {bins:?}");
    // The fit has an intercept: every term and the target are measured from their means over the rows.
    let mean = rows.iter().map(|r| r.1).sum::<f64>() / rows.len() as f64;
    let centre: [f64; TERMS] = std::array::from_fn(|k| rows.iter().map(|r| r.0[k]).sum::<f64>() / rows.len() as f64);
    for r in &mut rows {
        r.1 -= mean;
        for k in 0..TERMS {
            r.0[k] -= centre[k];
        }
    }
    let mut at = at;
    let mut heads = heads;
    if std::env::var("SEARCH").is_ok() {
        // Each place in turn is moved or widened, and a change is kept when the fit explains more.
        let score = |heads: &[Head]| {
            let mut rows = Vec::new();
            for h in heads {
                for m in 0..vertices {
                    if let (true, Some(t)) = (h.skin[m], target[m]) {
                        rows.push((h.terms[m], t[0]));
                    }
                }
            }
            let mean = rows.iter().map(|r| r.1).sum::<f64>() / rows.len() as f64;
            let centre: [f64; TERMS] = std::array::from_fn(|k| rows.iter().map(|r| r.0[k]).sum::<f64>() / rows.len() as f64);
            for r in &mut rows {
                r.1 -= mean;
                for k in 0..TERMS {
                    r.0[k] -= centre[k];
                }
            }
            let g = least_squares(&[rows.clone(), zone_rows(heads, &target)].concat(), 1e-4, &all);
            let total: f64 = rows.iter().map(|r| r.1.powi(2)).sum();
            let left: f64 = rows.iter().map(|(a, b)| (b - a.iter().zip(&g).map(|(x, y)| x * y).sum::<f64>()).powi(2)).sum();
            1.0 - left / total
        };
        let redo = |heads: &mut [Head], at: &Places| {
            for h in heads.iter_mut() {
                h.terms = terms(&h.positions, &h.normals, &h.maps, &h.lm, at);
            }
        };
        let mut best = score(&heads);
        for _ in 0..3 {
            for k in 0..Places::COUNT {
                for step in [-4.0, -2.0, 2.0, 4.0] {
                    let mut trial = at;
                    let v = trial.field(k);
                    // Reaches stay at 4 mm or more, the cheekbone within 30 mm below the lid and the mouth corners' reach within 10 mm, so that
                    // no term drifts to another part of the face to cancel a neighbour.
                    *v = (*v + step).max(if [2, 4, 6, 8, 9, 10, 11, 12].contains(&k) { 4.0 } else { 0.0 }).min(match k {
                        0 => 30.0,
                        12 => 10.0,
                        _ => f64::MAX,
                    });
                    redo(&mut heads, &trial);
                    let s = score(&heads);
                    if s > best + 1e-4 {
                        best = s;
                        at = trial;
                    }
                }
            }
            println!("search pass: {:.1}% with {at:?}", 100.0 * best);
        }
        redo(&mut heads, &at);
        rows.clear();
        for h in &heads {
            for m in 0..vertices {
                if let (true, Some(t)) = (h.skin[m], target[m]) {
                    rows.push((h.terms[m], t[0] - mean));
                }
            }
        }
        let centre2: [f64; TERMS] = std::array::from_fn(|k| rows.iter().map(|r| r.0[k]).sum::<f64>() / rows.len() as f64);
        for r in &mut rows {
            for k in 0..TERMS {
                r.0[k] -= centre2[k];
            }
        }
    }
    let first = &heads[0];
    zone_report(&heads, names, &pictures);
    // The colour of the painted shade: how a*, b* and the chroma change with L* over the face skin, per head and for the median target.
    let slope = |pairs: &[(f64, f64)]| {
        let n = pairs.len() as f64;
        let (mx, my) = (pairs.iter().map(|p| p.0).sum::<f64>() / n, pairs.iter().map(|p| p.1).sum::<f64>() / n);
        pairs.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum::<f64>() / pairs.iter().map(|p| (p.0 - mx).powi(2)).sum::<f64>()
    };
    for (n, h) in names.iter().zip(&per_head) {
        let d: Vec<[f64; 3]> = (0..vertices).filter(|&m| first.skin[m]).filter_map(|m| h[m]).filter(|d| d[0] > -30.0).collect();
        let a: Vec<(f64, f64)> = d.iter().map(|d| (d[0], d[1])).collect();
        let b: Vec<(f64, f64)> = d.iter().map(|d| (d[0], d[2])).collect();
        println!("colour of shade {n}: per L* darker, a* {:+.3} b* {:+.3}", -slope(&a), -slope(&b));
        let lit: Vec<[f64; 3]> = d.iter().copied().filter(|d| d[0] > -3.0).collect();
        let la: Vec<(f64, f64)> = lit.iter().map(|d| (d[0], d[1])).collect();
        let lb: Vec<(f64, f64)> = lit.iter().map(|d| (d[0], d[2])).collect();
        println!("colour of light {n}: per L* lighter, a* {:+.3} b* {:+.3} over {} points", slope(&la), slope(&lb), lit.len());
    }
    let d: Vec<[f64; 3]> = (0..vertices).filter(|&m| first.skin[m]).filter_map(|m| target[m]).filter(|d| d[0] > -30.0).collect();
    println!("colour of shade, median: per L* darker, a* {:+.3} b* {:+.3}", -slope(&d.iter().map(|d| (d[0], d[1])).collect::<Vec<_>>()), -slope(&d.iter().map(|d| (d[0], d[2])).collect::<Vec<_>>()));
    let total: f64 = rows.iter().map(|r| r.1.powi(2)).sum();
    let explained = |g: &[f64; TERMS]| {
        let left: f64 = rows.iter().map(|(a, b)| (b - a.iter().zip(g).map(|(x, y)| x * y).sum::<f64>()).powi(2)).sum();
        1.0 - left / total
    };
    let gains = least_squares(&[rows.clone(), zone_rows(&heads, &target)].concat(), 1e-4, &all);
    println!("{} rows from {} kits, target mean {mean:.2} L*, spread {:.2} L*", rows.len(), heads.len(), (total / rows.len() as f64).sqrt());
    println!("all terms explain {:.1}%", 100.0 * explained(&gains));
    for k in 0..TERMS {
        let mut without = all;
        if !all[k] {
            continue;
        }
        without[k] = false;
        let g = least_squares(&[rows.clone(), zone_rows(&heads, &target)].concat(), 1e-4, &without);
        let spread = (rows.iter().map(|r| r.0[k].powi(2)).sum::<f64>() / rows.len() as f64).sqrt();
        println!("{:<28} gain {:>8.3}  typical {:>6.2} L*  loss without it {:.2} points", NAMES[k], gains[k], gains[k] * spread, 100.0 * (explained(&gains) - explained(&g)));
    }
    // Each head's own strength of the fitted pattern: the least-squares scale of the pattern to that head's L* less its cheek.
    let mut strengths = Vec::new();
    for (n, h) in names.iter().zip(&per_head) {
        let pairs: Vec<(f64, f64)> = (0..vertices)
            .filter(|&m| first.skin[m])
            .filter_map(|m| h[m].map(|d| ((0..TERMS).map(|k| (first.terms[m][k] - centre[k]) * gains[k]).sum::<f64>(), d[0])))
            .collect();
        let my = pairs.iter().map(|p| p.1).sum::<f64>() / pairs.len() as f64;
        let s = pairs.iter().map(|p| p.0 * (p.1 - my)).sum::<f64>() / pairs.iter().map(|p| p.0 * p.0).sum::<f64>();
        println!("strength of the pattern on {n}: {s:.2}");
        strengths.push(s);
    }
    strengths.sort_by(f64::total_cmp);
    println!("median strength {:.2}", strengths[strengths.len() / 2]);
    println!("GAINS = {:?}", gains.map(|g| (g * 1000.0).round() / 1000.0));
    let fit: Vec<Option<f64>> = (0..vertices).map(|m| first.skin[m].then(|| mean + (0..TERMS).map(|k| (first.terms[m][k] - centre[k]) * gains[k]).sum::<f64>())).collect();
    let tl: Vec<Option<f64>> = target.iter().zip(&first.skin).map(|(t, &s)| t.filter(|_| s).map(|t| t[0])).collect();
    let left: Vec<Option<f64>> = tl.iter().zip(&fit).map(|(t, f)| Some((*t)? - (*f)?)).collect();
    picture_of(first, &tl, 6.0, &out.join("target_L.png"));
    picture_of(first, &fit, 6.0, &out.join("fit_L.png"));
    picture_of(first, &left, 6.0, &out.join("left_L.png"));
    let ta: Vec<Option<f64>> = target.iter().zip(&first.skin).map(|(t, &s)| t.filter(|_| s).map(|t| t[1])).collect();
    let tb: Vec<Option<f64>> = target.iter().zip(&first.skin).map(|(t, &s)| t.filter(|_| s).map(|t| t[2])).collect();
    picture_of(first, &ta, 12.0, &out.join("target_a.png"));
    picture_of(first, &tb, 12.0, &out.join("target_b.png"));
    for k in 0..TERMS {
        let v: Vec<Option<f64>> = (0..vertices).map(|m| Some(first.terms[m][k])).collect();
        picture_of(first, &v, 100.0, &out.join(format!("term_{k:02}.png")));
    }
    let _ = &first.name;
}

/// One texel of the layout on the front of the lips or the skin round them, with its place in the mouth's frame (`head_paint::lips`).
struct LipTexel {
    x: u32,
    y: u32,
    /// Above the middle of the opening, in millimetres.
    m: f64,
    /// Into the upper lip from its border and into the lower lip from its border, in millimetres. Negative is on the skin.
    into_up: f64,
    into_lo: f64,
    /// How far across its own lip, 0 at the opening and 1 at the border.
    f: f64,
    /// The share of the way from the middle to the corner on its side.
    share: f64,
}

/// The texels of a picture `size` texels square that lie on the front of the mouth of a head, read on its own shape. The lips' curves are
/// the paint's anchors, which were read where KOTOR paints its borders, before any slider moves them.
fn lip_texels(head: &Head, size: u32) -> Vec<LipTexel> {
    let lips = head_paint::lips::LipHead::new(&head.positions, &head.triangles, &head.layout_to_mesh).expect("the lips' anchors");
    let mm: Vec<[f64; 3]> = head.positions.iter().map(|p| lips.frame.uvw(p.map(|x| 1000.0 * x))).collect();
    let n = lips.upper.len();
    let half = [-lips.upper[0][0], lips.upper[n - 1][0]];
    let [nu, nv] = lips.front_dims;
    let front = |u: f64, v: f64| {
        let (i, j) = (((u + head_paint::lips::FRONT_U_MM) / head_paint::lips::FRONT_CELL_MM).round(), ((v - head_paint::lips::FRONT_V_MM[0]) / head_paint::lips::FRONT_CELL_MM).round());
        if i < 0.0 || j < 0.0 || i as usize >= nu || j as usize >= nv { f64::NAN } else { f64::from(lips.front[j as usize * nu + i as usize]) }
    };
    let at = |c: &[[f64; 2]], u: f64| head_paint::lips::hermite_at(c, u);
    let s = f64::from(size);
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for t in &head.triangles {
        let p = t.map(|l| mm[head.layout_to_mesh[l as usize]]);
        if p.iter().any(|q| q[0].abs() > 40.0 || !(-25.0..25.0).contains(&q[1]) || q[2] < -12.0) {
            continue;
        }
        let q = t.map(|l| [head.uv[l as usize][0] * s, (1.0 - head.uv[l as usize][1]) * s]);
        let d = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1]);
        if d.abs() < 1e-9 {
            continue;
        }
        let (x0, x1) = (q.iter().map(|a| a[0]).fold(f64::MAX, f64::min).floor() as i64, q.iter().map(|a| a[0]).fold(f64::MIN, f64::max).ceil() as i64);
        let (y0, y1) = (q.iter().map(|a| a[1]).fold(f64::MAX, f64::min).floor() as i64, q.iter().map(|a| a[1]).fold(f64::MIN, f64::max).ceil() as i64);
        for y in y0.max(0)..=y1.min(i64::from(size) - 1) {
            for x in x0.max(0)..=x1.min(i64::from(size) - 1) {
                let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                let b1 = ((px - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (py - q[0][1])) / d;
                let b2 = ((q[1][0] - q[0][0]) * (py - q[0][1]) - (px - q[0][0]) * (q[1][1] - q[0][1])) / d;
                let b0 = 1.0 - b1 - b2;
                if b0 < -1e-6 || b1 < -1e-6 || b2 < -1e-6 || !seen.insert((x, y)) {
                    continue;
                }
                let [u, v, w] = [0, 1, 2].map(|k| b0 * p[0][k] + b1 * p[1][k] + b2 * p[2][k]);
                // Only the front: a texel more than 1.5 mm behind the frontmost surface is inside the mouth.
                let f0 = front(u, v);
                if !f0.is_finite() || f0 - w > 1.5 {
                    continue;
                }
                let (up, lo, op) = (at(&lips.upper, u), at(&lips.lower, u), at(&lips.opening, u));
                let m = v - op;
                let f = if m >= 0.0 { m / (up - op).max(0.5) } else { -m / (op - lo).max(0.5) };
                let share = (u / if u < 0.0 { half[0] } else { half[1] }).abs();
                out.push(LipTexel { x: x as u32, y: y as u32, m, into_up: up - v, into_lo: v - lo, f, share });
            }
        }
    }
    // The lips' inner surfaces lie on islands of their own in the layout, away from the face. Only the face's island is kept: the box of
    // the middle 90% of the texels on the lips, widened by half its size on every side.
    let mut xs: Vec<u32> = out.iter().filter(|t| t.share < 0.9 && t.m.abs() < 6.0).map(|t| t.x).collect();
    let mut ys: Vec<u32> = out.iter().filter(|t| t.share < 0.9 && t.m.abs() < 6.0).map(|t| t.y).collect();
    xs.sort_unstable();
    ys.sort_unstable();
    let q = |v: &[u32], f: f64| f64::from(v[((v.len() - 1) as f64 * f) as usize]);
    let (bx, by) = ([q(&xs, 0.05), q(&xs, 0.95)], [q(&ys, 0.05), q(&ys, 0.95)]);
    let (gx, gy) = (0.5 * (bx[1] - bx[0]), 0.5 * (by[1] - by[0]));
    out.retain(|t| (bx[0] - gx..=bx[1] + gx).contains(&f64::from(t.x)) && (by[0] - gy..=by[1] + gy).contains(&f64::from(t.y)));
    out
}

/// The lips' measures of one picture.
#[derive(Clone, Copy, Default)]
struct LipMeasures {
    /// Each lip's mean Lab less the cheek's, upper then lower, on the reference skin.
    upper: [f64; 3],
    lower: [f64; 3],
    /// The width of each border, upper then lower: the distance over which the colour goes from a quarter to three quarters of the way from
    /// the skin to the lip, in millimetres. And where its middle lies, into the lip from the anchors' border.
    edge: [f64; 2],
    edge_at: [f64; 2],
    /// How much darker in L* the darkest band along the line between the lips is than the two lips' mean, how tall the dark band is at
    /// half that depth in millimetres, and how much darker the corners are than the lips' mean.
    line: f64,
    line_mm: f64,
    corners: f64,
    /// L* less the lip's mean across each lip from the opening (first) to the border (last), and across the lower lip from the middle
    /// (first) to the corner (last).
    up_across: [f64; 5],
    lo_across: [f64; 5],
    lo_along: [f64; 5],
    /// The painted detail on each lip, upper then lower: the spread of L* about its mean at the same place across the lip.
    detail: [f64; 2],
    /// Where each border lies, into the lip from the anchors' border in millimetres, from the middle (first) to the corner (last), by
    /// `SHAPE_BINS`. It is the outline's shape: its Cupid's bow, its size and how it runs into the corners.
    up_shape: [f64; 5],
    lo_shape: [f64; 5],
    /// How much lighter the lightest 5% of each lip is than the lip's mean, in L*, upper then lower: the painted highlight.
    shine: [f64; 2],
}

/// The bins across the mouth, as shares of the way from the middle to the corner, in which the borders' places are read.
const SHAPE_BINS: [f64; 6] = [0.0, 0.15, 0.35, 0.55, 0.75, 0.92];

const LIP_NAMES: [&str; 5] = ["0-.2", ".2-.4", ".4-.6", ".6-.8", ".8-1"];

/// The mean of each bin, or NaN.
fn binned(values: &[(f64, f64)], from: f64, step: f64, bins: usize) -> Vec<f64> {
    let mut sum = vec![(0.0, 0usize); bins];
    for &(k, v) in values {
        let b = ((k - from) / step).floor();
        if b >= 0.0 && (b as usize) < bins {
            sum[b as usize].0 += v;
            sum[b as usize].1 += 1;
        }
    }
    sum.iter().map(|&(s, n)| if n >= 4 { s / n as f64 } else { f64::NAN }).collect()
}

fn mean_lab(texels: &[(&LipTexel, [f64; 3])], keep: impl Fn(&LipTexel) -> bool) -> [f64; 3] {
    let picked: Vec<[f64; 3]> = texels.iter().filter(|t| keep(t.0)).map(|t| t.1).collect();
    let n = picked.len().max(1) as f64;
    [0, 1, 2].map(|k| picked.iter().map(|c| c[k]).sum::<f64>() / n)
}

/// Where a rising profile, sampled every `step` from `from`, first crosses `level`.
fn crossing(profile: &[f64], from: f64, step: f64, level: f64) -> f64 {
    for i in 0..profile.len().saturating_sub(1) {
        let (a, b) = (profile[i], profile[i + 1]);
        if a.is_finite() && b.is_finite() && a < level && b >= level {
            return from + step * (i as f64 + 0.5 + (level - a) / (b - a));
        }
    }
    f64::NAN
}

/// The skin every picture's lips are carried onto before they are measured, in Lab.
const LIP_REFERENCE: [f64; 3] = [65.0, 15.0, 20.0];

fn linear(c: f64) -> f64 {
    if c > 0.04045 { ((c + 0.055) / 1.055).powf(2.4) } else { c / 12.92 }
}

fn encoded(c: f64) -> f64 {
    if c > 0.0031308 { 1.055 * c.powf(1.0 / 2.4) - 0.055 } else { 12.92 * c }
}

/// Measures the lips of a picture whose cheek is `cheek` in Lab. Each texel's linear colour is first divided by the cheek's and
/// multiplied by `LIP_REFERENCE`'s, channel by channel. KOTOR's textures and our paint store the same rendered skin as different colours,
/// and the earlier skin fit found the difference to be a scale on each channel, which this removes. The lips are then read as they would
/// look on the same reference skin, and every colour is given against it.
fn lip_measures(texels: &[LipTexel], picture: &image::RgbImage, cheek: [f64; 3]) -> LipMeasures {
    let cheek_linear = head_paint::colour::lab_to_srgb(cheek).map(linear);
    let reference = head_paint::colour::lab_to_srgb(LIP_REFERENCE).map(linear);
    let cheek = LIP_REFERENCE;
    let lab: Vec<(&LipTexel, [f64; 3])> = texels
        .iter()
        .filter_map(|t| {
            let c = picture.get_pixel(t.x, t.y).0;
            let (hi, lo) = (c.iter().max().copied().unwrap_or(0), c.iter().min().copied().unwrap_or(0));
            let grey = hi - lo < 6 && (90..170).contains(&c[0]);
            let carried: [f64; 3] = std::array::from_fn(|k| encoded(linear(f64::from(c[k]) / 255.0) / cheek_linear[k].max(1e-4) * reference[k]));
            (!grey && u32::from(c[0]) + u32::from(c[1]) + u32::from(c[2]) >= 24).then(|| (t, srgb_to_lab(carried)))
        })
        .collect();
    let middle = |t: &LipTexel| t.share < 0.6;
    let upper = mean_lab(&lab, |t| middle(t) && t.m > 0.0 && (0.3..0.8).contains(&t.f));
    let lower = mean_lab(&lab, |t| middle(t) && t.m < 0.0 && (0.25..0.75).contains(&t.f));
    let mut m = LipMeasures { upper: sub(upper, cheek), lower: sub(lower, cheek), ..Default::default() };
    // Each border: the colour's a* and b* are projected on the line from the skin just outside to the lip just inside, so the measure holds
    // for any hue. The lightness is left out, because it changes across the lip too, and that is measured by the light across each lip.
    for (k, lip) in [upper, lower].iter().enumerate() {
        let into = |t: &LipTexel| if k == 0 { t.into_up } else { t.into_lo };
        let side = |t: &LipTexel| t.share < 0.5 && (t.m > 0.0) == (k == 0);
        let skin = mean_lab(&lab, |t| side(t) && (-3.5..-2.0).contains(&into(t)));
        let dir = [0.0, lip[1] - skin[1], lip[2] - skin[2]];
        let l2 = dot(dir, dir).max(1e-6);
        let pairs: Vec<(f64, f64)> = lab.iter().filter(|t| side(t.0)).map(|t| (into(t.0), dot(sub(t.1, skin), dir) / l2)).collect();
        let profile = binned(&pairs, -3.5, 0.25, 26);
        if std::env::var("LIPPROFILE").is_ok() {
            let l: Vec<(f64, f64)> = lab.iter().filter(|t| side(t.0)).map(|t| (into(t.0), t.1[0] - cheek[0])).collect();
            let a: Vec<(f64, f64)> = lab.iter().filter(|t| side(t.0)).map(|t| (into(t.0), t.1[1] - cheek[1])).collect();
            let show = |v: Vec<f64>| v.iter().step_by(2).map(|x| format!("{x:+5.1}")).collect::<Vec<_>>().join(" ");
            eprintln!("border {k} from -3.5 by 0.5 mm: share {}\n  dL {}\n  da {}", show(profile.iter().map(|x| 10.0 * x).collect()), show(binned(&l, -3.5, 0.25, 26)), show(binned(&a, -3.5, 0.25, 26)));
        }
        let (a, b) = (crossing(&profile, -3.5, 0.25, 0.25), crossing(&profile, -3.5, 0.25, 0.75));
        m.edge[k] = b - a;
        m.edge_at[k] = crossing(&profile, -3.5, 0.25, 0.5);
        let shape = if k == 0 { &mut m.up_shape } else { &mut m.lo_shape };
        for (i, w) in SHAPE_BINS.windows(2).enumerate() {
            let side = |t: &LipTexel| (w[0]..w[1]).contains(&t.share) && (t.m > 0.0) == (k == 0);
            let pairs: Vec<(f64, f64)> = lab.iter().filter(|t| side(t.0)).map(|t| (into(t.0), dot(sub(t.1, skin), dir) / l2)).collect();
            shape[i] = crossing(&binned(&pairs, -5.0, 0.25, 32), -5.0, 0.25, 0.5);
        }
    }
    let lips_l = 0.5 * (upper[0] + lower[0]);
    let line: Vec<(f64, f64)> = lab.iter().filter(|t| t.0.share < 0.5).map(|t| (t.0.m, t.1[0])).collect();
    let profile = binned(&line, -3.0, 0.25, 24);
    let darkest = profile.iter().copied().filter(|v| v.is_finite()).fold(f64::MAX, f64::min);
    m.line = lips_l - darkest;
    let half_depth = lips_l - 0.5 * m.line;
    m.line_mm = 0.25 * profile.iter().filter(|&&v| v < half_depth).count() as f64;
    let corner = mean_lab(&lab, |t| (0.85..1.0).contains(&t.share) && t.m.abs() < 1.5);
    m.corners = lips_l - corner[0];
    let across = |up: bool| -> [f64; 5] {
        let pairs: Vec<(f64, f64)> = lab.iter().filter(|t| middle(t.0) && (t.0.m > 0.0) == up).map(|t| (t.0.f, t.1[0])).collect();
        let p = binned(&pairs, 0.0, 0.2, 5);
        let own = if up { upper[0] } else { lower[0] };
        std::array::from_fn(|i| p[i] - own)
    };
    m.up_across = across(true);
    m.lo_across = across(false);
    let pairs: Vec<(f64, f64)> = lab.iter().filter(|t| t.0.m < 0.0 && (0.25..0.75).contains(&t.0.f)).map(|t| (t.0.share, t.1[0])).collect();
    let p = binned(&pairs, 0.0, 0.2, 5);
    m.lo_along = std::array::from_fn(|i| p[i] - lower[0]);
    for (k, up) in [true, false].into_iter().enumerate() {
        let on: Vec<&(&LipTexel, [f64; 3])> = lab.iter().filter(|t| middle(t.0) && (t.0.m > 0.0) == up && (0.2..0.8).contains(&t.0.f)).collect();
        let pairs: Vec<(f64, f64)> = on.iter().map(|t| (t.0.f, t.1[0])).collect();
        let means = binned(&pairs, 0.0, 0.1, 10);
        let left: Vec<f64> = on.iter().filter_map(|t| { let b = means[((t.0.f / 0.1) as usize).min(9)]; b.is_finite().then(|| t.1[0] - b) }).collect();
        m.detail[k] = (left.iter().map(|x| x * x).sum::<f64>() / left.len().max(1) as f64).sqrt();
        let mut l: Vec<f64> = on.iter().map(|t| t.1[0]).collect();
        l.sort_by(f64::total_cmp);
        m.shine[k] = if l.is_empty() { f64::NAN } else { l[(0.95 * (l.len() - 1) as f64) as usize] - l.iter().sum::<f64>() / l.len() as f64 };
    }
    m
}

fn show_lips(label: &str, m: &LipMeasures) {
    let five = |v: &[f64; 5]| v.iter().map(|x| format!("{x:+5.1}")).collect::<Vec<_>>().join(" ");
    println!(
        "lips {label:<16} upper {:+5.1} {:+5.1} {:+5.1} | lower {:+5.1} {:+5.1} {:+5.1} | up-lo L {:+5.1} | edge {:.2} {:.2} mm at {:+.2} {:+.2} | line {:4.1} L* {:.2} mm corners {:4.1} | detail {:.1} {:.1} shine {:.1} {:.1} | up shape {} | lo shape {} | up across {} | lo across {} | lo along {}",
        m.upper[0], m.upper[1], m.upper[2], m.lower[0], m.lower[1], m.lower[2], m.upper[0] - m.lower[0], m.edge[0], m.edge[1], m.edge_at[0], m.edge_at[1], m.line, m.line_mm, m.corners, m.detail[0], m.detail[1], m.shine[0], m.shine[1], five(&m.up_shape), five(&m.lo_shape), five(&m.up_across), five(&m.lo_across), five(&m.lo_along)
    );
}

/// The median of each measure over a set of heads, leaving out NaN.
fn median_lips(all: &[LipMeasures]) -> LipMeasures {
    let med = |f: &dyn Fn(&LipMeasures) -> f64| {
        let mut v: Vec<f64> = all.iter().map(f).filter(|x| x.is_finite()).collect();
        median(&mut v)
    };
    LipMeasures {
        upper: std::array::from_fn(|k| med(&|m| m.upper[k])),
        lower: std::array::from_fn(|k| med(&|m| m.lower[k])),
        edge: std::array::from_fn(|k| med(&|m| m.edge[k])),
        edge_at: std::array::from_fn(|k| med(&|m| m.edge_at[k])),
        line: med(&|m| m.line),
        line_mm: med(&|m| m.line_mm),
        corners: med(&|m| m.corners),
        up_across: std::array::from_fn(|k| med(&|m| m.up_across[k])),
        lo_across: std::array::from_fn(|k| med(&|m| m.lo_across[k])),
        lo_along: std::array::from_fn(|k| med(&|m| m.lo_along[k])),
        detail: std::array::from_fn(|k| med(&|m| m.detail[k])),
        up_shape: std::array::from_fn(|k| med(&|m| m.up_shape[k])),
        lo_shape: std::array::from_fn(|k| med(&|m| m.lo_shape[k])),
        shine: std::array::from_fn(|k| med(&|m| m.shine[k])),
    }
}

/// The median Lab of a head's cheeks in a picture.
fn cheek_of(head: &Head, picture: &image::RgbImage) -> [f64; 3] {
    let mut refs: [Vec<f64>; 3] = Default::default();
    let mut seen = vec![false; head.terms.len()];
    for (l, uv) in head.uv.iter().enumerate() {
        let m = head.layout_to_mesh[l];
        if seen[m] || !head.cheek[m] {
            continue;
        }
        seen[m] = true;
        if let Some(c) = sample(picture, *uv) {
            for k in 0..3 {
                refs[k].push(c[k]);
            }
        }
    }
    [0, 1, 2].map(|k| median(&mut refs[k]))
}

/// Measures the lips of every KOTOR head on the first kit's shape, then the lips our paint gives every kit on its own shape. The order
/// of the columns is in `show_lips`: each lip's colour against the cheek (dL da db), the upper lip's L* less the lower's, the borders'
/// widths and places, the line between the lips, and the light across and along the lips (`LIP_NAMES`).
fn lip_report(heads: &[Head], names: &[String], pictures: &[image::RgbImage]) {
    println!("lips columns: across bins {LIP_NAMES:?}");
    if std::env::var("LIPSTATS").is_ok() {
        // How strong the texture's lips are: percentiles of the largest log2 ratio of a channel to the skin, over the painted texels.
        for h in heads {
            let t = image::open(h.folder.join(head_live::paint::SKIN_LIPS)).expect("the lips picture").to_rgba8();
            let mut v: Vec<f64> = t.pixels().filter(|p| p.0[3] > 0).map(|p| (0..3).map(|k| ((f64::from(p.0[k]) - 128.0) / 64.0).abs()).fold(0.0, f64::max)).filter(|&m| m > 0.02).collect();
            v.sort_by(f64::total_cmp);
            let q = |f: f64| v[((v.len() - 1) as f64 * f) as usize];
            println!("texture {} {:.3} {:.3} {:.3} {:.3} {:.3}", h.name, q(0.1), q(0.25), q(0.5), q(0.75), q(0.9));
        }
    }
    let texels = lip_texels(&heads[0], pictures[0].width());
    let mut all = Vec::new();
    for (n, p) in names.iter().zip(pictures) {
        let m = lip_measures(&texels, p, cheek_of(&heads[0], p));
        show_lips(&format!("KOTOR {n}"), &m);
        all.push((n.clone(), m));
    }
    let pick = |prefix: &str| all.iter().filter(|(n, _)| n.starts_with(prefix)).map(|(_, m)| *m).collect::<Vec<_>>();
    show_lips("KOTOR median", &median_lips(&pick("p")));
    show_lips("KOTOR women", &median_lips(&pick("pf")));
    show_lips("KOTOR men", &median_lips(&pick("pm")));
    for h in heads {
        if let Some(k) = names.iter().position(|n| *n == h.name) {
            let own = lip_texels(h, pictures[k].width());
            let cheek = cheek_of(h, &pictures[k]);
            show_lips(&format!("KOTOR own {}", h.name), &lip_measures(&own, &pictures[k], cheek));
            println!("cheek KOTOR {} L* {:.1} a* {:.1} b* {:.1}", h.name, cheek[0], cheek[1], cheek[2]);
        }
        let mut kit = head_live::Kit::read(&h.folder).unwrap_or_else(|e| panic!("{e}"));
        // LIPSET="id=value,..." sets paint controls on every kit before it is painted, to try values.
        for (id, v) in std::env::var("LIPSET").ok().iter().flat_map(|s| s.split(',')).filter_map(|kv| kv.split_once('=')) {
            let v: f64 = v.parse().expect("a number");
            match kit.meta.paint.iter_mut().find(|(k, _)| k == id) {
                Some(slot) => slot.1 = v,
                None => kit.meta.paint.push((id.to_string(), v)),
            }
        }
        let mut painter = head_live::paint::Painter::new(&kit, &h.folder).unwrap_or_else(|e| panic!("{e}"));
        // LIPFIT=median fits every kit to the median of all the KOTOR heads, for the sliders' defaults. Any other value fits each kit to its
        // own KOTOR head.
        match (std::env::var("LIPFIT").as_deref(), names.iter().position(|n| *n == h.name)) {
            (Ok("median"), _) => fit_lips(h, &kit, &mut painter, &median_lips(&pick("p"))),
            (Ok(_), Some(k)) => {
                let own = lip_texels(h, pictures[k].width());
                let target = lip_measures(&own, &pictures[k], cheek_of(h, &pictures[k]));
                fit_lips(h, &kit, &mut painter, &target);
            }
            _ => {}
        }
        let painted = painter.paint(&kit, kit.world(&kit.meta.values()));
        let size = head_live::paint::SIZE;
        let rgb: Vec<u8> = painted.skin.as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
        let picture = image::RgbImage::from_raw(size, size, rgb).expect("the skin");
        if let Ok(dir) = std::env::var("SAVE") {
            picture.save(Path::new(&dir).join(format!("ours_{}.png", h.name))).expect("a picture");
        }
        let own = lip_texels(h, size);
        let cheek = cheek_of(h, &picture);
        show_lips(&format!("ours {}", h.name), &lip_measures(&own, &picture, cheek));
        println!("cheek ours {} L* {:.1} a* {:.1} b* {:.1}", h.name, cheek[0], cheek[1], cheek[2]);
        if let (Ok(dir), Some(k)) = (std::env::var("SAVE"), names.iter().position(|n| *n == h.name)) {
            // The lips in the layout, KOTOR's above and ours below, at twice their size.
            // The box holds the lips' texels and 40 texels round them.
            let on: Vec<&LipTexel> = own.iter().filter(|t| t.share < 1.1 && t.into_up > -3.0 && t.into_lo > -3.0).collect();
            let mut xs: Vec<f64> = on.iter().map(|t| f64::from(t.x)).collect();
            let mut ys: Vec<f64> = on.iter().map(|t| f64::from(t.y)).collect();
            xs.sort_by(f64::total_cmp);
            ys.sort_by(f64::total_cmp);
            let q = |v: &[f64], f: f64| v[((v.len() - 1) as f64 * f) as usize] as u32;
            let (x0, x1) = (q(&xs, 0.0).saturating_sub(40), (q(&xs, 1.0) + 40).min(size - 1));
            let (y0, y1) = (q(&ys, 0.0).saturating_sub(40), (q(&ys, 1.0) + 40).min(size - 1));
            let (w, ht) = (x1 - x0 + 1, y1 - y0 + 1);
            let mut both = image::RgbImage::new(w, 2 * ht);
            image::imageops::replace(&mut both, &image::imageops::crop_imm(&pictures[k], x0, y0, w, ht).to_image(), 0, 0);
            image::imageops::replace(&mut both, &image::imageops::crop_imm(&picture, x0, y0, w, ht).to_image(), 0, i64::from(ht));
            image::imageops::resize(&both, 2 * w, 4 * ht, image::imageops::FilterType::Nearest).save(Path::new(&dir).join(format!("lips_{}{}.png", std::env::var("TAG").unwrap_or_default(), h.name))).expect("a picture");
        }
    }
}

/// How far one set of lip measures is from another: the sum of squared differences, in L* and its like, with the borders' widths at 6
/// L* a millimetre and the light across and along the lips at half weight.
fn lip_loss(m: &LipMeasures, t: &LipMeasures) -> f64 {
    let mut sum = 0.0;
    let mut add = |a: f64, b: f64, w: f64| {
        if a.is_finite() && b.is_finite() {
            sum += w * (a - b).powi(2);
        }
    };
    for k in 0..3 {
        let w = if k == 2 { 0.5 } else { 1.0 };
        add(m.upper[k], t.upper[k], w);
        add(m.lower[k], t.lower[k], w);
    }
    for k in 0..2 {
        add(6.0 * m.edge[k], 6.0 * t.edge[k], 1.0);
    }
    add(m.line, t.line, 1.0);
    add(4.0 * m.line_mm, 4.0 * t.line_mm, 1.0);
    add(m.corners, t.corners, 0.5);
    for k in 0..2 {
        add(2.0 * m.detail[k], 2.0 * t.detail[k], 1.0);
        add(2.0 * m.shine[k], 2.0 * t.shine[k], 1.0);
    }
    for k in 0..5 {
        add(6.0 * m.up_shape[k], 6.0 * t.up_shape[k], 1.0);
        add(6.0 * m.lo_shape[k], 6.0 * t.lo_shape[k], 1.0);
        add(m.up_across[k], t.up_across[k], 0.5);
        add(m.lo_across[k], t.lo_across[k], 0.5);
        add(m.lo_along[k], t.lo_along[k], 0.3);
    }
    sum
}

/// The lip sliders the fit moves, each with its range and first step. "Texture lips" stays at 0.6 or more, so MakeHuman's painted lips
/// stay the base. The border softness is left where it is set, because a crisp border is most of what makes KOTOR's lips read as lips,
/// and the colours alone pull it soft. Mottling stays at 3 or less, past which it reads as blotches. With LIPFIT_SHAPE set, the fit moves the painted border's shape instead (`LIP_SHAPE_FIT`).
const LIP_FIT: [(&str, f64, f64, f64); 13] = [
    ("lips_texture", 0.6, 1.0, 0.1),
    ("lips_blood", 0.0, 1.0, 0.2),
    ("lips_darkness", -30.0, 45.0, 6.0),
    ("lips_tint_degrees", -40.0, 40.0, 8.0),
    ("lips_upper_light", -25.0, 25.0, 4.0),
    ("lips_lower_light", -25.0, 25.0, 4.0),
    ("lips_mouth_line", 0.0, 50.0, 6.0),
    ("lips_highlight", 0.0, 20.0, 3.0),
    ("lips_painted_light", 0.0, 30.0, 4.0),
    ("lips_upper_edge", -15.0, 25.0, 4.0),
    ("lips_gloss", 0.0, 1.0, 0.15),
    ("lips_creases", 0.0, 20.0, 3.0),
    ("lips_mottle", 0.0, 3.0, 1.0),
];

const LIP_SHAPE_FIT: [(&str, f64, f64, f64); 9] = [
    ("lips_upper_mm", -4.0, 4.0, 1.0),
    ("lips_lower_mm", -4.0, 6.0, 1.0),
    ("lips_bow_mm", -1.5, 2.0, 0.5),
    ("lips_bow_peaks", 0.0, 0.6, 0.1),
    ("lips_bow_width_mm", -4.0, 8.0, 1.5),
    ("lips_taper_up", 0.0, 0.9, 0.15),
    ("lips_taper_lo", 0.0, 0.9, 0.15),
    ("lips_corner_point_mm", -2.0, 4.0, 0.75),
    ("lips_roll_hold", 0.0, 1.0, 0.25),
];

/// Fits the lip sliders of `LIP_FIT` on one kit to its KOTOR head's lip measures, by trying a step up and down on each slider in turn and
/// keeping what lowers `lip_loss`. It leaves the painter at the best values and prints them.
fn fit_lips(h: &Head, kit: &head_live::Kit, painter: &mut head_live::paint::Painter, target: &LipMeasures) {
    let fit: &[(&str, f64, f64, f64)] = if std::env::var("LIPFIT_SHAPE").is_ok() { &LIP_SHAPE_FIT } else { &LIP_FIT };
    let world = kit.world(&kit.meta.values());
    let texels = lip_texels(h, head_live::paint::SIZE);
    let mut values: Vec<f64> = fit.iter().map(|(id, lo, hi, _)| kit.meta.paint.iter().find(|(k, _)| k == id).map_or(0.0, |(_, v)| *v).clamp(*lo, *hi)).collect();
    let mut steps: Vec<f64> = fit.iter().map(|f| f.3).collect();
    let eval = |values: &[f64], painter: &mut head_live::paint::Painter| {
        for ((id, ..), v) in fit.iter().zip(values) {
            assert!(painter.set_control(id, *v), "{id}");
        }
        let painted = painter.paint(kit, world.clone());
        let size = head_live::paint::SIZE;
        let rgb: Vec<u8> = painted.skin.as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
        let picture = image::RgbImage::from_raw(size, size, rgb).expect("the skin");
        lip_loss(&lip_measures(&texels, &picture, cheek_of(h, &picture)), target)
    };
    let started = std::time::Instant::now();
    let mut best = eval(&values, painter);
    let first = best;
    let mut evals = 1;
    // A slider keeps its step while a move helps, and halves it when neither move does, until every step is below a sixteenth of its
    // first or 30 rounds have passed.
    for _round in 0..30 {
        for k in 0..fit.len() {
            if steps[k] < fit[k].3 / 16.0 {
                continue;
            }
            let mut moved = false;
            for dir in [1.0, -1.0] {
                let mut trial = values.clone();
                trial[k] = (trial[k] + dir * steps[k]).clamp(fit[k].1, fit[k].2);
                if trial[k] == values[k] {
                    continue;
                }
                let l = eval(&trial, painter);
                evals += 1;
                if l < best {
                    best = l;
                    values = trial;
                    moved = true;
                    break;
                }
            }
            if !moved {
                steps[k] *= 0.5;
            }
        }
        if steps.iter().zip(fit).all(|(s, f)| *s < f.3 / 16.0) {
            break;
        }
    }
    eval(&values, painter);
    let set: Vec<String> = fit.iter().zip(&values).map(|((id, ..), v)| format!("{id}={:.3}", v)).collect();
    println!("fit {} loss {first:.0} to {best:.0} in {evals} paints, {:.0} s: {}", h.name, started.elapsed().as_secs_f64(), set.join(","));
}

/// The mean Lab colour of a picture over the face's skin, on one head's masks.
fn face_mean(head: &Head, picture: &image::RgbImage) -> [f64; 3] {
    let mut sum = [0.0; 3];
    let mut count = 0usize;
    let mut seen = vec![false; head.terms.len()];
    for (l, uv) in head.uv.iter().enumerate() {
        let m = head.layout_to_mesh[l];
        if seen[m] || !head.skin[m] {
            continue;
        }
        seen[m] = true;
        if let Some(c) = sample(picture, *uv) {
            for k in 0..3 {
                sum[k] += c[k];
            }
            count += 1;
        }
    }
    sum.map(|s| s / count.max(1) as f64)
}
