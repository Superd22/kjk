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
}
/// Stripes that run down to the right at 45 degrees, their width half their
/// spacing, 1/16 of the window's height apart.
fn stripes(window: (f32, f32)) -> DrawList {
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
