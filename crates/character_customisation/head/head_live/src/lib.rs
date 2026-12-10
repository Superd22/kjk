//! A customized head built live from its slider values, for kjk's character designer (roadmap A3 and B5).
//!
//! The tool `kjk_head` reads viewer 2's set and writes a kit to the game's head data, `data/head` in the checkout (`FOLDER`). The kit
//! holds everything kjk needs to build and paint the head, without viewer 2's files:
//! - `kit.json`: the head data's version, the head, the set, the panel's tabs and each slider's words, range and the head's solved
//!   value (`Meta`);
//! - `kit.bin`: the sex's base, each slider's movement, the ears' fill, viewer 2's drawn mesh with its texture coordinates, the
//!   eyeballs, the eyes' centre vertices and the move into a KOTOR head model's space, as named arrays (`Arrays`);
//! - the paint's inputs and the face rig's calibration, and the head's skin, eyeball and lash pictures at its own values.
//!
//! `Kit::meshes` gives the meshes the game draws, built from the kit at the head's own values.
//!
//! `Kit::build` makes the head as viewer 2's `sliders.js` builds it: the base plus each value times its slider's movement, the ears'
//! outer flaps kept as the base's ears and moved with the skin round them, and the drawn mesh with its edges' midpoints. The eyeballs keep the shape the tool fitted
//! and follow their eye's centre vertices.
//!
//! With the feature `paint`, `paint::Painter` paints the head's skin and eyeballs as viewer 2's live paint does, from the paint's inputs
//! the kit also holds: the paint's layout, the head's recipe, the skin and lips pictures and the head's hair groups. With the feature
//! `rig`, `rig::FaceRig` places the face bones on each new shape and gives its face weights, and `Kit::build_rigged` builds the head
//! with them.

#[cfg(all(feature = "paint", feature = "rig"))]
pub mod bake;
pub mod expressions;
pub mod eyeballs;
pub mod hair_colour;
pub mod lash;
pub mod lids;
pub mod lips;
pub mod mouth;
#[cfg(feature = "rig")]
pub mod makehuman;
pub mod portrait;
pub mod record;
pub mod skin_lids;
pub mod skin_look;
pub mod starting;
#[cfg(feature = "paint")]
pub mod paint;
#[cfg(feature = "rig")]
pub mod rig;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// The head data's folder in a checkout: the kit the game ships.
pub const FOLDER: &str = "data/head";

/// The pictures of the head's meshes, in the kit's folder.
pub const SKIN_PICTURE: &str = "skin.png";
pub const EYES_PICTURE: &str = "eyes.png";
pub const LASH_PICTURE: &str = "lash.png";
pub const SKIRT_PICTURE: &str = "lashskirt.png";

/// The head's hair groups in the kit's folder (`head_paint::hair_groups::HairGroups`).
pub const HAIR_GROUPS: &str = "paint_hair_groups.json";

/// What the character designer asks our head to be: the starting head whose kit it is built from (`Meta::head`, `starting`), one
/// value per slider of the kit, the hair colour, a place in `hair_colour::HAIR_COLOURS`, which a brow that matches the hair follows,
/// and the hair groups with the brow, as the JSON of `HAIR_GROUPS`, and the look of the painted skin, or None for the kit's own.
#[derive(Clone, Debug, PartialEq)]
pub struct Design {
    pub head: String,
    pub sliders: Vec<f32>,
    pub hair_colour: usize,
    pub hair: String,
    pub skin: Option<skin_look::SkinLook>,
}

/// How many rounds of averaging fill an ear flap's move (`sliders.js`'s `earFill`).
const EAR_ROUNDS: usize = 400;

/// The mark of an ear group among an ear group's neighbours: the other numbers are vertices of the head.
const EAR: u32 = 1 << 31;

/// The tab of the sliders that shape the ears (`sliders.js`'s `mh_ears`), whose movements the ears' flaps keep.
pub const EAR_TAB: &str = "mh_ears";

/// A tab of the panel: one or more of viewer 2's features.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tab {
    pub key: String,
    pub title: String,
    /// The name of the tab's icon among the designer's icons (`ui::icons::FACE_PARTS`).
    pub icon: String,
}

/// A slider of the panel, in the order of the kit's movements.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Slider {
    /// The slider's id, such as `chin.width`, which a head record stores its value by (`record`). The player never sees it. It stays
    /// the same when the slider's name changes, and a slider whose meaning changes, for example whose range doubles, takes a new id.
    /// A kit written before ids takes the id `id_of` makes from the tab and the name.
    #[serde(default)]
    pub id: String,
    /// The tab it is shown under (`Tab::key`).
    pub tab: String,
    pub name: String,
    pub hint: String,
    /// The unit of its value, such as "mm", or empty.
    pub unit: String,
    pub low: f32,
    pub high: f32,
    /// The head's own value.
    pub value: f32,
}

/// The kit's words and numbers for the panel (`kit.json`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Meta {
    /// The head data's version. `kjk_head` raises it by one each time an export changes the shipped files, and a saved head keeps the
    /// version it was built with. A kit written before versions read 0.
    #[serde(default)]
    pub version: u32,
    pub head: String,
    pub set: String,
    pub tabs: Vec<Tab>,
    pub sliders: Vec<Slider>,
    /// The head's paint recipe: each paint control's id and value (`head_paint::controls`).
    #[serde(default)]
    pub paint: Vec<(String, f64)>,
    /// The bones the skin hangs from, by name, and each one's parent among them (-1 for none), as viewer 2's `common.json` lists them.
    #[serde(default)]
    pub bones: Vec<String>,
    #[serde(default)]
    pub bone_parents: Vec<i64>,
    /// The place of the first lid slider among `sliders` (`head_eyes::lid::SLIDERS`, which follow it in order), when the kit has lids.
    /// The lid sliders move no vertex: they shape the lid pieces (`lids`).
    #[serde(default)]
    pub lids: Option<usize>,
    /// The place of the first lash slider among `sliders` (`head_eyes::lash::SLIDERS`, which follow it in order), when the kit has a
    /// lash. The lash sliders move no vertex: they shape the lash bands (`lash`).
    #[serde(default)]
    pub lash: Option<usize>,
    /// The place of the first lash card slider among `sliders` (`head_eyes::lash::cards::SLIDERS`, which follow it in order), when the
    /// kit has them. They move no vertex: when the kit has them, the lash is drawn as strips of wisps they shape (`lash::Kit::band`)
    /// in place of the band.
    #[serde(default)]
    pub cards: Option<usize>,
    /// The place of the first lip slider among `sliders` (`lips::SLIDERS`, which follow it in order). Reading the kit adds them
    /// (`lips::add`). They move no vertex: they shape the lip part.
    #[serde(skip)]
    pub lips: Option<usize>,
}

/// The list of retired slider ids in the head data's folder, one per line: the ids of sliders that were removed, or whose meaning
/// changed. A retired id is never given to another slider (`retired_ids`).
pub const RETIRED_IDS: &str = "retired_slider_ids.txt";

/// The retired slider ids in the head data's folder `folder` (`RETIRED_IDS`), none when it has no list.
pub fn retired_ids(folder: &Path) -> std::collections::BTreeSet<String> {
    std::fs::read_to_string(folder.join(RETIRED_IDS))
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect()
}

/// The ids the head record stores the paint's controls by: each control's own id after `record::PAINT`.
#[cfg(feature = "paint")]
pub fn paint_ids() -> Vec<String> {
    head_paint::controls::controls().iter().map(|c| format!("{}{}", record::PAINT, c.id)).collect()
}

/// The id of a slider with no id of its own, from its tab and its name: the tab's key without `mh_`, a dot, and the name in lower
/// case with each run of other characters than letters and digits made one `_`. "Neck: neck circ" under `mh_chin` is
/// `chin.neck_neck_circ`.
pub fn id_of(tab: &str, name: &str) -> String {
    let mut words = String::new();
    for c in name.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            words.push(c);
        } else if !words.ends_with('_') {
            words.push('_');
        }
    }
    format!("{}.{}", tab.strip_prefix("mh_").unwrap_or(tab), words.trim_matches('_'))
}

impl Meta {
    /// The kit's `kit.json` in `folder`.
    pub fn read(folder: &Path) -> Result<Meta, String> {
        let file = folder.join("kit.json");
        let text = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let mut meta: Meta = serde_json::from_slice(&text).map_err(|e| format!("{}: {e}", file.display()))?;
        for slider in meta.sliders.iter_mut().filter(|s| s.id.is_empty()) {
            slider.id = id_of(&slider.tab, &slider.name);
        }
        lips::add(&mut meta, folder);
        Ok(meta)
    }

    /// The head's own values, one per slider.
    pub fn values(&self) -> Vec<f32> {
        self.sliders.iter().map(|s| s.value).collect()
    }
}

/// Named arrays of little-endian numbers in one file: for each, its name's length (u32), its name, its byte count (u64) and its bytes.
#[derive(Default)]
pub struct Arrays(BTreeMap<String, Vec<u8>>);

impl Arrays {
    pub fn put_f32(&mut self, name: &str, values: &[f32]) {
        self.0.insert(name.into(), values.iter().flat_map(|v| v.to_le_bytes()).collect());
    }

    pub fn put_f64(&mut self, name: &str, values: &[f64]) {
        self.0.insert(name.into(), values.iter().flat_map(|v| v.to_le_bytes()).collect());
    }

    pub fn f64s(&self, name: &str) -> Result<Vec<f64>, String> {
        Ok(self.bytes(name)?.as_chunks::<8>().0.iter().map(|c| f64::from_le_bytes(*c)).collect())
    }

    pub fn put_u32(&mut self, name: &str, values: &[u32]) {
        self.0.insert(name.into(), values.iter().flat_map(|v| v.to_le_bytes()).collect());
    }

    pub fn put_u8(&mut self, name: &str, values: &[u8]) {
        self.0.insert(name.into(), values.to_vec());
    }

    pub fn u8s(&self, name: &str) -> Result<Vec<u8>, String> {
        self.bytes(name).map(<[u8]>::to_vec)
    }

    /// Whether there is an array called `name`.
    pub fn has(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    fn bytes(&self, name: &str) -> Result<&[u8], String> {
        self.0.get(name).map(Vec::as_slice).ok_or(format!("the kit has no {name}"))
    }

    pub fn f32s(&self, name: &str) -> Result<Vec<f32>, String> {
        Ok(self.bytes(name)?.as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c)).collect())
    }

    pub fn u32s(&self, name: &str) -> Result<Vec<u32>, String> {
        Ok(self.bytes(name)?.as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c)).collect())
    }

    pub fn write(&self, path: &Path) -> Result<(), String> {
        let mut out = Vec::new();
        for (name, bytes) in &self.0 {
            out.extend((name.len() as u32).to_le_bytes());
            out.extend(name.as_bytes());
            out.extend((bytes.len() as u64).to_le_bytes());
            out.extend(bytes);
        }
        std::fs::write(path, out).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn read(path: &Path) -> Result<Arrays, String> {
        let all = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut arrays = BTreeMap::new();
        let mut at = 0;
        let cut = |at: usize, n: usize| all.get(at..at + n).ok_or(format!("{} ends too soon", path.display()));
        while at < all.len() {
            let n = u32::from_le_bytes(cut(at, 4)?.try_into().expect("4 bytes")) as usize;
            let name = String::from_utf8_lossy(cut(at + 4, n)?).into_owned();
            let size = u64::from_le_bytes(cut(at + 4 + n, 8)?.try_into().expect("8 bytes")) as usize;
            arrays.insert(name, cut(at + 12 + n, size)?.to_vec());
            at += 12 + n + size;
        }
        Ok(Arrays(arrays))
    }
}

/// A slider's movement of the head's vertices at +1, and at -1 when its two sides are not mirror images: (coordinate, by), with the
/// coordinate counted over the vertices' x, y and z.
#[derive(Debug, Clone, Default)]
pub struct Movement {
    pub up: Vec<(u32, f32)>,
    pub down: Option<Vec<(u32, f32)>>,
}

/// One rig of the head, in viewer 2's frame.
pub struct Rigged {
    /// Each bone's place, in the order of the kit's bones.
    pub places: Vec<[f64; 3]>,
    /// The factor KOTOR's clip offsets are scaled by on this head.
    pub key_scale: f64,
    /// The face's weights: a vertex of viewer 2's drawn mesh, its four bones and their weights.
    pub skin: Vec<(usize, [u8; 4], [f32; 4])>,
    /// The lip line opened: a vertex of the drawn mesh and how far it moves up, in metres.
    pub lift: Vec<(usize, f64)>,
    /// The teeth and the tongue.
    pub mouth: mouth::Rigged,
}

/// The head built from a kit's values (`Kit::build`), in the KOTOR head model's space.
pub struct Built {
    /// The head's vertices in viewer 2's frame, in metres, for the paint.
    pub world: Vec<[f64; 3]>,
    pub skin: Vec<[f32; 3]>,
    pub skin_normals: Vec<[f32; 3]>,
    /// The normals the skin's vertices on the lid bones take in place of `skin_normals` when the lids are closed, per eye ("L"
    /// first): each such vertex and its normal (`skin_lids::shut_normals`). A lid partly closed takes them in proportion.
    pub shut_normals: skin_lids::ShutNormals,
    /// Each skin vertex's four bones, by their place in `Meta::bones`, and their weights.
    pub joints: Vec<[u16; 4]>,
    pub weights: Vec<[f32; 4]>,
    pub eyes: Vec<[f32; 3]>,
    /// Each bone's place when the head has a rig, in the order of `Meta::bones`. The eyes' bones sit at the eyeballs' centres, and
    /// the lids' bones at the hinges that close the upper lids' skin (`skin_lids`).
    pub bones: Option<Vec<[f32; 3]>>,
    /// The factor KOTOR's clip offsets are scaled by on this head, 1 without a rig.
    pub key_scale: f32,
    /// The upper lid pieces, when the kit has lids. Their bones sit at their pivots.
    pub lids: Option<lids::Lids>,
    /// The lash bands, when the kit has a lash, with each vertex's four bones and weights: its lid bone's share, and the rest as the
    /// upper lid's edge next to it hangs.
    pub lash: Option<Lashed>,
    /// The strips on the lids' skin above the bands' roots, likewise.
    pub skirt: Option<Lashed>,
    /// The teeth and the tongue, when the head has a rig.
    pub mouth: Option<mouth::Mouth>,
}

/// The lash bands with each vertex's four bones and their weights.
pub type Lashed = (lash::Band, Vec<[u16; 4]>, Vec<[f32; 4]>);

/// A test's own head vertices and the share of each that the head takes, while `KJK_HEAD_POSITIONS` names "<positions>,<shares>":
/// two files of little-endian f32, three per head vertex in viewer 2's frame and one per head vertex.
fn swapped() -> &'static Option<(Vec<[f32; 3]>, Vec<f32>)> {
    static SWAPPED: std::sync::OnceLock<Option<(Vec<[f32; 3]>, Vec<f32>)>> = std::sync::OnceLock::new();
    SWAPPED.get_or_init(|| {
        let named = std::env::var("KJK_HEAD_POSITIONS").ok()?;
        let (positions, shares) = named.split_once(',')?;
        let floats = |path: &str| Some(std::fs::read(path).ok()?.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect::<Vec<f32>>());
        Some((floats(positions)?.as_chunks::<3>().0.to_vec(), floats(shares)?))
    })
}

/// The weights of a midpoint: its two ends' weights, half each, the four largest kept and summing to 1.
fn between(a: ([u16; 4], [f32; 4]), b: ([u16; 4], [f32; 4])) -> ([u16; 4], [f32; 4]) {
    let mut sum: Vec<(u16, f32)> = Vec::new();
    for (bone, w) in a.0.into_iter().zip(a.1).chain(b.0.into_iter().zip(b.1)).filter(|(_, w)| *w > 0.0) {
        match sum.iter_mut().find(|s| s.0 == bone) {
            Some(s) => s.1 += w / 2.0,
            None => sum.push((bone, w / 2.0)),
        }
    }
    sum.sort_by(|x, y| y.1.total_cmp(&x.1));
    sum.truncate(4);
    let total: f32 = sum.iter().map(|s| s.1).sum::<f32>().max(1e-6);
    let mut joints = [0u16; 4];
    let mut shares = [0.0f32; 4];
    for (k, (bone, w)) in sum.into_iter().enumerate() {
        joints[k] = bone;
        shares[k] = w / total;
    }
    (joints, shares)
}

/// Everything kjk needs to build the head from its slider values.
#[derive(Clone)]
pub struct Kit {
    pub meta: Meta,
    /// The sex's base, three numbers per vertex, in metres in viewer 2's frame.
    pub start: Vec<f32>,
    /// Shared by the kits of the starting heads made from this one (`starting`).
    pub movements: std::sync::Arc<Vec<Movement>>,
    /// Per ear group, its first vertex, its neighbours (a vertex of the head, or `EAR` and another ear group) and its vertices.
    pub ear_first: Vec<u32>,
    pub ear_neighbours: Vec<Vec<u32>>,
    pub ear_members: Vec<Vec<u32>>,
    /// Viewer 2's drawn mesh: the head's vertex of each of its vertices, then its edges' ends, whose midpoints follow.
    pub viewer_map: Vec<u32>,
    pub edges: Vec<[u32; 2]>,
    pub triangles: Vec<u32>,
    /// Each eye's centre vertices, "L" then "R".
    pub eye_centres: [Vec<u32>; 2],
    /// The eyeballs at the head's own values, in the KOTOR head model's space, and how many are the first eye's.
    pub eyes: Vec<[f32; 3]>,
    pub first_eye: usize,
    /// The move from viewer 2's frame into the KOTOR head model's space: a point's 3 × 4 matrix, row by row, and a normal's 3 × 3.
    pub to_kotor: [f32; 12],
    pub normal_to_kotor: [f32; 9],
    /// Each eye's centre and radius at the head's own values (`eye`), which `build` moves the eyeballs from. Filled by `read`.
    pub own_eyes: [([f32; 3], f64); 2],
    /// The paint's layout: each layout vertex's place on the picture, the layout's triangles, each layout vertex's head vertex, and the
    /// head's triangles.
    pub paint_uv: Vec<f64>,
    pub paint_triangles: Vec<u32>,
    pub paint_to_head: Vec<u32>,
    pub head_triangles: Vec<u32>,
    /// Each bone's place and turn before the rig's regressor moves it, seven numbers per bone, in KOTOR's axes in viewer 2's frame.
    pub rig_base: Vec<f32>,
    /// The drawn mesh's own weights for its vertices before their midpoints: four bones (255 for none) and four weights per vertex.
    pub weight_bones: Vec<u32>,
    pub weight_shares: Vec<f32>,
    /// The head frame the lid pieces are built in: its origin, its three rows and its scale (mm per metre of viewer 2's frame), or
    /// nothing when the kit has no lids.
    pub lid_frame: Vec<f64>,
    /// The eyeballs' triangles, over `eyes`.
    pub eye_triangles: Vec<u32>,
    /// Each eyeball's centre at the head's own values, in the KOTOR head model's space, "L" then "R".
    pub eyeball_centres: Vec<f32>,
    /// Each eyeball's radii across, up and forward at the head's own values, in viewer 2's units, three numbers per eye.
    pub eyeball_radii: Vec<f32>,
    /// The texture coordinates of the drawn mesh's vertices, midpoints included, and of the eyeballs' vertices, two numbers each.
    pub skin_uv: Vec<f32>,
    pub eye_uv: Vec<f32>,
    /// The eyeballs' normals at the head's own values, in the KOTOR head model's space.
    pub eye_normals: Vec<f32>,
    /// The drawn skin's vertices on the neck's bottom edge, which sits on the body. They keep the kit's own weights whatever the face
    /// rig gives them, so that the edge moves with the body in every pose.
    pub seam: Vec<u32>,
    /// The shares of some face bones that replace the rig's (`face_weights.json`, `FaceWeights`), when the kit's folder has them.
    pub face_weights: Option<FaceWeights>,
}

/// Shares of KOTOR's face bones for drawn vertices before their midpoints, which replace the shares the face rig gives those bones,
/// so that our face moves as KOTOR's heads move under the same bone moves (`game/examples/expression_solve.rs --weights` takes them
/// from KOTOR's own heads). A listed vertex keeps its other bones in proportion, scaled
/// to what the listed bones leave.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FaceWeights {
    pub about: String,
    /// How many drawn vertices the kit has before their midpoints, which the file was solved for.
    pub drawn: usize,
    pub bones: Vec<String>,
    /// Each listed drawn vertex and its share of each of `bones`.
    pub shares: Vec<(u32, Vec<f32>)>,
}

impl FaceWeights {
    pub const FILE: &str = "face_weights.json";

    /// `own` with the shares of `bones` (by their places in `Meta::bones`) set to `shares`: the vertex's other bones keep their
    /// proportions in what is left, and the four largest are kept.
    pub fn apply(own: ([u16; 4], [f32; 4]), bones: &[u16], shares: &[f32]) -> ([u16; 4], [f32; 4]) {
        let listed: f32 = shares.iter().sum::<f32>().min(1.0);
        let others: Vec<(u16, f32)> = (0..4).filter(|&k| own.1[k] > 0.0 && !bones.contains(&own.0[k])).map(|k| (own.0[k], own.1[k])).collect();
        let rest: f32 = others.iter().map(|o| o.1).sum();
        let mut all: Vec<(u16, f32)> = bones.iter().copied().zip(shares.iter().copied()).filter(|b| b.1 > 0.0).collect();
        if rest > 0.0 {
            all.extend(others.iter().map(|&(b, w)| (b, w / rest * (1.0 - listed))));
        }
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        all.truncate(4);
        let total: f32 = all.iter().map(|a| a.1).sum::<f32>().max(1e-6);
        let mut out = ([0u16; 4], [0.0f32; 4]);
        for (k, (b, w)) in all.into_iter().enumerate() {
            out.0[k] = b;
            out.1[k] = w / total;
        }
        out
    }
}

/// A mesh the game draws for the head (`Kit::meshes`), in the KOTOR head model's space. Each vertex hangs from four bones, by their
/// place in `Meta::bones`, with their weights.
#[derive(Clone)]
pub struct HeadMesh {
    pub name: &'static str,
    /// Its picture's file in the kit's folder.
    pub picture: &'static str,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uv: Vec<[f32; 2]>,
    pub triangles: Vec<u32>,
    pub joints: Vec<[u16; 4]>,
    pub weights: Vec<[f32; 4]>,
}

fn triples(v: Vec<f32>) -> Vec<[f32; 3]> {
    v.as_chunks::<3>().0.to_vec()
}

/// Lists of numbers as one list of their starts (the last is the end) and one of their numbers.
fn flatten(lists: &[Vec<u32>]) -> (Vec<u32>, Vec<u32>) {
    let mut starts = vec![0];
    let mut all = Vec::new();
    for list in lists {
        all.extend(list);
        starts.push(all.len() as u32);
    }
    (starts, all)
}

fn unflatten(starts: &[u32], all: &[u32]) -> Vec<Vec<u32>> {
    starts.windows(2).map(|w| all[w[0] as usize..w[1] as usize].to_vec()).collect()
}

impl Kit {
    pub fn write(&self, folder: &Path) -> Result<(), String> {
        std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        let json = serde_json::to_string(&self.meta).map_err(|e| e.to_string())?;
        std::fs::write(folder.join("kit.json"), json).map_err(|e| format!("kit.json: {e}"))?;
        let mut a = Arrays::default();
        a.put_f32("start", &self.start);
        let (mut starts, mut at, mut by, mut downs) = (vec![0u32], Vec::new(), Vec::new(), Vec::new());
        for m in self.movements.iter() {
            for (i, d) in m.up.iter().chain(m.down.iter().flatten()) {
                at.push(*i);
                by.push(*d);
            }
            downs.push(m.down.as_ref().map_or(u32::MAX, |d| d.len() as u32));
            starts.push(at.len() as u32);
        }
        a.put_u32("move_starts", &starts);
        a.put_u32("move_downs", &downs);
        a.put_u32("move_at", &at);
        a.put_f32("move_by", &by);
        a.put_u32("ear_first", &self.ear_first);
        let (s, l) = flatten(&self.ear_neighbours);
        a.put_u32("ear_neighbour_starts", &s);
        a.put_u32("ear_neighbours", &l);
        let (s, l) = flatten(&self.ear_members);
        a.put_u32("ear_member_starts", &s);
        a.put_u32("ear_members", &l);
        a.put_u32("viewer_map", &self.viewer_map);
        a.put_u32("edges", &self.edges.concat());
        a.put_u32("triangles", &self.triangles);
        a.put_u32("eye_centres_l", &self.eye_centres[0]);
        a.put_u32("eye_centres_r", &self.eye_centres[1]);
        a.put_f32("eyes", &self.eyes.concat());
        a.put_u32("first_eye", &[self.first_eye as u32]);
        a.put_f32("to_kotor", &self.to_kotor);
        a.put_f32("normal_to_kotor", &self.normal_to_kotor);
        a.put_f64("paint_uv", &self.paint_uv);
        a.put_u32("paint_triangles", &self.paint_triangles);
        a.put_u32("paint_to_head", &self.paint_to_head);
        a.put_u32("head_triangles", &self.head_triangles);
        a.put_f32("rig_base", &self.rig_base);
        a.put_u32("weight_bones", &self.weight_bones);
        a.put_f32("weight_shares", &self.weight_shares);
        a.put_f64("lid_frame", &self.lid_frame);
        a.put_u32("eye_triangles", &self.eye_triangles);
        a.put_f32("eyeball_centres", &self.eyeball_centres);
        a.put_f32("eyeball_radii", &self.eyeball_radii);
        a.put_f32("skin_uv", &self.skin_uv);
        a.put_f32("eye_uv", &self.eye_uv);
        a.put_f32("eye_normals", &self.eye_normals);
        a.put_u32("seam", &self.seam);
        a.write(&folder.join("kit.bin"))
    }

    pub fn read(folder: &Path) -> Result<Kit, String> {
        let meta = Meta::read(folder)?;
        let a = Arrays::read(&folder.join("kit.bin"))?;
        let (starts, downs, at, by) = (a.u32s("move_starts")?, a.u32s("move_downs")?, a.u32s("move_at")?, a.f32s("move_by")?);
        let movements = (0..downs.len())
            .map(|k| {
                let (from, to) = (starts[k] as usize, starts[k + 1] as usize);
                let pairs: Vec<(u32, f32)> = at[from..to].iter().copied().zip(by[from..to].iter().copied()).collect();
                match downs[k] {
                    u32::MAX => Movement { up: pairs, down: None },
                    n => {
                        let split = pairs.len() - n as usize;
                        Movement { up: pairs[..split].to_vec(), down: Some(pairs[split..].to_vec()) }
                    }
                }
            })
            .collect::<Vec<Movement>>();
        // the lash sliders and the lip sliders, at the end, move no vertex
        let moving = meta.lash.or(meta.lips).unwrap_or(meta.sliders.len());
        if downs.len() != moving {
            return Err(format!("the kit has {} movements for {moving} sliders that move the head", downs.len()));
        }
        let to = |name: &str| -> Result<Vec<f32>, String> { a.f32s(name) };
        let mut kit = Kit {
            meta,
            start: a.f32s("start")?,
            movements: movements.into(),
            ear_first: a.u32s("ear_first")?,
            ear_neighbours: unflatten(&a.u32s("ear_neighbour_starts")?, &a.u32s("ear_neighbours")?),
            ear_members: unflatten(&a.u32s("ear_member_starts")?, &a.u32s("ear_members")?),
            viewer_map: a.u32s("viewer_map")?,
            edges: a.u32s("edges")?.as_chunks::<2>().0.to_vec(),
            triangles: a.u32s("triangles")?,
            eye_centres: [a.u32s("eye_centres_l")?, a.u32s("eye_centres_r")?],
            eyes: triples(a.f32s("eyes")?),
            first_eye: a.u32s("first_eye")?.first().copied().unwrap_or(0) as usize,
            to_kotor: to("to_kotor")?.try_into().map_err(|_| "to_kotor is not 12 numbers")?,
            normal_to_kotor: to("normal_to_kotor")?.try_into().map_err(|_| "normal_to_kotor is not 9 numbers")?,
            own_eyes: [([0.0; 3], 1.0); 2],
            paint_uv: a.f64s("paint_uv")?,
            paint_triangles: a.u32s("paint_triangles")?,
            paint_to_head: a.u32s("paint_to_head")?,
            head_triangles: a.u32s("head_triangles")?,
            rig_base: a.f32s("rig_base")?,
            weight_bones: a.u32s("weight_bones")?,
            weight_shares: a.f32s("weight_shares")?,
            lid_frame: a.f64s("lid_frame").unwrap_or_default(),
            eye_triangles: a.u32s("eye_triangles").unwrap_or_default(),
            eyeball_centres: a.f32s("eyeball_centres").unwrap_or_default(),
            eyeball_radii: a.f32s("eyeball_radii").unwrap_or_default(),
            skin_uv: a.f32s("skin_uv").unwrap_or_default(),
            eye_uv: a.f32s("eye_uv").unwrap_or_default(),
            eye_normals: a.f32s("eye_normals").unwrap_or_default(),
            seam: a.u32s("seam").unwrap_or_default(),
            face_weights: None,
        };
        let weights = folder.join(FaceWeights::FILE);
        if weights.exists() {
            let text = std::fs::read(&weights).map_err(|e| format!("{}: {e}", weights.display()))?;
            let read: FaceWeights = serde_json::from_slice(&text).map_err(|e| format!("{}: {e}", weights.display()))?;
            if read.drawn != kit.viewer_map.len() {
                return Err(format!("{} was solved for {} drawn vertices, the kit has {}", weights.display(), read.drawn, kit.viewer_map.len()));
            }
            kit.face_weights = Some(read);
        }
        let own = kit.world(&kit.meta.values());
        kit.own_eyes = [kit.eye(&own, 0), kit.eye(&own, 1)];
        Ok(kit)
    }

    /// The head's vertices in viewer 2's frame (`sliders.js`'s `build`): the base plus each value times its slider's movement, the -1
    /// movement below 0 where the slider has one. Each ear's flap keeps the base's ear as the Ears tab's sliders shape it, and moves as
    /// the skin round it moves: the other sliders' move of the flap is filled in from their moves round it.
    pub fn world(&self, values: &[f32]) -> Vec<[f64; 3]> {
        let moved = |ears_only: bool| {
            let mut out: Vec<f64> = self.start.iter().map(|x| f64::from(*x)).collect();
            for ((m, &v), s) in self.movements.iter().zip(values).zip(&self.meta.sliders) {
                if v == 0.0 || (ears_only && s.tab != EAR_TAB) {
                    continue;
                }
                let (pairs, by) = match (&m.down, v < 0.0) {
                    (Some(down), true) => (down, -v),
                    _ => (&m.up, v),
                };
                for &(i, d) in pairs {
                    out[i as usize] += f64::from(by) * f64::from(d);
                }
            }
            // The page fills the flaps in float32, from float32 positions.
            out.iter().map(|x| f64::from(*x as f32)).collect::<Vec<f64>>()
        };
        let (out, base) = (moved(false), moved(true));
        let at = |v: u32| [0, 1, 2].map(|k| out[3 * v as usize + k] - base[3 * v as usize + k]);
        let mut ear: Vec<[f64; 3]> = self.ear_first.iter().map(|&v| at(v)).collect();
        for _ in 0..EAR_ROUNDS {
            for g in 0..ear.len() {
                let ns = &self.ear_neighbours[g];
                let mut sum = [0.0; 3];
                for &n in ns {
                    let q = if n & EAR != 0 { ear[(n & !EAR) as usize] } else { at(n) };
                    for k in 0..3 {
                        sum[k] += q[k];
                    }
                }
                ear[g] = sum.map(|x| x / ns.len() as f64);
            }
        }
        let mut world: Vec<[f64; 3]> = out.as_chunks::<3>().0.to_vec();
        for (g, members) in self.ear_members.iter().enumerate() {
            for &v in members {
                world[v as usize] = [0, 1, 2].map(|k| f64::from((base[3 * v as usize + k] + ear[g][k]) as f32));
            }
        }
        if let Some((positions, shares)) = swapped().as_ref().filter(|(p, s)| p.len() == world.len() && s.len() == world.len()) {
            for ((p, to), &share) in world.iter_mut().zip(positions).zip(shares) {
                *p = [0, 1, 2].map(|k| p[k] + f64::from(share) * (f64::from(to[k]) - p[k]));
            }
        }
        world
    }

    pub fn point(&self, p: [f64; 3]) -> [f32; 3] {
        let m = &self.to_kotor;
        [0, 1, 2].map(|r| (0..3).map(|c| f64::from(m[4 * r + c]) * p[c]).sum::<f64>() as f32 + m[4 * r + 3])
    }

    /// Each eye's centre in the KOTOR head model's space and its radius in viewer 2's frame, from its 8 centre vertices: the radius is
    /// the Eyeball size slider's, which scales their ring with the eyeball (6.907 mm from its mean at 12.3 mm).
    pub(crate) fn eye(&self, world: &[[f64; 3]], e: usize) -> ([f32; 3], f64) {
        let ring = &self.eye_centres[e];
        let c = ring.iter().fold([0.0; 3], |s, &v| [0, 1, 2].map(|k| s[k] + world[v as usize][k] / ring.len() as f64));
        let spread = ring.iter().map(|&v| (0..3).map(|k| (world[v as usize][k] - c[k]).powi(2)).sum::<f64>()).sum::<f64>();
        (self.point(c), 0.0123 * (spread / ring.len() as f64).sqrt() / 0.006907)
    }

    /// The head at `values`, one per slider, without a rig: the skin of viewer 2's drawn mesh with its normals and its own weights, and
    /// the eyeballs moved and scaled with their eyes' centre vertices from where the head's own values put them.
    pub fn build(&self, values: &[f32]) -> Built {
        self.with_lids(self.assemble(self.world(values), |_| None), values)
    }

    /// The head at `values` with the face rig of its shape: the bones placed on it, the face's weights and the lip line opened.
    #[cfg(feature = "rig")]
    pub fn build_rigged(&self, values: &[f32], rig: &rig::FaceRig) -> Built {
        self.with_lids(self.assemble(self.world(values), |drawn| rig.rig(drawn)), values)
    }

    /// The head with its lid pieces, and their bones moved to the pieces' pivots.
    fn with_lids(&self, mut built: Built, values: &[f32]) -> Built {
        built.lids = self.lids(&built.world, &built.eyes, values);
        if let Some((band, skirt)) = self.band(&built.world, values) {
            let drawn: BTreeMap<u32, usize> = self.viewer_map.iter().enumerate().rev().map(|(d, v)| (*v, d)).collect();
            let bone = |name: &str| self.meta.bones.iter().position(|b| b == name);
            let lid_bones = [bone("eyellid"), bone("eyerlid")];
            let hang = |band: lash::Band| -> Lashed {
                let (joints, weights) = (0..band.positions.len())
                    .map(|i| {
                        let own = drawn.get(&(band.skin_at[i] as u32)).map_or(([0; 4], [1.0, 0.0, 0.0, 0.0]), |&d| (built.joints[d], built.weights[d]));
                        // the edge's own share of the lid bone is replaced by the band's
                        match lid_bones[usize::from(i >= band.first)] {
                            Some(b) => skin_lids::hung(own, b as u16, band.lid_weights[i]),
                            None => own,
                        }
                    })
                    .unzip();
                (band, joints, weights)
            };
            built.lash = Some(hang(band));
            built.skirt = Some(hang(skirt));
        }
        if let (Some(lids), Some(bones)) = (&built.lids, built.bones.as_mut()) {
            for (name, place) in self.meta.bones.iter().zip(bones.iter_mut()) {
                match name.as_str() {
                    "eyellid" => *place = lids.pivots[0],
                    "eyerlid" => *place = lids.pivots[1],
                    _ => {}
                }
            }
        }
        built
    }

    fn assemble(&self, world: Vec<[f64; 3]>, rig: impl FnOnce(&[[f64; 3]]) -> Option<Rigged>) -> Built {
        let n = self.viewer_map.len();
        let mut fit: Vec<[f64; 3]> = self.viewer_map.iter().map(|&v| world[v as usize]).collect();
        let rigged = rig(&fit);
        let mut base: Vec<([u16; 4], [f32; 4])> = (0..n)
            .map(|v| {
                let mut joints = [0u16; 4];
                let mut shares = [0.0f32; 4];
                for k in 0..4 {
                    let bone = self.weight_bones.get(4 * v + k).copied().unwrap_or(255);
                    if bone != 255 {
                        joints[k] = bone as u16;
                        shares[k] = self.weight_shares[4 * v + k];
                    }
                }
                (joints, shares)
            })
            .collect();
        if let Some(rigged) = &rigged {
            // `KJK_HEAD_NO_LIFT` leaves the lip line as the shape has it, for a test.
            for &(v, d) in rigged.lift.iter().filter(|_| std::env::var_os("KJK_HEAD_NO_LIFT").is_none()) {
                fit[v][1] += d;
            }
            let seam: std::collections::BTreeSet<usize> = self.seam.iter().map(|&d| d as usize).collect();
            for &(v, bones, shares) in rigged.skin.iter().filter(|(v, ..)| !seam.contains(v)) {
                base[v] = (bones.map(u16::from), shares);
            }
            if let Some(face) = &self.face_weights {
                let bones: Vec<u16> = (face.bones.iter()).filter_map(|b| self.meta.bones.iter().position(|m| m == b)).map(|b| b as u16).collect();
                if bones.len() == face.bones.len() {
                    for (v, shares) in &face.shares {
                        base[*v as usize] = FaceWeights::apply(base[*v as usize], &bones, shares);
                    }
                }
            }
        }
        let mut eyes = self.eyes.clone();
        let mut centres = [[0.0; 3]; 2];
        for (e, centre) in centres.iter_mut().enumerate() {
            let ((was, r0), (now, r1)) = (self.own_eyes[e], self.eye(&world, e));
            *centre = now;
            let scale = (r1 / r0.max(1e-9)) as f32;
            let range = if e == 0 { 0..self.first_eye } else { self.first_eye..eyes.len() };
            for p in &mut eyes[range] {
                *p = [0, 1, 2].map(|k| now[k] + (p[k] - was[k]) * scale);
            }
        }
        // the hood rule moves the upper lids' edges back where they stand far in front of the lower lids', as viewer 2 does
        let lids = self.skin_lids(&world);
        if let Some(lids) = &lids {
            let moved: BTreeMap<usize, [f64; 3]> = lids.moved.iter().copied().collect();
            for (d, v) in self.viewer_map.iter().enumerate() {
                if let Some(q) = moved.get(&(*v as usize)) {
                    let was = world[*v as usize];
                    fit[d] = [0, 1, 2].map(|k| q[k] + fit[d][k] - was[k]);
                }
            }
        }
        let mut weighted = base.clone();
        for &[a, b] in &self.edges {
            fit.push([0, 1, 2].map(|k| (fit[a as usize][k] + fit[b as usize][k]) / 2.0));
            weighted.push(between(base[a as usize], base[b as usize]));
        }
        // the upper lids' skin hangs from the lid bones: a midpoint by the mean of its two ends' shares, so that it stays between them
        if let Some(lids) = &lids {
            for (e, name) in ["eyellid", "eyerlid"].into_iter().enumerate() {
                let Some(bone) = self.meta.bones.iter().position(|b| b == name) else { continue };
                let of: BTreeMap<usize, f32> = lids.weights[e].iter().copied().collect();
                let mut share: Vec<f32> = self.viewer_map.iter().map(|v| of.get(&(*v as usize)).copied().unwrap_or(0.0)).collect();
                let between: Vec<f32> = self.edges.iter().map(|&[a, b]| (share[a as usize] + share[b as usize]) / 2.0).collect();
                share.extend(between);
                for (own, &w) in weighted.iter_mut().zip(&share) {
                    *own = skin_lids::hung(*own, bone as u16, w);
                }
            }
        }
        let skin: Vec<[f32; 3]> = fit.iter().map(|p| self.point(*p)).collect();
        let skin_normals = self.normals(&skin, n);
        let joints: Vec<[u16; 4]> = weighted.iter().map(|w| w.0).collect();
        let weights: Vec<[f32; 4]> = weighted.iter().map(|w| w.1).collect();
        let shut_normals = lids.as_ref().map_or([Vec::new(), Vec::new()], |lids| {
            let bone = |name: &str| self.meta.bones.iter().position(|b| b == name).map(|b| b as u16);
            skin_lids::shut_normals(lids, &skin, (&joints, &weights), [bone("eyellid"), bone("eyerlid")], |closed| self.normals(closed, n))
        });
        let bones = rigged.as_ref().map(|rigged| {
            (rigged.places.iter().zip(&self.meta.bones))
                .map(|(p, name)| match (name.as_str(), &lids) {
                    ("eyela", _) => centres[0],
                    ("eyera", _) => centres[1],
                    ("eyellid", Some(lids)) => lids.pivots[0],
                    ("eyerlid", Some(lids)) => lids.pivots[1],
                    _ => self.point(*p),
                })
                .collect()
        });
        let mouth = rigged.as_ref().and_then(|rigged| {
            let bone = |name: &str| self.meta.bones.iter().position(|b| b == name).map(|b| b as u16);
            mouth::mouth(&rigged.mouth, |p| self.point(p), |n| self.normal(n), bone)
        });
        Built {
            world,
            skin,
            skin_normals,
            shut_normals,
            joints,
            weights,
            eyes,
            bones,
            key_scale: rigged.map_or(1.0, |r| r.key_scale as f32),
            lids: None,
            lash: None,
            skirt: None,
            mouth,
        }
    }

    /// The skin's normals: the sum of the faces round every vertex that is the same head vertex, or the midpoint of the same two, so that
    /// a seam of the drawn mesh does not show.
    fn normals(&self, skin: &[[f32; 3]], n: usize) -> Vec<[f32; 3]> {
        let mut ids: BTreeMap<(u32, u32), usize> = BTreeMap::new();
        let mut group = Vec::with_capacity(skin.len());
        for i in 0..skin.len() {
            let key = if i < n {
                (self.viewer_map[i], u32::MAX)
            } else {
                let [a, b] = self.edges[i - n].map(|v| self.viewer_map[v as usize]);
                (a.min(b), a.max(b))
            };
            let next = ids.len();
            group.push(*ids.entry(key).or_insert(next));
        }
        let mut sum = vec![[0.0f32; 3]; ids.len()];
        for t in self.triangles.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| skin[i as usize]);
            let (e, f) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            let normal = [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]];
            for &i in t {
                for k in 0..3 {
                    sum[group[i as usize]][k] += normal[k];
                }
            }
        }
        group
            .iter()
            .map(|&g| {
                let s = sum[g];
                let l = (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt().max(1e-12);
                s.map(|x| x / l)
            })
            .collect()
    }

    /// The meshes the game draws at the head's own values, built without a rig: the skin, the eyeballs, and the lash bands and their
    /// skirts when the kit has a lash. The eyeballs hang from the eyes' bones, `eyela` and `eyera`. A head built with a rig also has
    /// its teeth and tongue (`meshes_of`).
    pub fn meshes(&self) -> Result<Vec<HeadMesh>, String> {
        self.meshes_of(self.build(&self.meta.values()))
    }

    /// The meshes the game draws for the head `built`, as `meshes` makes them: a head built from a record, kept in a bake
    /// (`bake::Bake`).
    pub fn meshes_of(&self, built: Built) -> Result<Vec<HeadMesh>, String> {
        let pairs = |v: &[f32]| v.as_chunks::<2>().0.to_vec();
        if self.skin_uv.len() != 2 * built.skin.len() || self.eye_uv.len() != 2 * built.eyes.len() || self.eye_normals.len() != 3 * built.eyes.len() {
            return Err("the kit has no texture coordinates for its meshes: export it again with kjk_head".into());
        }
        let bone = |name: &str| self.meta.bones.iter().position(|b| b == name).map(|b| b as u16).ok_or(format!("the kit has no bone {name}"));
        let eye_bones = [bone("eyela")?, bone("eyera")?];
        let mut meshes = vec![
            HeadMesh {
                name: "skin",
                picture: SKIN_PICTURE,
                positions: built.skin,
                normals: built.skin_normals,
                uv: pairs(&self.skin_uv),
                triangles: self.triangles.clone(),
                joints: built.joints,
                weights: built.weights,
            },
            HeadMesh {
                name: "eyeballs",
                picture: EYES_PICTURE,
                joints: (0..built.eyes.len()).map(|i| [eye_bones[usize::from(i >= self.first_eye)], 0, 0, 0]).collect(),
                weights: vec![[1.0, 0.0, 0.0, 0.0]; built.eyes.len()],
                positions: built.eyes,
                normals: triples(self.eye_normals.clone()),
                uv: pairs(&self.eye_uv),
                triangles: self.eye_triangles.clone(),
            },
        ];
        for (name, picture, lashed) in [("lash", LASH_PICTURE, built.lash), ("lash_skirt", SKIRT_PICTURE, built.skirt)] {
            if let Some((band, joints, weights)) = lashed {
                meshes.push(HeadMesh { name, picture, positions: band.positions, normals: band.normals, uv: band.uv, triangles: band.triangles, joints, weights });
            }
        }
        if let Some(mouth) = built.mouth {
            let parts = [("teeth", mouth::TEETH_PICTURE, Some(mouth.teeth)), ("tongue", mouth::TONGUE_PICTURE, mouth.tongue)];
            for (name, picture, part) in parts {
                if let Some(p) = part {
                    meshes.push(HeadMesh { name, picture, positions: p.positions, normals: p.normals, uv: p.uv, triangles: p.triangles, joints: p.joints, weights: p.weights });
                }
            }
        }
        Ok(meshes)
    }

    /// The marked neighbour `group` of an ear group, for `ear_neighbours`.
    pub fn ear_mark(group: u32) -> u32 {
        group | EAR
    }

    /// Turns a normal of viewer 2's frame into the KOTOR head model's space.
    pub fn normal(&self, n: [f64; 3]) -> [f32; 3] {
        let m = &self.normal_to_kotor;
        let o = [0, 1, 2].map(|r| (0..3).map(|c| f64::from(m[3 * r + c]) * n[c]).sum::<f64>());
        let l = (o[0] * o[0] + o[1] * o[1] + o[2] * o[2]).sqrt().max(1e-12);
        o.map(|x| (x / l) as f32)
    }
}
