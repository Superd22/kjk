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
        let pattern = head_paint::light_shade::pattern(&h.positions, &h.mesh_triangles, &h.maps, &h.lm);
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
        let painted = painter.paint(kit.world(&kit.meta.values()));
        let size = head_live::paint::SIZE;
        let rgb: Vec<u8> = painted.skin.as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
        let picture = image::RgbImage::from_raw(size, size, rgb).expect("the skin");
        if std::env::var("SAVE").is_ok() {
            picture.save(std::env::temp_dir().join(format!("ours_{}.png", h.name))).expect("a picture");
        }
        show(&format!("ours {}", h.name), &contrast(&zone_means(h, &picture)));
        let sp = spread(h, &picture);
        println!("spread ours {:<8} L* {:.1} a* {:.1} b* {:.1}", h.name, sp[0], sp[1], sp[2]);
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
