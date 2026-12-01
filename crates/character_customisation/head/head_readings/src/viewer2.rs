//! Viewer 2's heads, built from the files the page serves, the way its sliders.js builds them: the set and its slider files, each head as
//! its sex's base plus each value times its slider's movement, the ear flaps filled in, and the eyeballs round their centre vertices.
//! `load_check` and `scorecard_builds` read the page's constants (SET, FEATURES, BALL and the folders) from the served sliders.js.

use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// The folder that port 8765 serves viewer 2 from.
pub const ROOT: &str = "/private/tmp/claude-501/-Users-david-perso-kjk/10035d93-2b63-4fbe-8d90-9e81fd5ef380/scratchpad/viewer-local";

/// One tab of the panel: its slider file, the sliders it hides and, for the nose, the groups it keeps.
pub struct Feature {
    pub key: String,
    /// The tab's title, and the tab it is shown under when that is another feature's.
    pub title: Option<String>,
    pub tab: Option<String>,
    pub file: String,
    pub hide: Vec<String>,
    pub groups: Option<Vec<String>>,
}

/// The text between `name: "` and the next quote on a line of FEATURES.
fn field(line: &str, name: &str) -> Option<String> {
    let at = line.find(&format!("{name}: \""))? + name.len() + 3;
    Some(line[at..].split('"').next()?.to_string())
}

/// The strings of `name: [...]` on a line of FEATURES.
fn list(line: &str, name: &str) -> Option<Vec<String>> {
    let at = line.find(&format!("{name}: ["))? + name.len() + 3;
    let inner = line[at..].split(']').next()?;
    Some(inner.split(',').map(|s| s.trim().trim_matches('"').to_string()).filter(|s| !s.is_empty()).collect())
}

/// The value of `const NAME = "..."` in a script.
pub fn constant(js: &str, name: &str) -> Option<String> {
    let at = js.find(&format!("const {name} = \""))? + name.len() + 10;
    Some(js[at..].split('"').next()?.to_string())
}

/// A number after `name: ` on the line that holds `marker`.
pub fn number_on(js: &str, marker: &str, name: &str) -> Option<usize> {
    let line = js.lines().find(|l| l.contains(marker))?;
    let at = line.find(&format!("{name}: "))? + name.len() + 2;
    line[at..].split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

pub fn features(js: &str) -> Vec<Feature> {
    let start = js.find("const FEATURES = [").expect("sliders.js has no FEATURES");
    let end = start + js[start..].find("];").expect("FEATURES does not end");
    js[start..end]
        .lines()
        .filter(|l| l.contains("key: \""))
        .map(|l| Feature {
            key: field(l, "key").unwrap(),
            title: field(l, "title"),
            tab: field(l, "tab"),
            file: field(l, "file").expect("a feature without a file"),
            hide: list(l, "hide").unwrap_or(Vec::new()),
            groups: list(l, "groups"),
        })
        .collect()
}

/// The served folder's file for a URL path of the page (a query is dropped, and a path without a leading slash is under viewer2/).
pub fn served(root: &Path, url: &str) -> PathBuf {
    let path = url.split('?').next().unwrap();
    match path.strip_prefix('/') {
        Some(p) => root.join(p),
        None => root.join("viewer2").join(path),
    }
}

pub fn f32s(b: &[u8]) -> Vec<f32> {
    b.as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c)).collect()
}

pub fn f64s(b: &[u8]) -> Vec<f64> {
    b.as_chunks::<8>().0.iter().map(|c| f64::from_le_bytes(*c)).collect()
}

pub fn u32s(b: &[u8]) -> Vec<u32> {
    b.as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c)).collect()
}

fn floats(v: &Value) -> Vec<f64> {
    v.as_array().map(|a| a.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect()).unwrap_or(Vec::new())
}

fn indices(v: &Value) -> Vec<usize> {
    v.as_array().map(|a| a.iter().map(|x| x.as_u64().unwrap_or(0) as usize).collect()).unwrap_or(Vec::new())
}

/// A slider's movement at +1 or -1 on every vertex, as sliders.js's `movement`: a slider without keys moves its own vertices by value
/// times its moves, and a slider with keys mixes the file's fields with the weights of its key at that value.
pub fn movement(d: &Value, s: &Value, value: f64, vc: usize) -> Option<Vec<f64>> {
    let mut out = vec![0.0; 3 * vc];
    let keys = s["keys"].as_array().filter(|k| !k.is_empty());
    let Some(keys) = keys else {
        let (vs, mv) = (indices(&s["vertices"]), floats(&s["moves"]));
        for (i, v) in vs.iter().enumerate() {
            for c in 0..3 {
                out[3 * v + c] = value * mv[3 * i + c];
            }
        }
        return Some(out);
    };
    let key = keys.iter().find(|k| k["value"].as_f64() == Some(value))?;
    let ws = floats(&key["weights"]);
    for (j, f) in indices(&key["fields"]).iter().enumerate() {
        let fd = &d["fields"][*f];
        let (vs, mv) = (indices(&fd["vertices"]), floats(&fd["moves"]));
        for (i, v) in vs.iter().enumerate() {
            for c in 0..3 {
                out[3 * v + c] += ws[j] * mv[3 * i + c];
            }
        }
    }
    Some(out)
}

pub fn sparse(m: &[f64]) -> Vec<(usize, f64)> {
    m.iter().enumerate().filter(|(_, x)| **x != 0.0).map(|(i, x)| (i, *x)).collect()
}

/// The words and range of a slider the solve uses, in the order of `sliders`.
pub struct SliderWords {
    pub feature: String,
    pub name: String,
    pub hint: String,
    pub unit: String,
    pub low: f64,
    pub high: f64,
}

/// Whether the solve uses slider `s` of feature `f` (`sliders.js`'s `kit`): a shape slider that is not fixed or hidden, in the feature's
/// groups when it names some.
fn used(f: &Feature, s: &Value) -> bool {
    let name = s["name"].as_str().unwrap_or("");
    let grouped = f.groups.as_ref().is_none_or(|g| g.iter().any(|x| Some(x.as_str()) == s["group"].as_str()));
    grouped && !s["fixed"].as_bool().unwrap_or(false) && s["kind"].as_str() == Some("shape") && !f.hide.iter().any(|h| h == name)
}

/// The slider file of feature `f`: the set of bases' own copy when it has one, else the shared one.
fn slider_file(root: &Path, js: &str, bases: &str, f: &Feature) -> Result<Value, String> {
    let sets = constant(js, "SETS").unwrap_or("/sets/".into());
    let d = constant(js, "D").unwrap_or("/nose/data/".into());
    let own = served(root, &format!("{sets}{bases}/sliders"));
    let url = if own.join(&f.file).exists() { format!("{sets}{bases}/sliders/{}", f.file) } else { format!("{d}{}", f.file) };
    serde_json::from_slice(&std::fs::read(served(root, &url)).map_err(|e| format!("{url}: {e}"))?).map_err(|e| format!("{url}: {e}"))
}

/// The words and range of each slider `sliders` gives, in the same order.
pub fn slider_words(root: &Path, js: &str, bases: &str) -> Result<Vec<SliderWords>, String> {
    let mut out = Vec::new();
    for f in features(js) {
        let file = slider_file(root, js, bases, &f)?;
        for s in file["sliders"].as_array().into_iter().flatten().filter(|s| used(&f, s)) {
            let text = |k: &str| s[k].as_str().unwrap_or("").to_string();
            out.push(SliderWords {
                feature: f.key.clone(),
                name: text("name"),
                hint: text("hint"),
                unit: text("unit"),
                low: s["low"].as_f64().unwrap_or(-1.0),
                high: s["high"].as_f64().unwrap_or(1.0),
            });
        }
    }
    Ok(out)
}

/// A slider the solve uses: its id ("feature:name"), its movement at +1 and, when its two sides are not mirror images, at -1.
pub struct Slider {
    pub id: String,
    pub up: Vec<(usize, f64)>,
    pub dn: Option<Vec<(usize, f64)>>,
}

/// The sliders of FEATURES that the solve uses, from the set of bases' own slider files where it has them, else the shared ones. A slider
/// whose two sides agree within 2% moves by its +1 movement on both sides, as the solve treats it.
pub fn sliders(root: &Path, js: &str, bases: &str, vc: usize) -> Result<Vec<Slider>, String> {
    let mut out = Vec::new();
    for f in features(js) {
        let file = slider_file(root, js, bases, &f)?;
        if file["vertex_count"].as_u64() != Some(vc as u64) {
            return Err(format!("{} is for {} vertices, the bases have {vc}", f.file, file["vertex_count"]));
        }
        for s in file["sliders"].as_array().into_iter().flatten().filter(|s| used(&f, s)) {
            let name = s["name"].as_str().unwrap_or("");
            let up = movement(&file, s, 1.0, vc).ok_or(format!("{}: the slider {name} has no movement at +1", f.file))?;
            let mut dn = movement(&file, s, -1.0, vc);
            if let Some(m) = &dn {
                let (mut far, mut size) = (0.0f64, 1e-12f64);
                for k in 0..up.len() {
                    far = far.max((up[k] + m[k]).abs());
                    size = size.max(up[k].abs());
                }
                if far <= 0.02 * size {
                    dn = None;
                }
            }
            out.push(Slider { id: format!("{}:{name}", f.key), up: sparse(&up), dn: dn.map(|m| sparse(&m)) });
        }
    }
    Ok(out)
}

/// The base plus each value times its slider's movement (sliders.js's `raw`), in metres on the 4,750 vertices.
pub fn raw(start: &[f32], sliders: &[Slider], values: &[f64]) -> Vec<f64> {
    let mut got: Vec<f64> = start.iter().map(|x| f64::from(*x)).collect();
    for (k, &x) in values.iter().enumerate() {
        if x == 0.0 {
            continue;
        }
        let s = &sliders[k];
        let (m, a) = match (&s.dn, x < 0.0) {
            (Some(dn), true) => (dn, -x),
            _ => (&s.up, x),
        };
        for &(j, by) in m {
            got[j] += a * by;
        }
    }
    got
}

/// A solved set as the page builds it.
pub struct Kit {
    pub set: String,
    pub bases: String,
    pub sliders: Vec<Slider>,
    pub values: Value,
    pub starts: [Vec<f32>; 2],
    pub tris: Vec<u32>,
    pub first: Vec<u32>,
    pub ear: Vec<u32>,
    pub ear_nb: HashMap<u32, Vec<u32>>,
    pub ear_members: HashMap<u32, Vec<usize>>,
    /// lid_edges.json's eyeball-centre vertices, "L" then "R"
    pub centres: [Vec<usize>; 2],
    pub root: PathBuf,
    pub pushes: String,
}

fn read(root: &Path, url: &str) -> Vec<u8> {
    std::fs::read(served(root, url)).unwrap_or_else(|e| panic!("{url} ({}): {e}", served(root, url).display()))
}

fn json(root: &Path, url: &str) -> Value {
    serde_json::from_slice(&read(root, url)).unwrap_or_else(|e| panic!("{url}: {e}"))
}

impl Kit {
    /// The set (or, without one, the SET the served sliders.js names) from the served folder `root`.
    pub fn load(root: &Path, set: Option<&str>) -> Kit {
        let js = String::from_utf8(read(root, "sliders.js")).unwrap();
        let set = set.map(String::from).unwrap_or_else(|| constant(&js, "SET").expect("sliders.js names no SET"));
        let sets = constant(&js, "SETS").unwrap_or("/sets/".into());
        let d = constant(&js, "D").unwrap_or("/nose/data/".into());
        let cd = constant(&js, "CD").unwrap_or("/wasm/head_eye_curve/data/".into());
        let values = json(root, &format!("{sets}{set}/values.json"));
        let bases = values["start"].as_str().expect("values.json names no bases").to_string();
        let starts = [f32s(&read(root, &format!("{sets}{bases}/start_m.bin"))), f32s(&read(root, &format!("{sets}{bases}/start_f.bin")))];
        let vc = starts[0].len() / 3;
        let sliders = sliders(root, &js, &bases, vc).unwrap_or_else(|e| panic!("{e}"));
        let tris = u32s(&read(root, &format!("{d}triangles.bin")));
        let group = u32s(&read(root, &format!("{cd}group.bin")));
        let first = u32s(&read(root, &format!("{cd}first.bin")));
        // the ear flaps' merged vertices, their neighbours across the triangles and their members
        let ear_set: HashSet<u32> = json(root, &format!("{sets}ears/kit.json"))["ears"].as_array().unwrap().iter().map(|v| group[v.as_u64().unwrap() as usize]).collect();
        let mut ear: Vec<u32> = Vec::new();
        for v in json(root, &format!("{sets}ears/kit.json"))["ears"].as_array().unwrap() {
            let g = group[v.as_u64().unwrap() as usize];
            if !ear.contains(&g) {
                ear.push(g);
            }
        }
        let mut ear_nb: HashMap<u32, Vec<u32>> = ear.iter().map(|g| (*g, Vec::new())).collect();
        for t in tris.as_chunks::<3>().0.iter() {
            for a in 0..3 {
                let (u, v) = (group[t[a] as usize], group[t[(a + 1) % 3] as usize]);
                if u == v {
                    continue;
                }
                for (x, y) in [(u, v), (v, u)] {
                    if let Some(n) = ear_nb.get_mut(&x)
                        && !n.contains(&y)
                    {
                        n.push(y);
                    }
                }
            }
        }
        let mut ear_members: HashMap<u32, Vec<usize>> = HashMap::new();
        for (i, g) in group.iter().enumerate() {
            if ear_set.contains(g) {
                ear_members.entry(*g).or_default().push(i);
            }
        }
        let edges = json(root, "/lids/data/lid_edges.json");
        let centres = ["L", "R"].map(|k| edges["eyes"][k]["eyeball_centre_vertices"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect());
        // a page that fits its eyeballs to the openings (head_eyes' ellipsoid) has no folder of pushes
        let pushes = if js.contains("EyeballFitter") { "ellipsoid".into() } else { constant(&js, "PUSHES").unwrap_or("eyeballs".into()) };
        Kit { set, bases, sliders, values, starts, tris, first, ear, ear_nb, ear_members, centres, root: root.to_path_buf(), pushes }
    }

    pub fn names(&self) -> Vec<String> {
        self.values["values"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or(Vec::new())
    }

    /// The head's solved values in the order of `sliders`.
    pub fn solved(&self, name: &str) -> Vec<f64> {
        let at: HashMap<&str, usize> = self.sliders.iter().enumerate().map(|(k, s)| (s.id.as_str(), k)).collect();
        let mut out = vec![0.0; self.sliders.len()];
        for (key, x) in self.values["values"][name].as_object().unwrap_or_else(|| panic!("{} has no values for {name}", self.set)) {
            let k = at.get(key.as_str()).unwrap_or_else(|| panic!("{}/values.json gives {name} a value of {key}, which no slider file has", self.set));
            out[*k] = x.as_f64().unwrap();
        }
        out
    }

    /// The sex's base of a head.
    fn start(&self, name: &str) -> &[f32] {
        match self.values["sex"][name].as_str() {
            Some("m") => &self.starts[0],
            Some("f") => &self.starts[1],
            _ => panic!("{}/values.json gives {name} no sex", self.set),
        }
    }

    /// The head before its ears are filled in.
    pub fn raw(&self, name: &str) -> Vec<f64> {
        raw(self.start(name), &self.sliders, &self.solved(name))
    }

    /// The head as the page builds and draws it (sliders.js's `build`): each vertex of the ears' outer flaps keeps the sex's base and
    /// moves as the skin round it moves, its move filled in by 400 rounds of averaging over its merged neighbours, in float32.
    pub fn build(&self, name: &str) -> Vec<f32> {
        let mut out: Vec<f32> = self.raw(name).iter().map(|x| *x as f32).collect();
        let start = self.start(name);
        let mut p: HashMap<u32, [f64; 3]> = HashMap::new();
        let pos = |p: &mut HashMap<u32, [f64; 3]>, g: u32, out: &[f32]| -> [f64; 3] {
            *p.entry(g).or_insert_with(|| {
                let i = 3 * self.first[g as usize] as usize;
                [0, 1, 2].map(|c| f64::from(out[i + c]) - f64::from(start[i + c]))
            })
        };
        for _ in 0..400 {
            for g in &self.ear {
                let ns = &self.ear_nb[g];
                let mut m = [0.0; 3];
                for n in ns {
                    let q = pos(&mut p, *n, &out);
                    for c in 0..3 {
                        m[c] += q[c];
                    }
                }
                p.insert(*g, m.map(|x| x / ns.len() as f64));
            }
        }
        for g in &self.ear {
            let q = p[g];
            for &i in &self.ear_members[g] {
                for c in 0..3 {
                    out[3 * i + c] = (f64::from(start[3 * i + c]) + q[c]) as f32;
                }
            }
        }
        out
    }

    pub fn triangles(&self) -> &[u32] {
        &self.tris
    }

    /// Each eye's centre and radius in metres. On a page that fits ellipsoids, the ellipsoid's centre and its smallest radius, as
    /// sliders.js gives the rig. Else from its 8 eyeball-centre vertices: the Eyeball size slider scales their ring (6.907 mm from its
    /// mean at the radius of 12.3 mm) with the radius.
    pub fn balls(&self, world: &[f32]) -> [([f64; 3], f64); 2] {
        if self.pushes == "ellipsoid" {
            let raw: Vec<[f64; 3]> = world.chunks_exact(3).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
            return crate::eyeballs::ellipsoids(&raw).map(|e| (e.centre, e.radii.iter().copied().fold(f64::INFINITY, f64::min)));
        }
        [0, 1].map(|e| {
            let ids = &self.centres[e];
            let mut c = [0.0; 3];
            for &v in ids {
                for k in 0..3 {
                    c[k] += f64::from(world[3 * v + k]) / ids.len() as f64;
                }
            }
            let s: f64 = ids.iter().map(|&v| (0..3).map(|k| (f64::from(world[3 * v + k]) - c[k]).powi(2)).sum::<f64>()).sum();
            (c, 0.0123 * (s / ids.len() as f64).sqrt() / 0.006907)
        })
    }

    /// The two eyeballs as the page draws them (sliders.js's `eyeballMesh`), each point moved by its push: "L" then "R", rings round the
    /// forward axis then columns. The push file is `<set>/<pushes>/<head>.bin`.
    pub fn eyeball_points(&self, name: &str, world: &[f32]) -> Vec<f32> {
        use head_eyes::ball::{BACK, COLUMNS, FRONT_RINGS, PUSH_UNIT, RING_DEG, TURN};
        if self.pushes == "ellipsoid" {
            let raw: Vec<[f64; 3]> = world.chunks_exact(3).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();
            return crate::eyeballs::ellipsoids(&raw).iter().flat_map(|e| e.points()).flat_map(|p| p.map(|x| x as f32)).collect();
        }
        let sets = "/sets/";
        let push: Vec<i16> = read(&self.root, &format!("{sets}{}/{}/{name}.bin", self.set, self.pushes)).as_chunks::<2>().0.iter().map(|c| i16::from_le_bytes(*c)).collect();
        let rings = FRONT_RINGS + BACK.len();
        let per = rings * COLUMNS;
        let ring_deg = |i: usize| if i < FRONT_RINGS { i as f64 * RING_DEG } else { BACK[i - FRONT_RINGS] };
        let mut out = vec![0f32; 3 * 2 * per];
        for (e, (c, r)) in self.balls(world).into_iter().enumerate() {
            for j in 0..per {
                let ring = j / COLUMNS;
                let a = ring_deg(ring) * std::f64::consts::PI / 180.0;
                let b = (j % COLUMNS) as f64 * 2.0 * std::f64::consts::PI / COLUMNS as f64;
                let u = [a.sin() * b.cos(), a.sin() * b.sin(), a.cos()];
                let f = if ring < FRONT_RINGS { f64::from(push[e * FRONT_RINGS * COLUMNS + j]) * PUSH_UNIT } else { 0.0 };
                let tw = ((ring_deg(ring) - TURN[0]) / (TURN[1] - TURN[0])).clamp(0.0, 1.0);
                let w = tw * tw * (3.0 - 2.0 * tw);
                let v = [w * u[0], w * u[1], 1.0 - w + w * u[2]];
                let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                let i = e * per + j;
                for k in 0..3 {
                    let s = (c[k] + r * u[k]) as f32;
                    out[3 * i + k] = (f64::from(s) + r * f * v[k] / l) as f32;
                }
            }
        }
        out
    }
}
