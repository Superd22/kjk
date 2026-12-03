//! One body's solvers between frames, stepped on its animated skeleton.

use glam::Vec3;
use loose::{Cloth, Frame, Gusts, Puff, Settings, Solver, Tress};

use crate::model::{KEYS_FAKE, Model, fabric};

/// One body's solvers between frames, in play or in a viewer, and the
/// turns of its loose bones from its last step.
pub struct Wearing {
    pub solver: Option<Solver>,
    pub cloth: Option<Cloth>,
    pub tress: Option<Tress>,
    /// The body model's number of nodes, which its solvers read. The
    /// tress also reads the head's after them.
    nodes: usize,
    /// The rest frames of the head model's root and nodes, for a body
    /// listed without them.
    head_rest: Vec<Frame>,
    bones: Vec<(usize, Frame)>,
    hoods: Vec<(usize, Frame)>,
    locals: Vec<Frame>,
    /// Each node's frame as the clips pose it, before the solvers.
    clip: Vec<Frame>,
    turns: Vec<(usize, Frame)>,
    substeps: u32,
    reset: bool,
    wind: Vec3,
    gusts: Gusts,
    /// The graphics card that runs the cloth's substeps, when one does
    /// (`Wearing::on_gpu`).
    pub gpu: Option<Gpu>,
}

/// A body's cloth on a graphics card. The runner solves `copies` bodies
/// that all move as this one, to measure what a crowd costs.
pub struct Gpu {
    pub runner: crate::gpu::Runner,
    inputs: loose::gpu::Inputs,
    copies: usize,
    /// How often `Runner::probe` solves each step after every 60th frame,
    /// or 0 for no measurement (`probe=100`).
    probe: u32,
    frames: u64,
    /// Whether each frame is also solved by the processor from the same
    /// start, to compare the two (`check=1`), and what the comparison
    /// found: the frames, the sum of the mean distances between the two
    /// (metres), and the largest distance with its frame and particle.
    check: bool,
    pub differed: (u64, f64, f32, u64, usize),
    /// The seconds the processor spent on the cloth around the graphics
    /// card's run: before it (`Cloth::begin`) and after it
    /// (`Cloth::finish`).
    pub around: f64,
    /// `Runner::busy` when the passes' cost was last written to the log.
    logged: f64,
}

impl Wearing {
    pub fn new(model: &Model) -> Wearing {
        Wearing {
            solver: model.solver.clone(),
            cloth: (model.sheet.as_ref())
                .map(|sheet| Cloth::new(sheet.pattern.clone(), fabric(), Settings::default())),
            tress: (model.hair.as_ref()).map(|hair| Tress::new(hair.tresses.clone())),
            nodes: model.nodes,
            head_rest: (model.hair.as_ref()).map_or(Vec::new(), |hair| hair.head_rest.clone()),
            bones: model.bones.clone(),
            hoods: model.hoods.clone(),
            locals: Vec::new(),
            clip: Vec::new(),
            turns: Vec::new(),
            substeps: 0,
            reset: false,
            wind: Vec3::ZERO,
            gusts: Gusts::default(),
            gpu: None,
        }
    }

    /// Runs the cloth's substeps on a graphics card from now on, as `spec`
    /// says: `copies=27` solves that many bodies at once, `self=2` solves
    /// the cloth's own collision twice in a substep (0 for never), and
    /// `relax=1.2` sets the share of the mean of its meetings that a
    /// particle takes each time. A body without cloth is left as
    /// it is.
    pub fn on_gpu(&mut self, spec: &str) -> Result<(), String> {
        let Some(cloth) = &self.cloth else {
            return Ok(());
        };
        let (mut copies, mut relax, mut selfs, mut check) = (1usize, 1.0f32, 3u32, false);
        let (mut sweeps, mut probe, mut mean) = (2u32, 0u32, false);
        // (the edge damping and the stretch limit as one pass for each batch
        // of edges, and three rounds of the cloth's own collision: David
        // passed their look on 3 December 2026)
        let (mut tries, mut fold_relax, mut rounds, mut one) = (8u32, 1.0f32, 1u32, false);
        let mut folds = 1u32;
        for pair in spec.split(',') {
            match pair.split_once('=') {
                Some(("copies", value)) => copies = value.parse().map_err(|_| pair.to_string())?,
                Some(("relax", value)) => relax = value.parse().map_err(|_| pair.to_string())?,
                Some(("self", value)) => selfs = value.parse().map_err(|_| pair.to_string())?,
                Some(("check", value)) => check = value != "0",
                Some(("edges", value)) => sweeps = value.parse().map_err(|_| pair.to_string())?,
                Some(("probe", value)) => probe = value.parse().map_err(|_| pair.to_string())?,
                Some(("mean", value)) => mean = value != "0",
                Some(("try", value)) => tries = value.parse().map_err(|_| pair.to_string())?,
                Some(("lines", value)) => rounds = value.parse().map_err(|_| pair.to_string())?,
                Some(("one", value)) => one = value != "0",
                Some(("folds", value)) => folds = value.parse().map_err(|_| pair.to_string())?,
                Some(("foldrelax", value)) => {
                    fold_relax = value.parse().map_err(|_| pair.to_string())?
                }
                _ => {}
            }
        }
        let patterns = vec![cloth.pattern(); copies.max(1)];
        let runner = crate::gpu::Runner::new(
            &patterns,
            cloth.fabric(),
            cloth.settings(),
            (relax, selfs, sweeps, mean),
            (tries, fold_relax, rounds, folds),
            one,
        )?;
        self.gpu = Some(Gpu {
            runner,
            inputs: loose::gpu::Inputs::default(),
            copies: copies.max(1),
            probe,
            frames: 0,
            check,
            differed: (0, 0.0, 0.0, 0, 0),
            around: 0.0,
            logged: 0.0,
        });
        if let Some(gpu) = &self.gpu {
            tracing::info!("the cloth's substeps run on {}", gpu.runner.name);
        }
        Ok(())
    }

    /// One step of `seconds` of game time. With `None`, the points go back
    /// to their target pose instead. `model` is the model's place in the
    /// world, `floor` the floor's height, and `risen` how far the body
    /// stepped up or down stairs since the last step (metres,
    /// `loose::Cloth::rise`). `nodes` are the body's nodes,
    /// such as their entities in play, and `local` reads one's animated
    /// frame. The turns (`turns`) name each node by its place in `nodes`.
    ///
    /// The clips still key the bones the solvers move. Nearly all of those
    /// keys only imitate physics, so the solvers read each moved bone at
    /// its rest frame under its animated parent, which is its target.
    pub fn step<N: Copy>(
        &mut self,
        seconds: Option<f32>,
        (model, floor, risen): (Frame, Option<f32>, f32),
        nodes: &[N],
        local: impl Fn(N) -> Option<Frame>,
    ) {
        self.locals.clear();
        (self.locals).extend(
            nodes
                .iter()
                .map(|&node| local(node).unwrap_or(Frame::IDENTITY)),
        );
        let listed = self.locals.len().saturating_sub(self.nodes);
        self.locals.truncate(self.nodes + self.head_rest.len());
        (self.locals).extend(self.head_rest.iter().skip(listed).copied());
        self.clip.clone_from(&self.locals);
        at_rest(&self.bones, &mut self.locals);
        let turned = (self.hoods.iter())
            .filter_map(|&(node, rest)| {
                Some(rest.rotation.angle_between(self.clip.get(node)?.rotation))
            })
            .fold(0.0, f32::max)
            .to_degrees();
        let t =
            ((turned - KEYS_FAKE) / (asset_ja::loose::FLOURISH_TURN - KEYS_FAKE)).clamp(0.0, 1.0);
        let keyed = t * t * (3.0 - 2.0 * t);
        for &(node, rest) in &self.hoods {
            if let (Some(local), Some(clip)) = (self.locals.get_mut(node), self.clip.get(node)) {
                *local = Frame::new(
                    rest.translation.lerp(clip.translation, keyed),
                    rest.rotation.slerp(clip.rotation, keyed),
                );
            }
        }
        self.solve(seconds, (model, floor, risen));
        self.turns.clear();
        let locals = &self.locals;
        self.turns.extend(
            (self.bones.iter())
                .filter(|&&(node, _)| node < nodes.len())
                .filter_map(|&(node, _)| Some((node, *locals.get(node)?))),
        );
    }

    /// The area's wind at the body after `seconds` more of game time (metres
    /// per second, game space), eased in over `WIND_EASING`. The area's
    /// gusts change from one whole metre to the next, so a running body
    /// would otherwise meet a new gust about five times a second. With
    /// `None`, as after a reset, the body meets `wind` at once. Every solver
    /// of the body starts the step from the body's gusts, so they meet the
    /// same gusts at the same point. After a hitch longer than the solvers'
    /// longest step, the gusts move on only as far as the solvers did.
    pub fn blow(&mut self, wind: Vec3, seconds: Option<f32>) {
        let eased = match seconds {
            Some(seconds) => self
                .wind
                .lerp(wind, 1.0 - (-seconds.max(0.0) / WIND_EASING).exp()),
            None => wind,
        };
        self.set_wind(eased);
        if let Some(solver) = &mut self.solver {
            solver.set_gusts(self.gusts);
        }
        if let Some(cloth) = &mut self.cloth {
            cloth.set_gusts(self.gusts);
        }
        if let Some(tress) = &mut self.tress {
            tress.set_gusts(self.gusts);
        }
        let longest = (self.solver.as_ref().map(Solver::longest))
            .or(self.cloth.as_ref().map(Cloth::longest))
            .or(self.tress.as_ref().map(Tress::longest))
            .unwrap_or(f32::MAX);
        self.gusts
            .advance(eased, seconds.unwrap_or(0.0).clamp(0.0, longest));
    }

    /// Each node's frame in its parent's after the last step: the body
    /// model's, then the head model's root and nodes when its hair is on
    /// them.
    pub fn locals(&self) -> &[Frame] {
        &self.locals
    }

    /// Each of the body model's nodes' frames in its parent's after the last
    /// step, without the head's.
    pub fn body_locals(&self) -> &[Frame] {
        &self.locals[..self.nodes.min(self.locals.len())]
    }

    /// The wind the body meets now, eased (`blow`).
    pub fn wind(&self) -> Vec3 {
        self.wind
    }

    /// The wind blowing through the world for the next steps (metres per
    /// second, game space), as `loose::Cloth::set_wind`.
    pub fn set_wind(&mut self, wind: Vec3) {
        self.wind = wind;
        if let Some(solver) = &mut self.solver {
            solver.set_wind(wind);
        }
        if let Some(cloth) = &mut self.cloth {
            cloth.set_wind(wind);
        }
        if let Some(tress) = &mut self.tress {
            tress.set_wind(wind);
        }
    }

    /// The puffs of air near the body for the next steps (game space), as
    /// `loose::Cloth::set_puffs`.
    pub fn set_puffs(&mut self, puffs: &[Puff]) {
        if let Some(solver) = &mut self.solver {
            solver.set_puffs(puffs);
        }
        if let Some(cloth) = &mut self.cloth {
            cloth.set_puffs(puffs);
        }
        if let Some(tress) = &mut self.tress {
            tress.set_puffs(puffs);
        }
    }

    /// Steps both solvers on `self.locals`.
    fn solve(&mut self, seconds: Option<f32>, (model, floor, risen): (Frame, Option<f32>, f32)) {
        self.substeps = 0;
        self.reset = false;
        if let Some(solver) = &mut self.solver {
            if seconds.is_none() {
                solver.reset();
            }
            solver.rise(risen);
            let body = &self.locals[..self.nodes.min(self.locals.len())];
            let step = solver.step(seconds.unwrap_or(0.0), model, body, floor);
            self.substeps = step.substeps;
            self.reset = step.reset;
            for &(node, turn) in step.turns {
                if let Some(local) = self.locals.get_mut(node) {
                    local.rotation = turn;
                }
            }
        }
        if let Some(cloth) = &mut self.cloth {
            if seconds.is_none() {
                cloth.reset();
            }
            cloth.rise(risen);
            let body = &self.locals[..self.nodes.min(self.locals.len())];
            let step = match &mut self.gpu {
                Some(gpu) => {
                    let mut twin = gpu.check.then(|| {
                        let mut twin = cloth.clone();
                        twin.set_state(gpu.runner.places(0), gpu.runner.before(0));
                        twin
                    });
                    let started = std::time::Instant::now();
                    cloth.begin(seconds.unwrap_or(0.0), model, body, floor, &mut gpu.inputs);
                    gpu.around += started.elapsed().as_secs_f64();
                    let inputs = vec![&gpu.inputs; gpu.copies];
                    if let Err(why) = gpu.runner.run(&inputs) {
                        tracing::error!("the cloth on the graphics card: {why}");
                    }
                    gpu.frames += 1;
                    if gpu.frames % 300 == 0 {
                        tracing::info!(
                            "the cloth's passes took {:.0} µs a frame on the graphics card over the last 300 frames",
                            (gpu.runner.busy - gpu.logged) * 1e6 / 300.0
                        );
                        gpu.logged = gpu.runner.busy;
                    }
                    if gpu.probe > 0
                        && gpu.inputs.substeps > 0
                        && gpu.frames % 60 == 0
                        && let Err(why) = gpu.runner.probe(gpu.probe)
                    {
                        eprintln!("the measurement on the graphics card: {why}");
                    }
                    if let Some(twin) = &mut twin
                        && gpu.inputs.substeps > 0
                    {
                        twin.step(seconds.unwrap_or(0.0), model, body, floor);
                        let (theirs, _) = twin.state();
                        let ours = gpu.runner.places(0);
                        let far: Vec<f32> = (theirs.iter().zip(ours))
                            .map(|(a, b)| a.distance(*b))
                            .collect();
                        let mean = far.iter().sum::<f32>() / far.len().max(1) as f32;
                        let (worst, most) =
                            (far.iter().copied().enumerate()).fold((0, 0.0), |best, one| {
                                if one.1 > best.1 { one } else { best }
                            });
                        gpu.differed.0 += 1;
                        gpu.differed.1 += f64::from(mean);
                        if most > gpu.differed.2 {
                            (gpu.differed.2, gpu.differed.3, gpu.differed.4) =
                                (most, gpu.differed.0, worst);
                        }
                    }
                    let started = std::time::Instant::now();
                    let step = cloth.finish(gpu.runner.places(0));
                    gpu.around += started.elapsed().as_secs_f64();
                    step
                }
                None => cloth.step(seconds.unwrap_or(0.0), model, body, floor),
            };
            self.substeps = self.substeps.max(step.substeps);
            self.reset |= step.reset;
        }
        if let Some(tress) = &mut self.tress {
            if seconds.is_none() {
                tress.reset();
            }
            tress.rise(risen);
            let (substeps, reset) = tress.step(seconds.unwrap_or(0.0), model, &self.locals, floor);
            self.substeps = self.substeps.max(substeps);
            self.reset |= reset;
        }
    }

    /// One step as `step`, on `locals` already read, for the replay. The
    /// moved bones of `locals` take their solved frames.
    pub fn step_locals(
        &mut self,
        seconds: Option<f32>,
        ground: (Frame, Option<f32>, f32),
        locals: &mut Vec<Frame>,
    ) {
        std::mem::swap(&mut self.locals, locals);
        at_rest(&self.bones, &mut self.locals);
        self.solve(seconds, ground);
        std::mem::swap(&mut self.locals, locals);
    }

    /// The sheet's drawn vertices `weight` of the way from the clips' skin
    /// to the cloth, for a body that blends between them.
    pub fn blend_drawn(&mut self, model: Frame, weight: f32) {
        if let Some(cloth) = &mut self.cloth {
            cloth.blend_drawn(model, &self.clip[..self.nodes.min(self.clip.len())], weight);
        }
    }

    /// Each loose bone's node and its new local frame: its solved turn, or
    /// its target when the strand solver does not turn it, and its rest
    /// frame when a sheet carries it.
    pub fn turns(&self) -> &[(usize, Frame)] {
        &self.turns
    }

    pub fn points(&self) -> usize {
        self.solver.as_ref().map_or(0, Solver::len)
            + self.tress.as_ref().map_or(0, Tress::len)
            + self
                .cloth
                .as_ref()
                .map_or(0, |cloth| cloth.pattern().particles())
    }

    pub fn substeps(&self) -> u32 {
        self.substeps
    }

    pub fn reset(&self) -> bool {
        self.reset
    }

    pub fn rate(&self) -> f32 {
        (self.solver.as_ref().map(Solver::rate))
            .or(self.cloth.as_ref().map(Cloth::rate))
            .or(self.tress.as_ref().map(Tress::rate))
            .unwrap_or(FULL_RATE)
    }

    pub fn set_rate(&mut self, rate: f32) {
        if let Some(solver) = &mut self.solver {
            solver.set_rate(rate);
        }
        if let Some(cloth) = &mut self.cloth {
            cloth.set_rate(rate);
        }
        if let Some(tress) = &mut self.tress {
            tress.set_rate(rate);
        }
    }
}

/// Each bone the solver moves, of `bones`, set to its rest frame in
/// `locals`, each node's animated frame in its parent's. The clips still
/// key those bones, and nearly all of their keys only imitate physics.
pub fn at_rest(bones: &[(usize, Frame)], locals: &mut [Frame]) {
    for &(node, rest) in bones {
        if let Some(local) = locals.get_mut(node) {
            *local = rest;
        }
    }
}

/// The solver's full substeps per second (`loose::Settings::rate`).
pub const FULL_RATE: f32 = 240.0;

/// How long a body takes to meet most of a change in the area's wind
/// (seconds, `Wearing::blow`).
const WIND_EASING: f32 = 0.4;
