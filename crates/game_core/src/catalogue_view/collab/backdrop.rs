//! The backdrop behind the screen, which a KOTOR panel's see-through parts
//! show. The third one is a still of the game world, made by a headless run
//! of kjk itself.
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};
use ui::catalogue::why;
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use ui::draw::{DrawList, Quad};
use ui::paint::{catalogue, opaque};
use crate::ui_material::{UiMaterial, UiParams};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Backdrop {
    /// Black, as the catalogue always drew it.
    #[default]
    Plain,
    /// Diagonal stripes of two greys.
    Stripes,
    /// A frame of the game world, without the HUD.
    Play,
}
impl Backdrop {
    /// Every backdrop in the order the key cycles them.
    pub const ALL: [Backdrop; 3] = [Backdrop::Plain, Backdrop::Stripes, Backdrop::Play];
    pub fn name(self) -> &'static str {
        todo!()
    }
    pub fn named(name: &str) -> Option<Backdrop> {
        todo!()
    }
    pub fn next(self) -> Backdrop {
        todo!()
    }
    /// What is drawn under the screens in a window of `window` logical
    /// pixels, if anything.
    pub fn list(self, window: (f32, f32)) -> Option<DrawList> {
        todo!()
    }
}
/// Stripes that run down to the right at 45 degrees, their width half their
/// spacing, 1/16 of the window's height apart.
fn stripes(window: (f32, f32)) -> DrawList {
    todo!()
}
/// The stage a still of `game` is made on when the story's capture names
/// none: a place in the first area of each game that has light and floor.
fn default_stage(game: vfs::Game) -> &'static str {
    todo!()
}
/// The stage a still behind a story is made on. The stage is the one
/// whose area the story's capture was taken in, read from the start of
/// the capture's name (`taris-arena`, `nar-shaddaa-target`), and the game's
/// default stage when the name is none of those.
pub fn stage_for(game: vfs::Game, capture: Option<&str>) -> &'static str {
    todo!()
}
/// A still as the screens' camera draws it: the picture's pixels, in the
/// device's size.
pub struct Picture {
    pub size: (u32, u32),
    pub rgba: Vec<u8>,
}
enum Job {
    Making(Mutex<mpsc::Receiver<Result<Picture, String>>>, Instant),
    Ready(Picture),
    Failed(String),
}
/// The stills of the game world, each made once and kept on disk. A still
/// is made by a thread that runs `kjk play` headless, so the catalogue
/// never waits for it. One `kjk play` runs at a time, and the one running
/// is stopped when the stills are dropped, with the ones still waiting.
#[derive(Default)]
pub struct Stills {
    jobs: HashMap<String, Job>,
    stopped: Arc<AtomicBool>,
}
/// The headless `kjk play` making a still now.
static RUNNING: Mutex<Option<std::process::Child>> = Mutex::new(None);
/// Held while a still is made, so that the threads run `kjk play` in turn.
static TURN: Mutex<()> = Mutex::new(());
impl Drop for Stills {
    fn drop(&mut self) {
        todo!()
    }
}
/// How far a still is.
pub enum State<'a> {
    Making,
    Ready,
    Failed(&'a str),
}
impl Stills {
    pub fn ready(&self, key: &str) -> Option<&Picture> {
        todo!()
    }
    /// The still of `stage` at `pixels`, started when it is not yet, and
    /// the state it is in. `key` names the still on disk and in memory.
    pub fn of(
        &mut self,
        stage: &str,
        pixels: (u32, u32),
        cache: &Path,
    ) -> (String, State<'_>) {
        todo!()
    }
}
/// The picture of `file`, made first by a run of this program when the file
/// is not there.
fn still_picture(
    stage: &str,
    pixels: (u32, u32),
    file: &Path,
    stopped: &AtomicBool,
) -> Result<Picture, String> {
    todo!()
}
/// A headless `kjk play` on `stage`, its HUD hidden, whose picture of the
/// world is moved to `file`. The run's own folder is made apart, named
/// after the still and this program, and taken away when the picture is
/// out of it. It is not started once the catalogue has closed.
fn render(
    stage: &str,
    pixels: (u32, u32),
    file: &Path,
    stopped: &AtomicBool,
) -> Result<(), String> {
    todo!()
}
/// The quad that shows a still under the screens, and the still it shows.
#[derive(Default)]
pub struct Shown {
    key: String,
    window: Vec2,
    entity: Option<Entity>,
}
/// `want`, the still behind the screens, shown by a quad of `window` logical
/// pixels at the back of the screens' layer, or no quad when there is none.
/// Whether the quad came or went or changed.
pub fn show(
    shown: &mut Shown,
    want: Option<(&str, &Picture)>,
    (window, layer): (Vec2, usize),
    (
        commands,
        meshes,
        materials,
        images,
    ): (&mut Commands, &mut Assets<Mesh>, &mut Assets<UiMaterial>, &mut Assets<Image>),
) -> bool {
    todo!()
}
