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
        Ok(Painter { gpu, painter, balls, values, prepared: false })
    }

    /// Sets the paint control `id` to `value` for the next paint. It returns false when no control has that id.
    pub fn set_control(&mut self, id: &str, value: f64) -> bool {
        let Some(k) = controls().iter().position(|c| c.id == id) else { return false };
        self.values[k] = value;
        true
    }

    /// The skin and the eyeballs of the head whose vertices, in viewer 2's frame, are `world` (`Kit::world`).
    pub fn paint(&mut self, world: Vec<[f64; 3]>) -> Painted {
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
        Painted { skin, eyes, eye_size: self.balls.size() }
    }
}
