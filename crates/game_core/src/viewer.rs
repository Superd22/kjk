//! Loads what the viewer draws through the resolver: one model (`kjk view`)
//! or every room of a module at its layout position (`kjk module`), with the
//! textures their meshes name.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::{Arc, Mutex};
use asset_odyssey::anim::AnimationIr;
use asset_odyssey::creature;
use asset_odyssey::hooks;
use asset_odyssey::model::{Matrix, ModelIr};
use asset_odyssey::module::{AreaGrass, AreaWeather, Kind, Missing, ModuleIr, Source};
use asset_odyssey::texture::TextureIr;
use asset_odyssey::weather::Fall;
use bevy::log::warn;
use bevy::math::{Vec2, Vec3};
use collision_odyssey::Surfaces;
use fmt_odyssey::ResType;
use fmt_odyssey::bwm::Walkmesh;
use fmt_odyssey::mdl::Model;
use fmt_odyssey::texture::texture_txi;
use vfs::resolver::Resolver;
use vfs::{Discovery, Game};
use crate::material::{AreaLight, Fog};
use crate::model_fx::{Chunk, ModelFx};
use crate::weapons::{Arms, Owner};
/// What `Viewer::place_appearance` dresses a creature in: its
/// `appearance.2da` row, its body item and how it came to wear it, its
/// `heads.2da` row, and its headgear.
pub type Outfit<'a> = (
    u32,
    (Option<&'a str>, creature::Dressing),
    Option<u8>,
    Option<&'a str>,
);
/// A model placed in the scene at an offset, turned by `facing` radians
/// about Z (game space).
#[derive(Clone)]
pub struct Placed {
    pub ir: ModelIr,
    pub offset: [f32; 3],
    pub facing: f32,
    /// Rooms, and doors and placeables marked `Static`: reone lights them
    /// only with lights of dynamic type 1.
    pub is_static: bool,
    /// A transform inside the placement, applied first: a head sits at its
    /// body's `headhook` node (its rest transform).
    pub attach: Option<Matrix>,
    /// (index of the placed body, its node): the head follows that node as
    /// the body animates.
    pub hook: Option<(usize, usize)>,
    /// The model root's transform under the hook node (a saber hilt sits at
    /// its hand bolt); identity when `None`.
    pub hook_local: Option<Matrix>,
    /// The clip to loop, with the clips of the model's supermodel chain.
    pub clip: Option<Arc<AnimationIr>>,
    /// A creature's body and head: the env map its appearance asks for
    /// (`creature::EnvMap`). None for any other model.
    pub envmap: Option<WornEnvMap>,
    /// Its meshes' own glow stands in for the room's light, which the light
    /// probes give it under Enhanced lighting instead: a level editor
    /// project's Jedi Academy prop (`project_props`), lit where it stands.
    pub room_glow: bool,
}
/// The env map a creature's body and head ask for: the cube map they are
/// drawn with where their meshes' textures name none, none where the area
/// gives none. Their textures' alpha is that map's mask, never drawn
/// see-through (`material::worn_surface`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WornEnvMap(pub Option<String>);
impl WornEnvMap {
    /// The cube map's name, where there is one.
    pub fn name(this: Option<&WornEnvMap>) -> Option<&String> {
        todo!()
    }
}
impl Placed {
    /// `ir` at `offset` (game space), facing +X, lit as a moving thing.
    pub fn at(ir: ModelIr, offset: [f32; 3]) -> Placed {
        todo!()
    }
}
/// A module room for culling: which model draws it, what it sees, and its
/// walkable floor (world space) to tell which room a point is in.
pub struct RoomView {
    pub name: String,
    /// Index into `LoadedScene::models`; `None` when the model is missing.
    pub model: Option<usize>,
    pub visible: Vec<String>,
    /// The room's area has no VIS file. KOTOR 2 then turns its room culling
    /// off and draws every room from every room, so every room sees this one
    /// and this one sees every room (`fight_rooms::linked`).
    pub sees_all: bool,
    /// Empty for a room that is only seen (sky, backdrops, cutscene
    /// sets): the game ships it no walkmesh, or one without a walkable
    /// face, so nothing stands in it (reone takes an object's room from the walkable face under it).
    pub floor: Vec<[[f32; 3]; 3]>,
    /// Why the room's walkmesh could not be read; its floor is then empty
    /// for our reading, not the game's.
    pub floor_error: Option<String>,
}
/// What a room's or placeable's own clips and emitters do (`own_fx`): the
/// clips it plays, and what they and its MDL key beyond places and turns
/// (its emitters, its meshes' alpha and self-illumination).
#[derive(Clone)]
pub struct OwnFx {
    /// Index into `LoadedScene::models`.
    pub model: usize,
    pub plays: Plays,
    pub fx: Arc<ModelFx>,
    pub chunks: Arc<BTreeMap<String, Chunk>>,
}
/// A placeable's own clips and emitters, if it has any, from its model's
/// MDL as parsed and its IR (read by `resolver`, supermodels through
/// `cache`): object `object` placed in look `placed` (`own_fx`); its model
/// is the caller's to set. Its clips are its model's own and the clips its
/// looks play (`own_fx::look_clips`) its supermodel chain has, as the
/// executable finds a placeable's animation by name through the chain: a
/// "Sitting" placeable is a creature's model with no clip of its own.
pub(crate) fn placeable_fx(
    (cache, resolver, game): (&mut BTreeMap<String, Option<ModelIr>>, &Resolver, Game),
    name: &str,
    parsed: &Model,
    ir: &ModelIr,
    (object, placed): (u32, u8),
) -> Option<OwnFx> {
    todo!()
}
/// The clips a model of the scene plays of itself.
#[derive(Clone)]
pub enum Plays {
    /// A room's `animloop…` clips, all looping at once as reone's area
    /// plays them, in the model's order (on a node two of them key, the
    /// later one's keys are shown [verify: reone's order is a hash map's]),
    /// and the `scriptloopNN` clips a script may start on it
    /// (`PlayRoomAnimation`), keyed by NN; `room` is `sim::room_key` of its
    /// name.
    Room {
        loops: Vec<Arc<AnimationIr>>,
        scripted: BTreeMap<u8, Arc<AnimationIr>>,
        room: u32,
    },
    /// A placeable's clips by lowercase name, the one its look picks
    /// playing (`own_fx`): object `object` of the area's instances, placed
    /// in look `placed` (`sim::look`; the look where no sim runs).
    Look { object: u32, placed: u8, clips: BTreeMap<String, Arc<AnimationIr>> },
    /// A creature's body: posed by the cast (`cast`), whose clips key its
    /// emitters and pass their `detonate` events (`own_fx::BodyClips`), as
    /// the executable draws a creature model's emitters (the welding
    /// droid's sparks, a broken war droid's).
    Body,
}
impl OwnFx {
    /// This placeable's, as model `model`, object `object` placed in look
    /// `placed`.
    pub fn placed_as(&self, model: usize, (object, placed): (u32, u8)) -> OwnFx {
        todo!()
    }
}
impl Plays {
    /// Every clip it may play.
    pub fn clips(&self) -> Box<dyn Iterator<Item = &Arc<AnimationIr>> + '_> {
        todo!()
    }
}
#[derive(Default)]
pub struct LoadedScene {
    pub name: String,
    /// The game the scene's module is of. `None` for a scene that is no module
    /// of KOTOR or The Sith Lords.
    pub game: Option<Game>,
    pub models: Vec<Placed>,
    pub textures: BTreeMap<String, TextureIr>,
    /// The images `textures` were uploaded as, which the characters and
    /// placeables spawned later take again (`scene::SharedImages`).
    pub images: crate::scene::SharedImages,
    /// Texture names the meshes use but the install does not resolve, or
    /// that do not decode (`stand_in` says what is drawn instead).
    pub missing: Vec<String>,
    /// Body textures `appearance.2da` names that the install lacks (also in
    /// `missing`): those bodies keep their model's own textures.
    pub missing_body_textures: Vec<String>,
    /// For a module: where the player enters, and facing (x, y).
    pub entry: Option<([f32; 3], [f32; 2])>,
    /// Room models the layout names but the install lacks.
    pub missing_models: Vec<String>,
    /// Empty for a lone model.
    pub rooms: Vec<RoomView>,
    /// The rooms with `animloop…` clips or emitters of their own, and the
    /// placeables with clips or emitters (`own_fx`).
    pub own_fx: Vec<OwnFx>,
    /// Doors and placeables drawn (the last entries of `models`).
    pub instances: usize,
    /// Creatures drawn, and the ones whose look did not resolve.
    pub creatures: usize,
    pub creature_refusals: Vec<String>,
    /// Creatures whose idle clip is in no model of their chain.
    pub missing_clips: Vec<String>,
    /// One line per creature: models and hook positions (for checking).
    pub creature_notes: Vec<String>,
    /// Weapon models placed in creatures' hands.
    pub weapons: usize,
    /// The area's ambient light for objects without lightmaps.
    pub ambient: [f32; 3],
    /// The area's distance fog, when it has one.
    pub fog: Option<Fog>,
    /// The area's placed cameras (its GIT's), the shots a conversation's
    /// line may name.
    pub cameras: Vec<asset_odyssey::module::Camera>,
    /// `dialoganimations.2da`'s `CU_PB_Range` by row (metres, 0 where
    /// blank): how far the dialog camera's close-up pulls back from a
    /// speaker playing that row's talk clip.
    pub pull_backs: Vec<f32>,
    /// How the area's picture shows it (the minimap's), when it says.
    pub map: Option<asset_odyssey::map::AreaMap>,
    /// The conversations' camera models (`CameraModel`, whose `camerahook`
    /// carries an animated line's camera) and their cutscenes' stunt models
    /// (`StuntList`), by lowercase name.
    pub cutscene_models: BTreeMap<String, Arc<ModelIr>>,
    /// Whether runtime lighting applies; a lone model (`kjk view`) has no
    /// area or lights and is drawn unlit.
    pub lit: bool,
    /// Saber blades, drawn each frame from their hilt.
    pub blades: Vec<BladeSpec>,
    /// Models shown only part of the time.
    pub shown: Vec<Shown>,
    /// Effects drawn around the camera each frame.
    pub effects: Effects,
    /// A module's doors, to open and close as the sim has them.
    pub doors: Vec<DoorView>,
    /// Each placed door and placeable's model index, by its object (its
    /// index in the area's instances): a cutscene moves the ones it names.
    pub instance_models: BTreeMap<u32, usize>,
    /// The lamps placed by hand (`lamps`), in the order the area lists them:
    /// each one's model index (`None` for one whose model did not read), and
    /// whether its glowing texture is a placeable's kind.
    pub lamps: Vec<(Option<usize>, bool)>,
    /// The area's sun as a mod sets it (`sun`), in place of the game's; `None`
    /// keeps the game's.
    pub sun: Option<level_data::area::Sun>,
    /// A module's creatures, to move and animate as the sim has them.
    pub creature_views: Vec<CreatureView>,
    /// In a play scene, every character's weapon models (`weapons::arm`).
    pub arms: BTreeMap<Owner, Arms>,
    /// The area's grass, when its ARE has some (`grass`).
    pub grass: Option<SceneGrass>,
    /// What the area's weather goes by (none outside a module).
    pub weather: SceneWeather,
    /// The Jedi Academy ambient effects a mod places in the area, which play
    /// plays again and again (`ambient_fx`).
    pub ambient_effects: Vec<level_data::area::Effect>,
    /// A module's sound, read with it for the world's first frame
    /// (`ambience`); `None` where nothing plays it.
    pub sound: Option<crate::ambience::Preread>,
    /// The area's `DefaultEnvMap`: the env map of a body whose appearance
    /// asks for the area's (`creature::EnvMap::AreaDefault`).
    pub default_envmap: Option<String>,
    /// The area's exploration & combat camera styles (`camerastyle.2da`, `.are` `CameraStyle`).
    pub camera_styles: session::view_rig::AreaCameraStyles,
    /// The area's light probes (`light_probes`), made as it loads. Empty
    /// outside a module, and for an area with no lightmapped room mesh.
    pub probes: Arc<crate::light_probes::AreaProbes>,
    /// Whether the area loaded with the options' Enhanced Lightmaps
    /// (`lighting_bakes::next_area` as it loaded). When the scene is drawn,
    /// the game's lighting follows it (`settings::follow_area`).
    pub lightmaps: bool,
    /// Whether the area is drawn under the baked trial
    /// (`fitted_lights::baked_area` as it loaded). Under the options' Enhanced
    /// Lightmaps this is only an area with a bake the game accepted.
    pub baked: bool,
    /// The resolved fitted-lights mode for this scene (`fitted_lights::Mode`),
    /// stored per scene so background loads never mutate a global (finding 9).
    pub lighting_mode: crate::fitted_lights::Mode,
    /// Merged Studio level data of the install that built this scene.
    pub level_data: Arc<crate::level_data::LevelData>,
    /// The area's remaster data, read from the profile's mods when the
    /// area loaded (`area_data`).
    pub area_data: Arc<crate::area_data::AreaData>,
    /// What the area's grass was placed from, kept for the flora's fast
    /// path (`rebuild_flora`). None for an area without grass.
    pub grass_source: Option<GrassSource>,
    /// Whether a used bake of the area asks for its rooms' surfaces with no
    /// lightmap to be dark (`dark_unlit`).
    pub dark_unlit: bool,
    /// The lightmaps the game's data stores where the area shows a baked
    /// one in their place (`baked_lightmaps`), by name in lower case. The
    /// fitted lights are levelled against the stored light
    /// (`fitted_lights::level`), whichever lightmap the rooms show. Empty
    /// for an area that shows no bake.
    pub stored_lightmaps: BTreeMap<String, TextureIr>,
    /// What a viewer draws over the first model to show its loose parts.
    pub loose: Option<crate::loose_view::Loose>,
    /// The fitted lights GPU grid and volumetric lights prebuilt off the main thread.
    pub fitted_lights: Option<crate::fitted_lights::Prebuilt>,
    /// The area water SDF texture and params prebuilt off the main thread.
    pub water_sdf: Option<(bevy::image::Image, crate::water_sdf::WaterSdfParams)>,
    /// The area's surroundings for missed reflections, read and blurred off
    /// the main thread, when a texture pack has a picture of them.
    pub surroundings: Option<crate::surroundings::Surroundings>,
    /// The area's rain occlusion map, made off the main thread.
    pub rain_map: Option<Arc<crate::rain::RainMap>>,
    /// The area's ground and its mask (`ground`), when a mod of the profile
    /// has a ground file for it. Made off the main thread.
    pub ground: Option<Arc<crate::ground::AreaGround>>,
    /// The rock that takes over the area's cliff faces (`surface_walls`),
    /// when a mod of the profile has a material file. Read off the main
    /// thread.
    pub walls: Option<Arc<crate::surface_walls::AreaWalls>>,
    /// The area's look file (`look_file::Look`), when a mod of the profile
    /// has one (`area_data`).
    pub look: Option<Arc<crate::look_file::Look>>,
    /// The drip points of the rain's runoff, made off the main thread.
    pub runoff: Option<Arc<crate::rain_runoff::RunoffPoints>>,
    /// The fog grid's beam maps (`fog_beams::prebuild`), drawn off the main
    /// thread.
    pub beams: Option<Arc<crate::fog_beams::Built>>,
}
/// What an area's weather goes by (`weather`).
#[derive(Default)]
pub struct SceneWeather {
    /// The ARE's weather chances and wind.
    pub area: AreaWeather,
    /// The area's resref, which its weather rolls go by (`weather::draw`).
    pub resref: String,
    /// Whether each room (as `LoadedScene::rooms`) keeps the weather out
    /// (the ARE's `DisableWeather`).
    pub dry_rooms: Vec<bool>,
    /// The model the area's rain or snow falls from, when it has a chance
    /// of either.
    pub model: Option<Arc<WeatherModel>>,
    /// What the area's lightning plays, when it has a chance of it
    /// (`weather::Lightning`).
    pub lightning: Option<Arc<crate::weather::Lightning>>,
}
/// The model an area's rain or snow falls from, the fall it draws, and its
/// textures.
pub struct WeatherModel {
    pub fall: Fall,
    pub model: crate::fx_model::Model,
    pub textures: BTreeMap<String, TextureIr>,
}
/// One room's grass: its tufts (world, game space), the lightmap of the
/// walkmesh they stand on, and the room's origin (game space), from which
/// the room's meshes judge which lights reach them, and each tuft's ground
/// light (`grass::ground_light`).
#[derive(Debug, Clone, PartialEq)]
pub struct GrassPatch {
    pub room: usize,
    pub tufts: Vec<asset_odyssey::grass::Tuft>,
    pub lightmap: Option<String>,
    pub origin: [f32; 3],
    pub ground: Vec<[f32; 3]>,
    /// The new lightmap of the room's override under the grass, where the
    /// walkmesh has none (`grass::ground_lightmap`). Its tufts'
    /// `lightmap_uv` are then their places on it. Only the Ultra path reads
    /// it.
    pub ground_lightmap: Option<String>,
    /// The Ultra path's blade tufts (`grass_blades`): placed by the same
    /// rules at the blades' density, and each one's ground light. `None`
    /// when the area draws no blades.
    pub blades: Option<BladeTufts>,
}
/// What an area's grass was placed from: the module's resolver and the
/// area (`LoadedScene::grass_source`).
#[derive(Clone)]
pub struct GrassSource {
    resolver: Resolver,
    area: Arc<asset_odyssey::module::AreaIr>,
}
/// A patch's tufts for the Ultra path's blades (`GrassPatch::blades`).
#[derive(Debug, Clone, PartialEq)]
pub struct BladeTufts {
    pub tufts: Vec<asset_odyssey::grass::Tuft>,
    pub ground: Vec<[f32; 3]>,
    /// Each tuft's place among the area's water, obstacles and paths
    /// (`grass_blades::Fields`), which choose its plant.
    pub fields: Vec<crate::grass_blades::Fields>,
    /// Each tuft's layer of the area's flora (`flora::Flora::layers`); 0
    /// for a prototype shape's.
    pub layer: Vec<u8>,
    /// The texture drawn on the floor under each tuft and the tuft's place
    /// on it (`grass::ground_texture`), when a kind of the flora takes the
    /// floor's colour (`flora::Kind::floor`); empty otherwise.
    pub floor: Vec<Option<(String, [f32; 2])>>,
}
/// The area's grass as drawn: its texture and quad size, its colours, the
/// `WindPower` that sways it, and each room's patch. A texture the install
/// lacks leaves no patches (`missing_texture`).
#[derive(Debug, Clone, PartialEq)]
pub struct SceneGrass {
    pub texture: String,
    pub quad_size: f32,
    pub ambient: Vec3,
    pub diffuse: Vec3,
    pub emissive: Vec3,
    pub wind: f32,
    pub patches: Vec<GrassPatch>,
    pub missing_texture: bool,
    /// The area's flora (`flora`), when it has a file.
    pub flora: Option<crate::flora::Shared>,
    /// The flora's shapes and chosen kinds, when they were made already in
    /// the background (`FloraJob`); the grass makes them itself otherwise.
    pub prepared: Option<crate::grass::Prepared>,
}
impl SceneGrass {
    /// `grass` without its patches yet; `missing_texture` when the install
    /// has neither a TPC nor a TGA of its name.
    fn of(resolver: &Resolver, grass: &AreaGrass, wind: i32) -> SceneGrass {
        todo!()
    }
    /// The textures it draws with: its own and its patches' lightmaps.
    fn textures(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.texture)
            .chain(self.patches.iter().filter_map(|patch| patch.lightmap.as_ref()))
    }
}
impl LoadedScene {
    /// The area's light, with its fog as its look file sets it
    /// (`weather_air::look_fog`).
    pub fn area_light(&self) -> AreaLight {
        todo!()
    }
}
/// A door drawn in the scene: which object of the module it is (its index
/// in the area's instances), its model, and its clips.
pub struct DoorView {
    pub object: u32,
    pub model: usize,
    /// `opening1`, `opening2`, `closing1`, `closing2`, from the model or its
    /// supermodels.
    pub opening: [Option<Arc<AnimationIr>>; 2],
    pub closing: [Option<Arc<AnimationIr>>; 2],
    /// `busted`, played once blows break it, for a door whose
    /// `genericdoors` row names it (`Instance::busted`).
    pub busted: Option<Arc<AnimationIr>>,
    /// What its clips key beyond places and turns: its meshes' alpha.
    pub fx: Option<Arc<ModelFx>>,
}
/// A creature drawn in the scene: which object of the module it is (its
/// index in the area's instances), its body model, and what it is animated
/// with. A humanoid body (one with the humanoid skeleton the rig maps,
/// `asset_ja::rig::is_humanoid`: the bodies of appearance model type `B`,
/// and full bodies of type `F` such as the Sith soldiers') takes JA's
/// animations through the rig, its fingers held as its idle clip's first
/// frame holds them; any other plays its own KOTOR clips (reone's names: a
/// creature type `S` or `L` has its own `c…` set).
pub struct CreatureView {
    pub object: u32,
    pub body: usize,
    pub humanoid: bool,
    pub clips: CreatureClips,
    /// The models of the weapons in its right and left weapon slots.
    pub weapons: [Option<usize>; 2],
    /// Whether each weapon slot holds a lightsaber, `None` when that is not
    /// known (`weapons::arm`).
    pub weapon_sabers: [Option<bool>; 2],
    /// Its sound set's death line, by its sound's name, and the clip.
    pub cry: Option<(String, audio::Clip)>,
    /// Its sound set (`soundset.2da` row), whose other lines are read
    /// when said (`ambience`).
    pub sound_set: Option<u16>,
    /// Its body's emitters (`Plays::Body`, as model `body`), if it has any.
    pub fx: Option<OwnFx>,
    /// How far its body leans with the floor (`creature::ground_tilt`).
    pub ground_tilt: f32,
    /// How far its head turns up or down as it looks at someone
    /// (`creature::head_arc_v`), where its row gives it.
    pub head_arc_v: Option<f32>,
    /// Its appearance turns off the injured clips
    /// (`creature::injured_anim_off`).
    pub injured_anim_off: bool,
    /// The alignment it was dressed for (`alignment_look`); none for a
    /// look without a head, which its alignment does not change.
    pub aligned: Option<creature::Aligned>,
    /// Its template is a hologram's (`CreatureLook::hologram`): it is drawn
    /// as one (`holo_view`).
    pub hologram: bool,
    /// How the clips of its body's chain may move its hung head's rigid
    /// nodes (`head_rigid_in_chain`).
    pub head_rigid: HeadRigid,
}
/// How the clips of a body's chain may move the rigid nodes of the head hung
/// on it (`head_rigid_in_chain`). `Face::new` binds the body's clips on the
/// head by it. Each field is `None` when the head has no such node, which is
/// the common case.
#[derive(Clone, Default)]
pub struct HeadRigid {
    /// Lowercase names of the head's nodes that carry a rigid (unskinned)
    /// mesh whose rest frame diverges too far from a supermodel in the
    /// body's chain. `Face::new` skips binding any clip that keys them.
    pub unsafe_nodes: Option<Arc<std::collections::HashSet<String>>>,
    /// The head's nodes that carry a rigid mesh of their own and whose rest
    /// is turned from the rest of the same node in the body or a supermodel.
    /// Each comes with that model's rest
    /// (`asset_odyssey::anim::rigid_rest_turns`). `Face::new` holds such a
    /// node at the head's own rest when a clip keys it at that rest only.
    pub rest_turns: Option<Arc<RestTurns>>,
}
/// Node names (lowercase), each with the rests that clips may key it at, as
/// `asset_odyssey::anim::rigid_rest_turns` gives them.
pub type RestTurns = HashMap<String, Vec<[f32; 4]>>;
/// The KOTOR clips a creature's state picks, from its model or its
/// supermodels; `None` where the chain has none.
#[derive(Default)]
pub struct CreatureClips {
    pub pause: Option<Arc<AnimationIr>>,
    pub walk: Option<Arc<AnimationIr>>,
    pub run: Option<Arc<AnimationIr>>,
    pub die: Option<Arc<AnimationIr>>,
    pub dead: Option<Arc<AnimationIr>>,
    /// Getting up from its dead clip (KOTOR's `getupdead`: a knocked-out
    /// party member revived).
    pub getup: Option<Arc<AnimationIr>>,
    /// Its clips for scripts' animations, by `ANIMATION_…` constant
    /// (`acting::clips`).
    pub acted: Vec<(u16, Arc<AnimationIr>)>,
    /// The metres its walk and run cycles cover (`appearance.2da`): a
    /// humanoid's gait (`gait`), another's walk and run (`cast::Clips`).
    pub strides: [f32; 2],
    /// A creature model (type S or L, `creature::creature_model`): its own
    /// `c…` names, and no wield's ready stance in a fight.
    pub creature: bool,
    /// The solver of a humanoid body's robe skirts and capes, where the
    /// solver moves them (`loose_parts::worn`).
    pub(crate) loose: Option<Arc<crate::loose_parts::Model>>,
}
/// Effects the scene draws each frame, facing the camera: JA's FX
/// primitives and the cgame's own. Places are Quake units in game space
/// (metres / `asset_ja::UNIT`); times are the clip's milliseconds, over
/// `period`, and each frame shows what the last client frame (`frame_ms`
/// apart) drew.
#[derive(Debug, Clone, Default)]
pub struct Effects {
    pub period_ms: f32,
    /// Client frames fall every `frame_ms` from `frame_origin_ms`.
    pub frame_ms: f32,
    pub frame_origin_ms: f32,
    pub items: Vec<Effect>,
    /// How each shader the items name blends (its texture is in
    /// `LoadedScene::textures` under the shader's name).
    pub blends: BTreeMap<String, EffectBlend>,
    /// The model a push's or pull's distortion is drawn with (JA's
    /// `models/weaphits/testboom.md3`): positions (units), texture
    /// coordinates, triangles.
    pub refraction_model: Option<EffectModel>,
}
/// A model drawn by an effect: positions (units), texture coordinates,
/// triangles.
pub type EffectModel = (Vec<[f32; 3]>, Vec<[f32; 2]>, Vec<[u32; 3]>);
/// How an effect shader's (first) stage blends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectBlend {
    /// `blendFunc GL_ONE GL_ONE`, `rgbGen vertex`: the colour adds.
    Add,
    /// `blendFunc GL_SRC_ALPHA GL_ONE_MINUS_SRC_ALPHA`, `rgbGen vertex`
    /// (and so `alphaGen vertex`): tinted and faded by the vertex colour.
    Alpha,
    /// `blendFunc GL_DST_COLOR GL_SRC_COLOR`, no `rgbGen`: twice the texture
    /// times what is behind, so mid grey leaves it as it is, darker texels
    /// darken it and lighter ones brighten it (JA's burn marks); the vertex
    /// colour does not show.
    Modulate,
}
/// One effect.
#[derive(Debug, Clone)]
pub enum Effect {
    /// A primitive of JA's FX system (`asset_ja::fx`).
    Fx(asset_ja::fx::Spawned),
    /// A cgame puff (`LE_PUFF`): a sprite drifting sideways across the view
    /// at `speed` units/s (the view's left), growing from 8 to `radius` + 8
    /// and darkening to nothing over its life.
    Puff {
        start_ms: f32,
        end_ms: f32,
        origin: [f32; 3],
        speed: f32,
        radius: f32,
        rotation: f32,
        colour: [u8; 3],
        shader: String,
    },
    /// A push's or pull's distortion (JA renders it to a
    /// texture): the refraction model at the hand, facing the view, for
    /// `start_ms` to `end_ms`; `path` is the hand every client frame.
    Refraction { start_ms: f32, end_ms: f32, pull: bool, path: Vec<(f32, [f32; 3])> },
}
/// A model shown only within some stretches of its clip.
#[derive(Debug, Clone)]
pub struct Shown {
    pub model: usize,
    /// (from, to) seconds.
    pub ranges: Vec<(f32, f32)>,
    /// The clip period the ranges repeat over.
    pub period: f32,
    /// For a model that moves on its own (a thrown saber): its root's
    /// transform in scene space at times (seconds), interpolated; empty to
    /// stay where it is placed.
    pub path: Vec<(f32, Matrix)>,
}
/// A saber blade: the hilt model it grows from, its bolt in the hilt's
/// space, size in metres, and the glow and core shader names (their
/// textures are in `LoadedScene::textures` under those names).
#[derive(Debug, Clone)]
pub struct BladeSpec {
    pub model: usize,
    pub origin: [f32; 3],
    pub dir: [f32; 3],
    pub length: f32,
    pub radius: f32,
    pub glow: String,
    pub core: String,
    /// The blade's length over the clip, (seconds, Quake units), linear
    /// between keys; empty for a blade always at `length`.
    pub extend: Vec<(f32, f32)>,
    /// The clip period `extend` and `trail` repeat over.
    pub period: f32,
    /// The blade's path for its trail, one key per client frame; empty for
    /// no trail.
    pub trail: Vec<TrailKey>,
    /// The trail's shader (its texture is in `LoadedScene::textures`).
    pub trail_texture: String,
    /// The trail's colour (0 to 1).
    pub trail_color: [f32; 3],
    /// (from, to) seconds of the period in which the blade is drawn; empty
    /// for always.
    pub shown: Vec<(f32, f32)>,
    /// Lit and trailed each frame as `scene::LiveBlades` says (a play
    /// scene's blades, from the snapshots), instead of by the clip.
    pub live: bool,
    /// The KOTOR blade texture whose colour the blade takes, for a colour
    /// JA has no blade of (`SaberColor::of_texture`); its glow and core are
    /// then JA's blue ones recoloured.
    pub own: Option<String>,
    /// The blade a mod ships with its hilt, drawn in place of JA's glow and
    /// core: its planes, core and glow meshes, in the hilt's space, with
    /// their own textures (`weapons::kotor_blades`). It grows and shrinks
    /// along the blade as JA's does and reaches as far. Empty for a blade
    /// drawn as JA's.
    pub meshes: Vec<asset_odyssey::model::MeshIr>,
    /// How far the shipped blade's core reaches from `origin` along `dir`
    /// (metres; its glow and planes when it has no core): it is drawn
    /// stretched along the blade so the core ends where the blade does.
    /// 0 for a blade drawn as JA's.
    pub reach: f32,
    /// For a crossguard's side blade, the main blade it is lit with (its
    /// index among the hilt's blades); `None` for a main blade
    /// (`weapons::kotor_blades`).
    pub follows: Option<usize>,
    /// True for a non-lightsaber melee weapon (e.g. a vibroblade with a slash
    /// VFX mesh) whose `FLAG_SABER` nodes should emit only a swing trail,
    /// never a lit lightsaber beam or glow meshes.
    pub trail_only: bool,
}
impl BladeSpec {
    /// A blade always at full length, untrailed, in `color` (its trail
    /// JA's `saberblur`), on model 0 for the caller to set.
    pub fn new(
        origin: [f32; 3],
        dir: [f32; 3],
        length: f32,
        radius: f32,
        color: SaberColor,
    ) -> BladeSpec {
        todo!()
    }
}
/// JA's saber colours (its blade colours): each has its blade's glow and
/// core shaders and its trail's colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaberColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Purple,
}
impl SaberColor {
    pub const ALL: [SaberColor; 6] = [
        SaberColor::Red,
        SaberColor::Orange,
        SaberColor::Yellow,
        SaberColor::Green,
        SaberColor::Blue,
        SaberColor::Purple,
    ];
    /// Every colour's trail shader.
    pub const TRAIL: &str = "gfx/effects/sabers/saberblur";
    /// The JA colour of a KOTOR blade texture, by the colour its name gives
    /// (`w_lsabre<colour>01`; both games' are blue, red, gold, yelo, gren,
    /// purp and turq, TSL's dgrn and silv too): JA has blue, red, yellow,
    /// green and purple. `None` for the others (gold, turquoise, dark green,
    /// silver: TSL's bronze, cyan, viridian and silver crystals, and any
    /// name we do not know), which take the texture's own colour on JA's
    /// blade (`weapons::own_colour`).
    pub fn of_texture(texture: &str) -> Option<SaberColor> {
        todo!()
    }
    fn name(self) -> &'static str {
        todo!()
    }
    pub fn glow(self) -> String {
        todo!()
    }
    pub fn core(self) -> String {
        todo!()
    }
    pub fn trail(self) -> [f32; 3] {
        todo!()
    }
}
/// Where a blade was at a moment (game space), and how long the trail
/// segment ending there lasts (0: none).
#[derive(Debug, Clone, Copy)]
pub struct TrailKey {
    pub time: f32,
    pub base: [f32; 3],
    pub tip: [f32; 3],
    pub life_ms: f32,
}
/// The ambient light (grey 0.2) of an area that sets none. Our chosen level.
const DEFAULT_AMBIENT: [f32; 3] = [0.2; 3];
pub fn resolver(
    discovery: &Discovery,
    game: Game,
    module: Option<&str>,
) -> Result<Resolver, String> {
    todo!()
}
/// A texture's facts without decoding its pixels: TPC first, then TGA,
/// with a loose TXI replacing the TPC's own. Also whether it is a cube map
/// and how many flip-book frames it has.
#[cfg(feature = "probes")]
pub fn texture_facts(
    resolver: &Resolver,
    name: &str,
) -> Option<(asset_odyssey::texture::TextureFacts, bool, usize)> {
    todo!()
}
/// The texture the games would pick for a name: the highest layer's TPC or
/// TGA, TPC first within a layer (`Resolver::find_any`).
/// One that is there but does not read is warned of, once a name, and
/// drawn as a missing one. One larger than the GPU takes is reduced to fit
/// (`scene::fit_to_gpu`).
type LocationKey = (std::path::PathBuf, u64, u64);
type TextureKey = (LocationKey, Option<LocationKey>);
type ModelFileKey = (LocationKey, Option<LocationKey>);
type ModelFxKey = (ModelFileKey, Vec<Option<ModelFileKey>>);
struct LruCache<K, V> {
    entries: Vec<(K, V, usize)>,
    total_bytes: usize,
    max_entries: usize,
    max_bytes: usize,
}
impl<K: PartialEq, V> LruCache<K, V> {
    const fn new(max_entries: usize, max_bytes: usize) -> Self {
        Self {
            entries: Vec::new(),
            total_bytes: 0,
            max_entries,
            max_bytes,
        }
    }
}
static PARSED_MODELS: Mutex<LruCache<ModelFileKey, Arc<Model>>> = Mutex::new(
    LruCache::new(96, 0),
);
static MODEL_IRS: Mutex<LruCache<ModelFileKey, Arc<ModelIr>>> = Mutex::new(
    LruCache::new(512, 0),
);
static MODEL_FX: Mutex<LruCache<ModelFxKey, Arc<ModelFx>>> = Mutex::new(
    LruCache::new(256, 0),
);
static TEXTURES: Mutex<LruCache<TextureKey, Arc<TextureIr>>> = Mutex::new(
    LruCache::new(1024, 192 * 1024 * 1024),
);
/// The session crate's parallel map, which keeps the results in order.
pub(crate) use session::par_map;
pub fn texture(resolver: &Resolver, name: &str) -> Option<TextureIr> {
    todo!()
}
impl LoadedScene {}
/// Key suffix used in `textures` for companion directional GI lightmaps
/// loaded alongside a baked `.klm` or `.png` (`<name>.dir.png`).
pub const DIR_LIGHTMAP_SUFFIX: &str = ".kjk_dir";
/// One bake source (folder or packed mod archive prefix), indexed once.
#[derive(Debug)]
struct BakeFolder {
    source: crate::level_data::BakeSource,
    /// Its baked lightmaps, by lowercase stem -> file name in `source`.
    lightmaps: BTreeMap<String, String>,
    /// Optional baked directional GI lightmaps (`<name>.dir.png`), by lowercase
    /// stem -> file name in `source`.
    dir_lightmaps: BTreeMap<String, String>,
    /// How much of its stored light each baked lightmap takes: `fill.txt`,
    /// which `kjk detail-bake --fill-stored` writes.
    fills: BTreeMap<String, f32>,
    /// The least share of its stored linear light each texel of a baked
    /// lightmap shows: `floor.txt`. The bake writes it for a module with the
    /// stored fill, so a wall that no lamp reaches is not black (`FILL_FLOOR`
    /// in `crates/launcher/src/detail_bake/gpu.rs`).
    floors: BTreeMap<String, f32>,
    /// Whether the bake asks for its rooms' surfaces with no lightmap to be
    /// dark (`unlit.txt`, `dark_unlit`).
    unlit: bool,
    /// The lightmaps the set shows from the player's own stored lightmaps
    /// at their stored light, by name in lower case
    /// (`stored_fill::STORED_FILE`). It holds no PNG of them.
    stored: BTreeSet<String>,
    /// Its fingerprint (`bake_fingerprint::FILE`). `None` for a set baked
    /// before the baker wrote one, which the game shows as it is. The reason
    /// for a file that does not read, and the game then shows none of it.
    stamp: Option<Result<crate::bake_fingerprint::Fingerprint, String>>,
}
/// The installed download's area folder paths (`lighting_bakes::folders`), listed
/// lazily without reading every area's files on first load.
static DOWNLOAD_PATHS: std::sync::LazyLock<Vec<std::path::PathBuf>> = std::sync::LazyLock::new(||
{
    let paths = crate::lighting_bakes::folders();
    if !paths.is_empty() {
        bevy::log::info!(
            "the baked lightmaps of the lighting download: {} areas", paths.len()
        );
    }
    paths
});
/// The folders that `KJK_DETAIL_BAKES` names (`variable_folders`).
static VARIABLE_PATHS: std::sync::LazyLock<Vec<std::path::PathBuf>> = std::sync::LazyLock::new(
    variable_folders,
);
/// Loaded official download `BakeFolder` entries keyed by their index in
/// `DOWNLOAD_PATHS`.
static LOADED_DOWNLOAD_FOLDERS: std::sync::Mutex<
    BTreeMap<usize, Option<Arc<BakeFolder>>>,
> = std::sync::Mutex::new(BTreeMap::new());
/// How much of a bake folder the game takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FolderUse {
    /// The lightmaps, their fills, the probes and the placeables' light.
    Whole,
    /// Everything but the placeables' light.
    Lightmaps,
    /// Nothing. The area is drawn as if no bake existed for it.
    Nothing,
}
/// A bake source that the game takes something of for an area.
#[derive(Debug, Clone)]
struct Used {
    folder: Arc<BakeFolder>,
    using: FolderUse,
    /// How the set fits the player's files, for a set with exact lines.
    fit: Option<Arc<crate::bake_fingerprint::Fit>>,
}
/// A stamped set's verdict over the player's files, and its fit when it has
/// exact lines.
#[derive(Debug, Clone)]
struct Judged {
    verdict: crate::bake_fingerprint::Verdict,
    fit: Option<crate::bake_fingerprint::Fit>,
}
/// Judges the set stamped `stamp` over the player's files `current`. A set
/// without exact lines is judged by `rooms` and `placeables` alone
/// (`bake_fingerprint::verdict`). A set with them is judged lightmap by
/// lightmap (`bake_fingerprint::fit`). It is refused when no baked lightmap
/// matches, and the area is then drawn with the game's own lighting. A set
/// that fits in full ranks as `Whole`. A set that fits in part ranks as
/// `LightmapsOnly`, but the game still takes the light of each placeable
/// that matches.
fn judge(
    stamp: &crate::bake_fingerprint::Fingerprint,
    current: &crate::bake_fingerprint::Current,
) -> Judged {
    todo!()
}
/// Whether the used folder `folder` holds a bake of area `area` (its
/// resref) of module `module`. A folder with a fingerprint names its area
/// there. A folder without one, which only a developer's variable lists, is
/// known by its own name or the name of the folder over it, which the bake
/// names after the area (`bake/<round>/<area>/b`). An installed download's
/// set is the area's folder itself. The module's name counts too, for a
/// folder named after it.
fn holds_area(folder: &BakeFolder, area: &str, module: &str) -> bool {
    todo!()
}
/// Whether area `area` of module `module` has a used bake that asks for its
/// rooms' surfaces with no lightmap to be dark: the bake's set holds
/// `unlit.txt`. `bake.sh` writes the file for a module whose entry in
/// `data/lights/bake.toml` has `dark_unlit = true`. Nar Shaddaa's tunnels
/// (305nar) have no lightmap, and the game showed them at half of full
/// light, which the owner called too bright (21 November 2026). The area is
/// matched by its resref (`holds_area`), so a KOTOR 1 area such as `m13aa`
/// of module `danm13` is found too. `used` holds the module's used folders.
fn dark_unlit(used: &[Used], area: &str, module: &str) -> bool {
    todo!()
}
/// Under the baked trial, the probes the bake wrote for the rooms of
/// `rooms` (`probes.txt` in a set of `bake_folders`): each one's room, its
/// place (game space) and the light on its six sides. `None` when no set
/// holds a probe of these rooms. A set baked before the bake wrote probes
/// has no file, and the game makes its probes from the lightmaps.
///
/// Under `KJK_PROBE_SUN=on` the probes come from `probes-sun.txt` instead,
/// with their light without the sun and their share of it, and the second
/// part is the sun (`light_probes::ProbeSun`).
///
/// A probe whose room takes its fill from the stored light holds its light
/// without it, and the game adds the fill from the player's own stored
/// lightmap (`stored_fill`). A file of an older bake holds that fill from
/// the games' own lightmaps and has no `format` line. The game takes none
/// of it and makes its probes from the lightmaps.
/// Baked probes loaded from `used` folders: either Phase 3 indirect-only
/// 3D probes (`probes-hybrid.txt`, loaded automatically when present) or legacy
/// trial probes (`probes-sun.txt` / `probes.txt` under `KJK_BAKED_PROBES=on`).
struct LoadedBakedProbes {
    probes: Option<Vec<crate::light_probes::BakedProbe>>,
    sun: Option<crate::light_probes::ProbeSun>,
    sun2: Option<(bevy::math::Vec3, bevy::math::Vec3)>,
    hybrid: bool,
}
const DEAD_KLM_FLOOR: f32 = 0.85;
/// Where an area's load finds its stored lightmaps: the resolver, and the
/// stored lightmaps that baked ones replaced (`baked_lightmaps`).
#[derive(Clone, Copy)]
struct Stored<'a> {
    resolver: &'a Resolver,
    lightmaps: &'a BTreeMap<String, TextureIr>,
    dead_klms: &'a BTreeSet<String>,
}
/// The stored lightmaps that the probes and placeables of a bake's set read
/// their fill from (`stored_fill`), each decoded once, with the set's fills
/// and floors.
struct StoredFills<'a> {
    stored: Stored<'a>,
    folder: &'a BakeFolder,
    texels: BTreeMap<String, Option<crate::stored_fill::StoredTexels>>,
    /// How many places named a lightmap that the game could not read.
    missed: usize,
}
impl<'a> StoredFills<'a> {
    fn new(stored: Stored<'a>, folder: &'a BakeFolder) -> StoredFills<'a> {
        todo!()
    }
    /// The stored level at texel `texel` of `map`, and the fill and the
    /// floor the set gives that lightmap. `None` where the set gives it
    /// neither, or where the stored lightmap does not read.
    fn parts(
        &mut self,
        map: &crate::stored_fill::StoredMap,
        texel: usize,
    ) -> Option<(Vec3, Option<f32>, Option<f32>)> {
        todo!()
    }
}
/// Each lit placeable of the scene, by its object: its model's number in
/// the scene, its name and which of its meshes the bake may light.
type LitPlaceables = BTreeMap<u32, (usize, String, Arc<Vec<bool>>)>;
/// The folders of baked lightmaps that `KJK_DETAIL_BAKES` names (one folder a
/// line, for a run that goes through many areas such as `walk::step`). A line
/// that starts with `#` is a comment. Single-area overrides use `--bake <folder>`.
fn variable_folders() -> Vec<std::path::PathBuf> {
    todo!()
}
/// Puts each baked lightmap of the folders `used` in the place of the
/// stored lightmap of its name in `textures` (`detail_baked`), and gives
/// back the stored lightmaps it replaced along with any dead-`.klm` lightmap
/// names that fell back to stored floor, by name in lower case.
/// `room_lightmaps` names, in lower case, the lightmaps that the area's
/// room meshes draw.
fn baked_lightmaps(
    used: &[Used],
    room_lightmaps: &BTreeSet<String>,
    textures: &mut BTreeMap<String, TextureIr>,
) -> (BTreeMap<String, TextureIr>, BTreeSet<String>) {
    todo!()
}
/// Where the picture of a lightmap of the area comes from (`lightmap_source`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Picture<'a> {
    /// A linear HDR `.klm` lightmap made by the Phase 2+ baker.
    Klm(&'a str),
    /// The PNG the bake made of it, with the folder's fill and floor.
    Png(&'a str),
    /// The player's stored lightmap at half its light, because the folder
    /// names it in `stored.txt`. The folder's fill and floor apply as to a
    /// PNG.
    Stored,
    /// The player's stored lightmap at half its light, with no fill and no
    /// floor. This is a room lightmap whose PNG does not fit the player's
    /// rooms, or one that the bake never saw.
    FallBack,
}
/// Where the picture of lightmap `key` (in lower case) comes from: the last
/// folder of `used` that knows it, and how. `None` where the game keeps the
/// stored lightmap as it is.
///
/// A folder with exact lines judges only the lightmaps of the room meshes
/// (`room_lightmaps`). The shader doubles every lightmapped room surface of
/// a baked area, because a PNG is stored at half its level. A room
/// lightmap that the game cannot show from a PNG is therefore drawn from
/// its stored lightmap at half its light, so that it shows its stored
/// light. The fill and the floor were made for the PNG, so they do not
/// apply to it. A backdrop the bake knew and left alone, and did not name
/// in `stored.txt`, is kept as it is, so it shows at twice its stored
/// light, as the owner approved.
fn lightmap_source<'a>(
    used: &'a [Used],
    room_lightmaps: &BTreeSet<String>,
    key: &str,
) -> Option<(&'a BakeFolder, Picture<'a>)> {
    todo!()
}
/// The picture the game draws for the stored lightmap `texture` of name
/// `name`, from the folders `used` (`lightmap_source`). `None` where the
/// game keeps the stored lightmap. A PNG is the larger lightmap
/// `kjk detail-bake` made (`docs/LIGHTING-PLAN.md`, step 10). A picture made
/// from the stored lightmap is at its stored light (`stored_fill::backdrop`).
/// The picture keeps the stored one's facts and has one level, because a
/// smaller level would mix the light of faces that lie side by side on the
/// lightmap.
type DirLightmapRef<'a> = (&'a crate::level_data::BakeSource, &'a str);
#[cfg(feature = "probes")]
fn detail_baked<'a>(
    used: &'a [Used],
    room_lightmaps: &BTreeSet<String>,
    name: &str,
    texture: &TextureIr,
) -> Option<(TextureIr, Option<DirLightmapRef<'a>>)> {
    todo!()
}
pub fn model(resolver: &Resolver, name: &str) -> Result<Option<ModelIr>, String> {
    todo!()
}
pub(crate) fn model_arc(
    resolver: &Resolver,
    name: &str,
) -> Result<Option<Arc<ModelIr>>, String> {
    todo!()
}
/// A model's MDL and MDX as parsed, with the models its reference nodes
/// name hung under them (`Model::attach_references`). A reference to a
/// model that is missing, does not read, or refers back to a model it hangs
/// under is left empty, with a warning.
pub fn parsed(resolver: &Resolver, name: &str) -> Result<Option<Model>, String> {
    todo!()
}
pub(crate) fn parsed_arc(
    resolver: &Resolver,
    name: &str,
) -> Result<Option<Arc<Model>>, String> {
    todo!()
}
/// Makes the last keys of a model's clip its rest pose: each keyed node
/// moved by its position key (reone's rest + key), its alpha and
/// self-illumination those the clip ends on. A mine whose dome shows is
/// drawn so: its `detect` clip ends with its trigger's dome raised, lit
/// and opaque (`made`).
pub(crate) fn held(model: &mut Model, clip: &str) {
    todo!()
}
/// Loads every texture and lightmap the placed models name.
pub(crate) fn textures<'m>(
    resolver: &Resolver,
    models: impl IntoIterator<Item = &'m Placed>,
) -> (BTreeMap<String, TextureIr>, Vec<String>) {
    todo!()
}
/// What the scene draws where it names `name`, a texture in its `missing`:
/// per use, as reone and xoreos agree, except where noted.
/// - A lightmap: the mesh without one (a room's diffuse at full
///   brightness, an object lit at runtime).
/// - A diffuse whose mesh's lightmap loads: the lightmap alone (xoreos;
///   reone draws nothing, QUIRKS Q-0133).
/// - Any other diffuse: nothing, the mesh is not drawn.
/// - An env map: none.
/// - A body texture: the body model's own textures (reone, Q-0132).
pub fn stand_in(scene: &LoadedScene, name: &str) -> String {
    todo!()
}
pub struct ResolverSource<'a>(pub &'a Resolver);
impl Source for ResolverSource<'_> {
    fn read(&self, resref: &str, restype: ResType) -> Option<Vec<u8>> {
        todo!()
    }
    fn lent_script(&self, resref: &str) -> bool {
        todo!()
    }
    fn door_tag_from_git(&self) -> bool {
        todo!()
    }
    fn lent_icon_map(&self) -> BTreeMap<u16, u16> {
        todo!()
    }
    fn power_shapes(&self) -> Vec<(String, String, u8)> {
        todo!()
    }
    fn saber_styles(&self) -> Vec<asset_odyssey::module::StyleRow> {
        todo!()
    }
    fn exists(&self, resref: &str, restype: ResType) -> bool {
        todo!()
    }
    fn talk(&self) -> Option<std::sync::Arc<fmt_odyssey::tlk::Tlk>> {
        todo!()
    }
}
/// Every room of the module's entry area at its layout position.
/// The archives of the modules that hold a creature's armour and its
/// headgear, when each is a module's own (`fmt_odyssey::module_of`).
pub type Owners<'a> = (Option<&'a Resolver>, Option<&'a Resolver>);
/// The archives of the modules that hold a kept creature's armour, its
/// headgear, and the items in its right and left hands (`Kept::items`),
/// each when it is a module's own.
pub type KeptOwners<'a> = [Option<&'a Resolver>; 4];
/// The scene's source, with one module's own item templates behind it. A
/// party member may wear a module's own armour far from that module (Echoes
/// of the Republic's robe from Sleheyron's palace). Its template is then
/// read from that module, as the original keeps the whole item with the
/// character. Without it the body was drawn bare.
pub(crate) struct OwnItems<'a> {
    pub(crate) scene: &'a ResolverSource<'a>,
    pub(crate) owner: Option<ResolverSource<'a>>,
}
impl OwnItems<'_> {}
impl Source for OwnItems<'_> {
    fn read(&self, resref: &str, restype: ResType) -> Option<Vec<u8>> {
        todo!()
    }
    fn exists(&self, resref: &str, restype: ResType) -> bool {
        todo!()
    }
    fn lent_script(&self, resref: &str) -> bool {
        todo!()
    }
    fn door_tag_from_git(&self) -> bool {
        todo!()
    }
    fn talk(&self) -> Option<std::sync::Arc<fmt_odyssey::tlk::Tlk>> {
        todo!()
    }
}
/// The rooms of a module's entry area alone, placed as its scene places
/// them (`module_scene_with`), with the area's remaster data: what `kjk
/// bake-walls` shapes, without loading the rest of the area.
pub struct AreaRooms {
    pub rooms: Vec<RoomView>,
    pub models: Vec<Placed>,
    pub area_data: Arc<crate::area_data::AreaData>,
}
/// The lightmaps, in lower case, that the room meshes of `rooms` draw: the
/// meshes not hung under a reference node, as the renderer lights them as
/// rooms.
fn room_lightmaps(rooms: &[RoomView], models: &[Placed]) -> BTreeSet<String> {
    todo!()
}
/// What an area's grass patches are placed by (`grass_setup`).
struct GrassSetup<'a> {
    /// KOTOR's rules for the area's grass, when it has grass.
    placing: Option<&'a AreaGrass>,
    /// The surfaces grass grows on; none when there is no grass to draw.
    grassy: Vec<bool>,
    /// Each surface's lowercase label, when it is walkable and not water,
    /// which a flora layer that grows on walkable ground
    /// (`flora::Ground::Walk`) chooses its surfaces from.
    walkable: Vec<Option<String>>,
    /// Whether the area draws grass: its texture is in the install and some
    /// surface grows it.
    has_grass: bool,
    /// The area's flora (`flora`), when it has a file.
    flora: Option<crate::flora::Flora>,
    /// A prototype shape asked for in an area without a flora file, for a
    /// test (`grass_blades::density`).
    prototype: bool,
}
impl GrassSetup<'_> {
    /// Whether the area draws shaped grass (`grass_blades`), which chooses
    /// its plants by the walkmesh of every room.
    fn shaped(&self) -> bool {
        todo!()
    }
}
/// The grass of `area` without its patches, and what its patches are
/// placed by: KOTOR's grass, the surfaces it grows on, and the area's flora
/// file (`area_data`) or a prototype shape for a test.
fn grass_setup<'a>(
    resolver: &Resolver,
    area: &'a asset_odyssey::module::AreaIr,
    area_data: &crate::area_data::AreaData,
) -> (Option<SceneGrass>, GrassSetup<'a>) {
    todo!()
}
/// A room's grass: KOTOR's tufts, the walkmesh's lightmap under them, their
/// ground light, the lightmap of the room's replacement under them, and the
/// shaped grass's tufts (`GrassPatch`).
type RoomGrass = (
    Vec<asset_odyssey::grass::Tuft>,
    Option<String>,
    Vec<[f32; 3]>,
    Option<String>,
    Option<BladeTufts>,
);
/// Tufts of one layer this close (metres) on every axis are one plant
/// placed twice (`drop_twin_tufts`).
const TWIN_M: f32 = 0.02;
/// A tuft's layer and its place in `TWIN_M` steps.
type TwinCell = (u8, i64, i64, i64);
/// Keeps one of each pair of shaped tufts that stand at the same place in
/// the same layer. A layer places its tufts face by face from each face's
/// corners, so a face that a room's model holds twice (402dxn has 2,576
/// such tufts) grows the same plant twice, drawn twice at the same depth.
/// The copy kept is the one with the brighter ground light.
fn drop_twin_tufts(patches: &mut [GrassPatch]) {
    todo!()
}
/// The fast path of a flora file's reload (`area_data::AreaData::reload`):
/// the grass of the loaded area `scene` placed again from its remaster
/// data's flora, with the rest of the scene kept. The grass is drawn again
/// once `grass::FloraRedraw` changes. An area without grass has nothing to
/// place.
pub fn rebuild_flora(scene: &mut LoadedScene) -> Result<(), String> {
    todo!()
}
/// The placing of an area's plants again, which owns what it reads, so it
/// can run on another thread while the scene keeps drawing. `new` takes it
/// from the loaded scene, and `run` places the plants and makes their
/// shapes. The caller puts the result in `LoadedScene::grass`.
pub struct FloraJob {
    source: GrassSource,
    area_data: Arc<crate::area_data::AreaData>,
    /// The grass texture and the lightmaps the plants are chosen with.
    textures: BTreeMap<String, TextureIr>,
    /// The names of the textures looked for, found or not.
    looked_for: std::collections::BTreeSet<String>,
}
impl FloraJob {
    /// The job that places `scene`'s plants again from `area_data`.
    pub fn new(
        scene: &LoadedScene,
        area_data: Arc<crate::area_data::AreaData>,
    ) -> Result<FloraJob, String> {
        todo!()
    }
    /// The area's grass placed again from the job's area data, with its
    /// plants' shapes ready. `None` when the area has no grass.
    pub fn run(&self) -> Option<SceneGrass> {
        todo!()
    }
}
/// The scene of `ir`'s area `area` using `level_data` and an optional `--bake`
/// folder override (`bake_override`).
pub fn module_scene_with(
    resolver: &Resolver,
    game: Game,
    ir: &ModuleIr,
    area: usize,
    level_data: Arc<crate::level_data::LevelData>,
    bake_override: Option<&std::path::Path>,
) -> Result<LoadedScene, String> {
    todo!()
}
/// A body model wearing `texture` (`appearance.2da`'s, when the install
/// has it): as reone retextures, every body mesh, textured or not (the
/// TSL soldier bodies' torso and arms name none of their own).
pub(crate) fn retexture(body: &mut ModelIr, texture: Option<&str>) {
    todo!()
}
/// A head model wearing `texture` (`creature::CreatureLook::head_texture`)
/// on every mesh that has a texture, as the executables replace a head's
/// texture for its alignment.
pub(crate) fn retexture_head(head: &mut ModelIr, texture: Option<&str>) {
    todo!()
}
#[cfg(feature = "probes")]
pub mod bake_probes;
#[cfg(feature = "probes")]
pub mod kept_probes;
#[cfg(feature = "probes")]
pub mod undrawn_probes;
/// How a creature of alignment `good_evil` (none known: neutral) is dressed
/// in `game` (`alignment_look`).
pub(crate) fn aligned_of(game: Game, good_evil: Option<u8>) -> creature::Aligned {
    todo!()
}
/// What the party table keeps of a companion made from a template that no
/// module of the session ships (`sim::Level::template`). KOTOR keeps the
/// whole creature in its party table, so a module that lacks the template
/// still draws it. Dark side Bastila is one: her template is the Temple
/// Summit's own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Kept {
    /// Its `appearance.2da` row.
    pub appearance: u32,
    /// The items its template equips on its body and its head (UTI
    /// resrefs).
    pub armour: Option<String>,
    pub headgear: Option<String>,
    /// The items its template holds in its right and left hands.
    pub weapons: [Option<String>; 2],
    /// Its alignment as the party table keeps it.
    pub good_evil: Option<u8>,
}
impl Kept {
    /// What `facts` (a creature's) keep of its look; `None` for one that
    /// names no `appearance.2da` row.
    pub fn of(facts: &sim::module::ObjectData) -> Option<Kept> {
        todo!()
    }
    /// Its armour, its headgear, and the items in its right and left hands,
    /// in that order (`KeptOwners` follows the same order).
    pub fn items(&self) -> [Option<&str>; 4] {
        todo!()
    }
}
/// What placing creatures reads once and reports: every model read (by
/// name; `None` where the install lacks it), each template's look and each
/// humanoid body's scripted clips, and what was placed, refused or missing.
#[derive(Default)]
pub(crate) struct CreatureLoad {
    pub models: BTreeMap<String, Option<ModelIr>>,
    looks: BTreeMap<String, Result<creature::CreatureLook, creature::CreatureRefusal>>,
    /// The tables the looks read, read once.
    tables: asset_odyssey::tables::Tables,
    /// Base-game `appearance.2da` / `heads.2da` cache for fallback when a
    /// modded `appearance.2da` references a model absent from the install.
    base_tables: asset_odyssey::tables::Tables,
    /// Each body's named clips (by body, whether it is a creature type,
    /// and the creature clip's name), looked up once.
    named: BTreeMap<(String, bool, &'static str), Option<Arc<AnimationIr>>>,
    acted: BTreeMap<String, Vec<(u16, Arc<AnimationIr>)>>,
    /// The robe and cape solvers made for the bodies (`loose_parts::worn`).
    loose: crate::loose_parts::Wearables,
    /// Each body's emitters (`None`: it has none), read once.
    emitters: BTreeMap<String, Option<OwnFx>>,
    /// Death lines' clips by sound, read once (`None`: not in the install).
    cries: BTreeMap<String, Option<audio::Clip>>,
    /// Creatures placed, and the weapons placed in their hands.
    pub placed: usize,
    pub weapons: usize,
    /// Templates whose look did not resolve, bodies with no idle whose
    /// supermodel chain is broken, models the install lacks.
    pub refusals: Vec<String>,
    pub missing_clips: Vec<String>,
    pub missing_models: Vec<String>,
    /// Body textures `appearance.2da` names that the install lacks: those
    /// bodies keep their model's own textures.
    pub missing_body_textures: Vec<String>,
    /// One line per creature: models and hook positions (for checking).
    pub notes: Vec<String>,
    /// The area's `DefaultEnvMap` (`creature::EnvMap::AreaDefault`).
    pub default_envmap: Option<String>,
}
impl CreatureLoad {
    /// `template`'s look, read the first time.
    fn look(
        &mut self,
        resolver: &Resolver,
        template: &str,
    ) -> &Result<creature::CreatureLook, creature::CreatureRefusal> {
        todo!()
    }
    /// How many refusals and missing models are noted so far: what
    /// `why_not_drawn` reads past.
    pub fn noted(&self) -> (usize, usize) {
        todo!()
    }
    /// Why a creature placed since `noted` gave `since` was not drawn: its
    /// look's refusal (an `appearance.2da` row the install lacks, or one
    /// naming no body), or the body model the install lacks.
    pub fn why_not_drawn(&self, (refusals, models): (usize, usize)) -> String {
        todo!()
    }
    /// Whether `resolver` has `template` (a module's own creatures are in
    /// its archives only).
    pub fn has(&mut self, resolver: &Resolver, template: &str) -> bool {
        todo!()
    }
    /// Creature `object` of `template`, standing at `position` with the
    /// bearing `facing`, in its rest pose: its body (with its body texture),
    /// its head at the body's `headhook`, and its weapons in its hands,
    /// pushed onto `models`. How the views animate it, or `None` when its
    /// look does not resolve or its body is missing.
    pub fn place(
        &mut self,
        (resolver, game): (&Resolver, Game),
        (object, template): (u32, &str),
        (position, facing): ([f32; 3], f32),
        models: &mut Vec<Placed>,
    ) -> Result<Option<CreatureView>, String> {
        todo!()
    }
    /// A creature of `appearance.2da` row `appearance` wearing `armour` (a
    /// UTI) or nothing on its body, put on or taken off as `dressing` says,
    /// and `headgear` (a UTI) or nothing on its head, with the head of
    /// `heads.2da` row `head` where one is given (else the row's own),
    /// dressed for `aligned`, as `place` places one of a template. `owners`
    /// are the archives of the modules that hold the armour and the
    /// headgear when they are a module's own (`worn_model`).
    pub fn place_appearance(
        &mut self,
        (resolver, game): (&Resolver, Game),
        (appearance, (armour, dressing), head, headgear): Outfit<'_>,
        (armour_owner, owner): Owners<'_>,
        aligned: creature::Aligned,
        (position, facing): ([f32; 3], f32),
        models: &mut Vec<Placed>,
    ) -> Result<Option<CreatureView>, String> {
        todo!()
    }
    /// A creature whose template no module of the session ships, placed as
    /// `place` places one of a template. Its look is built from what the
    /// party table keeps of it (`Kept`). `owners` are the archives of the
    /// modules that hold its armour, its headgear and its weapons when they
    /// are a module's own (`OwnItems`, `worn_model`). Its sound set is not
    /// kept, so it has none.
    pub fn place_kept(
        &mut self,
        (resolver, game): (&Resolver, Game),
        (object, template, kept): (u32, &str, &Kept),
        [armour_owner,
        headgear_owner,
        right_owner,
        left_owner,
        ]: KeptOwners<'_>,
        (position, facing): ([f32; 3], f32),
        models: &mut Vec<Placed>,
    ) -> Result<Option<CreatureView>, String> {
        todo!()
    }
}
/// The viewers' field of view (degrees): `camerastyle.2da`'s first row's
/// view angle.
pub const DEFAULT_VIEW_ANGLE: f32 = 55.0;
/// Model + walkable world-space triangles exported for a single room.
pub type RoomExport = (Option<ModelIr>, Vec<[[f32; 3]; 3]>);
/// The walkable faces of a room's walkmesh. Room walkmeshes are stored in
/// world space (reone adds them to the scene untransformed).
fn floor(
    resolver: &Resolver,
    room: &str,
    walkable: &[bool],
) -> Result<Vec<[[f32; 3]; 3]>, String> {
    todo!()
}
/// The model `item` (an item template) is drawn with: read from `source`,
/// else, for a module's own template (`sim::inventory::own_template`), from
/// `owner`, the archives of the module that holds it. A party member may
/// wear such an item far from that module (Davik's Visor, from his estate
/// on Taris), where `source` lacks its template.
pub fn worn_model(
    owner: Option<&Resolver>,
    source: &ResolverSource,
    tables: &mut asset_odyssey::tables::Tables,
    item: &str,
) -> Option<String> {
    todo!()
}
/// A model through a per-load cache.
/// `headgear` (a model) hung on the head `models[head]` at its
/// `gogglehook`, as reone hangs a mask: it follows that node, as a weapon
/// follows its hand. Nothing for a head without the hook; the model's
/// name when the install lacks it.
pub fn hang_headgear(
    cache: &mut BTreeMap<String, Option<ModelIr>>,
    resolver: &Resolver,
    models: &mut Vec<Placed>,
    head: usize,
    headgear: Option<&str>,
) -> Result<Option<String>, String> {
    todo!()
}
pub fn cached(
    cache: &mut BTreeMap<String, Option<ModelIr>>,
    resolver: &Resolver,
    name: &str,
) -> Result<Option<ModelIr>, String> {
    todo!()
}
pub(crate) enum ModelCache<'a, 'b> {
    Owned(&'a mut BTreeMap<String, Option<ModelIr>>),
    Shared {
        base: &'a BTreeMap<String, Option<ModelIr>>,
        extra: &'b mut BTreeMap<String, Option<ModelIr>>,
    },
}
impl ModelCache<'_, '_> {}
/// The clip `name` that the function `clip` finds in the chain of
/// `models[at]`, as that model plays it. A model hung on another model, such
/// as a head on its body, holds its rigid nodes at its own rest where the
/// clip keys them only at the rest of the model it hangs on or of one of
/// that model's supermodels (`head_rest_turns_in_chain`).
pub fn placed_clip(
    cache: &mut BTreeMap<String, Option<ModelIr>>,
    resolver: &Resolver,
    game: Game,
    (models, at): (&[Placed], usize),
    name: &str,
) -> Result<Option<Arc<AnimationIr>>, String> {
    todo!()
}
/// A clip by name from a model or its supermodel chain (as reone
/// finds it: the model's own first, then its supermodel's).
/// The chain stops at `null`, an empty name, a missing model, or a model
/// already seen.
pub fn clip(
    cache: &mut BTreeMap<String, Option<ModelIr>>,
    resolver: &Resolver,
    game: Game,
    model: &ModelIr,
    name: &str,
) -> Result<Option<Arc<AnimationIr>>, String> {
    todo!()
}
pub(crate) fn clip_in(
    cache: &mut ModelCache<'_, '_>,
    resolver: &Resolver,
    game: Game,
    model: &ModelIr,
    name: &str,
) -> Result<Option<Arc<AnimationIr>>, String> {
    todo!()
}
/// How many `(game, target, parent)` pairs each of `pair_cached`'s caches keeps.
const PAIR_CACHE_CAP: usize = 512;
/// A cache of what is worked out for a `(game, target, parent)` pair of
/// models. `None` stands for an empty result, so a pair with nothing to
/// adapt allocates nothing.
type PairCache<T> = Mutex<Option<LruCache<String, Option<Arc<T>>>>>;
/// `compute` for the pair `target` and `parent` in `game`, kept in `cache`
/// and worked out only the first time. `compute` returns `None` for an
/// empty result.
fn pair_cached<T>(
    cache: &PairCache<T>,
    game: Game,
    (target, parent): (&ModelIr, &ModelIr),
    compute: impl FnOnce() -> Option<T>,
) -> Option<Arc<T>> {
    todo!()
}
/// `asset_odyssey::anim::unsafe_rigid_nodes` by pair, so safe pairs check in
/// O(1).
static UNSAFE_RIGID_CACHE: PairCache<std::collections::HashSet<String>> = Mutex::new(
    None,
);
fn unsafe_rigid_nodes_cached(
    game: Game,
    target: &ModelIr,
    parent: &ModelIr,
) -> Option<Arc<std::collections::HashSet<String>>> {
    todo!()
}
/// `clip` as a model plays it when the rigid nodes in `turns` hold the
/// model's own rest (`asset_odyssey::anim::clip_holding_rigid_rest`). It is
/// `clip` itself when no node is held or there are no `turns`.
pub(crate) fn held_at_rest(
    clip: &Arc<AnimationIr>,
    turns: Option<&RestTurns>,
) -> Arc<AnimationIr> {
    todo!()
}
/// `asset_odyssey::anim::rigid_rest_turns` by pair.
static RIGID_REST_TURNS_CACHE: PairCache<RestTurns> = Mutex::new(None);
fn rigid_rest_turns_cached(
    game: Game,
    target: &ModelIr,
    parent: &ModelIr,
) -> Option<Arc<RestTurns>> {
    todo!()
}
/// `rigid_rest_turns_cached` for `head`, against `body` and against each
/// supermodel down `body`'s chain. A node gets the rest of every one of
/// these models whose rest differs from the head's, because the head plays
/// clips from all of them (`clip_in`). Unlike `head_unsafe_nodes_in_chain`,
/// the body itself is checked too, because the body's own clips also play
/// on the head. Returns `None` when no model gives any node.
fn head_rest_turns_in_chain(
    cache: &mut BTreeMap<String, Option<ModelIr>>,
    resolver: &Resolver,
    game: Game,
    body: &ModelIr,
    head: &ModelIr,
) -> Result<Option<Arc<RestTurns>>, String> {
    todo!()
}
/// Both rules for `head`'s rigid nodes under the clips of `body`'s chain
/// (`head_unsafe_nodes_in_chain` and `head_rest_turns_in_chain`).
pub(crate) fn head_rigid_in_chain(
    cache: &mut BTreeMap<String, Option<ModelIr>>,
    resolver: &Resolver,
    game: Game,
    body: &ModelIr,
    head: &ModelIr,
) -> Result<HeadRigid, String> {
    todo!()
}
/// Union of `unsafe_rigid_nodes_cached` for `head` against every supermodel in
/// `body`'s supermodel chain (`None` when every supermodel in the chain is safe
/// for `head`, the common case).
fn head_unsafe_nodes_in_chain(
    cache: &mut BTreeMap<String, Option<ModelIr>>,
    resolver: &Resolver,
    game: Game,
    body: &ModelIr,
    head: &ModelIr,
) -> Result<Option<Arc<std::collections::HashSet<String>>>, String> {
    todo!()
}
const MODEL_CLIPS_CAP: usize = 128;
type ModelClipsCache = LruCache<String, Arc<HashMap<String, Arc<AnimationIr>>>>;
/// Per-model animation index shared across every body in a chain for O(1) lookups.
static MODEL_CLIPS: Mutex<Option<ModelClipsCache>> = Mutex::new(None);
/// A body's clips for what scripts and the engine play on it:
/// `acting::clips` (with `creature`, a creature model's own `c…` name
/// first, `creature_clip`), `animations.2da`'s rows by number
/// (`creature::row_clips`: a round's swings and answers among them,
/// `acting::stance_of`), the first of each constant's names the body's
/// chain has.
pub fn scripted_clips(
    cache: &mut BTreeMap<String, Option<ModelIr>>,
    resolver: &Resolver,
    (game, creature): (Game, bool),
    body: &ModelIr,
) -> Result<Vec<(u16, Arc<AnimationIr>)>, String> {
    todo!()
}
/// A creature's clip: a creature model (types S and L) plays its `c…` name
/// (`cpause1`) when its chain has it; otherwise the shared name (`pause1`)
/// is played. reone and xoreos ask a creature model only for the `c…`
/// name; TSL's tank, mine and construction droids ship their idle only as
/// `pause1` (QUIRKS Q-0136).
pub fn creature_clip(
    cache: &mut BTreeMap<String, Option<ModelIr>>,
    resolver: &Resolver,
    game: Game,
    model: &ModelIr,
    creature_type: bool,
    creature: &str,
    shared: &str,
) -> Result<Option<Arc<AnimationIr>>, String> {
    todo!()
}
/// Every clip of `model`'s supermodel chain, its own first. A supermodel
/// that does not load ends the chain.
pub(crate) fn chain_clips(
    cache: &mut BTreeMap<String, Option<ModelIr>>,
    resolver: &Resolver,
    model: &ModelIr,
) -> Result<Vec<AnimationIr>, String> {
    todo!()
}
