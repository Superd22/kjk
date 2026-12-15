//! A texture's glow map (`<texture>_e`), height map (`<texture>_h`) and
//! paint coat (where its `<texture>_rm` map's alpha is under 1). Any
//! texture pack can ship them in the game's override folder, next to the
//! texture they belong to. They are drawn under Enhanced lighting only.
//!
//! A material whose texture has none of them is drawn as it always was,
//! and binds nothing more (`material::MapsBound`).
//!
//! How strong each one is comes from `MaterialLook`, in four layers: its
//! defaults, under the area's look file (`look_file`), under what the
//! texture's own companion maps' TXI set, under the area look file's table
//! for that one texture (`AreaMaps::look_of`).
use std::collections::{BTreeMap, HashMap};
use asset_odyssey::texture::{Encoding, TextureIr};
use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;
/// What a material with maps reads besides `OdysseyParams`
/// (`odyssey.wesl`'s `MapParams`).
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub struct MapParams {
    /// x: how bright the glow map is, 0 without one. y: the height map's
    /// relief in metres, from its deepest to its highest parts. z, w: unused.
    pub glow: Vec4,
    /// x: how deep, in metres, the black of the height map lies under the
    /// surface, 0 without a height map. y: how dark its raised parts make
    /// the parts under them, away from the main light. z, w: the distances
    /// in metres where the effect starts to fade and where it is gone.
    pub parallax: Vec4,
    /// The light the height map takes away: x how much its recesses and
    /// corners darken, y how dark the shadows its raised parts cast from the
    /// nearest lamps are, z how far in metres the darkening reaches, w how
    /// much of it dims the highlights and reflections.
    pub height_light: Vec4,
    /// The paint where the `_rm` map's alpha is under 1 (its share is 1 minus
    /// the alpha): x the clear coat's strength, y its roughness, z what is
    /// added to the roughness of the paint under it, w how bright the
    /// lights' highlights on the coat are. All 0 without a coat.
    pub paint: Vec4,
    /// What `prepare_height_aux` found: x the least depth in the height map,
    /// y the most (both as shares of `parallax.x`), z how many mips smaller
    /// the prepared map is than the height map. w is unused. The shader knows
    /// a prepared map is bound from `HAS_PACKED_HEIGHT`.
    pub height_bounds: Vec4,
}
/// A material's maps (`OdysseyMaterial::maps`).
#[derive(Clone, Debug, Default)]
pub struct MaterialMaps {
    pub params: MapParams,
    pub emissive: Option<Handle<Image>>,
    pub height: Option<Handle<Image>>,
    /// The height map's prepared companion (`prepare_height_aux`).
    pub height_aux: Option<Handle<Image>>,
    /// Its `_rm` map has texels with an alpha under 1, which carry the
    /// paint coat.
    pub coat: bool,
}
/// How the maps are drawn. Each value is a key of the area's look file at
/// its top level, with the same name (`KEYS`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaterialLook {
    /// How bright a glow map is: its colour times this is added to the lit
    /// surface.
    pub emissive_strength: f32,
    /// How deep, in metres, the black of a height map lies under the
    /// surface. Grey 128 is the surface itself.
    pub parallax_depth: f32,
    /// How dark a raised part of a height map makes what lies under it,
    /// away from the main light, from 0 (no self-shadowing) to 1.
    pub parallax_shadow: f32,
    /// The distances, in metres, past which parallax starts to fade and is
    /// gone (`parallax_fade_near`, `parallax_fade_far`).
    pub parallax_fade: [f32; 2],
    /// How much the recesses and corners of a height map darken the light
    /// that reaches them, from 0 (none) to 1.
    pub height_occlusion: f32,
    /// How far that darkening reaches, in multiples of the map's relief.
    pub height_occlusion_reach: f32,
    /// How much of it also dims the highlights and reflections, from 0 to 1.
    pub height_occlusion_specular: f32,
    /// How dark the shadows are that the raised parts of a height map cast
    /// from the area's nearest lamps, from 0 (none) to 1.
    pub height_lamp_shadows: f32,
    /// How strong the clear coat over the paint is, from 0 (none) to 1.
    pub clear_coat: f32,
    /// The clear coat's roughness.
    pub clear_coat_roughness: f32,
    /// How much rougher the paint under the coat is.
    pub paint_roughen: f32,
    /// How bright the lights' highlights on the coat are.
    pub clear_coat_highlight: f32,
}
impl Default for MaterialLook {
    /// The look of the maps in an area without a look file.
    fn default() -> MaterialLook {
        todo!()
    }
}
/// The keys of `MaterialLook`, as a look file and a companion map's TXI
/// write them.
pub const KEYS: [&str; 13] = [
    "emissive_strength",
    "parallax_depth",
    "parallax_shadow",
    "parallax_fade_near",
    "parallax_fade_far",
    "height_occlusion",
    "height_occlusion_reach",
    "height_occlusion_specular",
    "height_lamp_shadows",
    "clear_coat",
    "clear_coat_roughness",
    "paint_roughen",
    "clear_coat_highlight",
];
/// Numbers that tune how one texture is drawn, as key (one of `KEYS`) and
/// value: what a companion map's TXI sets (`TextureFacts::tuning`), or a
/// `[texture.<name>]` table of the area's look file. A later key wins.
pub type Tuning = [(String, f32)];
/// The numbers `txi` sets for `MaterialLook`'s keys, in its order. A key
/// of `KEYS` without a finite number after it is reported and left out.
/// The TXI's other keys, such as `mipmap`, are the game's own and are
/// left to it.
pub fn tuning_of(txi: &fmt_odyssey::txi::Txi) -> Vec<(String, f32)> {
    todo!()
}
/// The value the last entry of `tuning` for `key` sets.
fn tuned(tuning: &Tuning, key: &str) -> Option<f32> {
    todo!()
}
impl MaterialLook {
    /// The values `table` sets, over the defaults.
    pub fn from_table(table: &toml_edit::Table) -> MaterialLook {
        todo!()
    }
    /// This look with the values `tuning` sets over it.
    pub fn tuned(&self, tuning: &Tuning) -> MaterialLook {
        todo!()
    }
    /// This look with the values `value` gives over it, each kept in its
    /// range. The fade's far end is kept past its near end only where it is
    /// drawn (`MaterialLook::fade`), so a later layer that lowers the near
    /// end does not keep an earlier layer's far end.
    fn with(&self, value: impl Fn(&str) -> Option<f32>) -> MaterialLook {
        todo!()
    }
    /// Where the relief starts and ends fading, in metres: the far end is
    /// at least 1 m past the near end.
    pub fn fade(&self) -> [f32; 2] {
        todo!()
    }
    /// How far, in metres, the occlusion of a height map whose relief is
    /// `relief` metres reaches: `height_occlusion_reach` times the relief,
    /// from OCCLUSION_REACH_LEAST to OCCLUSION_REACH_MOST.
    pub fn occlusion_reach(&self, relief: f32) -> f32 {
        todo!()
    }
    /// The paint coat's values (`MapParams::paint`).
    pub fn paint(&self) -> Vec4 {
        todo!()
    }
}
/// The suffixes of a texture's companion maps: its normal map, its
/// roughness and metalness map, its glow map and its height map.
pub const COMPANION_SUFFIXES: [&str; 4] = ["_n", "_rm", "_e", "_h"];
/// The companion maps of `texture` that `viewer::textures` loads with it
/// when a mod's override folder holds them (`Resolver::mod_only_texture`):
/// each one's file name, such as `<texture>_h`, and the key it is kept
/// under in the area's textures (`companion_key`).
pub fn companions(texture: &str) -> [(String, String); 4] {
    todo!()
}
/// The key a companion map of `texture` is kept under in an area's
/// textures: `<texture>.kjk_h` for its height map. No texture's name holds
/// `.kjk`, so a texture the game draws under the companion map's own name,
/// such as Darth Bandon's head `n_darthband01_h`, is never taken for it.
pub fn companion_key(texture: &str, suffix: &str) -> String {
    todo!()
}
/// The maps of one area's materials, kept by its `Spawner`.
#[derive(Debug, Default)]
pub struct AreaMaps {
    pub look: MaterialLook,
    /// The `[texture.<name>]` tables of the area's look file, by the
    /// texture's name in lower case.
    pub textures: HashMap<String, Vec<(String, f32)>>,
    /// The area's prepared height maps (`prepare_height_aux`), by the
    /// height map's name.
    pub prepared: HashMap<String, (Handle<Image>, PreparedHeight)>,
    /// The height maps that are one height everywhere, which are not drawn.
    pub flat: std::collections::HashSet<String>,
    /// Whether each `_rm` map asked about has a paint coat (`rm_has_coat`).
    coats: std::cell::RefCell<HashMap<String, bool>>,
}
impl AreaMaps {
    /// The maps of an area whose look file is `look`, with its height maps
    /// prepared (`prepare_height_aux`). `add` makes an image of a prepared
    /// map.
    pub fn of_area(
        look: Option<&toml_edit::Table>,
        models: &[crate::viewer::Placed],
        textures: &BTreeMap<String, TextureIr>,
        mut add: impl FnMut(&TextureIr) -> Handle<Image>,
    ) -> AreaMaps {
        todo!()
    }
    /// The same look and prepared height maps, for another spawner in the
    /// same area.
    pub fn share(&self) -> AreaMaps {
        todo!()
    }
    /// How the maps of `texture` are drawn: the area's look, under what its
    /// companion maps' TXI set (`TextureFacts::tuning`, in the order of
    /// `COMPANION_SUFFIXES`), under the area look file's table for it. A
    /// texture that neither tunes takes the area's look as it is.
    pub fn look_of(
        &self,
        texture: &str,
        irs: &BTreeMap<String, TextureIr>,
    ) -> MaterialLook {
        todo!()
    }
    /// The maps of a material whose diffuse texture is `texture`: its glow
    /// map and height map, found by `handle`, and its paint coat when it has
    /// a `_rm` map (`with_rm`) whose texture `irs` holds. Its height map is
    /// left out unless `relief` allows it. None when it has none of them, or
    /// when `look` turns all of them off.
    pub fn of(
        &self,
        texture: &str,
        with_rm: bool,
        relief: bool,
        handle: impl Fn(&str) -> Option<Handle<Image>>,
        irs: &BTreeMap<String, TextureIr>,
    ) -> Option<MaterialMaps> {
        todo!()
    }
}
/// The `[texture.<name>]` tables of a look file's `table`: each texture's
/// numbers for `MaterialLook`'s keys, by its name in lower case. A key
/// that is not one of `KEYS` is reported and left out.
fn texture_tables(table: &toml_edit::Table) -> HashMap<String, Vec<(String, f32)>> {
    todo!()
}
/// The least and the most reach of a height map's occlusion, in metres
/// (`MaterialLook::height_occlusion_reach`).
pub const OCCLUSION_REACH_LEAST: f32 = 0.08;
pub const OCCLUSION_REACH_MOST: f32 = 0.8;
/// The RGBA bytes of the first mip of `ir` at most 256 texels wide, or
/// `None` when the texture is not stored as plain RGBA.
fn small_rgba(ir: &TextureIr) -> Option<&[u8]> {
    todo!()
}
/// Readies the area's `_rm` maps for the shader. A `_rm` map's blue is the
/// cavity: 0 is a fully closed recess and 255 open surface. A map whose blue
/// is 0 everywhere holds no cavity at all, so its blue is set to 255, and
/// it leaves the light whole.
pub fn settle_rm_maps(textures: &mut BTreeMap<String, TextureIr>) {
    todo!()
}
/// The bits of a BC1 or BC3 colour endpoint's blue: the low 5 bits of its
/// first byte (the endpoint is RGB 5:6:5, stored little-endian).
const BC_BLUE: u8 = 0x1f;
/// The offsets in a block of its colour endpoints, and the block's size.
fn bc_layout(encoding: Encoding) -> Option<(usize, usize)> {
    todo!()
}
/// Whether a `_rm` map's blue is 0 at every texel of its largest level.
fn rm_without_cavity(ir: &TextureIr) -> bool {
    todo!()
}
/// Sets the blue of every texel of every level to 255. In a BC1 or BC3
/// block, both colour endpoints' blue becomes the most, which every texel
/// mixed from them takes. The endpoints keep their order, since both gain
/// the same low bits.
fn open_cavity(ir: &mut TextureIr) {
    todo!()
}
/// Whether a `_rm` map has texels whose alpha is under 1, which carry the
/// paint coat (`MapParams::paint`). A BC1 map has no such alpha.
pub fn rm_has_coat(ir: &TextureIr) -> bool {
    todo!()
}
/// Whether any texel of a BC3 block has an alpha under 255.
fn bc3_alpha_under_one(block: &[u8]) -> bool {
    todo!()
}
/// A height map's relief: from its deepest to its highest parts, as a share
/// of the depth that `MaterialLook::parallax_depth` gives its black (the surface
/// is at 128 of 255). The lowest and the highest 1% of its texels are left
/// out, so that a few specks do not count.
pub fn height_relief(ir: &TextureIr) -> Option<f32> {
    todo!()
}
/// Depth bounds and relief derived from a height map at area load time.
#[derive(Clone, Copy, Debug)]
pub struct PreparedHeight {
    /// Relief in metres (`height_relief(ir) * parallax_depth`).
    pub relief: f32,
    /// Minimum depth in the map (`clamp((128 - max_h) / 128, -0.25, 1.0)`).
    pub min_depth: f32,
    /// Maximum depth in the map (`clamp((128 - min_h) / 128, -0.25, 1.0)`).
    pub max_depth: f32,
    /// Mip shift between `height_texture` and `height_aux` (`log2(h_w / aux_w)`).
    pub aux_mip_offset: f32,
}
const HEIGHT_PARALLAX_RAISE: f32 = 0.25;
const HEIGHT_AO_GRAIN: f32 = 0.2;
const HEIGHT_AO_GRAIN_LEAST: f32 = 0.001;
const HEIGHT_AO_C22: f32 = 0.923_879_5;
const HEIGHT_AO_S22: f32 = 0.382_683_43;
const HEIGHT_AO_DIRS: [[f32; 2]; 8] = [
    [HEIGHT_AO_C22, HEIGHT_AO_S22],
    [HEIGHT_AO_S22, HEIGHT_AO_C22],
    [-HEIGHT_AO_S22, HEIGHT_AO_C22],
    [-HEIGHT_AO_C22, HEIGHT_AO_S22],
    [-HEIGHT_AO_C22, -HEIGHT_AO_S22],
    [-HEIGHT_AO_S22, -HEIGHT_AO_C22],
    [HEIGHT_AO_S22, -HEIGHT_AO_C22],
    [HEIGHT_AO_C22, -HEIGHT_AO_S22],
];
#[inline]
fn height_depth_from_f32(h: f32) -> f32 {
    todo!()
}
#[inline]
fn height_depth_from_u8(h: u8) -> f32 {
    todo!()
}
fn weighted_median(samples: &mut [(f32, f32)]) -> Option<f32> {
    todo!()
}
/// Computes the area-weighted median UV-per-metre scale `[u_per_m, v_per_m]`
/// for every diffuse texture that has a height map (`companion_key`) in
/// `textures`.
pub fn height_uv_scales(
    models: &[crate::viewer::Placed],
    textures: &std::collections::BTreeMap<String, TextureIr>,
) -> HashMap<String, [f32; 2]> {
    todo!()
}
/// Separable 3×3 extrema dilation (`is_max == true` for max, `false` for min)
/// of a single-channel `w × h` plane.
fn dilate_extrema_3x3(
    src: &[u8],
    w: usize,
    h: usize,
    clamp_edge: bool,
    is_max: bool,
) -> Vec<u8> {
    todo!()
}
fn downsample_extrema_2x2(
    src: &[u8],
    pw: usize,
    ph: usize,
    w: usize,
    h: usize,
    is_max: bool,
) -> Vec<u8> {
    todo!()
}
#[inline]
fn sample_plane_bilinear(
    plane: &[u8],
    w: usize,
    h: usize,
    u: f32,
    v: f32,
    clamp_edge: bool,
) -> f32 {
    todo!()
}
fn downsample_avg_2x2(src: &[u8], pw: usize, ph: usize, w: usize, h: usize) -> Vec<u8> {
    todo!()
}
/// What `prepare_height_aux` made of a height map.
pub enum HeightPrep {
    /// Its prepared companion, and what was found while making it.
    Packed(Box<TextureIr>, PreparedHeight),
    /// The height map is one height everywhere, so it shows no relief and
    /// is not drawn.
    Flat,
    /// It is not stored as plain RGBA, so the shader reads it alone.
    Unpacked,
}
/// Maximum side of a load-time auxiliary height texture (`height_aux`).
/// Keeps 8192×8192 height maps at 4096×4096 (sub-pixel crisp at close range,
/// 4× smaller VRAM and load-time cost) while 2048×2048 maps stay 1:1.
const HEIGHT_AUX_MAX_SIDE: usize = 4096;
/// Builds a companion auxiliary height texture (`height_aux_texture`, binding
/// 35) at area load time, leaving the height map (`height_texture`, binding
/// 34) untouched:
/// - `R`: precomputed `parallax_occlusion().x` (`sky^3`) at `per_metre`.
/// - `G`: precomputed `parallax_occlusion().y` (`sky_near^3`) at `per_metre`.
/// - `B`: 3×3 dilated conservative max-height mip pyramid (`>= max_q h(q)`).
/// - `A`: 3×3 dilated conservative min-height mip pyramid (`<= min_q h(q)`).
pub fn prepare_height_aux(
    ir: &TextureIr,
    look: &MaterialLook,
    per_metre: [f32; 2],
) -> HeightPrep {
    todo!()
}
