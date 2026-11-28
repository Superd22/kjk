//! Reading 90, the crease under the ear that the jaw tab makes. This is `mouth_jawear.py` of the mouth worktree.
//!
//! The zone is the skin within ZONE mm (30) of the lower half of each ear's root ring and below the ring's middle, the ear's flap left
//! out. The reading is, per side, the largest growth of the angle between two neighbouring skin triangles in the zone over the same angle on
//! the shared base at rest (degrees). A head is flagged when a side grows by more than FOLD degrees (30).
//!
//! Usage: r90_jaw_ear_crease <label=build dir> ...   env ZONE, FOLD, OUT (json), HEADS

mod base;

use base::*;
use head_readings::io;
use std::collections::HashMap;
use std::path::Path;

struct Ear {
    pairs: Vec<[usize; 4]>,
    tris: Vec<[usize; 3]>,
    zones: Vec<Vec<usize>>,
    first: Vec<usize>,
    b: Vec<V3>,
    a0: Vec<f64>,
}

fn uniq(mut v: Vec<usize>) -> Vec<usize> {
    v.sort();
    v.dedup();
    v
}

fn signum(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}

fn angles(tris: &[[usize; 3]], pairs: &[[usize; 4]], v: &[V3]) -> Vec<f64> {
    let n: Vec<V3> = tris
        .iter()
        .map(|t| {
            let c = cross(sub(v[t[1]], v[t[0]]), sub(v[t[2]], v[t[0]]));
            let l = norm(c) + 1e-12;
            c.map(|x| x / l)
        })
        .collect();
    pairs
        .iter()
        .map(|q| dot(n[q[2]], n[q[3]]).clamp(-1.0, 1.0).acos().to_degrees())
        .collect()
}

fn setup(f: &Frame, zone: f64) -> Ear {
    let d = data().join("sliders");
    let first: Vec<usize> = io::u32s(&d.join("input/first.bin"))
        .iter()
        .map(|&x| x as usize)
        .collect();
    let group: Vec<usize> = io::u32s(&d.join("input/group.bin"))
        .iter()
        .map(|&x| x as usize)
        .collect();
    let n0 = first.len();
    let hid: Vec<bool> = io::u8s(&d.join("input/hidden.bin"))
        .iter()
        .map(|&x| x != 0)
        .collect();
    assert_eq!(hid.len(), n0, "hidden.bin");
    let skin = skin();
    let sk: Vec<bool> = first.iter().map(|&i| skin[i]).collect();
    let all = base(f);
    let b: Vec<V3> = first.iter().map(|&i| all[i]).collect();
    let tt: Vec<[usize; 3]> = tris()
        .into_iter()
        .map(|t| [group[t[0]], group[t[1]], group[t[2]]])
        .filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2])
        .collect();
    // the ear's flap and its root ring, from the ear session's ears_v4.json
    let ears = io::json(&d.join("web/ears/ears_v4.json"));
    let ids = |v: &serde_json::Value| -> Vec<usize> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|x| group[x.as_u64().unwrap() as usize])
            .collect()
    };
    let mut flap = vec![false; n0];
    let mut rings = Vec::new();
    for sd in ears["sides"].as_array().unwrap() {
        let ring = uniq(ids(&sd["ring"]));
        let inner: Vec<usize> = uniq(ids(&sd["inner"]))
            .into_iter()
            .filter(|i| ring.binary_search(i).is_err())
            .collect();
        for i in inner {
            flap[i] = true;
        }
        rings.push(ring);
    }
    let tris: Vec<[usize; 3]> = tt
        .into_iter()
        .filter(|t| !t.iter().any(|&v| hid[v] || flap[v]) && t.iter().all(|&v| sk[v]))
        .collect();
    // the pairs of neighbouring triangles, in the order their shared edge is first met
    let mut at: HashMap<(usize, usize), usize> = HashMap::new();
    let mut ed: Vec<(usize, usize, Vec<usize>)> = Vec::new();
    for (k, t) in tris.iter().enumerate() {
        for (a, c) in [(0, 1), (1, 2), (2, 0)] {
            let key = (t[a].min(t[c]), t[a].max(t[c]));
            let i = *at.entry(key).or_insert_with(|| {
                ed.push((key.0, key.1, Vec::new()));
                ed.len() - 1
            });
            ed[i].2.push(k);
        }
    }
    let pairs: Vec<[usize; 4]> = ed
        .iter()
        .filter(|e| e.2.len() == 2)
        .map(|e| [e.0, e.1, e.2[0], e.2[1]])
        .collect();
    let mid: Vec<V3> = pairs
        .iter()
        .map(|q| [0, 1, 2].map(|k| (b[q[0]][k] + b[q[1]][k]) / 2.0))
        .collect();
    let mut zones = Vec::new();
    for ring in &rings {
        let r: Vec<V3> = ring.iter().map(|&i| b[i]).collect();
        let med = median(&r.iter().map(|p| p[1]).collect::<Vec<_>>());
        let low: Vec<V3> = r.iter().copied().filter(|p| p[1] < med).collect();
        let side = signum(r.iter().map(|p| p[0]).sum::<f64>() / r.len() as f64);
        let z: Vec<usize> = (0..pairs.len())
            .filter(|&i| {
                let m = mid[i];
                let near = low
                    .iter()
                    .map(|&p| norm(sub(p, m)))
                    .fold(f64::INFINITY, f64::min);
                near < zone && m[1] < med && signum(m[0]) == side
            })
            .collect();
        zones.push(z);
    }
    let a0 = angles(&tris, &pairs, &b);
    Ear {
        pairs,
        tris,
        zones,
        first,
        b,
        a0,
    }
}

/// Per side, the largest growth over the base in the zone and where it lies (mm, rounded).
fn read(e: &Ear, v: &[V3]) -> Vec<(f64, [i64; 3])> {
    let g: Vec<f64> = angles(&e.tris, &e.pairs, v)
        .iter()
        .zip(&e.a0)
        .map(|(a, b)| a - b)
        .collect();
    e.zones
        .iter()
        .map(|zp| {
            let mut k = zp[0];
            for &i in zp {
                if g[i] > g[k] {
                    k = i;
                }
            }
            let q = e.pairs[k];
            let at =
                [0, 1, 2].map(|c| ((e.b[q[0]][c] + e.b[q[1]][c]) / 2.0).round_ties_even() as i64);
            (g[k], at)
        })
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let env_f = |k: &str, d: f64| {
        std::env::var(k)
            .map(|v| v.parse::<f64>().unwrap())
            .unwrap_or(d)
    };
    let (zone, fold) = (env_f("ZONE", 30.0), env_f("FOLD", 30.0));
    let f = Frame::new();
    let e = setup(&f, zone);
    let hs: Vec<String> = match std::env::var("HEADS") {
        Ok(h) if !h.is_empty() => h.split(',').map(String::from).collect(),
        _ => heads(),
    };
    let mut outs = Vec::new();
    for a in &args {
        let (lab, dir) = a.split_once('=').expect("label=dir");
        let r: Vec<Vec<(f64, [i64; 3])>> = std::thread::scope(|s| {
            let jobs: Vec<_> = hs
                .iter()
                .map(|h| {
                    s.spawn(|| {
                        let p = read_dir(&f, Path::new(dir), h);
                        let v: Vec<V3> = e.first.iter().map(|&i| p[i]).collect();
                        read(&e, &v)
                    })
                })
                .collect();
            jobs.into_iter().map(|j| j.join().unwrap()).collect()
        });
        let all: Vec<f64> = r.iter().flatten().map(|q| q.0).collect();
        let worst = all.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let mut bad: Vec<(usize, Vec<String>)> = Vec::new();
        for (i, v) in r.iter().enumerate() {
            let w: Vec<String> = ["left", "right"]
                .iter()
                .zip(v)
                .filter(|(_, q)| q.0 > fold)
                .map(|(s, q)| format!("{s} +{:.0}", q.0))
                .collect();
            if !w.is_empty() {
                bad.push((i, w));
            }
        }
        let top = |i: usize| r[i].iter().map(|q| q.0).fold(f64::NEG_INFINITY, f64::max);
        bad.sort_by(|a, b| (-top(a.0)).partial_cmp(&(-top(b.0))).unwrap());
        let list: Vec<String> = bad
            .iter()
            .map(|(i, w)| format!("{} ({})", hs[*i], w.join(", ")))
            .collect();
        println!(
            "{lab}: fold growth over the base, median {:.0} degrees, worst {:.0}; {} heads flagged: {}",
            median(&all),
            worst,
            bad.len(),
            list.join("; ")
        );
        let rows: Vec<String> = hs
            .iter()
            .zip(&r)
            .map(|(h, v)| {
                let sides: Vec<String> = v
                    .iter()
                    .map(|q| {
                        format!(
                            "{{\"growth\": {:?}, \"at\": [{}, {}, {}]}}",
                            q.0, q.1[0], q.1[1], q.1[2]
                        )
                    })
                    .collect();
                format!("\"{h}\": [{}]", sides.join(", "))
            })
            .collect();
        outs.push(format!("\"{lab}\": {{{}}}", rows.join(", ")));
    }
    if let Ok(path) = std::env::var("OUT") {
        std::fs::write(&path, format!("{{{}}}", outs.join(", ")))
            .unwrap_or_else(|e| panic!("{path}: {e}"));
    }
}
