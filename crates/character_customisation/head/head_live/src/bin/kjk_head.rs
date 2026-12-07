//! Exports viewer 2's current head data into the game's head data (`head_live::FOLDER`, `data/head` in the checkout): the kit kjk
//! builds and paints the head from, and the pictures of the head's skin, eyeballs and lash at its own values.
//!
//! `kjk_head [<out dir>] [<head>] [--root <served folder>] [--as <kotor head>] [--set <solved set>]`, the set being the one viewer 2's
//! page names by default, and the out dir the checkout's `data/head`.
//!
//! The head data has a version (`head_live::Meta::version`). When the export changes any file of the folder, the version goes up by
//! one. When it changes nothing, the version stays.
//!
//! `kjk_head --paint-values <file>` writes instead the paint every head takes in kjk, for viewer 2's live paint to show the same paint.
//!
//! - The head is built as viewer 2 builds it from the set its sliders.js names (`head_readings::viewer2::Kit`): its sex's base, each
//!   solved value times its slider's movement, and the ears' flaps kept as the base's ears and moved with the skin round them. Without a head, it is the head viewer 2 opens on, Bastila.
//! - The skin is painted as viewer 2's live paint paints it (`paint_live.js`, `head_live::paint`).
//! - The skin is viewer 2's drawn mesh (`common.json` in its data): the head's vertices in the viewer's order, each triangle cut in four
//!   at its edges' midpoints, the triangles below the neck's cut left out, with the viewer's texture coordinates and its weights on
//!   KOTOR's 23 face bones. A midpoint takes the mean of its two ends' weights.
//! - The eyeballs hang from the eyes' bones, `eyela` and `eyera`. They are the ellipsoids viewer 2 fits to each opening (`head_eyes::ellipsoid`), on every fourth ring and column of
//!   `head_eyes::ball`'s grid, and they read their paint as viewer 2's `eyeballMesh` lays it out.
//! - The meshes are moved from the head's frame to the space of the KOTOR head model `--as` (the head's own by default), through that
//!   model's `toFit` in viewer 2's data and the turn of axes between them. That space has +Y forward, +Z up and the character's left at -X.
//!
//! It writes the kit (`head_live::Kit`, with the meshes' texture coordinates and the paint's inputs), from which the game builds the
//! meshes (`head_live::Kit::meshes`), and the pictures `skin.png` and `eyes.png`, painted through the kit (`head_live::paint`).
//!
//! Run it as `cargo run --release -p head_live --features export --bin kjk_head`.

use base64::Engine;
use head_paint::controls::{controls, recipe_from};
use head_paint::hair_groups::{GroupKind, HairGroups};
use head_paint::live::Layout;
use head_readings::viewer2::{Kit, ROOT, f64s, u32s};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

type V3 = [f64; 3];

/// The head viewer 2 opens on (`viewer2.js`, its start).
const FIRST_HEAD: &str = "p_bastilah";
/// The paint from scratch's own values per head, which replace the head's old recipe where they are given.
const FRESH: &str = include_str!("../../data/fresh_recipes.json");
/// The lash's fitted values per head (reading 152), in the served folder, and the tab its sliders are shown under.
const LASH_FIT: &str = "lids/data/lash_fit.json";
const LASH_TAB: &str = "mh_eyes";
/// The strands' picture's size, in texels: one width holds `head_live::lash::PICTURE_STRANDS` strands of each layer's spacing, so that
/// it tiles along the band; its height runs from the free edge (top) to the root (bottom).
const STRANDS_SIZE: [u32; 2] = [256, 64];
/// How bright the strands' picture is against viewer 2's colours, on the picture's gamma-encoded values. The game multiplies those
/// values by its lighting, which left the band about 4 times brighter than viewer 2 lights it: at the full colours the Handmaiden's
/// band read 40 of 255 in the game, and 11 in viewer 2.
const STRANDS_SHOWN: f64 = 0.25;
/// The eyeballs keep every this many rings of the front and columns of `head_eyes::ball`'s grid.
const BALL_STEP: usize = 4;

fn read(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn json_at(path: &Path) -> Value {
    serde_json::from_slice(&read(path)).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// How far up the neck, in metres, the move that puts the base's rim on KOTOR's ring fades out (`head_shape::neck::place_rim`).
const RIM_REACH: f64 = 0.03;

/// The ring where the KOTOR head `kotor` ends and the bodies' torsos begin, in viewer 2's frame: the lowest loop of its mesh's open edges,
/// in loop order.
fn kotor_ring(root: &Path, kotor: &str) -> Vec<V3> {
    let head = json_at(&root.join(format!("viewer2/data/heads/{kotor}.json")));
    let soup: Vec<V3> = (head["kotor"]["materials"].as_array())
        .expect("the KOTOR head's materials")
        .iter()
        .flat_map(|m| {
            let raw = base64::engine::general_purpose::STANDARD.decode(m["pos"].as_str().expect("a material's pos")).expect("base64");
            head_readings::viewer2::f32s(&raw).as_chunks::<3>().0.iter().map(|c| c.map(f64::from)).collect::<Vec<V3>>()
        })
        .collect();
    let mut ids: HashMap<[i64; 3], u32> = HashMap::new();
    let mut places: Vec<V3> = Vec::new();
    let welded: Vec<u32> = (soup.iter())
        .map(|p| {
            *ids.entry(p.map(|x| (x * 1e5).round() as i64)).or_insert_with(|| {
                places.push(*p);
                places.len() as u32 - 1
            })
        })
        .collect();
    let lowest = (head_shape::neck::open_loops(welded.as_chunks::<3>().0).into_iter())
        .min_by(|a, b| mean_height(a, &places).total_cmp(&mean_height(b, &places)))
        .expect("the KOTOR head has an open edge");
    lowest.iter().map(|&v| places[v as usize]).collect()
}

fn mean_height(vertices: &[u32], places: &[V3]) -> f64 {
    vertices.iter().map(|&v| places[v as usize][1]).sum::<f64>() / vertices.len() as f64
}

/// Holds the neck's end on KOTOR's `ring`, so that the head joins KOTOR's bodies without a gap at every slider setting: the base's rim
/// (the open edge at the bottom of the drawn skin) goes onto the ring, and every slider's movement fades to nothing at the rim, over the
/// neck's height up to the jaw line (`head_shape::neck::lean_shares`). A slider that moves the whole head leans the neck (`lean_neck`).
/// Each slider's movement is then smoothed over the neck (`head_shape::neck::smooth_moves`). `mesh` is the whole head's triangles.
fn hold_neck(kit: &mut head_live::Kit, mesh: &[u32], ring: &[V3]) {
    let n = kit.viewer_map.len();
    // the drawn skin's triangles on the head's vertices: a midpoint is its own vertex, after the head's, by its two ends
    let mut midpoints: HashMap<[u32; 2], u32> = HashMap::new();
    let vertex_count = kit.start.len() as u32 / 3;
    let mut on_head = |d: u32| -> u32 {
        let d = d as usize;
        if d < n {
            return kit.viewer_map[d];
        }
        let [a, b] = kit.edges[d - n].map(|e| kit.viewer_map[e as usize]);
        let next = vertex_count + midpoints.len() as u32;
        *midpoints.entry([a.min(b), a.max(b)]).or_insert(next)
    };
    let drawn: Vec<u32> = kit.triangles.iter().map(|&d| on_head(d)).collect();
    let start: Vec<V3> = kit.start.as_chunks::<3>().0.iter().map(|c| c.map(f64::from)).collect();
    let rim: Vec<u32> = (head_shape::neck::open_loops(drawn.as_chunks::<3>().0).into_iter())
        .filter(|l| l.iter().any(|&v| v < vertex_count))
        .min_by(|a, b| {
            let height = |l: &[u32]| mean_height(&l.iter().copied().filter(|&v| v < vertex_count).collect::<Vec<_>>(), &start);
            height(a).total_cmp(&height(b))
        })
        .expect("the drawn skin has an open edge")
        .into_iter()
        .filter(|&v| v < vertex_count)
        .collect();
    let shown: std::collections::HashSet<u32> = drawn.iter().copied().filter(|&v| v < vertex_count).collect();
    let top = rim.iter().map(|&v| start[v as usize][1]).fold(f64::NEG_INFINITY, f64::max);
    let below: Vec<bool> = (0..vertex_count).map(|v| !shown.contains(&v) && start[v as usize][1] < top).collect();
    let placed = head_shape::neck::place_rim(&start, &start, &rim, &below, ring, RIM_REACH);
    let moved = placed.iter().zip(&start).map(|(p, s)| (0..3).map(|k| (p[k] - s[k]).powi(2)).sum::<f64>().sqrt()).fold(0.0, f64::max);
    kit.start = placed.iter().flatten().map(|&x| x as f32).collect();
    let on_rim: std::collections::HashSet<u32> = rim.iter().copied().collect();
    kit.seam = (0..n as u32).filter(|&d| on_rim.contains(&kit.viewer_map[d as usize])).collect();
    let shown: Vec<bool> = (0..vertex_count).map(|v| shown.contains(&v)).collect();
    let lean = head_shape::neck::lean_shares(&placed, &rim, &shown, &below);
    for (m, slider) in kit.movements.iter_mut().zip(&kit.meta.sliders) {
        for pairs in std::iter::once(&mut m.up).chain(m.down.as_mut()) {
            if LEANING.contains(&slider.id.as_str()) {
                lean_neck(pairs, &lean, &shown, vertex_count as usize);
                continue;
            }
            for (i, d) in pairs.iter_mut() {
                *d *= lean[*i as usize / 3] as f32;
            }
            pairs.retain(|(_, d)| *d != 0.0);
        }
    }
    let edges: Vec<[u32; 2]> = mesh.as_chunks::<3>().0.iter().flat_map(|t| [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]]).collect();
    // the vertices the mesh splits at one place, along its seams
    let mut at_place: HashMap<[i64; 3], Vec<u32>> = HashMap::new();
    for (v, p) in placed.iter().enumerate() {
        at_place.entry(p.map(|x| (x * 1e5).round() as i64)).or_default().push(v as u32);
    }
    let same: Vec<Vec<u32>> = at_place.into_values().filter(|g| g.len() > 1).collect();
    let strength: Vec<f64> = (0..vertex_count as usize)
        .map(|v| if below[v] || on_rim.contains(&(v as u32)) { 0.0 } else { NECK_SMOOTH_STRENGTH * (1.0 - lean[v]) })
        .collect();
    for m in &mut kit.movements {
        for pairs in std::iter::once(&mut m.up).chain(m.down.as_mut()) {
            if !pairs.iter().any(|&(i, _)| strength[i as usize / 3] > 0.0) {
                continue;
            }
            let mut moves = vec![[0.0f64; 3]; vertex_count as usize];
            for &(i, d) in pairs.iter() {
                moves[i as usize / 3][i as usize % 3] = f64::from(d);
            }
            head_shape::neck::smooth_moves(&mut moves, &edges, &same, &strength, NECK_SMOOTH_ROUNDS);
            *pairs = (moves.iter().enumerate())
                .flat_map(|(v, d)| (0..3).map(move |k| (3 * v as u32 + k as u32, d[k] as f32)))
                .filter(|(_, d)| *d != 0.0)
                .collect();
        }
    }
    println!(
        "neck: the rim's {} vertices put on KOTOR's ring of {}, the base moved by up to {:.1} mm, {} vertices under the rim",
        rim.len(),
        ring.len(),
        1000.0 * moved,
        below.iter().filter(|b| **b).count()
    );
}

/// How many times each slider's push is smoothed over the neck (`head_shape::neck::smooth_moves`), and how much at the collar each
/// time. The strength falls to nothing at the jaw line, with the lean's share.
const NECK_SMOOTH_ROUNDS: usize = 20;
const NECK_SMOOTH_STRENGTH: f64 = 0.5;

/// The sliders that move the whole head on the body. With the neck's end held, each of them leans the neck under the head
/// (`lean_neck`).
const LEANING: [&str; 4] = ["head.position_back_forward", "head.position_in_out", "head.position_down_up", "chin.neck_height"];

/// Sliders that viewer 2 has twice under two names, each with the twin that stays. The export drops the first, after checking that both
/// move the head the same way, and adds its value to the twin's so the head keeps its shape.
const TWINS: [(&str, &str); 1] = [("chin.neck_neck_height", "head.position_down_up")];

fn drop_twins(kit: &mut head_live::Kit) {
    for (gone, kept) in TWINS {
        let at = |id: &str| kit.meta.sliders.iter().position(|s| s.id == id).unwrap_or_else(|| panic!("no slider {id}"));
        let (g, k) = (at(gone), at(kept));
        let same = |a: &[(u32, f32)], b: &[(u32, f32)]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.0 == y.0 && (x.1 - y.1).abs() < 1e-6);
        let (mg, mk) = (&kit.movements[g], &kit.movements[k]);
        let downs_same = match (mg.down.as_deref(), mk.down.as_deref()) {
            (Some(a), Some(b)) => same(a, b),
            (None, None) => true,
            _ => false,
        };
        assert!(same(&mg.up, &mk.up) && downs_same, "{gone} no longer moves the head as {kept} does");
        kit.meta.sliders[k].value += kit.meta.sliders[g].value;
        kit.meta.sliders.remove(g);
        kit.movements.remove(g);
        for start in [&mut kit.meta.lash, &mut kit.meta.cards].into_iter().flatten() {
            if *start > g {
                *start -= 1;
            }
        }
    }
}

/// Makes a movement that moves the whole head lean the neck: the head above the jaw line keeps its movement, and the skin below it takes
/// the head's mean move times its share of the lean (`head_shape::neck::lean_shares`). A slider that also reshapes the neck below the
/// jaw line loses that part, so only sliders whose movement above the jaw line is one move belong in `LEANING`.
fn lean_neck(pairs: &mut Vec<(u32, f32)>, lean: &[f64], shown: &[bool], vertex_count: usize) {
    let mut full = vec![[0.0f64; 3]; vertex_count];
    for &(i, d) in pairs.iter() {
        full[i as usize / 3][i as usize % 3] = f64::from(d);
    }
    let head: Vec<usize> = (0..vertex_count).filter(|&v| shown[v] && lean[v] >= 1.0).collect();
    let whole = [0, 1, 2].map(|k| head.iter().map(|&v| full[v][k]).sum::<f64>() / head.len().max(1) as f64);
    pairs.clear();
    for (v, d) in full.iter().enumerate() {
        let moved = if lean[v] >= 1.0 { *d } else { whole.map(|w| w * lean[v]) };
        for (k, x) in moved.iter().enumerate() {
            if *x != 0.0 {
                pairs.push((3 * v as u32 + k as u32, *x as f32));
            }
        }
    }
}

/// The head's paint values, as `paint_live.js`'s `fittedOf` makes them: its recipe, its gaze over it, and each control's default where
/// neither gives a value.
fn values_of(root: &Path, name: &str) -> Vec<f64> {
    let recipes = json_at(&root.join("paint/live/recipes.json"));
    let gaze = std::fs::read(root.join("nose/data/eyes/gaze_top23h.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok());
    let own = |id: &str| gaze.as_ref().and_then(|g| g["heads"][name][id].as_f64()).or_else(|| recipes["heads"][name][id].as_f64());
    controls().iter().map(|c| own(&c.id).unwrap_or(c.default)).collect()
}

/// The head's paint values as kjk starts them: its recipe (`values_of`), the colours under the skin where kjk's paint from scratch
/// starts them, with a blue-grey jaw on a man, and the head's own values in `fresh_recipes.json` over them.
fn kjk_values(root: &Path, kit: &Kit, name: &str) -> Vec<f64> {
    let mut values = values_of(root, name);
    let mut zones = head_paint::zones::ColourZones::START;
    if kit.values["sex"][name].as_str() == Some("m") {
        zones.jaw_blue = head_paint::zones::ColourZones::JAW_BLUE_MAN;
    }
    let fresh: Value = serde_json::from_str(FRESH).expect("fresh_recipes.json");
    for (c, v) in controls().iter().zip(values.iter_mut()) {
        if let Some(k) = head_paint::zones::SLIDERS.iter().position(|s| s.id == c.id) {
            *v = zones.values()[k];
        }
        if let Some(x) = fresh["heads"][name][&c.id].as_f64() {
            *v = x;
        }
    }
    values
}

/// Writes to `out` the paint every head of viewer 2 takes in kjk, for viewer 2's live paint (`paint_live.js`): the layers kjk paints,
/// and each head's values after `head_live::paint::fresh`, where they differ from the control's default.
fn write_paint_values(root: &Path, kit: &Kit, out: &Path) {
    let recipes = json_at(&root.join("paint/live/recipes.json"));
    let names: Vec<&String> = recipes["heads"].as_object().expect("the recipes' heads").keys().collect();
    let list = controls();
    let heads: serde_json::Map<String, Value> = names
        .iter()
        .map(|name| {
            let values = head_paint::controls::values_of(&head_live::paint::fresh(&recipe_from(&kjk_values(root, kit, name))));
            let own: serde_json::Map<String, Value> =
                list.iter().zip(values).filter(|(c, v)| *v != c.default).map(|(c, v)| (c.id.clone(), json!(v))).collect();
            ((*name).clone(), Value::Object(own))
        })
        .collect();
    let switches = head_paint::controls::switches_of(&head_live::paint::LAYERS);
    let layers: serde_json::Map<String, Value> = head_paint::controls::GROUPS.iter().zip(switches).map(|(g, on)| (g.id.to_string(), json!(on))).collect();
    let fresh: Value = serde_json::from_str(FRESH).expect("fresh_recipes.json");
    let fitted: Vec<&String> = fresh["heads"].as_object().expect("fresh_recipes.json's heads").keys().collect();
    let file = json!({
        "note": "The paint each head takes in kjk (kjk_head --paint-values): the layers kjk paints, and each head's values where they differ from the control's default. The heads in \"fitted\" have their own values in head_live's fresh_recipes.json, and the others start from their old recipe with kjk's new defaults.",
        "layers": layers,
        "fitted": fitted,
        "heads": heads,
    });
    std::fs::write(out, serde_json::to_string(&file).expect("the paint values")).unwrap_or_else(|e| panic!("{}: {e}", out.display()));
}

/// The skin picture a recipe paints with, counted from 1 (`web::skin_texture_of`).
fn skin_pick(values: &[f64]) -> usize {
    let r = recipe_from(values);
    let chosen = r.skin.texture_choice.round() as usize;
    let count = head_paint::skin::TEXTURES.len();
    if chosen >= 1 { chosen.min(count) } else { head_paint::skin::texture_pick(r.base_tone.melanin, r.wrinkles.age) }
}

/// The move from the head's frame to the KOTOR head model's: the inverse of the model's `toFit`, then the turn of axes, which is its own
/// inverse (`build_rig.TO_OUR`).
struct ToKotor {
    inverse: [[f64; 3]; 3],
    shift: V3,
}

impl ToKotor {
    fn of(root: &Path, kotor: &str) -> ToKotor {
        let fit = json_at(&root.join(format!("viewer2/data/kskin/{kotor}.json")));
        let m: Vec<Vec<f64>> = fit["toFit"].as_array().expect("toFit").iter().map(|r| r.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()).collect();
        let a = [[m[0][0], m[0][1], m[0][2]], [m[1][0], m[1][1], m[1][2]], [m[2][0], m[2][1], m[2][2]]];
        let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1]) - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0]) + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
        let co = |r: usize, c: usize| {
            let (r0, r1, c0, c1) = ((r + 1) % 3, (r + 2) % 3, (c + 1) % 3, (c + 2) % 3);
            a[r0][c0] * a[r1][c1] - a[r0][c1] * a[r1][c0]
        };
        let inverse = [0, 1, 2].map(|r| [0, 1, 2].map(|c| co(c, r) / det));
        ToKotor { inverse, shift: [m[0][3], m[1][3], m[2][3]] }
    }

    fn point(&self, p: V3) -> V3 {
        let q = [0, 1, 2].map(|k| p[k] - self.shift[k]);
        let o = [0, 1, 2].map(|r| (0..3).map(|c| self.inverse[r][c] * q[c]).sum::<f64>());
        [-o[0], o[2], o[1]]
    }

    fn direction(&self, n: V3) -> V3 {
        let o = [0, 1, 2].map(|r| (0..3).map(|c| self.inverse[c][r] * n[c]).sum::<f64>());
        let l = (o[0] * o[0] + o[1] * o[1] + o[2] * o[2]).sqrt().max(1e-12);
        [-o[0] / l, o[2] / l, o[1] / l]
    }
}

fn bytes(common: &Value, field: &str) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD.decode(common[field].as_str().unwrap_or_else(|| panic!("common.json has no {field}"))).expect("base64")
}

/// The texture coordinates of viewer 2's drawn skin (`common.json`): the head's vertices in the viewer's order, then the midpoints of
/// its edges.
fn skin_uv(common: &Value) -> Vec<f32> {
    let n = common["n"].as_u64().expect("common.json's n") as usize;
    let midpoints = bytes(common, "edges").len() / 4;
    let uv: Vec<f32> = bytes(common, "uv").as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c)).collect();
    assert_eq!(uv.len(), 2 * (n + midpoints), "common.json's uv is for another mesh");
    uv
}

/// The icon of each of viewer 2's tabs among the designer's icons (`ui::icons::FACE_PARTS`).
const ICONS: [(&str, &str); 7] = [
    ("mh_brow", "eyebrows"),
    ("mh_chin", "chin"),
    ("mh_eyes", "eyes"),
    ("mh_head", "head"),
    ("mh_mouth", "mouth"),
    ("nose", "nose"),
    (head_live::EAR_TAB, "ears"),
];

/// The kit kjk builds the head from live (`head_live`): the panel's tabs and sliders with the head's values, the sex's base, each
/// slider's movement, the ears' fill, viewer 2's drawn mesh, the eyes, and the move into the KOTOR head model's space.
fn live_kit(
    root: &Path,
    kit: &Kit,
    name: &str,
    (common, viewer_map, layout, paint): (&Value, &[u32], &Layout, Vec<(String, f64)>),
    (eyes, first_eye): (Vec<[f32; 3]>, usize),
    to: &ToKotor,
    lids: LidInputs,
) -> head_live::Kit {
    let js = String::from_utf8(read(&root.join("viewer2/sliders.js"))).expect("sliders.js");
    let features = head_readings::viewer2::features(&js);
    let tab_of = |key: &str| features.iter().find(|f| f.key == key).and_then(|f| f.tab.clone()).unwrap_or(key.to_string());
    let tabs: Vec<head_live::Tab> = (features.iter())
        .filter(|f| f.tab.is_none())
        .map(|f| head_live::Tab {
            key: f.key.clone(),
            title: f.title.clone().unwrap_or(f.key.clone()),
            icon: ICONS.iter().find(|(k, _)| *k == f.key).map_or("head", |(_, i)| i).to_string(),
        })
        .collect();
    let solved = kit.solved(name);
    let words = head_readings::viewer2::slider_words(root, &js, &kit.bases).expect("the sliders' words");
    let sliders: Vec<head_live::Slider> = (words.iter().zip(&solved))
        .map(|(w, v)| head_live::Slider {
            id: w.id.clone().unwrap_or_default(),
            tab: tab_of(&w.feature),
            // A slider of a feature shown under another's tab is named with its feature, as "Cheeks: volume".
            name: match features.iter().find(|f| f.key == w.feature && f.tab.is_some()).and_then(|f| f.title.as_deref()) {
                Some(title) => format!("{title}: {}{}", w.name[..1].to_lowercase(), &w.name[1..]),
                None => w.name.clone(),
            },
            hint: w.hint.clone(),
            unit: w.unit.clone(),
            low: w.low as f32,
            high: w.high as f32,
            value: *v as f32,
        })
        .collect();
    // the lash sliders follow the sliders that move vertices, under the Eyes tab, at the head's fitted values (reading 152)
    let mut sliders = sliders;
    let lash = sliders.len();
    let fitted = json_at(&root.join(LASH_FIT));
    for (k, (slider, hint, low, high, new)) in head_eyes::lash::SLIDERS.iter().enumerate() {
        sliders.push(head_live::Slider {
            id: String::new(),
            tab: LASH_TAB.to_string(),
            name: format!("Lash: {}{}", slider[..1].to_lowercase(), &slider[1..]),
            hint: hint.to_string(),
            unit: String::new(),
            low: *low as f32,
            high: *high as f32,
            value: fitted[name][k].as_f64().unwrap_or(*new) as f32,
        });
    }
    // the lash card sliders follow them, at the head's own lash
    let cards = sliders.len();
    let look = head_eyes::lash::cards::for_head(name, kit.values["sex"][name].as_str() == Some("f"));
    for (k, (slider, hint, low, high, _)) in head_eyes::lash::cards::SLIDERS.iter().enumerate() {
        sliders.push(head_live::Slider {
            id: String::new(),
            tab: LASH_TAB.to_string(),
            name: format!("Lashes: {}{}", slider[..1].to_lowercase(), &slider[1..]),
            hint: hint.to_string(),
            unit: String::new(),
            low: *low as f32,
            high: *high as f32,
            value: look[k] as f32,
        });
    }
    // Each slider's id, which head records store its value by. Two sliders with one id would share a saved value.
    let mut ids = std::collections::BTreeSet::new();
    for slider in sliders.iter_mut().filter(|s| s.id.is_empty()) {
        slider.id = head_live::id_of(&slider.tab, &slider.name);
    }
    for slider in &sliders {
        assert!(ids.insert(slider.id.clone()), "two sliders have the id {}", slider.id);
    }
    let sparse = |m: &[(usize, f64)]| m.iter().map(|&(i, d)| (i as u32, d as f32)).collect::<Vec<_>>();
    let movements: Vec<head_live::Movement> = kit.sliders.iter().map(|s| head_live::Movement { up: sparse(&s.up), down: s.dn.as_deref().map(sparse) }).collect();
    let female = kit.values["sex"][name].as_str() == Some("f");
    let ear_at: HashMap<u32, u32> = kit.ear.iter().enumerate().map(|(i, g)| (*g, i as u32)).collect();
    let edges: Vec<[u32; 2]> = bytes(common, "edges").as_chunks::<4>().0.iter().map(|c| [u32::from(u16::from_le_bytes([c[0], c[1]])), u32::from(u16::from_le_bytes([c[2], c[3]]))]).collect();
    let triangles: Vec<u32> = bytes(common, "tris").as_chunks::<2>().0.iter().map(|c| u32::from(u16::from_le_bytes(*c))).collect();
    let n = common["n"].as_u64().expect("common.json's n") as usize;
    let m = (0..3).map(|r| (0..3).map(|c| [-to.inverse[0][c], to.inverse[2][c], to.inverse[1][c]][r]).collect::<Vec<_>>()).collect::<Vec<_>>();
    let shift: Vec<f64> = (0..3).map(|r| -(0..3).map(|c| m[r][c] * to.shift[c]).sum::<f64>()).collect();
    let to_kotor: Vec<f32> = (0..3).flat_map(|r| [m[r][0], m[r][1], m[r][2], shift[r]]).map(|x| x as f32).collect();
    let inverse_t = |r: usize, c: usize| to.inverse[c][r];
    let normal_to_kotor: Vec<f32> = [[-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]]
        .iter()
        .flat_map(|turn: &[f64; 3]| (0..3).map(move |c| (0..3).map(|k| turn[k] * inverse_t(k, c)).sum::<f64>() as f32))
        .collect();
    head_live::Kit {
        meta: head_live::Meta {
            version: 0,
            head: name.to_string(),
            set: kit.set.clone(),
            tabs,
            sliders,
            paint,
            bones: common["bones"].as_array().expect("common.json's bones").iter().map(|b| b["name"].as_str().expect("a bone's name").to_string()).collect(),
            bone_parents: common["bones"].as_array().expect("common.json's bones").iter().map(|b| b["parent"].as_i64().unwrap_or(-1)).collect(),
            lids: None,
            lash: Some(lash),
            cards: Some(cards),
            lips: None,
        },
        start: kit.starts[usize::from(female)].clone(),
        movements,
        ear_first: kit.ear.iter().map(|g| kit.first[*g as usize]).collect(),
        ear_neighbours: (kit.ear.iter())
            .map(|g| kit.ear_nb[g].iter().map(|nb| ear_at.get(nb).map_or(kit.first[*nb as usize], |i| head_live::Kit::ear_mark(*i))).collect())
            .collect(),
        ear_members: kit.ear.iter().map(|g| kit.ear_members[g].iter().map(|&v| v as u32).collect()).collect(),
        viewer_map: viewer_map[..n].to_vec(),
        edges,
        triangles,
        eye_centres: kit.centres.clone().map(|c| c.into_iter().map(|v| v as u32).collect()),
        eyes,
        first_eye,
        to_kotor: to_kotor.try_into().expect("12 numbers"),
        normal_to_kotor: normal_to_kotor.try_into().expect("9 numbers"),
        own_eyes: [([0.0; 3], 1.0); 2],
        paint_uv: layout.uv.concat(),
        paint_triangles: layout.triangles.concat(),
        paint_to_head: layout.layout_to_mesh.iter().map(|&v| v as u32).collect(),
        head_triangles: layout.mesh_triangles.concat(),
        rig_base: (json_at(&root.join(format!("viewer2/data/heads/{name}.json")))["ours"]["bones"].as_array())
            .expect("the head's bones")
            .iter()
            .flat_map(|b| b["local"].as_array().expect("a bone's place").iter().chain(b["rot"].as_array().expect("a bone's turn")).map(|x| x.as_f64().unwrap_or(0.0) as f32).collect::<Vec<_>>())
            .collect(),
        weight_bones: bytes(common, "skinIndex").into_iter().map(u32::from).collect(),
        weight_shares: bytes(common, "skinWeight").as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c)).collect(),
        face_weights: None,
        lid_frame: lids.frame,
        eye_triangles: lids.eye_triangles,
        eyeball_centres: lids.eyeball_centres,
        eyeball_radii: lids.eyeball_radii,
        skin_uv: Vec::new(),
        eye_uv: Vec::new(),
        eye_normals: Vec::new(),
        seam: Vec::new(),
    }
}

/// What the kit needs to close the upper lids' skin: the head frame, and the eyeballs' triangles, centres and radii.
struct LidInputs {
    frame: Vec<f64>,
    eye_triangles: Vec<u32>,
    eyeball_centres: Vec<f32>,
    eyeball_radii: Vec<f32>,
}

/// The head frame of the readings (`lids_common::Frame::head`): origin between the base head's eyes, x toward its left eye, y up, z
/// forward, in mm with the base head's eyes 63 mm apart. Origin, rows and scale, 13 numbers.
fn head_frame() -> Vec<f64> {
    let data = std::env::var("LIKENESS_DATA").map(PathBuf::from).unwrap_or_else(|_| Path::new(&std::env::var("HOME").expect("HOME")).join(".claude/tools/likeness-fit-data"));
    let e = f64s(&read(&data.join("sliders/input/base_eyes.bin")));
    let (e0, e1) = ([e[0], e[1], e[2]], [e[3], e[4], e[5]]);
    let origin = [0, 1, 2].map(|k| (e0[k] + e1[k]) / 2.0);
    let x = [0, 1, 2].map(|k| e0[k] - e1[k]);
    let apart = (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt();
    let x = x.map(|v| v / apart);
    let y = [-x[1] * x[0], 1.0 - x[1] * x[1], -x[1] * x[2]];
    let ly = (y[0] * y[0] + y[1] * y[1] + y[2] * y[2]).sqrt();
    let y = y.map(|v| v / ly);
    let mut z = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
    if z[2] < 0.0 {
        z = z.map(|v| -v);
    }
    [origin.to_vec(), x.to_vec(), y.to_vec(), z.to_vec(), vec![63.0 / apart]].concat()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut out: Option<PathBuf> = None;
    let (mut name, mut root, mut kotor, mut set, mut paint_values) = (FIRST_HEAD.to_string(), PathBuf::from(ROOT), None, None, None);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--root" => root = PathBuf::from(args.next().expect("--root takes a folder")),
            "--as" => kotor = Some(args.next().expect("--as takes a KOTOR head")),
            "--set" => set = Some(args.next().expect("--set takes a solved set")),
            "--paint-values" => paint_values = Some(PathBuf::from(args.next().expect("--paint-values takes a file"))),
            _ if out.is_none() => out = Some(PathBuf::from(a)),
            _ => name = a,
        }
    }
    if let Some(file) = paint_values {
        write_paint_values(&root, &Kit::load(&root, None), &file);
        return;
    }
    let out = out.unwrap_or_else(|| checkout().join(head_live::FOLDER));
    std::fs::create_dir_all(&out).expect("out dir");
    let (before, version) = (digest(&out), head_live::Meta::read(&out).map_or(0, |m| m.version));
    for stale in ["head.json", "paint_change.png", "paint_high.png", "paint_low.png"] {
        let _ = std::fs::remove_file(out.join(stale));
    }
    let to = ToKotor::of(&root, kotor.as_deref().unwrap_or(&name));

    let kit = Kit::load(&root, set.as_deref());
    let world: Vec<V3> = kit.build(&name).as_chunks::<3>().0.iter().map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]).collect();

    // The skin, on the paint's layout: each layout vertex at its mesh vertex, with its place on the picture.
    let l = root.join("paint/live/layout");
    let triples = |v: Vec<u32>| v.as_chunks::<3>().0.iter().map(|t| [t[0], t[1], t[2]]).collect::<Vec<_>>();
    let layout = Layout {
        uv: f64s(&read(&l.join("uv.f64"))).as_chunks::<2>().0.iter().map(|p| [p[0], p[1]]).collect(),
        triangles: triples(u32s(&read(&l.join("tris.u32")))),
        layout_to_mesh: u32s(&read(&l.join("vmap.u32"))).into_iter().map(|i| i as usize).collect(),
        mesh_triangles: triples(u32s(&read(&l.join("mesh_tris.u32")))),
    };
    let common = json_at(&root.join("viewer2/data/common.json"));
    let viewer_map = u32s(&read(&root.join("viewer2/viewer_map.bin")));
    let skin_uv = skin_uv(&common);
    let skin_vertices = skin_uv.len() / 2;

    // The paint's inputs go into the kit: the head's recipe, the skin and lips pictures it picks, and its hair groups, with its brow
    // fitted to the KOTOR head's own brow when it has one.
    let values = kjk_values(&root, &kit, &name);
    let skins = root.join("paint/skins");
    let own = head_paint::skin::TEXTURES[skin_pick(&values) - 1].0;
    let copy = |from: PathBuf, to: &str| std::fs::copy(&from, out.join(to)).unwrap_or_else(|e| panic!("{}: {e}", from.display()));
    let detail = out.join(head_live::paint::SKIN_DETAIL);
    if detail.exists() {
        std::fs::remove_file(&detail).expect("the old skin detail");
    }
    if values[controls().iter().position(|c| c.id == "skin_texture_detail").expect("the control skin_texture_detail")] != 0.0 {
        copy(skins.join(format!("{own}_detail.png")), head_live::paint::SKIN_DETAIL);
    }
    copy(skins.join(format!("{}_lips.png", if own == "uni" { "ycf" } else { own })), head_live::paint::SKIN_LIPS);
    for (file, to) in [("weights_model", head_live::rig::WEIGHTS), ("regressor", head_live::rig::REGRESSOR), ("lips", head_live::rig::LIPS)] {
        copy(root.join(format!("viewer2/data/calibration/{file}.json")), to);
    }
    let groups = root.join(format!("paint/live/groups/{name}.json"));
    let groups_out = out.join(head_live::paint::HAIR_GROUPS);
    if groups.exists() {
        copy(groups, head_live::paint::HAIR_GROUPS);
    } else if groups_out.exists() {
        std::fs::remove_file(&groups_out).expect("the old hair groups");
    }
    if let Some(brow) = head_live::paint::fitted_brow(&name, &values) {
        let mut groups = std::fs::read_to_string(&groups_out).ok().and_then(|t| HairGroups::from_json(&t)).unwrap_or_default();
        groups.groups.retain(|g| g.kind != GroupKind::Brow);
        groups.groups.push(brow);
        std::fs::write(&groups_out, groups.to_json()).expect("the hair groups");
    }

    // The eyeballs: the fitted ellipsoids, each point reading the paint by its place seen from the front round its eye's 8 eyeball-centre
    // vertices.
    let ellipsoids = head_readings::eyeballs::ellipsoids(&world);
    let rings: Vec<usize> = (0..head_eyes::ball::FRONT_RINGS).step_by(BALL_STEP).chain(head_eyes::ball::FRONT_RINGS..head_eyes::ball::rings()).collect();
    let columns: Vec<usize> = (0..head_eyes::ball::COLUMNS).step_by(BALL_STEP).collect();
    let (mut positions, mut normals_, mut uv, mut triangles) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (e, ellipsoid) in ellipsoids.iter().enumerate() {
        let ring = &kit.centres[e];
        let c = ring.iter().fold([0.0; 3], |s, &v| [0, 1, 2].map(|k| s[k] + world[v][k] / ring.len() as f64));
        let r = 0.0123 * (ring.iter().map(|&v| (0..3).map(|k| (world[v][k] - c[k]).powi(2)).sum::<f64>()).sum::<f64>() / ring.len() as f64).sqrt() / 0.006907;
        let first = positions.len() as u32;
        for &i in &rings {
            for &j in &columns {
                let u = head_eyes::ball::direction(i, j);
                let p = ellipsoid.at(u);
                let (mut x, mut y) = ((p[0] - c[0]) / r, (p[1] - c[1]) / r);
                let q = x.hypot(y);
                if q > 0.999 {
                    (x, y) = (x * 0.999 / q, y * 0.999 / q);
                }
                positions.push(p);
                normals_.push(ellipsoid.normal(u));
                uv.push([x / 4.0 + 0.25 + 0.5 * e as f64, y / 2.0 + 0.5]);
            }
        }
        let cols = columns.len() as u32;
        for a in 0..rings.len() as u32 - 1 {
            for b in 0..cols {
                let (i0, i1) = (first + a * cols + b, first + a * cols + (b + 1) % cols);
                triangles.push([i0, i0 + cols, i1 + cols]);
                triangles.push([i0, i1 + cols, i1]);
            }
        }
    }
    let count = positions.len();
    let eyes_kotor: Vec<[f32; 3]> = positions.iter().map(|p| to.point(*p).map(|x| x as f32)).collect();
    let lids = LidInputs {
        frame: head_frame(),
        eye_triangles: triangles.iter().flatten().copied().collect::<Vec<u32>>(),
        eyeball_centres: ellipsoids.iter().flat_map(|e| to.point(e.centre).map(|x| x as f32)).collect(),
        eyeball_radii: ellipsoids.iter().flat_map(|e| e.radii.map(|x| x as f32)).collect(),
    };
    let eye_uv: Vec<f32> = uv.iter().flatten().map(|x| *x as f32).collect();
    let eye_normals: Vec<f32> = normals_.iter().flat_map(|n| to.direction(*n)).map(|x| x as f32).collect();

    let paint = controls().iter().zip(&values).map(|(c, v)| (c.id.to_string(), *v)).collect();
    let mut kit_out = live_kit(&root, &kit, &name, (&common, &viewer_map, &layout, paint), (eyes_kotor, count / 2), &to, lids);
    drop_twins(&mut kit_out);
    hold_neck(&mut kit_out, &kit.tris, &kotor_ring(&root, kotor.as_deref().unwrap_or(&name)));
    retire_ids(&out, &kit_out.meta);
    (kit_out.meta.version, kit_out.skin_uv, kit_out.eye_uv, kit_out.eye_normals) = (version, skin_uv, eye_uv, eye_normals);
    kit_out.write(&out).expect("the kit");
    let live = head_live::Kit::read(&out).unwrap_or_else(|e| panic!("{e}"));
    live.meshes().unwrap_or_else(|e| panic!("{e}"));

    // the lash's pictures, for the lash bands and their skirts the game builds through the kit
    let built = live.build(&live.meta.values());
    for stale in [head_live::LASH_PICTURE, head_live::SKIRT_PICTURE] {
        let _ = std::fs::remove_file(out.join(stale));
    }
    if built.lash.is_some() && built.skirt.is_some() {
        let (root_colour, tip_colour) = lash_colours(&root, &name);
        strands_picture(root_colour, tip_colour).save(out.join(head_live::LASH_PICTURE)).expect("lash.png");
        skirt_picture(root_colour).save(out.join(head_live::SKIRT_PICTURE)).expect("lashskirt.png");
    }

    // The paint, through the kit, as kjk paints the head when a slider moves.
    let painted = head_live::paint::Painter::new(&live, &out).unwrap_or_else(|e| panic!("{e}")).paint(&live, live.world(&live.meta.values()));
    let size = head_live::paint::SIZE;
    image::RgbaImage::from_raw(size, size, std::sync::Arc::unwrap_or_clone(painted.skin)).expect("the skin's texels").save(out.join("skin.png")).expect("skin.png");
    let n = painted.eye_size;
    image::RgbaImage::from_raw(2 * n, n, std::sync::Arc::unwrap_or_clone(painted.eyes)).expect("the eyeballs' texels").save(out.join("eyes.png")).expect("eyes.png");
    let version = if digest(&out) == before {
        version
    } else {
        let mut meta = live.meta.clone();
        meta.version = version + 1;
        std::fs::write(out.join("kit.json"), serde_json::to_string(&meta).expect("kit.json")).expect("kit.json");
        meta.version
    };
    println!("{name} of set {}: {skin_vertices} skin vertices, {count} eyeball vertices, head data version {version}, written to {}", kit.set, out.display());
}

/// Checks the new kit's slider ids against the head data in `out` before it is replaced (`crates/character_customisation/SLIDERS.md`).
/// A new id that was retired before stops the export: an id is never reused. An id of the old kit that the new kit lacks is retired,
/// added to the folder's list of retired ids, and named, since a slider that was only renamed should have kept it with an `"id"` in
/// its slider file.
fn retire_ids(out: &Path, new: &head_live::Meta) {
    let file = out.join(head_live::RETIRED_IDS);
    let mut retired = head_live::retired_ids(out);
    for slider in &new.sliders {
        assert!(!retired.contains(&slider.id), "the slider {:?} takes the retired id {}: give it a new id", slider.name, slider.id);
    }
    let Ok(old) = head_live::Meta::read(out) else {
        return;
    };
    let kept: std::collections::BTreeSet<&str> = new.sliders.iter().map(|s| s.id.as_str()).collect();
    for slider in old.sliders.iter().filter(|s| !kept.contains(s.id.as_str())) {
        println!("the slider {:?} is gone, and its id {} is retired. If it was only renamed, give it \"id\": \"{}\" in its slider file and export again.", slider.name, slider.id, slider.id);
        retired.insert(slider.id.clone());
    }
    let text: String = retired.iter().map(|id| format!("{id}\n")).collect();
    std::fs::write(&file, text).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
}

/// The root of the checkout this tool was built from.
fn checkout() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(4).expect("the checkout").to_path_buf()
}

/// A digest of the files in `folder`: their names and their bytes.
fn digest(folder: &Path) -> u64 {
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder).map_or(Vec::new(), |d| d.filter_map(|e| e.ok()).map(|e| e.path()).collect());
    files.sort();
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for file in files {
        file.file_name().hash(&mut hasher);
        std::fs::read(&file).unwrap_or_default().hash(&mut hasher);
    }
    hasher.finish()
}

/// The lash's colours at its root and at its tips, linear, as viewer 2's `lashColours` picks them: the darker half of the colours the
/// head's KOTOR hair reads from its picture, darkened to a lash's brightness, or a dark brown when the head has no hair.
fn lash_colours(root: &Path, name: &str) -> ([f64; 3], [f64; 3]) {
    let tint = (|| -> Option<[f64; 3]> {
        let hair = std::fs::read(root.join(format!("viewer2/data/hair/{name}.json"))).ok()?;
        let hair: Value = serde_json::from_slice(&hair).ok()?;
        let part = hair["parts"].as_array()?.iter().find(|p| p["texture"].as_str().is_some())?;
        let picture = image::open(root.join("viewer2/data/tex").join(part["texture"].as_str()?)).ok()?.to_rgb8();
        let picture = image::imageops::resize(&picture, 64, 64, image::imageops::FilterType::Triangle);
        let uv = base64::engine::general_purpose::STANDARD.decode(part["uv"].as_str()?).ok()?;
        let mut got: Vec<[f64; 3]> = uv
            .as_chunks::<8>()
            .0
            .iter()
            .map(|c| {
                let (u, v) = (f32::from_le_bytes([c[0], c[1], c[2], c[3]]), f32::from_le_bytes([c[4], c[5], c[6], c[7]]));
                let (x, y) = ((u * 64.0).floor().clamp(0.0, 63.0) as u32, ((1.0 - v) * 64.0).floor().clamp(0.0, 63.0) as u32);
                picture.get_pixel(x, y).0.map(|c| (f64::from(c) / 255.0).powf(2.2))
            })
            .collect();
        got.sort_by(|a, b| (a[0] + a[1] + a[2]).total_cmp(&(b[0] + b[1] + b[2])));
        let dark = &got[..(got.len() / 2).max(1)];
        Some([0, 1, 2].map(|k| dark.iter().map(|q| q[k]).sum::<f64>() / dark.len() as f64))
    })();
    let base = tint.unwrap_or([0.05, 0.03, 0.02]);
    let lum = 0.2126 * base[0] + 0.7152 * base[1] + 0.0722 * base[2];
    let tip = [0, 1, 2].map(|k| ((0.5 * base[k] + 0.5 * lum) * 0.06 / lum.max(1e-4)).min(0.1) + [0.004, 0.002, 0.0][k]);
    (tip.map(|v| v * 0.6), tip)
}

fn hash(n: f64) -> f64 {
    ((n * 127.1).sin() * 43758.5453).rem_euclid(1.0)
}

/// A linear colour as a texel of a picture, gamma-encoded as the game's pictures are.
fn texel(c: [f64; 3], alpha: f64) -> image::Rgba<u8> {
    let e = |v: f64| (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0).round() as u8;
    image::Rgba([e(c[0]), e(c[1]), e(c[2]), (alpha.clamp(0.0, 1.0) * 255.0).round() as u8])
}

/// The lash's strands as viewer 2's band draws them (`lashMaterial`), on a picture that tiles along the band: three layers of strands,
/// each a little uneven, thinner toward the tip and darker at the root. Its alpha is where the strands are. The game draws the band
/// solid except along its outline, where the camera sees it edge-on and only the strands are left (`odyssey.wgsl`, `lash_body`).
fn strands_picture(root: [f64; 3], tip: [f64; 3]) -> image::RgbaImage {
    let [w, h] = STRANDS_SIZE;
    let smooth = |a: f64, b: f64, x: f64| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    image::RgbaImage::from_fn(w, h, |i, j| {
        let (u, v) = ((f64::from(i) + 0.5) / f64::from(w), 1.0 - (f64::from(j) + 0.5) / f64::from(h));
        let (mut cover, mut tone) = (0.0f64, 0.0);
        // each layer's spacing a whole number of strands per picture, so that the picture tiles
        for (l, per) in [8.0, 11.0, 14.0].into_iter().enumerate() {
            let fl = l as f64;
            let x = u * per * head_live::lash::PICTURE_STRANDS / 8.0 + 0.31 * fl + v * v * (hash(fl + 3.0) - 0.5);
            let id = x.floor().rem_euclid(per);
            let r = hash(id * 1.7 + fl * 13.1);
            let half = (0.45 + (0.22 - 0.45) * v) * (0.7 + 0.6 * r);
            let aa = per / f64::from(w) + 0.02;
            let c = 1.0 - smooth(half - aa, half + aa, (x.rem_euclid(1.0) - 0.5 + (r - 0.5) * 0.3).abs());
            if c > cover {
                (cover, tone) = (c, r);
            }
        }
        let shade = (0.8 + 0.4 * tone) * (0.65 + 0.35 * cover);
        let along = smooth(0.3, 1.0, v);
        let mut t = texel([0, 1, 2].map(|k| (root[k] + (tip[k] - root[k]) * along) * shade), cover);
        t.0[..3].iter_mut().for_each(|c| *c = (f64::from(*c) * STRANDS_SHOWN).round() as u8);
        t
    })
}

/// The skirt's picture: its first texture coordinate is how dark the skirt is there (`head_live::lash::Band::uv`), and the picture
/// gives the root's colour at viewer 2's coverage for it, 0.6 times its square.
fn skirt_picture(root: [f64; 3]) -> image::RgbaImage {
    image::RgbaImage::from_fn(64, 1, |i, _| {
        let f = (f64::from(i) + 0.5) / 64.0;
        texel(root, 0.6 * f * f)
    })
}
