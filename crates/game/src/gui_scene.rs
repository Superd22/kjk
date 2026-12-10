//! The screens' 3D views (`ui::vm::SceneView`): KOTOR draws a model in some
//! controls (the main menu's turning model, the character page's party
//! member, the upgrade bench's weapon). Each view the screens draw gets an
//! image the control's size on screen (`ui_view` draws the control's quad
//! from it) and, once its models are at hand, a camera of its own that
//! draws them into it, on a render layer nothing else is on.
//!
//! - The main menu: the model `menu_figure` picks (Malak, the story's Sith
//!   Lord, the player's character on an empty stage) looping `default`,
//!   with its smoke and mist, seen from its `camerahook` through the lens
//!   the games' 3D screens share (`STAGE_FOV`), lit by its own lights.
//! - A party member (the character sheet): its body and what hangs from it
//!   (head, weapons) as the scene drew them, its standing clip, on the
//!   sheet's stage `charrec_light` as reone builds it:
//!   at the stage's root facing its `camerahook`, seen from the hook 2
//!   high and lifted 1.7, the control's aspect wide. Behind it the stage's
//!   emitters in the pose of its alignment (`emitter_view`), a clip each 5
//!   points: dark's red fog and sparks, neutral's grey cloud, light's blue
//!   gas, streaks and stars.
//! - An item: its model (`baseitems.2da` `itemclass`, its variation), read
//!   off the frame; seen across its longest side.
//! - A party selection's companion: its `appearance.2da` body dressed by the
//!   item in its body slot, as a creature in the world is
//!   (`CreatureLoad::place_appearance`), standing at rest. In KOTOR 2 it
//!   stands on the character sheet's stage with its alignment's cloud.
//! - Character creation's class tiles: the body the tile's player portrait
//!   gives its class (`portraits.2da`, reone's columns) in plain clothes,
//!   idling on KOTOR 2's class selection stage with its smoke and lights
//!   (`class_figure`); and the character being made, whole on its sheet and
//!   its head on the portrait picker (`made_figure`).
//! - A model by name (the galaxy map's planet and galaxy): its `default`
//!   clip, seen from its `camerahook` (else its front), as tall as it is
//!   drawn, with its own emitters, lit by its own lights (a planet's aurora
//!   light). The galaxy is emitters alone, seen through the main menu's
//!   lens on black.
//!
//! A view no screen draws any more is despawned; its image stays for the
//! id (the screens' materials keep it), cleared when shown again.

use std::collections::{BTreeMap, BTreeSet};

use asset_odyssey::emitter::{EmitterIr, Params};
use asset_odyssey::hooks;
use asset_odyssey::model::Matrix;
use asset_odyssey::texture::{Blending, TextureIr};
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{
    ClearColorConfig, OrthographicProjection, PerspectiveProjection, Projection, RenderTarget,
    ScalingMode, SubCameraView,
};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::render::storage::ShaderBuffer;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use fmt_odyssey::mdl;
use ui::assets::GuiAssets;
use ui::draw::{DrawList, TextureId};
use ui::vm::SceneView;
use vfs::Game;
use vfs::resolver::Resolver;

use crate::lifecycle_view::{OverlayCamera, PictureWait};
use crate::material::{AreaLight, GpuLight, LightList, OdysseyMaterial};
use crate::scene::{ModelAssets, SceneContent, SceneModel, Spawner, bounds_where, to_mat4};
use crate::sim_host::{OwnSeat, PresentedSnapshot};
use crate::ui_composite::UiComposite;
use crate::ui_view::Ui;
use crate::viewer::{self, Placed};
use crate::warmup::{Compiled, Warmup};
use session::portraits::Portraits;

/// The first render layer the views take. Each shown view takes one layer of
/// its own, and gives it back when it is put away.
const FIRST_LAYER: usize = 16;
/// Dedicated render layers for the preloaded K1 and K2 main menu scenes so
/// both can stay spawned and toggle instantly without colliding. They are
/// below `FIRST_LAYER`, so no other view takes them.
const MENU_LAYER_K1: usize = 14;
const MENU_LAYER_K2: usize = 15;
/// The layers past the last one a view may take. Bevy builds a single layer
/// only below 64.
const END_LAYER: usize = 64;
/// The character sheet's stage.
const STAGE: &str = "charrec_light";
/// The sheet's camera, as K1's executable has it: level at the stage's hook
/// raised by the figure's own `camerahook` (a human's 1.63 m puts the view's
/// middle at 0.9 m), seeing 22.726° from top to bottom.
const STAGE_FOV: f32 = 22.726;
/// How far a figure without a `camerahook` raises the camera: a human's.
const STAGE_RAISE: f32 = 1.634;
/// The members the sheet sees from a hook of their own, by tag (K1's
/// executable: T3-M4 lower down, HK-47 and Zaalbar from further off), the
/// lens the same; the others, and a stage without the hook, `camerahook`.
const STAGE_HOOKS: [(&str, &str); 3] = [
    ("t3m4", "camerahookt"),
    ("hk47", "camerahookh"),
    ("zaalbar", "camerahookz"),
];
/// Seconds the stage's emitters run before it shows, at least (a stage
/// whose particles live longer runs until they are all out).
const STAGE_WARM: f32 = 4.0;

pub struct GuiScenePlugin;

/// The systems that keep the catalogue's 3D views going each frame, after
/// `want_staged` has spawned them (the catalogue's own system calls it).
pub(crate) struct StagedViewsPlugin;

/// The catalogue's views' systems, so the catalogue can order its own
/// around them.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct StagedViews;

impl Plugin for StagedViewsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GuiScenes>()
            .add_systems(
                Update,
                (
                    pose_views,
                    design_views,
                    crate::headgear_fit::fit,
                    layer,
                    view_samples,
                    crate::emitter_view::step,
                    particle_facts,
                )
                    .chain()
                    .in_set(StagedViews),
            )
            .add_systems(PostUpdate, (lighting_views, light_views))
            .add_systems(PostUpdate, blink_views.before(bevy::transform::TransformSystems::Propagate))
            .add_systems(PostUpdate, backdrops.after(bevy::camera::CameraUpdateSystems).before(bevy::transform::TransformSystems::Propagate));
    }
}

impl Plugin for GuiScenePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GuiScenes>()
            .add_systems(
                Update,
                (
                    want,
                    pose_views,
                    design_views,
                    crate::headgear_fit::fit,
                    hold_menu,
                    layer,
                    view_samples,
                    crate::emitter_view::step,
                    particle_facts,
                )
                    .chain()
                    .after(crate::ui_view::Stepped),
            )
            .add_systems(PostUpdate, (lighting_views, light_views))
            .add_systems(PostUpdate, blink_views.before(bevy::transform::TransformSystems::Propagate))
            .add_systems(PostUpdate, backdrops.after(bevy::camera::CameraUpdateSystems).before(bevy::transform::TransformSystems::Propagate));
    }
}

/// How a view's camera sees its models (game space): from `eye` (looking
/// along its -Z, its +Y up), an orthographic box `half` high each way, or
/// through `lens`.
#[derive(Clone, Copy)]
struct Frame {
    eye: Mat4,
    half: f32,
    lens: Option<Lens>,
}

/// A perspective view through a window: a plane `distance` ahead of the eye
/// and, on it, the window's `bottom` and `top` along the eye's up from its
/// axis (off the axis when the eye stands below the window); as wide as the
/// view's aspect.
#[derive(Clone, Copy)]
struct Lens {
    distance: f32,
    bottom: f32,
    top: f32,
}

impl Lens {
    /// The camera for an image `aspect` wide: the whole view symmetric about
    /// the axis, as tall as the window's farther edge, of which the window is
    /// the part shown (sizes as ratios, in thousandths of the window).
    fn camera(&self, aspect: f32) -> (PerspectiveProjection, SubCameraView) {
        let reach = self.top.abs().max(self.bottom.abs());
        let height = (self.top - self.bottom).max(1e-3);
        let unit = 1000.0 / height;
        let size = Vec2::new(1000.0 * aspect, 1000.0);
        let full = Vec2::new(2.0 * reach * unit * aspect, 2.0 * reach * unit);
        (
            PerspectiveProjection {
                fov: 2.0 * (reach / self.distance).atan(),
                near: 0.05,
                far: 50.0,
                ..default()
            },
            SubCameraView {
                full_size: full.round().as_uvec2(),
                offset: Vec2::new((full.x - size.x) / 2.0, (reach - self.top) * unit),
                size: size.round().as_uvec2(),
            },
        )
    }
}

/// A stage's emitters, posed, with their nodes' transforms, and their
/// textures; and its lights, posed, which light the figure.
struct Stage {
    emitters: Vec<(EmitterIr, Params, Matrix)>,
    textures: BTreeMap<String, TextureIr>,
    lights: Vec<GpuLight>,
    /// The light the view's moving meshes take from every side.
    ambient: [f32; 3],
    /// The gradient behind the figure, filling the view (`Backdrop`).
    backdrop: Option<head_live::portrait::Background>,
}

impl Stage {
    /// A stage of `lights` alone; none without lights (the view is lit
    /// flat).
    fn lit(lights: Vec<GpuLight>) -> Option<Stage> {
        (!lights.is_empty()).then(|| Stage {
            emitters: Vec::new(),
            textures: BTreeMap::new(),
            lights,
            ambient: [0.0; 3],
            backdrop: None,
        })
    }

    /// The stage with `backdrop` behind its figure.
    fn behind(self, backdrop: Option<head_live::portrait::Background>) -> Stage {
        Stage { backdrop, ..self }
    }
}

/// A view's models and their textures, and how to see them.
pub(crate) struct Ready {
    models: Vec<Placed>,
    textures: BTreeMap<String, TextureIr>,
    frame: Frame,
    stage: Option<Stage>,
    /// A point of the upright axis the figure turns about, when it can be
    /// posed (`ui::vm::Pose`).
    pivot: Option<Vec3>,
}

pub(crate) enum State {
    /// Not drawn now.
    Idle,
    Loading(Task<Result<Ready, String>>),
    Shown {
        camera: Entity,
        root: Entity,
        layer: usize,
    },
    /// Could not be read; not tried again.
    Failed,
    /// A still picture of another view (`SceneView::Still`), read back
    /// from that view's image.
    Reading(Copied),
    /// The still picture is in the view's image. It is kept as it is.
    Still,
}

/// The rows of a view's image the GPU copies back, once it has: the
/// image's width, its height and its bytes.
pub(crate) type Copied = std::sync::Arc<std::sync::Mutex<Option<Pixels>>>;

/// A picture's width, height and RGBA bytes.
pub(crate) type Pixels = (u32, u32, Vec<u8>);

/// The GPU asked to copy `source`'s pixels back, `width` by `height`. The copy fills the slot this gives back (`copied_pixels`).
pub(crate) fn read_back(commands: &mut Commands, source: &Handle<Image>, (width, height): (u32, u32)) -> Copied {
    use bevy::render::gpu_readback::{Readback, ReadbackComplete};
    let slot: Copied = std::sync::Arc::new(std::sync::Mutex::new(None));
    let filled = slot.clone();
    commands.spawn(Readback::texture(source.clone())).observe(move |read: On<ReadbackComplete>, mut commands: Commands| {
        if let Ok(mut filled) = filled.lock()
            && filled.is_none()
        {
            *filled = Some((width, height, read.data.clone()));
        }
        commands.entity(read.entity).despawn();
    });
    slot
}

/// The pixels a readback copied (`read_back`), once it has: the width, the height and the RGBA rows. The GPU pads each row it
/// copies to a multiple of 256 bytes, and the padding is taken out.
pub(crate) fn copied_pixels(slot: &Copied) -> Option<Result<Pixels, String>> {
    let (width, height, rows) = slot.lock().ok().and_then(|mut slot| slot.take())?;
    let row = width as usize * 4;
    let padded = rows.len() / height.max(1) as usize;
    if padded < row {
        return Some(Err(format!("{width} by {height} pixels came back as {} bytes", rows.len())));
    }
    Some(Ok((width, height, rows.chunks_exact(padded).flat_map(|line| &line[..row]).copied().collect())))
}

/// A view: its image and what it is up to.
struct Live {
    image: Handle<Image>,
    state: State,
    /// Where a posed view turns and how tall its frame is unposed, once
    /// shown.
    posing: Option<Posing>,
    /// Since when no screen asks for the view (`UNWANTED_FOR`).
    unwanted: Option<std::time::Instant>,
}

/// How long a view no screen asks for keeps its image before it is let go. The designer asks for a new view at each choice of the
/// portrait, so its old views would otherwise keep their images for good.
const UNWANTED_FOR: std::time::Duration = std::time::Duration::from_secs(2);

/// What a shown view is posed from (`pose_views`).
#[derive(Clone, Copy)]
struct Posing {
    pivot: Vec3,
    eye: Mat4,
    half: f32,
}

/// A preloaded main menu 3D scene for one campaign (`Kotor1` or `Kotor2`).
struct MenuScene {
    layer: usize,
    state: State,
}

/// The lowest layer no view in `taken` is on, if one is left. A view takes
/// a layer only while it is shown. A long game makes far more than 48
/// different views (party screens, character sheets at each alignment,
/// upgrade benches), and when each view kept its layer for good, the 49th
/// asked Bevy for layer 64 and the game crashed (issue 530).
fn free_layer(taken: &BTreeSet<usize>) -> Option<usize> {
    (FIRST_LAYER..END_LAYER).find(|layer| !taken.contains(layer))
}

/// The views, by their texture id.
#[derive(Resource, Default)]
pub struct GuiScenes {
    views: BTreeMap<u32, Live>,
    /// The views let go since the screens last looked (`take_freed`), by texture id.
    freed: Vec<u32>,
    /// Main menu 3D scenes by layer (`menu_layer(game)`), sharing the
    /// `SceneView::MainMenu` render target; only the active campaign's camera
    /// and root are enabled so switching campaigns is instant.
    menus: BTreeMap<usize, MenuScene>,
    menu: MenuHold,
    /// The poses the screens ask of their views this frame, by texture id.
    poses: BTreeMap<u32, ui::vm::Pose>,
    /// Our head as a screen asks its view to show it this frame
    /// (`ui::paint::ControlState::design`).
    design: Option<head_live::Design>,
    /// The pictures the game makes while it runs (`ui::pictures`), by texture id, and how many times one changed.
    pictures: BTreeMap<u32, Handle<Image>>,
    pictures_changed: u64,
}

/// The main menu's first showing (`hold_menu`): since its view was first
/// wanted, since its models were first drawn, and whether it has been
/// shown whole.
#[derive(Default)]
struct MenuHold {
    wanted: Option<PictureWait>,
    drawn: Option<PictureWait>,
    done: bool,
    held: bool,
}

impl GuiScenes {
    /// Whether the main menu is held back (`hold_menu`): the screens take
    /// no keys, pads or pointer meanwhile, as under a movie (`ui_view`).
    pub fn holding(&self) -> bool {
        self.menu.held
    }

    /// Whether the main menu has finished its initial hold and is visible.
    pub(crate) fn menu_shown(&self) -> bool {
        self.menu.done
    }

    /// Whether each 3D view `layers` ask for is read and in its place, or
    /// could not be read. The catalogue's state `views` waits on it, then
    /// on the views being drawn whole (docs/UI.md, "3D views in the
    /// catalogue").
    pub(crate) fn all_read(&self, layers: &[DrawList], gui: &GuiAssets) -> bool {
        let read =
            |state: Option<&State>| matches!(state, Some(State::Shown { .. } | State::Failed | State::Still));
        (layers.iter().flat_map(|layer| &layer.quads))
            .filter(|quad| quad.texture.0 >= TextureId::SCENES)
            .all(|quad| match gui.scene_of(quad.texture) {
                None => true,
                Some(SceneView::MainMenu) => {
                    read((self.menus.get(&menu_layer(gui.game))).map(|scene| &scene.state))
                }
                Some(_) => read(self.views.get(&quad.texture.0).map(|live| &live.state)),
            })
    }

    /// The views let go since this was last asked, by texture id. A screen that asks for one again gets a new image.
    pub(crate) fn take_freed(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.freed)
    }

    /// View `id`'s image (made the first time it is asked for).
    pub fn image(&mut self, id: TextureId, images: &mut Assets<Image>) -> Handle<Image> {
        self.views
            .entry(id.0)
            .or_insert_with(|| Live {
                image: images.add(target(1, 1)),
                state: State::Idle,
                posing: None,
                unwanted: None,
            })
            .image
            .clone()
    }

    /// Picture `id`'s image (`ui::pictures`), made blank the first time it is asked for.
    pub fn picture(&mut self, id: TextureId, images: &mut Assets<Image>) -> Handle<Image> {
        self.pictures
            .entry(id.0)
            .or_insert_with(|| images.add(crate::ui_view::screen_image(1, 1, &[0; 4], true)))
            .clone()
    }

    /// Picture `id` shows `image` from now on.
    pub(crate) fn set_picture(&mut self, id: TextureId, image: Image, images: &mut Assets<Image>) {
        let handle = self.picture(id, images);
        let _ = images.insert(&handle, image);
        self.pictures_changed += 1;
    }

    /// The size of picture `id`'s image, when it is a picture's.
    pub(crate) fn picture_size(&self, id: TextureId, images: &Assets<Image>) -> Option<Vec2> {
        let image = images.get(self.pictures.get(&id.0)?)?;
        Some(Vec2::new(image.width() as f32, image.height() as f32))
    }

    /// How many times a picture changed (`set_picture`).
    pub(crate) fn pictures_changed(&self) -> u64 {
        self.pictures_changed
    }

    /// Whether `game`'s main menu 3D scene is already spawned (or failed to
    /// load), so switching to it will not show a blank frame.
    pub fn main_menu_ready(&self, game: Game) -> bool {
        matches!(
            self.menus.get(&menu_layer(game)).map(|scene| &scene.state),
            Some(State::Shown { .. } | State::Failed)
        )
    }
}

fn menu_layer(game: Game) -> usize {
    match game {
        Game::Kotor2 => MENU_LAYER_K2,
        _ => MENU_LAYER_K1,
    }
}

/// A view's image keeps what its shaders output, the stored (encoded)
/// values, as the screens' image does: the screens read it as they read
/// any texture.
/// A view's image, which pictures can be copied from (`read_back`).
pub(crate) fn target(width: u32, height: u32) -> Image {
    let mut image = Image::new_target_texture(width, height, TextureFormat::Rgba8Unorm, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    image
}

/// A node's rest transform in its model (game space), by name.
fn node(models: &[Placed], name: &str) -> Option<Mat4> {
    let placed = models.first()?;
    let node = placed.ir.node(name)?;
    Some(to_mat4(&node.world))
}

/// The box the solid meshes of `models` fill: drawn (their texture at
/// hand), not glow (additive: a saber's blade planes), not hung from a hand
/// (a held weapon sits at its hand only once posed).
fn drawn_bounds(models: &[Placed], textures: &BTreeMap<String, TextureIr>) -> (Vec3, Vec3) {
    let unheld = models.iter().filter(|placed| placed.hook_local.is_none());
    bounds_where(unheld, |mesh| {
        mesh.texture
            .as_ref()
            .and_then(|texture| textures.get(texture))
            .is_some_and(|texture| texture.facts.blending != Blending::Additive)
    })
    .unwrap_or((Vec3::NEG_ONE, Vec3::ONE))
}

/// Seen from `from` (a direction, game space) with `up`, the box `models`
/// fill as drawn, with a margin.
fn framed(
    (models, textures): (&[Placed], &BTreeMap<String, TextureIr>),
    from: Vec3,
    up: Vec3,
    aspect: f32,
) -> Frame {
    let (min, max) = drawn_bounds(models, textures);
    let centre = (min + max) / 2.0;
    let size = max - min;
    let side = up.cross(from).normalize();
    let tall = size.dot(up.abs());
    let wide = size.dot(side.abs());
    let half = (tall / 2.0).max(wide / 2.0 / aspect.max(0.1)) * 1.1;
    let eye = Transform::from_translation(centre + from * (size.length() + 1.0))
        .looking_at(centre, up)
        .to_matrix();
    Frame {
        eye,
        half: half.max(0.05),
        lens: None,
    }
}

/// Seen from `eye` through the games' lens for their 3D screens,
/// `STAGE_FOV` from top to bottom (KOTOR 2's main menu too: a capture of
/// its 4:3 menu has its lines at layout rows 126 and 468, as ours).
fn through_lens(eye: Mat4) -> Frame {
    let reach = (STAGE_FOV.to_radians() / 2.0).tan();
    Frame {
        eye,
        half: 1.0,
        lens: Some(Lens {
            distance: 1.0,
            bottom: -reach,
            top: reach,
        }),
    }
}

/// `stage` lighting a whole 3D screen (its room is the screen): its lights
/// that only brighten the ambient become the view's ambient, whole, and the
/// others reach every mesh of `models`, where the world's reach only the
/// meshes whose origin they are near (the figure's stands on the floor,
/// out of the key light's radius).
fn lighting_all(stage: &mut Stage, models: &[Placed]) {
    let (ambient, lights): (Vec<GpuLight>, Vec<GpuLight>) = std::mem::take(&mut stage.lights)
        .into_iter()
        .partition(|light| light.kind.x != 0);
    stage.ambient = ambient
        .iter()
        .fold(Vec3::ZERO, |sum, light| {
            sum + light.color_multiplier.truncate() * light.color_multiplier.w
        })
        .min(Vec3::ONE)
        .to_array();
    stage.lights = lights;
    reaching_all(&mut stage.lights, models);
}

/// `lights` reaching every mesh of `models`.
fn reaching_all(lights: &mut [GpuLight], models: &[Placed]) {
    let origins: Vec<Vec3> = models
        .iter()
        .flat_map(|placed| {
            let at = Mat4::from_translation(Vec3::from_array(placed.offset));
            placed.ir.meshes.iter().map(move |mesh| {
                at.transform_point3(to_mat4(&placed.ir.nodes[mesh.node].world).w_axis.truncate())
            })
        })
        .collect();
    for light in lights {
        let at = light.position_radius.truncate();
        let farthest = origins
            .iter()
            .map(|origin| origin.distance(at))
            .fold(0.0, f32::max);
        // Past the last tenth of its radius, where the world's fade begins.
        light.position_radius.w = light.position_radius.w.max(farthest / 0.9);
    }
}

/// The main menu's model (`menu_figure`: Malak, the story's Sith Lord, the
/// player's character on the empty stage), looping its `default` clip, with
/// its own smoke and mist and lit by its own lights, read on the task pool.
fn main_menu(resolver: Option<Resolver>, game: Game) -> Task<Result<Ready, String>> {
    AsyncComputeTaskPool::get().spawn(async move {
        let resolver = match resolver {
            Some(resolver) => resolver,
            None => {
                let install = crate::installs::open(&crate::discover(), game)?;
                install.base()?.clone()
            }
        };
        let figure = crate::menu_figure::of(game);
        let name = &figure.model;
        info!(target: "ui", model = name, exile = figure.exile.is_some(), "the main menu's figure");
        let mut ir = viewer::model(&resolver, name)?.ok_or(format!("{name}.mdl: not found"))?;
        without_floor(&mut ir);
        let mut cache = BTreeMap::new();
        let clip = viewer::clip(&mut cache, &resolver, game, &ir, "default")?;
        let mut models = vec![Placed {
            clip,
            ..Placed::at(ir, [0.0; 3])
        }];
        let eye = node(&models, hooks::CAMERA_HOOK).ok_or(format!("{name}.mdl: no camerahook"))?;
        if let Some(exile) = &figure.exile {
            stand_exile((&resolver, game), exile, &mut models, &mut cache)?;
        }
        let (textures, _) = viewer::textures(&resolver, &models);
        let menu = &models[0].ir;
        let default = menu.animations.iter().find(|clip| clip.name == "default");
        let mut stage = stage_of(&resolver, menu, default);
        lighting_all(&mut stage, &models);
        Ok(Ready {
            models,
            textures,
            frame: through_lens(eye),
            stage: Some(stage),
            pivot: None,
        })
    })
}

/// KOTOR 2's menu models stand the Sith Lord before a black card
/// (`plane01`, 6.4 by 4.8 metres, the whole of the game's 4:3 view with its
/// two lines) over a see-through dark blue floor (`floor_01`, `innermenu`).
/// The card hides the floor. The menu's view is as wide as the window, wider
/// than the game's, and past the card's sides the floor showed as a blue
/// patch in the bottom right corner (issue 409). A model with the card is
/// drawn without its floor. KOTOR 1's menu model has no card, and its floor
/// is drawn.
fn without_floor(ir: &mut asset_odyssey::model::ModelIr) {
    let named =
        |name: &str| (ir.nodes.iter()).position(|node| node.name.eq_ignore_ascii_case(name));
    if named("plane01").is_some()
        && let Some(floor) = named("floor_01")
    {
        ir.meshes.retain(|mesh| mesh.node != floor);
    }
}

/// The player's character on the menu's empty stage: at its
/// `cutscenedummy` (else its middle), facing −Y, body and head in the
/// dark side's stance (`evil`), as KOTOR 2 stands its new Sith Lord.
fn stand_exile(
    (resolver, game): (&Resolver, Game),
    exile: &crate::menu_figure::Exile,
    models: &mut Vec<Placed>,
    cache: &mut BTreeMap<String, Option<asset_odyssey::model::ModelIr>>,
) -> Result<(), String> {
    let at = node(models, "cutscenedummy")
        .map_or(Vec3::ZERO, |dummy| dummy.transform_point3(Vec3::ZERO));
    let first = models.len();
    placed_body(
        (resolver, game),
        (
            exile.appearance,
            exile.armour.as_deref(),
            Some(exile.good_evil),
        ),
        (at.to_array(), -std::f32::consts::FRAC_PI_2),
        models,
    )?;
    for model in &mut models[first..] {
        if let Some(evil) = viewer::clip(cache, resolver, game, &model.ir, "evil")? {
            model.clip = Some(evil);
        }
    }
    Ok(())
}

/// A model by name (the galaxy map's planet and galaxy), looping its
/// `default` clip where it has one, seen from its `camerahook` (a planet's
/// looks down its halo's axis), else from its front, with its own emitters
/// and lit by its own lights where it has some; read on the task pool. A
/// model without meshes (the galaxy's particles) is seen through the main
/// menu's lens.
fn model(resolver: Resolver, game: Game, name: String, aspect: f32) -> Task<Result<Ready, String>> {
    AsyncComputeTaskPool::get().spawn(async move {
        let ir = viewer::model(&resolver, &name)?.ok_or(format!("{name}.mdl: not found"))?;
        let mut cache = BTreeMap::new();
        let clip = viewer::clip(&mut cache, &resolver, game, &ir, "default")?;
        let models = vec![Placed {
            clip,
            ..Placed::at(ir, [0.0; 3])
        }];
        let (textures, _) = viewer::textures(&resolver, &models);
        let placed = &models[0];
        let frame = match node(&models, hooks::CAMERA_HOOK) {
            Some(eye) if placed.ir.meshes.is_empty() => through_lens(eye),
            eye => {
                let front = framed((&models, &textures), Vec3::NEG_Y, Vec3::Z, aspect);
                eye.map_or(front, |eye| Frame { eye, ..front })
            }
        };
        let stage = stage_of(&resolver, &placed.ir, placed.clip.as_deref());
        let stage = (!stage.emitters.is_empty() || !stage.lights.is_empty()).then_some(stage);
        Ok(Ready {
            models,
            textures,
            frame,
            stage,
            pivot: None,
        })
    })
}

/// An item template's model, read on the task pool.
fn item(resolver: Resolver, template: String, aspect: f32) -> Task<Result<Ready, String>> {
    AsyncComputeTaskPool::get().spawn(async move {
        use fmt_odyssey::gff::Gff;
        let bytes = resolver
            .find(fmt_odyssey::resref_of(&template), fmt_odyssey::ResType::UTI)
            .ok_or(format!("{template}.uti: not found"))?
            .location
            .read()
            .map_err(|error| error.to_string())?;
        let uti = Gff::parse(&bytes).map_err(|error| format!("{template}.uti: {error}"))?;
        let number = |label: &str| uti.root.int(label).unwrap_or(0);
        let source = viewer::ResolverSource(&resolver);
        let name = asset_odyssey::creature::weapon_model(
            &source,
            number("BaseItem"),
            number("ModelVariation").max(1),
        )
        .ok_or(format!("{template}: no model"))?;
        let ir = viewer::model(&resolver, &name)?.ok_or(format!("{name}.mdl: not found"))?;
        let models = vec![Placed::at(ir, [0.0; 3])];
        let (textures, _) = viewer::textures(&resolver, &models);
        // Across its longest side, its shortest towards the camera.
        let (min, max) = drawn_bounds(&models, &textures);
        let size = max - min;
        let axes = [Vec3::X, Vec3::Y, Vec3::Z];
        let by = |axis: &Vec3| size.dot(*axis);
        let from = *axes
            .iter()
            .min_by(|a, b| by(a).total_cmp(&by(b)))
            .unwrap_or(&Vec3::Y);
        let long = *axes
            .iter()
            .max_by(|a, b| by(a).total_cmp(&by(b)))
            .unwrap_or(&Vec3::Z);
        // A tall control stands the item up; a wide one lays it along.
        let up = if aspect < 1.0 {
            long
        } else {
            from.cross(long).normalize()
        };
        let frame = framed((&models, &textures), from, up, aspect);
        Ok(Ready {
            models,
            textures,
            frame,
            stage: None,
            pivot: None,
        })
    })
}

/// A stage model, read, and the transform of its node `hook` (game space).
fn hooked_stage(
    resolver: &Resolver,
    name: &str,
    hook: &str,
) -> Result<(asset_odyssey::model::ModelIr, Mat4), String> {
    let stage = viewer::model(resolver, name)?.ok_or(format!("{name}.mdl: not found"))?;
    let eye = stage
        .node(hook)
        .map(|node| to_mat4(&node.world))
        .ok_or(format!("{name}.mdl: no {hook}"))?;
    Ok((stage, eye))
}

/// The bearing from +X that turns a figure at a stage's root to the camera
/// at `eye`.
fn facing(eye: Mat4) -> f32 {
    let toward = eye.z_axis;
    toward.y.atan2(toward.x)
}

/// The persona player portrait `portrait` gives `class`.
fn persona_of(
    resolver: &Resolver,
    portrait: &str,
    class: u8,
) -> Result<sim::persona::Persona, String> {
    let portraits = Portraits::read(&crate::modules::ResolverSource(resolver))
        .ok_or("portraits.2da: not read")?;
    portraits
        .persona(sim::Seat(0), portrait, class, "")
        .ok_or(format!("{portrait}: not a player portrait"))
}

/// The stage of KOTOR 2's class selection: each class tile's figure stands
/// on it, seen from its `camerahook`.
const CLASS_STAGE: &str = "cgbody_light";
/// The idles a class tile's figure plays. KOTOR 2's executable picks one
/// of the two at random.
const CLASS_IDLES: [&str; 2] = ["pause1", "pause2"];
/// The idle a made character's head plays with its body.
const IDLE: &str = "pause1";

/// Character creation's class tile, read on the task pool, as KOTOR 2's
/// class selection builds it. The body that player portrait `portrait`
/// gives `class` stands in plain clothes at the root of `cgbody_light`,
/// turned to its `camerahook`, and idles in `pause1` or `pause2`. The view
/// looks from the hook through the games' lens (`STAGE_FOV`). The stage's
/// two smoke emitters stand behind the figure, and its lights light it,
/// both in the stage's `default` pose.
fn class_figure(
    resolver: Resolver,
    game: Game,
    (portrait, class): (String, u8),
) -> Task<Result<Ready, String>> {
    AsyncComputeTaskPool::get().spawn(async move {
        let persona = persona_of(&resolver, &portrait, class)?;
        let (stage, eye) = hooked_stage(&resolver, CLASS_STAGE, hooks::CAMERA_HOOK)?;
        let mut models = Vec::new();
        clothed(
            (&resolver, game),
            persona.appearance,
            ([0.0; 3], facing(eye)),
            &mut models,
        )?;
        // The body already plays `pause1` (`CreatureLoad::place_appearance`).
        // In microseconds: the clocks of macOS and Windows count in steps
        // of 1000 and 100 nanoseconds, so a count of nanoseconds is always
        // even there.
        let micros = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.subsec_micros());
        let idle = CLASS_IDLES[micros as usize % CLASS_IDLES.len()];
        if idle != CLASS_IDLES[0] {
            let mut cache = BTreeMap::new();
            for model in &mut models {
                if let Some(clip) = viewer::clip(&mut cache, &resolver, game, &model.ir, idle)? {
                    model.clip = Some(clip);
                }
            }
        }
        let (textures, _) = viewer::textures(&resolver, &models);
        let default = stage.animations.iter().find(|clip| clip.name == "default");
        let mut lit = stage_of(&resolver, &stage, default);
        lighting_all(&mut lit, &models);
        Ok(Ready {
            models,
            textures,
            frame: through_lens(eye),
            stage: Some(lit),
            pivot: None,
        })
    })
}

/// A creature of `appearance.2da` row `appearance` dressed in `armour` (its
/// body slot's item; none: nothing) and for its alignment `good_evil` as
/// the world dresses one, read on the task pool (the party selection's
/// companion). In KOTOR 2 the companion stands on the character sheet's
/// stage, facing its camera, with the cloud of its alignment behind it
/// (`on_stage`). In KOTOR 1 the original shows a flat portrait there, so
/// the companion faces +Y as a model does at rest, is framed whole, and
/// has no stage and no cloud.
fn creature_figure(
    resolver: Resolver,
    game: Game,
    (appearance, armour, good_evil): (u16, Option<String>, Option<u8>),
    aspect: f32,
) -> Task<Result<Ready, String>> {
    AsyncComputeTaskPool::get().spawn(async move {
        let mut models = Vec::new();
        let on_the_stage = game == Game::Kotor2;
        // The stage's camera looks from +X.
        let facing = if on_the_stage {
            0.0
        } else {
            std::f32::consts::FRAC_PI_2
        };
        placed_body(
            (&resolver, game),
            (appearance, armour.as_deref(), good_evil),
            ([0.0; 3], facing),
            &mut models,
        )?;
        let (textures, _) = viewer::textures(&resolver, &models);
        let frame = framed((&models, &textures), Vec3::Y, Vec3::Z, aspect);
        let ready = Ready {
            models,
            textures,
            frame,
            stage: None,
            pivot: None,
        };
        if on_the_stage {
            on_stage(
                &resolver,
                game,
                (ready, hooks::CAMERA_HOOK),
                good_evil.unwrap_or(sim::combat::sheet::NEUTRAL),
            )
        } else {
            Ok(ready)
        }
    })
}

/// A body of `appearance.2da` row `appearance` in plain clothes
/// (`g_a_clothes01`, as character creation shows it), placed so.
fn clothed(
    (resolver, game): (&Resolver, Game),
    appearance: u16,
    at: ([f32; 3], f32),
    models: &mut Vec<Placed>,
) -> Result<(), String> {
    placed_body(
        (resolver, game),
        (appearance, Some("g_a_clothes01"), None),
        at,
        models,
    )
}

/// A body of `appearance.2da` row `appearance` in `body` (an armour's
/// template; none: the creature's own), dressed for alignment `good_evil`
/// (none known: neutral), placed so.
fn placed_body(
    (resolver, game): (&Resolver, Game),
    (appearance, body, good_evil): (u16, Option<&str>, Option<u8>),
    at: ([f32; 3], f32),
    models: &mut Vec<Placed>,
) -> Result<(), String> {
    crate::viewer::CreatureLoad::default()
        .place_appearance(
            (resolver, game),
            (
                u32::from(appearance),
                (body, asset_odyssey::creature::Dressing::Changed),
                None,
                None,
            ),
            (None, None),
            crate::viewer::aligned_of(game, good_evil),
            at,
            models,
        )?
        .ok_or(format!("appearance {appearance}: not drawn"))?;
    Ok(())
}

/// Where a figure's head comes from: our head's kit, which the designer moves, or a bake in the head cache.
pub(crate) enum HeadSource {
    Kit,
    Baked(std::path::PathBuf),
}

/// A figure dressed and lit on its stage, before it is posed (`dressed`).
struct Dressed {
    models: Vec<Placed>,
    textures: BTreeMap<String, TextureIr>,
    eye: Mat4,
    half: f32,
    lights: Vec<GpuLight>,
    pivot: Option<Vec3>,
}

/// The body KOTOR portrait `start` gives class `class`, in plain clothes, turned to the camera, as reone's character creation shows
/// it. A whole figure stands on `cgbody_light`, seen from its `camerahook`, 1.1 high each way. A head (`head`) stands on
/// `cghead_light`, seen from `camerahookm` (`camerahookf` for a woman), 0.2 high, with the body lowered by its own `camerahook`'s
/// height. A centred figure (`centred`) moves sideways until its camera hook is on the eye's axis. With `ours`, it wears our head.
/// It is lit by the stage's lights.
fn dressed(
    (resolver, game): (&Resolver, Game),
    (start, class): (&str, u8),
    (head, centred): (bool, bool),
    ours: Option<HeadSource>,
) -> Result<Dressed, String> {
    let mut persona = persona_of(resolver, start, class)?;
    if let Some(row) = view_appearance() {
        persona.appearance = row;
    }
    let (stage, hook, half) = match (head, persona.female()) {
        (false, _) => (CLASS_STAGE, hooks::CAMERA_HOOK, 1.1),
        (true, false) => ("cghead_light", "camerahookm", 0.2),
        (true, true) => ("cghead_light", "camerahookf", 0.2),
    };
    let (stage, eye) = hooked_stage(resolver, stage, hook)?;
    let mut models = Vec::new();
    clothed((resolver, game), persona.appearance, ([0.0; 3], facing(eye)), &mut models)?;
    if head {
        let height = node(&models, hooks::CAMERA_HOOK).map_or(0.0, |hook| hook.w_axis.z);
        models[0].offset[2] -= height;
    }
    if centred && let Some(hook) = node(&models, hooks::CAMERA_HOOK) {
        let body = &models[0];
        let at = Quat::from_rotation_z(body.facing) * hook.w_axis.truncate() + Vec3::from(body.offset);
        let aside = eye.inverse().transform_point3(at).x * eye.x_axis.truncate();
        for (offset, by) in models[0].offset.iter_mut().zip(aside.to_array()) {
            *offset -= by;
        }
    }
    let pivot = node(&models, hooks::CAMERA_HOOK).map(|hook| {
        let body = &models[0];
        Quat::from_rotation_z(body.facing) * hook.w_axis.truncate() + Vec3::from(body.offset)
    });
    let mut lights: Vec<GpuLight> = stage.lights.iter().map(|light| posed_light(&stage, light, None)).collect();
    if let (Some(lamp), Some(pivot)) = (view_lamp(), pivot) {
        let at = pivot + lamp.x * eye.x_axis.truncate() + lamp.y * eye.y_axis.truncate() - lamp.z * eye.z_axis.truncate();
        lights.push(GpuLight { position_radius: at.extend(4.0), color_multiplier: Vec4::ONE, ..Default::default() });
    }
    if let (Some(mask), Some(worn)) = (view_headgear(), models.iter().position(|model| model.hook.is_some())) {
        viewer::hang_headgear(&mut BTreeMap::new(), resolver, &mut models, worn, Some(mask))?;
    }
    // Our head goes on before any clip is looked for, so that the clips are looked for on the head it is.
    let mut textures = BTreeMap::new();
    match ours {
        Some(HeadSource::Kit) => {
            let head = crate::our_head::head_of_portrait(start);
            debug!(target: "ui", portrait = start, head, "our head put on");
            crate::our_head::put_on(&crate::our_head::folder(), &head, &mut models, &mut textures)?
        }
        Some(HeadSource::Baked(bake)) => crate::our_head::put_on_baked(&bake, 0, &mut models, &mut textures)?,
        None => {}
    }
    Ok(Dressed { models, textures, eye, half, lights, pivot })
}

/// The portrait `portrait` held on a figure that wears our head (`held_portrait`), our head's lids following its face.
fn hold(
    (resolver, game): (&Resolver, Game),
    models: &mut [Placed],
    portrait: &head_live::portrait::Portrait,
) -> Result<(), String> {
    let face = held_portrait((resolver, game), models, portrait)?;
    if let (Some(face), Some(worn)) = (face, models.iter_mut().find(|model| model.hook.is_some())) {
        // our expressions turn the lids as our skin is hung for already
        worn.clip = Some(match portrait.expression.face {
            head_live::portrait::Face::Expression(_) => face,
            _ => std::sync::Arc::new(crate::our_head::closing_lids(&face, &worn.ir)),
        });
    }
    Ok(())
}

/// The character being made, read on the task pool (`dressed`). With `posed`, the figure holds the portrait's choice (`hold`), on
/// the portrait's background. Otherwise the head plays the expression asked for, else the body's idle, found along its own model's
/// chain, as the game finds a talking clip. The idle keys the lid bones, so the head blinks as it does in play, where the body's
/// clip poses its face (`face::Face`). Our head closes its lids with the turn its skin is hung for.
fn made_figure(
    resolver: Resolver,
    game: Game,
    (portrait, class, head, centred, ours, clip): (String, u8, bool, bool, bool, Option<String>),
    posed: Option<head_live::portrait::Choice>,
) -> Task<Result<Ready, String>> {
    AsyncComputeTaskPool::get().spawn(async move {
        let started = std::time::Instant::now();
        let ours = ours && !view_kotor();
        let chosen = posed.map(|posed| posed.portrait(game == Game::Kotor2, &portrait));
        let Dressed { mut models, mut textures, eye, half, lights, pivot } = dressed(
            (&resolver, game),
            (&portrait, class),
            (head, centred),
            (ours || chosen.is_some()).then_some(HeadSource::Kit),
        )?;
        match &chosen {
            Some(chosen) => hold((&resolver, game), &mut models, chosen)?,
            None if let (Some((id, strength)), Some(worn)) = (view_expression(), models.iter_mut().find(|model| model.hook.is_some())) => {
                let idle = (viewer::clip(&mut BTreeMap::new(), &resolver, game, &worn.ir, IDLE)?)
                    .map(|clip| crate::our_head::closing_lids(&frozen(&clip, 0.0), &worn.ir));
                worn.clip = crate::expressions::held(&worn.ir, idle.as_ref(), id, strength).map(std::sync::Arc::new);
            }
            None => {
                let name = view_clip().or(clip.as_deref()).unwrap_or(IDLE);
                if let Some(worn) = models.iter_mut().find(|model| model.hook.is_some())
                    && let Some(found) = viewer::clip(&mut BTreeMap::new(), &resolver, game, &worn.ir, name)?
                {
                    let found = match (view_hold(), view_at()) {
                        (_, Some(at)) => std::sync::Arc::new(frozen(&found, at.of(found.length))),
                        (Some(hold), None) => std::sync::Arc::new(held(&found, hold)),
                        (None, None) => found,
                    };
                    worn.clip = Some(if ours { std::sync::Arc::new(crate::our_head::closing_lids(&found, &worn.ir)) } else { found });
                }
            }
        }
        // `KJK_VIEW_STILL=body` holds the body alone in its rest pose, so that a close film of a moving face stays on the face.
        if std::env::var("KJK_VIEW_STILL").is_ok_and(|v| v == "body") {
            models.iter_mut().filter(|model| model.hook.is_none()).for_each(|model| model.clip = None);
        }
        if view_still() {
            models.iter_mut().for_each(|model| model.clip = None);
        }
        textures.extend(viewer::textures(&resolver, &models).0);
        debug!(target: "ui", ms = started.elapsed().as_secs_f64() * 1000.0, ?posed, "the made character's view is read");
        Ok(Ready {
            models,
            textures,
            frame: Frame { eye, half, lens: None },
            stage: Stage::lit(lights).map(|stage| stage.behind(chosen.map(|chosen| chosen.background))),
            pivot,
        })
    })
}

/// The portrait's pose, expression and head turn (`head_live::portrait`)
/// on a figure, `models` (its body first), as both the designer's preview
/// and the picture show it. The body holds its pose's clip at the pose's
/// moment, with its `headhook`, which holds the head, turned; the body
/// itself does not turn. A pose that bows or kneels moves the body so that
/// the head stays where it stands at rest. The head's clip, which this
/// gives back, holds the expression: a talking clip at its moment, one of
/// our own expressions (`expressions::held`), or the pose's clip at the
/// pose's moment, which also stands in for an expression the head lacks.
fn held_portrait(
    (resolver, game): (&Resolver, Game),
    models: &mut [Placed],
    portrait: &head_live::portrait::Portrait,
) -> Result<Option<std::sync::Arc<asset_odyssey::anim::AnimationIr>>, String> {
    use head_live::portrait::Face;
    let (pose, expression) = (portrait.pose, portrait.expression);
    let mut cache = BTreeMap::new();
    let Some(body) = models.first_mut() else {
        return Ok(None);
    };
    let found = viewer::clip(&mut cache, resolver, game, &body.ir, pose.clip)?;
    if found.is_none() {
        warn!(target: "ui", clip = pose.clip, "the portrait's pose is not found, so the body stands still");
    }
    let mut stands = match found.as_deref().or(body.clip.as_deref()) {
        Some(clip) => frozen(clip, pose.at * clip.length),
        None => asset_odyssey::anim::AnimationIr {
            name: pose.clip.into(),
            length: 1.0,
            transition: 0.0,
            root: None,
            tracks: Vec::new(),
            settings: Vec::new(),
            events: Vec::new(),
        },
    };
    head_turned(&mut stands, &body.ir, portrait.turn);
    // A pose that bows or kneels keeps the head where the view looks.
    if let (Some(rest), Some(now)) = (
        posed_place(&body.ir, None, hooks::HEAD_HOOK),
        posed_place(&body.ir, Some(&stands), hooks::HEAD_HOOK),
    ) {
        let by = Quat::from_rotation_z(body.facing) * (rest - now);
        for (offset, by) in body.offset.iter_mut().zip(by.to_array()) {
            *offset += by;
        }
    }
    body.clip = Some(std::sync::Arc::new(stands));
    let Some(worn) = models.iter().find(|model| model.hook.is_some()) else {
        return Ok(None);
    };
    let posed_face = |cache: &mut BTreeMap<_, _>| {
        let found = viewer::human_clip(cache, resolver, game, &worn.ir, pose.clip)?;
        Ok::<_, String>(found.map(|clip| (pose.at * clip.length, clip)))
    };
    let face = match expression.face {
        Face::Pose => None,
        Face::Talk(name) => viewer::human_clip(&mut cache, resolver, game, &worn.ir, name)?
            .map(|clip| (expression.at * clip.length, clip)),
        Face::Expression(id) => {
            let posed = posed_face(&mut cache)?.map(|(time, clip)| crate::our_head::closing_lids(&frozen(&clip, time), &worn.ir));
            crate::expressions::held(&worn.ir, posed.as_ref(), id, 1.0).map(|clip| (0.0, std::sync::Arc::new(clip)))
        }
    };
    if face.is_none() && expression.face != Face::Pose {
        warn!(target: "ui", expression = expression.name(), "the portrait's expression is not found, so the pose sets the face");
    }
    let face = match face {
        Some(face) => Some(face),
        None => posed_face(&mut cache)?,
    };
    Ok(face.map(|(time, clip)| std::sync::Arc::new(frozen(&clip, time))))
}

/// Where node `name` of `model` is, in the model's space, at rest or as
/// the first keys of `clip` place its chain.
fn posed_place(
    model: &asset_odyssey::model::ModelIr,
    clip: Option<&asset_odyssey::anim::AnimationIr>,
    name: &str,
) -> Option<Vec3> {
    let mut at = model.node_index(name);
    let mut chain = Vec::new();
    while let Some(index) = at {
        chain.push(index);
        at = model.nodes[index].parent;
    }
    let mut world = Mat4::IDENTITY;
    for &index in chain.iter().rev() {
        let node = &model.nodes[index];
        let track = clip.and_then(|clip| clip.tracks.iter().find(|track| track.node.eq_ignore_ascii_case(&node.name)));
        let offset = (track.and_then(|track| track.positions.first())).map_or(Vec3::ZERO, |key| Vec3::from(key.1));
        let turn = (track.and_then(|track| track.orientations.first())).map_or(node.rotation, |key| key.1);
        world *= Mat4::from_rotation_translation(
            Quat::from_array(turn).normalize(),
            Vec3::from(node.translation) + offset,
        );
    }
    (!chain.is_empty()).then(|| world.w_axis.truncate())
}

/// `clip` held still at `time`: each of its tracks keeps its value then.
fn frozen(clip: &asset_odyssey::anim::AnimationIr, time: f32) -> asset_odyssey::anim::AnimationIr {
    use asset_odyssey::anim::{sample_orientation, sample_position};
    let mut out = clip.clone();
    for track in &mut out.tracks {
        track.positions = sample_position(&track.positions, time).map_or_else(Vec::new, |at| vec![(0.0, at)]);
        track.orientations = sample_orientation(&track.orientations, time).map_or_else(Vec::new, |turn| vec![(0.0, turn)]);
    }
    out.length = 1.0;
    out.events.clear();
    out
}

/// `clip` with the body's `headhook`, which holds the head, turned
/// `degrees` about the up of the bone it hangs from, positive to the
/// body's left.
fn head_turned(clip: &mut asset_odyssey::anim::AnimationIr, body: &asset_odyssey::model::ModelIr, degrees: f32) {
    let Some(hook) = body.node(hooks::HEAD_HOOK).filter(|_| degrees != 0.0) else {
        return;
    };
    let parent = (hook.parent.and_then(|parent| body.nodes.get(parent)))
        .map_or(Quat::IDENTITY, |parent| to_mat4(&parent.world).to_scale_rotation_translation().1);
    let turn = parent.inverse() * Quat::from_rotation_z(degrees.to_radians()) * parent;
    let turned = |key: [f32; 4]| (turn * Quat::from_array(key)).normalize().to_array();
    let rest = turned(hook.rotation);
    match (clip.tracks.iter_mut()).find(|track| track.node.eq_ignore_ascii_case(&hook.name)) {
        Some(track) if !track.orientations.is_empty() => {
            for key in &mut track.orientations {
                key.1 = turned(key.1);
            }
        }
        Some(track) => track.orientations = vec![(0.0, rest)],
        None => clip.tracks.push(asset_odyssey::anim::NodeTrack {
            node: hook.name.clone(),
            positions: Vec::new(),
            orientations: vec![(0.0, rest)],
        }),
    }
}

/// A portrait's figure, and the box our head's skin fills in its head model's space (`portrait_figure`).
pub(crate) type Figure = (Ready, (Vec3, Vec3));

/// The main character's portrait (`crate::portrait`), read on the task pool. The figure is the head the designer shows
/// (`dressed`), wearing the bake in `bake`. It holds the portrait's choice as the designer's preview does (`hold`). With the
/// figure comes the box our head's skin fills, in its head model's space. The portrait frames the posed head by that box.
pub(crate) fn portrait_figure(
    resolver: Resolver,
    game: Game,
    record: head_live::record::Record,
    bake: std::path::PathBuf,
) -> Task<Result<Figure, String>> {
    AsyncComputeTaskPool::get().spawn(async move {
        let started = std::time::Instant::now();
        let portrait = head_live::portrait::Choice::of(&record).portrait(game == Game::Kotor2, &record.start);
        let Dressed { mut models, mut textures, eye, half, lights, .. } =
            dressed((&resolver, game), (&record.start, 0), (true, false), Some(HeadSource::Baked(bake)))?;
        hold((&resolver, game), &mut models, &portrait)?;
        let worn = &models.iter().find(|model| model.hook.is_some()).ok_or("the body wears no head")?.ir;
        let skin = (worn.meshes.iter())
            .filter(|mesh| mesh.texture.as_deref().is_some_and(crate::our_head::is_skin))
            .flat_map(|mesh| {
                let at = to_mat4(&worn.nodes[mesh.node].world);
                mesh.positions.iter().map(move |p| at.transform_point3(Vec3::from_array(*p)))
            });
        let bounds = skin.fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(min, max), p| {
            (min.min(p), max.max(p))
        });
        if bounds.0.x > bounds.1.x {
            return Err("our head has no skin".into());
        }
        textures.extend(viewer::textures(&resolver, &models).0);
        debug!(target: "heads", ms = started.elapsed().as_secs_f64() * 1000.0, "the portrait's figure read");
        Ok((
            Ready {
                models,
                textures,
                frame: Frame { eye, half, lens: None },
                stage: Stage::lit(lights).map(|stage| stage.behind(Some(portrait.background))),
                pivot: None,
            },
            bounds,
        ))
    })
}

/// The stage's pose for an alignment (0 dark to 100 light): `evil` below
/// 5, then a clip each 5 points (`align1` to `align19`), `good` at 100.
fn pose(alignment: u8) -> String {
    match alignment.min(100) / 5 {
        0 => "evil".into(),
        20 => "good".into(),
        n => format!("align{n}"),
    }
}

/// The figure's clip for an alignment: its side's (`good`, `neutral`,
/// `evil`, in the humanoid bodies' chain beside `pause1`), as the sheet
/// stands a light-sider looking up and a dark-sider brooding.
fn stance(alignment: u8) -> &'static str {
    use sim::combat::sheet::Side;
    match sim::combat::sheet::side(alignment) {
        Side::Light => "good",
        Side::Neutral => "neutral",
        Side::Dark => "evil",
    }
}

/// `ready` on the character sheet's stage in `alignment`'s pose, read on
/// the task pool: the body and the head both play the side's clip (`stance`;
/// else the body stands in the clip the scene gave it, or `pause1`); seen
/// from the stage's hook (`own_hook`, the member's own where the stage has
/// it) raised to the figure's `camerahook` (`STAGE_FOV`); lit by the stage's
/// lights.
fn staged(
    resolver: Resolver,
    game: Game,
    (ready, own_hook): (Ready, &'static str),
    alignment: u8,
) -> Task<Result<Ready, String>> {
    AsyncComputeTaskPool::get()
        .spawn(async move { on_stage(&resolver, game, (ready, own_hook), alignment) })
}

/// What `staged` does, for a caller that is already on the task pool's
/// thread: `ready` on the character sheet's stage in `alignment`'s pose.
fn on_stage(
    resolver: &Resolver,
    game: Game,
    (mut ready, own_hook): (Ready, &'static str),
    alignment: u8,
) -> Result<Ready, String> {
    let mut cache = BTreeMap::new();
    for (at, model) in ready.models.iter_mut().enumerate() {
        let side = viewer::clip(&mut cache, resolver, game, &model.ir, stance(alignment))?;
        model.clip = match side {
            Some(clip) => Some(clip),
            None if at == 0 && model.clip.is_none() => {
                viewer::clip(&mut cache, resolver, game, &model.ir, "pause1")?
            }
            None => model.clip.take(),
        };
    }
    let stage = viewer::model(resolver, STAGE)?.ok_or(format!("{STAGE}.mdl: not found"))?;
    let hook = stage
        .node(own_hook)
        .or_else(|| stage.node(hooks::CAMERA_HOOK))
        .ok_or(format!("{STAGE}.mdl: no camerahook"))?;
    let at = |world: &Matrix| to_mat4(world).transform_point3(Vec3::ZERO);
    let raised = (ready.models.first())
        .and_then(|body| body.ir.node(hooks::CAMERA_HOOK))
        .map_or(STAGE_RAISE, |own| at(&own.world).z);
    let eye = Mat4::from_translation(Vec3::Z * raised) * to_mat4(&hook.world);
    ready.frame = through_lens(eye);
    let pose = pose(alignment);
    let clip = stage.animations.iter().find(|clip| clip.name == pose);
    ready.stage = Some(stage_of(resolver, &stage, clip));
    Ok(ready)
}

/// `stage`'s emitters and lights in the pose of `clip` (its rows set an
/// emitter's parameters and a light's colour, radius and multiplier), and
/// the emitters' textures.
fn stage_of(
    resolver: &Resolver,
    stage: &asset_odyssey::model::ModelIr,
    clip: Option<&asset_odyssey::anim::AnimationIr>,
) -> Stage {
    let emitters: Vec<(EmitterIr, Params, Matrix)> = stage
        .emitters
        .iter()
        .map(|emitter| {
            let mut params = emitter.params;
            let set = clip.and_then(|clip| {
                clip.settings
                    .iter()
                    .find(|set| set.node.eq_ignore_ascii_case(&emitter.name))
            });
            for (kind, values) in set.map_or(&[][..], |set| &set.keys) {
                params.set(*kind, values);
            }
            (emitter.clone(), params, stage.nodes[emitter.node].world)
        })
        .collect();
    let textures = emitters
        .iter()
        .filter_map(|(emitter, ..)| emitter.texture.clone())
        .filter_map(|name| Some((name.clone(), viewer::texture(resolver, &name)?)))
        .collect();
    let lights = stage
        .lights
        .iter()
        .map(|light| posed_light(stage, light, clip))
        .collect();
    Stage {
        emitters,
        textures,
        lights,
        ambient: [0.0; 3],
        backdrop: None,
    }
}

/// A stage light as its pose sets it (the clip's rows replace its colour,
/// radius and multiplier, and move it), in the stage's space.
fn posed_light(
    stage: &asset_odyssey::model::ModelIr,
    light: &asset_odyssey::model::LightIr,
    clip: Option<&asset_odyssey::anim::AnimationIr>,
) -> GpuLight {
    let node = &stage.nodes[light.node];
    let name = |set: &str| set.eq_ignore_ascii_case(&node.name);
    let (mut colour, mut radius, mut multiplier) = (light.color, light.radius, light.multiplier);
    let set = clip.and_then(|clip| clip.settings.iter().find(|set| name(&set.node)));
    for (kind, values) in set.map_or(&[][..], |set| &set.keys) {
        match (*kind, values.as_slice()) {
            (mdl::CONTROLLER_LIGHT_COLOR, [r, g, b, ..]) => colour = [*r, *g, *b],
            (mdl::CONTROLLER_LIGHT_RADIUS, [value, ..]) => radius = *value,
            (mdl::CONTROLLER_LIGHT_MULTIPLIER, [value, ..]) => multiplier = *value,
            _ => {}
        }
    }
    // Where the pose puts it (its first keys, `anim::posed`).
    let world = clip.map_or(node.world, |clip| {
        let bound = clip.bind(stage);
        asset_odyssey::anim::posed(
            stage,
            (clip, &bound),
            stage.animation_scale,
            light.node,
            0.0,
        )
    });
    let at = to_mat4(&world).transform_point3(Vec3::ZERO);
    // The key light's multiplier is 50: summed channel by channel and
    // clamped, its dark-side red-orange (0.85, 0.18, 0) lit the figure
    // yellow. Its hue is kept, at most full strength (an assumption: how the
    // game takes such a light is not known; KOTOR 2's dark sheet is red-lit).
    let strength = Vec3::from_array(colour) * multiplier;
    let peak = strength.max_element();
    let (colour, multiplier) = if peak > 1.0 {
        (strength / peak, 1.0)
    } else {
        (Vec3::from_array(colour), multiplier)
    };
    GpuLight {
        position_radius: at.extend(radius),
        color_multiplier: colour.extend(multiplier),
        kind: UVec4::new(u32::from(light.ambient_only), light.dynamic_type, 0, 0),
        ..Default::default()
    }
}

/// Party member `nth`'s models as the scene drew them: its body and what
/// hangs from it but weapons, their hooks counted among themselves, the
/// body first, facing the stage's camera (+X: reone's facing of −90°). A
/// companion dressed again (`made::guise`: its armour or its alignment's
/// look changed) shows the body it is drawn in.
fn member(
    nth: usize,
    (scene, made): (&viewer::LoadedScene, Option<&crate::made::Made>),
    snapshot: &sim::Snapshot,
    (own, body): (sim::Seat, Option<usize>),
) -> Option<Ready> {
    let party = crate::cast::pages_of(snapshot, own);
    let entity = party.get(nth)?;
    let (first, pause) = match entity.kind {
        sim::Kind::Object(_, index) => {
            let view = made.and_then(|made| made.disguise(entity.id)).or_else(|| {
                scene
                    .creature_views
                    .iter()
                    .find(|view| view.object == index)
            })?;
            (view.body, view.clips.pause.clone())
        }
        _ => (body?, None),
    };
    // The body and its head: the sheet shows no weapons (reone dresses the
    // figure in its body's armour only), so nothing hung in a hand.
    let hung: Vec<usize> = std::iter::once(first)
        .chain((0..scene.models.len()).filter(|at| {
            let placed = &scene.models[*at];
            placed.hook.is_some_and(|(to, _)| to == first) && placed.hook_local.is_none()
        }))
        .collect();
    let models: Vec<Placed> = hung
        .iter()
        .map(|at| {
            let placed = &scene.models[*at];
            Placed {
                offset: [0.0; 3],
                facing: -std::f32::consts::FRAC_PI_2,
                hook: placed
                    .hook
                    .map(|(to, node)| (hung.iter().position(|at| *at == to).unwrap_or(0), node)),
                clip: if *at == first {
                    pause.clone().or(placed.clip.clone())
                } else {
                    placed.clip.clone()
                },
                ..placed.clone()
            }
        })
        .collect();
    // A cached head's skin binds its zone map and thin skin's map too.
    let names: Vec<String> = models
        .iter()
        .flat_map(|placed| &placed.ir.meshes)
        .flat_map(|mesh| [mesh.texture.clone(), mesh.lightmap.clone()])
        .flatten()
        .flat_map(|name| {
            let maps = crate::our_head::maps_of(&name);
            std::iter::once(name).chain(maps.into_iter().flat_map(|(zones, thin)| [zones, thin]))
        })
        .collect();
    let textures = scene
        .textures
        .iter()
        .filter(|(name, _)| names.contains(name))
        .map(|(name, texture)| (name.clone(), texture.clone()))
        .collect();
    Some(Ready {
        models,
        textures,
        // Seen from the stage's hook once the stage is read (`staged`).
        frame: Frame {
            eye: Mat4::IDENTITY,
            half: 1.0,
            lens: None,
        },
        stage: None,
        pivot: None,
    })
}

/// The character sheet's figure when no game runs (the catalogue): the body
/// and head of the player portrait `portrait` (its texture) gives `class`,
/// else the default main character's, in plain clothes, on the sheet's stage
/// in `alignment`'s pose.
fn stand_in_figure(
    resolver: Resolver,
    game: Game,
    (portrait, class): (Option<String>, u8),
    alignment: u8,
) -> Task<Result<Ready, String>> {
    AsyncComputeTaskPool::get().spawn(async move {
        let portraits = Portraits::read(&crate::modules::ResolverSource(&resolver))
            .ok_or("portraits.2da: not read")?;
        let persona = portrait
            .and_then(|texture| portraits.persona(sim::Seat(0), &texture, class, ""))
            .or_else(|| portraits.default(sim::Seat(0), Some(false)))
            .ok_or("portraits.2da: no player portrait")?;
        let mut models = Vec::new();
        clothed(
            (&resolver, game),
            persona.appearance,
            ([0.0; 3], 0.0),
            &mut models,
        )?;
        let (textures, _) = viewer::textures(&resolver, &models);
        let ready = Ready {
            models,
            textures,
            frame: Frame {
                eye: Mat4::IDENTITY,
                half: 1.0,
                lens: None,
            },
            stage: None,
            pivot: None,
        };
        on_stage(&resolver, game, (ready, hooks::CAMERA_HOOK), alignment)
    })
}

/// The sheet's hook for the member tagged `tag` (`STAGE_HOOKS`).
fn stage_hook(tag: &str) -> Option<&'static str> {
    STAGE_HOOKS
        .iter()
        .find(|(member, _)| tag.eq_ignore_ascii_case(member))
        .map(|(_, hook)| *hook)
}

/// Each view the screens draw this frame, and its image's size in window
/// pixels: its quad's, or the size the screen keeps it at
/// (`DrawList::sized`).
fn drawn(layers: &[DrawList], window: Vec2, scale: f32) -> BTreeMap<u32, UVec2> {
    let mut sizes = BTreeMap::new();
    for layer in layers {
        let (fitted, _) = layer.placed((window.x, window.y));
        for quad in layer
            .quads
            .iter()
            .filter(|quad| quad.texture.0 >= TextureId::SCENES)
        {
            let [width, height] = (layer.sized.iter())
                .find(|(texture, _)| *texture == quad.texture)
                .map_or([quad.rect[2], quad.rect[3]], |(_, size)| *size);
            // A wide view is the window's width (`DrawList::wide`).
            let width = if layer.wide.contains(&quad.texture) {
                window.x / fitted
            } else {
                width
            };
            let pixels = Vec2::new(width, height) * fitted * scale;
            sizes.insert(quad.texture.0, pixels.round().as_uvec2().max(UVec2::ONE));
        }
    }
    sizes
}

/// What a party member's view is made from in play: the scene, the
/// presented snapshot, this player's body model and seat, the level.
type InPlay<'w> = (
    Option<Res<'w, SceneContent>>,
    Option<Res<'w, PresentedSnapshot>>,
    Option<Res<'w, crate::play_view::OwnBody>>,
    Option<Res<'w, OwnSeat>>,
    Option<Res<'w, crate::sim_host::SceneSwap>>,
    Option<Res<'w, crate::made::Made>>,
);

/// The views the screens draw: sized, read, spawned; the others put away.
#[allow(clippy::too_many_arguments)]
fn want(
    mut commands: Commands,
    mut scenes: ResMut<GuiScenes>,
    ui: Option<Res<Ui>>,
    window: Query<&Camera, With<UiComposite>>,
    mut cameras: Query<&mut Camera, Without<UiComposite>>,
    mut visibilities: Query<&mut Visibility>,
    mut assets: ModelAssets,
    (content, presented, body, own, swap, made): InPlay,
) {
    let (Some(ui), Some(camera)) = (ui, window.iter().next()) else {
        return;
    };
    let (Some(logical), Some(physical)) = (
        camera.logical_viewport_size(),
        camera.physical_viewport_size(),
    ) else {
        return;
    };
    // A minimized window is 0 by 0 pixels. Its views are kept as they are,
    // rather than made again at 1 by 1 and once more when it is restored.
    if crate::ui_view::minimized(physical) {
        return;
    }
    let Some(gui) = ui.assets.as_ref() else {
        return;
    };
    let member = |nth: usize, alignment: u8| {
        let ready = (|| {
            let snapshot = presented.as_ref()?.0.current();
            let body = body.as_ref().and_then(|body| body.0);
            member(
                nth,
                (&content.as_ref()?.0, made.as_deref()),
                snapshot,
                (own.as_ref()?.0, body),
            )
        })();
        let hook = (|| {
            let snapshot = presented.as_ref()?.0.current();
            let party = crate::cast::pages_of(snapshot, own.as_ref()?.0);
            let sim::Kind::Object(_, index) = party.get(nth)?.kind else {
                return None;
            };
            let instances = sim::Instances::in_snapshot(&swap.as_ref()?.level, snapshot);
            stage_hook(instances.tag(index)?)
        })();
        match ready {
            Some(ready) => State::Loading(staged(
                gui.resolver().clone(),
                gui.game,
                (ready, hook.unwrap_or(hooks::CAMERA_HOOK)),
                alignment,
            )),
            None => State::Failed,
        }
    };
    want_views(
        &mut commands,
        &mut scenes,
        (&ui.layers, gui, &ui.vm.campaigns),
        (logical, physical.x as f32 / logical.x.max(1.0)),
        &member,
        (&mut cameras, &mut visibilities, &mut assets),
    );
}

/// The catalogue's views (docs/UI-CATALOGUE.md, "3D views in the catalogue"): those
/// `layers` of a staged story ask for, drawn in a virtual window of
/// `window` logical pixels with `scale` physical pixels to each, as play
/// draws them. The party member the character sheet shows is the story's
/// stand-in, as no game runs (`stand_in_figure`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn want_staged(
    commands: &mut Commands,
    scenes: &mut GuiScenes,
    (layers, gui, vm): (&[DrawList], &GuiAssets, &ui::vm::ViewModel),
    (window, scale): (Vec2, f32),
    (cameras, visibilities, assets): (
        &mut Query<&mut Camera, Without<UiComposite>>,
        &mut Query<&mut Visibility>,
        &mut ModelAssets,
    ),
) {
    let member = |_: usize, alignment: u8| {
        let portrait = vm.character.as_ref().and_then(|me| me.portrait.clone());
        let class = vm
            .character
            .as_ref()
            .and_then(|me| me.class_row)
            .unwrap_or(0);
        State::Loading(stand_in_figure(
            gui.resolver().clone(),
            gui.game,
            (portrait, class),
            alignment,
        ))
    };
    want_views(
        commands,
        scenes,
        (layers, gui, &vm.campaigns),
        (window, scale),
        &member,
        (cameras, visibilities, assets),
    );
}

/// Every view and its image put away and forgotten, for screens drawn from
/// other assets (their texture ids name other views).
pub(crate) fn forget_views(commands: &mut Commands, scenes: &mut GuiScenes) {
    for state in (scenes.views.values_mut().map(|live| &mut live.state))
        .chain(scenes.menus.values_mut().map(|scene| &mut scene.state))
    {
        if let State::Shown { camera, root, .. } = *state {
            commands.entity(camera).despawn();
            commands.entity(root).despawn();
        }
    }
    *scenes = GuiScenes::default();
}

/// What `want` and `want_staged` share. `member` makes the view of party
/// member `nth` at an alignment.
#[allow(clippy::too_many_arguments)]
fn want_views(
    commands: &mut Commands,
    scenes: &mut GuiScenes,
    (layers, gui, campaigns): (&[DrawList], &GuiAssets, &[Game]),
    (logical, scale): (Vec2, f32),
    member: &dyn Fn(usize, u8) -> State,
    (cameras, visibilities, assets): (
        &mut Query<&mut Camera, Without<UiComposite>>,
        &mut Query<&mut Visibility>,
        &mut ModelAssets,
    ),
) {
    let wanted = drawn(layers, logical, scale);
    let mut taken: BTreeSet<usize> = (scenes.views.values())
        .filter_map(|live| match live.state {
            State::Shown { layer, .. } => Some(layer),
            _ => None,
        })
        .collect();
    // A view put away gives its layer back. It is drawn again from its
    // models when next wanted. A view no longer wanted while it loads stops
    // loading, as the designer's portrait asks for a view at each choice.
    let put_away = |commands: &mut Commands, state: &mut State, taken: &mut BTreeSet<usize>| {
        if let State::Loading(_) = state {
            *state = State::Idle;
            return;
        }
        if let State::Shown {
            camera,
            root,
            layer,
        } = *state
        {
            commands.entity(camera).despawn();
            commands.entity(root).despawn();
            taken.remove(&layer);
        }
        if !matches!(state, State::Failed) {
            *state = State::Idle;
        }
    };
    let scenes = &mut *scenes;
    scenes.poses = (layers.iter())
        .flat_map(|layer| &layer.poses)
        .map(|(texture, pose)| (texture.0, *pose))
        .collect();
    scenes.design = (layers.iter())
        .flat_map(|layer| &layer.designs)
        .map(|(_, values)| values.clone())
        .next();
    let mut main_menu_live: Option<(Handle<Image>, bool)> = None;
    let shown: Vec<(SceneView, Handle<Image>)> = (scenes.views.iter())
        .filter(|(_, live)| matches!(live.state, State::Shown { .. }))
        .filter_map(|(id, live)| Some((gui.scene_of(TextureId(*id))?.clone(), live.image.clone())))
        .collect();
    let mut gone = Vec::new();
    for (id, live) in &mut scenes.views {
        let view = gui.scene_of(TextureId(*id));
        if !wanted.contains_key(id) && !matches!(view, Some(SceneView::MainMenu)) {
            let since = *live.unwanted.get_or_insert_with(std::time::Instant::now);
            if since.elapsed() >= UNWANTED_FOR {
                gone.push(*id);
            }
        } else {
            live.unwanted = None;
        }
        if let Some(SceneView::Still { of, .. }) = view {
            still(commands, live, (&shown, of), assets);
            continue;
        }
        let Some(size) = wanted.get(id) else {
            put_away(commands, &mut live.state, &mut taken);
            continue;
        };
        let aspect = size.x as f32 / size.y as f32;
        let mut resized = false;
        if let Some(mut image) = assets.split().0.get_mut(&live.image)
            && (image.width(), image.height()) != (size.x, size.y)
        {
            image.resize(Extent3d {
                width: size.x,
                height: size.y,
                depth_or_array_layers: 1,
            });
            // Its camera is made for the image's shape (a wide view's
            // follows the window's).
            put_away(commands, &mut live.state, &mut taken);
            resized = true;
        }
        let Some(view) = gui.scene_of(TextureId(*id)) else {
            continue;
        };
        if matches!(view, SceneView::MainMenu) {
            main_menu_live = Some((live.image.clone(), resized));
            continue;
        }
        if let State::Idle = live.state {
            live.state = match view {
                SceneView::MainMenu | SceneView::Still { .. } => unreachable!(),
                SceneView::Model(name) => State::Loading(model(
                    gui.resolver().clone(),
                    gui.game,
                    name.clone(),
                    aspect,
                )),
                SceneView::Item(template) => {
                    State::Loading(item(gui.item_resolver(template), template.clone(), aspect))
                }
                SceneView::Dressed {
                    appearance,
                    armour,
                    good_evil,
                } => State::Loading(creature_figure(
                    gui.resolver().clone(),
                    gui.game,
                    (*appearance, armour.clone(), *good_evil),
                    aspect,
                )),
                SceneView::Class { portrait, class } => State::Loading(class_figure(
                    gui.resolver().clone(),
                    gui.game,
                    (portrait.clone(), *class),
                )),
                SceneView::Made {
                    portrait,
                    class,
                    head,
                    centred,
                    ours,
                    clip,
                    posed,
                } => State::Loading(made_figure(
                    gui.resolver().clone(),
                    gui.game,
                    (
                        portrait.clone(),
                        *class,
                        *head,
                        *centred,
                        *ours,
                        clip.clone(),
                    ),
                    *posed,
                )),
                SceneView::Member { nth, alignment } => member(*nth, *alignment),
            };
        }
        if let State::Loading(task) = &mut live.state
            && let Some(read) = block_on(poll_once(task))
        {
            live.state = match (read, free_layer(&taken)) {
                (Ok(ready), Some(layer)) => {
                    taken.insert(layer);
                    live.posing = ready.pivot.map(|pivot| Posing {
                        pivot,
                        eye: ready.frame.eye,
                        half: ready.frame.half,
                    });
                    spawn(commands, &live.image, layer, ready, assets, true)
                }
                (Ok(_), None) => {
                    warn!(target: "ui", ?view, "a 3D view is not drawn: no render layer is free");
                    State::Failed
                }
                (Err(why), _) => {
                    warn!(target: "ui", ?view, %why, "a 3D view is not drawn");
                    State::Failed
                }
            };
        }
    }
    for id in gone {
        if let Some(live) = scenes.views.get(&id)
            && matches!(live.state, State::Idle | State::Failed | State::Still)
            && let Some(live) = scenes.views.remove(&id)
        {
            assets.split().0.remove(&live.image);
            scenes.freed.push(id);
            debug!(target: "ui", id, views = scenes.views.len(), "a view no screen asks for is let go");
        }
    }
    match main_menu_live {
        Some((image, resized)) => {
            if resized {
                for entry in scenes.menus.values_mut() {
                    put_away(commands, &mut entry.state, &mut taken);
                }
            }
            // Keep the active campaign's menu scene and (when both games are
            // installed) the other campaign's preloaded and spawned so
            // switching is an instant camera/visibility toggle.
            let games: Vec<Game> = if campaigns.is_empty() {
                vec![gui.game]
            } else {
                let mut list = campaigns.to_vec();
                if !list.contains(&gui.game) {
                    list.push(gui.game);
                }
                list
            };
            for game in games {
                let active = game == gui.game;
                let layer = menu_layer(game);
                let entry = scenes.menus.entry(layer).or_insert_with(|| MenuScene {
                    layer,
                    state: State::Idle,
                });
                if let State::Idle = entry.state {
                    let resolver = active.then(|| gui.resolver().clone());
                    entry.state = State::Loading(main_menu(resolver, game));
                }
                if let State::Loading(task) = &mut entry.state
                    && let Some(read) = block_on(poll_once(task))
                {
                    entry.state = match read {
                        Ok(ready) => spawn(commands, &image, entry.layer, ready, assets, active),
                        Err(why) => {
                            warn!(target: "ui", ?game, %why, "a main menu 3D view is not drawn");
                            State::Failed
                        }
                    };
                }
                if let State::Shown { camera, root, .. } = entry.state {
                    if let Ok(mut cam) = cameras.get_mut(camera)
                        && cam.is_active != active
                    {
                        cam.is_active = active;
                    }
                    let want_vis = if active {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    };
                    if let Ok(mut vis) = visibilities.get_mut(root)
                        && *vis != want_vis
                    {
                        *vis = want_vis;
                    }
                }
            }
        }
        None => {
            for entry in scenes.menus.values_mut() {
                put_away(commands, &mut entry.state, &mut taken);
            }
        }
    }
}

/// The main menu shows as one picture. The first time it is up, the
/// screens are held back and the window stays black until its 3D view can
/// draw the figure and its smoke whole (`PictureWait`), or the view could
/// not be read. On a cold shader cache the menu's buttons and logo showed
/// seconds before its figure and smoke (issue 409).
fn hold_menu(
    mut scenes: ResMut<GuiScenes>,
    ui: Option<Res<Ui>>,
    (warmup, compiled): (Option<Res<Warmup>>, Option<Res<Compiled>>),
    mut composites: Query<&mut UiComposite>,
) {
    let scenes = &mut *scenes;
    let menu = ui.as_ref().and_then(|ui| {
        let gui = ui.assets.as_ref()?;
        let mut quads = ui.layers.iter().flat_map(|layer| &layer.quads);
        quads
            .find(|quad| {
                quad.texture.0 >= TextureId::SCENES
                    && matches!(gui.scene_of(quad.texture), Some(SceneView::MainMenu))
            })
            .map(|_| gui.game)
    });
    let hold = &mut scenes.menu;
    if let Some(game) = menu
        && !hold.done
    {
        let compiled = compiled.as_deref();
        let wanted = hold
            .wanted
            .get_or_insert_with(|| PictureWait::begin(compiled));
        match scenes
            .menus
            .get(&menu_layer(game))
            .map(|scene| &scene.state)
        {
            Some(State::Shown { .. }) => {
                let drawn = hold
                    .drawn
                    .get_or_insert_with(|| PictureWait::begin(compiled));
                hold.done = drawn.ready(compiled, warmup.is_some());
            }
            Some(State::Failed) => hold.done = true,
            _ => {}
        }
        hold.done |= wanted.timed_out();
        if hold.done {
            let ms = (wanted.waited() * 1000.0).round();
            info!(target: "ui", ms, "the main menu shows, its 3D view drawn");
        }
    }
    let held = menu.is_some() && !hold.done;
    hold.held = held;
    for mut composite in &mut composites {
        if composite.held != held {
            composite.held = held;
        }
    }
}

/// `ready`'s models under a root of their own on `layer`, and a camera
/// drawing them into `image`.
pub(crate) fn spawn(
    commands: &mut Commands,
    image: &Handle<Image>,
    layer: usize,
    ready: Ready,
    assets: &mut ModelAssets,
    active: bool,
) -> State {
    let Ready {
        models,
        textures,
        frame,
        stage,
        ..
    } = ready;
    let root = commands
        .spawn((
            Transform::IDENTITY,
            if active {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
            ViewRoot(layer),
        ))
        .id();
    let (images, mut stores) = assets.split();
    // A staged figure is lit by its stage's lights and ambient (none on
    // the sheet: reone's GUI scenes have no ambient light); the other views
    // flat.
    let ambient = stage.as_ref().map_or([1.0; 3], |stage| stage.ambient);
    let backdrop = stage.as_ref().and_then(|stage| stage.backdrop);
    let aspect = images.get(image).map_or(1.0, |image| {
        image.width() as f32 / image.height().max(1) as f32
    });
    let mut spawner = Spawner::new(&textures, AreaLight::ambient(ambient), images);
    let mut nodes = Vec::new();
    for (index, placed) in models.iter().enumerate() {
        let (model, its) = spawner.placed(
            commands,
            &mut stores,
            (placed, usize::MAX - index, false),
            (root, &nodes, 0),
        );
        // Not the scene's: the views that find models by index pass it by.
        commands.entity(model).remove::<SceneModel>();
        nodes.push(its);
    }
    // A stage's backdrop fills the view, drawn on black: its particles add
    // light, which a clear view would not keep. Lights alone keep it clear.
    let clear = if let Some(stage) = stage {
        let backdrop = !stage.emitters.is_empty();
        let eye = (
            frame.eye.x_axis.truncate().normalize(),
            frame.eye.y_axis.truncate().normalize(),
        );
        // Run long enough that its longest-lived particles are all out (the
        // main menu's mist lives 10 s).
        let warm = (stage.emitters.iter())
            .map(|(_, params, _)| params.life)
            .fold(STAGE_WARM, f32::max);
        let emitters = crate::emitter_view::spawn(
            commands,
            root,
            stage.emitters,
            &stage.textures,
            (images, stores.meshes, stores.materials),
            eye,
            warm,
        );
        commands.entity(root).insert(emitters);
            let list = LightList::of(stage.lights);
            let lights = stores.buffers.add(crate::shader_data::buffer_of(&list));
            commands.entity(root).insert(ViewLights(lights, list));
        if backdrop { Color::BLACK } else { Color::NONE }
    } else {
        Color::NONE
    };
    let (projection, sub_camera_view) = match frame.lens {
        Some(lens) => {
            let (perspective, sub) = lens.camera(aspect);
            (Projection::Perspective(perspective), Some(sub))
        }
        None => (
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::FixedVertical {
                    viewport_height: frame.half * 2.0,
                },
                near: -50.0,
                far: 50.0,
                ..OrthographicProjection::default_3d()
            }),
            None,
        ),
    };
    let camera = commands
        .spawn((
            Camera3d::default(),
            // Its models draw with `OdysseyMaterial`, whose shader reads the
            // transmission texture (`scene::camera_view`).
            bevy::pbr::ScreenSpaceTransmission::default(),
            Camera {
                order: -5,
                is_active: active,
                clear_color: ClearColorConfig::Custom(clear),
                sub_camera_view,
                ..default()
            },
            RenderTarget::Image(image.clone().into()),
            projection,
            Tonemapping::None,
            DebandDither::Disabled,
            Transform::from_matrix(frame.eye),
            RenderLayers::layer(layer),
            OverlayCamera,
            ViewCamera,
        ))
        .id();
    if let Some(backdrop) = backdrop {
        commands
            .entity(camera)
            .insert(Visibility::Inherited)
            .with_child((Backdrop(backdrop), Transform::IDENTITY, Visibility::Inherited, RenderLayers::layer(layer)));
    }
    State::Shown {
        camera,
        root,
        layer,
    }
}

/// A view's background (`Stage::backdrop`): an unlit picture of the gradient, hung from the view's camera, as far back as the camera
/// sees and as wide and tall as its view there (`backdrops`).
#[derive(Component)]
pub(crate) struct Backdrop(head_live::portrait::Background);

/// The gradient's picture's width and height in pixels.
const BACKDROP_SIDE: u32 = 256;

/// Each new backdrop given its picture, and each backdrop fitted to its camera's view, after the cameras' lenses are updated.
fn backdrops(
    mut commands: Commands,
    new: Query<(Entity, &Backdrop), Without<Mesh3d>>,
    mut placed: Query<(&ChildOf, &mut Transform), With<Backdrop>>,
    lenses: Query<&Projection>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    for (entity, Backdrop(background)) in &new {
        let picture = images.add(Image::new(
            Extent3d { width: BACKDROP_SIDE, height: BACKDROP_SIDE, depth_or_array_layers: 1 },
            TextureDimension::D2,
            background.rgba(BACKDROP_SIDE),
            // The view's target stores what the shader writes as it is, so the picture's sRGB values go in unconverted.
            TextureFormat::Rgba8Unorm,
            bevy::asset::RenderAssetUsages::RENDER_WORLD,
        ));
        let material = materials.add(StandardMaterial {
            base_color_texture: Some(picture),
            unlit: true,
            cull_mode: None,
            ..default()
        });
        commands.entity(entity).insert((
            Mesh3d(meshes.add(Rectangle::new(1.0, 1.0))),
            MeshMaterial3d(material),
            bevy::light::NotShadowCaster,
            bevy::light::NotShadowReceiver,
        ));
    }
    for (camera, mut transform) in &mut placed {
        let Ok(lens) = lenses.get(camera.parent()) else {
            continue;
        };
        let (middle, size, back) = match lens {
            Projection::Orthographic(lens) => (lens.area.center(), lens.area.size(), lens.far * 0.98),
            Projection::Perspective(lens) => {
                let back = lens.far * 0.9;
                let tall = 2.0 * back * (lens.fov / 2.0).tan();
                (Vec2::ZERO, Vec2::new(tall * lens.aspect_ratio, tall), back)
            }
            _ => continue,
        };
        let fitted = Transform::from_translation(middle.extend(-back)).with_scale(size.extend(1.0));
        if *transform != fitted {
            *transform = fitted;
        }
    }
}

/// How far `KJK_VIEW_TILT` tips each posed figure's top toward the camera,
/// in degrees, so that a picture can look down on a head (0 when unset).
fn view_tilt() -> f32 {
    static TILT: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *TILT.get_or_init(|| {
        std::env::var("KJK_VIEW_TILT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.0)
    })
}

/// How far `KJK_VIEW_TURN` turns each posed figure about its upright axis,
/// in degrees, on top of the view's own turn, so that a picture can look at a
/// head from the side (0 when unset).
fn view_turn() -> f32 {
    static TURN: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *TURN.get_or_init(|| {
        std::env::var("KJK_VIEW_TURN")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.0)
    })
}

/// Whether `KJK_VIEW_STILL=1` holds each made character's figure in its rest
/// pose, with no idle or expression, so that a close film stays on the face.
fn view_still() -> bool {
    static STILL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *STILL.get_or_init(|| std::env::var("KJK_VIEW_STILL").is_ok_and(|v| v == "1"))
}

/// Whether `KJK_VIEW_KOTOR` shows the made character's KOTOR head in place of ours, so that a picture can compare them.
fn view_kotor() -> bool {
    static KOTOR: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *KOTOR.get_or_init(|| std::env::var_os("KJK_VIEW_KOTOR").is_some())
}

/// The `appearance.2da` row `KJK_VIEW_APPEARANCE` names, which the made character takes in place of its portrait's, so that a
/// picture can show a head no player portrait has.
fn view_appearance() -> Option<u16> {
    static ROW: std::sync::OnceLock<Option<u16>> = std::sync::OnceLock::new();
    *ROW.get_or_init(|| std::env::var("KJK_VIEW_APPEARANCE").ok()?.parse().ok())
}

/// The clip `KJK_VIEW_CLIP` names, which the made character's head plays in place of the one its view asks for.
fn view_clip() -> Option<&'static str> {
    static CLIP: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    CLIP.get_or_init(|| std::env::var("KJK_VIEW_CLIP").ok()).as_deref()
}

/// The expression `KJK_VIEW_EXPRESSION` names by its id (`head_live::expressions`), with its strength after an `@` (1 when left
/// out), which the made character's head holds in place of the clip its view asks for, so that a picture can show it.
fn view_expression() -> Option<(u8, f32)> {
    static EXPRESSION: std::sync::OnceLock<Option<(u8, f32)>> = std::sync::OnceLock::new();
    *EXPRESSION.get_or_init(|| {
        let asked = std::env::var("KJK_VIEW_EXPRESSION").ok()?;
        let (id, strength) = asked.trim().split_once('@').unwrap_or((asked.trim(), "1"));
        Some((id.parse().ok()?, strength.parse().ok()?))
    })
}

/// The mask model `KJK_VIEW_HEADGEAR` names (`i_mask_010`), hung on the
/// made character's head, so that a picture can show it on our head.
fn view_headgear() -> Option<&'static str> {
    static HEADGEAR: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    HEADGEAR
        .get_or_init(|| {
            std::env::var("KJK_VIEW_HEADGEAR")
                .ok()
                .map(|name| name.trim().to_ascii_lowercase())
                .filter(|name| !name.is_empty())
        })
        .as_deref()
}

/// How much `KJK_VIEW_SPAN` scales each view's frame, so that a picture can
/// come close on the face (1 when unset).
fn view_span() -> f32 {
    static SPAN: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *SPAN.get_or_init(|| {
        std::env::var("KJK_VIEW_SPAN")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0)
    })
}

/// How far `KJK_VIEW_SHIFT` ("right,up") moves each view's camera, in shares
/// of the view's unscaled height, so that a close picture can aim at the
/// face (none when unset).
fn view_shift() -> (f32, f32) {
    static SHIFT: std::sync::OnceLock<(f32, f32)> = std::sync::OnceLock::new();
    *SHIFT.get_or_init(|| {
        let v = std::env::var("KJK_VIEW_SHIFT").unwrap_or_default();
        let mut parts = v.split(',').map(|x| x.trim().parse().unwrap_or(0.0));
        (parts.next().unwrap_or(0.0), parts.next().unwrap_or(0.0))
    })
}

/// A still picture of view `of` in `live`'s image (`SceneView::Still`):
/// the first time it is asked for, once `of` is shown, the GPU copies `of`'s
/// image back once, and its rows become this view's image. It is never
/// taken again.
fn still(
    commands: &mut Commands,
    live: &mut Live,
    (shown, of): (&[(SceneView, Handle<Image>)], &SceneView),
    assets: &mut ModelAssets,
) {
    match &live.state {
        State::Idle => {
            let Some((_, source)) = shown.iter().find(|(view, _)| view == of) else {
                return;
            };
            let Some(size) = (assets.split().0.get(source)).map(|image| (image.width(), image.height())) else {
                return;
            };
            live.state = State::Reading(read_back(commands, source, size));
        }
        State::Reading(slot) => {
            let (width, height, pixels) = match copied_pixels(slot) {
                None => return,
                Some(Ok(copied)) => copied,
                Some(Err(why)) => {
                    warn!(target: "ui", %why, "a still picture of a 3D view is not taken");
                    live.state = State::Failed;
                    return;
                }
            };
            let picture = Image::new(
                Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                pixels,
                TextureFormat::Rgba8Unorm,
                bevy::asset::RenderAssetUsages::default(),
            );
            let _ = assets.split().0.insert(&live.image, picture);
            live.state = State::Still;
        }
        _ => {}
    }
}

/// `KJK_VIEW_HOLD=<seconds>`: how long the 3D view's clip holds each of
/// its keys (`held`), for pictures of a clip's poses one by one.
fn view_hold() -> Option<f32> {
    static HOLD: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    *HOLD.get_or_init(|| std::env::var("KJK_VIEW_HOLD").ok()?.parse().ok().filter(|s: &f32| *s > 0.0))
}

/// A moment of the view's clip, in seconds or as a share of its length.
#[derive(Clone, Copy)]
enum At {
    Seconds(f32),
    Share(f32),
}

impl At {
    fn of(self, length: f32) -> f32 {
        match self {
            At::Seconds(seconds) => seconds,
            At::Share(share) => share * length,
        }
    }
}

/// `KJK_VIEW_AT=<seconds>` or `KJK_VIEW_AT=<percent>%`: the moment at which the 3D view's clip holds still, so that two pictures
/// of one clip on two heads show the same key.
fn view_at() -> Option<At> {
    static AT: std::sync::OnceLock<Option<At>> = std::sync::OnceLock::new();
    *AT.get_or_init(|| {
        let v = std::env::var("KJK_VIEW_AT").ok()?;
        match v.trim().strip_suffix('%') {
            Some(percent) => percent.trim().parse().ok().map(|p: f32| At::Share(p / 100.0)),
            None => v.trim().parse().ok().map(At::Seconds),
        }
    })
}

/// `clip` with each of its key times held still for `hold` seconds, one
/// after the other. A track without a key at a time keeps its last key.
fn held(clip: &asset_odyssey::anim::AnimationIr, hold: f32) -> asset_odyssey::anim::AnimationIr {
    fn at<T: Copy>(keys: &[(f32, T)], time: f32) -> Option<T> {
        let last = keys.iter().rev().find(|(t, _)| *t <= time + 1e-4);
        last.or(keys.first()).map(|(_, v)| *v)
    }
    fn hold_keys<T: Copy>(keys: &[(f32, T)], times: &[f32], hold: f32) -> Vec<(f32, T)> {
        let mut out = Vec::new();
        for (i, &time) in times.iter().enumerate() {
            if let Some(v) = at(keys, time) {
                out.push((i as f32 * hold, v));
                out.push(((i + 1) as f32 * hold - 0.01, v));
            }
        }
        out
    }
    let mut times: Vec<f32> = (clip.tracks.iter())
        .flat_map(|t| t.positions.iter().map(|k| k.0).chain(t.orientations.iter().map(|k| k.0)))
        .collect();
    times.sort_by(f32::total_cmp);
    times.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    info!(target: "ui", clip = %clip.name, ?times, "the view holds each key of its clip");
    let mut out = clip.clone();
    for track in &mut out.tracks {
        track.positions = hold_keys(&track.positions, &times, hold);
        track.orientations = hold_keys(&track.orientations, &times, hold);
    }
    out.length = times.len() as f32 * hold;
    out.events.clear();
    out
}

/// Where `KJK_VIEW_LAMP` ("right,up,beyond") puts one more white lamp on
/// the made character's stage, in metres from the figure's pivot along the
/// camera's right, its up and its line of sight, so that a picture can light
/// a head from behind (none when unset).
fn view_lamp() -> Option<Vec3> {
    static LAMP: std::sync::OnceLock<Option<Vec3>> = std::sync::OnceLock::new();
    *LAMP.get_or_init(|| {
        let v = std::env::var("KJK_VIEW_LAMP").ok()?;
        let mut parts = v.split(',').map(|x| x.trim().parse().unwrap_or(0.0));
        Some(Vec3::new(
            parts.next().unwrap_or(0.0),
            parts.next().unwrap_or(0.0),
            parts.next().unwrap_or(0.0),
        ))
    })
}

/// A view camera's place and lens, which `pose_views` changes.
type ViewEye = (&'static mut Transform, &'static mut Projection);

/// Each posable view turned and zoomed as its screen asks this frame
/// (`ui::vm::Pose`): the figure turned about the upright axis through its
/// pivot, under the stage's lights, which stay; the camera's frame made
/// taller or shorter about the same eye, and lowered along its up.
fn pose_views(
    scenes: Res<GuiScenes>,
    mut roots: Query<&mut Transform, With<ViewRoot>>,
    mut cameras: Query<ViewEye, (With<ViewCamera>, Without<ViewRoot>)>,
) {
    let unposed = ui::vm::Pose {
        turn: 0.0,
        span: 1.0,
        lower: 0.0,
    };
    for (id, live) in &scenes.views {
        let (State::Shown { camera, root, .. }, Some(posing)) = (&live.state, live.posing) else {
            continue;
        };
        let pose = scenes.poses.get(id).copied().unwrap_or(unposed);
        let right = posing.eye.x_axis.truncate().normalize_or_zero();
        let turned = Transform::from_matrix(
            Mat4::from_translation(posing.pivot)
                * Mat4::from_axis_angle(right, view_tilt().to_radians())
                * Mat4::from_rotation_z((pose.turn + view_turn()).to_radians())
                * Mat4::from_translation(-posing.pivot),
        );
        if let Ok(mut transform) = roots.get_mut(*root)
            && *transform != turned
        {
            *transform = turned;
        }
        let Ok((mut eye, mut projection)) = cameras.get_mut(*camera) else {
            continue;
        };
        let up = posing.eye.y_axis.truncate().normalize_or_zero();
        let (shift_right, shift_up) = view_shift();
        let lowered = Transform::from_matrix(
            Mat4::from_translation(
                posing.half * 2.0 * (right * shift_right + up * (shift_up - pose.lower)),
            ) * posing.eye,
        );
        if *eye != lowered {
            *eye = lowered;
        }
        let height = posing.half * 2.0 * pose.span * view_span();
        if let Projection::Orthographic(lens) = &mut *projection
            && !matches!(lens.scaling_mode, ScalingMode::FixedVertical { viewport_height } if viewport_height == height)
        {
            lens.scaling_mode = ScalingMode::FixedVertical {
                viewport_height: height,
            };
        }
    }
}

/// Our head's meshes moved to the slider values the designer asks for
/// (`our_head::follow`), and painted again for them (`our_head::repainted`).
/// The paint's thread starts with the first view of our head.
///
/// The head's test settings file (`head_live::paint::settings`) is read
/// again each frame. When it changes, the head is painted again, and the
/// skin's material is prepared again, so that its shader takes the new
/// settings. Its `KJK_HEAD_SHAPE` ("id=value" pairs separated by commas)
/// sets sliders by their ids over the designer's values, and its
/// `KJK_HEAD_LIGHTING` (`classic` or `enhanced`) sets the Lighting option,
/// which goes back to the settings' own when the file no longer sets it.
/// `wait head` waits until the last paint asked for has been drawn
/// (`our_head::Repaint::drawn`).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn design_views(
    scenes: Res<GuiScenes>,
    mut parts: Query<crate::our_head::Parts>,
    mut models: Query<(
        &mut crate::our_head::OurHeadModel,
        Option<&mut crate::scene::Animator>,
    )>,
    mut transforms: Query<&mut Transform>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut binds: ResMut<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>,
    mut materials: ResMut<Assets<crate::material::OdysseyMaterial>>,
    mut images: ResMut<Assets<Image>>,
    (mut repaint, mut version, mut home_lighting, mut designing): (
        Local<Option<crate::our_head::Repaint>>,
        Local<u64>,
        Local<Option<crate::rolloff::LightingMode>>,
        Local<bool>,
    ),
    (compiled, states, lighting): (
        Option<Res<Compiled>>,
        Option<ResMut<console::States>>,
        Option<ResMut<crate::rolloff::LightingMode>>,
    ),
) {
    let Some(design) = scenes.design.as_ref() else {
        if std::mem::take(&mut *designing) {
            crate::our_head::forget_designer_paint();
        }
        return;
    };
    *designing = true;
    let settings = head_live::paint::settings::in_use();
    if settings {
        head_live::paint::settings::reload();
    }
    let changed = head_live::paint::settings::version() != *version;
    *version = head_live::paint::settings::version();
    if settings && let Some(mut lighting) = lighting {
        let home = *home_lighting.get_or_insert(*lighting);
        let named = head_live::paint::settings::var("KJK_HEAD_LIGHTING");
        lighting.set_if_neq(named.map_or(home, |named| {
            crate::rolloff::LightingMode::named(named.trim())
        }));
    }
    let wanted = shaped(&design.sliders);
    let repaint = repaint.get_or_insert_with(crate::our_head::Repaint::default);
    if changed {
        repaint.again();
        for (_, material, _, _) in parts.iter() {
            let _ = materials.get_mut(&material.0);
        }
    }
    crate::our_head::follow(
        &design.head,
        Some(&wanted),
        &(design.hair_colour, design.hair.clone(), design.skin.clone()),
        (&mut parts, &mut models, &mut transforms),
        (&mut meshes, &mut binds),
        repaint,
    );
    let frames = compiled.as_deref().map_or(0, Compiled::frames);
    crate::our_head::repainted(repaint, &parts, &mut materials, &mut images, frames);
    crate::our_head::relashed(&wanted, design.hair_colour, &parts, &materials, &mut images);
    if let Some(mut states) = states {
        let drawn = compiled
            .as_deref()
            .is_none_or(|compiled| repaint.drawn(compiled));
        states.0.insert("head".into(), drawn);
    }
}

/// The designer's slider values `design`, with the sliders that the head's
/// test setting `KJK_HEAD_SHAPE` names set to its values.
fn shaped(design: &[f32]) -> Vec<f32> {
    let mut values = design.to_vec();
    let (Some(text), Some(kit)) = (
        head_live::paint::settings::var("KJK_HEAD_SHAPE"),
        crate::our_head::kit(),
    ) else {
        return values;
    };
    for (id, value) in text.split(',').filter_map(|pair| pair.split_once('=')) {
        let at = kit.meta.sliders.iter().position(|s| s.id == id.trim());
        match (at, value.trim().parse()) {
            (Some(at), Ok(value)) if at < values.len() => values[at] = value,
            _ => {
                warn_once!(target: "ui", id, value, "KJK_HEAD_SHAPE: no slider with that id, or not a number")
            }
        }
    }
    values
}

/// Our head's lash bands shortened as far as its lids are closed, after
/// the clips have turned the lid bones (`our_head::blink`). A time held by
/// `anim` (the console's `record`) holds the blink too.
fn blink_views(
    mut parts: Query<crate::our_head::Parts>,
    models: Query<&crate::our_head::OurHeadModel>,
    mut transforms: Query<&mut Transform>,
    mut meshes: ResMut<Assets<Mesh>>,
    (time, held): (Res<Time>, Res<console::AnimationTime>),
) {
    crate::our_head::blink(
        &mut parts,
        &models,
        &mut transforms,
        &mut meshes,
        crate::scene::animation_seconds(&time, &held),
    );
}

/// A view's root: its meshes go on this layer.
#[derive(Component)]
struct ViewRoot(usize);

/// A view's own lights (its stage's), for its materials: the buffer the
/// shader reads, and the list it holds.
#[derive(Component)]
struct ViewLights(Handle<ShaderBuffer>, LightList);

/// Each view's lights told the options' Lighting, as the area's are
/// (`rolloff`), so a view lights our head as the world does.
fn lighting_views(
    lighting: Option<Res<crate::rolloff::LightingMode>>,
    mut roots: Query<&mut ViewLights>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    let Some(lighting) = lighting else { return };
    let enhanced = u32::from(lighting.enhanced());
    for mut view in &mut roots {
        if view.1.enhanced != enhanced {
            view.1.enhanced = enhanced;
            if let Some(mut buffer) = buffers.get_mut(&view.0) {
                crate::shader_data::set(&mut buffer, &view.1);
            }
        }
    }
}

/// Each lit view's materials given its lights rather than the area's.
fn light_views(
    roots: Query<(Entity, &ViewLights)>,
    children: Query<&Children>,
    surfaces: Query<&MeshMaterial3d<OdysseyMaterial>>,
    mut materials: ResMut<Assets<OdysseyMaterial>>,
) {
    for (root, ViewLights(lights, _)) in &roots {
        for entity in children.iter_descendants(root) {
            let Ok(handle) = surfaces.get(entity) else {
                continue;
            };
            let stale = materials
                .get(&handle.0)
                .is_some_and(|material| material.lights != *lights);
            if stale && let Some(mut material) = materials.get_mut(&handle.0) {
                material.lights = lights.clone();
            }
        }
    }
}

/// A screen's 3D view's camera.
#[derive(Component)]
struct ViewCamera;

/// Each view's camera takes the samples the Anti-aliasing setting asks for
/// (`Antialias::view_msaa`). Bevy's own default is 4 samples a pixel, and
/// before this the views kept it even when the player had turned
/// anti-aliasing off. The main menu's smoke and mist cover most of the
/// window with many large blended quads, so 4 samples a pixel made the menu
/// slow on weak GPUs.
fn view_samples(
    temporal: Option<Res<crate::temporal::Temporal>>,
    mut cameras: Query<&mut Msaa, With<ViewCamera>>,
) {
    let wanted = temporal.map_or(Msaa::Sample4, |temporal| temporal.used.view_msaa());
    for mut msaa in &mut cameras {
        if *msaa != wanted {
            *msaa = wanted;
        }
    }
}

/// For a dump, how much drawing the views' particles take, measured the
/// same way on any GPU (`emitter_view::Coverage`): `view_particles`, the quads drawn, the
/// pixels they cover (each as often as it is drawn over), the views'
/// pixels, and the samples each pixel takes. `effects` is the Effects
/// Quality, and `shaded` the pixels the particles are drawn over at it: at
/// Low a quarter of `pixels`, since they are drawn at half the width and
/// height. At Low each particle pixel is one sample. Laying the half-size
/// texture over the view then reads each of the view's pixels once more.
fn particle_facts(
    scenes: Res<GuiScenes>,
    quality: Option<Res<crate::effects_quality::EffectsQuality>>,
    cameras: Query<(&Camera, &GlobalTransform, &Msaa)>,
    roots: Query<&crate::emitter_view::Emitters>,
    meshes: Res<Assets<Mesh>>,
    mut facts: ResMut<console::DumpFacts>,
) {
    if !facts.wanted() {
        return;
    }
    let quality = quality.map_or_else(Default::default, |quality| *quality);
    let mut views = Vec::new();
    let states = (scenes.views.values().map(|live| &live.state))
        .chain(scenes.menus.values().map(|scene| &scene.state));
    for state in states {
        let State::Shown {
            camera,
            root,
            layer,
        } = *state
        else {
            continue;
        };
        let (Ok((camera, eye, msaa)), Ok(emitters)) = (cameras.get(camera), roots.get(root)) else {
            continue;
        };
        let Some(size) = camera.physical_viewport_size() else {
            continue;
        };
        let clip_from_world = camera.clip_from_view() * eye.to_matrix().inverse();
        let coverage = emitters.coverage(&meshes, clip_from_world, size.as_vec2());
        views.push(serde_json::json!({
            "layer": layer,
            "quads": coverage.quads,
            "pixels": coverage.pixels.round(),
            "view_pixels": size.x * size.y,
            "samples": msaa.samples(),
            "effects": quality.name(),
            "shaded": (coverage.pixels * quality.pixel_part()).round(),
        }));
    }
    facts
        .0
        .insert("view_particles".into(), serde_json::Value::Array(views));
}

/// Each view's meshes on its layer, as they are spawned.
fn layer(
    mut commands: Commands,
    roots: Query<(Entity, &ViewRoot)>,
    children: Query<&Children>,
    meshes: Query<(), (With<Mesh3d>, Without<RenderLayers>)>,
) {
    for (root, ViewRoot(layer)) in &roots {
        for entity in children.iter_descendants(root) {
            if meshes.contains(entity) {
                commands.entity(entity).insert(RenderLayers::layer(*layer));
            }
        }
    }
}
