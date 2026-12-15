//! The GPU time of single passes, measured when `KJK_PASS_TIMES=1` is set.
//!
//! Bevy's render diagnostics (`KJK_GPU_TIMES=1`) write their timestamps
//! inside command encoders. wgpu does not offer that on Apple's GPUs, which
//! take timestamps only at the boundaries of a pass. So on a Mac those
//! diagnostics measure no pass at all. Here a pass that asks for it
//! (`PassTimes::pairs`) is given timestamp writes at its own start and end.
//!
//! Apple's GPUs start a pass before the passes it depends on have finished,
//! so a pass's own start timestamp also counts the time it waited. So a pass
//! that is timed is preceded by a one-thread compute pass that reads one
//! texel of the pass's input (`PassTimes::tie`). That pass ends only once
//! the input is drawn. The pass's time is then taken from the end of that
//! pass to the end of the pass's own last pass ("tied" in the log).
//!
//! Each frame's timestamps are resolved into a buffer of one of a few slots
//! and read back a few frames later. Every 300 readings the log gives each
//! pass's mean GPU time over the frames that had a reading. It gives the
//! tied time, the sum of the pass's own start-to-end times, and the time
//! from the start of its first pass to the end of its last.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use bevy::prelude::*;
use bevy::render::render_resource::{
    Buffer, BufferDescriptor, BufferUsages, CommandEncoderDescriptor, MapMode,
    WgpuFeatures,
};
use bevy::render::renderer::{
    PendingCommandBuffers, RenderDevice, RenderGraph, RenderGraphSystems, RenderQueue,
};
use bevy::render::{Render, RenderApp, RenderSystems};
/// Frames whose timestamps can be on their way back at once. Headless
/// uncapped runs can keep 20–30 frames in flight on Metal; 6 slots dropped
/// over half of the frames before `WINDOW` could complete. All slots share
/// one `QuerySet` so Metal only allocates a single `MTLCounterSampleBuffer`.
const SLOTS: usize = 32;
/// Timestamp pairs one frame can write (`SLOTS * PAIRS * 2 = 3072 <= 4096`).
const PAIRS: u32 = 48;
/// Default readings a logged mean is taken over (`KJK_PASS_TIMES_WINDOW`
/// overrides this).
const WINDOW: u32 = 100;
/// Upper bound in milliseconds for a single pass reading before treating it
/// as bogus.
const MAX_PASS_MS: f64 = 500.0;
const FREE: u8 = 0;
const RECORDED: u8 = 1;
const READING: u8 = 2;
/// Readings per logged window (`KJK_PASS_TIMES_WINDOW`, default `WINDOW`).
fn window() -> u32 {
    todo!()
}
/// Whether this run measures its passes.
pub(crate) fn wanted() -> bool {
    todo!()
}
pub(crate) struct PassTimesPlugin;
impl Plugin for PassTimesPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
    fn finish(&self, app: &mut App) {
        todo!()
    }
}
/// The render world's pass timer. A pass asks it for timestamp pairs.
#[derive(Resource)]
pub(crate) struct PassTimes(Mutex<Inner>);
impl Drop for PassTimes {
    fn drop(&mut self) {
        todo!()
    }
}
/// Where a pass writes its timestamps: the query set, the index of its
/// first query, and how many pairs it has from there. The query before the
/// first is the tie pass's (`PassTimes::tie`).
pub(crate) struct Pairs {
    pub set: wgpu::QuerySet,
    pub first: u32,
    #[cfg_attr(not(feature = "fsr"), allow(dead_code))]
    pub count: u32,
}
const TIE_SHADER: &str = "
@group(0) @binding(0) var frame: texture_2d<f32>;
@group(0) @binding(1) var<storage, read_write> sink: vec4<f32>;
@compute @workgroup_size(1) fn tie() { sink = textureLoad(frame, vec2<i32>(0, 0), 0); }
";
/// The tie pass's pipeline and the buffer it writes into.
struct Tie {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
    sink: Buffer,
}
impl Pairs {
    /// The timestamp writes of a compute pass, for the pair `pair`.
    pub(crate) fn compute(&self, pair: u32) -> wgpu::ComputePassTimestampWrites<'_> {
        todo!()
    }
    /// The timestamp writes of a render pass, for the pair `pair`.
    pub(crate) fn render(&self, pair: u32) -> wgpu::RenderPassTimestampWrites<'_> {
        todo!()
    }
}
struct Inner {
    device: RenderDevice,
    period_ns: f64,
    /// Shared query set partitioned across `SLOTS`, each owning `PAIRS * 2`
    /// queries (`slot_index * PAIRS * 2 .. + PAIRS * 2`).
    set: wgpu::QuerySet,
    slots: Vec<Slot>,
    current: Option<usize>,
    totals: Arc<Mutex<Totals>>,
    tie: Option<Tie>,
}
struct Slot {
    resolved: Buffer,
    read: Buffer,
    state: Arc<AtomicU8>,
    used: u32,
    /// Each pass's name, its first pair (relative to this slot) and its pairs.
    passes: Vec<(&'static str, u32, u32)>,
    /// The timestamps this slot read last time, to drop a reading whose
    /// timestamps were not written again.
    last: Arc<Mutex<Vec<u64>>>,
}
#[derive(Default)]
struct PassTotal {
    /// Sum of ms from the tie pass's end to the pass's last end, over `tied_frames`.
    tied_ms: f64,
    tied_frames: u32,
    /// Sum of the pass's own passes' ms, over `frames`.
    own_ms: f64,
    /// Sum of ms from the pass's first start to its last end, over `frames`.
    span_ms: f64,
    frames: u32,
}
#[derive(Default)]
struct Totals {
    passes: HashMap<&'static str, PassTotal>,
    /// Per pass made of several passes: each part's ms and the frames read.
    parts: HashMap<(&'static str, u32), (f64, u32)>,
    frames: u32,
}
impl PassTimes {
    /// Timestamp pairs for `count` passes of the pass named `name` this
    /// frame, or `None` when the frame has no room or is not timed.
    pub(crate) fn pairs(&self, name: &'static str, count: u32) -> Option<Pairs> {
        todo!()
    }
    /// Records the tie pass of `pairs`: one thread that reads a texel of
    /// `input`, which ends once `input` is drawn.
    pub(crate) fn tie(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        input: &wgpu::TextureView,
        pairs: &Pairs,
    ) {
        todo!()
    }
    /// Gives back the pairs a pass did not use: `used` of the last pairs
    /// asked for by `name` were written.
    #[cfg_attr(not(feature = "fsr"), allow(dead_code))]
    pub(crate) fn used(&self, name: &'static str, used: u32) {
        todo!()
    }
}
fn begin(times: Option<Res<PassTimes>>) {
    todo!()
}
fn resolve(times: Option<Res<PassTimes>>, mut pending: ResMut<PendingCommandBuffers>) {
    todo!()
}
fn map_recorded(inner: &Inner) {
    todo!()
}
fn read_back(times: Option<Res<PassTimes>>) {
    todo!()
}
fn log_totals(totals: &mut Totals) {
    todo!()
}
/// Adds one frame's readings, and logs the means every `log_window` frames.
fn add(
    totals: &mut Totals,
    passes: &[(&'static str, u32, u32)],
    stamps: &[u64],
    last: &[u64],
    period_ns: f64,
    log_window: u32,
) {
    todo!()
}
