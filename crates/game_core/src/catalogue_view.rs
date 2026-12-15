//! The UI catalogue in the game (`kjk gui catalogue`, docs/UI.md, "The
//! catalogue in the game"). A story is staged (`story_stage::Staged`) in a
//! virtual window of one of the five sizes (`ui::catalogue::SIZES`), whatever
//! the real window is. A camera draws its screens into an image of the
//! device's exact pixel size, and a second camera shows that image in the
//! window, scaled to fit inside the device's outline (`ui::virtual_screen`). The mouse, the keys
//! and the pad reach the screens through the same mapping, so a click lands
//! on the control it is over.
//!
//! The catalogue's own keys are in `KEYS`. Each has a keyboard key and a pad
//! chord, named as `UiInput::raw` names them.
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::camera::{
    ClearColorConfig, OrthographicProjection, Projection, RenderTarget, ScalingMode,
};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureFormat};
use bevy::window::PrimaryWindow;
use console::{DumpFacts, UiRequests};
use ui::catalogue::{Input, SIZES, Size, Step, Story};
use ui::draw::DrawList;
use ui::screens::key_mapping::PAD_RAW;
use ui::virtual_screen::{Placement, View, WindowSize, place};
use vfs::Game;
use chrome::{Chrome, Facts, Hints, Look};
use collab::{Collab, Tool};
mod chrome;
mod collab;
#[cfg(feature = "probes")]
pub use collab::command_probes;
use crate::lifecycle_view::OverlayCamera;
use crate::scene::FrameSize;
use crate::sound::{Added, Now};
use crate::story_stage::{Kept, Scene, Staged, stage_with};
use crate::ui_input::{Held, gather};
use crate::ui_material::{UiMaterial, UiMaterialPlugin, UiParams};
use crate::ui_sounds::Rows;
use crate::ui_view::{Drawn, LAYER as SCREENS_LAYER, console_input};
/// The name `screenshot NAME screen` captures the virtual screen by: the
/// device's own pixels, without its outline and the window around it.
const SCREEN_IMAGE: &str = "screen";
/// The render layer of the quad that shows the image in the window.
const WINDOW_LAYER: usize = 10;
/// The stick's tilt from which a pad counts as used.
const STICK: f32 = 0.3;
/// How many frames the screens' image is drawn after a change, while their
/// meshes and textures reach the GPU.
const REDRAWN: u8 = 3;
/// What the catalogue's keys do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    /// The next of the five sizes.
    NextSize,
    /// A frame around every control, with its tag.
    Outlines,
    /// The next backdrop behind the screen.
    Backdrop,
    /// The tryout so far, saved as a story.
    SaveTryout,
    /// Back to the list of stories.
    List,
    /// KOTOR's layout or kjk's override of it.
    Layouts,
    /// The bar of the mode and the keys, hidden or shown.
    HideBar,
}
/// The catalogue's keys: what they do, the keyboard key and the pad chord.
const KEYS: [(Action, &str, &str); 7] = [
    (Action::NextSize, "F6", "LB+North"),
    (Action::List, "F8", "LB+East"),
    (Action::Outlines, "F9", "LB+South"),
    (Action::Backdrop, "F10", "LB+DPadUp"),
    (Action::SaveTryout, "F11", "LB+DPadDown"),
    (Action::Layouts, "F5", "LB+DPadLeft"),
    (Action::HideBar, "F12", "LB+DPadRight"),
];
/// What the catalogue opens on.
#[derive(Debug, Clone)]
pub struct Start {
    pub module: String,
    pub story: Story,
    pub game: Game,
    /// The size it opens at, by name (`ui::catalogue::SIZES`).
    pub size: &'static str,
    /// It opens on the list of stories, with the cursor on `story`.
    pub list: bool,
}
pub struct CataloguePlugin {
    pub start: Start,
}
impl Plugin for CataloguePlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
/// The story on its virtual screen, and how it is shown.
#[derive(Resource)]
struct Catalogue {
    start: Start,
    discovery: vfs::Discovery,
    staged: Staged,
    /// The place of the size in `SIZES`.
    size: usize,
    /// The window as the camera that shows the image last saw it.
    window: WindowSize,
    placement: Placement,
    /// The screens as the last frame drew them.
    layers: Vec<DrawList>,
    /// The screen module and the layout of each of `layers`.
    names: Vec<(String, String)>,
    collab: Collab,
    chrome: Chrome,
    /// What `ui` commands of the console left for the next frame's input.
    scripted: Vec<Vec<String>>,
    scripted_hold: Option<[f32; 2]>,
    /// The right stick's sideways push a script holds (`ui turn X`).
    scripted_turn: f32,
    sticks: Held,
    last_pointer: Option<Vec2>,
    rows: Rows,
    /// The list or a story could not be opened, so it is not tried each
    /// frame.
    reopen_failed: bool,
    /// The screen is the list of stories, not a story.
    listing: bool,
    /// How many times the staged screens were replaced by ones with other
    /// assets than the ones before.
    assets_replaced: u32,
    /// How many times the staged screens were replaced, whatever their
    /// assets.
    restaged: u32,
    /// kjk's overrides of KOTOR's layouts are applied (`ui::layout_files`).
    overrides: bool,
    /// The assets of each game shown, kept for the next story of the game.
    kept: Kept,
}
impl Catalogue {
    fn open(start: &Start, overrides: bool) -> Result<Catalogue, String> {
        todo!()
    }
    /// The story opened with its steps taken, in the window of `size`.
    fn stage(
        kept: Option<&mut Kept>,
        discovery: &vfs::Discovery,
        start: &Start,
        size: Size,
    ) -> Result<Staged, String> {
        todo!()
    }
    /// The story of `start` opened as `stage` does, with `more` steps taken
    /// after its own, or the list of stories when `list`. It uses the
    /// assets of the screens shown now and of the games shown before, so
    /// that the install's files are not read again. When it fails, the
    /// screens shown draw as they did.
    fn restage(
        &mut self,
        start: &Start,
        more: &[Step],
        list: bool,
    ) -> Result<Staged, String> {
        todo!()
    }
    /// `staged` shown in place of the screens so far. A change of game
    /// is a change of assets, and the textures and sounds made from the
    /// old ones belong to them (the new assets use the same texture
    /// numbers), so what was made from those is forgotten.
    fn replace(&mut self, staged: Staged) {
        todo!()
    }
    /// The list of stories, with its cursor on the story of `start`.
    fn stage_list(
        kept: Option<&mut Kept>,
        discovery: &vfs::Discovery,
        start: &Start,
        size: Size,
    ) -> Result<Staged, String> {
        todo!()
    }
    /// The list of stories shown, its cursor on the story that was open.
    fn show_list(&mut self) {
        todo!()
    }
    /// The story `module/name` of the list opened live, on the game shown
    /// when it is drawn on it, else on its first game.
    fn open_story(&mut self, module: &str, name: &str) {
        todo!()
    }
    fn size(&self) -> Size {
        todo!()
    }
    /// What the bar says.
    fn facts(&self) -> Facts {
        todo!()
    }
    fn look(&self) -> Look {
        todo!()
    }
    /// The part of the window the image is shown in: all of it but the bar.
    fn area(&self) -> (f32, f32) {
        todo!()
    }
    fn view(&self) -> View {
        todo!()
    }
    /// Where the image stands in the window now.
    fn placed(&self) -> Placement {
        todo!()
    }
    /// The bar hidden or shown again. When the key hid it (`told`), a
    /// notice says how to bring it back. The console's command shows none,
    /// so a scripted picture taken at once has no notice over it.
    fn hide_bar(&mut self, hidden: bool, told: bool) {
        todo!()
    }
    /// The screens' setting for the overrides made to say what the key
    /// chose. The stack reads its layouts again when it changes.
    fn apply_overrides(&mut self) {
        todo!()
    }
    fn set_overrides(&mut self, on: bool) {
        todo!()
    }
    /// `shown` as the layers drawn and the screens they belong to.
    fn show_frame(&mut self, shown: Vec<ui::over_play::Shown>) {
        todo!()
    }
    fn set_size(&mut self, size: usize) {
        todo!()
    }
    fn act(&mut self, action: Action) {
        todo!()
    }
    /// A `ui` command of the console for the catalogue itself. Whether it
    /// was one.
    fn command(&mut self, words: &[&str]) -> bool {
        todo!()
    }
    /// A `ui` command of the console, for the screens or the catalogue.
    fn request(&mut self, request: &[String]) {
        todo!()
    }
}
/// The window's logical size and its physical pixels to each logical one:
/// from the camera that shows the image, else from the window, else from the
/// headless frame.
fn window_of(
    camera: Option<&Camera>,
    window: Option<&Window>,
    frame: Option<&FrameSize>,
) -> Option<WindowSize> {
    todo!()
}
/// This frame's input for the screens, from the real devices and the
/// console, and the catalogue's own keys taken out of it.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn step(
    mut cat: ResMut<Catalogue>,
    (
        keys,
        mouse,
    ): (Option<Res<ButtonInput<KeyCode>>>, Option<Res<ButtonInput<MouseButton>>>),
    (mut typed, mut wheel): (MessageReader<KeyboardInput>, MessageReader<MouseWheel>),
    pads: crate::pad::Pads,
    pad_map: Option<Res<crate::pad::PadMap>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<&Camera, With<WindowCamera>>,
    (
        frame,
        time,
        run,
    ): (Option<Res<FrameSize>>, Res<Time>, Option<Res<console::RunFolder>>),
    (
        mut requests,
        mut now,
        mut added,
        mut facts,
        mut appended,
    ): (
        ResMut<UiRequests>,
        ResMut<Now>,
        ResMut<Added>,
        ResMut<DumpFacts>,
        ResMut<console::Appended>,
    ),
) {
    todo!()
}
/// The camera that draws the screens into their image.
#[derive(Component)]
struct ScreensCamera;
/// The camera that shows the image in the window.
#[derive(Component)]
struct WindowCamera;
/// The quad that shows the image.
#[derive(Component)]
struct ImageQuad;
/// The GPU side: the image the screens are drawn into, their cameras, and
/// the runs of quads drawn.
#[derive(Resource, Default)]
struct Painting {
    drawn: Drawn,
    /// Frames left to draw the screens' image after a change. It keeps what
    /// it shows the rest of the time.
    fresh: u8,
    /// The `assets_replaced` the textures made so far belong to.
    assets: u32,
    made: Option<Made>,
    /// The device's frame, the bar and the notice, drawn in the window over
    /// the image's quad.
    chrome: Drawn,
    chrome_assets: u32,
    /// The still of the world behind the screens, when the backdrop is a
    /// frame of play and it is made.
    still: collab::Shown,
}
struct Made {
    image: Handle<Image>,
    screens: Entity,
    window: Entity,
    quad: Entity,
}
/// The image the screens are drawn into: a device's pixels, kept as drawn.
fn target(pixels: (u32, u32)) -> Image {
    todo!()
}
fn fixed(width: f32, height: f32) -> Projection {
    todo!()
}
/// The 3D views the story's controls ask for (`gui_scene::want_staged`),
/// drawn at the virtual screen's pixel size.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn views(
    mut commands: Commands,
    cat: Res<Catalogue>,
    mut scenes: ResMut<crate::gui_scene::GuiScenes>,
    mut cameras: Query<&mut Camera, Without<crate::ui_composite::UiComposite>>,
    mut visibilities: Query<&mut Visibility>,
    mut assets: crate::scene::ModelAssets,
    mut replaced: Local<u32>,
    (
        mut drawn,
        compiled,
        warmup,
        states,
    ): (
        Local<Option<crate::lifecycle_view::PictureWait>>,
        Option<Res<crate::warmup::Compiled>>,
        Option<Res<crate::warmup::Warmup>>,
        Option<ResMut<console::States>>,
    ),
) {
    todo!()
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn paint(
    mut commands: Commands,
    cat: Res<Catalogue>,
    mut painting: ResMut<Painting>,
    (
        mut meshes,
        mut materials,
        mut images,
    ): (ResMut<Assets<Mesh>>, ResMut<Assets<UiMaterial>>, ResMut<Assets<Image>>),
    main: Query<Option<&RenderTarget>, (With<Camera2d>, Without<OverlayCamera>)>,
    mut projections: Query<&mut Projection>,
    mut cameras: Query<&mut Camera, With<ScreensCamera>>,
    mut places: Query<&mut Transform>,
    mut visibility: Query<&mut Visibility>,
    mut scenes: ResMut<crate::gui_scene::GuiScenes>,
    captures: Option<ResMut<console::Captures>>,
) {
    todo!()
}
