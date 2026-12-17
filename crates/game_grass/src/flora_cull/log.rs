//! A test (`KJK_FLORA_LOG`): every `EVERY` frames, what each pass drew of
//! the shaped grass, read back from the draws' arguments. For each view and
//! pass it gives the plants and triangles the cull kept in the patches the
//! pass drew, the plants and triangles those patches held whole and padded
//! to their longest shape (what the flora drew before the cull), and the
//! draws issued.

use std::any::TypeId;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use bevy::core_pipeline::core_3d::AlphaMask3d;
use bevy::core_pipeline::prepass::AlphaMask3dPrepass;
use bevy::pbr::Shadow;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Buffer, BufferDescriptor, BufferUsages, CommandEncoder, MapMode,
};
use bevy::render::renderer::RenderDevice;

use super::{CullBlock, CullCpu, CullGpu, FAR_PLANE, MOST_VIEWS, NO_LIST};

/// The frames between two counts.
const EVERY: u64 = 60;
/// The passes counted: the prepass, the main pass and the shadow cascades.
const PASSES: usize = 3;
const PASS_NAMES: [&str; PASSES] = ["prepass", "main pass", "shadow"];

/// Whether `KJK_FLORA_LOG` is set.
pub(super) fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("KJK_FLORA_LOG").is_some())
}

/// For each view and pass since the last count: the draws issued, and
/// which patches were drawn (one bit a patch).
#[derive(Default)]
pub(super) struct Issued {
    words: usize,
    draws: Vec<AtomicU32>,
    drawn: Vec<AtomicU64>,
}

impl Issued {
    pub(super) fn new(patches: usize) -> Issued {
        let words = patches.div_ceil(64);
        Issued {
            words,
            draws: (0..MOST_VIEWS * PASSES)
                .map(|_| AtomicU32::new(0))
                .collect(),
            drawn: (0..MOST_VIEWS * PASSES * words)
                .map(|_| AtomicU64::new(0))
                .collect(),
        }
    }

    /// Counts the patch `patch` drawn with `draws` draws in the phase `P`
    /// of the view `view`.
    pub(super) fn add<P: 'static>(&self, view: u32, patch: u32, draws: u32) {
        if !on() {
            return;
        }
        let pass = if TypeId::of::<P>() == TypeId::of::<AlphaMask3dPrepass>() {
            0
        } else if TypeId::of::<P>() == TypeId::of::<AlphaMask3d>() {
            1
        } else if TypeId::of::<P>() == TypeId::of::<Shadow>() {
            2
        } else {
            return;
        };
        let at = view as usize * PASSES + pass;
        if let Some(count) = self.draws.get(at) {
            count.fetch_add(draws, Ordering::Relaxed);
        }
        let word = at * self.words + patch as usize / 64;
        if let Some(bits) = self.drawn.get(word) {
            bits.fetch_or(1 << (patch % 64), Ordering::Relaxed);
        }
    }

    fn take(&self) -> (Vec<u32>, Vec<u64>) {
        (
            self.draws
                .iter()
                .map(|c| c.swap(0, Ordering::Relaxed))
                .collect(),
            self.drawn
                .iter()
                .map(|c| c.swap(0, Ordering::Relaxed))
                .collect(),
        )
    }
}

/// A count under way: the arguments copied in one frame, read back in a
/// later one.
#[derive(Default)]
pub(super) struct CullLog {
    frames: u64,
    copied: Option<Copied>,
    busy: Arc<AtomicBool>,
}

struct Copied {
    buffer: Buffer,
    /// The views' planes, eyes and projections, the patches, the flora's
    /// transform and the flat colour views, for the count by distance and
    /// kind (`bands`).
    view_debug: Vec<ViewDebug>,
    blocks: Vec<Arc<CullBlock>>,
    world_from_local: Mat4,
    flat: bool,
    views: Vec<&'static str>,
    vertices: Vec<u32>,
    /// Per patch: its first list, its lists, its plants and its longest
    /// shape's vertices.
    patches: Vec<(u32, u32, u32, u32)>,
    words: usize,
}

/// After the cull's dispatch: the arguments copied every `EVERY` frames,
/// and read back and logged the frame after, with what the frame of the
/// copy drew.
pub(super) fn after_cull(
    gpu: &CullGpu,
    cpu: &CullCpu,
    device: &RenderDevice,
    encoder: &mut CommandEncoder,
    log: &mut CullLog,
) {
    if !on() {
        return;
    }
    log.frames += 1;
    if let Some(copied) = log.copied.take() {
        let issued = gpu.issued.take();
        let busy = log.busy.clone();
        let read = copied.buffer.clone();
        let mapped = copied.buffer.clone();
        mapped.slice(..).map_async(MapMode::Read, move |result| {
            if result.is_ok()
                && let Ok(data) = read.slice(..).get_mapped_range()
            {
                report(&copied, &issued, &data);
            }
            read.unmap();
            busy.store(false, Ordering::Release);
        });
        return;
    }
    if !log.frames.is_multiple_of(EVERY) || log.busy.load(Ordering::Acquire) {
        return;
    }
    let Some(dynamics) = &gpu.dynamics else {
        return;
    };
    let bytes = u64::from(gpu.views) * gpu.lists.len() as u64 * 16;
    if bytes == 0 {
        return;
    }
    let buffer = device.create_buffer(&BufferDescriptor {
        label: Some("flora_cull_log"),
        size: bytes,
        usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    encoder.copy_buffer_to_buffer(&dynamics.args, 0, &buffer, 0, bytes);
    gpu.issued.take();
    let mut blocks = vec![None; cpu.patches.len()];
    let mut patches = vec![(0, 0, 0, 0); cpu.patches.len()];
    for (entity, block) in &cpu.patches {
        if let Some(lists) = gpu.patch_of.get(entity) {
            patches[lists.index as usize] = (
                lists.first,
                lists.count,
                block.plants.len() as u32,
                block.longest,
            );
            blocks[lists.index as usize] = Some(block.clone());
        }
    }
    log.busy.store(true, Ordering::Release);
    log.copied = Some(Copied {
        buffer,
        view_debug: gpu.view_debug.clone(),
        blocks: blocks.into_iter().flatten().collect(),
        world_from_local: cpu.frame.world_from_local,
        flat: cpu.frame.flat,
        views: gpu.view_names.clone(),
        vertices: gpu.lists.iter().map(|list| list.vertices).collect(),
        patches,
        words: gpu.issued.words,
    });
}

/// One line per view and pass that drew: the plants and triangles the cull
/// kept in the patches the pass drew, against those patches' plants and
/// padded triangles, and the draws issued.
fn report(copied: &Copied, (draws, drawn): &(Vec<u32>, Vec<u64>), data: &[u8]) {
    let lists = copied.vertices.len();
    let word = |i: usize| u32::from_le_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]);
    for (view, name) in copied.views.iter().enumerate() {
        for (pass, pass_name) in PASS_NAMES.iter().enumerate() {
            let at = view * PASSES + pass;
            let issued = draws.get(at).copied().unwrap_or(0);
            if issued == 0 {
                continue;
            }
            let (mut kept, mut kept_triangles) = (0u64, 0u64);
            let (mut whole, mut padded) = (0u64, 0u64);
            for (patch, &(first, count, plants, longest)) in copied.patches.iter().enumerate() {
                let bits = drawn
                    .get(at * copied.words + patch / 64)
                    .copied()
                    .unwrap_or(0);
                if bits & (1 << (patch % 64)) == 0 {
                    continue;
                }
                whole += u64::from(plants);
                padded += u64::from(plants) * u64::from(longest) / 3;
                for list in first as usize..(first + count) as usize {
                    let plants = u64::from(word((view * lists + list) * 16 + 4));
                    kept += plants;
                    kept_triangles += plants * u64::from(copied.vertices[list]) / 3;
                }
            }
            info!(
                "flora cull: {name} {view} {pass_name}: {kept} plants and {kept_triangles} triangles drawn, before {whole} plants and {padded} triangles, {issued} draws"
            );
            // The camera's main pass, and each cascade's shadow pass: the
            // prepass draws what the main pass draws.
            if (pass == 1 && *name == "camera") || (pass == 2 && *name != "camera") {
                let patches: Vec<usize> = (0..copied.patches.len())
                    .filter(|patch| {
                        drawn
                            .get(at * copied.words + patch / 64)
                            .copied()
                            .unwrap_or(0)
                            & (1 << (patch % 64))
                            != 0
                    })
                    .collect();
                bands(copied, view, name, &patches, kept);
            }
        }
    }
}

/// A view as the test's count by distance and kind replays the cull for
/// it: its planes, the eye its plants are judged from, the way it looks,
/// and its projection's vertical scale (0 for a shadow cascade).
#[derive(Clone, Copy)]
pub(super) struct ViewDebug {
    planes: [Vec4; 6],
    eye: Vec3,
    forward: Vec3,
    focal: f32,
}

impl ViewDebug {
    pub(super) fn new(
        frustum: &bevy::camera::primitives::Frustum,
        eye: Vec3,
        forward: Vec3,
        focal: f32,
    ) -> ViewDebug {
        let planes = frustum.half_spaces.map(|half| {
            let plane = half.normal_d();
            let d = if plane.w.is_finite() {
                plane.w
            } else {
                FAR_PLANE * plane.w.signum()
            };
            plane.truncate().extend(d)
        });
        ViewDebug {
            planes,
            eye,
            forward,
            focal,
        }
    }
}

/// The bands of distance from the camera (metres) the count splits by.
const BANDS: [f32; 7] = [5.0, 10.0, 15.0, 20.0, 30.0, 45.0, 60.0];
const BAND_NAMES: [&str; 8] = [
    "0-5", "5-10", "10-15", "15-20", "20-30", "30-45", "45-60", "60+",
];
/// The rows of a 1080p picture, half of them each side of its middle.
const HALF_ROWS_1080: f32 = 540.0;

/// The cull of `flora_cull.wesl` replayed on the CPU for the view `view`
/// over the patches it drew: per kind and band of distance, the plants
/// kept, their triangles, and for the camera the plants' mean and median
/// height on a 1080p picture, each plant at most the picture's height. One line per kind and band that holds a plant, then the
/// replay's total against the GPU's (`kept`).
fn bands(copied: &Copied, view: usize, name: &str, patches: &[usize], kept: u64) {
    let Some(debug) = copied.view_debug.get(view) else {
        return;
    };
    let m = copied.world_from_local;
    // Per kind and band: plants, triangles, the sum of heights in pixels.
    // Each plant's height in pixels is at most the picture's height.
    let mut sums: std::collections::BTreeMap<(String, usize), (u64, u64, Vec<f32>)> =
        Default::default();
    let mut total = 0u64;
    for &patch in patches {
        let Some(block) = copied.blocks.get(patch) else {
            continue;
        };
        for (index, plant) in block.plants.iter().enumerate() {
            let base = m.transform_point3(Vec3::new(plant[0], plant[1], plant[2]));
            let to_eye = debug.eye - base;
            let distance2 = to_eye.length_squared();
            if !copied.flat && distance2 >= plant[3] {
                continue;
            }
            let centre = m.transform_point3(Vec3::new(plant[0], plant[1], plant[2] + plant[4]));
            if debug
                .planes
                .iter()
                .any(|plane| plane.truncate().dot(centre) + plane.w + plant[5] <= 0.0)
            {
                continue;
            }
            let lists = plant[7].to_bits();
            let far = lists >> 16;
            let list = if far != NO_LIST && plant[6] > 0.0 && distance2 > plant[6] {
                far
            } else {
                lists & NO_LIST
            };
            let triangles = block
                .lists
                .get(list as usize)
                .map_or(0, |list| u64::from(list.vertices) / 3);
            let distance = distance2.sqrt();
            let band = BANDS
                .iter()
                .position(|&end| distance < end)
                .unwrap_or(BANDS.len());
            let kind = block.kinds.get(index).copied().unwrap_or(0);
            let kind_name = block
                .names
                .get(usize::from(kind))
                .cloned()
                .unwrap_or_else(|| format!("kind {kind}"));
            let depth = (base - debug.eye).dot(debug.forward).max(0.1);
            let pixels = if debug.focal > 0.0 {
                (block.heights.get(index).copied().unwrap_or(0.0) * debug.focal * HALF_ROWS_1080
                    / depth)
                    .min(2.0 * HALF_ROWS_1080)
            } else {
                0.0
            };
            let entry = sums.entry((kind_name, band)).or_default();
            entry.0 += 1;
            entry.1 += triangles;
            entry.2.push(pixels);
            total += 1;
        }
    }
    for ((kind, band), (plants, triangles, pixels)) in &mut sums {
        pixels.sort_by(f32::total_cmp);
        let mean = pixels.iter().map(|&p| f64::from(p)).sum::<f64>() / *plants as f64;
        let median = pixels.get(pixels.len() / 2).copied().unwrap_or(0.0);
        info!(
            "flora bands: {name} {view} | {kind} | {} | {plants} | {triangles} | {mean:.1} | {median:.1}",
            BAND_NAMES[*band]
        );
    }
    info!("flora bands: {name} {view} replay keeps {total} plants, the GPU {kept}");
}
