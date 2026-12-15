//! The material for Odyssey meshes (see `odyssey.wesl`): the diffuse lit
//! by its lightmap, self-illumination, the area's ambient and the nearest
//! lights, then the area's fog, combined as the games' fixed-function path
//! does (the texture modulated by the lightmap). A mesh without a lightmap
//! binds Bevy's white fallback image.
//!
//! The lights are not the material's own: it reads a light list held once
//! on the GPU (`AREA_LIGHTS`, kept by `scene::pick_lights` and by
//! `weather::light` for the lightning's flash, or a 3D view's stage), so a new set is one small upload and a material made later sees
//! the lights of the moment.
//!
//! What changes every frame (a scrolling texture's offset, a clip's keyed
//! alpha and self-illumination) is not the material's either: a material
//! animated so takes a slot of a list held once on the GPU (`ANIMATED`,
//! `Animated`), and the frame writes the list. A material written anew is
//! prepared and bound anew; the list is one small upload into the same
//! buffer.
//!
//! How a surface blends follows xoreos (blending always on):
//! opaque surfaces draw first, alpha-blended when their textures carry
//! alpha; transparent ones (a transparency hint above 1, or decal textures) draw
//! after, far to near, without writing depth. An additive texture (TXI
//! `blending additive`, with alpha or without) adds itself by its alpha to
//! what is behind, as KOTOR's executable sets it (`GL_SRC_ALPHA, GL_ONE`
//! from its blend table; xoreos multiplied by the colour instead).
use crate::shader_checks::load_internal_asset;
use asset_odyssey::texture::{Blending, TextureFacts};
use bevy::asset::uuid_handle;
use bevy::ecs::system::SystemParamItem;
use bevy::ecs::system::lifetimeless::SRes;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::material_bind_groups::FallbackBuffer;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    AsBindGroup, AsBindGroupError, BindGroupBuilder, BindGroupEntry, BindGroupLayout,
    BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingResources, BindingType,
    BlendComponent, BlendFactor, BlendOperation, BlendState, BufferBindingType,
    ColorWrites, CompareFunction, OwnedBindingResource, OwnedData, PipelineCache,
    PreparedBindGroup, RenderPipelineDescriptor, Sampler, SamplerBindingType,
    SamplerDescriptor, ShaderStages, ShaderType, SpecializedMeshPipelineError,
    TextureSampleType, TextureViewDimension, UnpreparedBindingResource,
};
use bevy::render::renderer::RenderDevice;
use bevy::render::storage::{GpuShaderBuffer, ShaderBuffer};
use bevy::shader::{ShaderDefVal, ShaderRef};
use crate::material_maps::{MapParams, MaterialMaps};
pub(crate) const SHADER: Handle<Shader> = uuid_handle!(
    "5d0f3b8e-3f7c-4d8e-9a51-0b7c2e61d4a3"
);
const PREPASS_SHADER: Handle<Shader> = uuid_handle!(
    "e2a7c5d1-0b84-4f3e-9c26-7d1f8a3b5e90"
);
const DANGLY_SHADER: Handle<Shader> = uuid_handle!(
    "41c8e6b2-9d37-4a05-b8f1-6e2a0c7d93b4"
);
const CLOTH_SHADER: Handle<Shader> = uuid_handle!(
    "24c5c236-8992-4e3c-81e6-6c38b1cd624b"
);
/// A motion proxy's vertex stage outside the prepass: every vertex off the
/// screen, so it draws nothing there (`motion_proxy`).
const NOWHERE_SHADER: Handle<Shader> = uuid_handle!(
    "d93a0f57-2b6e-4c18-a7d4-85e1b3c6f209"
);
const NOWHERE_FRAGMENT_SHADER: Handle<Shader> = uuid_handle!(
    "e47b2c91-6f3a-4d8e-b1c5-9a2d7e4f8013"
);
/// An emitter's particles' vertex stage: their places, texture coordinates
/// and colours read from its own list (`OdysseyMaterial::particles`).
pub(crate) const PARTICLES_SHADER: Handle<Shader> = uuid_handle!(
    "a4d81f37-6c2e-4b95-8f03-1e7b9c5d2a68"
);
/// It has a handle of its own so that Effects Quality does not take these
/// quads for particles.
const LISTED_QUADS_SHADER: Handle<Shader> = uuid_handle!(
    "5b0e3f92-7a41-4c6d-9e18-c2d4a7f60b35"
);
/// `kjk::lighting`, the flash and the fog this material and the grass share.
const LIGHTING: Handle<Shader> = uuid_handle!("c3a7e215-8d4b-4f6e-b0d2-5e91f7a4c836");
/// The area's lights, which every material reads unless given others.
pub const AREA_LIGHTS: Handle<ShaderBuffer> = uuid_handle!(
    "b6e2a9d4-71c3-4f08-8e5a-3d9c0f6b2a17"
);
/// The animated materials' slots (`Animated`), which every material reads.
pub const ANIMATED: Handle<ShaderBuffer> = uuid_handle!(
    "8f4b2c61-d93e-4a75-b018-6e2f9c3d7a54"
);
/// No particles' list: a material's own vertices place it.
pub const NO_PARTICLES: Handle<ShaderBuffer> = uuid_handle!(
    "3e9b7d52-0a1c-4f86-b4e7-6d2c8f1a5b39"
);
/// A particles' list of one, for the pipeline warm-up's stand-ins
/// (`warmup`): a material reading any list but `NO_PARTICLES` takes the
/// particles' pipeline.
pub const STAND_IN_PARTICLES: Handle<ShaderBuffer> = uuid_handle!(
    "7c15e8a3-94d2-4b60-a1f7-2e8d3b6c9f04"
);
/// How many materials can be animated through `ANIMATED` at once (slot 0
/// is none); past that, a material is written itself. Our chosen cap (the
/// shader's list is this long).
pub const ANIMATED_SLOTS: usize = 1024;
/// Where a motion proxy (`motion_proxy`) writes depth and motion: where the
/// surface it stands for is this opaque or more. Its surface blends by its
/// alpha with the depth written, and what the prepass covers hides what lies
/// behind from every later draw, so the cut is high: what a covered texel
/// leaves of the world behind it is at most 1 − this, too little to see.
pub const PROXY_SOLID: f32 = 0.98;
/// Shader flags (`OdysseyParams::flags`).
const DISCARD_ZERO_ALPHA: u32 = 1;
const OPAQUE_ALPHA: u32 = 2;
const ENVMAP: u32 = 4;
const HAS_LIGHTMAP: u32 = 8;
const STATIC: u32 = 16;
const UNLIT: u32 = 32;
const VERTEX_ALPHA: u32 = 64;
const FOG: u32 = 128;
const OPAQUE_TEXTURE: u32 = 256;
/// An added surface whose tint's alpha scales what it adds (a clip fades
/// it: `faded_additive`).
const ADD_FADE: u32 = 512;
/// Shadows fall on it (`shadows`): an opaque surface of a lit scene.
const SHADOWED: u32 = 1024;
/// An opaque surface of a room: its light is baked, and only the combat
/// lights (`LIGHT_COMBAT`) add to it, measured from each fragment.
const ROOM: u32 = 2048;
/// Its texture's hue is the tint's (`recoloured`).
const RECOLOUR: u32 = 4096;
/// Its env map is a flat texture, sphere-mapped (`sphere_envmap`).
const SPHERE_ENVMAP: u32 = 8192;
/// Lit evenly (`OdysseyMaterial::mine_dome`): the area's ambient whatever
/// the mesh's ambient colour, and every lamp's light whichever way the
/// surface faces.
const EVEN_LIGHT: u32 = 16384;
/// A model of an area, lit under Enhanced lighting by the light probes
/// where it stands (`light_probes`) instead of the area's flat ambient.
/// Screens that draw a model in their own light do not set it.
const PROBED: u32 = 32768;
/// A room's lamp that the files do not set to glow
/// (`fitted_lights::switched_on`): its glow shows only on its texture's
/// bright texels, its tubes, and its housing keeps its baked light.
const LAMP_TEXELS: u32 = 65536;
/// A room's surface with no lightmap, in an area whose bake asks for its
/// unlit rooms to be dark (`AreaLight::dark_unlit`). Under the baked trial
/// it takes `odyssey.wesl`'s `BAKED_UNLIT_LIGHT` and the fitted lights, not
/// half of full light.
const DARK_UNLIT: u32 = 131072;
/// A room's surface with a lightmap, opaque or not. Under the baked trial
/// its lightmap is the bake, which a blended surface needs too: the cliffs
/// of 401dxn blend (their alpha is under 1), and they showed their bake at
/// a quarter of its light, black beside the baked ground.
const ROOM_LIGHTMAP: u32 = 262144;
/// A placeable's mesh whose vertex colours hold its baked light
/// (`placeable_light`). Under the baked trial the light replaces the
/// probes' light.
const VERTEX_LIGHT: u32 = 524288;
/// Such a mesh takes none of the game's own lamps
/// (`placeable_light::alone`).
const VERTEX_LIGHT_ALONE: u32 = 1048576;
/// A punch-through surface (`Surface::Cutout`): its texels whose alpha is
/// not above `PUNCH_THROUGH_CUT` are left out.
const PUNCH_THROUGH: u32 = 2097152;
/// Water (`OdysseyMaterial::water`): its env map alone, as its bump map
/// turns it, at full light. The base texture is the bump map's frame.
const WATER: u32 = 4194304;
/// Drawn on an overlay/fade layer (`OdysseyMaterial::on_top`), keeping
/// stored gamma-encoded values even while the scene camera is linear.
const ON_TOP: u32 = 1 << 23;
/// The lightmap is true linear HDR (`Rgba16Float` `.klm`): skip gamma decode
/// and `BAKED_GAIN` scaling in `odyssey.wesl`.
const LINEAR_LIGHTMAP: u32 = 1 << 24;
/// A non-water diffuse texture carries a grayscale height bump map (`bumpmaptexture`).
const HAS_BUMPMAP: u32 = 1 << 25;
/// A non-water diffuse texture carries an RGB tangent-space normal map (`_n` or tangent-encoded `bumpmaptexture`).
const HAS_NORMAL_MAP: u32 = 1 << 26;
/// A companion PBR roughness/metalness/cavity texture (`<diffuse>_rm`) is bound.
const HAS_PBR_RM: u32 = 1 << 27;
/// A companion baked directional GI lightmap (`<lightmap>.dir.png`) is bound.
const HAS_DIR_LIGHTMAP: u32 = 1 << 28;
/// Surface uses a non-blended opaque pipeline (`Opaque`, `Cutout`, `OpaqueEnvMasked`)
/// and may pack Screen-Space Reflection parameters into `ViewTarget.a`.
const OPAQUE_SURFACE: u32 = 1 << 29;
/// Opaque ocean/water surface (`wateralpha 1` with bump + envmap), shaded
/// by Phase 5 physical ocean water (`water_modern`) while preserving Classic parity.
const OPAQUE_WATER: u32 = 1 << 30;
/// Shoreline transition mesh with painted shallow water over wet sand
/// (`LUN_sand02`), seamlessly transitioned into `water_modern` in Enhanced mode.
const SHORE_WATER: u32 = 1 << 31;
/// The flags that decide whether `shade` draws a surface from its texture,
/// tint and vertex colour alone. A surface is drawn that way when, of these
/// flags, it has `UNLIT` and no other. The shader has the same mask
/// (`odyssey.wesl`'s `PLAIN_UNLIT_MASK`).
const PLAIN_UNLIT_MASK: u32 = UNLIT | ROOM | ENVMAP | HAS_LIGHTMAP | WATER | OPAQUE_WATER
    | SHORE_WATER | SHADOWED | HAS_PBR_RM | OPAQUE_SURFACE;
/// Bits of `LightList::enhanced`:
/// - `ENHANCED_BIT`: Enhanced mode active (HDR lights/glows, AO, bloom, tonemap).
/// - `LINEAR_MAIN_BIT`: Main pass renders in linear HDR (`enhanced && Msaa::Off`).
/// - `PBR_BIT`: Phase 4 PBR normal mapping, GGX specular, and directional GI active.
/// - `CONTACT_SHADOWS_BIT`: Phase 5 screen-space contact shadows.
/// - `MODERN_WATER_BIT`: Phase 5 physical linear water shader.
/// - `SSR_BIT`: Phase 5 screen-space reflections.
/// - `SOFT_PARTICLES_BIT`: Phase 5 depth-softened & room-lit particles.
/// - `RT_DIRECT_BIT`: Phase 6 live ReSTIR DI fitted lights + twin suns on HW RT.
/// - `RT_GI_BIT`: Phase 6 live DDGI diffuse global illumination on HW RT.
/// - `RT_REFLECTIONS_BIT`: Phase 6 1-spp HW RT reflection fallback on SSR misses.
pub const ENHANCED_BIT: u32 = 1;
pub const LINEAR_MAIN_BIT: u32 = 2;
pub const PBR_BIT: u32 = 4;
pub const CONTACT_SHADOWS_BIT: u32 = 8;
pub const MODERN_WATER_BIT: u32 = 16;
pub const SSR_BIT: u32 = 32;
pub const SOFT_PARTICLES_BIT: u32 = 64;
pub const RT_DIRECT_BIT: u32 = 128;
pub const RT_GI_BIT: u32 = 256;
pub const RT_REFLECTIONS_BIT: u32 = 512;
/// Whether Phase 4 PBR material response, normal mapping, and directional GI
/// shading are enabled under Enhanced mode (`KJK_PBR=off` disables for A/B).
pub fn pbr_enabled() -> bool {
    todo!()
}
pub(crate) fn env_enabled(var: &str) -> bool {
    todo!()
}
/// Master Phase 5 toggle (`KJK_PHASE5=off` or `0` disables all Phase 5 effects).
pub fn phase5_enabled() -> bool {
    todo!()
}
/// Whether Phase 5 screen-space contact shadows are enabled (`KJK_CONTACT_SHADOWS=off` disables).
pub fn contact_shadows_enabled() -> bool {
    todo!()
}
/// Whether Phase 5 modern physical water is enabled (`KJK_WATER=off` reverts to Classic water).
pub fn modern_water_enabled() -> bool {
    todo!()
}
/// Whether Phase 5 screen-space reflections are enabled (`KJK_SSR=off` disables).
pub fn ssr_enabled() -> bool {
    todo!()
}
/// Whether Phase 5 volumetric light shafts and atmosphere scattering are enabled (`KJK_VOLUMETRICS=off` disables).
pub fn volumetrics_enabled() -> bool {
    todo!()
}
/// Whether Phase 5 depth-softened & room-lit particles are enabled (`KJK_SOFT_PARTICLES=off` disables).
pub fn soft_particles_enabled() -> bool {
    todo!()
}
/// Overdraw heatmap debug mode (`KJK_OVERDRAW_DEBUG`):
/// - `0` (default): off
/// - `1`: count all fragment draws into additive RGB buckets (R=opaque/cutout, G=OpaqueAlpha/grass, B=blended)
/// - `2`: count only non-opaque surfaces (G/B), while opaque surfaces still write depth and output 0
/// - `3`: count non-depth-writing surfaces *before* fragment `discard` (while depth-writing surfaces keep their discards)
pub(crate) fn overdraw_debug() -> u32 {
    todo!()
}
/// Divisor used by `OVERDRAW_DEBUG` (`KJK_OVERDRAW_SCALE`, default `32`, clamped `1..=256`).
pub(crate) fn overdraw_scale() -> u32 {
    todo!()
}
/// Whether Enhanced lighting draws an `OpaqueAlpha` surface as a `Cutout` when its texture's
/// alpha is close to on or off (`TextureFacts::binary_alpha`). It is on unless
/// `KJK_BINARY_CUTOUT=off` is set.
pub(crate) fn binary_cutout_enabled() -> bool {
    todo!()
}
/// Whether Enhanced lighting gives cut-out textures rescaled mip levels, so that thin cut-outs
/// keep the same coverage at a distance (`TextureIr::rescale_alpha_mips_for_coverage`). It is
/// on unless `KJK_ALPHA_MIP_COVERAGE=off` is set.
pub(crate) fn alpha_mip_coverage_enabled() -> bool {
    todo!()
}
/// Whether particle quads are shrunk to the part of their sprite that has visible texels, and
/// particles that are fully faded or have no size are left out. It is on unless
/// `KJK_PARTICLE_TRIM=off` is set.
pub(crate) fn particle_trim_enabled() -> bool {
    todo!()
}
/// Whether blended surfaces skip pixels that would not change the image. An alpha-blended
/// surface skips pixels with alpha 0, and an additive surface skips black pixels. It is on
/// unless `KJK_BLEND_DISCARD=off` is set.
pub(crate) fn blend_discard_enabled() -> bool {
    todo!()
}
/// Whether Enhanced lighting with MSAA draws `Cutout` surfaces with alpha to coverage, which
/// smooths their edges. It is on unless `KJK_A2C=off` is set.
pub(crate) fn a2c_enabled() -> bool {
    todo!()
}
/// Master Phase 6 HW RT toggle (`KJK_RT=off` or `KJK_PHASE6=off` disables all Phase 6 RT passes).
pub fn phase6_enabled() -> bool {
    todo!()
}
/// Live ReSTIR DI direct lighting mode under HW RT (`KJK_RT_DIRECT=off|auto|all`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RtDirectMode {
    /// Disabled (`KJK_RT_DIRECT=off` or `0`).
    Off,
    /// Enabled automatically on unbaked areas (Dune Sea, mods) while baked areas use `.klm` + live probes.
    Auto,
    /// Forced on for every area (including baked areas, for A/B comparison against lightmaps).
    All,
}
pub(crate) fn rt_direct_mode_from(phase6: bool, value: Option<&str>) -> RtDirectMode {
    todo!()
}
/// Active `KJK_RT_DIRECT` mode.
pub fn rt_direct_mode() -> RtDirectMode {
    todo!()
}
/// Whether Phase 6 live DDGI dynamic bounce global illumination is enabled (`KJK_RTGI=off` disables).
pub fn rt_gi_enabled() -> bool {
    todo!()
}
/// Whether Phase 6 1-spp HW RT reflection fallback on SSR misses is enabled (`KJK_RT_REFLECTIONS=off` disables).
pub fn rt_reflections_enabled() -> bool {
    todo!()
}
/// Whether static room sub-meshes sharing a material and spatial cell are merged at spawn
/// (`KJK_MERGE_ROOMS=off` disables).
pub(crate) fn merge_rooms_enabled() -> bool {
    todo!()
}
/// Whether rigid static placeable sub-meshes sharing a material inside one model are merged
/// at spawn (`KJK_MERGE_PROPS=off` disables).
pub(crate) fn merge_props_enabled() -> bool {
    todo!()
}
/// Whether identical immutable meshes are deduplicated across instances for hardware instancing
/// (`KJK_SHARE_MESHES=off` disables).
pub(crate) fn share_meshes_enabled() -> bool {
    todo!()
}
/// Horizontal game-XY cell size in metres for static room mesh merging (`KJK_MERGE_CELL_M`,
/// default `0.0` which merges the whole room per material since rooms are already VIS-culled).
pub(crate) fn merge_cell_meters() -> f32 {
    todo!()
}
/// Whether intermediate static `NodeIr` entities are omitted on pure-static unreferenced rooms
/// (`KJK_PRUNE_ROOM_NODES=off` disables).
pub(crate) fn prune_room_nodes_enabled() -> bool {
    todo!()
}
/// Whether adjacent full-screen `PostProcess` passes (`rolloff`, `sharpen`, `ui_composite`)
/// fuse into a single full-screen pass (`KJK_FUSE_POST=off` disables).
pub(crate) fn fuse_post_enabled() -> bool {
    todo!()
}
/// Whether `heat_haze` skips its pre-transparent full-screen `ViewTransmissionTexture` copy
/// when neither modern water nor speed blur is active (`KJK_SKIP_IDLE_TRANSMISSION=off` disables).
pub(crate) fn skip_idle_transmission_enabled() -> bool {
    todo!()
}
/// Whether `OdysseyMaterial` specializes `odyssey.wesl` by lightmap, directional
/// lightmap, PBR RM map, shadow, and plain-unlit features to cut fragment VGPR
/// pressure (`KJK_SPLIT_SHADERS=off` disables).
pub(crate) fn split_shaders_enabled() -> bool {
    todo!()
}
/// Whether main-camera screen-space `32x18` tiled local light culling and
/// precomputed `LightList` category bitmasks are active (`KJK_TILED_LIGHTS=off` disables).
pub(crate) fn tiled_lights_enabled() -> bool {
    todo!()
}
/// What `OdysseyParams::self_illum`'s w part holds on a level editor
/// project's Jedi Academy prop. Its glow is the room's light where it stands
/// (`project_props`), which the light probes give it under Enhanced lighting
/// instead, so there it glows not at all. Every other material holds 1
/// there. The mark is not one of the flags because all 32 bits of the flags
/// are taken.
const ROOM_GLOW: f32 = 2.0;
/// The alpha a punch-through texel must be above to be drawn. Both games'
/// executables draw a texture whose TXI says `blending punchthrough` with
/// the alpha test "greater than 0.35", and every other texture with
/// "greater than 0". The shaders keep the same number (`odyssey.wesl`,
/// `odyssey_prepass.wesl`). At a distance, where the GPU reads a smaller mip
/// level, the small holes of a cut-out (the gaps in Telos's tree crowns)
/// average to a faint alpha. Cut at 0, they showed the colours stored in the
/// holes as dark and blue blotches.
pub const PUNCH_THROUGH_CUT: f32 = 0.35;
/// Most lights a surface is lit by at once: the nearest to the camera win.
/// Our chosen cap (the shader's light list is this long).
pub const MAX_LIGHTS: usize = 32;
/// Main-camera screen-space tiled local light culling grid (`32x18 = 576` tiles,
/// packed 4 tiles per `UVec4` into `TILE_MASK_WORDS = 144` words).
pub const TILE_COLS: usize = 32;
pub const TILE_ROWS: usize = 18;
pub const TILE_COUNT: usize = TILE_COLS * TILE_ROWS;
pub const TILE_MASK_WORDS: usize = TILE_COUNT / 4;
/// A light as the shader reads it, in Bevy world space.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub struct GpuLight {
    pub position_radius: Vec4,
    pub color_multiplier: Vec4,
    /// x: ambient only (0/1), y: dynamic type, z: `LIGHT_COMBAT` for a
    /// fight's short light (a bolt, a flash, a blade), which rooms take too.
    pub kind: UVec4,
    /// The line a fight's light lights from, such as a flying bolt's. The
    /// xyz part is the line's direction and w is half its length (metres).
    /// A light at a point has all four at 0.
    pub way: Vec4,
    /// The rooms a fight's light does not reach. Bit `r` (counting through
    /// x, then y, z and w) stands for room `r`, which a room's meshes carry
    /// as their `MeshTag` (`r + 1`). `scene::pick_lights` sets the bit of
    /// each room not linked with the light's own (`fight_rooms::linked`).
    /// Rooms past `VIS_ROOMS` are always reached.
    pub unseen: UVec4,
    /// The way a light fitting's trial light shines (the light kinds'
    /// trial, `KJK_FOUND_LIGHTS`). The xyz part is the way, and w is how
    /// narrow the cone is: 0 for a light that shines all ways, 0.2 for the
    /// half of space in front of a panel, 0.7 for a spotlight.
    pub aim: Vec4,
}
/// How many rooms `GpuLight::unseen` can keep a light from.
pub const VIS_ROOMS: usize = 128;
/// `GpuLight::kind.z` of a fight's light: it lights the rooms' baked
/// surfaces as well as what moves.
pub const LIGHT_COMBAT: u32 = 1;
/// `GpuLight::kind.y` of a light that reaches everything, static meshes too
/// (`odyssey.wesl`).
pub const LIGHT_DYNAMIC_ALL: u32 = 1;
/// `GpuLight::kind.w` of an animated room or placeable lamp (`own_fx`): when
/// its model's `dynamic_type == LIGHT_DYNAMIC_ALL`, it also takes
/// `LIGHT_COMBAT` so it illuminates baked room surfaces (e.g. `153har`
/// flickering corridor lights), while sorting with ordinary lamps in
/// `pick_lights` so it never crowds out real fight lights or suns.
pub const LIGHT_SOURCE_ROOM_ANIMATED: u32 = 1;
/// The `GpuLight::kind` of a fight's light. It reaches everything, the
/// rooms' baked surfaces too. An ambient-only light lights from every side.
pub fn fight_kind(ambient_only: bool) -> UVec4 {
    todo!()
}
/// The `GpuLight::kind` of a lamp with its model's dynamic type. The rooms'
/// baked surfaces never take it.
pub fn lamp_kind(ambient_only: bool, dynamic_type: u32) -> UVec4 {
    todo!()
}
/// The `GpuLight::kind` of an animated room or placeable lamp: preserves its
/// model's `dynamic_type` and ranks as an ordinary lamp in `pick_lights`.
/// Only lamps that light everything (`dynamic_type == LIGHT_DYNAMIC_ALL`)
/// take `LIGHT_COMBAT` to illuminate baked room surfaces; people-only lamps
/// (`dynamic_type == 2`, e.g. Taris cantinas `m02ae_09a` / `m03ae_09a`) stay
/// non-combat so they animate on characters without strobing baked rooms or
/// RT GI.
pub fn animated_lamp_kind(ambient_only: bool, dynamic_type: u32) -> UVec4 {
    todo!()
}
/// The lights a material is lit by, as the shader reads them: the
/// lightning's flash, and the first `count` of `lights`.
#[derive(Clone, Copy, Debug, PartialEq, ShaderType)]
pub struct LightList {
    /// The lightning's light (`weather::Flash`): xyz where (Bevy world
    /// space), w its radius (0: none).
    pub flash_at: Vec4,
    /// Its colour: its keyed colour × its multiplier, added to the stored
    /// (gamma-encoded) values the shader works on.
    pub flash_colour: Vec4,
    /// Dominant non-combat outdoor lamp: xyz world position, w = 1.0 if valid.
    pub sun_pos_valid: Vec4,
    /// Dominant outdoor lamp linear color (`decode_22(rgb) * mult * 1.15`).
    /// `w` carries `VisualSettings::dark_room_light` (`0.0` = off) under
    /// Enhanced lighting so dark and unlit rooms can be lifted live without
    /// changing the uniform layout.
    pub sun_color: Vec4,
    pub count: u32,
    /// 1 under the options' Enhanced lighting (`rolloff`), else 0. The
    /// shader then adds a fight's lights as linear light and lets the
    /// effects that glow pass white.
    pub enhanced: u32,
    /// Upper bound index of leading `LIGHT_COMBAT` slots (`0` when no combat lights exist).
    pub combat_count: u32,
    /// Packed `(ao_strength << 16) | pbr_specular` (`pack_visual_scales`).
    pub visual_scales: u32,
    pub lights: [GpuLight; MAX_LIGHTS],
    /// Precomputed bitmasks over `0..count` (appended after `lights` so shaders
    /// reading only the prefix stay layout-compatible):
    /// `x`: combat lights (`kind.z == LIGHT_COMBAT`),
    /// `y`: non-combat lights (`kind.z != LIGHT_COMBAT`),
    /// `z`: non-combat `LIGHT_DYNAMIC_ALL` lights,
    /// `w`: non-combat non-ambient-only lights (`kind.x == 0`).
    pub light_masks: UVec4,
    /// Main-camera physical viewport `[min_x, min_y, width, height]` that
    /// `tile_masks` was built for; `z <= 0 || w <= 0` disables tile lookup.
    pub tile_viewport: Vec4,
    /// Per-tile `u32` bitmasks of overlapping `LIGHT_COMBAT` lights (`32x18` grid,
    /// 4 tiles packed per `UVec4`).
    pub tile_masks: [UVec4; TILE_MASK_WORDS],
}
impl Default for LightList {
    fn default() -> Self {
        todo!()
    }
}
/// What `AREA_LIGHTS` holds: the lights `scene::pick_lights` chose and the
/// lightning's flash (`weather`). Each changes its own part here and puts
/// the whole list up (`upload`), one small write either way.
#[derive(Resource, Default)]
pub struct AreaLights(pub LightList);
impl AreaLights {
    pub fn upload(&self, buffers: &mut Assets<ShaderBuffer>) {
        todo!()
    }
}
/// Exact 2D projected tangent bounds for a sphere `(a, d, r)` with `d > r`
/// onto NDC via focal length `f` (positive).
fn project_sphere_axis(a: f32, d: f32, r: f32, f: f32) -> (f32, f32) {
    todo!()
}
impl LightList {
    /// The first `MAX_LIGHTS` of `lights`, tracking leading combat lights,
    /// category bitmasks, and the dominant non-combat outdoor sun lamp in O(1).
    pub fn of(lights: impl IntoIterator<Item = GpuLight>) -> LightList {
        todo!()
    }
    /// Projects all active `LIGHT_COMBAT` bounding spheres into the main camera's
    /// `32x18` screen-space tile grid (`tile_masks`).
    pub fn update_tiles(&mut self, view_from_world: Mat4, proj: Mat4, viewport: Vec4) {
        todo!()
    }
}
/// A slot of `ANIMATED`, over its material's own values: its UV offset
/// added, its alpha times the tint's, its self-illumination in place of
/// the material's where a clip keys it, and its alpha on each side. A
/// material tinted through its slot (`OdysseyMaterial::slot_tint`) takes
/// the slot's rgb as a colour that multiplies its tint instead.
#[derive(Clone, Copy, Debug, PartialEq, ShaderType)]
pub struct GpuAnimated {
    /// rgb: the self-illumination keyed, or the colour that multiplies the
    /// tint of a material tinted through its slot. a: multiplies the
    /// tint's alpha.
    pub illum_alpha: Vec4,
    /// xy: added to the UVs, z: 1 where the self-illumination is keyed.
    pub uv: Vec4,
    /// x multiplies the alpha of its front faces, and y multiplies the
    /// alpha of its back faces. A face whose number is 0 is not drawn at
    /// all. Only a material with `OdysseyMaterial::sided` reads them.
    pub sides: Vec4,
}
impl GpuAnimated {
    /// Leaves its material as it is.
    const NONE: GpuAnimated = GpuAnimated {
        illum_alpha: Vec4::new(0.0, 0.0, 0.0, 1.0),
        uv: Vec4::ZERO,
        sides: Vec4::new(1.0, 1.0, 0.0, 0.0),
    };
}
/// A particle quad's vertex as `particles.wesl` reads it: place (its
/// emitter's parent's space), texture coordinate and colour.
#[derive(ShaderType, Clone, Copy, Default)]
pub struct GpuParticle {
    pub position: [f32; 3],
    pub uv: [f32; 2],
    pub colour: [f32; 4],
}
/// `GpuParticle`'s size in the list.
pub const PARTICLE_BYTES: usize = 36;
/// The materials animated every frame and their slots in `ANIMATED`,
/// which `upload_animated` writes when they change. A material takes a
/// slot as it is first animated (the one write of it); a copy of it keeps
/// its slot, and so its offset and keys, until it is animated itself. A
/// material that is gone gives its slot back (`prune`); a new scene's
/// materials take them afresh (`forget`).
#[derive(Resource)]
pub struct Animated {
    slots: Box<[GpuAnimated; ANIMATED_SLOTS]>,
    by_material: bevy::platform::collections::HashMap<AssetId<OdysseyMaterial>, u32>,
    /// Slots given back, taken before fresh ones.
    free: Vec<u32>,
    changed: bool,
}
impl Default for Animated {
    fn default() -> Animated {
        todo!()
    }
}
impl Animated {
    /// `material`'s slot, taken now if it has none (`first` made of the
    /// material as it takes it); none when every slot is taken.
    fn slot(
        &mut self,
        material: AssetId<OdysseyMaterial>,
        materials: &mut Assets<OdysseyMaterial>,
        first: impl FnOnce(&mut OdysseyMaterial),
    ) -> Option<usize> {
        todo!()
    }
    /// `material`'s texture scrolled by `offset`; false when no slot was
    /// left for it.
    pub fn scroll(
        &mut self,
        material: AssetId<OdysseyMaterial>,
        offset: Vec2,
        materials: &mut Assets<OdysseyMaterial>,
    ) -> bool {
        todo!()
    }
    /// `material` shown at `alpha` and glowing `illum` (a clip's keys): its
    /// own alpha set aside for them as it takes its slot; false when no
    /// slot was left for it.
    pub fn light(
        &mut self,
        material: AssetId<OdysseyMaterial>,
        (alpha, illum): (f32, Vec3),
        materials: &mut Assets<OdysseyMaterial>,
    ) -> bool {
        todo!()
    }
    /// `material`'s tint colour times `colour` and its alpha times `alpha`,
    /// every frame, without changing the material: a changed material has
    /// its bind group made again on the render thread. As it takes its
    /// slot, its own alpha is set aside for `alpha`, and it is drawn tinted
    /// through its slot (`slot_tint`). Such a material's self-illumination
    /// is never keyed. False when no slot was left.
    pub fn tint(
        &mut self,
        material: AssetId<OdysseyMaterial>,
        (colour, alpha): (Vec3, f32),
        materials: &mut Assets<OdysseyMaterial>,
    ) -> bool {
        todo!()
    }
    /// `material`'s front faces drawn at `front` times their alpha and its
    /// back faces at `back` times theirs (`GpuAnimated::sides`); false when
    /// no slot was left for it.
    pub fn sides(
        &mut self,
        material: AssetId<OdysseyMaterial>,
        (front, back): (f32, f32),
        materials: &mut Assets<OdysseyMaterial>,
    ) -> bool {
        todo!()
    }
    /// The slots of materials that are gone (their models despawned) are
    /// free again.
    pub fn prune(&mut self, materials: &Assets<OdysseyMaterial>) {
        todo!()
    }
    /// A new scene's: its materials take slots afresh.
    pub fn forget(&mut self) {
        todo!()
    }
}
/// Writes `ANIMATED` when a slot changed.
pub fn upload_animated(
    mut animated: ResMut<Animated>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    todo!()
}
/// A mesh's own lighting inputs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lighting {
    pub self_illum: [f32; 3],
    pub ambient: [f32; 3],
    pub diffuse: [f32; 3],
    /// The alpha controller; multiplies the output alpha (xoreos
    /// `fraggle.a *= _alpha`), and below 1 makes the mesh transparent
    /// (as reone treats a mesh).
    pub alpha: f32,
    pub is_static: bool,
    /// Room geometry: drawn unlit as diffuse × lightmap, with fights' lights
    /// added to it (`ROOM`), and never lit by the light probes.
    pub is_room: bool,
    /// A room mesh of an area that has no lightmap. It is lit, not drawn
    /// at full light.
    ///
    /// KOTOR's executable draws the rooms in a pass of their own. For that
    /// pass it sets the scene's ambient light to black and turns on only
    /// the lamps of dynamic type 1 (`STATIC`). Each mesh gives its
    /// self-illumination as the colour it emits. So a room mesh without a
    /// lightmap shows as bright as its self-illumination, plus what the few
    /// lamps of type 1 add. (This was read in KOTOR 2's Mac program, which
    /// keeps its function names. KOTOR 1's program sets the ambient light
    /// to black around its room pass in the same way.)
    ///
    /// The models are made for this rule. KOTOR 1's light panels, its signs
    /// and Kashyyyk's grass have a self-illumination of 1, and still show at
    /// full light. Kashyyyk's bark without a lightmap has 0.29, and
    /// the bench seats of the Manaan hotel have 0.13 (issue 557). Kashyyyk's
    /// root trunk and its vines have none, and show dark (issues 545 and
    /// 546).
    ///
    /// A mesh under the room's animated node (the child named after the
    /// room's model with an "a" added) is an object of its own in the
    /// games, lit by the area's ambient light. It is not `room_flat`. The
    /// Unknown World's palm trunks hang there (issue 850).
    pub room_flat: bool,
    /// The model's header lets the area's fog draw over it.
    pub fogged: bool,
}
/// The area's distance fog (ARE `SunFog*`): its colour, and the distances
/// from the eye where it begins and where it is whole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fog {
    pub color: [f32; 3],
    pub near: f32,
    pub far: f32,
}
/// What the area lights every mesh with: its ambient colour for objects
/// without lightmaps, and its fog; and whether its lights' shadows fall on
/// its opaque surfaces (a module's world, not a 3D view's stage).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AreaLight {
    pub ambient: [f32; 3],
    pub fog: Option<Fog>,
    pub shadowed: bool,
    /// Its models take the light probes' light in place of `ambient` under
    /// Enhanced lighting (`PROBED`). Rooms never do.
    pub probed: bool,
    /// Its bake asks for its rooms' surfaces with no lightmap to be dark
    /// (`DARK_UNLIT`, `unlit.txt` in the bake's folder).
    pub dark_unlit: bool,
    /// It is drawn with its bake (`LoadedScene::baked`), so its rooms'
    /// meshes without a lightmap take the bake's light (`room_flat_light`).
    pub baked: bool,
    /// The area's fitted lights shine (`fitted_lights::wanted_in`), so a
    /// room's lamp that the files do not set to glow may glow
    /// (`fitted_lights::switched_on`).
    pub fitted: bool,
}
impl AreaLight {
    /// No fog, no shadows.
    pub fn ambient(ambient: [f32; 3]) -> AreaLight {
        todo!()
    }
}
impl Lighting {
    /// For the material cache.
    pub fn bits(&self) -> [u32; 11] {
        todo!()
    }
}
pub struct OdysseyMaterialPlugin;
impl Plugin for OdysseyMaterialPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
/// Frees the bind group of each material about to be prepared again.
///
/// A material that makes its bind group itself (`as_bind_group`) is given
/// a new bind group each time it changes. Bevy 0.19 then keeps the old one
/// too, with its uniform buffer and the textures it binds. It frees the old
/// one only for a material whose bind group Bevy makes. This material makes
/// its own on a card with ray queries (`ray_structures::available`). So every
/// change to a material kept another bind group and buffer on the GPU for
/// good, and every area's textures stayed alive after the area was left.
/// On Peragus, a minute of standing still kept about 18,000 more bind
/// groups and 18,000 more buffers, since a few materials change every
/// frame. An area change to the next level and back kept about 4,000 more
/// of each and 145 more textures. Only going back to the main menu, which
/// starts the program again, let them go (issue 445). This frees
/// the old bind group first, as Bevy does for the materials whose bind
/// groups it makes.
fn free_rebound(
    extracted: Res<
        bevy::render::erased_render_asset::ExtractedAssets<
            MeshMaterial3d<OdysseyMaterial>,
        >,
    >,
    mut bindings: ResMut<bevy::render::material_bind_groups::RenderMaterialBindings>,
    mut allocators: ResMut<
        bevy::render::material_bind_groups::MaterialBindGroupAllocators,
    >,
) {
    todo!()
}
/// How a surface is drawn. A new one goes in `Surface::ALL` too, so the
/// pipeline warm-up (`warmup`) compiles it before play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum Surface {
    /// No alpha: replaces what is behind.
    #[default]
    Opaque,
    /// Opaque pass, blended by the texture's alpha; alpha 0 is discarded
    /// (reone) so it does not hide what is drawn later.
    OpaqueAlpha,
    /// An env-mapped texture's alpha is the env map's mask, not coverage:
    /// opaque, with the env map added where alpha is low.
    OpaqueEnvMasked,
    /// A punch-through texture (TXI `blending punchthrough`): opaque, not
    /// blended, with its texels of alpha 0.35 or less left out
    /// (`PUNCH_THROUGH_CUT`). KOTOR's executable blends nothing for a
    /// punch-through texture and draws it with the alpha test "greater than
    /// 0.35", so its texels are either solid or gone.
    Cutout,
    /// Transparent pass, alpha-blended, no depth writes.
    Blend,
    /// Transparent pass, `src × src alpha + dst` (the executable's blend
    /// table for a TXI `blending additive`: `GL_SRC_ALPHA, GL_ONE`), no
    /// depth writes.
    Additive,
    /// Transparent pass, `src + dst` (Quake 3 `blendFunc GL_ONE GL_ONE`,
    /// JA's saber glow and core), unlit, no depth writes.
    AddOne,
    /// Transparent pass, alpha-blended by the texture's alpha times the
    /// vertex alpha and tinted by the vertex colour (Quake 3 `blendFunc
    /// GL_SRC_ALPHA GL_ONE_MINUS_SRC_ALPHA` with `rgbGen vertex`, which
    /// brings `alphaGen vertex`: JA's sprites that fade by alpha), unlit,
    /// no depth writes.
    BlendVertex,
    /// Transparent pass, `src × src alpha + dst`: KOTOR's `lighten`
    /// particles, white flipbooks whose shape is their alpha, tinted and
    /// faded by the vertex colour and alpha; unlit, no depth writes. (A
    /// max blend left the character sheet's red fog far darker than the
    /// game's.)
    Lighten,
    /// Transparent pass, `src × dst + dst × src` (Quake 3 `blendFunc
    /// GL_DST_COLOR GL_SRC_COLOR`: JA's saber burn marks), unlit, no depth
    /// writes: twice the texture times what is behind, on the encoded
    /// values as the game's framebuffer had them.
    Modulate,
}
impl Surface {
    pub const ALL: [Surface; 10] = [
        Surface::Opaque,
        Surface::OpaqueAlpha,
        Surface::OpaqueEnvMasked,
        Surface::Cutout,
        Surface::Blend,
        Surface::Additive,
        Surface::AddOne,
        Surface::BlendVertex,
        Surface::Lighten,
        Surface::Modulate,
    ];
    /// Whether its texture's alpha cuts holes in it (a grate, a railing,
    /// foliage, alpha-cut hair): one of the opaque pass's surfaces drawn
    /// through its alpha.
    pub fn is_cut(self) -> bool {
        todo!()
    }
    /// Whether it is one of the opaque pass's surfaces, which write depth,
    /// whether or not they blend by their alpha.
    pub fn is_opaque(self) -> bool {
        todo!()
    }
    pub fn name(self) -> &'static str {
        todo!()
    }
    pub fn from_name(name: &str) -> Option<Surface> {
        todo!()
    }
}
/// A mesh's surface from its transparency hint and the facts of the
/// textures that loaded (diffuse and lightmap), as xoreos combines them,
/// but for alpha: the diffuse's alpha is coverage (and `alphamean` not 1),
/// whatever the lightmap's; a lightmap's own only when no diffuse loaded
/// (Manaan's `m26mg_01a`, as before). xoreos asks every texture for alpha, so a
/// lightmap (never with alpha) made a lightmapped mesh opaque; the game
/// cuts it out by its diffuse (High Quality Skyboxes II's Taris building
/// cards, `m02aa_10b`, lightmapped planes whose DXT5 hides a black field and
/// the author's mark). Decal only when every texture is one; additive when any texture says so, with
/// alpha or without, as KOTOR's executable reads a texture's TXI (xoreos
/// only without). KOTOR meshes always carry a hint. A hint above 1 makes a
/// mesh transparent when its texture has alpha, and so does a decal. A
/// skinned mesh (`skinned`) is not made transparent by its hint. A
/// character's skin is one closed mesh that a draw without depth shows
/// through itself (TSL's `pfhc06` carries 2 on its whole head, and its mouth
/// and nose showed through its face), so it blends with the depth kept
/// (`OpaqueAlpha`). Hint 1 does not either: TSL's heads carry it on the
/// whole face (`head_geo`, its hair 2), which drawn without depth showed its
/// mouth and eye sockets through it; as reone has it, the texture's alpha
/// decides (`OpaqueAlpha`), the depth kept. Deviation: an additive mesh without a hint is drawn in
/// the transparent pass too (xoreos draws it in the opaque pass, in object
/// order); the coverage report counts them. A bump-mapped texture's alpha
/// is its bump's mask, not coverage: opaque, as reone has it (xoreos ignores the bump map and
/// blends by it, so the Hutts and the rancor showed through); reone still
/// discards its alpha-0 texels, which would leave pinholes, so none are.
/// A punch-through diffuse with alpha is cut out (`Cutout`), as KOTOR's
/// executable draws it: the Wookiees' fur. Blended, its faint edges wrote
/// depth and hid the parts of the body drawn after them.
pub fn surface(
    (hint, skinned): (u32, bool),
    mesh_alpha: f32,
    (diffuse, loaded): (Option<&TextureFacts>, &[&TextureFacts]),
) -> Surface {
    todo!()
}
/// Like [`surface`], choosing water blending by lighting mode: under Classic,
/// `wateralpha >= 1.0` textures draw as blended water (matching `main`), while
/// under Enhanced they remain opaque so reflections and shore SDFs work.
pub fn surface_for_lighting(
    (hint, skinned): (u32, bool),
    mesh_alpha: f32,
    (diffuse, loaded): (Option<&TextureFacts>, &[&TextureFacts]),
    enhanced: bool,
) -> Surface {
    todo!()
}
/// A mesh's self-illumination as the games light it. A mesh whose diffuse
/// texture's TXI says `decal 1` glows at full light, whatever the model
/// gives it. KOTOR 2's executable sets the emitted colour of such a mesh
/// to white when it sets up the mesh's material. So a decal is drawn at its
/// texture's own colours, in a dark place too (a mod's glowing blade
/// texture, `decal 1` with `envmaptexture`).
pub fn decal_glow(self_illum: [f32; 3], diffuse: Option<&TextureFacts>) -> [f32; 3] {
    todo!()
}
/// A diffuse texture drawn as water (`OdysseyMaterial::water`): its TXI's
/// `wateralpha` below 1 and the bump map it names, when it also names an env map.
pub fn water(diffuse: Option<&TextureFacts>) -> Option<(f32, &str)> {
    todo!()
}
/// Like [`water`], accepting `wateralpha >= 1.0` under Classic lighting so
/// ocean/water surfaces (`LMA_ocean`, `LUN_water01..03`, `LUZ_water02`,
/// `TEL_water01`) keep their bump-map ripples exactly as on `main`.
pub fn water_for_lighting(
    diffuse: Option<&TextureFacts>,
    enhanced: bool,
) -> Option<(f32, &str)> {
    todo!()
}
/// Painted ocean/sea texture names that ship without `wateralpha` TXIs
/// (such as Lehon's `lun_sea01..02` and Manaan's `lma_sea01..06`, `lma_ocean2`),
/// excluding unrelated props/creatures (`lma_seat01`, `c_seabeast01`, `lun_waves`).
fn is_painted_sea_name(name: &str) -> bool {
    todo!()
}
/// Opaque ocean/water surfaces (`wateralpha >= 1.0` with bump + envmap, e.g.
/// Lehon `lun_water01..03`, Manaan `lma_ocean`, or painted ocean meshes like
/// `lun_sea01` / `lma_ocean2` that sit above or replace them).
pub fn is_opaque_water(texture: Option<&str>, diffuse: Option<&TextureFacts>) -> bool {
    todo!()
}
/// Shoreline transition textures with static shallow water painted on top of
/// wet sand or spanning the waterline (Lehon's `lun_sand02` and Telos's
/// `tel_sand02`), shaded by `water_modern` on the turquoise water portion in
/// Enhanced mode so ocean swells reach the beach.
///
/// `tel_sand02` is only used on Telos's floating shallow-water bridge mesh
/// (`231teld` `Box12`), so it matches even if a texture mod replaces it
/// without an alpha channel.
pub fn is_shore_water(texture: Option<&str>, diffuse: Option<&TextureFacts>) -> bool {
    todo!()
}
/// Legacy flat shoreline wave-sprite emitter textures (`lun_waves`,
/// `lma_waves*`, `lda_waves*`), suppressed in Enhanced Modern Water mode.
pub fn is_legacy_wave_emitter(texture: &str) -> bool {
    todo!()
}
/// Whether a mesh is drawn, given whether it is part of a room, whether it
/// names a diffuse texture and a lightmap, and whether each of them loaded.
/// A room's mesh that names neither (its diffuse is `NULL`) is drawn
/// untextured in its material's colours. KOTOR 2's executable draws such a
/// mesh on its flat path, because its trimesh draw never asks for a
/// texture. The Ebon Hawk's rooms lie over such a plane. With the plane left
/// out, the hyperspace sky showed blue through the seams of the floor (issue
/// 441). Such a mesh that casts shadows (`shadow`) is not drawn: it is a
/// shadow caster, not a surface. Each room of the Dantooine enclave has one,
/// a box around the room whose faces look in. Drawn, its lid hid the sky
/// above the council chamber's round opening, where the original game shows
/// the sky. The Ebon Hawk's plane casts no shadow. A mesh that names a
/// texture of which none loaded is not drawn, as xoreos loads textures. An
/// untextured mesh of a creature, a placeable or a door is not drawn either,
/// a kjk choice until the original is compared.
pub fn mesh_drawn(
    (room, shadow): (bool, bool),
    (texture_named, texture_loaded): (bool, bool),
    (lightmap_named, lightmap_loaded): (bool, bool),
) -> bool {
    todo!()
}
/// A weapon's surface, as kjk draws it (`rules::weapons_in_hand::look::SOLID`):
/// a texture with alpha that no TXI gives a meaning to (no env map, bump
/// map, blending, decal or animation) is drawn solid. A kjk choice, not
/// KOTOR's: its executable blends such a mesh by its alpha over what is
/// behind it, and mods that leave out their TXIs (High Quality Blasters,
/// whose alpha is an env-map mask) showed the world through their guns
/// (issue 171). Any other surface, and every surface of a model that is not
/// a weapon (`weapon`), is `surface` unchanged.
pub fn weapon_surface(
    surface: Surface,
    loaded: &[&TextureFacts],
    weapon: bool,
) -> Surface {
    todo!()
}
/// A creature's body or head (`worn`: its appearance asks for an env map,
/// `viewer::WornEnvMap`) drawn as kjk draws it (`rules::creatures::look::SOLID`):
/// a texture with alpha that no TXI gives a meaning to is drawn solid, in an
/// area with no env map for the alpha to mask. A kjk choice, not KOTOR's:
/// its executable sets no env map on such a creature and blends by the
/// alpha. Blended, the alpha (an env map's mask, mostly 0.85 to 1) kept the
/// motion proxy (`PROXY_SOLID`) from writing depth and motion there, and
/// under a temporal resolve the world behind showed through the creature
/// as it moved (Bastila's shoulders in the Taris Sith base). A mesh asking
/// to be transparent (`hint`, its transparency hint) keeps its surface, a
/// texture whose alpha is zero everywhere stays invisible, and so does any
/// other model.
pub fn worn_surface(
    surface: Surface,
    loaded: &[&TextureFacts],
    worn: bool,
    hint: u32,
) -> Surface {
    todo!()
}
/// `surface` drawn solid when `solid` and it blends by a texture alpha that
/// no TXI gives a meaning to (no env map, bump map, blending, decal or
/// animation), unless every texel is completely transparent (`all_transparent`).
fn solid_if_untold(surface: Surface, loaded: &[&TextureFacts], solid: bool) -> Surface {
    todo!()
}
/// Whether `model` is a weapon's: every weapon model the games' items name
/// (`baseitems.2da` `defaultmodel`, a variation added) begins `w_`.
pub fn is_weapon_model(model: &str) -> bool {
    todo!()
}
#[derive(Clone, Copy, Debug, ShaderType)]
pub struct OdysseyParams {
    /// Multiplies the diffuse; stored values, not linear.
    pub tint: Vec4,
    /// The w part is `ROOM_GLOW` on a prop whose glow stands in for the
    /// room's light, and 1 on every other material.
    pub self_illum: Vec4,
    pub ambient: Vec4,
    pub diffuse: Vec4,
    pub world_ambient: Vec4,
    pub fog_color: Vec4,
    /// x: where the fog begins, y: where it is whole (eye distance).
    pub fog_range: Vec4,
    /// Added to the diffuse UVs (`animateuv`).
    pub uv_offset: Vec2,
    pub flags: u32,
    /// Its slot of `ANIMATED` (`Animated`); 0 for none.
    pub slot: u32,
    /// x: what the colour is multiplied by under the options' Enhanced
    /// lighting. It is 1 on everything but the effects that glow, such as
    /// a lightsaber's blade (`OdysseyMaterial::glowing`). y: how strongly
    /// a bump map bends the light. z: 1 when the particles' vertex colours
    /// hold the room's light (`OdysseyMaterial::room_lit`), else 0.
    pub glow: Vec4,
}
/// An Odyssey mesh's material. Its bind group is made by hand
/// (`AsBindGroup` below). It binds what `OdysseyBound` binds. When the
/// structures are available (`ray_structures::available`), it also binds
/// the scene's acceleration structure and the numbers of the merged
/// placeables' and doors' geometries.
#[derive(Asset, TypePath, Clone, Debug)]
pub struct OdysseyMaterial {
    pub params: OdysseyParams,
    pub base: Option<Handle<Image>>,
    pub lightmap: Option<Handle<Image>>,
    /// A cube map. KOTOR's env-mapped surfaces add it, weighted by one minus
    /// the diffuse alpha (xoreos and reone both add it, `color += envmap × (1 − a)`).
    pub envmap: Option<Handle<Image>>,
    /// The lights it is lit by: `AREA_LIGHTS` unless set.
    pub lights: Handle<ShaderBuffer>,
    /// The characters casting shadows now, and their capsules
    /// (`shadows::AREA_SHADOWS`).
    pub shadows: Handle<ShaderBuffer>,
    /// The placeables' boxes (`shadows::AREA_BOXES`).
    pub boxes: Handle<ShaderBuffer>,
    /// The animated materials' slots (`ANIMATED`).
    pub animated: Handle<ShaderBuffer>,
    /// An emitter's particles, four `GpuParticle` vertices a quad, which
    /// place its mesh's vertices by their index (`model_fx::Spray`):
    /// written in place each frame, where a mesh written anew is freed and
    /// allocated again on the GPU. `NO_PARTICLES` for the rest.
    pub particles: Handle<ShaderBuffer>,
    /// A flat env map, sphere-mapped (`sphere_envmap`), where `envmap` is
    /// none.
    pub sphere_envmap: Option<Handle<Image>>,
    /// The shadow tiles' atlas (`shadow_tiles::ATLAS`), a layer for the
    /// characters' tiles and one for the placeables', read through a
    /// comparison sampler.
    pub shadow_tiles: Option<Handle<Image>>,
    /// The light probes' light of each placed model
    /// (`light_probes::AREA_PROBES`). Only `odyssey.wesl` reads it.
    pub probes: Handle<ShaderBuffer>,
    /// Bump heightmap or RGB tangent normal map (`HAS_BUMPMAP` / `HAS_NORMAL_MAP`).
    pub bump_normal: Option<Handle<Image>>,
    /// Companion PBR map (`_rm`: R=roughness, G=metalness, B=cavity; `HAS_PBR_RM`).
    pub pbr_rm: Option<Handle<Image>>,
    /// Companion dominant incident light direction map (`.dir.png`; `HAS_DIR_LIGHTMAP`).
    pub dir_lightmap: Option<Handle<Image>>,
    /// Its glow map, height map and paint coat (`material_maps`), when its
    /// texture has any of them. A material without them binds what
    /// `OdysseyBound` binds and nothing more. Boxed, so a material without
    /// them is one pointer larger, not the size of the maps.
    pub maps: Option<Box<MaterialMaps>>,
    /// The weather of its area's look file (`WeatherBound`), when that file
    /// sets the area's fog or rain. None in every other area. Boxed, as the
    /// maps are.
    pub weather: Option<Box<WeatherParams>>,
    /// A floor face of a texture the area's ground takes over
    /// (`ground`, `GroundBound`), drawn under Enhanced lighting only.
    pub ground: bool,
    /// With `ground`: a rock wall face (`surface_walls`), drawn by the
    /// ground's path with the rock's params and pictures.
    pub wall: bool,
    /// Its tint's colour is multiplied by the colour of its `ANIMATED` slot
    /// (`Animated::tint`), such as a look file's steam puff lit by the fog
    /// grid's lamps (`SLOT_TINT`).
    pub slot_tint: bool,
    pub surface: Surface,
    /// Its back faces are not drawn (reone and xoreos cull a KOTOR mesh's
    /// back faces, a decal texture's excepted): a camera behind a wall or
    /// under a floor sees through it, or inside a character's head through
    /// it. Set for every model's mesh but decals (`scene`); effects' cards
    /// and particles are drawn from both sides.
    pub culled: bool,
    /// Its front and back faces are drawn at alphas of their own
    /// (`GpuAnimated::sides`), and either side may be left out. Only a
    /// shield bubble round the main character has it (`fx_model::Drawing::
    /// sides`). A shader that may leave a side out discards, which costs
    /// the early depth test, so no other surface takes that shader.
    pub sided: bool,
    /// An emitter's particles, and their place among their model's
    /// emitters: drawn after every other surface, in that order
    /// (`EMITTERS_LAST`).
    pub emitted: Option<u32>,
    /// Where a blended opaque surface (`OpaqueAlpha`) sorts among the
    /// others. A room's mesh has a rank from 0 to 1, which is the share of
    /// its texture that is not opaque. Every other model's mesh has
    /// `OBJECTS_RANK`.
    /// KOTOR draws the textures with the least alpha last, so a patch of
    /// sand cut out by its alpha lies over the ground it sits on, and not
    /// the other way round (`depth_bias`).
    pub rank: f32,
    /// A motion proxy's (`motion_only`).
    pub motion_only: bool,
    /// A planar dismemberment wound cross-section cap (`wound_cap`).
    pub wound_cap: bool,
    /// First-person near-eye body cutout (`NEAR_CUT` shader def, enabled only
    /// on the local player's body meshes while in first person so all other
    /// opaque meshes compile without `discard` and keep hardware Early-Z).
    pub near_cut: bool,
    pub listed_quads: bool,
    /// How the mesh is drawn while its alpha is below 1 and while it is 1,
    /// for a mesh whose alpha a clip keys (`Looks`). `None` for the rest.
    pub looks: Option<Looks>,
    /// Drawn over everything already on its camera's target: it neither
    /// tests nor writes depth. The quads of the cameras that draw over the
    /// world (the HUD, the loading screen, a movie, the fade) are, so that
    /// those cameras can keep the world's depth for ReShade (`reshade`).
    pub on_top: bool,
}
/// What a surface changes in a material: the surface, the shader flags and
/// the fog, which only the opaque pass takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub surface: Surface,
    flags: u32,
    fog_color: Vec4,
    fog_range: Vec4,
}
impl Look {
    fn of(material: &OdysseyMaterial) -> Look {
        todo!()
    }
}
/// A mesh's two looks: blended while its alpha is below 1 (`faded`) and
/// drawn with its opaque surface while it is 1 (`whole`). KOTOR's
/// executable blends a mesh only while its alpha is below 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Looks {
    pub faded: Look,
    pub whole: Look,
}
/// What `OdysseyMaterial` binds, as Bevy's derive makes it. Bevy's derive
/// has no attribute for an acceleration structure, so the material makes
/// its own bind group from this one's and adds the structure to it.
///
/// Only the lists a vertex stage reads are bound to the vertex stage. Metal
/// gives a stage a fixed number of buffer slots, and the vertex stage
/// shares them with the mesh's vertex buffers.
#[derive(AsBindGroup)]
pub struct OdysseyBound {
    #[uniform(0)]
    params: OdysseyParams,
    #[texture(1)]
    #[sampler(2)]
    base: Option<Handle<Image>>,
    #[texture(3)]
    #[sampler(4)]
    lightmap: Option<Handle<Image>>,
    #[texture(5, dimension = "cube")]
    #[sampler(6)]
    envmap: Option<Handle<Image>>,
    #[storage(7, read_only, visibility(fragment))]
    lights: Handle<ShaderBuffer>,
    #[storage(8, read_only, visibility(fragment))]
    shadows: Handle<ShaderBuffer>,
    #[storage(13, read_only, visibility(fragment))]
    boxes: Handle<ShaderBuffer>,
    #[storage(9, read_only, visibility(fragment))]
    animated: Handle<ShaderBuffer>,
    #[storage(10, read_only)]
    particles: Handle<ShaderBuffer>,
    #[texture(11)]
    #[sampler(12)]
    sphere_envmap: Option<Handle<Image>>,
    #[texture(14, sample_type = "depth", dimension = "2d_array")]
    #[sampler(15, sampler_type = "comparison")]
    shadow_tiles: Option<Handle<Image>>,
    #[storage(16, read_only, visibility(fragment))]
    probes: Handle<ShaderBuffer>,
    #[storage(19, read_only, visibility(vertex))]
    sway: Handle<ShaderBuffer>,
    /// The fitted lights' grid (`fitted_lights::grid_handle`). Only the fragment
    /// stage reads it. Metal gives a vertex stage 31 buffer slots, and one
    /// more buffer seen by the vertex stage left the prepass's vertex
    /// buffers no slot, so no pipeline built on a Mac.
    #[storage(20, read_only, visibility(fragment))]
    fitted: Handle<ShaderBuffer>,
    #[texture(21, visibility(fragment))]
    bump_normal: Option<Handle<Image>>,
    #[texture(22, visibility(fragment))]
    pbr_rm: Option<Handle<Image>>,
    #[texture(23, visibility(fragment))]
    dir_lightmap: Option<Handle<Image>>,
    #[texture(24, visibility(fragment))]
    #[sampler(25, visibility(fragment))]
    water_spectrum: Handle<Image>,
    #[texture(26, visibility(fragment))]
    water_foam: Handle<Image>,
    #[texture(27, visibility(fragment))]
    #[sampler(28, visibility(fragment))]
    water_sdf: Handle<Image>,
    #[storage(29, read_only, visibility(fragment))]
    water_sdf_params: Handle<ShaderBuffer>,
}
/// What a material with a glow map, a height map or a paint coat binds
/// besides `OdysseyBound` (`OdysseyMaterial::maps`). Its bindings are in
/// the layout of such a material alone (`extended`).
#[derive(AsBindGroup)]
pub struct MapsBound {
    #[uniform(32)]
    params: MapParams,
    #[texture(33)]
    emissive: Option<Handle<Image>>,
    #[texture(34)]
    height: Option<Handle<Image>>,
    #[texture(35)]
    height_aux: Option<Handle<Image>>,
}
/// What a material of an area whose look file sets its fog or its rain
/// binds besides `OdysseyBound` (`OdysseyMaterial::weather`). Its bindings
/// are in the layout of such a material alone (`extended`).
#[derive(AsBindGroup)]
pub struct WeatherBound {
    #[uniform(36)]
    params: WeatherParams,
    #[texture(37, filterable = false)]
    rain_map: Handle<Image>,
    #[storage(38, read_only)]
    rain_map_params: Handle<ShaderBuffer>,
    #[texture(40)]
    #[sampler(41)]
    puddle_map: Handle<Image>,
}
/// What a floor face the area's ground takes over binds besides
/// `OdysseyBound` (`OdysseyMaterial::ground`): the area's mask and its
/// params. Its bindings are in the layout of such a material alone
/// (`extended`).
#[derive(AsBindGroup)]
pub struct GroundBound {
    #[texture(39)]
    #[sampler(40)]
    mask: Handle<Image>,
    #[storage(41, read_only)]
    params: Handle<ShaderBuffer>,
    #[texture(42, dimension = "2d_array")]
    #[sampler(43)]
    surfaces: Handle<Image>,
    #[texture(44, dimension = "2d_array")]
    surfaces_pbr: Handle<Image>,
    #[texture(45, dimension = "2d_array")]
    cover: Handle<Image>,
    #[texture(46, dimension = "2d_array")]
    cover_data: Handle<Image>,
}
/// How an area's weather draws on a material (`odyssey.wesl`'s
/// `WeatherParams`), from its look file (`look_file::AreaLook`).
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub struct WeatherParams {
    /// x: how much of a floor under open sky the puddles cover, from 0 to
    /// 1, on a room's floor only. y: the least roughness of a room's floor
    /// where no puddle lies, 0 to keep its own. z: how dense the fog of low
    /// ground is, 0 without it. w: the height in Bevy's Y, metres, where
    /// that fog starts.
    pub area: Vec4,
    /// How rain wets the surface: x how wet, from 0 (dry) to 1, y the share
    /// of its colour a porous surface keeps, z how bright the lights'
    /// highlights on the water film are, w how strongly water runs down in
    /// streaks.
    pub wet: Vec4,
    /// The rain falling on it: x how much, 1 in heavy rain and 2.5 in a
    /// downpour, which sets how many drops ring the puddles, y 1 where the
    /// look file has rain.
    pub rain: Vec4,
    /// xyz: where the fog of low ground thins over the far sky, and the
    /// most fog that sky keeps (`look_file::AreaLook::sky_fog`). w: how far
    /// from the floor's height puddles still form, 0 at any height.
    pub sky: Vec4,
}
impl WeatherParams {
    /// Whether it wets the surface or fills puddles on it.
    fn wets(&self) -> bool {
        todo!()
    }
}
/// The layout of a material with maps, with weather, or with both:
/// `material`'s, the material layout every other material has, with
/// `MapsBound`'s, `WeatherBound`'s and `GroundBound`'s bindings added.
fn extended(
    material: &BindGroupLayoutDescriptor,
    maps: bool,
    weather: bool,
    ground: bool,
) -> BindGroupLayoutDescriptor {
    todo!()
}
/// `GroundBound`'s bindings, read by the fragment stage alone.
fn ground_entries() -> [BindGroupLayoutEntry; 8] {
    todo!()
}
/// `MapsBound`'s bindings, read by the fragment stage alone.
fn maps_entries() -> [BindGroupLayoutEntry; 4] {
    todo!()
}
/// The binding of the rain map's sampler (`odyssey.wesl`'s
/// `rain_map_sampler`), which `as_bind_group` adds to `WeatherBound`'s.
const RAIN_MAP_SAMPLER_BINDING: u32 = 39;
/// The rain map's sampler: nearest, so it does not filter.
fn rain_map_sampler(device: &RenderDevice) -> Sampler {
    todo!()
}
/// `WeatherBound`'s bindings, read by the fragment stage alone.
fn weather_entries() -> [BindGroupLayoutEntry; 6] {
    todo!()
}
/// The binding of the scene's acceleration structure (`odyssey.wesl`'s
/// `scene_rays`, `ray_structures`).
const RAYS_BINDING: u32 = 17;
/// The binding of the numbers of the merged placeables' and doors'
/// geometries (`odyssey.wesl`'s `ray_numbers`, `RayStructures::numbers`).
const NUMBERS_BINDING: u32 = 18;
/// The binding of Phase 6 live DDGI diffuse GI probe volume (`odyssey.wesl`'s `ddgi`).
const DDGI_BINDING: u32 = 30;
/// The binding of Phase 6 live ReSTIR DI half-res direct lighting grid (`odyssey.wesl`'s `rt_direct`).
const RT_DIRECT_BINDING: u32 = 31;
impl OdysseyMaterial {
    /// The texture and the alpha at or under which the scene draws nothing
    /// of this surface, if its alpha cuts holes in it (`Surface::is_cut`):
    /// under its punch-through cut (`PUNCH_THROUGH_CUT`) or at alpha 0. The
    /// target glow's mask cuts its copies the same way (`target_glow`).
    pub fn alpha_cut(&self) -> Option<(Handle<Image>, f32)> {
        todo!()
    }
}
impl OdysseyMaterial {
    fn bound(&self) -> OdysseyBound {
        todo!()
    }
}
impl OdysseyMaterial {
    fn maps_bound(&self) -> Option<MapsBound> {
        todo!()
    }
    fn ground_bound(&self) -> Option<GroundBound> {
        todo!()
    }
    fn weather_bound(&self) -> Option<WeatherBound> {
        todo!()
    }
}
/// The bindings a `BindGroupBuilder` collected, as a `PreparedBindGroup`
/// keeps them. Bevy's own conversion (`into_binding_resources`) is private
/// to Bevy, so this does the same.
///
/// A shader buffer is kept as the buffer it is on the card now, not as its
/// handle. Bevy 0.20 makes a bind group anew from these bindings alone when
/// a shader buffer it binds is made anew, and the four bindings that
/// `as_bind_group` adds for ray queries are not among them. A bind group
/// with no handle in its bindings is never made anew, so the material keeps
/// the buffers it was prepared with, as it did on Bevy 0.19.
pub(crate) fn owned_bindings(
    builder: BindGroupBuilder,
    shader_buffers: &RenderAssets<GpuShaderBuffer>,
) -> BindingResources {
    todo!()
}
/// With the structures not available, the bind group is `OdysseyBound`'s
/// alone, made as Bevy makes a derived one. With them available, Bevy's
/// bind groups cannot hold an acceleration structure, so the material makes
/// its bind group itself (`as_bind_group`). Its layout has the structure at
/// `RAYS_BINDING` and the numbers of the merged placeables' and doors'
/// geometries at `NUMBERS_BINDING`.
impl AsBindGroup for OdysseyMaterial {
    type Data = OdysseyKey;
    type Param = (
        <OdysseyBound as AsBindGroup>::Param,
        Option<SRes<crate::ray_structures::RayStructures>>,
        Option<SRes<crate::rt_gi::RtGiResources>>,
        Option<SRes<crate::rt_direct::RtDirectResources>>,
    );
    fn label() -> &'static str {
        todo!()
    }
    fn bind_group_data(&self) -> OdysseyKey {
        todo!()
    }
    fn build_bind_group(
        &self,
        layout: &BindGroupLayout,
        device: &RenderDevice,
        param: &mut SystemParamItem<'_, '_, Self::Param>,
        force_no_bindless: bool,
        output: &mut BindGroupBuilder,
    ) -> Result<(), AsBindGroupError> {
        todo!()
    }
    fn as_bind_group(
        &self,
        layout_descriptor: &BindGroupLayoutDescriptor,
        device: &RenderDevice,
        cache: &PipelineCache,
        fallback_buffer: &FallbackBuffer,
        shader_buffers: &RenderAssets<GpuShaderBuffer>,
        param: &mut SystemParamItem<'_, '_, Self::Param>,
    ) -> Result<PreparedBindGroup, AsBindGroupError> {
        todo!()
    }
    fn bind_group_layout_entries(
        device: &RenderDevice,
        force_no_bindless: bool,
    ) -> Vec<BindGroupLayoutEntry> {
        todo!()
    }
}
impl OdysseyMaterial {
    /// Drawn added (`src + dst`), unlit, by its alpha (a clip fades it): a
    /// glow card a clip keys (the swoop's thruster cards, its start lights'
    /// flares). reone adds such a texture's colour, its alpha taken from
    /// its brightness, which comes to the same; the texture's own alpha is
    /// not coverage here.
    pub fn faded_additive(mut self) -> OdysseyMaterial {
        todo!()
    }
    /// Drawn whole, unblended and unlit, where its texture's alpha (times
    /// the vertex alpha) is above nothing: KOTOR's punch-through particles,
    /// which its executable draws with blending off and its alpha test at
    /// its default (`GL_GREATER`, 0).
    pub fn punch_through(mut self) -> OdysseyMaterial {
        todo!()
    }
    /// Whether its particles' vertex colours hold the room's light
    /// (`particle_light`). Such particles skip the shader's tint by the
    /// area's flat ambient (`odyssey.wesl`), which would light them a
    /// second time. It is the glow's z part, 1 or 0.
    pub fn room_lit(&mut self, on: bool) {
        todo!()
    }
    /// Its texture's hue replaced by `colour`, its light and white kept: each
    /// texel's whitest part (its least channel) stays white, the rest of
    /// its brightness takes `colour`. A JA blade in a colour JA has none of
    /// (TSL's silver, cyan, viridian, bronze), coloured by KOTOR's own blade
    /// texture (`weapons::own_colour`).
    pub fn recoloured(mut self, colour: [f32; 3]) -> OdysseyMaterial {
        todo!()
    }
    /// A prop whose glow stands in for the room's light (`ROOM_GLOW`). A
    /// prop whose lightmap stands in for it (`project_props`, under a bake)
    /// has that lightmap shown as a room's: the baked view shows it at the
    /// level a room's baked lightmap shows (`ROOM_LIGHTMAP`).
    pub fn room_glow(mut self, stands_in: bool) -> OdysseyMaterial {
        todo!()
    }
    /// A room's lamp that shines although the files do not set it to glow
    /// (`LAMP_TEXELS`).
    pub fn lamp_texels(mut self, lamp: bool) -> OdysseyMaterial {
        todo!()
    }
    /// A placeable's mesh whose vertex colours hold its baked light
    /// (`VERTEX_LIGHT`).
    pub fn vertex_light(mut self, baked: bool) -> OdysseyMaterial {
        todo!()
    }
    /// The diffuse texture has no alpha (a DXT1, an RGB image): it is taken
    /// as 1, so a DXT1 kept in blocks samples its transparent texel as the
    /// games drew it, opaque black.
    pub fn opaque_texture(mut self, opaque: bool) -> OdysseyMaterial {
        todo!()
    }
    /// The mesh's lightmap holds linear HDR radiance (`.klm`), not gamma 2.2
    /// half-gain stored values.
    pub fn linear_lightmap(mut self, linear: bool) -> OdysseyMaterial {
        todo!()
    }
    /// Attaches a bump heightmap or RGB tangent-space normal map to a non-water mesh.
    pub fn bump_map(
        mut self,
        map: Option<Handle<Image>>,
        is_normal_map: bool,
        scale: f32,
    ) -> OdysseyMaterial {
        todo!()
    }
    /// Attaches a companion PBR roughness/metalness/cavity texture (`_rm`).
    pub fn pbr_rm(mut self, map: Option<Handle<Image>>) -> OdysseyMaterial {
        todo!()
    }
    /// Attaches a glow map, a height map or a paint coat
    /// (`material_maps::MaterialMaps`). A material given none of them stays
    /// as it was.
    pub fn maps(mut self, maps: Option<MaterialMaps>) -> OdysseyMaterial {
        todo!()
    }
    /// Draws it as a floor face the area's ground takes over
    /// (`GroundBound`), or as before.
    pub fn ground(mut self, ground: bool) -> OdysseyMaterial {
        todo!()
    }
    /// Draws it as a rock wall face (`surface_walls`) through the ground's
    /// path, or as before.
    pub fn wall(mut self, wall: bool) -> OdysseyMaterial {
        todo!()
    }
    /// Draws it with its area's weather (`WeatherBound`), or as before with
    /// none.
    pub fn weather(mut self, weather: Option<WeatherParams>) -> OdysseyMaterial {
        todo!()
    }
    /// Attaches a baked directional GI companion lightmap (`.dir.png`).
    pub fn dir_lightmap(mut self, map: Option<Handle<Image>>) -> OdysseyMaterial {
        todo!()
    }
    pub fn new(
        tint: Vec4,
        base: Option<Handle<Image>>,
        lightmap: Option<Handle<Image>>,
        envmap: Option<Handle<Image>>,
        surface: Surface,
        lighting: &Lighting,
        area: &AreaLight,
    ) -> OdysseyMaterial {
        todo!()
    }
    /// Its looks when its alpha is keyed (`Looks`): `whole` the same mesh's
    /// material made with its opaque surface, the material itself blended.
    /// A mesh whose own alpha is below 1 is made blended (`surface`), but a
    /// clip can key it up to 1: the Star Forge captives' drained bodies
    /// (`plc_endcorps`'s `torso2` and `torso01`, issue 408).
    pub fn whole_as(mut self, whole: &OdysseyMaterial) -> OdysseyMaterial {
        todo!()
    }
    /// Its looks for a mesh that is opaque at rest and whose alpha a clip
    /// keys: the material as it is while whole, and blended, the rest kept,
    /// while faded. Its own looks (`whole_as`) if it has them; `None` for a
    /// surface that is neither.
    pub fn keyed_looks(&self) -> Option<Looks> {
        todo!()
    }
    /// Its surface, flags and fog drawn whole (`whole`) or faded by
    /// `looks`: the flags the two looks differ in are taken from the look,
    /// and any other flag set on it is kept.
    fn with_look(&self, looks: &Looks, whole: bool) -> (Surface, u32, Vec4, Vec4) {
        todo!()
    }
    /// Whether it is drawn otherwise than `with_look` has it.
    pub fn wants_look(&self, looks: &Looks, whole: bool) -> bool {
        todo!()
    }
    /// Drawn whole (`whole`) or faded by `looks` (`with_look`).
    pub fn show_look(&mut self, looks: &Looks, whole: bool) {
        todo!()
    }
    /// Env-mapped by a flat texture rather than a cube map: KOTOR's
    /// executable sphere-maps an env map that is not a cube (fixed-function
    /// sphere-map texture coordinates), the texture's alpha its mask as a
    /// cube's.
    pub fn sphere_envmap(mut self, envmap: Option<Handle<Image>>) -> OdysseyMaterial {
        todo!()
    }
    /// The same light on no surface of its own: opaque, untextured, without
    /// its glow, and in its vertices' colours (a wound's cap, lit as the body
    /// it is cut from).
    pub fn bare(mut self) -> OdysseyMaterial {
        todo!()
    }
    /// The same as another surface, with the flags `new` gives that surface
    /// (the pipeline warm-up's stand-ins: `warmup`).
    pub fn as_surface(mut self, surface: Surface) -> OdysseyMaterial {
        todo!()
    }
    /// The same, discarding alpha 0 or not (`DISCARD_ZERO_ALPHA`), whatever
    /// its surface. A faded look keeps the flag of the surface it fades, so
    /// a blended surface can discard too (the pipeline warm-up's stand-ins:
    /// `warmup`).
    pub fn cutting(mut self, cut: bool) -> OdysseyMaterial {
        todo!()
    }
    /// The same surface as a motion proxy's (`motion_proxy`): drawn only
    /// into the camera's prepass, its depth and motion where the surface is
    /// solid (`PROXY_SOLID`), and nowhere else.
    /// Marks this bare material as a procedural planar wound cross-section cap
    /// (`WOUND_CAP` in `odyssey.wesl`): `heat` in `0.0..=1.0`, `kind` in
    /// `0=SaberFlesh, 1=SaberMetal, 2=BladeFlesh, 3=BladeMetal`.
    pub fn wound_cap(mut self, heat: f32, kind: f32) -> OdysseyMaterial {
        todo!()
    }
    /// Two-sided sliced body material with dark charred backface lining so
    /// hollow armor shells, droid plates, and open robes are never see-through.
    pub fn sliced_body(mut self) -> OdysseyMaterial {
        todo!()
    }
    pub fn motion_only(mut self) -> OdysseyMaterial {
        todo!()
    }
    /// The same material, `glow` times as bright under the options'
    /// Enhanced lighting. Above 1 it passes white there, and bloom spreads
    /// what is above white (`rolloff`). Under Classic lighting it changes
    /// nothing.
    pub fn glowing(mut self, glow: f32) -> OdysseyMaterial {
        todo!()
    }
    /// Disables Phase 5 soft-particle depth fading (for linked beams / laser
    /// sights that must reach cleanly to their impact point).
    pub fn no_soft_fade(mut self) -> OdysseyMaterial {
        todo!()
    }
    /// Marks this material as an overlay/fade layer drawn over the world,
    /// keeping stored gamma-encoded values.
    pub fn set_on_top(&mut self) {
        todo!()
    }
    /// Unlit and immune to shadow maps, dynamic casters, probe dimming, and
    /// lamp shading (for self-luminous 3D lightsaber cores).
    pub fn unlit_unshadowed(mut self) -> OdysseyMaterial {
        todo!()
    }
    pub fn is_unlit_unshadowed(&self) -> bool {
        todo!()
    }
    /// The fields of this material that affect render pipeline specialization.
    pub(crate) fn warmup_spec(&self) -> WarmupSpec {
        todo!()
    }
    pub(crate) fn has_discard_zero_alpha(&self) -> bool {
        todo!()
    }
    #[cfg(feature = "probes")]
    pub(crate) fn has_shadowed_and_opaque_flags(&self) -> bool {
        todo!()
    }
    /// Stand-in material matching a `WarmupSpec` for pipeline warm-up.
    pub(crate) fn warmup_stand_in(spec: WarmupSpec) -> OdysseyMaterial {
        todo!()
    }
    /// Whether its texture's alpha is its coverage: a surface cut out by
    /// its alpha (leaves, a grate, hair), whose alpha is not an env map's
    /// mask and whose texture has alpha at all. Its shadow tile is cut by
    /// the alpha too (`shadow_tiles`).
    pub fn alpha_is_coverage(&self) -> bool {
        todo!()
    }
    /// Whether a motion proxy stands for a mesh drawn with it: a blended
    /// opaque surface (`OpaqueAlpha`) writes depth in the sorted phase,
    /// which Bevy's prepass never draws.
    pub fn wants_proxy(&self) -> bool {
        todo!()
    }
    /// Live-configurable variant of [`Self::wants_proxy`].
    pub fn wants_proxy_with(&self, modern_water: bool) -> bool {
        todo!()
    }
    /// What of it a motion proxy's material copies (`motion_only`): when
    /// this changes, the proxy's material is made anew.
    pub fn motion_facts(&self) -> MotionFacts {
        todo!()
    }
    /// A mine's dome, drawn as the games draw it. Its texture is added to
    /// what is behind it, as any added surface is. Like every added surface
    /// that glows (`new`), it is lit: the texture is scaled by the mesh's
    /// self-illumination plus the light of the place, and that sum stops at
    /// full. So in daylight the dome is the texture's own pale colour, and
    /// in a dark place it keeps the self-illumination's red.
    ///
    /// The light of the place reaches the dome evenly (`EVEN_LIGHT`). The
    /// dome takes the area's ambient colour although its mesh's own ambient
    /// colour is black, and it takes each lamp's light whichever way a facet
    /// faces. This is read off the owner's screenshot of KOTOR 2 (Khoonda's
    /// west minefield, the player's own frag mines), not off the program.
    /// There every facet of the near dome has the same pale colour, also
    /// the facets turned away from the area's one far lamp. The dome adds
    /// the texture's own colour to the grass behind it, about its mean once
    /// for each layer, which is what full light gives.
    ///
    /// Its back faces are culled, although its texture is a decal: the dome
    /// is two shells, one facing out and one facing in, so the eye sees two
    /// layers of it, not four.
    pub fn mine_dome(&mut self) {
        todo!()
    }
    /// Drawn as water, as both games' executables draw a texture whose TXI
    /// says `wateralpha` below 1 and names a bump map and an env map
    /// (`bumpyshinytexture`). The diffuse texture is not drawn. The env map
    /// alone is drawn, reflected about the surface as its bump map turns
    /// it, at full light and whatever the place's light. It is blended by
    /// `alpha` (the TXI's `wateralpha`) times the env map's own alpha, and
    /// the mesh's own alpha takes no part. The bump map is a flip-book of
    /// heights, so the reflection ripples, and the mesh's scrolling UVs move
    /// it along. (Read in KOTOR 2's Mac program: its bump-mapped env map
    /// pass skips the diffuse pass for such a texture, and its fragment
    /// program writes the env map's colour and its alpha times `wateralpha`.
    /// KOTOR 1's program reads the same TXI word.)
    ///
    /// `bump` is the bump map's first frame; the flip-book's other frames
    /// take its place in turn (`scene::cycle_flipbooks`).
    pub fn water(mut self, bump: Option<Handle<Image>>, alpha: f32) -> OdysseyMaterial {
        todo!()
    }
    /// `water` when the mesh is water (`material::water`), else the same.
    pub fn water_if(
        self,
        water: Option<(Option<Handle<Image>>, f32)>,
    ) -> OdysseyMaterial {
        todo!()
    }
    /// Whether the material is water (`water`). Under modern water, such a
    /// surface reads the frame behind it to refract it (`heat_haze`).
    pub(crate) fn is_water(&self) -> bool {
        todo!()
    }
    /// Marks an opaque ocean/water mesh (`wateralpha 1` with bump + envmap)
    /// so Phase 5 renders physical ocean waves, glitter, and rippling SSR.
    pub fn opaque_water(mut self, yes: bool) -> OdysseyMaterial {
        todo!()
    }
    /// Marks a shoreline water-to-sand transition mesh (`LUN_sand02`) so Phase 5
    /// blends ocean waves cleanly up to the wet sand edge.
    pub fn shore_water(mut self, yes: bool) -> OdysseyMaterial {
        todo!()
    }
    /// Its sort rank (`rank`).
    pub fn ranked(mut self, rank: f32) -> OdysseyMaterial {
        todo!()
    }
    /// Its back faces culled (`culled`), or not.
    pub fn culled(mut self, culled: bool) -> OdysseyMaterial {
        todo!()
    }
    /// An emitter's particles', `rank`th among their model's emitters
    /// (`emitted`).
    pub fn emitted(mut self, rank: u32) -> OdysseyMaterial {
        todo!()
    }
}
/// What a motion proxy's material copies of its mesh's (`motion_facts`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MotionFacts {
    tint_alpha: u32,
    uv_offset: [u32; 2],
    flags: u32,
    slot: u32,
    base: Option<AssetId<Image>>,
    surface: Surface,
    culled: bool,
    near_cut: bool,
}
/// The flags a surface draws with (`OdysseyMaterial::new`).
fn surface_flags(surface: Surface) -> u32 {
    todo!()
}
/// `kjk sim probes`' cut-out group. The prepass decides which pixels a
/// cut-out surface covers, and the main pass then draws only those pixels.
/// Both must read the texture's alpha at the same mip level. If the prepass
/// covers a texel that the main pass discards, nothing is drawn there and
/// the clear colour shows. Under TAA the main pass reads with the view's mip
/// bias, so Tatooine's shrubs showed the pale fog colour through their
/// branches (issues 443 and 515).
#[cfg(feature = "probes")]
pub fn cutout_probes() -> sim::probe::Checks {
    todo!()
}
/// Checks which room meshes the games make objects of their own
/// (`ModelIr::in_room_object`): the ones under the node named after the
/// room's model with an "a" added (`kjk sim probes --only "room objects"`;
/// issue 850).
#[cfg(feature = "probes")]
pub fn room_object_probes() -> sim::probe::Checks {
    todo!()
}
/// Checks `TextureIr::sort_key` (the rule is in `asset_odyssey::texture`)
/// on built textures (`kjk sim probes --only "texture sort key"`; proposed
/// 2026-11-23).
#[cfg(feature = "probes")]
pub fn sort_key_probes() -> sim::probe::Checks {
    todo!()
}
/// `kjk sim probes`' transparency hint group. KOTOR's executable never
/// reads the hint to blend. It blends every mesh by its texture's alpha and
/// writes depth, so a mesh whose texture has no alpha is solid. TSL's
/// Dantooine slab (`brok04` of `605dank`, hint 4, a texture with no alpha)
/// was drawn blended and without depth, and it hid the ivy (`brok05`) that
/// grows on it.
#[cfg(feature = "probes")]
pub fn hint_probes() -> sim::probe::Checks {
    todo!()
}
/// Phase 4 PBR material, bump/normal parsing, directional map encoding, and GGX checks.
#[cfg(feature = "probes")]
pub fn pbr_probes() -> sim::probe::Checks {
    todo!()
}
/// Phase 5 SSR alpha pack/unpack, water Fresnel & absorption, volumetric HG phase,
/// and feature bitmask uniqueness checks.
#[cfg(feature = "probes")]
pub fn phase5_probes() -> sim::probe::Checks {
    todo!()
}
/// Phase 6 env-var mode parsing and bitmask uniqueness checks.
#[cfg(feature = "probes")]
pub fn phase6_probes() -> sim::probe::Checks {
    todo!()
}
#[cfg(feature = "probes")]
fn tiled_and_split_probes() -> sim::probe::Checks {
    todo!()
}
#[cfg(feature = "probes")]
fn hint_blends() -> Result<String, String> {
    todo!()
}
#[cfg(feature = "probes")]
fn prepass_reads_as_main() -> Result<String, String> {
    todo!()
}
/// `depth_bias` of a blended opaque surface (one that writes depth: this
/// material's `OpaqueAlpha`, the grass): farther than anything in view,
/// keeping their order among themselves: by their texture's alpha
/// (`OdysseyMaterial::rank`), then by distance.
pub const OPAQUE_FIRST: f32 = -1.0e5;
/// How far apart the ranks 0 and 1 of blended opaque surfaces sort
/// (`OdysseyMaterial::rank`): more than any distance in view.
pub const RANK_STEP: f32 = 1.0e4;
/// The `OdysseyMaterial::rank` of a blended opaque surface of any model that
/// is not a room, such as a creature, a placeable or a door. KOTOR draws every
/// mesh of a room, and its grass, before any of them. They therefore rank
/// after the room's ranks (0 to 1) and the grass. A creature's half
/// see-through texels write depth, so one drawn before the room hid the wall
/// behind it.
pub const OBJECTS_RANK: f32 = 2.0;
/// `depth_bias` of the grass. It sorts after every blended opaque surface of
/// a room, whose ranks run from 0 to 1.
pub const GRASS_AFTER_MESHES: f32 = OPAQUE_FIRST + RANK_STEP;
/// `depth_bias` of an emitter's particles: nearer than anything in view,
/// so they are drawn after the meshes, as KOTOR draws its emitters after
/// its models; the depth the meshes wrote still hides those behind them.
/// A model's emitters then go in their rank's order (`EMITTER_STEP` apart,
/// more than any distance in view), as KOTOR orders them, not by distance:
/// two of the main menu's at one distance swapped as they were sorted, and
/// the smoke in front of its figure came and went.
pub const EMITTERS_LAST: f32 = 1.0e5;
/// How far apart two ranks of emitters sort (`EMITTERS_LAST`).
const EMITTER_STEP: f32 = 1.0e3;
/// Material fields that affect `OdysseyKey` pipeline specialization, used by
/// `warmup` to spawn exact stand-in pipelines.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct WarmupSpec {
    pub surface: Surface,
    pub culled: bool,
    pub particles: bool,
    pub listed_quads: bool,
    pub cut: bool,
    pub motion_only: bool,
    pub wound_cap: bool,
    pub on_top: bool,
    pub glowing: bool,
    pub water: bool,
    pub ocean_shore: bool,
    pub room_unlit: bool,
    pub alpha_test: bool,
    pub area_lights: bool,
    /// The material is drawn from its texture alone (`PLAIN_UNLIT_MASK`).
    pub plain_unlit: bool,
    /// The material has a baked lightmap (`HAS_LIGHTMAP`).
    pub has_lightmap: bool,
    /// The material has a directional lightmap (`HAS_DIR_LIGHTMAP`).
    pub has_dir_lightmap: bool,
    /// The material has a roughness and metalness map (`HAS_PBR_RM`).
    pub has_pbr_rm: bool,
    /// The material takes the characters' shadows (`SHADOWED`).
    pub shadowed: bool,
    /// The material has its area's weather (`MATERIAL_WEATHER`).
    pub weather: bool,
    /// Rain wets the material or fills puddles on it (`WET_SURFACE`).
    pub wet: bool,
    /// The material is tinted through its animated slot (`SLOT_TINT`).
    pub slot_tint: bool,
}
/// What a material's pipeline depends on: its blend and whether it writes
/// depth. Surfaces that agree on both (opaque and env-masked opaque; blend
/// and vertex-alpha blend) share a pipeline rather than each compiling one.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct OdysseyKey {
    blend: Option<BlendState>,
    depth_write: bool,
    culled: bool,
    sided: bool,
    particles: bool,
    listed_quads: bool,
    /// It discards alpha 0 (`DISCARD_ZERO_ALPHA`) and has a prepass, which
    /// then discards it too.
    cut: bool,
    motion_only: bool,
    wound_cap: bool,
    near_cut: bool,
    on_top: bool,
    /// Non-depth-writing HDR glow marker (`glow.x > 1.5`) read by `legacy_blend`
    /// to keep linear HDR emitters out of the gamma MRT pass.
    glowing: bool,
    water: bool,
    ocean_shore: bool,
    /// The shaders hold the fitted lights (`fitted_lights::in_shaders`) as
    /// the material is prepared.
    fitted: bool,
    /// Enhanced lighting is active (`rolloff::enhanced_in_shaders`), gating
    /// the ray-query shader variant so Classic + TAA stays on the main shader.
    enhanced: bool,
    /// Ray-traced acceleration structures are actively traced (`ray_structures::traced_in_shaders`).
    traced: bool,
    /// Unlit static opaque room surface (`ROOM | UNLIT`), compiling out dynamic character lighting.
    room_unlit: bool,
    /// Blend state multiplies source by `SrcAlpha`, so zero-alpha fragments can discard early.
    src_alpha_blend: bool,
    /// Additive blend state (`dst` kept intact), so zero-RGB fragments with no fog can discard early.
    additive_blend: bool,
    /// Material discards alpha-tested fragments (`DISCARD_ZERO_ALPHA | PUNCH_THROUGH`).
    /// Omitting `discard` on solid opaque pipelines keeps hardware Early-Z enabled.
    alpha_test: bool,
    /// Enhanced MSAA Alpha-to-Coverage for `Surface::Cutout` (pipeline-keyed from
    /// the global Enhanced flag + `KJK_A2C`, without requiring `AREA_LIGHTS`).
    a2c: bool,
    /// Unlit blended surface without room light, envmap, lightmap, water, or shadows
    /// (`PLAIN_UNLIT_MASK == UNLIT`), compiling a minimal ~50-line fragment shader.
    plain_unlit: bool,
    /// Carries a baked lightmap (`HAS_LIGHTMAP`), stripping bicubic lightmap sampling
    /// and linear-lightmap decoding from characters, placeables, and doors.
    has_lightmap: bool,
    /// Carries a directional lightmap (`HAS_DIR_LIGHTMAP`), eliminating 9 live VGPRs
    /// on every surface without directional lightmaps.
    has_dir_lightmap: bool,
    /// Carries a companion PBR roughness/metalness map (`HAS_PBR_RM`).
    has_pbr_rm: bool,
    /// Receives cast/contact shadows (`SHADOWED`), stripping the 14-register `Near`
    /// struct and shadow evaluation from unshadowed skyboxes, backdrops, and emissives.
    shadowed: bool,
    /// Binds `MapsBound` (`OdysseyMaterial::maps`), so its pipelines take the
    /// layout with maps (`extended`).
    maps: bool,
    /// Glows by its glow map under Enhanced lighting (`HAS_EMISSIVE_MAP`).
    emissive_map: bool,
    /// Has its height map's relief under Enhanced lighting (`HAS_HEIGHT_MAP`).
    height_map: bool,
    /// Its height map was prepared at load (`HAS_PACKED_HEIGHT`).
    packed_height: bool,
    /// Has a paint coat where its `_rm` map's alpha is under 1, under
    /// Enhanced lighting (`HAS_PAINT_COAT`).
    paint_coat: bool,
    /// Binds `WeatherBound` (`OdysseyMaterial::weather`), so its pipelines
    /// take the layout with weather (`extended`), and its fog follows the
    /// weather (`MATERIAL_WEATHER`).
    weather: bool,
    /// Binds `GroundBound` (`OdysseyMaterial::ground`) and draws the
    /// ground's layers (`GROUND_LAYERS`), under Enhanced lighting alone.
    ground: bool,
    /// Rain wets it or fills puddles on it, under Enhanced lighting
    /// (`WET_SURFACE`).
    wet: bool,
    /// Its tint is multiplied by its `ANIMATED` slot's colour
    /// (`OdysseyMaterial::slot_tint`, `SLOT_TINT`).
    slot_tint: bool,
}
impl OdysseyKey {
    #[cfg(feature = "probes")]
    pub(crate) fn writes_depth(&self) -> bool {
        todo!()
    }
}
impl From<&OdysseyMaterial> for OdysseyKey {
    fn from(material: &OdysseyMaterial) -> OdysseyKey {
        todo!()
    }
}
/// Whether a surface writes depth: the opaque ones, and the blended ones
/// drawn as the opaque pass is (`OpaqueAlpha`); what is truly see-through
/// does not, so its order among the see-through decides what shows.
pub fn writes_depth(surface: Surface) -> bool {
    todo!()
}
/// How a surface blends with what is drawn: none for an opaque one.
pub fn blend(surface: Surface) -> Option<BlendState> {
    todo!()
}
fn swayed(
    descriptor: &mut RenderPipelineDescriptor,
    layout: &MeshVertexBufferLayoutRef,
) -> Result<(), SpecializedMeshPipelineError> {
    todo!()
}
fn list_shader(key: OdysseyKey) -> Handle<Shader> {
    todo!()
}
fn shader_def_name(def: &ShaderDefVal) -> &str {
    todo!()
}
/// Sorts and deduplicates fragment `shader_defs` so identical def sets always
/// hash to the same `ShaderCache` entry regardless of insertion order.
fn canonicalize_shader_defs(defs: &mut Vec<ShaderDefVal>) {
    todo!()
}
/// Strips vertex-only and unused Bevy PBR defs from the fragment stage so
/// meshes with different skinning, blend-mode, or unused PBR flags share one
/// compiled fragment shader variant.
fn prune_fragment_defs(defs: &mut Vec<ShaderDefVal>, prepass: bool) {
    todo!()
}
impl Material for OdysseyMaterial {
    fn fragment_shader() -> ShaderRef {
        todo!()
    }
    /// Picks the phase: transparent surfaces go to Bevy's sorted
    /// transparent phase; the blend itself is set in `specialize`.
    fn alpha_mode(&self) -> AlphaMode {
        todo!()
    }
    /// Blended opaque surfaces come first in the sorted phase: as the opaque
    /// pass they are, before everything blended, however near. Sorted among
    /// the blended, one nearer than a cell's force field by its middle drew
    /// over the field (TSL's Telos cells: the Exile's bare body, whose texture
    /// has alpha, not Kreia's robe, which has none).
    fn depth_bias(&self) -> f32 {
        todo!()
    }
    /// A camera with a temporal resolve (`temporal`) draws depth and motion
    /// first: each opaque surface as its main pass does, the blended opaque
    /// ones through their motion proxies (`motion_proxy`).
    fn enable_prepass() -> bool {
        todo!()
    }
    /// No light draws a shadow map. Characters and placeables cast from
    /// capsules and boxes (`shadows`).
    fn enable_shadows() -> bool {
        todo!()
    }
    /// In a camera's prepass a surface covers what its main pass does: an
    /// alpha-tested one (hair, grates) the shape its texture cuts out
    /// (`odyssey_prepass.wesl`).
    fn prepass_fragment_shader() -> ShaderRef {
        todo!()
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        todo!()
    }
}
