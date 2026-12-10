//! Tests whether a painter's light, worked out on our head's shape, explains the light and shade painted into a KOTOR head's texture
//! better than the measured terms of `head_paint::light_shade` (issue 66, "Skin style"). This is an analysis tool and never ships.
//!
//! The KOTOR texture is read as it was carried into our layout (`kotor_bake`). At each vertex of the face's skin the tool takes the
//! texture's L* less the head's cheek, as `shade_measure` does. It then fits sets of terms to it by least squares and prints how much of
//! its spread each set explains. The light terms are a soft key light from the front and above, its sheen seen from the front, the
//! light of the sky that the head's own surface lets through, and how far the skin stands out of the skin round it at three sizes.
//!
//! Usage: light_fit <bake dir> <out dir> <kit folder>=<KOTOR head> ...

use head_paint::colour::srgb_to_lab;
use head_paint::light_shade::{LIGHT_NAMES, Places, ShadeLandmarks, TERMS, light_terms, terms, vertex_normals};
use head_paint::paint::HeadDetail;
use head_paint::shading::ShapeMaps;
use std::path::{Path, PathBuf};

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

/// The bake's mean Lab colour within 2 texels of a layout point, or `None` where fewer than half its texels are painted.
fn sample(bake: &image::RgbImage, uv: [f64; 2]) -> Option<[f64; 3]> {
    let n = bake.width() as i64;
    let (x, y) = ((uv[0] * n as f64) as i64, ((1.0 - uv[1]) * n as f64) as i64);
    let (mut sum, mut count) = ([0.0; 3], 0);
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

struct Head {
    name: String,
    target: Vec<Option<f64>>,
    old: Vec<[f64; TERMS]>,
    light: Vec<Vec<f64>>,
    /// With `PLANES`, the planes light at every vertex (`planes_terms`).
    planes: Vec<Vec<f64>>,
    /// Whether a vertex lies within 25 mm of either cheek's middle.
    cheek: Vec<bool>,
    uv: Vec<[f64; 2]>,
    layout_triangles: Vec<[u32; 3]>,
    layout_to_mesh: Vec<usize>,
}

fn load(folder: &Path, bake: &image::RgbImage, name: &str) -> Head {
    let kit = head_live::Kit::read(folder).unwrap_or_else(|e| panic!("{e}"));
    let positions = kit.world(&kit.meta.values());
    let uv: Vec<[f64; 2]> = kit.paint_uv.as_chunks::<2>().0.to_vec();
    let layout_triangles: Vec<[u32; 3]> = kit.paint_triangles.as_chunks::<3>().0.to_vec();
    let layout_to_mesh: Vec<usize> = kit.paint_to_head.iter().map(|&v| v as usize).collect();
    let mesh_triangles: Vec<[u32; 3]> = kit.head_triangles.as_chunks::<3>().0.to_vec();
    let detail = HeadDetail::new(&uv, &layout_triangles, &layout_to_mesh, &positions).expect("the head's landmarks");
    let lm = ShadeLandmarks::of(&detail).expect("the head's landmarks");
    let start = std::time::Instant::now();
    let maps = ShapeMaps::compute(&positions, &mesh_triangles);
    if std::env::var("TIME_CHEEK").is_ok() {
        println!("{name}: shape maps took {:?}", start.elapsed());
        let start = std::time::Instant::now();
        let _ = HeadDetail::new(&uv, &layout_triangles, &layout_to_mesh, &positions);
        println!("{name}: head detail took {:?}", start.elapsed());
    }
    let normals = vertex_normals(&positions, &mesh_triangles, &lm);
    let old = terms(&positions, &normals, &maps, &lm, &Places::MEASURED);
    let f = lm.frame;
    let mouth = [0, 1, 2].map(|k| 0.5 * (lm.mouth_corner[0][k] + lm.mouth_corner[1][k]));
    let half_mouth = 0.5 * length(sub(lm.mouth_corner[1], lm.mouth_corner[0]));
    let eyes = [0, 1, 2].map(|k| 0.25 * (lm.eye_inner[0][k] + lm.eye_outer[0][k] + lm.eye_inner[1][k] + lm.eye_outer[1][k]));
    let cheeks = [0, 1].map(|s| add(add(lm.lower_lid[s], f.up, -17.0), f.out(s), 4.0));
    let mut lab: Vec<Option<[f64; 3]>> = vec![None; positions.len()];
    for (l, uv) in uv.iter().enumerate() {
        let m = layout_to_mesh[l];
        if lab[m].is_none() {
            lab[m] = sample(bake, *uv);
        }
    }
    let mut skin = vec![false; positions.len()];
    let mut at_cheek = Vec::new();
    for (i, p) in positions.iter().enumerate() {
        let p = p.map(|x| 1000.0 * x);
        let r = sub(p, eyes);
        let (x, y, z) = (dot(r, f.across), dot(r, f.up), dot(r, f.forward));
        let lids = (0..2).any(|s| to_segment(p, lm.eye_inner[s], lm.eye_outer[s]) < 4.5);
        let brows = (0..2).any(|s| to_segment(p, lm.brows[s][0], lm.brows[s][1]).min(to_segment(p, lm.brows[s][1], lm.brows[s][2])) < 4.0);
        let m = sub(p, mouth);
        let lips = dot(m, f.across).abs() < half_mouth + 2.0 && dot(m, f.up).abs() < 10.0;
        let nostrils = to_segment(p, lm.nose_wing[0], lm.nose_wing[1]) < 4.0 && dot(sub(p, lm.nose_tip), f.up) < 0.0;
        let face = y < 40.0 && y > -100.0 && z > -45.0 && x.abs() < 68.0 && normals[i][1].is_finite();
        skin[i] = face && !lids && !brows && !lips && !nostrils;
        if let (true, Some(c)) = (cheeks.iter().any(|c| length(sub(p, *c)) < 12.0), lab[i]) {
            at_cheek.push(c[0]);
        }
    }
    let cheek = median(&mut at_cheek);
    let target = (0..positions.len()).map(|i| lab[i].filter(|_| skin[i]).map(|c| c[0] - cheek)).collect();
    let skin_lab: Vec<[f64; 3]> = (0..positions.len()).filter(|&i| skin[i]).filter_map(|i| lab[i]).collect();
    let n = skin_lab.len() as f64;
    let mean: [f64; 3] = std::array::from_fn(|k| skin_lab.iter().map(|c| c[k]).sum::<f64>() / n);
    let slope = |k: usize, keep: &dyn Fn(f64) -> bool| {
        let kept: Vec<&[f64; 3]> = skin_lab.iter().filter(|c| keep(c[0] - mean[0])).collect();
        let (sxy, sxx) = kept.iter().fold((0.0, 0.0), |(xy, xx), c| (xy + (c[0] - mean[0]) * (c[k] - mean[k]), xx + (c[0] - mean[0]).powi(2)));
        sxy / sxx
    };
    println!(
        "{name}: face mean L* {:.1} a* {:.1} b* {:.1}, cheek L* {cheek:.1}; per L* lighter than the mean a* {:+.3} b* {:+.3}; per L* darker a* {:+.3} b* {:+.3}",
        mean[0], mean[1], mean[2], slope(1, &|d| d > 0.0), slope(2, &|d| d > 0.0), -slope(1, &|d| d < 0.0), -slope(2, &|d| d < 0.0)
    );
    if std::env::var("TIME_CHEEK").is_ok() {
        let start = std::time::Instant::now();
        let c = head_paint::light_shade::cheek_modelling(&positions, &normals, &lm);
        let start2 = std::time::Instant::now();
        let _ = head_paint::light_shade::patterns(&positions, &mesh_triangles, &maps, &lm);
        println!("{name}: patterns took {:?}", start2.elapsed());
        let took = start.elapsed();
        let (sum, sq) = c.iter().fold((0.0, 0.0), |(s, q), v| (s + v, q + v * v));
        println!("{name}: {} vertices, cheek modelling took {took:?}, sum {sum:.9} squares {sq:.9}", positions.len());
    }
    let light = light_terms(&normals, &maps, &f).iter().map(|t| t.to_vec()).collect();
    let planes = if std::env::var("PLANES").is_ok() { planes_terms(&positions, &normals, &skin, &f) } else { vec![Vec::new(); positions.len()] };
    let cheek: Vec<bool> = positions.iter().map(|p| cheeks.iter().any(|c| length(sub(p.map(|x| 1000.0 * x), *c)) < 25.0)).collect();
    if std::env::var("BANDS").is_ok() {
        // The texture's L* less its Gaussian mean over 4 mm and over 10 mm, as a root mean square on the cheeks and over the face.
        let mm: Vec<[f64; 3]> = positions.iter().map(|p| p.map(|x| 1000.0 * x)).collect();
        let lit: Vec<usize> = (0..mm.len()).filter(|&i| target_of(&lab, &skin, i).is_some()).collect();
        let blur = |r: f64, i: usize| {
            let (mut sum, mut w) = (0.0, 0.0);
            for &j in &lit {
                let d2 = dot(sub(mm[j], mm[i]), sub(mm[j], mm[i]));
                if d2 < 9.0 * r * r {
                    let k = (-0.5 * d2 / (r * r)).exp();
                    sum += k * lab[j].map_or(0.0, |c| c[0]);
                    w += k;
                }
            }
            sum / w
        };
        let mut line = format!("{name} bands:");
        for (lo, hi) in [(0.0, 4.0), (4.0, 10.0), (10.0, 25.0)] {
            let (mut c, mut cn, mut f, mut fnn) = (0.0, 0, 0.0, 0);
            for &i in &lit {
                let l = lab[i].map_or(0.0, |c| c[0]);
                let a = if lo == 0.0 { l } else { blur(lo, i) };
                let v = (a - blur(hi, i)).powi(2);
                f += v;
                fnn += 1;
                if cheek[i] {
                    c += v;
                    cn += 1;
                }
            }
            line += &format!("  {lo}-{hi} mm cheeks {:.2} face {:.2}", (c / f64::from(cn)).sqrt(), (f / f64::from(fnn)).sqrt());
        }
        println!("{line}");
        // How the fine detail's strength follows the painted light: the fine detail is L* less its 4 mm mean, its strength the root of
        // its square's 4 mm mean, and the light the 10 mm mean less the face's. Strength is grouped by the light in steps of 5 L*.
        let fine: Vec<f64> = (0..mm.len()).map(|i| if lit.contains(&i) { lab[i].map_or(0.0, |c| c[0]) - blur(4.0, i) } else { 0.0 }).collect();
        let face_mean = lit.iter().map(|&i| lab[i].map_or(0.0, |c| c[0])).sum::<f64>() / lit.len() as f64;
        let mut groups: std::collections::BTreeMap<i64, (f64, usize)> = Default::default();
        for &i in &lit {
            let (mut sum, mut w) = (0.0, 0.0);
            for &j in &lit {
                let d2 = dot(sub(mm[j], mm[i]), sub(mm[j], mm[i]));
                if d2 < 144.0 {
                    let k = (-0.5 * d2 / 16.0).exp();
                    sum += k * fine[j] * fine[j];
                    w += k;
                }
            }
            let light = blur(10.0, i) - face_mean;
            let g = groups.entry((light / 5.0).round() as i64).or_default();
            g.0 += (sum / w).sqrt();
            g.1 += 1;
        }
        let row: Vec<String> = groups.iter().filter(|(_, g)| g.1 >= 30).map(|(k, g)| format!("{:+}:{:.1}", 5 * k, g.0 / g.1 as f64)).collect();
        println!("{name} fine detail by light: {}", row.join("  "));
    }
    Head { name: name.into(), target, old, light, planes, cheek, uv, layout_triangles, layout_to_mesh }
}

/// A painter's light on the large planes of the face: the normals averaged over a Gaussian of 6 mm and of 12 mm, lit by a key light 30
/// degrees above the front through three narrow ramps of the light's cosine, and how far each plane faces up. A ramp gives a plane that
/// faces the light a flat light and turns dark over a short span where the plane turns away, as a painter's terminator does.
fn planes_terms(positions: &[[f64; 3]], normals: &[[f64; 3]], skin: &[bool], f: &head_paint::folds::FaceFrame) -> Vec<Vec<f64>> {
    let mm: Vec<[f64; 3]> = positions.iter().map(|p| p.map(|x| 1000.0 * x)).collect();
    let near: Vec<usize> = (0..mm.len()).filter(|&i| skin[i] && normals[i][0].is_finite()).collect();
    let up = 30f64.to_radians();
    let key = add(f.forward.map(|x| x * up.cos()), f.up, up.sin());
    let ramp = |a: f64, b: f64, x: f64| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    (0..mm.len())
        .map(|i| {
            if !skin[i] {
                return vec![0.0; 8];
            }
            [6.0, 12.0]
                .iter()
                .flat_map(|&r: &f64| {
                    let mut n = [0.0; 3];
                    for &j in &near {
                        let d2 = dot(sub(mm[j], mm[i]), sub(mm[j], mm[i]));
                        if d2 < 9.0 * r * r {
                            n = add(n, normals[j], (-0.5 * d2 / (r * r)).exp());
                        }
                    }
                    let n = n.map(|x| x / length(n));
                    let c = dot(n, key);
                    [ramp(0.55, 0.75, c), ramp(0.75, 0.9, c), ramp(0.9, 0.98, c), dot(n, f.up)]
                })
                .collect()
        })
        .collect()
}

fn target_of(lab: &[Option<[f64; 3]>], skin: &[bool], i: usize) -> Option<f64> {
    lab[i].filter(|_| skin[i]).map(|c| c[0])
}

/// Fits `rows` (terms, target) with an intercept by least squares, and gives the gains and the share of the target's spread explained.
fn fit(rows: &[(Vec<f64>, f64)]) -> (Vec<f64>, f64, f64) {
    let k = rows[0].0.len();
    let n = rows.len() as f64;
    let mean_t = rows.iter().map(|r| r.1).sum::<f64>() / n;
    let centre: Vec<f64> = (0..k).map(|j| rows.iter().map(|r| r.0[j]).sum::<f64>() / n).collect();
    let mut m = vec![vec![0.0; k + 1]; k];
    for (a, b) in rows {
        for i in 0..k {
            for j in 0..k {
                m[i][j] += (a[i] - centre[i]) * (a[j] - centre[j]);
            }
            m[i][k] += (a[i] - centre[i]) * (b - mean_t);
        }
    }
    for (i, row) in m.iter_mut().enumerate() {
        row[i] += 1e-6 * n;
    }
    for c in 0..k {
        let p = (c..k).max_by(|&a, &b| m[a][c].abs().total_cmp(&m[b][c].abs())).unwrap_or(c);
        m.swap(c, p);
        for r in 0..k {
            if r != c {
                let s = m[r][c] / m[c][c];
                for j in c..=k {
                    m[r][j] -= s * m[c][j];
                }
            }
        }
    }
    let g: Vec<f64> = (0..k).map(|i| m[i][k] / m[i][i]).collect();
    let intercept = mean_t - g.iter().zip(&centre).map(|(g, c)| g * c).sum::<f64>();
    let total: f64 = rows.iter().map(|r| (r.1 - mean_t).powi(2)).sum();
    let left: f64 = rows.iter().map(|(a, b)| (b - intercept - a.iter().zip(&g).map(|(x, y)| x * y).sum::<f64>()).powi(2)).sum();
    (g, intercept, 1.0 - left / total)
}

/// Draws a value per mesh vertex over the layout into a grey picture, 128 at zero and 4 grey steps per L*.
fn picture(head: &Head, values: &[Option<f64>], path: &Path) {
    const SIZE: u32 = 1024;
    let mut img = image::RgbImage::from_pixel(SIZE, SIZE, image::Rgb([0, 0, 80]));
    for t in &head.layout_triangles {
        let v: Option<Vec<f64>> = t.iter().map(|&i| values[head.layout_to_mesh[i as usize]]).collect();
        let Some(v) = v else { continue };
        let q = t.map(|i| {
            let uv = head.uv[i as usize];
            [uv[0] * f64::from(SIZE), (1.0 - uv[1]) * f64::from(SIZE)]
        });
        let (x0, x1) = (q.iter().map(|p| p[0]).fold(f64::MAX, f64::min) as i64, q.iter().map(|p| p[0]).fold(f64::MIN, f64::max) as i64);
        let (y0, y1) = (q.iter().map(|p| p[1]).fold(f64::MAX, f64::min) as i64, q.iter().map(|p| p[1]).fold(f64::MIN, f64::max) as i64);
        let d = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1]);
        if d.abs() < 1e-9 {
            continue;
        }
        for y in y0.max(0)..=y1.min(i64::from(SIZE) - 1) {
            for x in x0.max(0)..=x1.min(i64::from(SIZE) - 1) {
                let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                let b1 = ((px - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (py - q[0][1])) / d;
                let b2 = ((q[1][0] - q[0][0]) * (py - q[0][1]) - (px - q[0][0]) * (q[1][1] - q[0][1])) / d;
                let b0 = 1.0 - b1 - b2;
                if b0 < -1e-6 || b1 < -1e-6 || b2 < -1e-6 {
                    continue;
                }
                let g = (128.0 + 4.0 * (b0 * v[0] + b1 * v[1] + b2 * v[2])).clamp(0.0, 255.0) as u8;
                img.put_pixel(x as u32, y as u32, image::Rgb([g, g, g]));
            }
        }
    }
    img.save(path).expect("a picture");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (bakes, out) = (PathBuf::from(&args[0]), PathBuf::from(&args[1]));
    std::fs::create_dir_all(&out).expect("the out dir");
    if std::env::var("POOL").is_ok() {
        pool(&bakes, &out, &args[2..]);
        return;
    }
    for pair in &args[2..] {
        let (folder, name) = pair.split_once('=').expect("<kit folder>=<KOTOR head>");
        let bake = image::open(bakes.join(format!("{name}_ours.jpg"))).unwrap_or_else(|e| panic!("{name}: {e}")).to_rgb8();
        let head = load(Path::new(folder), &bake, name);
        let rows = |pick: &dyn Fn(usize) -> Vec<f64>| -> Vec<(Vec<f64>, f64)> {
            (0..head.target.len()).filter_map(|i| head.target[i].map(|t| (pick(i), t))).collect()
        };
        let spread = {
            let r = rows(&|_| vec![0.0]);
            let mean = r.iter().map(|r| r.1).sum::<f64>() / r.len() as f64;
            (r.iter().map(|r| (r.1 - mean).powi(2)).sum::<f64>() / r.len() as f64).sqrt()
        };
        println!("== {} on {folder}: spread {spread:.1} L*", head.name);
        let old = rows(&|i| head.old[i].to_vec());
        println!("old 16 terms explain {:.1}%", 100.0 * fit(&old).2);
        let light = rows(&|i| head.light[i].clone());
        let (g, intercept, share) = fit(&light);
        println!("light terms explain {:.1}%", 100.0 * share);
        for (j, name) in LIGHT_NAMES.iter().enumerate() {
            let without = rows(&|i| head.light[i].iter().enumerate().filter(|&(k, _)| k != j).map(|(_, v)| *v).collect());
            let r = light.iter().map(|r| r.0[j]).collect::<Vec<_>>();
            let mean = r.iter().sum::<f64>() / r.len() as f64;
            let typical = (r.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / r.len() as f64).sqrt();
            println!("  {name:<20} gain {:+9.2}  typical {:+6.2} L*  loss without it {:5.2} points", g[j], g[j] * typical, 100.0 * (share - fit(&without).2));
        }
        let both = rows(&|i| [head.old[i].to_vec(), head.light[i].clone()].concat());
        println!("both explain {:.1}%", 100.0 * fit(&both).2);
        let fitted: Vec<Option<f64>> = (0..head.target.len())
            .map(|i| head.target[i].map(|_| intercept + head.light[i].iter().zip(&g).map(|(x, y)| x * y).sum::<f64>()))
            .collect();
        picture(&head, &head.target, &out.join(format!("{}_kotor.png", head.name)));
        picture(&head, &fitted, &out.join(format!("{}_light_fit.png", head.name)));
    }
}

/// Fits one set of gains, the old terms and the light terms together, to every head given, each head weighing the same, and prints the
/// gains and the share of each head's spread they explain. With `POOL_PICTURES`, it also draws each head's fit.
fn pool(bakes: &Path, out: &Path, pairs: &[String]) {
    let heads: Vec<Head> = pairs
        .iter()
        .map(|pair| {
            let (folder, name) = pair.split_once('=').expect("<kit folder>=<KOTOR head>");
            let bake = image::open(bakes.join(format!("{name}_ours.jpg"))).unwrap_or_else(|e| panic!("{name}: {e}")).to_rgb8();
            load(Path::new(folder), &bake, name)
        })
        .collect();
    if let Ok(name) = std::env::var("MEDIAN") {
        let median_of: Vec<Option<f64>> = (0..heads[0].target.len())
            .map(|i| {
                let mut v: Vec<f64> = heads.iter().filter_map(|h| h.target[i]).collect();
                (v.len() * 2 > heads.len()).then(|| median(&mut v))
            })
            .collect();
        picture(&heads[0], &median_of, &out.join(format!("median_{name}.png")));
    }
    // Terms left out of the fit, by number in the order of `light_shade::all_terms`, such as the sheen's three.
    let dropped: Vec<usize> = std::env::var("DROP").ok().iter().flat_map(|d| d.split(',')).filter_map(|k| k.parse().ok()).collect();
    let terms_of = |h: &Head, i: usize| {
        [h.old[i].to_vec(), h.light[i].clone(), h.planes[i].clone()].concat().into_iter().enumerate().map(|(k, v)| if dropped.contains(&k) { 0.0 } else { v }).collect::<Vec<_>>()
    };
    let mut rows = Vec::new();
    let largest = heads.iter().map(|h| h.target.iter().flatten().count()).max().unwrap_or(1);
    for h in &heads {
        let mine: Vec<(Vec<f64>, f64)> = (0..h.target.len()).filter_map(|i| h.target[i].map(|t| (terms_of(h, i), t))).collect();
        // Each head weighs the same: a head with fewer points repeats some of them.
        for k in 0..largest {
            rows.push(mine[k * mine.len() / largest].clone());
        }
    }
    let (g, intercept, share) = fit(&rows);
    println!("pooled over {} heads explains {:.1}%", heads.len(), 100.0 * share);
    println!("gains {:?} intercept {intercept:.2}", g.iter().map(|x| (x * 1000.0).round() / 1000.0).collect::<Vec<_>>());
    let mut ratios = Vec::new();
    for h in &heads {
        let pairs: Vec<(f64, f64)> = (0..h.target.len())
            .filter_map(|i| h.target[i].map(|t| (intercept + terms_of(h, i).iter().zip(&g).map(|(x, y)| x * y).sum::<f64>(), t)))
            .collect();
        let mean = pairs.iter().map(|p| p.1).sum::<f64>() / pairs.len() as f64;
        let fmean = pairs.iter().map(|p| p.0).sum::<f64>() / pairs.len() as f64;
        let total: f64 = pairs.iter().map(|p| (p.1 - mean).powi(2)).sum();
        let left: f64 = pairs.iter().map(|p| (p.1 - mean - (p.0 - fmean)).powi(2)).sum();
        let fspread = (pairs.iter().map(|p| (p.0 - fmean).powi(2)).sum::<f64>() / pairs.len() as f64).sqrt();
        let spread = (total / pairs.len() as f64).sqrt();
        let on_cheek: Vec<(f64, f64)> = (0..h.target.len())
            .filter(|&i| h.cheek[i])
            .filter_map(|i| h.target[i].map(|t| (intercept + terms_of(h, i).iter().zip(&g).map(|(x, y)| x * y).sum::<f64>(), t)))
            .collect();
        let cm = on_cheek.iter().map(|p| p.1).sum::<f64>() / on_cheek.len() as f64;
        let cf = on_cheek.iter().map(|p| p.0).sum::<f64>() / on_cheek.len() as f64;
        let ctotal: f64 = on_cheek.iter().map(|p| (p.1 - cm).powi(2)).sum();
        let cleft: f64 = on_cheek.iter().map(|p| (p.1 - cm - (p.0 - cf)).powi(2)).sum();
        let cspread = (ctotal / on_cheek.len() as f64).sqrt();
        let cfspread = (on_cheek.iter().map(|p| (p.0 - cf).powi(2)).sum::<f64>() / on_cheek.len() as f64).sqrt();
        println!(
            "  {:<8} explains {:5.1}%  spread KOTOR {spread:.1} fit {fspread:.1} L*; on the cheeks explains {:5.1}%  spread KOTOR {cspread:.1} fit {cfspread:.1} L*",
            h.name,
            100.0 * (1.0 - left / total),
            100.0 * (1.0 - cleft / ctotal)
        );
        ratios.push(spread / fspread);
        if std::env::var("POOL_PICTURES").is_ok() {
            let fitted: Vec<Option<f64>> = (0..h.target.len())
                .map(|i| h.target[i].map(|_| intercept + terms_of(h, i).iter().zip(&g).map(|(x, y)| x * y).sum::<f64>()))
                .collect();
            picture(h, &fitted, &out.join(format!("{}_pool_fit.png", h.name)));
        }
    }
    let scale = median(&mut ratios);
    println!("scaled by {scale:.3}: {:?}", g.iter().map(|x| (x * scale * 1000.0).round() / 1000.0).collect::<Vec<_>>());
}
