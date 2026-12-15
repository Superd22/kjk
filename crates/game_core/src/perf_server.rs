//! The perf server: one long-lived run that measures many variants of the
//! same scene (`KJK_PERF_SERVE=<folder>`).
//!
//! The run loads its area once. It then takes jobs from `<folder>/jobs`,
//! one `.json` file each, and writes each job's result to
//! `<folder>/results/<job>.json`. A job names camera views and variants.
//! A variant is a folder of shaders, a set of runtime settings, or both.
//! For every view the variants take turns in short blocks of frames, in
//! the order A B B A A B and so on, so a slow drift of the machine's speed
//! falls on both alike. After each switch the run waits until no pipeline is
//! compiling and then lets some frames pass before it records any.
//!
//! For each recorded frame the run keeps the wall time between frames, the
//! main schedules' CPU time, the render schedule's CPU time, and the GPU
//! time of every render and compute pass. The GPU times come from one
//! timestamp pair per pass, which the vendored wgpu-core gives every pass
//! that asks for none of its own (`wgpu_core::auto_times`). A pass's
//! "exclusive" time is the part of its start-to-end time that no pass
//! started earlier already covers. The exclusive times of a frame's passes
//! add up to the time the GPU was busy with the frame.
//!
//! While no job runs, the run draws about two frames a second, so it leaves
//! the GPU to others. `<folder>/status.json` says what it is doing.
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};
use bevy::prelude::*;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_resource::{
    Buffer, BufferDescriptor, BufferUsages, CachedPipelineState,
    CommandEncoderDescriptor, MapMode, PipelineCache, WgpuFeatures,
};
use bevy::render::renderer::{
    PendingCommandBuffers, RenderDevice, RenderGraph, RenderGraphSystems, RenderQueue,
};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::shader::Shader;
use perf_job::{Block, BlockResult, Clock, Job, JobResult, PassSums, Variant, plan};
use serde_json::json;
use ui::intent::Intent;
use crate::visual_settings::VisualSettings;
/// The folder the server serves, when `KJK_PERF_SERVE` names one.
pub(crate) fn folder() -> Option<PathBuf> {
    todo!()
}
/// Queries in the timer's query set (wgpu's most for one set).
const QUERIES: u32 = 4096;
/// The most passes one frame can time (`KJK_PERF_PASSES` overrides it).
/// Nar Shaddaa's Refugee Landing Pad (301nar) draws about 50. The rest of
/// the query set gives frames in flight a slot each (4096 / 2 / 96 = 21
/// slots).
const PASSES: u32 = 96;
/// Wall frames a second while idle.
const IDLE_SLEEP: Duration = Duration::from_millis(500);
/// Frames in a row with no pipeline compiling before a variant counts as ready.
const READY_FRAMES: u32 = 5;
/// The fewest frames after a switch before pipelines are checked.
const SWITCH_FRAMES: u32 = 10;
/// How long a switch may wait for its pipelines.
const PIPELINE_LIMIT: Duration = Duration::from_secs(300);
/// The fewest frames after start-up before the first job.
const WARM_FRAMES: u32 = 240;
pub(crate) struct PerfServerPlugin;
impl Plugin for PerfServerPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
    fn finish(&self, app: &mut App) {
        todo!()
    }
}
/// Readings the render world hands to the main world.
#[derive(Resource, Clone, Default)]
struct Shared(Arc<SharedInner>);
#[derive(Default)]
struct SharedInner {
    /// Pipelines waiting to compile, and those that failed, last frame.
    waiting: AtomicUsize,
    failed: AtomicUsize,
    /// GPU readings by tag.
    gpu: Mutex<HashMap<u64, Vec<GpuFrame>>>,
    /// Frames that were not timed, by tag and why.
    untimed: Mutex<HashMap<u64, BTreeMap<String, u32>>>,
    /// Frames whose raw timestamps are still to be written to the log
    /// (`KJK_PERF_DUMP`).
    dump: AtomicUsize,
    /// The last timestamp of the latest frame read back.
    frame_end: AtomicU64,
    /// Frames the render thread submitted, and those the GPU finished.
    submitted: AtomicU64,
    finished: AtomicU64,
    /// The render schedule's wall ms, and the render thread's CPU ms, by tag.
    render: Mutex<HashMap<u64, Vec<f32>>>,
    render_cpu: Mutex<HashMap<u64, Vec<f32>>>,
    /// Frames whose passes could not all be timed.
    missed: AtomicUsize,
    /// The timer's state ("on", or why not), and the backend and adapter.
    timer: Mutex<String>,
    adapter: Mutex<String>,
}
/// The block a frame belongs to (0: none), whether its passes are timed,
/// and whether it waits for the frames before it to finish on the GPU.
#[derive(Resource, Clone, Copy, Default, ExtractResource)]
#[extract_app(bevy::render::RenderApp)]
struct Tag {
    id: u64,
    timer: bool,
    serial: bool,
}
/// One frame's GPU time: the time the GPU was busy with its passes, from
/// its first pass's start to its last pass's end, and each pass's
/// exclusive and own time (ms) by label, with how many passes had it.
struct GpuFrame {
    busy: f64,
    span: f64,
    passes: Vec<(String, f64, f64, u32)>,
    /// Passes whose timestamps were not written this frame, by label.
    dropped: Vec<String>,
    /// The frame's last timestamp, where the next frame's time may start.
    end: u64,
}
const FREE: u8 = 0;
const RECORDED: u8 = 1;
const READING: u8 = 2;
#[derive(Resource)]
struct Timer {
    device: RenderDevice,
    set: wgpu::QuerySet,
    period_ns: f64,
    per_slot: u32,
    slots: Vec<Slot>,
    current: Option<usize>,
}
struct Slot {
    first: u32,
    resolved: Buffer,
    read: Buffer,
    state: Arc<AtomicU8>,
    passes: Vec<(String, u32)>,
    tag: u64,
    /// The timestamps this slot read last time: a timestamp that did not
    /// change was not written again.
    last: Arc<Mutex<Vec<u64>>>,
}
/// When this render frame's schedule started, and its tag.
#[derive(Resource, Default)]
struct RenderClock(Option<(Instant, Option<f64>, u64)>);
/// The main world's samples by tag: wall ms between frame starts and the
/// main schedules' ms.
#[derive(Resource, Default)]
struct MainSamples {
    started: Option<Instant>,
    /// The main thread's CPU ms when this frame started.
    cpu_started: Option<f64>,
    main_cpu: HashMap<u64, Vec<f32>>,
    /// The tag of the frame that started at `started`.
    tag: u64,
    wall: HashMap<u64, Vec<f32>>,
    main: HashMap<u64, Vec<f32>>,
}
/// Each graphics option, and the settings that override it from the
/// environment, its master switches included. A variant that changes an
/// option drops those settings, so the option takes effect even when the
/// area's start-up settings set them.
const OPTION_SETTINGS: &[(&str, &[&str])] = &[
    ("display.tonemap", &["KJK_TONEMAP"]),
    ("display.bloom", &["KJK_BLOOM"]),
    ("display.exposure_bias", &["KJK_EXPOSURE_BIAS"]),
    ("display.dark_room_light", &["KJK_DARK_ROOM_LIGHT"]),
    ("display.pbr", &["KJK_PBR"]),
    ("display.pbr_specular", &["KJK_PBR_SPECULAR"]),
    ("display.ambient_occlusion", &["KJK_AO"]),
    ("display.ao_strength", &["KJK_AO_STRENGTH"]),
    ("display.contact_shadows", &["KJK_CONTACT_SHADOWS", "KJK_PHASE5"]),
    ("display.water", &["KJK_WATER", "KJK_PHASE5"]),
    ("display.ssr", &["KJK_SSR", "KJK_PHASE5"]),
    ("display.ssr_strength", &["KJK_SSR_STRENGTH"]),
    ("display.volumetrics", &["KJK_VOLUMETRICS", "KJK_PHASE5"]),
    ("display.volumetrics_strength", &["KJK_VOLUMETRICS_STRENGTH"]),
    ("display.soft_particles", &["KJK_SOFT_PARTICLES", "KJK_PHASE5"]),
    ("display.rt_direct", &["KJK_RT_DIRECT", "KJK_RT", "KJK_PHASE6"]),
    ("display.rt_gi", &["KJK_RTGI", "KJK_RT", "KJK_PHASE6"]),
    ("display.rt_gi_strength", &["KJK_RTGI_STRENGTH"]),
    ("display.rt_reflections", &["KJK_RT_REFLECTIONS", "KJK_RT", "KJK_PHASE6"]),
    ("display.overlay_key", &["KJK_OVERLAY_KEY"]),
    ("display.msaa", &["KJK_AA"]),
];
/// The settings that turn off a group of effects when they are off.
const MASTER_SWITCHES: &[&str] = &["KJK_PHASE5", "KJK_RT", "KJK_PHASE6"];
enum Phase {
    /// Waiting for the world and the warm-up.
    Loading { frames: u32 },
    Idle,
    Running(Box<Running>),
}
struct Running {
    job: Job,
    file: PathBuf,
    started: Instant,
    blocks: Vec<Block>,
    next: usize,
    step: Step,
    /// The variant in place (`None` before the first and after the last).
    variant: Option<usize>,
    view: Option<usize>,
    /// What the run showed when the job started, the game's options then,
    /// and the visual settings those options gave then.
    baseline: VisualSettings,
    baseline_options: BTreeMap<String, String>,
    baseline_from_options: VisualSettings,
    /// Whether this job changed the game's options.
    options_changed: bool,
    done: Vec<BlockResult>,
    failed: BTreeMap<String, usize>,
    shots: Vec<String>,
    shot_taken: Vec<(usize, usize)>,
    failed_before: usize,
    /// Whether the job is putting the run back as it found it.
    restoring: bool,
    /// Why the job stopped before its last block: it failed, or its client
    /// went away. The run is put back as it was all the same.
    stopped: Option<String>,
    /// When the client was last checked.
    checked: Instant,
}
enum Step {
    /// About to start the next block.
    Next,
    /// Travelling to the job's area.
    Area(Travel),
    /// The camera moved: frames left before the view counts as settled.
    ViewSettle(u32),
    /// Photo mode, off since last frame, goes on at a photo view's camera.
    PhotoOn(usize),
    /// The options were asked for; frames left before they are in place.
    Options(u32),
    /// A variant was put in place: frames since, and frames in a row with
    /// no pipeline compiling.
    Switching { since: Instant, frames: u32, ready: u32 },
    /// Frames left to let pass.
    Settle(u32),
    /// A screenshot is on its way.
    Shot(Arc<AtomicBool>, Instant),
    /// Recording a block: frames left. Its frames first run as in the game,
    /// under `tag`, for the frame, main and render times. Then they run
    /// again one at a time under `gpu`, for the GPU times: when frames
    /// overlap on the GPU, a pass's interval also holds the next frame's
    /// work.
    Record { tag: u64, gpu: Option<u64>, left: u32 },
    /// Waiting for the block's readings to come back.
    Drain { tag: u64, gpu: Option<u64>, since: Instant },
}
/// A module being installed: whether the world went away yet, and frames
/// since it came back with no pipeline compiling.
struct Travel {
    since: Instant,
    left: bool,
    warm: u32,
}
impl Travel {}
#[derive(Resource)]
struct Server {
    folder: PathBuf,
    phase: Phase,
    next_tag: u64,
    last_status: Option<Instant>,
    last_poll: Option<Instant>,
    /// When the server last became idle.
    idle_since: Option<Instant>,
}
impl Server {}
/// What a running job reaches of the world.
#[derive(bevy::ecs::system::SystemParam)]
struct Reach<'w> {
    tag: ResMut<'w, Tag>,
    main: ResMut<'w, MainSamples>,
    shared: Res<'w, Shared>,
    states: Res<'w, console::States>,
    camera: ResMut<'w, console::CameraRequest>,
    module: ResMut<'w, console::ModuleRequest>,
    visual: ResMut<'w, VisualSettings>,
    settings: Res<'w, crate::settings::Settings>,
    area_visual: Option<Res<'w, crate::visual_settings::AreaVisual>>,
    intents: ResMut<'w, crate::ui_view::UiIntents>,
    shaders: ResMut<'w, Assets<Shader>>,
    step_time: ResMut<'w, bevy::time::TimeUpdateStrategy>,
    target: Option<Res<'w, console::CaptureTarget>>,
    scene: Option<ResMut<'w, crate::scene::SceneContent>>,
    flora_redraw: ResMut<'w, crate::grass::FloraRedraw>,
    photo: Option<ResMut<'w, crate::photo_mode::PhotoMode>>,
}
impl Reach<'_> {
    fn waiting(&self) -> usize {
        todo!()
    }
    fn failed(&self) -> usize {
        todo!()
    }
    fn up(&self) -> bool {
        todo!()
    }
    fn module(&self) -> Option<String> {
        todo!()
    }
}
/// The settings `variant` runs with: its own, and every setting that
/// overrides an option the options now differ in from the job's start.
fn overrides(
    variant: Option<&Variant>,
    baseline: &BTreeMap<String, String>,
    now: &BTreeMap<String, String>,
) -> BTreeMap<String, Option<String>> {
    todo!()
}
/// The option a variant's `preset=NAME` becomes.
const PRESET_KEY: &str = "display.preset";
/// How long a client may go without touching its job's heartbeat file.
const CLIENT_SILENCE: Duration = Duration::from_secs(15);
