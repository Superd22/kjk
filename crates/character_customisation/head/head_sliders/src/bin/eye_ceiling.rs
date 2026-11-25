//! How close the eye curve construction (`head_eye_curve`) can come to KOTOR's eye openings when the curve is KOTOR's own outline, with
//! no handle in between. This is link 8 of the top of the face (`docs/research/head-notes/kjk-top-face-v4-2026-11-24.md`).
//!
//! Usage: `eye_ceiling <data> <out folder>`, with `CEILING_HEADS` a comma list of heads, `VIEWER_DATA` viewer 2's data folder (its
//! `nose/data`) and `EYE_VALUES` a folder of each head's slider values in viewer 2 (`<head>.json`, from `v2values.mjs`). The curve's
//! construction cannot be run twice on the same head, so each head is first built natively from its values with the same slider sets as
//! viewer 2, without the curve. The throat construction is left out, as viewer 2 leaves it out with the jaw of version 4. Each head is
//! then built on up to three curves and written as an .obj of its visible triangles (metres, the fit's frame):
//! - `<head>_own.obj`, on its own handles, which must give back viewer 2's build;
//! - `<head>_free.obj`, on the outline in `EYE_TARGETS/<head>.json`, when that file exists;
//! - `<head>_handles.obj`, on the handles in `EYE_FITTED/<head>.json`, when that file exists.
//!
//! With `EYE_BALLS`, each eyeball is first moved and scaled as `EYE_BALLS/<head>.json` asks: a list of {"centre" (metres), "scale"}, each
//! applied to the eyeball whose centre lies nearest. The maker reads the eyeball from its ring of 8 vertices, so only those move. With
//! `EYE_BY_SLIDERS` as well, the eyes are moved instead by solving the sliders that move the whole eye, so the skin round them follows,
//! and the solved values are written to `<head>_values.json`.
//!
//! A target file holds, per side ("left" and "right"), the "upper" and "lower" arches from the inner corner to the outer corner, as points
//! on our eyeball (metres, the fit's frame). `<head>_balls.json` gives our two eyeballs (centre in metres, radius in metres) and the
//! maker's eye frame for each, so that `top_v4/eye_fit.py` can fit the ten handles to the same outline.

use head_eye_curve::curve::{Target, to_eye};
use head_eye_curve::maker::{Maker, Mesh};
use head_sliders::heads::{parallel, threads};
use head_sliders::mesh::input::Input;
use head_sliders::set::SliderSet;
use head_sliders::{V3, add, length, normalize, sub};
use std::path::PathBuf;

fn read_f32(path: PathBuf) -> Vec<V3> {
    let b = std::fs::read(path).unwrap();
    let flat: Vec<f64> = b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f64).collect();
    flat.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
}

/// Viewer 2's feature sets, in its order: the jaw of version 4 (`v4zi`), and the skull's set without the throat's sliders.
const SETS: [&str; 7] = ["nose/sliders_r5_slide.json", "jaw/sliders_v4zi.json", "brow/sliders.json", "cheeks/sliders.json", "eyes/sliders_curve.json", "lips/sliders_r2.json", "skull/sliders.json"];

/// The ten handles of each eye, the head's left first, from a values file: a handle's slider sets both eyes, and a slider whose measure
/// ends with `set::RIGHT` adds to the right eye's.
fn handles(path: PathBuf) -> Option<[[f64; head_sliders::set::N_HANDLES]; 2]> {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    let a: Vec<serde_json::Value> = match v.as_array() {
        Some(a) => a.clone(),
        None => v["meta"].as_array()?.iter().zip(v["values"].as_array()?).map(|(m, x)| serde_json::json!({ "measure": m["measure"], "value": x })).collect(),
    };
    let value = |name: &str| a.iter().find(|m| m["measure"].as_str() == Some(name)).and_then(|m| m["value"].as_f64()).unwrap_or(0.0);
    let left: [f64; head_sliders::set::N_HANDLES] = std::array::from_fn(|k| value(head_eye_curve::curve::HANDLES[k]));
    Some([left, std::array::from_fn(|k| left[k] + value(&format!("{}{}", head_eye_curve::curve::HANDLES[k], head_sliders::set::RIGHT)))])
}

fn points(v: &serde_json::Value) -> Vec<V3> {
    v.as_array().unwrap().iter().map(|p| [0, 1, 2].map(|c| p[c].as_f64().unwrap())).collect()
}

fn write_obj(path: PathBuf, p: &[V3], t: &[[u32; 3]]) {
    let mut s = String::new();
    for q in p {
        s += &format!("v {} {} {}\n", q[0], q[1], q[2]);
    }
    for f in t {
        s += &format!("f {} {} {}\n", f[0] + 1, f[1] + 1, f[2] + 1);
    }
    std::fs::write(path, s).unwrap();
}

/// The positions (metres, float32) of a build and of the finer vertices below its lower lids, for viewer 2 (`top_v4/eyejob.py`).
fn write_bin(path: PathBuf, p: &[V3], extra: &[V3]) {
    let flat = |v: &[V3]| v.iter().flat_map(|q| q.map(|x| (x as f32).to_le_bytes())).flatten().collect::<Vec<u8>>();
    std::fs::write(&path, flat(p)).unwrap();
    std::fs::write(path.with_extension("extra.bin"), flat(extra)).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let input = Input::open(&PathBuf::from(&args[1]).join("input"));
    let out = PathBuf::from(&args[2]);
    std::fs::create_dir_all(&out).unwrap();
    let mesh = input.head_mesh();
    let seen: Vec<[u32; 3]> = mesh.triangles.iter().filter(|t| t.iter().all(|&v| !mesh.hidden[mesh.group[v as usize] as usize])).copied().collect();
    let env = |k: &str| std::env::var(k).ok().map(PathBuf::from);
    let (data, own, targets, fitted) = (env("VIEWER_DATA").expect("VIEWER_DATA"), env("EYE_VALUES").expect("EYE_VALUES"), env("EYE_TARGETS"), env("EYE_FITTED"));
    let sets: Vec<SliderSet> = SETS
        .iter()
        .map(|f| {
            let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(data.join(f)).unwrap()).unwrap();
            if f.starts_with("skull") {
                v["sliders"].as_array_mut().unwrap().retain(|s| s["kind"].as_str() != Some("throat"));
            }
            // EYE_EXTEND="<name>,<name>" lets those eye sliders go on past their end keys (`Slider::extend`), so that the solve below
            // can reach eyeballs deeper or larger than the keys do
            if f.starts_with("eyes") {
                if let Some(names) = env("EYE_EXTEND").map(|p| p.to_string_lossy().to_string()) {
                    for sl in v["sliders"].as_array_mut().unwrap() {
                        if names.split(',').any(|n| sl["name"].as_str() == Some(n)) {
                            sl["extend"] = serde_json::Value::Bool(true);
                        }
                    }
                }
            }
            serde_json::from_value(v).unwrap()
        })
        .collect();
    let set = SliderSet::merge(&sets);
    let base = read_f32(data.join("base.bin"));
    let b = std::fs::read(data.join("triangles.bin")).unwrap();
    let tris: Vec<[u32; 3]> = b.chunks_exact(12).map(|c| [0, 1, 2].map(|k| u32::from_le_bytes([c[4 * k], c[4 * k + 1], c[4 * k + 2], c[4 * k + 3]]))).collect();
    let keep: Vec<bool> = std::fs::read(data.join("keep.bin")).unwrap().iter().map(|&k| k != 0).collect();
    head_sliders::eye_curves::init(&base, &tris);
    head_sliders::set::init_mesh(&tris, &keep);
    let smoother = head_sliders::set::smoother(&base, &tris, &keep);
    let starts = read_f32(data.join("starts_all.bin"));
    let order: Vec<String> = serde_json::from_str::<Vec<serde_json::Value>>(&std::fs::read_to_string(data.join("heads.json")).unwrap())
        .unwrap()
        .iter()
        .map(|h| h["name"].as_str().unwrap().to_string())
        .collect();
    let names: Vec<String> = std::env::var("CEILING_HEADS").expect("CEILING_HEADS").split(',').map(str::to_string).collect();
    parallel(names.len(), threads(), |hi| {
        let name = &names[hi];
        let mut maker = Maker::new(Mesh::new(mesh.triangles.clone(), mesh.group.clone(), mesh.first.clone(), mesh.hidden.clone()));
        let file: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(own.join(format!("{name}.json"))).unwrap()).unwrap();
        let values: Vec<f64> = file["values"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        assert_eq!(values.len(), set.sliders.len(), "viewer 2's sliders and the merged sets differ");
        let i = order.iter().position(|n| n == name).unwrap();
        let vc = base.len();
        // without `init_curve`, the set's build skips the curve
        let start = &starts[i * vc..(i + 1) * vc];
        let mut values = values;
        let mut built = set.build(&smoother, start, &values);
        let balls_file = env("EYE_BALLS").and_then(|d| std::fs::read_to_string(d.join(format!("{name}.json"))).ok());
        if let (Some(t), true) = (&balls_file, std::env::var("EYE_BY_SLIDERS").is_ok()) {
            // the eyeballs are moved by the sliders that move the whole eye, so the skin round each eye follows as it will in viewer 2:
            // Eye depth, Eye height, Eye spacing and Eyeball size are solved together, by Gauss-Newton steps on numeric slopes, so that
            // each eye's ring of 8 vertices has the asked centre and is scaled by the asked factor, both eyes sharing the sliders
            let want: Vec<(V3, f64)> = serde_json::from_str::<Vec<serde_json::Value>>(t)
                .unwrap()
                .iter()
                .map(|b| ([0, 1, 2].map(|k| b["centre"][k].as_f64().unwrap()), b["scale"].as_f64().unwrap()))
                .collect();
            let edges = head_eye_curve::maker::edges();
            let ring = |p: &[V3], e: &head_eye_curve::curve::EyeEdges| {
                let c = e.ring.iter().fold([0.0; 3], |a, &v| add(a, p[v as usize])).map(|x| x / e.ring.len() as f64);
                let rms = (e.ring.iter().map(|&v| length(sub(p[v as usize], c)).powi(2)).sum::<f64>() / e.ring.len() as f64).sqrt();
                (c, rms)
            };
            let goal: Vec<(V3, f64)> = edges
                .iter()
                .map(|e| {
                    let (c, rms) = ring(&built, e);
                    let (to, k) = *want.iter().min_by(|a, b| length(sub(a.0, c)).total_cmp(&length(sub(b.0, c)))).unwrap();
                    (to, rms * k)
                })
                .collect();
            let idx: Vec<usize> = ["depth", "level", "spacing", "ball"].iter().map(|m| set.sliders.iter().position(|s| s.measure == *m && s.kind == "named").expect("eye slider")).collect();
            // residuals in mm: each eye's centre, and its ring's size times 10, so a radius off by 1 mm weighs as much as a centre off by 1 mm
            let res = |p: &[V3]| -> Vec<f64> {
                edges
                    .iter()
                    .zip(&goal)
                    .flat_map(|(e, (to, rms))| {
                        let (c, r) = ring(p, e);
                        let d = sub(c, *to);
                        vec![d[0] * 1000.0, d[1] * 1000.0, d[2] * 1000.0, (r - rms) * 10000.0]
                    })
                    .collect()
            };
            for _ in 0..8 {
                let r0 = res(&built);
                let cols: Vec<Vec<f64>> = idx
                    .iter()
                    .map(|&k| {
                        let mut v = values.clone();
                        v[k] += 0.05;
                        res(&set.build(&smoother, start, &v)).iter().zip(&r0).map(|(a, b)| (a - b) / 0.05).collect()
                    })
                    .collect();
                // the normal equations of the 4 sliders, solved by Gaussian elimination
                let n = idx.len();
                let mut a = vec![vec![0.0; n + 1]; n];
                for p in 0..n {
                    for q in 0..n {
                        a[p][q] = cols[p].iter().zip(&cols[q]).map(|(x, y)| x * y).sum::<f64>() + if p == q { 1e-6 } else { 0.0 };
                    }
                    a[p][n] = -cols[p].iter().zip(&r0).map(|(x, y)| x * y).sum::<f64>();
                }
                for p in 0..n {
                    let m = (p..n).max_by(|&x, &y| a[x][p].abs().total_cmp(&a[y][p].abs())).unwrap();
                    a.swap(p, m);
                    for q in p + 1..n {
                        let f = a[q][p] / a[p][p];
                        for w in p..=n {
                            a[q][w] -= f * a[p][w];
                        }
                    }
                }
                let mut x = vec![0.0; n];
                for p in (0..n).rev() {
                    x[p] = (a[p][n] - (p + 1..n).map(|q| a[p][q] * x[q]).sum::<f64>()) / a[p][p];
                }
                for (j, &k) in idx.iter().enumerate() {
                    values[k] += x[j];
                }
                built = set.build(&smoother, start, &values);
            }
            let r = res(&built);
            eprintln!("{name}: eye sliders {:?}, left off by {:.2} mm (per eye: centre x, y, z, ring size x10: {:?})", idx.iter().map(|&k| (values[k] * 100.0).round() / 100.0).collect::<Vec<_>>(), (r.iter().map(|x| x * x).sum::<f64>() / r.len() as f64).sqrt(), r.iter().map(|x| (x * 10.0).round() / 10.0).collect::<Vec<_>>());
            std::fs::write(out.join(format!("{name}_values.json")), serde_json::json!({ "values": values }).to_string()).unwrap();
            // what the sliders cannot reach (on pfha05 and comm_a_f, Eye depth and Eyeball size work against each other) is made up by
            // moving the ring itself, as without EYE_BY_SLIDERS
            for (e, (to, rms)) in edges.iter().zip(&goal) {
                let (c, r) = ring(&built, e);
                for &v in &e.ring {
                    let d = sub(built[v as usize], c);
                    built[v as usize] = add(*to, d.map(|x| x * rms / r));
                }
            }
        } else if let Some(t) = balls_file {
            let want: Vec<(V3, f64)> = serde_json::from_str::<Vec<serde_json::Value>>(&t)
                .unwrap()
                .iter()
                .map(|b| ([0, 1, 2].map(|k| b["centre"][k].as_f64().unwrap()), b["scale"].as_f64().unwrap()))
                .collect();
            for e in head_eye_curve::maker::edges() {
                let c = e.ring.iter().fold([0.0; 3], |a, &v| add(a, built[v as usize])).map(|x| x / e.ring.len() as f64);
                let (to, k) = *want.iter().min_by(|a, b| length(sub(a.0, c)).total_cmp(&length(sub(b.0, c)))).unwrap();
                for &v in &e.ring {
                    let d = sub(built[v as usize], c);
                    built[v as usize] = add(to, d.map(|x| x * k));
                }
            }
        }
        write_obj(out.join(format!("{name}_before.obj")), &built, &seen);
        let frame = maker.frame();
        // our eyeballs as the maker reads them: its build hands each eye's centre (the maker's frame, mm), side and radius to the closure
        let balls = std::sync::Mutex::new(Vec::new());
        let h = handles(own.join(format!("{name}.json"))).expect("handles");
        let p = maker.build_on(&built, |k, c, side, r| {
            balls.lock().unwrap().push((k, c, side, r));
            Target::from_handles(&h[if side > 0.0 { 0 } else { 1 }], r)
        });
        write_obj(out.join(format!("{name}_own.obj")), &p, &seen);
        write_bin(out.join(format!("{name}_own.bin")), &p, &maker.extra);
        let balls = balls.into_inner().unwrap();
        let doc: Vec<serde_json::Value> = balls
            .iter()
            .map(|&(k, c, side, r)| {
                let w = frame.world(c);
                let rw = length(sub(frame.world(add(c, [r, 0.0, 0.0])), w));
                // the eye frame's axes in the fit's frame, so that a point on the eyeball can be turned into the maker's direction
                let axes: Vec<V3> = [[side, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].iter().map(|&a| sub(frame.world(add(c, a)), w)).collect();
                serde_json::json!({ "eye": k, "centre": w, "radius": rw, "radius_mm": r, "axes": axes })
            })
            .collect();
        std::fs::write(out.join(format!("{name}_balls.json")), serde_json::to_string(&doc).unwrap()).unwrap();
        if let Some(t) = targets.as_ref().and_then(|d| std::fs::read_to_string(d.join(format!("{name}.json"))).ok()) {
            let t: serde_json::Value = serde_json::from_str(&t).unwrap();
            let sides: Vec<(Vec<V3>, Vec<V3>)> = ["left", "right"].iter().filter(|s| !t[**s].is_null()).map(|s| (points(&t[*s]["upper"]), points(&t[*s]["lower"]))).collect();
            let p = maker.build_on(&built, |_, c, side, _| {
                let w = frame.world(c);
                let near = |a: &[V3]| a.iter().map(|q| length(sub(*q, w))).sum::<f64>() / a.len() as f64;
                let (up, lo) = sides.iter().min_by(|a, b| near(&a.0).total_cmp(&near(&b.0))).unwrap();
                let to_dir = |q: &V3| normalize(to_eye(c, side, frame.local(*q)));
                Target::new(up.iter().map(to_dir).collect(), lo.iter().map(to_dir).collect())
            });
            write_obj(out.join(format!("{name}_free.obj")), &p, &seen);
            write_bin(out.join(format!("{name}_free.bin")), &p, &maker.extra);
        }
        // EYE_LIFTS="<a>,<b>,..." builds the curve of EYE_TARGETS once per lift of the lids' edge (both lids), as `<head>_lift<a>.obj`;
        // EYE_LIFT_FILE names a JSON of {head: [upper, lower]} lifts used for every build after it
        if let (Some(t), Ok(lifts)) = (targets.as_ref().and_then(|d| std::fs::read_to_string(d.join(format!("{name}.json"))).ok()), std::env::var("EYE_LIFTS")) {
            let t: serde_json::Value = serde_json::from_str(&t).unwrap();
            let sides: Vec<(Vec<V3>, Vec<V3>)> = ["left", "right"].iter().filter(|s| !t[**s].is_null()).map(|s| (points(&t[*s]["upper"]), points(&t[*s]["lower"]))).collect();
            for l in lifts.split(',') {
                let k: f64 = l.parse().unwrap();
                maker.lift = [k, k];
                let p = maker.build_on(&built, |_, c, side, _| {
                    let w = frame.world(c);
                    let near = |a: &[V3]| a.iter().map(|q| length(sub(*q, w))).sum::<f64>() / a.len() as f64;
                    let (up, lo) = sides.iter().min_by(|a, b| near(&a.0).total_cmp(&near(&b.0))).unwrap();
                    let to_dir = |q: &V3| normalize(to_eye(c, side, frame.local(*q)));
                    Target::new(up.iter().map(to_dir).collect(), lo.iter().map(to_dir).collect())
                });
                write_obj(out.join(format!("{name}_lift{l}.obj")), &p, &seen);
            }
            maker.lift = [1.0, 1.0];
        }
        if let Some(l) = env("EYE_LIFT_FILE").and_then(|f| std::fs::read_to_string(f).ok()) {
            let v: serde_json::Value = serde_json::from_str(&l).unwrap();
            if let Some(a) = v[name.as_str()].as_array() {
                maker.lift = [a[0].as_f64().unwrap(), a[1].as_f64().unwrap()];
            }
        }
        if let Some(h) = fitted.as_ref().and_then(|d| handles(d.join(format!("{name}.json")))) {
            let p = maker.build_pair(&built, &h);
            write_obj(out.join(format!("{name}_handles.obj")), &p, &seen);
            write_bin(out.join(format!("{name}_handles.bin")), &p, &maker.extra);
        }
        eprintln!("{name} done");
    });
}
