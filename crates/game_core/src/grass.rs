//! The area's grass, drawn as the games' executables draw it (EXE-NOTES
//! `GRASS_*`): one mesh per room (`viewer::GrassPatch`), a quad per cluster
//! standing upright on its point at the cluster's own turn (not facing the
//! camera), two-sided, a quarter of the area's texture each, alpha tested at
//! 0.4 and blended with depth writes on (`grass.wesl`).
//!
//! Its light is the texture times the room's lightmap under the cluster,
//! white where the room has no lightmap (the executable takes the room
//! mesh's vertex colours there). The area's grass colours are carried but
//! not applied: every K1 area with grass gives `Grass_Ambient` and
//! `Grass_Diffuse` 0 (danm14aa, kas_m25aa, unk_m41aa), and multiplying by
//! them would draw every tuft black, so the material's colours cannot reach
//! the texture's in K1. TSL's (white ambient and diffuse, a grey emissive,
//! handed to its vertex program) [verify].
//!
//! Each cluster fades by its own point's distance, whole to 15 m and linear
//! in the squared distance to nothing at 30 m (the executable fades a bin at
//! a time); past 30 m it is not drawn at all. Within 15 m its top edge sways
//! in the area's wind, easing to still from 12 m out: a gust in the vertex
//! shader rather than the executable's spring per quad. A room's grass shows
//! when the room does (`Culling::room_visible`) and the grass option
//! (`Display::grass`, on by default) is on; off, the patches are only hidden.
//!
//! Under Enhanced lighting each room's grass is cut into squares 16 m wide
//! on the ground (`chunks`), one entity each. The camera's frustum then
//! leaves out the squares it does not see. A square is also not drawn when
//! the camera is so far from it that every one of its tufts is past 30 m,
//! where the shader has faded them out (`chunk_range`). Enhanced lighting also
//! draws the grass texture with its mip levels' alpha scaled up, so distant
//! blades stay as thick as near ones (`grass_art`). Classic lighting keeps
//! one entity per room and the stock texture. `KJK_GRASS_CHUNKS=off` and
//! `KJK_GRASS_MIPS=off` turn the two changes off.
//!
//! Blended, the grass is not in Bevy's depth and motion prepass, so under
//! TAA or DLSS a swaying blade would move with the ground's motion behind
//! it and smear. While the scene camera has a motion prepass, each patch
//! has a motion twin (`GrassMotion`): the same mesh with an alpha-masked
//! copy of its material, drawn only in the prepass (`grass.wesl`), where it
//! writes the blades' motion, sway included, wherever the main pass's alpha
//! test lets them show and they are in front of the opaque scene.
//!
//! It writes no depth. The prepass's depth hides the opaque scene from the
//! main pass, so the ground behind a texel the grass blends would be
//! missing; even behind whole texels, since a nearer blade's see-through
//! fringe, drawn first, keeps a farther blade out of the main pass by its
//! depth (the grass is sorted by patch, not by blade), and the cleared
//! colour showed there as a pale halo round every near blade. So where
//! nothing opaque lies behind the grass (the sky), Bevy's background motion,
//! drawn where the prepass left no depth, takes the place of the blades',
//! and where blades overlap the last one drawn gives the pixel its motion.
//! Without a motion prepass there are no twins and nothing costs more.
//!
//! The Ultra path (`GrassContact`: Enhanced lighting, the Contact shadows
//! option, a motion prepass, which TAA and DLSS bring, and an area whose
//! flora file shapes its grass, `grass_blades`) draws the grass
//! as the solid surfaces are instead, as Toni Macaroni's grass is drawn: it
//! is alpha tested and opaque, so the patch itself writes its depth and its
//! motion in the prepass and needs no twin. The halo above cannot form,
//! since nothing is blended, and TAA smooths the cut edges. In the depth,
//! the grass casts contact shadows on the ground and on other grass, and it
//! takes them itself along the light the ground's take (`grass.wesl`).
//! Nothing blends, so a texel is kept with the chance its alpha (times the
//! fade) gives, by a dither that changes every frame, and TAA's average
//! of the frames gives back the blended look. It stays out of the sun's
//! shadow map, as on every other path.
//!
//! The Ultra path also lights the grass as the ground it grows on is lit
//! (`grass.wesl`). Where the room has no lightmap, the room's mesh is lit
//! by its own self-illumination and the area's lights meant for static
//! meshes, not by full light. Each tuft takes the self-illumination of the
//! room mesh drawn under it (`ground_light`), since the walkmesh it grows on
//! is often another mesh. Each blade darkens toward its root, takes a normal
//! bent up and out from its tuft's centre, passes on some of a light it is
//! seen against, and each tuft's colour turns a little by a hash of its
//! point.
use crate::shader_checks::load_internal_asset;
use asset_odyssey::grass::Tuft;
use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{NoAutoAabb, VisibilityRange};
use bevy::core_pipeline::prepass::MotionVectorPrepass;
use bevy::ecs::system::SystemParamItem;
use bevy::ecs::system::lifetimeless::SRes;
use bevy::mesh::{
    Indices, MeshVertexAttribute, MeshVertexBufferLayoutRef, PrimitiveTopology,
    VertexFormat,
};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::material_bind_groups::FallbackBuffer;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    AsBindGroup, AsBindGroupError, BindGroupBuilder, BindGroupEntry, BindGroupLayout,
    BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingType, BlendComponent,
    BlendFactor, BlendOperation, BlendState, BufferBindingType, ColorWrites,
    PipelineCache, PreparedBindGroup, RenderPipelineDescriptor, ShaderStages, ShaderType,
    SpecializedMeshPipelineError, UnpreparedBindingResource,
};
use bevy::render::renderer::RenderDevice;
use bevy::render::storage::{GpuShaderBuffer, ShaderBuffer};
use bevy::shader::ShaderRef;
use console::{AnimationTime, DumpDue, DumpFacts};
use crate::display::Display;
#[cfg(feature = "probes")]
use crate::probe_kit::{Checks, check, not_installed};
use crate::scene::{self, Culling, SceneContent, SceneRoot};
use crate::viewer::{LoadedScene, SceneGrass};
const SHADER: Handle<Shader> = uuid_handle!("470ea61e-cb4d-4fad-b6d0-102c4586b024");
/// Each vertex's share of the sway: 0 at the bottom edge, 1 at the top.
pub const SWAY: MeshVertexAttribute = MeshVertexAttribute::new(
    "GrassSway",
    988_540_917,
    VertexFormat::Float32,
);
/// The cluster's point, the same on its four vertices: what its fade, sway
/// and drawing at all go by.
pub const BASE: MeshVertexAttribute = MeshVertexAttribute::new(
    "GrassBase",
    988_540_918,
    VertexFormat::Float32x3,
);
/// The light of the ground under the cluster where the room has no
/// lightmap (`ground_light`), the same on its four vertices.
pub const GROUND: MeshVertexAttribute = MeshVertexAttribute::new(
    "GrassGround",
    988_540_919,
    VertexFormat::Float32x3,
);
/// Whole within this distance (metres), and swaying (EXE-NOTES
/// `GRASS_FADE`, `GRASS_WIND`).
pub const NEAR_M: f32 = 15.0;
/// Gone from this distance (`GRASS_DISTANCE_M`).
pub const FAR_M: f32 = 30.0;
/// `GrassParams::shape.w` flags.
const FOGGED: u32 = 1;
const LIGHTMAPPED: u32 = 2;
/// The area is drawn under the bake of Enhanced Lightmaps
/// (`LoadedScene::baked`). Its room lightmaps are stored at half their
/// level, and the rooms' shader doubles them (`BAKED_GAIN` in
/// `odyssey.wesl`). The grass's shader doubles its lightmap too, so that
/// grass is as bright as the ground it grows on.
const BAKED: u32 = 4;
/// The grass's lightmap holds linear HDR radiance (`.klm`), not gamma 2.2
/// half-gain stored values.
const LINEAR_LIGHTMAP: u32 = 8;
/// Unlightmapped patch lit per-tuft via `Mesh::ATTRIBUTE_COLOR` in linear HDR
/// radiance from `AreaProbes` (or room ambient fallback).
const VERTEX_LIT: u32 = 16;
/// The patch's lightmap is the new lightmap of its room's override under the
/// grass (`GrassPatch::ground_lightmap`), not its walkmesh's. Only the Ultra
/// path takes it; the other paths draw the patch as one with no lightmap.
const GROUND_LIGHTMAP: u32 = 32;
/// The shaped grass draws each plant kind in its flat colour (`FloraView`).
const FLAT_KINDS: u32 = 64;
/// The shaped grass draws each layer in the colour of its height
/// (`FloraView`).
const FLAT_LAYERS: u32 = 128;
/// How far the bounds stand out round the tufts, in quad sizes, at the
/// least: a top edge 1.2 quads tall.
const REACH_QUADS: f32 = 1.2;
/// The sway's clock and the views, which every grass material reads, as
/// three numbers of four. The first: x is the clock's reading in seconds, y
/// its reading the frame before (the motion prepass's sway then), z 1 when
/// the main pass is linear, and w the frame of the Ultra path's dither,
/// from 0 to 63. The second: the scene camera's place (Bevy space), w 1
/// when there is one; the sun's shadow pass judges the plants' distance
/// from it. The third: the main character's chest, w the radius about the
/// line from the camera to it in which plants that fade for the character
/// fade (`CAMERA_FADE_M`), 0 without a character. One buffer for all of
/// them, written once a frame (`blow`), so no material changes as the
/// grass sways.
pub const CLOCK: Handle<ShaderBuffer> = uuid_handle!(
    "b7e2c1a4-3d59-4f86-9a0c-5e1d7f2b6c38"
);
/// The lists a patch without blade shapes binds in their place
/// (`GrassMaterial::shaped`): never read.
const NO_SHAPES: Handle<ShaderBuffer> = uuid_handle!(
    "2f6c9e14-8b3a-4d57-a1e0-7c4b93d5e816"
);
/// The texture's alpha test (`grass.wesl`'s `ALPHA_TEST`).
const ALPHA_TEST: f32 = 0.4;
pub struct GrassPlugin;
impl Plugin for GrassPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
/// Changed when the loaded scene's grass was placed again without the
/// scene changing (`viewer::rebuild_flora`): the grass is spawned again.
#[derive(Resource, Default)]
pub struct FloraRedraw(pub u64);
/// How the shaped grass is drawn: as plants, or as a map of the plants,
/// unlit and with no fade, for a look at where each grows. The game always
/// draws plants. kjk Studio's `flora view` command chooses.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloraView {
    #[default]
    Plants,
    /// Each layer in the colour of its height: feet pale green, hips
    /// yellow, head red, above blue.
    Layers,
    /// Each plant kind in its flora file's `map` colour.
    Kinds,
}
impl FloraView {
    /// Its flags in `GrassParams::shape.w`.
    fn flags(self) -> u32 {
        todo!()
    }
}
/// The view's flags put in every shaped patch's material when the view
/// changes or a patch is spawned.
fn flora_view(
    view: Res<FloraView>,
    added: Query<(), Added<GrassShaped>>,
    patches: Query<&MeshMaterial3d<GrassMaterial>, With<GrassShaped>>,
    mut materials: ResMut<Assets<GrassMaterial>>,
) {
    todo!()
}
/// A room's grass mesh: the room's index in `LoadedScene::rooms`.
#[derive(Component)]
pub struct GrassOf(pub usize);
/// A room's shaped grass (`grass_blades`), drawn in place of its patch on
/// the Ultra path.
#[derive(Component)]
pub struct GrassShaped;
#[derive(Clone, Copy, Debug, Default, ShaderType)]
pub struct GrassParams {
    pub ambient: Vec4,
    pub diffuse: Vec4,
    pub emissive: Vec4,
    pub fog_color: Vec4,
    pub fog_range: Vec4,
    /// x: quad size, y: far radius² (900: 30 m), z: near radius² (225:
    /// 15 m), w: flags (1 = fogged, 2 = lightmap).
    pub shape: Vec4,
    /// xy: the area's wind direction × strength (`WindPower` 0, 1, 2 along
    /// +X+Y, game space). The sway's clock is `CLOCK`.
    pub wind: Vec4,
    /// The lightning's light (`weather::Flash`): xyz where (Bevy world
    /// space), w its radius (0: none).
    pub flash_at: Vec4,
    /// Its colour: its keyed colour × its multiplier, added to the stored
    /// (gamma-encoded) values the shader works on.
    pub flash_colour: Vec4,
    /// xyz: the room's origin (game space), from which the Ultra path
    /// judges which of the area's lights reach the patch, as the room's own
    /// meshes do.
    pub origin: Vec4,
}
#[derive(Asset, TypePath, Clone, Debug)]
pub struct GrassMaterial {
    pub params: GrassParams,
    pub art: Option<Handle<Image>>,
    pub lightmap: Option<Handle<Image>>,
    /// The sway's clock (`CLOCK`).
    pub clock: Handle<ShaderBuffer>,
    /// The area's probe list (`light_probes::AREA_PROBES`), for the sun the
    /// ground's contact shadows follow.
    pub probes: Handle<ShaderBuffer>,
    /// The area's lights (`material::AREA_LIGHTS`), which light the Ultra
    /// path's grass as they light a room's mesh with no lightmap.
    pub lights: Handle<ShaderBuffer>,
    /// A motion twin's (see the module docs): drawn in the prepass alone.
    pub motion: bool,
    /// Drawn on the Ultra path (`GrassContact`).
    pub contact: bool,
    /// A shaped patch's tuft list and shape list (`grass_blades`), which
    /// its vertices are pulled from.
    pub shaped: Option<(Handle<ShaderBuffer>, Handle<ShaderBuffer>)>,
    /// The relief of a shaped patch's leaves (`grass_blades::Shapes::relief`).
    pub relief: Option<Handle<Image>>,
    /// The maps of a shaped patch's leaves (`grass_blades::Shapes::maps`).
    pub leaf_maps: Option<Handle<Image>>,
}
/// `GrassMaterial`'s bindings as Bevy makes them. With ray queries
/// available, the material adds the bounce light's probe volume
/// (`rt_gi::RtGiResources::volume`) at `DDGI_BINDING`, which is a buffer of
/// the render world that no handle names (`as_bind_group`).
#[derive(AsBindGroup)]
pub struct GrassBound {
    #[uniform(0)]
    params: GrassParams,
    #[texture(1)]
    #[sampler(2)]
    art: Option<Handle<Image>>,
    #[texture(3)]
    #[sampler(4)]
    lightmap: Option<Handle<Image>>,
    #[storage(5, read_only)]
    clock: Handle<ShaderBuffer>,
    #[storage(6, read_only)]
    probes: Handle<ShaderBuffer>,
    #[storage(7, read_only)]
    lights: Handle<ShaderBuffer>,
    #[storage(9, read_only)]
    tuft_list: Handle<ShaderBuffer>,
    #[storage(10, read_only)]
    shape_list: Handle<ShaderBuffer>,
    /// The weather's fog now (`rain::RAIN_MAP_PARAMS`), which the Ultra
    /// path fogs the grass with, as the rooms are fogged.
    #[storage(11, read_only)]
    rain_map_params: Handle<ShaderBuffer>,
    /// The relief of the leaves (`GrassMaterial::relief`), sampled with the
    /// picture's sampler. Without one the binding holds Bevy's blank image,
    /// which the shader does not read.
    #[texture(12)]
    relief: Option<Handle<Image>>,
    /// The maps of the leaves (`GrassMaterial::leaf_maps`), sampled as the
    /// relief is; Bevy's blank image without them, which the shader does
    /// not read.
    #[texture(13)]
    leaf_maps: Option<Handle<Image>>,
}
/// The binding of the bounce light's probe volume (`grass.wesl`'s `ddgi`).
const DDGI_BINDING: u32 = 8;
impl GrassMaterial {
    fn bound(&self) -> GrassBound {
        todo!()
    }
}
impl AsBindGroup for GrassMaterial {
    type Data = GrassKey;
    type Param = (
        <GrassBound as AsBindGroup>::Param,
        Option<SRes<crate::rt_gi::RtGiResources>>,
    );
    fn label() -> &'static str {
        todo!()
    }
    fn bind_group_data(&self) -> GrassKey {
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
/// What the pipeline differs by: the twin's vs the patch's, and whether the
/// patch carries per-tuft linear probe colors.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct GrassKey {
    motion: bool,
    vertex_lit: bool,
    contact: bool,
    shaped: bool,
}
impl From<&GrassMaterial> for GrassKey {
    fn from(material: &GrassMaterial) -> GrassKey {
        todo!()
    }
}
/// A patch's motion twin, a child of its patch.
#[derive(Component)]
pub struct GrassMotion;
impl Material for GrassMaterial {
    fn vertex_shader() -> ShaderRef {
        todo!()
    }
    fn fragment_shader() -> ShaderRef {
        todo!()
    }
    /// A twin is alpha masked: Bevy's prepass leaves blended surfaces out.
    fn alpha_mode(&self) -> AlphaMode {
        todo!()
    }
    /// Drawn before everything truly see-through, as the blended opaque
    /// surfaces are (`material::OPAQUE_FIRST`), and after all of them, as
    /// KOTOR draws its grass after its meshes (`OdysseyMaterial::rank`): it
    /// writes depth, so what is see-through and behind it stays hidden and
    /// what is in front shows.
    /// Sorted by the middle of its patch, nearer than a saber's blade in the
    /// grass, it drew over the blade (issue 193).
    fn depth_bias(&self) -> f32 {
        todo!()
    }
    /// Only the twins reach it: Bevy's prepass leaves the blended patches
    /// out.
    fn enable_prepass() -> bool {
        todo!()
    }
    fn prepass_vertex_shader() -> ShaderRef {
        todo!()
    }
    fn prepass_fragment_shader() -> ShaderRef {
        todo!()
    }
    /// Only the flora's layers that cast (`flora_shadow`) reach the sun's
    /// shadow pass: every other patch is `NotShadowCaster`.
    fn enable_shadows() -> bool {
        todo!()
    }
    /// `GRASS_BLEND`: blended by the source alpha, depth writes on, culling
    /// off; the alpha test is the shader's. A twin draws nothing in the
    /// main pass.
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        todo!()
    }
}
/// The patch's quads in game space (`GRASS_SHAPE`): with `d` the tuft's
/// turn, the bottom edge `quad` wide on its point, the top edge `quad ×
/// size` wide and as high; a quarter of the texture each (the variant's:
/// u from 0.5 when odd, v from 0.5 from the third), its v rising up the
/// quad as the game's do (the other way round stands the tufts on their
/// heads: flowers at the ground).
fn patch_mesh(
    tufts: &[Tuft],
    ground: &[[f32; 3]],
    colors: Option<&[[f32; 4]]>,
    quad: f32,
) -> Mesh {
    todo!()
}
/// Each tuft's ground light: the self-illumination of the mesh drawn under
/// it, where that mesh has no lightmap. Such a mesh of a room is lit by its
/// self-illumination and the lights meant for static meshes
/// (`odyssey.wesl`), and the walkmesh the tufts grow on is often another
/// mesh with none. `drawn` are the meshes the floor is drawn with, the same
/// that `ground_lightmap` reads: the room's own meshes can differ from them,
/// and a tuft judged over another floor than its neighbour's took another
/// light, which showed as blocks where their cards cross. A tuft over a
/// lightmapped mesh, or over no mesh within `GROUND_REACH_M`, takes the
/// light of the nearest tuft over a mesh with none, or full light when no
/// tuft is. Where its patch lights it from the lightmap, the shader does
/// not read this light; where it does not, the tuft is lit as its
/// neighbours are, not at full light.
pub fn ground_light(
    ir: &asset_odyssey::model::ModelIr,
    drawn: &[asset_odyssey::model::MeshIr],
    origin: [f32; 3],
    tufts: &[Tuft],
) -> Vec<[f32; 3]> {
    todo!()
}
/// The texture of the mesh drawn under each tuft (among `drawn`, meshes of
/// `ir`'s nodes) and the tuft's place on it, for the flora's pieces that
/// take the floor's colour (`flora::Kind::floor`). None over no mesh.
pub fn ground_texture(
    ir: &asset_odyssey::model::ModelIr,
    drawn: &[asset_odyssey::model::MeshIr],
    origin: [f32; 3],
    tufts: &[Tuft],
) -> Vec<Option<(String, [f32; 2])>> {
    todo!()
}
/// The place a tuft over a drawn mesh with no lightmap takes on the
/// patch's ground lightmap: off the map, so that the shader lights that
/// tuft as it lights a patch with no lightmap (`GROUND_UNLIT` in
/// `grass.wesl`), as KOTOR lights that mesh.
pub const GROUND_UNLIT: [f32; 2] = [-8.0, -8.0];
/// Whether a tuft's place on its patch's ground lightmap is `GROUND_UNLIT`.
pub fn is_ground_unlit(place: [f32; 2]) -> bool {
    todo!()
}
/// The lightmap of the meshes drawn under the room's grass, and each tuft's
/// place on it, where the walkmesh the grass grows on has no lightmap but
/// a mesh drawn under it has one. A new lightmap of the room's replacement
/// (`replacement::new_lightmaps`) comes first, else the meshes' own, as
/// KOTOR's rooms carry them. Of those, the patch takes the lightmap that
/// the most tufts stand over. A tuft over a mesh with no lightmap takes
/// `GROUND_UNLIT`. A tuft over no mesh, or over a mesh with another
/// lightmap, takes the place of the nearest tuft that has one. `None` when
/// no tuft is over a lightmap.
pub fn ground_lightmap(
    ir: &asset_odyssey::model::ModelIr,
    drawn: &[asset_odyssey::model::MeshIr],
    origin: [f32; 3],
    tufts: &[Tuft],
) -> Option<(String, Vec<[f32; 2]>)> {
    todo!()
}
/// The lightmap that `takes` the meshes under the most tufts, and each
/// tuft's place on it, as `ground_lightmap` gives them.
fn lightmap_under(
    drawn: &[asset_odyssey::model::MeshIr],
    tufts: &[Tuft],
    under: &[Option<Under>],
    takes: impl Fn(&asset_odyssey::model::MeshIr) -> bool,
) -> Option<(String, Vec<[f32; 2]>)> {
    todo!()
}
/// The triangle of `meshes` drawn under a tuft: its mesh, its corners, and
/// the tuft's place on it.
struct Under {
    mesh: usize,
    corners: [u32; 3],
    u: f32,
    v: f32,
}
/// For each tuft, the triangle of `meshes` (meshes of `ir`'s nodes) whose
/// height under or over the tuft is the nearest, within `GROUND_REACH_M`.
fn under_tufts(
    ir: &asset_odyssey::model::ModelIr,
    meshes: &[asset_odyssey::model::MeshIr],
    origin: [f32; 3],
    tufts: &[Tuft],
) -> Vec<Option<Under>> {
    todo!()
}
/// The way the room's light around a tuft at `at` (game space) mostly
/// comes from, packed for the leaves' sheen (`grass_blades::light_way_bits`):
/// its probes' six sides (Bevy's axes) weighed against each other. Its
/// length is how much brighter the brightest side is than the mean, so a
/// tuft lit evenly from all sides gets a short way and little sheen from
/// it. Zero where no probe is near.
fn probe_light_way(loaded: &LoadedScene, room: usize, at: [f32; 3]) -> u32 {
    todo!()
}
/// Linear HDR irradiance for a tuft in a room without a lightmap, sampled from
/// `AreaProbes` (or room ambient fallback when no probe is near).
fn unlightmapped_tuft_color(
    loaded: &LoadedScene,
    room: usize,
    at: [f32; 3],
) -> [f32; 4] {
    todo!()
}
/// The tufts' points grown on every side by a top edge's height, or by how
/// far the wind pushes a top edge aside (`wind` quads at most) and a little.
fn bounds(tufts: &[Tuft], quad: f32, wind: f32) -> Aabb {
    todo!()
}
/// The area's parameters for a patch, its lightmap's flag set when it has
/// one.
fn params(
    grass: &SceneGrass,
    scene: &LoadedScene,
    lightmapped: bool,
    ground_lightmap: bool,
    linear_lightmap: bool,
    vertex_lit: bool,
    origin: [f32; 3],
) -> GrassParams {
    todo!()
}
/// The plant (an index of the flora's kinds, or `flora::NONE`) of each
/// shaped tuft of each patch, by its layer's rules
/// (`flora::Layer::choose`). A tuft's light is the light under it, ranked
/// among the tufts the layers grow on the walkmesh: 0 the darkest, 1 the
/// brightest. A tuft beside the walkmesh takes the rank its light would
/// have among them. A plant above the hip (`flora::HIP_M`) is left out
/// within its layer's `clear_m` of a path, a door or a trigger zone.
fn choose_plants(
    textures: &std::collections::BTreeMap<String, asset_odyssey::texture::TextureIr>,
    grass: &SceneGrass,
    flora: &crate::flora::Flora,
) -> Vec<Option<Vec<u8>>> {
    todo!()
}
/// The side (metres) of the squares Enhanced lighting cuts each room's
/// grass into (`chunk_side`).
const CHUNK_M: f32 = 16.0;
/// The side of the squares the grass is cut into under Enhanced lighting,
/// or `None` when it is not cut. `KJK_GRASS_CHUNKS=off` turns the cutting
/// off, and a number of metres (`KJK_GRASS_CHUNKS=24`) sets the side.
fn chunk_side() -> Option<f32> {
    todo!()
}
/// Whether Enhanced lighting draws the grass texture with mip levels whose
/// alpha is scaled up to keep the first level's coverage at the alpha test
/// (`TextureIr::rescale_alpha_mips_for_coverage`). `KJK_GRASS_MIPS=off`
/// turns it off.
fn coverage_mips() -> bool {
    todo!()
}
/// The grass texture as a lighting mode draws it. Classic lighting draws the
/// stock texture. Enhanced lighting draws it with its mip levels' alpha
/// scaled up (`coverage_mips`), so far blades stay as thick as near ones.
/// A texture whose encoding cannot be rescaled (DXT1) is drawn as stored.
fn grass_art(art: &asset_odyssey::texture::TextureIr, enhanced: bool) -> Image {
    todo!()
}
/// `tufts` cut into the squares of a grid `side` metres wide over the
/// game's ground plane (its X and Y). Each list holds the indices of the
/// tufts in one square, the squares in the order of their grid position.
/// Every tuft is in exactly one list.
fn chunks(tufts: &[Tuft], side: f32) -> Vec<Vec<usize>> {
    todo!()
}
/// The grid position of the square `side` metres wide that holds `tuft`.
fn square_of(tuft: &Tuft, side: f32) -> (i32, i32) {
    todo!()
}
/// How far a camera can be from the middle of a chunk's box before none of
/// its tufts is within `FAR_M`, where the shader has faded them out. A
/// chunk farther away than that is not drawn (`VisibilityRange`), which
/// leaves the picture as it was.
fn chunk_range(bounds: &Aabb) -> VisibilityRange {
    todo!()
}
/// The grass under the new scene's root: under Classic lighting one entity
/// per room patch, as before, and under Enhanced lighting one per square of
/// each patch (`chunks`). A change between the two lighting kinds spawns
/// the grass again, with the texture that kind draws (`grass_art`). An
/// area's shaped grass (`grass_blades`) is one entity per patch and per
/// kind of layer, those that cast shadows and those that do not.
#[allow(clippy::too_many_arguments)]
fn spawn(
    mut commands: Commands,
    scene: Option<Res<SceneContent>>,
    culling: Res<Culling>,
    display: Option<Res<Display>>,
    lighting: Option<Res<crate::rolloff::LightingMode>>,
    roots: Query<Entity, With<SceneRoot>>,
    old: Query<Entity, With<GrassOf>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<GrassMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    contact: Res<GrassContact>,
    redraw: Res<FloraRedraw>,
    mut spawned_enhanced: Local<Option<bool>>,
) {
    todo!()
}
/// What drawing the flora needs apart from the entities: the shapes of
/// each group of kinds, each layer's slots, the kind chosen for every tuft,
/// and each plant's group. It is made from the textures, the grass and its
/// flora alone, so it can be made in the background (`prepare`).
pub struct PreparedFlora {
    groups: Vec<crate::grass_blades::Shapes>,
    group_of: Vec<usize>,
    flora_kinds: Vec<Option<Vec<u8>>>,
    slots: Vec<Vec<u8>>,
    /// Each group's own picture and its list of shapes, as drawn.
    group_images: Vec<Option<Image>>,
    group_bytes: Vec<Vec<u8>>,
    /// Each group's relief of its leaves (`grass_blades::Shapes::relief`).
    group_reliefs: Vec<Option<Image>>,
    /// Each group's maps of its leaves (`grass_blades::Shapes::maps`).
    group_maps: Vec<Option<Image>>,
}
/// A `PreparedFlora` that a `SceneGrass` carries. Two are equal when they
/// are the same one.
#[derive(Clone)]
pub struct Prepared(pub std::sync::Arc<PreparedFlora>);
impl std::fmt::Debug for Prepared {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}
impl PartialEq for Prepared {
    fn eq(&self, other: &Prepared) -> bool {
        todo!()
    }
}
/// Where the plants of `grass`'s flora stand (game space, seen from above),
/// from the kinds `prepared` chose: every plant of a layer above the first,
/// the one that carpets the ground.
pub fn standing_plants(grass: &SceneGrass, prepared: &PreparedFlora) -> Vec<Vec2> {
    todo!()
}
/// The shapes and the chosen kinds of `grass`'s flora, using `textures` for
/// the grass texture and the lightmaps.
pub fn prepare(
    textures: &std::collections::BTreeMap<String, asset_odyssey::texture::TextureIr>,
    grass: &SceneGrass,
) -> PreparedFlora {
    todo!()
}
/// The components of one grass entity: its room, its mesh of `tufts`, its
/// material, and its box grown by the sway (`bounds`). The box is marked
/// `NoAutoAabb`, because Bevy would otherwise replace it with the mesh's own
/// box, which leaves out how far the wind pushes the blades' tops. Initial
/// visibility matches the grass option and room culling so rebuilt patches
/// neither flash in hidden rooms nor disappear for a frame in shown ones.
fn patch_bundle(
    room: usize,
    (tufts, ground): (&[Tuft], &[[f32; 3]]),
    colors: Option<&[[f32; 4]]>,
    grass: &SceneGrass,
    visibility: Visibility,
    (meshes, material): (&mut Assets<Mesh>, &Handle<GrassMaterial>),
) -> (
    GrassOf,
    Mesh3d,
    MeshMaterial3d<GrassMaterial>,
    Aabb,
    NoAutoAabb,
    Transform,
    Visibility,
    bevy::light::NotShadowCaster,
) {
    todo!()
}
/// Each room's grass shown when the room is (and the option is on: while
/// it is off `option` keeps every patch hidden), and the grass in the dump.
#[allow(clippy::type_complexity)]
fn show(
    scene: Option<Res<SceneContent>>,
    culling: Res<Culling>,
    display: Option<Res<Display>>,
    mut patches: Query<
        (
            &GrassOf,
            Has<GrassShaped>,
            &mut Visibility,
            &GlobalTransform,
            &Aabb,
            Option<&VisibilityRange>,
        ),
    >,
    cameras: Query<&GlobalTransform, With<scene::FlyCamera>>,
    contact: Res<GrassContact>,
    (mut facts, dump_due): (ResMut<DumpFacts>, Res<DumpDue>),
) {
    todo!()
}
/// The share of the grass texture's first-level texels whose alpha is at
/// most the alpha test (0.4), between it and 0.95, and at least 0.95, in
/// percent, for the dump.
fn alpha_shares(art: &asset_odyssey::texture::TextureIr) -> [f64; 3] {
    todo!()
}
/// The options' grass: hidden while it is off, and let go (shown, for
/// `show` to narrow to the visible rooms) when it comes on, at once and
/// for patches that have just arrived. Only `Visibility` changes: nothing
/// is despawned or rebuilt.
fn option(
    display: Option<Res<Display>>,
    mut patches: Query<&mut Visibility, With<GrassOf>>,
    arrived: Query<(), Added<GrassOf>>,
) {
    todo!()
}
/// Whether the grass is drawn on the Ultra path (see the module docs).
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
pub struct GrassContact(pub bool);
/// The Ultra path's choice, made again each frame, and every patch's
/// material moved to it when it changes.
fn contact_mode(
    lighting: Option<Res<crate::rolloff::LightingMode>>,
    visual: Option<Res<crate::visual_settings::VisualSettings>>,
    cameras: Query<(), (With<MotionVectorPrepass>, crate::lifecycle_view::SceneCamera)>,
    mut contact: ResMut<GrassContact>,
    patches: Query<
        &MeshMaterial3d<GrassMaterial>,
        (With<GrassOf>, Without<GrassShaped>),
    >,
    shaped: Query<(), With<GrassShaped>>,
    mut materials: ResMut<Assets<GrassMaterial>>,
) {
    todo!()
}
/// The motion twins, one under each patch or chunk while a scene camera
/// has a motion prepass and the grass is off the Ultra path, none
/// otherwise (see the module docs). The chunks of one patch share one twin
/// material. A twin keeps its patch's box, `NoAutoAabb` and distance range,
/// so it is drawn exactly when its patch is.
#[allow(clippy::type_complexity)]
fn twins(
    cameras: Query<(), (With<Camera3d>, With<MotionVectorPrepass>)>,
    contact: Res<GrassContact>,
    patches: Query<
        (
            Entity,
            &Mesh3d,
            &MeshMaterial3d<GrassMaterial>,
            &Aabb,
            Option<&VisibilityRange>,
        ),
        (With<GrassOf>, Without<GrassShaped>),
    >,
    added_patches: Query<(), Added<GrassOf>>,
    twins: Query<(Entity, &ChildOf), With<GrassMotion>>,
    mut materials: ResMut<Assets<GrassMaterial>>,
    mut commands: Commands,
) {
    todo!()
}
/// The sway's clock, written to `CLOCK` each frame it moves on, with its
/// reading the frame before. Nothing is written in an area without grass,
/// nor while the clock stands still.
#[allow(clippy::too_many_arguments)]
fn blow(
    patches: Query<(), With<GrassOf>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    (time, held): (Res<Time>, Res<AnimationTime>),
    lighting: Option<Res<crate::rolloff::LightingMode>>,
    cameras: Query<&Msaa, crate::lifecycle_view::SceneCamera>,
    eyes: Query<(&Camera, &GlobalTransform), crate::lifecycle_view::SceneCamera>,
    (contact, frame): (Res<GrassContact>, Res<bevy::diagnostic::FrameCount>),
    character: Option<Res<crate::scene::ControlledAt>>,
    mut written: Local<[Vec4; 3]>,
) {
    todo!()
}
/// The main character's chest stands this high over its feet (metres).
const CHEST_M: f32 = 1.1;
/// Plants that fade for the main character (`flora::Layer::camera_fade`)
/// fade within this many metres of the line from the camera to its chest.
const CAMERA_FADE_M: f32 = 0.9;
/// The option: the setting reads back, and the option system only shows
/// and hides (the same entity, whatever the option does).
#[cfg(feature = "probes")]
fn option_probes() -> Checks {
    todo!()
}
/// The grass a module's entry area is drawn with, built without an app:
/// placed the same twice, none in an area without grass, and no patches
/// when the install lacks the area's texture; and the option's own checks.
#[cfg(feature = "probes")]
pub fn probes() -> Checks {
    todo!()
}
#[cfg(feature = "probes")]
fn scene_probes() -> Checks {
    todo!()
}
/// The grass's culling under Enhanced lighting: the cutting into squares,
/// the boxes Bevy must not replace, the distance at which a square is left
/// out, and the texture each lighting mode draws.
#[cfg(feature = "probes")]
pub fn culling_probes() -> Checks {
    todo!()
}
/// Tufts on a jittered grid from -40 m to 40 m in game X and Y, at a
/// slope in Z, a few on the squares' edges.
#[cfg(feature = "probes")]
fn sample_tufts() -> Vec<Tuft> {
    todo!()
}
#[cfg(feature = "probes")]
fn chunk_count_probe() -> Result<String, String> {
    todo!()
}
/// A chunk and its motion twin keep the sway's box after Bevy's
/// `calculate_bounds` has run, and the twin takes the chunk's distance
/// range.
#[cfg(feature = "probes")]
fn kept_bounds_probe() -> Result<String, String> {
    todo!()
}
/// No tuft within `FAR_M` of a camera is in a square the camera leaves out:
/// cameras stand just inside `FAR_M` of each tuft, in eight directions.
#[cfg(feature = "probes")]
fn far_range_probe() -> Result<String, String> {
    todo!()
}
/// Enhanced lighting's grass texture keeps the first level and scales the
/// alpha of the others at the 0.4 cut; Classic's is the stock texture.
#[cfg(feature = "probes")]
fn art_probe() -> Result<String, String> {
    todo!()
}
