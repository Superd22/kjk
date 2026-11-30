//! Reading 142, how far back round the eyeball the outer corner of each eye's opening reaches, against KOTOR's.
//!
//! Seen from the side, KOTOR's opening runs further back round the eyeball at the outer corner than ours. KOTOR paints its opening on
//! its eyeball, so its outer corner is the outer end of its outline as `kotor_white` traces it from the white of its eyeball
//! (`top_face_v4_inputs/link8/targets_w`, `KOTOR_OUTLINES` overrides it), a point on KOTOR's eyeball (`link8/kballs_rim`). KOTOR's 3D eyelid piece is left out. On our heads the opening is the part of the eyeball that
//! no skin covers: a point of the eyeball is open when the line from it straight out from the eyeball's centre meets no skin within
//! REACH (15 mm; at 6 mm the line can pass under the brow, which stands further off), and the open points that join the front of the eyeball through open points make the opening. The eyeball is the one
//! viewer 2 draws, pushed when the set's push dir is given, read on its front rings (out to 110 degrees from the front). Our outer corner
//! is the opening's point that lies furthest back.
//!
//! "How far back" is an angle round the eyeball's centre, seen from above: the angle between straight forward and the line from the
//! centre to the corner, toward the temple, in degrees. 90 is straight out to the side. A head's value is the mean over its two eyes, and
//! its gap is ours less KOTOR's (negative when ours falls short). A head is flagged when ours falls short of KOTOR's by more than MARK
//! (10 degrees).
//!
//! Usage: `r142_outer_corner_reach <out.json> <label=set dir[:push dir]> ...` (set dirs hold `<head>.bin`, 4,750 float32 positions in
//! metres).

#[path = "../top_a_common/mod.rs"]
mod common;

use common::{Frame, P3, data_dir, env_f64, fixed, input_dir, median, par_map, read_heads, sources};
use head_readings::io;
use std::fmt::Write as _;
use std::path::PathBuf;

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn norm(a: P3) -> f64 {
    dot(a, a).sqrt()
}

/// Whether the segment from `o` along unit `d` for `len` crosses the triangle (Möller-Trumbore).
fn hits(o: P3, d: P3, len: f64, t: &[P3; 3]) -> bool {
    let (e1, e2) = (sub(t[1], t[0]), sub(t[2], t[0]));
    let p = cross(d, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-12 {
        return false;
    }
    let s = sub(o, t[0]);
    let u = dot(s, p) / det;
    if !(0.0..=1.0).contains(&u) {
        return false;
    }
    let q = cross(s, e1);
    let v = dot(d, q) / det;
    if v < 0.0 || u + v > 1.0 {
        return false;
    }
    let k = dot(e2, q) / det;
    k > 1e-6 && k < len
}

/// The angle back round the centre toward the temple (`out` is +1 when the temple is +x), seen from above, in degrees.
fn back_angle(p: P3, c: P3, out: f64) -> f64 {
    (out * (p[0] - c[0])).atan2(p[2] - c[2]).to_degrees()
}

/// Our outer corner's angle for one eye: the furthest back open point of the eyeball that joins the front of the eyeball through open
/// points. `ball` holds the eyeball's grid of rings and columns (`head_eyes::ball`).
fn ours(v: &[P3], tris: &[[u32; 3]], ball: &[P3], c: P3, reach: f64) -> Option<f64> {
    use head_eyes::ball::{COLUMNS, FRONT_RINGS};
    let out = c[0].signum();
    let near: Vec<[P3; 3]> = tris
        .iter()
        .map(|t| t.map(|i| v[i as usize]))
        .filter(|t| t.iter().any(|q| norm(sub(*q, c)) < 30.0))
        .collect();
    let open = |i: usize, j: usize| -> bool {
        let p = ball[i * COLUMNS + j];
        let r = sub(p, c);
        let len = norm(r);
        !near.iter().any(|t| hits(p, [r[0] / len, r[1] / len, r[2] / len], reach, t))
    };
    // flood fill over the front rings from the front pole
    let mut seen = vec![false; FRONT_RINGS * COLUMNS];
    let mut stack: Vec<(usize, usize)> = (0..COLUMNS).map(|j| (0, j)).filter(|&(i, j)| open(i, j)).collect();
    if stack.is_empty() {
        return None;
    }
    for &(i, j) in &stack {
        seen[i * COLUMNS + j] = true;
    }
    let mut best = f64::NEG_INFINITY;
    while let Some((i, j)) = stack.pop() {
        let q = sub(ball[i * COLUMNS + j], c);
        // only points within 45 degrees of level, seen along the line from the front, count toward the corner
        if out * q[0] >= q[1].abs() {
            best = best.max(back_angle(ball[i * COLUMNS + j], c, out));
        }
        let mut next = vec![(i, (j + 1) % COLUMNS), (i, (j + COLUMNS - 1) % COLUMNS), (i + 1, j)];
        if i > 0 {
            next.push((i - 1, j));
        }
        for (a, b) in next {
            if a < FRONT_RINGS && !seen[a * COLUMNS + b] {
                seen[a * COLUMNS + b] = true;
                if open(a, b) {
                    stack.push((a, b));
                }
            }
        }
    }
    best.is_finite().then_some(best)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out_file = args.first().expect("usage: r142_outer_corner_reach <out.json> <label=set dir[:push dir]> ...");
    let srcs = sources(&args[1..]);
    let mark = env_f64("MARK", 10.0);
    let reach = env_f64("REACH", 15.0);
    let frame = Frame::head();
    let lids = io::json(&data_dir().join("lids/lid_edges.json"));
    let skin: Vec<bool> = io::u8s(&input_dir().join("skin.bin")).iter().map(|&b| b != 0).collect();
    let tris: Vec<[u32; 3]> = io::u32s(&input_dir().join("tris.bin")).as_chunks::<3>().0.iter().copied().filter(|t| t.iter().all(|&i| skin[i as usize])).collect();
    let heads = read_heads();
    // per head: KOTOR's two eyes, then each source's two eyes (the +x eye first)
    let rows: Vec<Vec<[Option<f64>; 2]>> = par_map(heads.len(), |hi| {
        let h = &heads[hi];
        let mut r = Vec::new();
        let bp = data_dir().join(format!("top_face_v4_inputs/link8/kballs_rim/{h}.json"));
        let op = data_dir().join(std::env::var("KOTOR_OUTLINES").unwrap_or_else(|_| "top_face_v4_inputs/link8/targets_w".into())).join(format!("{h}.json"));
        if !bp.exists() || !op.exists() {
            return vec![[None, None]; srcs.len() + 1];
        }
        let (b, o) = (io::json(&bp), io::json(&op));
        let pt = |q: &serde_json::Value| frame.local([q[0].as_f64().unwrap(), q[1].as_f64().unwrap(), q[2].as_f64().unwrap()]);
        let mut k = [None, None];
        for side in ["left", "right"] {
            let arch: Vec<P3> = o[side]["upper"].as_array().unwrap().iter().map(pt).collect();
            let corner = *arch.last().unwrap();
            let e = b.as_array().unwrap().iter().map(|e| pt(&e["centre"])).min_by(|a, c| norm(sub(*a, corner)).total_cmp(&norm(sub(*c, corner)))).unwrap();
            k[usize::from(e[0] < 0.0)] = Some(back_angle(corner, e, e[0].signum()));
        }
        r.push(k);
        for (_, d) in &srcs {
            let (dir, pushes) = match d.to_str().unwrap().split_once(':') {
                Some((a, b)) => (PathBuf::from(a), Some(PathBuf::from(b))),
                None => (d.clone(), None),
            };
            let raw: Vec<P3> = io::f32s(&dir.join(format!("{h}.bin"))).as_chunks::<3>().0.iter().map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
            let v: Vec<P3> = raw.iter().map(|q| frame.local(*q)).collect();
            let push = pushes.map(|l| head_eyes::ball::read(&std::fs::read(l.join(format!("{h}.bin"))).expect("push file")));
            let mut e2 = [None, None];
            for (key, e) in [("L", 0), ("R", 1)] {
                let ring: Vec<u32> = lids["eyes"][key]["eyeball_centre_vertices"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
                let n = ring.len() as f64;
                let cw = ring.iter().fold([0.0; 3], |s, &i| [0, 1, 2].map(|a| s[a] + raw[i as usize][a] / n));
                let pu = push.as_ref().map_or(&[][..], |p| p[e].as_slice());
                let ball: Vec<P3> = head_eyes::ball::points(cw, head_eyes::piece::eyeball_radius(&raw, &ring) / 1000.0, pu).iter().map(|q| frame.local(*q)).collect();
                let c = frame.local(cw);
                e2[usize::from(c[0] < 0.0)] = ours(&v, &tris, &ball, c, reach);
            }
            r.push(e2);
        }
        r
    });
    let mean = |e: &[Option<f64>; 2]| match e {
        [Some(a), Some(b)] => Some(0.5 * (a + b)),
        _ => None,
    };
    let labels: Vec<&str> = std::iter::once("kotor").chain(srcs.iter().map(|(l, _)| l.as_str())).collect();
    let mut json = String::from("{");
    for (n, (h, r)) in heads.iter().zip(&rows).enumerate() {
        let _ = write!(json, "{}\"{h}\": {{", if n > 0 { ", " } else { "" });
        for (k, (l, e)) in labels.iter().zip(r).enumerate() {
            let f = |x: Option<f64>| x.map_or("null".to_string(), |v| format!("{v:.2}"));
            let _ = write!(json, "{}\"{l}\": [{}, {}]", if k > 0 { ", " } else { "" }, f(e[0]), f(e[1]));
        }
        json.push('}');
    }
    json.push('}');
    std::fs::write(out_file, json).unwrap_or_else(|e| panic!("{out_file}: {e}"));
    for (k, l) in labels.iter().enumerate() {
        let v: Vec<f64> = rows.iter().filter_map(|r| mean(&r[k])).collect();
        if k == 0 {
            println!("{l}: the outer corner reaches {} degrees back round the eyeball on a typical head", fixed(median(&v), 1));
            continue;
        }
        let gaps: Vec<f64> = rows.iter().filter_map(|r| Some(mean(&r[k])? - mean(&r[0])?)).collect();
        let flags: Vec<String> = heads
            .iter()
            .zip(&rows)
            .filter_map(|(h, r)| {
                let (a, b) = (mean(&r[k])?, mean(&r[0])?);
                (a < b - mark).then(|| format!("{h} ({a:.1} against KOTOR's {b:.1})"))
            })
            .collect();
        println!(
            "{l}: the outer corner reaches {} degrees back on a typical head, {} degrees from KOTOR's (median gap); {} heads flagged: {}",
            fixed(median(&v), 1),
            fixed(median(&gaps), 1),
            flags.len(),
            flags.join(", ")
        );
    }
}
