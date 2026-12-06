//! The main character's portrait, rendered from their custom head (Superd22/kjk issue 53).
//!
//! A seat with a head record has a portrait picture of its own (`ui::pictures::portrait`), which the screens draw wherever they draw
//! the seat's portrait (`ui::assets::GuiAssets::seat_portrait`). The picture is a 512 by 512 PNG in the head's bake folder, named for
//! the portrait's settings (`head_live::portrait::Portrait::file_name`). When the file is there, it is read on the task pool. When it
//! is missing, it is rendered once the head cache has the bake. The body wearing the head, posed as the designer's preview poses it,
//! is drawn offscreen by a camera of its own (`gui_scene::portrait_figure`), framed on the posed head as KOTOR frames its own
//! portraits. Its picture is taken once every pipeline it needs is compiled, then written and made ready for the screens on the task
//! pool. Until the picture is ready, its slot shows a dark outline of a head and shoulders that fills in slowly (`outline`).
//!
//! A seat's record comes from the session's head records (`head_record::Heads`). Before play, the main character's comes from the
//! designer's Accept (`ui::intent::Intent::HeadMade`), which also bakes the head into the cache (`Heads::bake_accepted`), so that the
//! first play finds both. A new record, or new portrait settings, start the seat's picture again.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use asset_odyssey::anim::AnimationIr;
use asset_odyssey::model::ModelIr;
use bevy::camera::{ClearColorConfig, PerspectiveProjection, Projection};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use head_live::bake::Bake;
use head_live::portrait::SIZE;
use head_live::record::Record;
use vfs::Game;
use vfs::resolver::Resolver;

use crate::gui_scene::{Figure, GuiScenes, State};
use crate::head_record::{Heads, cache_folder, cached_at};
use crate::scene::ModelAssets;
use crate::warmup::Compiled;

/// KOTOR 2's unused clip of 16 facial expressions, one key every 1/30 s.
const EMOTIONS: &str = "emotions";
/// The supermodels of KOTOR 2 that hold `EMOTIONS`.
const EMOTION_MODELS: [&str; 2] = ["s_male02", "s_female03"];
/// The render layer the portrait's figure is drawn on, below the main menus' (`gui_scene`).
const LAYER: usize = 13;
/// The outline's width and height in pixels, and how often it is drawn again, a second.
const OUTLINE: u32 = 128;
const OUTLINE_RATE: f32 = 4.0;
/// How long the outline takes to fill, in seconds.
const OUTLINE_FILL: f32 = 3.0;
/// How often a seat waiting for its bake looks for it, in seconds.
const LOOK_EVERY: f32 = 0.25;
/// How long a seat waits for its bake before its portrait falls back to its KOTOR one, in seconds.
const BAKE_PATIENCE: f32 = 120.0;
/// The portrait's background, as the picture stores it.
const BACKGROUND: [f32; 3] = [0.075, 0.08, 0.09];
/// How tall the picture is, as a share of the head's skin from the crown to the bottom of the neck, and how far below the
/// picture's top edge the crown sits, as a share of the picture's height. KOTOR's portraits fill the picture with the face, the crown
/// near the top and the shoulders' tops at the bottom.
const FRAME_TALL: f32 = 1.02;
const CROWN_BELOW_TOP: f32 = 0.05;
/// How far the camera stands from the head, in metres. KOTOR's portraits are seen through a long lens.
const DISTANCE: f32 = 1.6;

/// KOTOR 2's resolver, when KOTOR 2 is installed: KOTOR 1 takes its `emotions` clip.
fn kotor2() -> Option<&'static Resolver> {
    static KOTOR2: OnceLock<Option<Resolver>> = OnceLock::new();
    KOTOR2
        .get_or_init(|| {
            let install = crate::installs::open(&crate::discover(), Game::Kotor2)
                .inspect_err(|why| warn!(target: "heads", %why, "KOTOR 2 is not installed: KOTOR 1's portraits have no expressions"))
                .ok()?;
            install.base().ok().cloned()
        })
        .as_ref()
}

/// KOTOR 2's `emotions` clip, as it plays on `head`, a head model of `game`: 16 facial expressions that KOTOR 2 ships and never plays,
/// key N at N/30 s. KOTOR 1 has no such clip, so a KOTOR 1 head takes KOTOR 2's from KOTOR 2's install, as the clip keys the face
/// bones by the names both games' heads share. None when KOTOR 2 is not installed. The designer's preview and the portrait's render
/// both take the clip here.
pub(crate) fn emotions(resolver: &Resolver, game: Game, head: &ModelIr) -> Found {
    let resolver = match game {
        Game::Kotor2 => resolver,
        _ => match kotor2() {
            Some(kotor2) => kotor2,
            None => return Ok(None),
        },
    };
    let mut cache = BTreeMap::new();
    if let Some(found) = crate::viewer::clip(&mut cache, resolver, Game::Kotor2, head, EMOTIONS)? {
        return Ok(Some(found));
    }
    static SUPERMODELS: OnceLock<Option<Arc<AnimationIr>>> = OnceLock::new();
    if let Some(found) = SUPERMODELS.get() {
        return Ok(found.clone());
    }
    let mut found = None;
    for name in EMOTION_MODELS {
        if let Some(clip) = crate::viewer::model(resolver, name)?
            .and_then(|model| model.animations.into_iter().find(|clip| clip.name == EMOTIONS))
        {
            found = Some(Arc::new(clip));
            break;
        }
    }
    Ok(SUPERMODELS.get_or_init(|| found).clone())
}

/// A clip looked for by name, when it is found.
type Found = Result<Option<Arc<AnimationIr>>, String>;

/// The seats' portraits, by seat.
#[derive(Resource, Default)]
pub struct SeatPortraits {
    seats: BTreeMap<u8, Picture>,
    /// The records known before the session holds them, by seat: the head the designer accepted for the main character.
    before_play: BTreeMap<u8, Record>,
    /// The session's head records as they were when the pictures last followed them (`follow`), and whether the records known
    /// before the session changed since.
    followed: BTreeMap<sim::Seat, Record>,
    before_play_changed: bool,
    /// Whether the seats with a picture changed since the screens were last told (`step`).
    pictured_changed: bool,
}

impl SeatPortraits {
    /// Seat `seat`'s portrait shows `record`'s head until the session holds a record for the seat.
    fn show(&mut self, seat: u8, record: Record) {
        self.before_play.insert(seat, record);
        self.before_play_changed = true;
    }

    /// A session starts: the designer's head left behind is no seat's portrait any more. The session's head records give the seats
    /// theirs, the main character's among them when the game was made with that head.
    pub(crate) fn forget_before_play(&mut self) {
        if !self.before_play.is_empty() {
            self.before_play.clear();
            self.before_play_changed = true;
        }
    }
}

/// A seat's portrait: the record it shows, its file, and where it is.
struct Picture {
    record: Record,
    file: Option<PathBuf>,
    step: Step,
    /// When the outline was last drawn, in seconds since the picture began, and when it began.
    drawn: Option<f32>,
    began: f32,
}

enum Step {
    /// Neither the picture nor the bake is in the cache yet. Looked for again at the time given.
    Waiting(f32),
    /// Looking on the task pool for the picture's file and the bake (`Look`).
    Looking(Task<Look>),
    Reading(Task<Result<Image, String>>),
    Loading(Task<Result<Figure, String>>),
    /// Drawn offscreen: its camera and root, its target, the skin's box, and the render frame it was spawned at, then framed at.
    Drawn { view: (Entity, Entity), target: Handle<Image>, skin: (Vec3, Vec3), spawned: u64, framed: Option<u64> },
    Capturing { view: (Entity, Entity), copied: crate::gui_scene::Copied },
    Saving(Task<Result<Image, String>>),
    Shown,
    /// The bake or the render failed: the outline stays.
    Failed,
}

/// What a seat's folder holds: the picture's file, and a whole bake.
struct Look {
    picture: bool,
    bake: bool,
}

impl Picture {
    fn new(record: Record, now: f32) -> Picture {
        let file = cache_folder().map(|cache| cached_at(&cache, &record).join(head_live::portrait::file_name(&record)));
        Picture { record, file, step: Step::Waiting(now), drawn: None, began: now }
    }
}

/// The designer's accepted head: baked into the cache, and the main character's portrait until the session holds a record.
fn accepted(mut intents: ResMut<crate::ui_view::UiIntents>, heads: Res<Heads>, mut portraits: ResMut<SeatPortraits>) {
    intents.0.retain(|intent| {
        let ui::intent::Intent::HeadMade(record) = intent else {
            return true;
        };
        heads.bake_accepted(record.clone());
        portraits.show(0, record.clone());
        false
    });
}

/// Each seat's picture follows its record, when the records change.
fn follow(
    mut commands: Commands,
    heads: Res<Heads>,
    time: Res<Time>,
    mut portraits: ResMut<SeatPortraits>,
) {
    if !portraits.before_play_changed && portraits.followed == heads.records {
        return;
    }
    let portraits = &mut *portraits;
    portraits.before_play_changed = false;
    portraits.followed = heads.records.clone();
    portraits.pictured_changed = true;
    let mut records: BTreeMap<u8, Record> = heads.records.iter().map(|(seat, record)| (seat.0, record.clone())).collect();
    for (seat, record) in &portraits.before_play {
        records.entry(*seat).or_insert_with(|| record.clone());
    }
    let now = time.elapsed_secs();
    portraits.seats.retain(|seat, picture| {
        let kept = records.get(seat).is_some_and(|record| *record == picture.record);
        if !kept {
            put_away(&mut commands, &picture.step);
        }
        kept
    });
    for (seat, record) in records {
        if let std::collections::btree_map::Entry::Vacant(free) = portraits.seats.entry(seat) {
            info!(target: "heads", seat, file = head_live::portrait::file_name(&record), "the portrait follows a head record");
            free.insert(Picture::new(record, now));
        }
    }
}

fn put_away(commands: &mut Commands, step: &Step) {
    if let Step::Drawn { view: (camera, root), .. } | Step::Capturing { view: (camera, root), .. } = step {
        commands.entity(*camera).despawn();
        commands.entity(*root).despawn();
    }
}

/// Each seat's picture a step further: read, rendered, captured or saved. One picture is rendered at a time.
#[allow(clippy::too_many_arguments)]
fn step(
    mut commands: Commands,
    time: Res<Time>,
    cache: Res<Heads>,
    mut portraits: ResMut<SeatPortraits>,
    mut scenes: ResMut<GuiScenes>,
    mut ui: ResMut<crate::ui_view::Ui>,
    mut assets: ModelAssets,
    compiled: Option<Res<Compiled>>,
    heads: Query<(Entity, &GlobalTransform), With<crate::our_head::OurHeadModel>>,
    parents: Query<&ChildOf>,
    mut cameras: Query<(&mut Transform, &mut Projection, &mut Camera)>,
) {
    let now = time.elapsed_secs();
    let frames = compiled.as_deref().map_or(0, Compiled::frames);
    let quiet = compiled.as_deref().is_none_or(Compiled::quiet_now);
    let portraits = &mut *portraits;
    let rendering = portraits.seats.values().any(|picture| {
        matches!(picture.step, Step::Loading(_) | Step::Drawn { .. } | Step::Capturing { .. })
    });
    let mut free = !rendering;
    let game = ui.assets.as_ref().map(|assets| (assets.resolver().clone(), assets.game));
    for (&seat, picture) in &mut portraits.seats {
        // A seat's bake is ready when the head cache says so (`Heads::baked`). The designer's head is no seat's until play, and its
        // bake is ready once it is whole (`Look::bake`).
        let seated = cache.records.get(&sim::Seat(seat)) == Some(&picture.record);
        let failed = seated && matches!(cache.outcomes.get(&sim::Seat(seat)), Some(crate::head_record::Outcome::Failed(_)));
        if failed || (matches!(picture.step, Step::Waiting(_) | Step::Looking(_)) && now - picture.began > BAKE_PATIENCE) {
            if !matches!(picture.step, Step::Failed) {
                warn!(target: "heads", seat, failed, "the head is not baked: the seat shows its KOTOR portrait");
                put_away(&mut commands, &picture.step);
                picture.step = Step::Failed;
                portraits.pictured_changed = true;
            }
            continue;
        }
        let id = ui::pictures::id_of(&ui::pictures::portrait(seat)).expect("a portrait's name names a picture");
        let Some(file) = picture.file.clone() else {
            picture.step = Step::Failed;
            continue;
        };
        let folder = file.parent().map_or_else(PathBuf::new, PathBuf::from);
        match &mut picture.step {
            Step::Waiting(_) if held() => {}
            Step::Waiting(at) if now >= *at => {
                let (file, folder) = (file.clone(), folder.clone());
                picture.step = Step::Looking(AsyncComputeTaskPool::get().spawn(async move {
                    Look { picture: file.exists(), bake: Bake::record_in(&folder).is_ok() }
                }));
            }
            Step::Looking(task) => {
                if let Some(look) = block_on(poll_once(task)) {
                    let baked = if seated { cache.baked(sim::Seat(seat)).is_some() } else { look.bake };
                    picture.step = if look.picture {
                        let file = file.clone();
                        Step::Reading(AsyncComputeTaskPool::get().spawn(async move { read(&file) }))
                    } else if free
                        && baked
                        && let Some((resolver, game)) = game.clone()
                    {
                        free = false;
                        info!(target: "heads", seat, "the portrait is rendered");
                        Step::Loading(crate::gui_scene::portrait_figure(resolver, game, picture.record.clone(), folder))
                    } else {
                        Step::Waiting(now + LOOK_EVERY)
                    };
                }
            }
            Step::Reading(task) => {
                if let Some(read) = block_on(poll_once(task)) {
                    picture.step = match read {
                        Ok(image) => {
                            scenes.set_picture(id, image, assets.split().0);
                            Step::Shown
                        }
                        Err(why) => {
                            warn!(target: "heads", seat, %why, "the portrait does not read: it is rendered again");
                            let _ = std::fs::remove_file(&file);
                            Step::Waiting(now)
                        }
                    };
                }
            }
            Step::Loading(task) => {
                if let Some(read) = block_on(poll_once(task)) {
                    picture.step = match read {
                        Ok((ready, skin)) => {
                            let started = Instant::now();
                            let target = assets.split().0.add(crate::gui_scene::target(SIZE, SIZE));
                            let State::Shown { camera, root, .. } =
                                crate::gui_scene::spawn(&mut commands, &target, LAYER, ready, &mut assets, true)
                            else {
                                unreachable!("a spawned view is shown")
                            };
                            info!(target: "heads", seat, ms = started.elapsed().as_secs_f64() * 1000.0, "the portrait's figure spawned on the main thread");
                            Step::Drawn { view: (camera, root), target, skin, spawned: frames, framed: None }
                        }
                        Err(why) => {
                            warn!(target: "heads", seat, %why, "the portrait is not rendered");
                            Step::Failed
                        }
                    };
                }
            }
            Step::Drawn { view: (camera, root), target, skin, spawned, framed } => {
                // Framed again each frame until the picture is taken, as the pose reaches the head's place a frame or two late.
                let head = heads
                    .iter()
                    .find(|(entity, _)| parents.iter_ancestors(*entity).any(|above| above == *root));
                if frames > *spawned
                    && let (Some((_, head)), Ok((mut eye, mut lens, mut view))) = (head, cameras.get_mut(*camera))
                {
                    frame(head, *skin, (&mut eye, &mut lens));
                    if framed.is_none() {
                        view.clear_color = ClearColorConfig::Custom(Color::LinearRgba(LinearRgba::rgb(BACKGROUND[0], BACKGROUND[1], BACKGROUND[2])));
                        *framed = Some(frames);
                    }
                }
                if let Some(at) = framed
                    && frames >= *at + 3
                    && quiet
                {
                    let copied = crate::gui_scene::read_back(&mut commands, target, (SIZE, SIZE));
                    picture.step = Step::Capturing { view: (*camera, *root), copied };
                }
            }
            Step::Capturing { view: (camera, root), copied } => {
                if let Some(copied) = crate::gui_scene::copied_pixels(copied) {
                    commands.entity(*camera).despawn();
                    commands.entity(*root).despawn();
                    picture.step = match copied {
                        Ok(pixels) => {
                            let file = file.clone();
                            Step::Saving(AsyncComputeTaskPool::get().spawn(async move { save(pixels, &file) }))
                        }
                        Err(why) => {
                            warn!(target: "heads", seat, %why, "the portrait is not taken");
                            Step::Failed
                        }
                    };
                }
            }
            Step::Saving(task) => {
                if let Some(saved) = block_on(poll_once(task)) {
                    picture.step = match saved {
                        Ok(image) => {
                            info!(target: "heads", seat, ms = (now - picture.began) * 1000.0, file = %file.display(), "the portrait is rendered and kept");
                            scenes.set_picture(id, image, assets.split().0);
                            Step::Shown
                        }
                        Err(why) => {
                            warn!(target: "heads", seat, %why, "the portrait is not kept");
                            Step::Failed
                        }
                    };
                }
            }
            _ => {}
        }
        if !matches!(picture.step, Step::Shown | Step::Failed) && picture.drawn.is_none_or(|at| now - at >= 1.0 / OUTLINE_RATE) {
            picture.drawn = Some(now);
            scenes.set_picture(id, outline_image(now - picture.began), assets.split().0);
        }
    }
    if std::mem::take(&mut portraits.pictured_changed)
        && let Some(assets) = ui.assets.as_mut()
    {
        let pictured = portraits.seats.iter().filter(|(_, picture)| !matches!(picture.step, Step::Failed));
        assets.set_pictured(pictured.map(|(seat, _)| *seat).collect());
    }
}

/// For a test, `KJK_PORTRAIT_HOLD=1` keeps every portrait on its outline, so that a picture can show it.
fn held() -> bool {
    static HELD: OnceLock<bool> = OnceLock::new();
    *HELD.get_or_init(|| std::env::var("KJK_PORTRAIT_HOLD").is_ok_and(|v| v == "1"))
}

/// The camera that sees the posed head of `head` (its model's root, in the world) as KOTOR's portraits do: from the stage's side, the
/// skin's box `skin` (in the head model's space) filling the picture from just under its top edge, through a long lens.
fn frame(head: &GlobalTransform, (min, max): (Vec3, Vec3), (eye, lens): (&mut Transform, &mut Projection)) {
    let middle = head.transform_point((min + max) / 2.0);
    let crown = head.transform_point(Vec3::new((min.x + max.x) / 2.0, (min.y + max.y) / 2.0, max.z));
    let tall = (max.z - min.z) * FRAME_TALL;
    let aim = Vec3::new(middle.x, middle.y, crown.z - tall * (0.5 - CROWN_BELOW_TOP));
    let back = Vec3::new(eye.back().x, eye.back().y, 0.0).normalize_or(Vec3::X);
    *eye = Transform::from_translation(aim + back * DISTANCE).looking_at(aim, Vec3::Z);
    *lens = Projection::Perspective(PerspectiveProjection {
        fov: 2.0 * (tall / 2.0 / DISTANCE).atan(),
        near: 0.05,
        far: 50.0,
        ..default()
    });
}

/// The portrait in `file`, as the screens draw it.
fn read(file: &std::path::Path) -> Result<Image, String> {
    let rgba = image::open(file).map_err(|e| format!("{}: {e}", file.display()))?.to_rgba8();
    Ok(crate::ui_view::screen_image(rgba.width(), rgba.height(), rgba.as_raw()))
}

/// The captured portrait written as `file`, whole: under another name first, then renamed into place. Its background is opaque, as
/// the figure's materials write their textures' masks into the alpha. The portrait as the screens draw it.
fn save((width, height, bytes): crate::gui_scene::Pixels, file: &std::path::Path) -> Result<Image, String> {
    let started = Instant::now();
    let mut rgba = image::RgbaImage::from_raw(width, height, bytes)
        .ok_or(format!("the captured portrait is not {width} by {height} pixels"))?;
    rgba.pixels_mut().for_each(|pixel| pixel.0[3] = 255);
    let fresh = file.with_extension("png.new");
    rgba.save_with_format(&fresh, image::ImageFormat::Png).map_err(|e| format!("{}: {e}", fresh.display()))?;
    std::fs::rename(&fresh, file).map_err(|e| format!("{}: {e}", file.display()))?;
    forget_older(file);
    debug!(target: "heads", ms = started.elapsed().as_secs_f64() * 1000.0, "the portrait written");
    Ok(crate::ui_view::screen_image(rgba.width(), rgba.height(), rgba.as_raw()))
}

/// The outline (`outline`) as the screens draw it, `seconds` after it began. It is drawn small and often, so it has no smaller
/// levels.
fn outline_image(seconds: f32) -> Image {
    let mut image = Image::new(
        bevy::render::render_resource::Extent3d { width: OUTLINE, height: OUTLINE, depth_or_array_layers: 1 },
        bevy::render::render_resource::TextureDimension::D2,
        outline(seconds),
        bevy::render::render_resource::TextureFormat::Rgba8Unorm,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = bevy::image::ImageSampler::linear();
    image
}

/// The pictures of the same head that older portrait settings left in its folder (`Portrait::file_name`), deleted, as `file`
/// takes their place.
fn forget_older(file: &std::path::Path) {
    let (Some(folder), Some(kept)) = (file.parent(), file.file_name()) else {
        return;
    };
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let named = name.to_string_lossy();
        if name != kept && named.starts_with("portrait-") && named.ends_with(".png") && std::fs::remove_file(entry.path()).is_ok() {
            debug!(target: "heads", file = %named, "an older portrait deleted");
        }
    }
}

/// The placeholder of a portrait not ready yet, `seconds` after it began: a dark outline of a head and shoulders on the portrait's
/// background, whose inside fills from the bottom up over `OUTLINE_FILL` seconds, again and again.
fn outline(seconds: f32) -> Vec<u8> {
    let side = OUTLINE as f32;
    let ellipse = |p: Vec2, centre: Vec2, radii: Vec2| ((p - centre) / radii).length() - 1.0;
    let rise = (seconds / OUTLINE_FILL).fract();
    let rise = rise * rise * (3.0 - 2.0 * rise);
    let level = side * (1.0 - rise);
    let background = BACKGROUND.map(|c| c * 255.0);
    let empty = [28.0, 31.0, 36.0];
    let full = [74.0, 80.0, 90.0];
    let line = [92.0, 99.0, 110.0];
    let mut rgba = Vec::with_capacity((OUTLINE * OUTLINE * 4) as usize);
    for y in 0..OUTLINE {
        for x in 0..OUTLINE {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / side;
            let head = ellipse(p, Vec2::new(0.5, 0.4), Vec2::new(0.2, 0.26)) * 0.2;
            let neck = ellipse(p, Vec2::new(0.5, 0.72), Vec2::new(0.1, 0.16)) * 0.1;
            let shoulders = ellipse(p, Vec2::new(0.5, 1.12), Vec2::new(0.46, 0.3)) * 0.3;
            let inside = head.min(neck).min(shoulders) * side;
            let edge = (1.6 - inside.abs()).clamp(0.0, 1.0);
            let body = (0.5 - inside).clamp(0.0, 1.0);
            let filled = ((y as f32 + 0.5) - level).clamp(0.0, 1.0);
            let mut colour = [0.0; 3];
            for c in 0..3 {
                let fill = empty[c] + (full[c] - empty[c]) * filled;
                let shape = background[c] + (fill - background[c]) * body;
                colour[c] = shape + (line[c] - shape) * edge;
            }
            rgba.extend(colour.map(|c| c.round() as u8));
            rgba.push(255);
        }
    }
    rgba
}

pub struct PortraitPlugin;

impl Plugin for PortraitPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SeatPortraits>().add_systems(
            Update,
            (accepted, follow, step).chain().after(crate::ui_view::Stepped),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_outline_fills_from_the_bottom() {
        let at = |rgba: &[u8], x: u32, y: u32| rgba[((y * OUTLINE + x) * 4) as usize];
        let early = outline(0.3);
        let late = outline(OUTLINE_FILL * 0.9);
        // The middle of the head is empty early and full late; a corner is the background both times.
        assert!(at(&late, 64, 50) > at(&early, 64, 50));
        assert_eq!(at(&early, 2, 2), at(&late, 2, 2));
    }
}
