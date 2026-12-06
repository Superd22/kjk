//! The main character's portrait, rendered from their custom head (Superd22/kjk issue 53).
//!
//! A seat with a head record has a portrait picture of its own (`ui::pictures::portrait`), which the screens draw wherever they draw
//! the seat's portrait (`ui::assets::GuiAssets::seat_portrait`). The picture is a 512 by 512 PNG in the head's bake folder, named for
//! the portrait's settings (`head_live::portrait::Portrait::file_name`). When the file is there, it is read on the task pool. When it
//! is missing, it is rendered once the bake is whole in the cache. The body wearing the head, in the record's pose and with its face
//! held, is drawn offscreen by a camera of its own (`gui_scene::portrait_figure`), framed on the posed head as KOTOR frames its own
//! portraits. Its picture is taken once every pipeline it needs is compiled, then written and made ready for the screens on the task
//! pool. Until the picture is ready, its slot shows a dark outline of a head and shoulders that fills in slowly (`outline`).
//!
//! A seat's record comes from the session's head records (`head_record::Heads`). Before play, the main character's comes from the
//! designer's Accept (`ui::intent::Intent::HeadMade`), which also bakes the head into the cache (`Heads::bake_accepted`), so that the
//! first play finds both. A new record, or new portrait settings, start the seat's picture again.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use asset_odyssey::anim::AnimationIr;
use asset_odyssey::model::ModelIr;
use bevy::camera::{ClearColorConfig, PerspectiveProjection, Projection};
use bevy::prelude::*;
use bevy::render::render_resource::TextureUsages;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use head_live::bake::Bake;
use head_live::portrait::{Face, Portrait, SIZE};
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
const OUTLINE_RATE: f32 = 12.0;
/// How long the outline takes to fill, in seconds.
const OUTLINE_FILL: f32 = 3.0;
/// How often a seat waiting for its bake looks for it, in seconds.
const LOOK_EVERY: f32 = 0.25;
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
    for name in EMOTION_MODELS {
        let Some(model) = crate::viewer::model(resolver, name)? else {
            continue;
        };
        if let Some(found) = model.animations.iter().find(|clip| clip.name == EMOTIONS) {
            return Ok(Some(Arc::new(found.clone())));
        }
    }
    Ok(None)
}

/// A clip looked for by name, when it is found.
type Found = Result<Option<Arc<AnimationIr>>, String>;

/// `clip` held still at `time` seconds: each track keeps its value at that time, between its keys, for as long as it loops.
pub(crate) fn held_at(clip: &AnimationIr, time: f32) -> AnimationIr {
    fn at<T: Copy>(keys: &[(f32, T)], time: f32, mix: impl Fn(T, T, f32) -> T) -> Vec<(f32, T)> {
        let value = match keys.iter().position(|(t, _)| *t > time) {
            None => keys.last().map(|(_, v)| *v),
            Some(0) => keys.first().map(|(_, v)| *v),
            Some(after) => {
                let ((t0, a), (t1, b)) = (keys[after - 1], keys[after]);
                Some(mix(a, b, ((time - t0) / (t1 - t0).max(1e-6)).clamp(0.0, 1.0)))
            }
        };
        value.map_or(Vec::new(), |value| vec![(0.0, value), (1.0, value)])
    }
    let mut out = clip.clone();
    for track in &mut out.tracks {
        track.positions = at(&track.positions, time, |a, b, s| Vec3::from(a).lerp(Vec3::from(b), s).to_array());
        track.orientations = at(&track.orientations, time, |a, b, s| {
            Quat::from_array(a).slerp(Quat::from_array(b), s).to_array()
        });
    }
    out.length = 1.0;
    out.events.clear();
    out
}

/// The clips the portrait holds: the body's pose, and the head's face, which our head's lids follow (`our_head::closing_lids`).
/// A pose the body lacks falls back to standing, and an expression the head lacks to the pose's face, each with a warning.
pub(crate) fn clips(
    (resolver, game): (&Resolver, Game),
    (body, head): (&ModelIr, &ModelIr),
    portrait: &Portrait,
) -> Result<(Option<AnimationIr>, Option<AnimationIr>), String> {
    let mut cache = BTreeMap::new();
    let mut clip = |model: &ModelIr, name: &str| -> Found {
        crate::viewer::clip(&mut cache, resolver, game, model, name)
    };
    let pose = portrait.pose;
    let (mut posed, mut at) = (clip(body, pose.clip)?, pose.at);
    if posed.is_none() {
        warn!(target: "heads", clip = pose.clip, "the body has no clip for the portrait's pose: it stands");
        (posed, at) = (clip(body, "pause1")?, 0.0);
    }
    let body_clip = posed.map(|posed| held_at(&posed, at * posed.length));
    let posed_face = |clip: &mut dyn FnMut(&ModelIr, &str) -> Found| {
        Ok::<_, String>(clip(head, pose.clip)?.map(|found| (found.length * at, found)))
    };
    let expression = portrait.expression;
    let face = match expression.face {
        Face::Pose => posed_face(&mut clip)?,
        Face::Talk(name) => match clip(head, name)? {
            Some(found) => Some((found.length * expression.at, found)),
            None => {
                warn!(target: "heads", clip = name, "the head has no clip for the portrait's expression: the pose sets its face");
                posed_face(&mut clip)?
            }
        },
        Face::Emotion(key) => match emotions(resolver, game, head)? {
            Some(found) => Some((f32::from(key) / 30.0, found)),
            None => {
                warn!(target: "heads", key, "no emotions clip for the portrait's expression: the pose sets its face");
                posed_face(&mut clip)?
            }
        },
    };
    let head_clip = face.map(|(time, found)| held_at(&crate::our_head::closing_lids(&found, head), time));
    Ok((body_clip, head_clip))
}

/// A picture taken: the number of the picture it is for, and its image.
type Captured = (u64, Image);

/// The seats' portraits, by seat.
#[derive(Resource)]
pub struct SeatPortraits {
    seats: BTreeMap<u8, Picture>,
    /// The records known before the session holds them, by seat: the head the designer accepted for the main character, and the
    /// co-op lobby's (`show`).
    before_play: BTreeMap<u8, Record>,
    /// The number the next picture takes, so that a capture of a picture started again is known as stale.
    next: u64,
    captured: (Sender<Captured>, Mutex<Receiver<Captured>>),
}

impl Default for SeatPortraits {
    fn default() -> SeatPortraits {
        let (send, receive) = channel();
        SeatPortraits { seats: BTreeMap::new(), before_play: BTreeMap::new(), next: 0, captured: (send, Mutex::new(receive)) }
    }
}

impl SeatPortraits {
    /// Seat `seat`'s portrait shows `record`'s head until the session holds a record for the seat: the co-op lobby shows the
    /// portrait of the save it is about to play. The lobby's view then names it (`lobby_host::pictured_hero`).
    pub(crate) fn show(&mut self, seat: u8, record: Record) {
        self.before_play.insert(seat, record);
    }
}

/// A seat's portrait: the record it shows, its file, and where it is.
struct Picture {
    record: Record,
    file: Option<PathBuf>,
    number: u64,
    step: Step,
    /// When the outline was last drawn, in seconds since the picture began, and when it began.
    drawn: Option<f32>,
    began: f32,
}

enum Step {
    /// Neither the picture nor the bake is in the cache yet. Looked for again at the time given.
    Waiting(f32),
    Reading(Task<Result<Image, String>>),
    Loading(Task<Result<Figure, String>>),
    /// Drawn offscreen: its camera and root, its target, the skin's box, and the render frame it was spawned at, then framed at.
    Drawn { view: (Entity, Entity), target: Handle<Image>, skin: (Vec3, Vec3), spawned: u64, framed: Option<u64> },
    Capturing { view: (Entity, Entity) },
    Saving(Task<Result<Image, String>>),
    Shown,
    /// The bake or the render failed: the outline stays.
    Failed,
}

impl Picture {
    fn new(record: Record, number: u64, now: f32) -> Picture {
        let file = cache_folder().map(|cache| cached_at(&cache, &record).join(Portrait::file_name(&record)));
        Picture { record, file, number, step: Step::Waiting(now), drawn: None, began: now }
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

/// Each seat's picture follows its record, and the screens are told which seats have one.
fn follow(
    mut commands: Commands,
    heads: Res<Heads>,
    time: Res<Time>,
    mut portraits: ResMut<SeatPortraits>,
    mut ui: ResMut<crate::ui_view::Ui>,
) {
    let mut records: BTreeMap<u8, Record> = heads.records.iter().map(|(seat, record)| (seat.0, record.clone())).collect();
    for (seat, record) in &portraits.before_play {
        records.entry(*seat).or_insert_with(|| record.clone());
    }
    let now = time.elapsed_secs();
    let portraits = &mut *portraits;
    portraits.seats.retain(|seat, picture| {
        let kept = records.get(seat).is_some_and(|record| *record == picture.record);
        if !kept {
            put_away(&mut commands, &picture.step);
        }
        kept
    });
    for (seat, record) in records {
        if !portraits.seats.contains_key(&seat) {
            info!(target: "heads", seat, file = Portrait::file_name(&record), "the portrait follows a head record");
            portraits.seats.insert(seat, Picture::new(record, portraits.next, now));
            portraits.next += 1;
        }
    }
    if let Some(assets) = ui.assets.as_mut() {
        assets.set_pictured(portraits.seats.keys().copied().collect());
    }
}

fn put_away(commands: &mut Commands, step: &Step) {
    if let Step::Drawn { view: (camera, root), .. } | Step::Capturing { view: (camera, root) } = step {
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
    ui: Res<crate::ui_view::Ui>,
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
    let captured: Vec<Captured> = portraits.captured.1.lock().map_or_else(|_| Vec::new(), |r| r.try_iter().collect());
    let rendering = portraits.seats.values().any(|picture| {
        matches!(picture.step, Step::Loading(_) | Step::Drawn { .. } | Step::Capturing { .. })
    });
    let mut free = !rendering;
    let game = ui.assets.as_ref().map(|assets| (assets.resolver().clone(), assets.game));
    for (&seat, picture) in &mut portraits.seats {
        // A seat's bake is ready when the head cache says so (`Heads::baked`). Until the cache has answered for the seat, and for the
        // designer's head, which is no seat's until play, the bake is ready once it is whole (`Bake::record_in`).
        let answered = cache.records.get(&sim::Seat(seat)) == Some(&picture.record)
            && cache.outcomes.contains_key(&sim::Seat(seat));
        let id = ui::pictures::id_of(&ui::pictures::portrait(seat)).expect("a portrait's name names a picture");
        let Some(file) = picture.file.clone() else {
            picture.step = Step::Failed;
            continue;
        };
        let folder = file.parent().map_or_else(PathBuf::new, PathBuf::from);
        match &mut picture.step {
            Step::Waiting(_) if held() => {}
            Step::Waiting(at) if now >= *at => {
                if file.exists() {
                    let file = file.clone();
                    picture.step = Step::Reading(AsyncComputeTaskPool::get().spawn(async move { read(&file) }));
                } else if free
                    && (if answered { cache.baked(sim::Seat(seat)).is_some() } else { Bake::record_in(&folder).is_ok() })
                    && let Some((resolver, game)) = game.clone()
                {
                    free = false;
                    info!(target: "heads", seat, "the portrait is rendered");
                    picture.step = Step::Loading(crate::gui_scene::portrait_figure(resolver, game, picture.record.clone(), folder));
                } else {
                    *at = now + LOOK_EVERY;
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
                            let mut target = Image::new_target_texture(SIZE, SIZE, bevy::render::render_resource::TextureFormat::Rgba8Unorm, None);
                            target.texture_descriptor.usage |= TextureUsages::COPY_SRC;
                            let target = assets.split().0.add(target);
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
                    let send = portraits.captured.0.clone();
                    let number = picture.number;
                    commands.spawn(Screenshot::image(target.clone())).observe(move |captured: On<ScreenshotCaptured>| {
                        let _ = send.send((number, captured.image.clone()));
                    });
                    picture.step = Step::Capturing { view: (*camera, *root) };
                }
            }
            Step::Capturing { view } => {
                if let Some((_, image)) = captured.iter().find(|(number, _)| *number == picture.number) {
                    let (camera, root) = *view;
                    commands.entity(camera).despawn();
                    commands.entity(root).despawn();
                    let (image, file) = (image.clone(), file.clone());
                    picture.step = Step::Saving(AsyncComputeTaskPool::get().spawn(async move { save(image, &file) }));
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
        if !matches!(picture.step, Step::Shown) && picture.drawn.is_none_or(|at| now - at >= 1.0 / OUTLINE_RATE) {
            picture.drawn = Some(now);
            let rgba = outline(now - picture.began);
            scenes.set_picture(id, crate::ui_view::screen_image(OUTLINE, OUTLINE, &rgba), assets.split().0);
        }
    }
}

/// For a test, `KJK_PORTRAIT_HOLD=1` keeps every portrait on its outline, so that a picture can show it.
fn held() -> bool {
    std::env::var("KJK_PORTRAIT_HOLD").is_ok_and(|v| v == "1")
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
fn save(captured: Image, file: &std::path::Path) -> Result<Image, String> {
    let started = Instant::now();
    let (width, height) = (captured.width(), captured.height());
    let bytes = captured.data.ok_or("the captured portrait has no pixels")?;
    let mut rgba = image::RgbaImage::from_raw(width, height, bytes)
        .ok_or(format!("the captured portrait is not {width} by {height} pixels"))?;
    rgba.pixels_mut().for_each(|pixel| pixel.0[3] = 255);
    let fresh = file.with_extension("png.new");
    rgba.save_with_format(&fresh, image::ImageFormat::Png).map_err(|e| format!("{}: {e}", fresh.display()))?;
    std::fs::rename(&fresh, file).map_err(|e| format!("{}: {e}", file.display()))?;
    debug!(target: "heads", ms = started.elapsed().as_secs_f64() * 1000.0, "the portrait written");
    Ok(crate::ui_view::screen_image(rgba.width(), rgba.height(), rgba.as_raw()))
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
    use asset_odyssey::anim::NodeTrack;

    #[test]
    fn a_held_clip_keeps_its_value_between_keys() {
        let clip = AnimationIr {
            name: "talk".into(),
            length: 1.0,
            transition: 0.0,
            root: None,
            tracks: vec![NodeTrack {
                node: "jaw".into(),
                positions: vec![(0.0, [0.0; 3]), (1.0, [2.0, 0.0, 0.0])],
                orientations: vec![(0.0, [0.0, 0.0, 0.0, 1.0])],
            }],
            settings: Vec::new(),
            events: vec![(0.5, "snd".into())],
        };
        let held = held_at(&clip, 0.25);
        assert_eq!(held.tracks[0].positions, vec![(0.0, [0.5, 0.0, 0.0]), (1.0, [0.5, 0.0, 0.0])]);
        assert_eq!(held.tracks[0].orientations.len(), 2);
        assert!(held.events.is_empty());
    }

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
