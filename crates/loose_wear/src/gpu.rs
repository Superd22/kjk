//! The cloth's substeps run on a graphics card (`loose::gpu`), for the
//! prototype of `docs/research/2026-12-02-loose-parts-v3-gpu.md`. One
//! `Runner` solves the cloth of every body it was made with in the same
//! passes, so its cost follows the number of passes and not the number of
//! bodies.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use glam::Vec3;
use loose::gpu::{
    APART, CAPSULE_WORDS, CAPSULES, COLLIDE_PLAIN, EDGES, FOLDS, FOLDS_MEAN, TAME, INTEGRATE, Inputs, LINE_ENDS, LINES_MEAN, LINES_POINTS, LINES_POINTS_ALL, LIST_WORDS, Layout, MANY, MEET, NEAR, NEAR_LINES, PASSES, SELF_THREADS, SUBSTEP, SUBSTEP_SELF, SUBSTEP_THREADS,
    Placed, RESPOND, Runs, SHADER, SLOT_BEFORE, SLOT_PLACES, SLOT_TARGETS, SLOT_TARGETS_WAS, SLOTS,
    SLOTS_APART, STEP_WORDS, TANGLES, TANGLES_CLEAR,
};
use loose::{Fabric, Pattern, Settings};

/// The most substeps of a frame that the buffers have room for.
const MOST_SUBSTEPS: usize = 32;
/// How long a frame's passes may take before the run fails.
const WAIT_LIMIT: Duration = Duration::from_secs(20);

/// The cloth of some bodies on a graphics card.
pub struct Runner {
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// The graphics card's name, for the print.
    pub name: String,
    tangles: wgpu::ComputePipeline,
    integrate: wgpu::ComputePipeline,
    edges: wgpu::ComputePipeline,
    folds: wgpu::ComputePipeline,
    passes: Vec<(wgpu::ComputePipeline, Runs)>,
    tangles_clear: wgpu::ComputePipeline,
    near: [wgpu::ComputePipeline; 2],
    near_lines: [wgpu::ComputePipeline; 2],
    folds_mean: [wgpu::ComputePipeline; 2],
    tame: wgpu::ComputePipeline,
    /// The changes that a run tries, a bit each. 1: the triangles off the
    /// body's lines every second substep. 2: the folds every second
    /// substep. 4: the edge damping and the stretch limit every second
    /// substep, counting twice its length. 8: those two as one pass for
    /// each batch of edges. 16: the folds by the mean. 32: with 2, the
    /// folds count twice the substep's length. 64: the triangles off the
    /// body's lines by seven points of each triangle.
    tries: u32,
    /// How many substeps all the runs had before this one.
    ticks: u64,
    /// The triangles off the body's lines by the mean, and whether a run
    /// does it that way.
    lines_mean: [wgpu::ComputePipeline; 2],
    mean: bool,
    /// How often a substep does it that way (`lines=`).
    line_rounds: u32,
    /// How often a substep solves all folds at once, when it does
    /// (`folds=`).
    fold_rounds: u32,
    /// The lines' ends once a frame, the triangles off the lines by their
    /// points, and how many lines the shader counts.
    line_ends: wgpu::ComputePipeline,
    lines_points: wgpu::ComputePipeline,
    lines_points_all: wgpu::ComputePipeline,
    lines: u32,
    meet: wgpu::ComputePipeline,
    apart: wgpu::ComputePipeline,
    respond: wgpu::ComputePipeline,
    many: wgpu::ComputePipeline,
    /// A body's substep up to its collision with the body as one pass, and
    /// whether a run does it that way (`one=1`).
    substep: wgpu::ComputePipeline,
    one: bool,
    /// The rest of the substep as one pass, when the graphics card has
    /// workgroups wide enough for a body's particles and edges.
    substep_self: Option<wgpu::ComputePipeline>,
    collide_plain: wgpu::ComputePipeline,
    /// The batches' buffer and its entry that `probe` writes.
    batches: wgpu::Buffer,
    probe_entry: u32,
    /// Where each batch of edges, of hinges and of triangles lies in the
    /// shader's `order`.
    ranges: [Vec<(u32, u32)>; 3],
    /// A copy of the particles' values, which `probe` puts back.
    backup: wgpu::Buffer,
    /// How many substeps the last run had.
    last: u32,
    /// What each `probe` measured: for each of `probed`, the microseconds
    /// of one step among the steps of one pass, and of one pass.
    pub probes: Vec<Vec<[f64; 2]>>,
    /// How often the cloth's own collision is solved in a substep.
    selfs: u32,
    /// How often the edges' lengths are solved in a substep.
    sweeps: u32,
    /// How many edges, then hinges, each batch has.
    edge_batches: Vec<u32>,
    hinge_batches: Vec<u32>,
    tri_batches: Vec<u32>,
    group: wgpu::BindGroup,
    layout: Layout,
    placed: Vec<Placed>,
    values: wgpu::Buffer,
    steps: wgpu::Buffer,
    capsules: wgpu::Buffer,
    pins: wgpu::Buffer,
    staging: wgpu::Buffer,
    /// How far apart the substeps' numbers lie in their buffer (bytes).
    stride: u32,
    places: Vec<Vec3>,
    /// Each particle's place a substep before, read back with `places`.
    before: Vec<Vec3>,
    scratch: Vec<f32>,
    /// The seconds spent in `run`, the frames and the substeps it ran.
    pub laps: (f64, u64, u64),
    /// The graphics card's clock at the start and the end of each frame's
    /// passes, when it has one, and the seconds the passes took in all.
    clock: Option<(wgpu::QuerySet, wgpu::Buffer)>,
    pub busy: f64,
}

fn buffer(
    device: &wgpu::Device,
    label: &str,
    words: &[u32],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    use wgpu::util::DeviceExt;
    let mut padded;
    let words = match words.len() < 16 {
        true => {
            padded = words.to_vec();
            padded.resize(16, 0);
            &padded[..]
        }
        false => words,
    };
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents: bytemuck::cast_slice(words),
        usage,
    })
}

impl Runner {
    /// A runner for bodies that wear `patterns`, all of `fabric`. `selfs`
    /// is how often the cloth's own collision is solved in a substep, and
    /// `relax` the share of the mean of its meetings that a particle takes
    /// each time.
    pub fn new(
        patterns: &[&Pattern],
        fabric: &Fabric,
        settings: &Settings,
        (relax, selfs, sweeps, mean): (f32, u32, u32, bool),
        (tries, fold_relax, line_rounds, fold_rounds): (u32, f32, u32, u32),
        one: bool,
    ) -> Result<Runner, String> {
        let mut layout = Layout::default();
        let mut placed = Vec::new();
        for pattern in patterns {
            placed.push(
                layout
                    .add(pattern)
                    .ok_or("a body has more capsules than the shader has room for")?,
            );
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN | wgpu::Backends::METAL | wgpu::Backends::DX12,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: None,
        }))
        .map_err(|error| format!("no graphics card: {error}"))?;
        let info = adapter.get_info();
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("loose"),
            required_features: adapter.features() & wgpu::Features::TIMESTAMP_QUERY,
            required_limits: adapter.limits(),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: wgpu::MemoryHints::Performance,
            trace: wgpu::Trace::Off,
        }))
        .map_err(|error| format!("{}: {error}", info.name))?;
        let stride = device.limits().min_uniform_buffer_offset_alignment.max(16);
        let bodies = placed.len();
        let particles = layout.particle_count as usize;

        let storage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
        let fixed = |label: &str, words: &[u32]| buffer(&device, label, words, storage);
        let empty = |label: &str, bytes: usize, usage: wgpu::BufferUsages| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: bytes.max(64) as u64,
                usage,
                mapped_at_creation: false,
            })
        };
        let mut numbers = layout.globals(fabric, settings, relax);
        numbers[22] = tries;
        numbers[23] = fold_relax.to_bits();
        numbers[27] = sweeps;
        numbers[28] = if mean { line_rounds.max(1) } else { 0 };
        let (body_batches, most) = layout.body_batches();
        let most_meeting = (0..layout.body_count() as usize)
            .map(|body| layout.bodies[body * 8 + 1] + layout.bodies[body * 8 + 3])
            .max()
            .unwrap_or(0);
        let wide_enough = most_meeting <= SELF_THREADS
            && device.limits().max_compute_invocations_per_workgroup >= SELF_THREADS
            && device.limits().max_compute_workgroup_size_x >= SELF_THREADS;
        // (each body's batches are listed after the order of the batches)
        let (all_tris, all_edges) = layout.sizes();
        let batched = all_edges + (layout.hinges.len() / 8) as u32 + all_tris;
        numbers[29] = batched;
        numbers[30] = selfs;
        // (`substep` has the passes of the default and of the seven points,
        // and a thread for each of a body's particles or a batch's items)
        if one && (tries & !64 != 8 || (mean && tries & 64 == 0) || most > SUBSTEP_THREADS) {
            return Err("one=1 goes with try=8 or try=72, and bodies of 256 particles at most".into());
        }
        let globals = buffer(
            &device,
            "loose globals",
            &numbers,
            wgpu::BufferUsages::UNIFORM,
        );
        let mut numbers = vec![0u32; MOST_SUBSTEPS * stride as usize / 4];
        for k in 0..MOST_SUBSTEPS {
            numbers[k * stride as usize / 4] = k as u32;
        }
        let subs = buffer(
            &device,
            "loose substeps",
            &numbers,
            wgpu::BufferUsages::UNIFORM,
        );
        let (mut order, [edge_batches, hinge_batches, tri_batches]) = layout.batches();
        assert_eq!(order.len(), batched as usize, "every edge, hinge and triangle is in one batch");
        order.extend(&body_batches);
        let all = edge_batches.len() + hinge_batches.len() + tri_batches.len();
        // (after the batches: the two slots of the cloth's own collision
        // each way round, the entry that `probe` writes, and slot 0)
        let mut ranges = vec![0u32; (all + 4) * stride as usize / 4];
        for turn in 0..2 {
            let at = (all + turn) * stride as usize / 4;
            ranges[at] = SLOTS_APART[turn];
            ranges[at + 1] = SLOTS_APART[1 - turn];
        }

        let every = edge_batches
            .iter()
            .chain(&hinge_batches)
            .chain(&tri_batches);
        for (k, &(first, count)) in every.enumerate() {
            ranges[k * stride as usize / 4] = first;
            ranges[k * stride as usize / 4 + 1] = count;
        }
        let batches = buffer(
            &device,
            "loose batches",
            &ranges,
            wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        );
        let order = fixed("loose order", &order);
        let statics = [
            fixed("loose particles", &layout.particles),
            fixed("loose edge refs", &layout.edge_refs),
            fixed("loose edges", &layout.edges),
            fixed("loose hinges", &layout.hinges),
            fixed("loose hinge refs", &layout.hinge_refs),
            fixed("loose tris", &layout.tris),
            fixed("loose tri refs", &layout.tri_refs),
            fixed("loose contacts", &layout.contacts),
            fixed("loose lines", &layout.lines),
            fixed("loose parts", &layout.parts),
            fixed("loose shapes", &layout.shapes),
            fixed("loose bodies", &layout.bodies),
        ];
        let steps = empty(
            "loose steps",
            MOST_SUBSTEPS * bodies * STEP_WORDS * 4,
            storage,
        );
        let capsules = empty(
            "loose capsules",
            (MOST_SUBSTEPS + 1) * bodies * CAPSULES * CAPSULE_WORDS * 4,
            storage,
        );
        let pins = empty(
            "loose pins",
            MOST_SUBSTEPS * layout.pin_count as usize * 16,
            storage,
        );
        let values = empty(
            "loose values",
            SLOTS * particles * 16,
            storage | wgpu::BufferUsages::COPY_SRC,
        );
        let backup = empty(
            "loose backup",
            SLOTS * particles * 16,
            storage | wgpu::BufferUsages::COPY_SRC,
        );
        let grid = empty("loose tangled", particles * 4, storage);
        let asked = empty("loose asked", particles * 16, storage);
        let (all_tris, all_edges) = layout.sizes();
        let balls = empty(
            "loose bounds",
            (all_tris + all_edges) as usize * 16,
            storage,
        );
        let pushed = empty("loose pushed", particles * 4, storage);
        let asks = empty("loose asks", all_tris as usize * 96, storage);
        let near_lines = empty("loose near lines", all_tris as usize * 8, storage);
        // (the shader counts the lines by their buffer's length, which
        // `buffer` never leaves under 16 words)
        let lines = (layout.lines.len().max(16) / 8) as u32;
        let ends = empty(
            "loose line ends",
            (MOST_SUBSTEPS + 1) * lines as usize * 32,
            storage,
        );
        let goals = empty("loose triangle goals", all_tris as usize * 32, storage);
        let radii = empty("loose face radii", layout.contacts.len() / 8 * 4, storage);
        let lists = empty(
            "loose lists",
            (particles + all_edges as usize) * LIST_WORDS * 4,
            storage,
        );
        let staging = empty(
            "loose staging",
            particles * 32 + 16,
            wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        );

        let clock = device
            .features()
            .contains(wgpu::Features::TIMESTAMP_QUERY)
            .then(|| {
                let set = device.create_query_set(&wgpu::QuerySetDescriptor {
                    label: Some("loose clock"),
                    ty: wgpu::QueryType::Timestamp,
                    count: 2,
                });
                let usage = wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC;
                (set, empty("loose clock", 16, usage))
            });
        let entry =
            |binding: u32, ty: wgpu::BufferBindingType, dynamic: bool| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty,
                    has_dynamic_offset: dynamic,
                    min_binding_size: None,
                },
                count: None,
            };
        let mut entries = vec![
            entry(0, wgpu::BufferBindingType::Uniform, false),
            entry(1, wgpu::BufferBindingType::Uniform, true),
        ];
        for binding in 2..=16 {
            entries.push(entry(
                binding,
                wgpu::BufferBindingType::Storage { read_only: true },
                false,
            ));
        }
        entries.push(entry(
            17,
            wgpu::BufferBindingType::Storage { read_only: false },
            false,
        ));
        entries.push(entry(18, wgpu::BufferBindingType::Uniform, true));
        entries.push(entry(
            19,
            wgpu::BufferBindingType::Storage { read_only: true },
            false,
        ));
        entries.push(entry(
            20,
            wgpu::BufferBindingType::Storage { read_only: false },
            false,
        ));
        for binding in [21, 22, 23, 24, 25, 26, 27, 28, 29] {
            entries.push(entry(
                binding,
                wgpu::BufferBindingType::Storage { read_only: false },
                false,
            ));
        }

        let group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("loose"),
            entries: &entries,
        });
        fn whole(binding: u32, buffer: &wgpu::Buffer) -> wgpu::BindGroupEntry<'_> {
            wgpu::BindGroupEntry {
                binding,
                resource: buffer.as_entire_binding(),
            }
        }
        let mut bound = vec![
            whole(0, &globals),
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &subs,
                    offset: 0,
                    size: wgpu::BufferSize::new(16),
                }),
            },
        ];
        for (index, buffer) in statics.iter().enumerate() {
            bound.push(whole(2 + index as u32, buffer));
        }
        bound.extend([
            whole(14, &steps),
            whole(15, &capsules),
            whole(16, &pins),
            whole(17, &values),
            wgpu::BindGroupEntry {
                binding: 18,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &batches,
                    offset: 0,
                    size: wgpu::BufferSize::new(16),
                }),
            },
            whole(19, &order),
            whole(20, &grid),
            whole(21, &asked),
            whole(22, &balls),
            whole(23, &lists),
            whole(24, &pushed),
            whole(25, &asks),
            whole(26, &near_lines),
            whole(27, &ends),
            whole(28, &goals),
            whole(29, &radii),
        ]);
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("loose"),
            layout: &group_layout,
            entries: &bound,
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("loose"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("loose"),
            bind_group_layouts: &[Some(&group_layout)],
            immediate_size: 0,
        });
        let pipeline = |entry: &str| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry),
                layout: Some(&pipeline_layout),
                module: &module,
                entry_point: Some(entry),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                cache: None,
            })
        };
        Ok(Runner {
            tangles: pipeline(TANGLES),
            integrate: pipeline(INTEGRATE),
            edges: pipeline(EDGES),
            folds: pipeline(FOLDS),
            edge_batches: edge_batches.iter().map(|&(_, count)| count).collect(),
            hinge_batches: hinge_batches.iter().map(|&(_, count)| count).collect(),
            tri_batches: tri_batches.iter().map(|&(_, count)| count).collect(),
            tangles_clear: pipeline(TANGLES_CLEAR),
            near: NEAR.map(pipeline),
            near_lines: NEAR_LINES.map(pipeline),
            folds_mean: FOLDS_MEAN.map(pipeline),
            tame: pipeline(TAME),
            tries,
            ticks: 0,
            lines_mean: LINES_MEAN.map(pipeline),
            mean,
            line_rounds: line_rounds.max(1),
            fold_rounds: fold_rounds.max(1),
            line_ends: pipeline(LINE_ENDS),
            lines_points: pipeline(LINES_POINTS),
            lines_points_all: pipeline(LINES_POINTS_ALL),
            lines,
            meet: pipeline(MEET),
            apart: pipeline(APART),
            respond: pipeline(RESPOND),
            many: pipeline(MANY),
            substep: pipeline(SUBSTEP),
            one,
            substep_self: (one && wide_enough).then(|| pipeline(SUBSTEP_SELF)),
            collide_plain: pipeline(COLLIDE_PLAIN),
            probe_entry: all as u32 + 2,
            ranges: [
                edge_batches.clone(),
                hinge_batches.clone(),
                tri_batches.clone(),
            ],
            backup,
            last: 0,
            probes: Vec::new(),
            selfs,
            sweeps,
            passes: (PASSES.iter())
                .map(|&(entry, runs)| (pipeline(entry), runs))
                .collect(),
            name: format!("{} ({:?})", info.name, info.backend),
            group,
            placed,
            values,
            steps,
            capsules,
            pins,
            staging,
            stride,
            places: vec![Vec3::ZERO; particles],
            before: vec![Vec3::ZERO; particles],
            scratch: Vec::new(),
            batches,
            laps: (0.0, 0, 0),
            clock,
            busy: 0.0,
            layout,
            device,
            queue,
        })
    }

    /// Body `body`'s particles in its anchor's space after the last run.
    pub fn places(&self, body: usize) -> &[Vec3] {
        let (first, count) = self.placed[body].particles;
        &self.places[first as usize..(first + count) as usize]
    }

    /// How many batches of edges and of hinges a substep has.
    pub fn batches(&self) -> (usize, usize) {
        (
            self.edge_batches.len(),
            self.hinge_batches.len() + self.tri_batches.len(),
        )
    }

    /// Body `body`'s particles a substep before the end of the last run.
    pub fn before(&self, body: usize) -> &[Vec3] {
        let (first, count) = self.placed[body].particles;
        &self.before[first as usize..(first + count) as usize]
    }

    /// One frame of every body: `inputs` has each body's, in the order the
    /// runner was made with.
    pub fn run(&mut self, inputs: &[&Inputs]) -> Result<(), String> {
        let started = Instant::now();
        let bodies = self.placed.len();
        assert_eq!(inputs.len(), bodies, "a run has the inputs of every body");
        let particles = self.layout.particle_count as usize;
        let slot = |slot: usize, first: u32| ((slot * particles + first as usize) * 16) as u64;
        let substeps = inputs
            .iter()
            .map(|one| one.substeps as usize)
            .max()
            .unwrap_or(0);
        let substeps = substeps.min(MOST_SUBSTEPS);
        for (one, placed) in inputs.iter().zip(&self.placed) {
            let (first, count) = placed.particles;
            if one.reset {
                let bytes = bytemuck::cast_slice(&one.places);
                self.queue
                    .write_buffer(&self.values, slot(SLOT_PLACES, first), bytes);
                self.queue
                    .write_buffer(&self.values, slot(SLOT_BEFORE, first), bytes);
                let range = first as usize..(first + count) as usize;
                for (k, at) in range.zip(one.places.chunks_exact(4)) {
                    self.places[k] = Vec3::new(at[0], at[1], at[2]);
                    self.before[k] = self.places[k];
                }
            }
            if one.substeps > 0 {
                self.queue.write_buffer(
                    &self.values,
                    slot(SLOT_TARGETS_WAS, first),
                    bytemuck::cast_slice(&one.targets_was),
                );
                self.queue.write_buffer(
                    &self.values,
                    slot(SLOT_TARGETS, first),
                    bytemuck::cast_slice(&one.targets),
                );
            }
        }
        if substeps == 0 {
            self.laps.0 += started.elapsed().as_secs_f64();
            return Ok(());
        }
        let scratch = &mut self.scratch;
        scratch.clear();
        scratch.resize(substeps * bodies * STEP_WORDS, 0.0);
        for (body, one) in inputs.iter().enumerate() {
            for k in 0..(one.substeps as usize).min(substeps) {
                let to = (k * bodies + body) * STEP_WORDS;
                scratch[to..to + STEP_WORDS]
                    .copy_from_slice(&one.steps[k * STEP_WORDS..(k + 1) * STEP_WORDS]);
            }
        }
        self.queue
            .write_buffer(&self.steps, 0, bytemuck::cast_slice(scratch));
        let set = CAPSULES * CAPSULE_WORDS;
        scratch.clear();
        scratch.resize((substeps + 1) * bodies * set, 0.0);
        for (body, one) in inputs.iter().enumerate() {
            for k in 0..=(one.substeps as usize).min(substeps) {
                if one.capsules.len() < (k + 1) * set {
                    break;
                }
                let to = (k * bodies + body) * set;
                scratch[to..to + set].copy_from_slice(&one.capsules[k * set..(k + 1) * set]);
            }
        }
        self.queue
            .write_buffer(&self.capsules, 0, bytemuck::cast_slice(scratch));
        let all_pins = self.layout.pin_count as usize;
        scratch.clear();
        scratch.resize(substeps * all_pins * 4, 0.0);
        for (one, placed) in inputs.iter().zip(&self.placed) {
            let (first, count) = (placed.pins.0 as usize, placed.pins.1 as usize);
            for k in 0..(one.substeps as usize).min(substeps) {
                let to = (k * all_pins + first) * 4;
                scratch[to..to + count * 4]
                    .copy_from_slice(&one.pins[k * count * 4..(k + 1) * count * 4]);
            }
        }
        if !scratch.is_empty() {
            self.queue
                .write_buffer(&self.pins, 0, bytemuck::cast_slice(scratch));
        }

        // (the batch that the passes of the frame's start read: slot 0, and
        // how many substeps the frame has)
        self.queue.write_buffer(
            &self.batches,
            u64::from((self.probe_entry + 1) * self.stride),
            bytemuck::cast_slice(&[0u32, substeps as u32]),
        );
        let groups = (particles as u32).div_ceil(64);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("loose"),
            });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("loose"),
                timestamp_writes: self.clock.as_ref().map(|(set, _)| {
                    wgpu::ComputePassTimestampWrites {
                        query_set: set,
                        beginning_of_pass_write_index: Some(0),
                        end_of_pass_write_index: Some(1),
                    }
                }),
            });
            let turns = (self.edge_batches.len()
                + self.hinge_batches.len()
                + self.tri_batches.len()) as u32;
            let (tris, edges) = self.layout.sizes();
            let met = (particles as u32 + edges).div_ceil(64);
            pass.set_bind_group(0, &self.group, &[0, (turns + 3) * self.stride]);
            pass.set_pipeline(&self.tangles_clear);
            pass.dispatch_workgroups(groups, 1, 1);
            pass.set_pipeline(&self.line_ends);
            pass.dispatch_workgroups((self.lines * (substeps as u32 + 1)).div_ceil(64), 1, 1);
            pass.set_pipeline(&self.near_lines[0]);
            pass.dispatch_workgroups(groups, 1, 1);
            pass.set_pipeline(&self.near_lines[1]);
            pass.dispatch_workgroups(tris.div_ceil(64), 1, 1);
            if self.selfs > 0 {
                pass.set_pipeline(&self.tangles);
                pass.dispatch_workgroups(edges.div_ceil(64), 1, 1);
                pass.set_pipeline(&self.near[0]);
                pass.dispatch_workgroups((tris + edges).div_ceil(64), 1, 1);
                pass.set_pipeline(&self.near[1]);
                pass.dispatch_workgroups(met, 1, 1);
            }
            let hinges = (self.layout.hinges.len() / 8) as u32;
            for k in 0..substeps as u32 {
                // (a change that runs every second substep runs on this one)
                let second = (self.ticks + u64::from(k)) % 2 == 1;
                let tried = |bit: u32| self.tries & bit != 0;
                if self.one {
                    pass.set_pipeline(&self.substep);
                    pass.set_bind_group(0, &self.group, &[k * self.stride, 0]);
                    pass.dispatch_workgroups(bodies as u32, 1, 1);
                }
                let own_passes = !self.one;
                if own_passes {
                    pass.set_pipeline(&self.integrate);
                    pass.set_bind_group(0, &self.group, &[k * self.stride, 0]);
                    pass.dispatch_workgroups(groups, 1, 1);
                }
                let first_hinge = self.edge_batches.len() as u32;
                for (pipeline, counts, first, sweeps) in [
                    (&self.edges, &self.edge_batches, 0, self.sweeps),
                    (&self.folds, &self.hinge_batches, first_hinge, 1),
                ] {
                    if !own_passes || (first != 0 && (tried(16) || (tried(2) && !second))) {
                        continue;
                    }
                    pass.set_pipeline(pipeline);
                    for _ in 0..sweeps {
                        for (batch, &count) in counts.iter().enumerate() {
                            let slot = (first + batch as u32) * self.stride;
                            pass.set_bind_group(0, &self.group, &[k * self.stride, slot]);
                            pass.dispatch_workgroups(count.div_ceil(64), 1, 1);
                        }
                    }
                }
                if tried(16) && !(tried(2) && !second) {
                    pass.set_bind_group(0, &self.group, &[k * self.stride, 0]);
                    for _ in 0..self.fold_rounds {
                        pass.set_pipeline(&self.folds_mean[0]);
                        pass.dispatch_workgroups(hinges.div_ceil(64), 1, 1);
                        pass.set_pipeline(&self.folds_mean[1]);
                        pass.dispatch_workgroups(groups, 1, 1);
                    }
                }
                for (index, (pipeline, runs)) in self.passes.iter().enumerate() {
                    if !own_passes {
                        break;
                    }
                    // (among `PASSES`: 1 the edge damping, 2 the largest
                    // move, 3 the stretch limit, 5 the lines)
                    let skipped = match index {
                        1 | 3 => tried(8) || (tried(4) && !second),
                        5 => tried(1) && !second,
                        _ => false,
                    };
                    if index == 3 && tried(8) && !(tried(4) && !second) {
                        pass.set_pipeline(&self.tame);
                        for (batch, &count) in self.edge_batches.iter().enumerate() {
                            let slot = batch as u32 * self.stride;
                            pass.set_bind_group(0, &self.group, &[k * self.stride, slot]);
                            pass.dispatch_workgroups(count.div_ceil(64), 1, 1);
                        }
                    }
                    if skipped {
                        continue;
                    }
                    pass.set_pipeline(pipeline);
                    match runs {
                        Runs::Once => {
                            pass.set_bind_group(0, &self.group, &[k * self.stride, 0]);
                            pass.dispatch_workgroups(groups, 1, 1);
                        }
                        Runs::Triangles if self.mean => {
                            pass.set_bind_group(0, &self.group, &[k * self.stride, 0]);
                            for _ in 0..self.line_rounds {
                                pass.set_pipeline(match tried(64) {
                                    true => &self.lines_points_all,
                                    false => &self.lines_mean[0],
                                });
                                pass.dispatch_workgroups(tris.div_ceil(64), 1, 1);
                                pass.set_pipeline(&self.lines_mean[1]);
                                pass.dispatch_workgroups(groups, 1, 1);
                            }
                        }
                        Runs::Edges | Runs::Triangles => {
                            // (the batches of edges, then of hinges, then of triangles)
                            let (first, counts) = match runs {
                                Runs::Edges => (0, &self.edge_batches),
                                _ => (
                                    self.edge_batches.len() + self.hinge_batches.len(),
                                    &self.tri_batches,
                                ),
                            };
                            if *runs == Runs::Triangles && tried(64) {
                                pass.set_pipeline(&self.lines_points);
                            }
                            for (batch, &count) in counts.iter().enumerate() {
                                let slot = (first + batch) as u32 * self.stride;
                                pass.set_bind_group(0, &self.group, &[k * self.stride, slot]);
                                pass.dispatch_workgroups(count.div_ceil(64), 1, 1);
                            }
                        }
                    }
                }
                if let Some(rest) = &self.substep_self {
                    pass.set_pipeline(rest);
                    pass.set_bind_group(0, &self.group, &[k * self.stride, 0]);
                    pass.dispatch_workgroups(bodies as u32, 1, 1);
                    continue;
                }
                for turn in 0..self.selfs {
                    let slot = (turns + turn % 2) * self.stride;
                    pass.set_bind_group(0, &self.group, &[k * self.stride, slot]);
                    pass.set_pipeline(&self.meet);
                    pass.dispatch_workgroups(met, 1, 1);
                    pass.set_pipeline(&self.apart);
                    pass.dispatch_workgroups(groups, 1, 1);
                }
                pass.set_pipeline(&self.respond);
                let slot = (turns + self.selfs % 2) * self.stride;
                pass.set_bind_group(0, &self.group, &[k * self.stride, slot]);
                pass.dispatch_workgroups(groups, 1, 1);
            }
        }
        let bytes = (particles * 32) as u64;
        encoder.copy_buffer_to_buffer(&self.values, 0, &self.staging, 0, bytes);
        if let Some((set, resolved)) = &self.clock {
            encoder.resolve_query_set(set, 0..2, resolved, 0);
            encoder.copy_buffer_to_buffer(resolved, 0, &self.staging, bytes, 16);
        }
        self.queue.submit([encoder.finish()]);
        let (sender, receiver) = mpsc::channel();
        self.staging
            .map_async(wgpu::MapMode::Read, .., move |result| {
                let _ = sender.send(result);
            });
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: Some(WAIT_LIMIT),
            })
            .map_err(|error| format!("waiting for the graphics card: {error}"))?;
        receiver
            .recv()
            .map_err(|error| format!("reading the particles back: {error}"))?
            .map_err(|error| format!("reading the particles back: {error}"))?;
        {
            let view = self.staging.get_mapped_range(..);
            if self.clock.is_some() {
                let ticks: &[u64] =
                    bytemuck::cast_slice(&view[bytes as usize..bytes as usize + 16]);
                let period = f64::from(self.queue.get_timestamp_period());
                self.busy += ticks[1].saturating_sub(ticks[0]) as f64 * period * 1e-9;
            }
            let read: &[f32] = bytemuck::cast_slice(&view[..bytes as usize]);
            let (places, before) = read.split_at(particles * 4);
            for (place, at) in self.places.iter_mut().zip(places.chunks_exact(4)) {
                *place = Vec3::new(at[0], at[1], at[2]);
            }
            for (place, at) in self.before.iter_mut().zip(before.chunks_exact(4)) {
                *place = Vec3::new(at[0], at[1], at[2]);
            }
        }
        self.staging.unmap();
        self.laps.0 += started.elapsed().as_secs_f64();
        self.laps.1 += 1;
        self.laps.2 += substeps as u64;
        self.ticks += substeps as u64;
        self.last = substeps as u32;
        Ok(())
    }

    /// The steps of a frame as `probe` measures them, in the order of
    /// `probes`.
    pub fn probed(&self) -> Vec<Probed> {
        let particles = self.layout.particle_count;
        let (tris, edges) = self.layout.sizes();
        let mut all = Vec::new();
        let mut one = |name, kind, items, range, runs| {
            all.push(Probed {
                name,
                kind,
                items,
                range,
                runs,
            })
        };
        let [edge_ranges, hinge_ranges, tri_ranges] = &self.ranges;
        one("integrate", 0, particles, (0, 0), 1.0);
        for &range in edge_ranges {
            one("edges", 1, range.1, range, self.sweeps as f32);
        }
        for &range in hinge_ranges {
            one("folds", 2, range.1, range, 1.0);
        }
        one("far-half pull", 3, particles, (0, 0), 1.0);
        let one_sweep = self.tries & 8 != 0;
        let used = |used: bool| if used { 1.0 } else { -1.0 };
        for &range in edge_ranges {
            one("edge damping", 4, range.1, range, used(!one_sweep));
        }
        one("largest move", 5, particles, (0, 0), 1.0);
        for &range in edge_ranges {
            one("stretch limit", 6, range.1, range, used(!one_sweep));
        }
        for &range in edge_ranges {
            one("damping and limit as one", 17, range.1, range, used(one_sweep));
        }
        one("tethers and reach", 7, particles, (0, 0), 1.0);
        let runs = |used: bool| if used { 1.0 } else { -1.0 };
        let points = self.tries & 64 != 0;
        for &range in tri_ranges {
            one("triangles off the body's lines", 8, range.1, range, runs(!self.mean && !points));
        }
        let rounds = self.line_rounds as f32;
        one("the same by the farthest", 15, tris.max(particles), (0, 0), rounds * runs(self.mean && !points));
        for &range in tri_ranges {
            one("the same by seven points", 18, range.1, range, runs(points && !self.mean));
        }
        one("seven points by the farthest", 20, tris.max(particles), (0, 0), rounds * runs(points && self.mean));
        one("lines near the triangles", 16, tris.max(particles), (0, self.last), 0.0);
        one("the lines' ends", 19, self.lines * (self.last + 1), (0, self.last), 0.0);
        one("particles off the body", 9, particles, (0, 0), 1.0);
        // (measured to compare, as if it ran never)
        one("the same, every capsule", 13, particles, (0, 0), -1.0);
        let slots = (SLOTS_APART[0], SLOTS_APART[1]);
        one(
            "the cloth off itself",
            10,
            particles + edges,
            slots,
            self.selfs as f32,
        );
        one(
            "what the cloth can meet",
            14,
            particles.max(tris) + edges,
            (0, 0),
            0.0,
        );
        one("response to the body", 11, particles, slots, 1.0);
        one("crossings of the frame", 12, edges, (0, 0), 0.0);
        // (what a read costs, measured as if it ran never: `reads_at`)
        let reads = [
            (35, "8 reads of nothing", "32 reads of nothing"),
            (30, "8 of four numbers, far apart", "32 of four numbers, far apart"),
            (31, "8 of four numbers, in a row", "32 of four numbers, in a row"),
            (36, "8 of one number of four", "32 of one number of four"),
            (32, "8 of a record of 20 words", "32 of a record of 20 words"),
            (34, "8 of one word, known ahead", "32 of one word, known ahead"),
            (33, "8 of one word, from the last", "32 of one word, from the last"),
            (39, "8 of four, in a small range", "32 of four, in a small range"),
            (37, "8 of four, workgroup, far", "32 of four, workgroup, far"),
            (38, "8 of four, workgroup, in a row", "32 of four, workgroup, in a row"),
        ];
        for (kind, few, many) in reads {
            one(few, kind, particles, (8, 0), -1.0);
            one(many, kind, particles, (32, 0), -1.0);
        }
        all
    }

    /// The graphics card's time for some passes, in microseconds. The
    /// particles' values are put back first. The clock's answer comes one
    /// reading late on Metal, so the passes run `LAPS` times and the first
    /// reading is left out. The shortest of the others is the answer, since
    /// other programs use the graphics card too.
    fn timed(&self, passes: impl Fn(&mut wgpu::ComputePass)) -> Result<f64, String> {
        const LAPS: usize = 5;
        let (set, resolved) = self
            .clock
            .as_ref()
            .ok_or("the graphics card has no clock")?;
        let mut laps = [0.0; LAPS];
        for lap in &mut laps {
            let mut encoder = self.device.create_command_encoder(&Default::default());
            encoder.copy_buffer_to_buffer(&self.backup, 0, &self.values, 0, self.backup.size());
            {
                let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                    label: Some("loose probe"),
                    timestamp_writes: Some(wgpu::ComputePassTimestampWrites {
                        query_set: set,
                        beginning_of_pass_write_index: Some(0),
                        end_of_pass_write_index: Some(1),
                    }),
                });
                passes(&mut pass);
            }
            encoder.resolve_query_set(set, 0..2, resolved, 0);
            encoder.copy_buffer_to_buffer(resolved, 0, &self.staging, 0, 16);
            self.queue.submit([encoder.finish()]);
            self.staging.map_async(wgpu::MapMode::Read, ..16, |_| {});
            self.device
                .poll(wgpu::PollType::Wait {
                    submission_index: None,
                    timeout: Some(WAIT_LIMIT),
                })
                .map_err(|error| format!("waiting for the graphics card: {error}"))?;
            {
                let view = self.staging.get_mapped_range(..16);
                let ticks: &[u64] = bytemuck::cast_slice(&view[..]);
                let period = f64::from(self.queue.get_timestamp_period());
                *lap = ticks[1].saturating_sub(ticks[0]) as f64 * period * 1e-3;
            }
            self.staging.unmap();
        }
        Ok(laps[1..].iter().copied().fold(f64::INFINITY, f64::min))
    }

    /// A measurement after a run: what each step of `probed` costs with
    /// the places of the run's last substep. Each step is solved `steps`
    /// times and once, both as the steps of one pass with a barrier after
    /// each (workgroups of 256 threads) and as passes of its own, as `run`
    /// has them. The difference gives the cost of one more step.
    pub fn probe(&mut self, steps: u32) -> Result<(), String> {
        if self.last == 0 || steps < 2 {
            return Ok(());
        }
        let sub = (self.last - 1) * self.stride;
        let entry = self.probe_entry * self.stride;
        let offsets = [sub, entry];
        let particles = self.layout.particle_count;
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_buffer_to_buffer(&self.values, 0, &self.backup, 0, self.backup.size());
        self.queue.submit([encoder.finish()]);
        let mut found = Vec::new();
        for one in self.probed() {
            let own: Vec<(&wgpu::ComputePipeline, u32)> = match one.kind {
                0 => vec![(&self.integrate, one.items)],
                1 => vec![(&self.edges, one.items)],
                2 => vec![(&self.folds, one.items)],
                3..=9 => vec![(&self.passes[one.kind as usize - 3].0, one.items)],
                10 => vec![(&self.meet, one.items), (&self.apart, particles)],
                14 => vec![(&self.near[0], one.items), (&self.near[1], one.items)],
                15 => vec![(&self.lines_mean[0], one.items), (&self.lines_mean[1], one.items)],
                16 => vec![(&self.near_lines[0], one.items), (&self.near_lines[1], one.items)],
                17 => vec![(&self.tame, one.items)],
                18 => vec![(&self.lines_points, one.items)],
                20 => vec![(&self.lines_points_all, one.items), (&self.lines_mean[1], one.items)],
                19 => vec![(&self.line_ends, one.items)],
                11 => vec![(&self.respond, one.items)],
                13 => vec![(&self.collide_plain, one.items)],
                _ => vec![(&self.tangles, one.items)],
            };
            let mut took = [[0.0; 2]; 2];
            for (at, count) in [(0, steps), (1, 1)] {
                self.queue.write_buffer(
                    &self.batches,
                    u64::from(entry),
                    bytemuck::cast_slice(&[one.range.0, one.range.1, one.kind, count]),
                );
                took[0][at] = self.timed(|pass| {
                    pass.set_pipeline(&self.many);
                    pass.set_bind_group(0, &self.group, &offsets);
                    pass.dispatch_workgroups(one.items.div_ceil(256), 1, 1);
                })?;
                took[1][at] = self.timed(|pass| {
                    pass.set_bind_group(0, &self.group, &offsets);
                    for _ in 0..count {
                        for &(pipeline, items) in &own {
                            pass.set_pipeline(pipeline);
                            pass.dispatch_workgroups(items.div_ceil(64), 1, 1);
                        }
                    }
                })?;
            }
            let more = f64::from(steps - 1);
            found.push([
                (took[0][0] - took[0][1]) / more,
                (took[1][0] - took[1][1]) / more,
            ]);
        }
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_buffer_to_buffer(&self.backup, 0, &self.values, 0, self.backup.size());
        self.queue.submit([encoder.finish()]);
        self.probes.push(found);
        Ok(())
    }
}

/// One step of a frame as `Runner::probe` measures it.
pub struct Probed {
    pub name: &'static str,
    kind: u32,
    /// How many particles, edges, hinges or triangles the step goes over.
    pub items: u32,
    range: (u32, u32),
    /// How often the step runs in a substep, 0 when it runs once a frame,
    /// or less than 0 when the run does not have it.
    pub runs: f32,
}
