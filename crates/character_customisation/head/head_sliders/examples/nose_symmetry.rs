//! Where the nose sliders' asymmetry comes from: the base mesh's own symmetry, the zone's weights, a slider's movement before the
//! smoothing, and after it. Usage: `nose_symmetry <data folder> <slider set json> <slider name> <value>`.
use head_sliders::heads::World;
use head_sliders::measure::Frame;
use head_sliders::mesh::input::Input;
use head_sliders::set::{SMOOTHING, SliderSet};
use head_sliders::{V3, length, sub};

thread_local! { static BEST95: std::cell::Cell<f64> = const { std::cell::Cell::new(f64::NAN) }; }

fn pct(mut v: Vec<f64>, q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * q).round() as usize]
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let data = std::path::PathBuf::from(&a[1]);
    let input = Input::open(&data.join("input"));
    let f = head_sliders::feature::by_key("nose").unwrap();
    let world = World::load(&input, f);
    let mesh = &world.mesh;
    let frame = Frame::from_eyes(mesh.eyes);
    let local: Vec<V3> = mesh.first.iter().map(|&i| frame.local(mesh.base[i as usize])).collect();
    // the merged vertices of the nose: within 20 mm of the midline, from 60 mm below the eyes to 30 mm below
    let nose: Vec<usize> = (0..local.len()).filter(|&g| !mesh.hidden[g] && local[g][0].abs() < 20.0 && (-60.0..-30.0).contains(&local[g][1]) && local[g][2] > 15.0).collect();
    let mirror_of = |g: usize| -> (usize, f64) {
        let m = [-local[g][0], local[g][1], local[g][2]];
        (0..local.len()).filter(|&h| !mesh.hidden[h]).map(|h| (h, length(sub(local[h], m)))).min_by(|x, y| x.1.total_cmp(&y.1)).unwrap()
    };
    let pairs: Vec<(usize, usize, f64)> = nose.iter().map(|&g| { let (h, d) = mirror_of(g); (g, h, d) }).collect();
    let gap: Vec<f64> = pairs.iter().map(|p| p.2).collect();
    println!("{} nose vertices. Base mesh: distance from a vertex's mirror image to the nearest vertex, median {:.2} mm, 95% {:.2} mm, max {:.2} mm", nose.len(), pct(gap.clone(), 0.5), pct(gap.clone(), 0.95), pct(gap, 1.0));
    let zw: Vec<f64> = pairs.iter().map(|&(g, h, _)| (world.zone.weight[g] - world.zone.weight[h]).abs()).collect();
    println!("Zone weight, left against right: median {:.3}, 95% {:.3}, max {:.3}", pct(zw.clone(), 0.5), pct(zw.clone(), 0.95), pct(zw, 1.0));
    let set: SliderSet = serde_json::from_str(&std::fs::read_to_string(&a[2]).unwrap()).unwrap();
    let k = set.sliders.iter().position(|s| s.name == a[3]).unwrap_or_else(|| { assert_eq!(a[3], "bumps", "no slider named {}", a[3]); 0 });
    let mut values = vec![0.0; set.sliders.len()];
    values[k] = a[4].parse().unwrap();
    let zero = vec![0.0; set.sliders.len()];
    let asym = |p: &[V3], q: &[V3]| -> Vec<f64> {
        let pm = mesh.merge(p);
        let qm = mesh.merge(q);
        let mv = |g: usize| -> V3 { frame_dir(&frame, sub(pm[g], qm[g])) };
        pairs.iter().map(|&(g, h, _)| { let (u, w) = (mv(g), mv(h)); 1000.0 / frame.scale * frame.scale * length([u[0] + w[0], u[1] - w[1], u[2] - w[2]]) / 1.0 }).collect()
    };
    let surf = |p: &[V3]| -> f64 {
        let sf = head_sliders::measure::Surface::new(p, &mesh.triangles, &frame);
        // the tip: the front-most point of the midline between 60 and 30 mm below the eyes
        let mid = sf.front(0, 0.0, 1, -60.0, 121);
        let (k, tz) = mid.iter().enumerate().filter(|(_, z)| !z.is_nan()).fold((0, f64::MIN), |a, (k, &z)| if z > a.1 { (k, z) } else { a });
        let ty = -60.0 + k as f64 * 0.25;
        let rows: Vec<Vec<f64>> = (0..41).map(|j| sf.front(1, ty - 5.0 + 0.25 * j as f64, 0, -15.0, 121)).collect();
        let mut best = f64::MAX;
        for m in -12..=12 {
            let shift = m as f64 * 0.1;
            let mut d = Vec::new();
            for r in &rows {
                for i in 0..121 {
                    let x = -15.0 + 0.25 * i as f64;
                    if x.abs() > 11.0 { continue; }
                    let xm = 2.0 * shift - x;
                    let u = (xm + 15.0) / 0.25;
                    let (a, b) = (u.floor() as isize, u.floor() as isize + 1);
                    if a < 0 || b > 120 { continue; }
                    let t = u - a as f64;
                    let zm = r[a as usize] * (1.0 - t) + r[b as usize] * t;
                    let z = r[i];
                    if z.is_nan() || zm.is_nan() || tz - z.max(zm) > 6.0 { continue; }
                    d.push((z - zm).abs());
                }
            }
            if d.len() < 200 { continue; }
            let med = pct(d.clone(), 0.5);
            if med < best { best = med; best = best.min(med); }
            let _ = &d;
            if med <= best { BEST95.with(|b| b.set(pct(d, 0.95))); }
        }
        BEST95.with(|b| b.get())
    };
    if a[3] == "bumps" {
        // the hidden vertices and the zone's weights within 15 mm of the tip, per side
        let tip = [0.0, -43.8, 41.0];
        for side in [-1.0, 1.0] {
            let near: Vec<usize> = (0..local.len()).filter(|&g| local[g][0] * side > 0.3 && length(sub(local[g], tip)) < 15.0).collect();
            let hid = near.iter().filter(|&&g| mesh.hidden[g]).count();
            let w: f64 = near.iter().map(|&g| world.zone.weight[g]).sum::<f64>() / near.len() as f64;
            println!("side {side:+}: {} merged vertices within 15 mm of the tip, {hid} hidden, mean zone weight {w:.3}", near.len());
        }
        // a field that is symmetrical by construction: a Gaussian centred on the midline at the tip, moving forward (z) or up (y)
        for (sigma, axis) in [(4.0, 2), (4.0, 1), (8.0, 2), (2.0, 2)] {
            let p: Vec<V3> = mesh.base.iter().map(|&q| {
                let l = frame.local(q);
                let g = (-0.5 * (length(sub(l, tip)) / sigma).powi(2)).exp();
                head_sliders::add(q, head_sliders::scale(frame.axes[axis], 0.003 * g))
            }).collect();
            println!("a symmetrical Gaussian of {sigma} mm on axis {axis}, 3 mm high: asymmetry {:.2} mm (base {:.2})", surf(&p), surf(&mesh.base));
        }
        let b = head_sliders::maker::bumps(f, mesh, &world.zone, &world.base_nose);
        let mut worst = Vec::new();
        for (i, m) in b.movements.iter().enumerate() {
            let peak = m.iter().map(|d| length(*d)).fold(0.0, f64::max);
            if peak < 1e-9 || b.parts[i] != "tip" { continue; }
            let p: Vec<V3> = mesh.base.iter().zip(m).map(|(q, d)| head_sliders::add(*q, head_sliders::scale(*d, 0.003 / peak))).collect();
            worst.push((surf(&p), i, b.centres[i]));
        }
        worst.sort_by(|x, y| y.0.total_cmp(&x.0));
        for (w, i, c) in worst.iter().take(12) { println!("tip bump {i} at ({:+.2},{:+.2},{:+.2}) axis {}: asymmetry {w:.2} mm with a 3 mm move", c[0], c[1], c[2], i % 3); }
        println!("{} tip bumps, median asymmetry {:.2}", worst.len(), pct(worst.iter().map(|w| w.0).collect(), 0.5));
        return;
    }
    let un = set.unsmoothed(&mesh.base, &values);
    let un0 = set.unsmoothed(&mesh.base, &zero);
    let sm = world.smoother.smooth(&un, SMOOTHING);
    let sm0 = world.smoother.smooth(&un0, SMOOTHING);
    println!("{} at {}: tip asymmetry (95th percentile, mm): base before smoothing {:.2}, base after {:.2}, slider before smoothing {:.2}, slider after {:.2}", a[3], a[4], surf(&un0), surf(&sm0), surf(&un), surf(&sm));
}

/// A movement in metres, turned into the frame's axes, in millimetres of the real head.
fn frame_dir(frame: &Frame, d: V3) -> V3 {
    let dot = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    [1000.0 * dot(d, frame.axes[0]), 1000.0 * dot(d, frame.axes[1]), 1000.0 * dot(d, frame.axes[2])]
}
