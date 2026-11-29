//! Reading 119's page read without a browser: where the iris sits in each of our eye openings, seen from the front, as
//! `makehuman_test/iris_read.mjs` reads it from viewer 2. It writes the same file, which `r119_iris` turns into the table and the flags.
//!
//! For each eye, our head is drawn from straight in front (an orthographic view down the world's -z, 640 by 640 pixels over 32 mm round
//! the eyeball's centre, row 0 at the bottom) with the meshes viewer 2 draws round the eye: the skin of viewer 2's mesh without the faces
//! the lid pieces replace, both lid pieces and lash strips (open), and the pushed eyeballs. A pixel is the eyeball's when the eyeball is the
//! nearest surface there. A second picture holds the eyeball's texture, flat, where the eyeball shows. `read_eye` is iris_read's
//! `readEye`: the opening is the eyeball's patch nearest its centre, and the iris is the dark patch round the darkest 2% of its pixels,
//! its centre the circle fitted to its edge with the white.
//!
//! The texture is the page's, by mode:
//! - `live`: the live paint's eyeballs. The painter draws each iris as a disc in the eyeball's texture, which is laid out as the eyeball
//!   seen from the front, at `head_paint::eyeball::iris_centres_on` (the opening's middle between the lids plus the head's gaze), with the
//!   recipe's iris width and pupil share. The lids are read from the rim, as the live paint reads them on a head made by the sliders. The disc is drawn dark and the pupil darker on a white eye.
//! - `texture`: each head's eye texture (`data/eyes.json`), read at KOTOR's old eyeball centre and radius and moved by the head's shift
//!   (`oldballs_top23h.json`), as sliders.js lays it out.
//!
//! KOTOR's own eye does not change between sets, so its read is copied from a reference read (`--kotor`, by default the page's read of
//! the set sexbase-today), and so is the head's `skin` label.
//!
//! Usage: `r119_iris_read <out.json> [set] [--mode live|texture] [--root <served folder>] [--kotor <reference read>] [--heads a,b]`.

use head_eyes::piece::{EyeEdge, LidRig, Settings, build_eye};
use head_readings::viewer2::{Kit, ROOT, constant, f64s, served, u32s};
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const S: f64 = 0.016;
const N: usize = 640;
const MM: f64 = 1000.0;
const KOTOR: &str = ".claude/tools/likeness-fit-data/catalog/_scorecard/sexbase-today";
// the lightness of the drawn live iris: the eye white, the iris and the pupil
const WHITE: f64 = 230.0;
const IRIS: f64 = 90.0;
const PUPIL: f64 = 10.0;

type V3 = [f64; 3];

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn b64(s: &str) -> Vec<u8> {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for c in s.bytes() {
        let Some(v) = T.iter().position(|&t| t == c) else { continue };
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}

/// One triangle to draw: its corners, which surface it is (1 the eyeball, 2 anything else) and, for the eyeball, its corners' texture
/// coordinates.
struct Tri {
    p: [V3; 3],
    eyeball: bool,
    uv: [[f64; 2]; 3],
}

/// The pictures of one eye: per pixel whether the eyeball is nearest, and its texture coordinates there.
struct Pictures {
    mask: Vec<bool>,
    uv: Vec<[f64; 2]>,
}

fn draw(tris: &[Tri], cx: f64, cy: f64) -> Pictures {
    let mut depth = vec![f64::NEG_INFINITY; N * N];
    let mut mask = vec![false; N * N];
    let mut uv = vec![[0.0; 2]; N * N];
    let to = |x: f64, y: f64| [(x - cx + S) / (2.0 * S) * N as f64, (y - cy + S) / (2.0 * S) * N as f64];
    for t in tris {
        let q = t.p.map(|p| to(p[0], p[1]));
        let (x0, x1) = (q.iter().map(|a| a[0]).fold(f64::MAX, f64::min), q.iter().map(|a| a[0]).fold(f64::MIN, f64::max));
        let (y0, y1) = (q.iter().map(|a| a[1]).fold(f64::MAX, f64::min), q.iter().map(|a| a[1]).fold(f64::MIN, f64::max));
        if x1 < 0.0 || y1 < 0.0 || x0 > N as f64 || y0 > N as f64 {
            continue;
        }
        let area = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1]);
        if area.abs() < 1e-12 {
            continue;
        }
        let (i0, i1) = ((x0 - 0.5).ceil().max(0.0) as usize, ((x1 - 0.5).floor().min(N as f64 - 1.0)) as isize);
        let (j0, j1) = ((y0 - 0.5).ceil().max(0.0) as usize, ((y1 - 0.5).floor().min(N as f64 - 1.0)) as isize);
        if i1 < 0 || j1 < 0 {
            continue;
        }
        for j in j0..=j1 as usize {
            for i in i0..=i1 as usize {
                let (px, py) = (i as f64 + 0.5, j as f64 + 0.5);
                let w1 = ((px - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (py - q[0][1])) / area;
                let w2 = ((q[1][0] - q[0][0]) * (py - q[0][1]) - (px - q[0][0]) * (q[1][1] - q[0][1])) / area;
                let w0 = 1.0 - w1 - w2;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let z = w0 * t.p[0][2] + w1 * t.p[1][2] + w2 * t.p[2][2];
                let s = j * N + i;
                if z > depth[s] {
                    depth[s] = z;
                    mask[s] = t.eyeball;
                    if t.eyeball {
                        uv[s] = [0, 1].map(|k| w0 * t.uv[0][k] + w1 * t.uv[1][k] + w2 * t.uv[2][k]);
                    }
                }
            }
        }
    }
    Pictures { mask, uv }
}

const NB: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn flood(seeds: &[usize], ok: impl Fn(usize) -> bool) -> Vec<bool> {
    let mut got = vec![false; N * N];
    let mut st = Vec::new();
    for &s in seeds {
        if !got[s] && ok(s) {
            got[s] = true;
            st.push(s);
        }
    }
    while let Some(q) = st.pop() {
        let (x, y) = ((q % N) as isize, (q / N) as isize);
        for (dx, dy) in NB {
            let (xx, yy) = (x + dx, y + dy);
            if xx < 0 || yy < 0 || xx >= N as isize || yy >= N as isize {
                continue;
            }
            let r = yy as usize * N + xx as usize;
            if !got[r] && ok(r) {
                got[r] = true;
                st.push(r);
            }
        }
    }
    got
}

fn det3(m: &[[f64; 3]; 3]) -> f64 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0]) + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

/// A circle through the points, by least squares on x^2 + y^2 + D x + E y + F = 0 (iris_page.js's `circle`).
fn circle(p: &[[f64; 2]]) -> [f64; 3] {
    let mut a = [[0.0; 3]; 3];
    let mut bb = [0.0; 3];
    for &[x, y] in p {
        let r = [x, y, 1.0];
        let z = -(x * x + y * y);
        for i in 0..3 {
            bb[i] += r[i] * z;
            for j in 0..3 {
                a[i][j] += r[i] * r[j];
            }
        }
    }
    let d = det3(&a);
    let sol = [0, 1, 2].map(|k| {
        let mut m = a;
        for i in 0..3 {
            m[i][k] = bb[i];
        }
        det3(&m) / d
    });
    let (cx, cy) = (-sol[0] / 2.0, -sol[1] / 2.0);
    [cx, cy, (cx * cx + cy * cy - sol[2]).max(0.0).sqrt()]
}

/// iris_page.js's `readEye` on the eyeball's mask `m` and the flat picture's lightness `t`.
fn read_eye(m: &[bool], t: &[f64], cx: f64, cy: f64, ball: V3, inward: f64) -> Value {
    let to_pix = |x: f64, y: f64| (((x - cx + S) / (2.0 * S) * N as f64).floor(), ((y - cy + S) / (2.0 * S) * N as f64).floor());
    let (bi, bj) = to_pix(ball[0], ball[1]);
    let lim = 0.008 / (2.0 * S) * N as f64;
    let mut lab = vec![-1i32; N * N];
    let (mut id, mut best) = (-1i32, 0usize);
    let mut k = 0;
    for s in 0..N * N {
        if !m[s] || lab[s] >= 0 {
            continue;
        }
        let got = flood(&[s], |r| m[r] && lab[r] < 0);
        let (mut n, mut near) = (0, false);
        for r in 0..N * N {
            if got[r] {
                lab[r] = k;
                n += 1;
                if !near {
                    let (x, y) = ((r % N) as f64, (r / N) as f64);
                    near = (x - bi).hypot(y - bj) < lim;
                }
            }
        }
        if near && n > best {
            best = n;
            id = k;
        }
        k += 1;
    }
    if id < 0 {
        return Value::Null;
    }
    let in_o = |r: usize| lab[r] == id;
    let (mut x0, mut x1, mut y0, mut y1) = (N, 0usize, N, 0usize);
    let mut vals = Vec::new();
    for s in (0..N * N).filter(|&s| in_o(s)) {
        let (x, y) = (s % N, s / N);
        x0 = x0.min(x);
        x1 = x1.max(x);
        y0 = y0.min(y);
        y1 = y1.max(y);
        vals.push(t[s]);
    }
    vals.sort_by(f64::total_cmp);
    let q = |f: f64| vals[((f * vals.len() as f64).floor() as usize).min(vals.len() - 1)];
    let cut = q(0.01) + 0.75 * (q(0.8) - q(0.01));
    let d2 = q(0.02);
    let (mut sx, mut sy, mut sn) = (0.0, 0.0, 0.0);
    for s in (0..N * N).filter(|&s| in_o(s) && t[s] <= d2) {
        sx += (s % N) as f64;
        sy += (s / N) as f64;
        sn += 1.0;
    }
    let (mut seed, mut bd) = (usize::MAX, 1e9);
    for s in (0..N * N).filter(|&s| in_o(s) && t[s] < cut) {
        let dd = ((s % N) as f64 - sx / sn).hypot((s / N) as f64 - sy / sn);
        if dd < bd {
            bd = dd;
            seed = s;
        }
    }
    let dark = if seed == usize::MAX { vec![false; N * N] } else { flood(&[seed], |r| in_o(r) && t[r] < cut) };
    let inside = |x: isize, y: isize| x >= 0 && y >= 0 && x < N as isize && y < N as isize;
    let mut outer = Vec::new();
    for s in (0..N * N).filter(|&s| in_o(s) && !dark[s]) {
        let (x, y) = ((s % N) as isize, (s / N) as isize);
        if NB.iter().any(|&(dx, dy)| !inside(x + dx, y + dy) || !in_o((y + dy) as usize * N + (x + dx) as usize)) {
            outer.push(s);
        }
    }
    let white = flood(&outer, |r| in_o(r) && !dark[r]);
    let iris = |r: usize| in_o(r) && !white[r];
    let mut edge = Vec::new();
    let (mut mx, mut my, mut mn) = (0.0, 0.0, 0.0);
    for s in (0..N * N).filter(|&s| iris(s)) {
        let (x, y) = ((s % N) as isize, (s / N) as isize);
        mx += x as f64;
        my += y as f64;
        mn += 1.0;
        if NB.iter().any(|&(dx, dy)| inside(x + dx, y + dy) && white[(y + dy) as usize * N + (x + dx) as usize]) {
            edge.push([x as f64 + 0.5, y as f64 + 0.5]);
        }
    }
    let mut c = [mx / mn + 0.5, my / mn + 0.5, (mn / std::f64::consts::PI).sqrt()];
    let mut fit = "middle";
    if edge.len() >= 40 {
        c = circle(&edge);
        let keep: Vec<[f64; 2]> = edge.iter().copied().filter(|&[x, y]| ((x - c[0]).hypot(y - c[1]) - c[2]).abs() < 3.0).collect();
        if keep.len() >= 40 {
            c = circle(&keep);
        }
        fit = "edge";
    }
    let w_ = |x: f64| (cx - S + x * 2.0 * S / N as f64) * MM;
    let h_ = |y: f64| (cy - S + y * 2.0 * S / N as f64) * MM;
    let bx = [w_(x0 as f64), w_(x1 as f64 + 1.0), h_(y0 as f64), h_(y1 as f64 + 1.0)];
    let mid = [(bx[0] + bx[1]) / 2.0, (bx[2] + bx[3]) / 2.0];
    let (w, h) = (bx[1] - bx[0], bx[3] - bx[2]);
    let p = [w_(c[0]), h_(c[1])];
    json!({
        "box": bx, "clipped": x0 == 0 || y0 == 0 || x1 == N - 1 || y1 == N - 1, "width": w, "height": h, "iris": p,
        "iris_r": c[2] * 2.0 * S * MM / N as f64, "fit": fit, "edge_px": edge.len(), "ball": ball.map(|x| x * MM),
        "in_mm": inward * (p[0] - mid[0]), "up_mm": p[1] - mid[1], "across": inward * (p[0] - mid[0]) / w, "up": (p[1] - mid[1]) / h,
    })
}

/// A picture's lightness at texture coordinates `uv`, read bilinearly with the texture flipped as three.js flips it.
fn sample(img: &image::RgbaImage, uv: [f64; 2]) -> f64 {
    let (w, h) = (img.width() as f64, img.height() as f64);
    let x = (uv[0] * w - 0.5).clamp(0.0, w - 1.0);
    let y = ((1.0 - uv[1]) * h - 0.5).clamp(0.0, h - 1.0);
    let (xi, yi) = (x.floor() as u32, y.floor() as u32);
    let (fx, fy) = (x - xi as f64, y - yi as f64);
    let lum = |x: u32, y: u32| {
        let p = img.get_pixel(x.min(img.width() - 1), y.min(img.height() - 1));
        0.299 * f64::from(p[0]) + 0.587 * f64::from(p[1]) + 0.114 * f64::from(p[2])
    };
    let a = lum(xi, yi) * (1.0 - fx) + lum(xi + 1, yi) * fx;
    let b = lum(xi, yi + 1) * (1.0 - fx) + lum(xi + 1, yi + 1) * fx;
    a * (1.0 - fy) + b * fy
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let home = PathBuf::from(std::env::var("HOME").unwrap());
    let (mut root, mut mode, mut kotor_file, mut only) = (PathBuf::from(ROOT), "live".to_string(), None, None::<Vec<String>>);
    let (mut out, mut set) = (None, None);
    let mut i = 0;
    while i < args.len() {
        let next = || args[i + 1].clone();
        match args[i].as_str() {
            "--root" => root = PathBuf::from(next()),
            "--mode" => mode = next(),
            "--kotor" => kotor_file = Some(PathBuf::from(next())),
            "--heads" => only = Some(next().split(',').map(String::from).collect()),
            a if out.is_none() => {
                out = Some(PathBuf::from(a));
                i += 1;
                continue;
            }
            a => {
                set = Some(a.to_string());
                i += 1;
                continue;
            }
        }
        i += 2;
    }
    let out = out.expect("usage: r119_iris_read <out.json> [set] [--mode live|texture] [--root <served folder>] [--kotor <reference read>]");
    let kotor_file = kotor_file.unwrap_or_else(|| home.join(KOTOR).join(if mode == "live" { "iris_live.json" } else { "iris_texture.json" }));
    let kotor = read_json(&kotor_file);
    let kit = Kit::load(&root, set.as_deref());
    let js = String::from_utf8(std::fs::read(served(&root, "sliders.js")).unwrap()).unwrap();
    let paint_js = String::from_utf8_lossy(&std::fs::read(served(&root, "paint_live.js")).unwrap_or(Vec::new())).into_owned();
    let d = constant(&js, "D").unwrap_or("/nose/data/".into());

    // viewer 2's mesh: its triangles over its own vertices and the midpoints of its edges, and the vertex of ours each one copies
    let common = read_json(&served(&root, "data/common.json"));
    let vmap: Vec<usize> = u32s(&std::fs::read(served(&root, "viewer_map.bin")).unwrap()).into_iter().map(|x| x as usize).collect();
    let u16s = |s: &Value| b64(s.as_str().unwrap()).as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c) as usize).collect::<Vec<_>>();
    let (vt, ve) = (u16s(&common["tris"]), u16s(&common["edges"]));
    let vn = common["n"].as_u64().unwrap() as usize;
    let tris = kit.triangles();
    let vc = tris.iter().copied().max().unwrap() as usize + 1;
    // sliders.js's skinCutter: each drawn triangle keyed by the triangle of ours it lies in
    let keys: Vec<i64> = vt
        .as_chunks::<3>().0.iter()
        .map(|t| {
            let mut s: Vec<usize> = Vec::new();
            for &v in t {
                let add: Vec<usize> = if v < vn { vec![vmap[v]] } else { vec![vmap[ve[2 * (v - vn)]], vmap[ve[2 * (v - vn) + 1]]] };
                for a in add {
                    if !s.contains(&a) {
                        s.push(a);
                    }
                }
            }
            s.sort_unstable();
            if s.len() == 3 { ((s[0] * vc + s[1]) * vc + s[2]) as i64 } else { -1 }
        })
        .collect();

    // the lid pieces' rig, on the base as the page gives it (float32)
    let edges = read_json(&served(&root, "/lids/data/lid_edges.json"));
    let base64 = f64s(&std::fs::read(served(&root, &format!("/sets/{}/base.bin", kit.bases))).unwrap());
    let nb = edges["vertices"].as_u64().unwrap() as usize;
    let base: Vec<V3> = base64[..3 * nb].as_chunks::<3>().0.iter().map(|c| [0, 1, 2].map(|k| f64::from(c[k] as f32))).collect();
    let eye_edges: Vec<EyeEdge> = ["L", "R"]
        .iter()
        .map(|k| {
            let e = &edges["eyes"][*k];
            let us = |v: &Value| v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u32).collect::<Vec<_>>();
            EyeEdge {
                edge: us(&e["edge"]),
                upper: e["lid"].as_array().unwrap().iter().map(|l| l.as_str() == Some("upper")).collect(),
                inner_corner: e["inner_corner"].as_u64().unwrap() as u32,
                outer_corner: e["outer_corner"].as_u64().unwrap() as u32,
                centre: us(&e["eyeball_centre_vertices"]),
                temple_plus_x: e["temple_is_plus_x"].as_bool().unwrap(),
            }
        })
        .collect();
    let t3: Vec<[u32; 3]> = tris.as_chunks::<3>().0.iter().map(|c| [c[0], c[1], c[2]]).collect();
    let rig = LidRig::new(&t3, &base, &eye_edges);
    let settings = Settings { open: 0.0, lash_length: 1.2, lash_thickness: 0.25, lash_tilt: 35.0, match_clip: false, pivot_back: 0.0, ..Settings::default() };

    // the live paint's recipes and the gaze the served live paint reads, or the eye textures and KOTOR's old eyeballs
    let recipes = read_json(&served(&root, "/paint/live/recipes.json"));
    let gaze_url = if paint_js.contains("/sets/${HeadSliders.set}/gaze.json") {
        format!("/sets/{}/gaze.json", kit.set)
    } else {
        let top = paint_js.split("get(\"top\") || \"").nth(1).and_then(|s| s.split('"').next()).unwrap_or("top23h");
        format!("/nose/data/eyes/gaze_{top}.json")
    };
    let gaze = read_json(&served(&root, &gaze_url));
    let eyes_json = read_json(&served(&root, "data/eyes.json"));
    let old = read_json(&served(&root, &format!("{d}eyes/oldballs_top23h.json")));

    let heads: Vec<String> = only.unwrap_or_else(|| {
        let mut h: Vec<String> = kotor.as_object().unwrap().keys().cloned().collect();
        h.retain(|x| kit.values["values"].get(x).is_some());
        h
    });
    let mut res = if out.exists() { read_json(&out).as_object().cloned().unwrap_or(Map::new()) } else { Map::new() };
    use head_eyes::ball::{BACK, COLUMNS, FRONT_RINGS};
    let rings = FRONT_RINGS + BACK.len();
    let per = rings * COLUMNS;
    let ring_deg = |r: usize| if r < FRONT_RINGS { r as f64 * head_eyes::ball::RING_DEG } else { BACK[r - FRONT_RINGS] };
    for h in &heads {
        let world = kit.build(h);
        let wv: Vec<V3> = world.as_chunks::<3>().0.iter().map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
        let pieces: Vec<_> = rig.eyes.iter().map(|e| build_eye(e, &rig.triangles, &wv, &settings)).collect();
        let mut hidden = HashSet::new();
        for p in &pieces {
            for &f in &p.hidden_faces {
                let f = f as usize;
                let mut k = [tris[3 * f] as usize, tris[3 * f + 1] as usize, tris[3 * f + 2] as usize];
                k.sort_unstable();
                hidden.insert(((k[0] * vc + k[1]) * vc + k[2]) as i64);
            }
        }
        let vpos = |v: usize| -> V3 {
            if v < vn {
                wv[vmap[v]]
            } else {
                let (a, b) = (wv[vmap[ve[2 * (v - vn)]]], wv[vmap[ve[2 * (v - vn) + 1]]]);
                [0, 1, 2].map(|k| (f64::from(a[k] as f32) + f64::from(b[k] as f32)) / 2.0)
            }
        };
        let mut scene: Vec<Tri> = Vec::new();
        for (t, key) in vt.as_chunks::<3>().0.iter().zip(&keys) {
            if !hidden.contains(key) {
                scene.push(Tri { p: [vpos(t[0]), vpos(t[1]), vpos(t[2])], eyeball: false, uv: [[0.0; 2]; 3] });
            }
        }
        for p in &pieces {
            let pv = |i: u32| p.positions[i as usize].map(f64::from);
            for t in &p.triangles {
                scene.push(Tri { p: t.map(pv), eyeball: false, uv: [[0.0; 2]; 3] });
            }
            let lv = |i: u32| p.lash_positions[i as usize].map(f64::from);
            for t in &p.lash_triangles {
                scene.push(Tri { p: t.map(lv), eyeball: false, uv: [[0.0; 2]; 3] });
            }
        }
        // the eyeballs, with sliders.js's texture coordinates for the mode
        let balls = kit.balls(&world);
        let pts = kit.eyeball_points(h, &world);
        let oldh = &old["heads"][h.as_str()];
        let shift = if mode != "live" && !oldh.is_null() { old["shift_in_mm"][h.as_str()].as_f64().unwrap_or(0.0) / 1000.0 } else { 0.0 };
        let mut uv = vec![[0.0; 2]; 2 * per];
        for (e, key) in ["L", "R"].iter().enumerate() {
            let r = balls[e].1;
            for j in 0..per {
                let (ring, col) = (j / COLUMNS, j % COLUMNS);
                let (a, b) = (ring_deg(ring).to_radians(), col as f64 * 2.0 * std::f64::consts::PI / COLUMNS as f64);
                let u = [a.sin() * b.cos(), a.sin() * b.sin()];
                let mut t = u;
                if mode != "live" && !oldh[*key].is_null() {
                    let o3 = oldh[*key][3].as_f64().unwrap();
                    let inward = if balls[e].0[0] > balls[1 - e].0[0] { -1.0 } else { 1.0 };
                    let (x, y) = ((u[0] * r - inward * shift) / o3, u[1] * r / o3);
                    let q = x.hypot(y);
                    t = if q > 0.999 { [0.999 * x / q, 0.999 * y / q] } else { [x, y] };
                }
                uv[e * per + j] = [t[0] / 4.0 + 0.25 + 0.5 * e as f64, t[1] / 2.0 + 0.5];
            }
        }
        let bp = |i: usize| [f64::from(pts[3 * i]), f64::from(pts[3 * i + 1]), f64::from(pts[3 * i + 2])];
        for e in 0..2 {
            for ra in 0..rings - 1 {
                for b in 0..COLUMNS {
                    let i0 = e * per + ra * COLUMNS + b;
                    let i1 = e * per + ra * COLUMNS + (b + 1) % COLUMNS;
                    for tri in [[i0, i0 + COLUMNS, i1 + COLUMNS], [i0, i1 + COLUMNS, i1]] {
                        scene.push(Tri { p: tri.map(bp), eyeball: true, uv: tri.map(|i| uv[i]) });
                    }
                }
            }
        }
        // the flat picture's lightness at a texture coordinate
        let tex = if mode == "live" {
            None
        } else {
            let f = eyes_json["file"].as_str().unwrap().replace("{name}", h);
            Some(image::open(served(&root, &format!("data/tex/{f}"))).unwrap_or_else(|e| panic!("{h}'s eye texture: {e}")).to_rgba8())
        };
        // the live irises: centre, iris radius and pupil radius in each eye's square, as the painter's eyeball_irises gives them
        let irises: Option<[[f64; 4]; 2]> = (mode == "live").then(|| {
            let rec = &recipes["heads"][h.as_str()];
            let g = &gaze["heads"][h.as_str()];
            let get = |id: &str| g.get(id).or_else(|| rec.get(id)).and_then(Value::as_f64);
            let mut ball = head_paint::eyeball::Eyeball::DEFAULT;
            for (i, s) in head_paint::eyeball::SLIDERS.iter().enumerate() {
                if let Some(v) = get(&format!("eye_{}", s.id)) {
                    *ball.field(i) = v;
                }
            }
            let centres = head_paint::eyeball::iris_centres_on(&wv, &ball, head_paint::eyes::LidEdge::Rim);
            let radii = head_paint::eyes::eyeball_radii(&wv);
            // side 1 is the eye on the head's x > 0 side, our "L"
            [1, 0].map(|s| [centres[s][0] / radii[s], centres[s][1] / radii[s], ball.iris_share(radii[s]), ball.get(head_paint::eyeball::k::PUPIL)])
        });
        let light = |uvp: [f64; 2]| -> f64 {
            match (&tex, &irises) {
                (Some(img), _) => sample(img, uvp),
                (None, Some(ir)) => {
                    let e = usize::from(uvp[0] >= 0.5);
                    let (sx, sy) = ((uvp[0] - 0.25 - 0.5 * e as f64) * 4.0, (uvp[1] - 0.5) * 2.0);
                    let g = ir[e];
                    let d = (sx - g[0]).hypot(sy - g[1]);
                    if d < g[2] * g[3] {
                        PUPIL
                    } else if d < g[2] {
                        IRIS
                    } else {
                        WHITE
                    }
                }
                _ => WHITE,
            }
        };
        let midx = (balls[0].0[0] + balls[1].0[0]) / 2.0;
        let mut ours = Map::new();
        for (e, key) in ["L", "R"].iter().enumerate() {
            let c = balls[e].0;
            let pic = draw(&scene, c[0], c[1]);
            let t: Vec<f64> = (0..N * N).map(|s| if pic.mask[s] { light(pic.uv[s]) } else { 0.0 }).collect();
            ours.insert(key.to_string(), read_eye(&pic.mask, &t, c[0], c[1], c, if c[0] > midx { -1.0 } else { 1.0 }));
        }
        let k = &kotor[h.as_str()];
        res.insert(h.clone(), json!({"skin": k["skin"], "kotor": k["kotor"], "ours": ours}));
        let f = |e: &Value| if e.is_null() { "unread".to_string() } else { format!("{:+.3}/{:+.3}", e["across"].as_f64().unwrap(), e["up"].as_f64().unwrap()) };
        println!("{h:22} ours L {} R {}", f(&ours["L"]), f(&ours["R"]));
    }
    std::fs::write(&out, serde_json::to_string(&Value::Object(res)).unwrap()).unwrap();
}
