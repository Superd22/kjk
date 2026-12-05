//! The head's skin and eyeballs painted from its kit for kjk. The skin's paint starts again from scratch, in the order of the plan
//! `docs/research/2026-11-30-skin-look-in-kjk-plan.md`, and only its finished steps are painted (`fresh`). Today these are the base tone,
//! the skin picture's detail, the colours under the skin and the lips. The eyeballs are painted as viewer 2's live paint paints them
//! (`paint_live.js`), from the head's recipe, with the lid edges read from the eye curve's rim.
//!
//! The light from maps stays off because kjk does not read the maps yet. While they are on, each layer paints less of its own light into
//! the colour and leaves the rest to the maps, so kjk would draw the head without that light.
//!
//! The painter has a GPU device of its own (`head_paint_gpu::gpu::Gpu`). Each paint blocks until its pictures are read back, so a
//! caller that must not wait, such as kjk's frame, runs it on a thread of its own.

use crate::Kit;
use head_paint::controls::{Control, controls, recipe_from};
use head_paint::live::Layout;
use head_paint::paint::{Layers, Recipe};
use head_paint::skin::SkinColour;
use head_paint::zones::ColourZones;
use head_paint_gpu::eyeball::EyeballPainter;
use head_paint_gpu::gpu::Gpu;
use head_paint_gpu::layers::LayerInput;
use head_paint_gpu::layers::skin::zone_points;
use head_paint_gpu::painter::GpuPainter;
use std::path::Path;

/// The skin's picture, square, in texels (`paint_live.js`'s FULL).
pub const SIZE: u32 = 2048;

/// The kit's pictures of the skin's detail and of the lips, and its hair groups, in the kit's folder.
pub const SKIN_DETAIL: &str = "paint_skin_detail.png";
pub const SKIN_LIPS: &str = "paint_skin_lips.png";
pub const HAIR_GROUPS: &str = "paint_hair_groups.json";

/// The pictures of one paint, as RGBA bytes with rows from the top.
pub struct Painted {
    /// `SIZE` texels square.
    pub skin: Vec<u8>,
    /// `eye_size` texels high and twice as wide, one eye in each half.
    pub eyes: Vec<u8>,
    pub eye_size: u32,
    /// The skin's shading zones (`zone_map`), `ZONE_SIZE` texels square.
    pub zones: Vec<u8>,
    /// Where the skin is thin enough to let light through (`thin_map`), `ZONE_SIZE` texels square.
    pub thin: Vec<u8>,
}

/// The zone map's picture, square, in texels. The zones are a few centimetres wide, so a small picture holds them.
pub const ZONE_SIZE: u32 = 256;

/// How many texels the zone map grows past the layout's patches, so that a sample at a patch's edge does not read the empty background.
const ZONE_GROWTH: usize = 4;

fn gauss(d: f64, sigma: f64) -> f64 {
    (-d * d / (2.0 * sigma * sigma)).exp()
}

fn smooth_step(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn distance_to_segment(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let ab = sub(b, a);
    let t = (dot(sub(p, a), ab) / dot(ab, ab).max(1e-9)).clamp(0.0, 1.0);
    let d = sub(p, [a[0] + t * ab[0], a[1] + t * ab[1], a[2] + t * ab[2]]);
    dot(d, d).sqrt()
}

/// The shading zones at a point of the head in millimetres, from the skin layer's zone points (`zone_points`): the red of the cheeks, the
/// nose and the ears, the sockets round the eyes, the lips, and the jaw and the skin under it. They are placed as the skin layer places
/// its colour zones.
fn zones_at(p: [f64; 3], points: &[[f64; 3]]) -> [f64; 4] {
    let cheeks = gauss(dot(sub(p, points[0]), sub(p, points[0])).sqrt(), 13.0).max(gauss(dot(sub(p, points[1]), sub(p, points[1])).sqrt(), 13.0));
    let ears = gauss(dot(sub(p, points[2]), sub(p, points[2])).sqrt(), 14.0).max(gauss(dot(sub(p, points[3]), sub(p, points[3])).sqrt(), 14.0));
    let nose = gauss(distance_to_segment(p, points[6], points[7]), 6.0).max(gauss(dot(sub(p, points[7]), sub(p, points[7])).sqrt(), 9.0));
    let red = cheeks.max(ears).max(nose);
    let eye = distance_to_segment(p, points[10], points[11]).min(distance_to_segment(p, points[12], points[13]));
    let sockets = smooth_step(0.0, 4.0, eye) * gauss((eye - 4.0).max(0.0), 8.0);
    // The lips lie inside an ellipse through the mouth's corners, 7 mm high above and below the mouth line.
    let up = points[16];
    let corners = sub(points[9], points[8]);
    let half = (0.5 * dot(corners, corners).sqrt()).max(1.0);
    let centre = [0.5 * (points[8][0] + points[9][0]), 0.5 * (points[8][1] + points[9][1]), 0.5 * (points[8][2] + points[9][2])];
    let r = sub(p, centre);
    let x = dot(r, corners) / (2.0 * half * half);
    let y = dot(r, up);
    let lips = 1.0 - smooth_step(0.85, 1.1, (x * x + (y / 7.0) * (y / 7.0)).sqrt());
    // The jaw starts 18 mm below the mouth line and is whole from 35 mm below it.
    let jaw = 1.0 - smooth_step(-35.0, -18.0, y);
    [red, sockets, lips, jaw]
}

/// The skin's shading zones painted into the paint's layout, as RGBA bytes with rows from the top: red for the cheeks, the nose and the
/// ears, green for the sockets round the eyes, blue for the lips and alpha for the jaw. kjk's head shader reads it to give each zone its
/// own shadow colour. The layout keeps each part of the face in the same place on every head, so the map is made once, from the first
/// head painted. It is empty on a mesh without the landmarks.
fn zone_map(kit: &Kit, head: &head_paint_gpu::head::PreparedHead, points: Option<Vec<[f64; 3]>>) -> Vec<u8> {
    let Some(points) = points else {
        return vec![0u8; 4 * (ZONE_SIZE * ZONE_SIZE) as usize];
    };
    let mm = |v: u32| head.positions[kit.paint_to_head[v as usize] as usize].map(|x| 1000.0 * x);
    layout_map(kit, |t, w| {
        let p = t.map(mm);
        zones_at([0, 1, 2].map(|k| w[0] * p[0][k] + w[1] * p[1][k] + w[2] * p[2][k]), &points)
    })
}

/// The ear's vertices: where the Ears tab's "Position (down / up)" sliders move the skin up or down by at least 98% of their farthest,
/// the flap and the bowl. MakeHuman's targets for those sliders move the whole ear by one length.
fn ear_piece(kit: &Kit) -> Vec<bool> {
    let mut piece = vec![false; kit.start.len() / 3];
    for (m, s) in kit.movements.iter().zip(&kit.meta.sliders) {
        if s.tab != crate::EAR_TAB || !s.name.starts_with("Position (down / up)") {
            continue;
        }
        let up = |&(i, _): &&(u32, f32)| i % 3 == 1;
        let most = m.up.iter().filter(up).map(|(_, d)| d.abs()).fold(0.0f32, f32::max);
        for (i, d) in m.up.iter().filter(up) {
            if d.abs() >= 0.98 * most {
                piece[*i as usize / 3] = true;
            }
        }
    }
    piece
}

/// How far from an ear's root, in metres, its skin is thin at full: the rim of the flap is thin, the bowl near the root thicker.
const THIN_FROM_ROOT: f64 = 0.012;

/// Where the skin is thin, painted into the paint's layout as RGBA bytes with rows from the top. Red is 0 off the ears (`ear_piece`)
/// and at an ear's root, its vertices next to the head's skin. It rises with the distance from the root, to 1 at `THIN_FROM_ROOT`. kjk's
/// head shader reads it to let light scatter farther in the ears and shine through them from behind.
fn thin_map(kit: &Kit) -> Vec<u8> {
    let ear = ear_piece(kit);
    let mut root = vec![false; ear.len()];
    for t in kit.head_triangles.as_chunks::<3>().0 {
        if t.iter().any(|&v| !ear[v as usize]) {
            for &v in t.iter().filter(|&&v| ear[v as usize]) {
                root[v as usize] = true;
            }
        }
    }
    let at = |v: usize| [0, 1, 2].map(|k| f64::from(kit.start[3 * v + k]));
    let roots: Vec<[f64; 3]> = (0..ear.len()).filter(|&v| root[v]).map(at).collect();
    let thin: Vec<f64> = (0..ear.len())
        .map(|v| {
            if !ear[v] || root[v] {
                return 0.0;
            }
            let p = at(v);
            let gap = roots.iter().map(|q| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()).fold(f64::MAX, f64::min);
            (gap / THIN_FROM_ROOT).min(1.0)
        })
        .collect();
    layout_map(kit, |t, w| {
        let at = t.map(|v| thin[kit.paint_to_head[v as usize] as usize]);
        [w[0] * at[0] + w[1] * at[1] + w[2] * at[2], 0.0, 0.0, 0.0]
    })
}

/// A `ZONE_SIZE` picture of the paint's layout, as RGBA bytes with rows from the top: each texel inside a layout triangle `t` takes
/// `value(t, w)`, `w` being the texel's weights on the triangle's corners, and the patches then grow `ZONE_GROWTH` texels past their edges.
fn layout_map(kit: &Kit, value: impl Fn([u32; 3], [f64; 3]) -> [f64; 4]) -> Vec<u8> {
    let n = ZONE_SIZE as usize;
    let mut texels = vec![0u8; 4 * n * n];
    let mut covered = vec![false; n * n];
    let uv = kit.paint_uv.as_chunks::<2>().0;
    for t in kit.paint_triangles.as_chunks::<3>().0 {
        let at = t.map(|v| [uv[v as usize][0] * n as f64, (1.0 - uv[v as usize][1]) * n as f64]);
        let area = (at[1][0] - at[0][0]) * (at[2][1] - at[0][1]) - (at[2][0] - at[0][0]) * (at[1][1] - at[0][1]);
        if area.abs() < 1e-12 {
            continue;
        }
        let low = |k: usize| (at[0][k].min(at[1][k]).min(at[2][k]).floor().max(0.0)) as usize;
        let high = |k: usize| (at[0][k].max(at[1][k]).max(at[2][k]).ceil().min(n as f64 - 1.0)) as usize;
        for row in low(1)..=high(1) {
            for column in low(0)..=high(0) {
                let (x, y) = (column as f64 + 0.5, row as f64 + 0.5);
                let w1 = ((x - at[0][0]) * (at[2][1] - at[0][1]) - (at[2][0] - at[0][0]) * (y - at[0][1])) / area;
                let w2 = ((at[1][0] - at[0][0]) * (y - at[0][1]) - (x - at[0][0]) * (at[1][1] - at[0][1])) / area;
                let w0 = 1.0 - w1 - w2;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let values = value(*t, [w0, w1, w2]);
                let at = row * n + column;
                texels[4 * at..4 * at + 4].copy_from_slice(&values.map(|z| (z.clamp(0.0, 1.0) * 255.0).round() as u8));
                covered[at] = true;
            }
        }
    }
    for _ in 0..ZONE_GROWTH {
        let before = covered.clone();
        for at in 0..n * n {
            if before[at] {
                continue;
            }
            let (row, column) = (at / n, at % n);
            let neighbour = [(0, 1), (2, 1), (1, 0), (1, 2)]
                .into_iter()
                .filter_map(|(dr, dc)| Some((row + dr).checked_sub(1)? * n + (column + dc).checked_sub(1)?))
                .find(|&k| k < n * n && before[k]);
            if let Some(k) = neighbour {
                texels.copy_within(4 * k..4 * k + 4, 4 * at);
                covered[at] = true;
            }
        }
    }
    texels
}

/// The layers of the paint from scratch. The base tone holds the tone, the skin picture's detail and the colours under the skin. The lips
/// start from the skin picture's own painted lips (`head_paint::lips`, "Texture lips").
pub const LAYERS: Layers =
    Layers { base_tone: true, shading: false, sheen: false, wrinkles: false, pores: false, eyes: false, lips: true, brows: false, facial_hair: false, maps: false };

/// The value a control takes when the kit gives none: the colours under the skin start at `ColourZones::START`, and every other control
/// at its default.
fn start(c: &Control) -> f64 {
    let zones = ColourZones::START.values();
    head_paint::zones::SLIDERS.iter().position(|s| s.id == c.id).map_or(c.default, |k| zones[k])
}

/// The share of its recipe's skin picture detail the paint from scratch keeps. At the whole of it, without the old paint's light and
/// grain over it, the detail read as dirt on the forehead and the skull of every head in kjk.
const DETAIL_KEPT: f64 = 0.5;

/// The paint from scratch of a head whose recipe is `own`: its base tone, its eyeballs and its colours under the skin, half of the skin
/// picture's detail its recipe sets, and none of the old paint's light, colour zones or grain.
pub fn fresh(own: &Recipe) -> Recipe {
    let s = &own.skin;
    let skin = SkinColour { texture_detail: DETAIL_KEPT * s.texture_detail, texture_detail_colour: s.texture_detail_colour, texture_choice: s.texture_choice, ..SkinColour::NONE };
    Recipe { skin, ..*own }
}

pub struct Painter {
    gpu: Gpu,
    painter: GpuPainter,
    balls: EyeballPainter,
    /// One value per paint control, in `controls`' order.
    values: Vec<f64>,
    prepared: bool,
    /// The zone map (`zone_map`), made at the first paint.
    zones: Option<Vec<u8>>,
    /// The thin skin's map (`thin_map`), made at the first paint.
    thin: Option<Vec<u8>>,
}

fn rgba(path: &Path) -> Result<(Vec<u8>, u32), String> {
    let picture = image::open(path).map_err(|e| format!("{}: {e}", path.display()))?.to_rgba8();
    let size = picture.width();
    Ok((picture.into_raw(), size))
}

impl Painter {
    /// A painter for the kit in `folder`, with its paint's layout, recipe, pictures and hair groups.
    pub fn new(kit: &Kit, folder: &Path) -> Result<Painter, String> {
        let gpu = Gpu::blocking()?;
        let layout = Layout {
            uv: kit.paint_uv.as_chunks::<2>().0.to_vec(),
            triangles: kit.paint_triangles.as_chunks::<3>().0.to_vec(),
            layout_to_mesh: kit.paint_to_head.iter().map(|&v| v as usize).collect(),
            mesh_triangles: kit.head_triangles.as_chunks::<3>().0.to_vec(),
        };
        let mut painter = GpuPainter::new(gpu.clone(), layout);
        painter.set_eye_edge(head_paint::eyes::LidEdge::Rim);
        if let Some(groups) = std::fs::read_to_string(folder.join(HAIR_GROUPS))
            .ok()
            .and_then(|t| head_paint::hair_groups::HairGroups::from_json(&t))
        {
            *painter.hair_groups_mut() = groups;
        }
        if folder.join(SKIN_DETAIL).exists() {
            let (detail, n) = rgba(&folder.join(SKIN_DETAIL))?;
            painter.set_skin_texture(&detail, n);
        }
        let (lips, n) = rgba(&folder.join(SKIN_LIPS))?;
        painter.set_lips_texture(&lips, n);
        let own = |id: &str| kit.meta.paint.iter().find(|(k, _)| k == id).map(|(_, v)| *v);
        let values = controls().iter().map(|c| own(&c.id).unwrap_or_else(|| start(c))).collect();
        let balls = EyeballPainter::new(&gpu);
        Ok(Painter { gpu, painter, balls, values, prepared: false, zones: None, thin: None })
    }

    /// Sets the paint control `id` to `value` for the next paint. It returns false when no control has that id.
    pub fn set_control(&mut self, id: &str, value: f64) -> bool {
        let Some(k) = controls().iter().position(|c| c.id == id) else { return false };
        self.values[k] = value;
        true
    }

    /// The head's hair groups are `groups` from the next paint on, in place of the kit's.
    pub fn set_hair_groups(&mut self, groups: head_paint::hair_groups::HairGroups) {
        *self.painter.hair_groups_mut() = groups;
    }

    /// The skin and the eyeballs of the head whose vertices, in viewer 2's frame, are `world` (`Kit::world`).
    pub fn paint(&mut self, kit: &Kit, world: Vec<[f64; 3]>) -> Painted {
        let recipe = fresh(&recipe_from(&self.values));
        self.painter.set_head(world.clone());
        if !self.prepared {
            pollster::block_on(self.painter.prepare(SIZE));
            self.prepared = true;
        }
        self.painter.paint(SIZE, &recipe, &LAYERS);
        let skin = pollster::block_on(self.painter.read_rgba(SIZE));
        let centres = head_paint::eyeball::iris_centres_on(&world, &recipe.eyes.ball, self.painter.eye_edge());
        self.balls.paint(&self.gpu, &recipe.eyes.ball, centres, head_paint::eyes::eyeball_radii(&world));
        let eyes = pollster::block_on(self.balls.read_rgba(&self.gpu));
        let painter = &self.painter;
        let zones = self.zones.get_or_insert_with(|| {
            let head = painter.head().expect("the head was set");
            let input = LayerInput { recipe: &recipe, layers: &LAYERS, head, new_head: true, hair_edit: None, hair_groups: &Default::default() };
            zone_map(kit, head, zone_points(&input))
        });
        let zones = zones.clone();
        let thin = self.thin.get_or_insert_with(|| thin_map(kit)).clone();
        Painted { skin, eyes, eye_size: self.balls.size(), zones, thin }
    }
}
