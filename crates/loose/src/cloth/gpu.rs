//! The cloth's substeps laid out for a graphics card. It is a prototype
//! (`docs/research/2026-12-02-loose-parts-v3-gpu.md`).
//!
//! The processor still does what a body needs once a frame: it skins the
//! particles' targets, poses the capsules, and slides the pinned particles
//! out of the thighs (`Cloth::begin`). The graphics card runs the substeps
//! of every body at once (`SHADER`), on what `Layout` holds of each body's
//! pattern. The processor then reads the particles back and places the
//! drawn mesh (`Cloth::finish`).
//!
//! Every list here is made of 32-bit words, as the shader's structures lay
//! them out, so that whoever owns the graphics card's device copies them
//! without knowing what they hold.

use super::*;

/// The substep's passes, in WGSL. Its entry points are `PASSES`, after
/// `TANGLES` once a frame.
pub const SHADER: &str = include_str!("cloth.wgsl");
/// The pass that runs once a frame, before the substeps.
pub const TANGLES: &str = "tangles";
/// The first pass of a substep.
pub const INTEGRATE: &str = "integrate";
/// The passes that follow it once for each batch of edges, then once for
/// each batch of hinges (`Layout::batches`). No two edges of a batch share
/// a particle, and no two hinges do, so a batch is solved at once and each
/// batch starts from what the batch before left, as the processor's pass
/// over the edges does.
pub const EDGES: &str = "edges_pass";
pub const FOLDS: &str = "folds_pass";
/// The passes that follow: each is run once (`Once`), or once for each
/// batch of edges (`Edges`).
pub const PASSES: [(&str, Runs); 7] = [
    ("settle", Runs::Once),
    ("damp_pass", Runs::Edges),
    ("clamp_pass", Runs::Once),
    ("stretch_pass", Runs::Edges),
    ("limit", Runs::Once),
    ("lines_pass", Runs::Triangles),
    ("collide", Runs::Once),
];
/// The pass that runs before `TANGLES`.
pub const TANGLES_CLEAR: &str = "tangles_clear";
/// The two passes of the cloth's own collision, run one after the other as
/// often as it is solved in a substep. They read one of `SLOTS_APART` and
/// `APART` writes the other, in turn, starting from the first: the batch
/// they are given holds the slot they read as its first entry and the slot
/// `APART` writes as its count.
pub const MEET: &str = "meet_pass";
/// The two passes that find, once a frame, what each particle and each
/// edge can meet. They are given the slot of the places to go by as a
/// batch's first entry.
pub const NEAR: [&str; 2] = ["bounds_pass", "near_pass"];
/// The triangles off the body's lines in two passes, in place of one
/// pass for each batch of triangles: every triangle asks, then every
/// particle moves as the triangle that asks the most of it says.
pub const LINES_MEAN: [&str; 2] = ["lines_mean", "lines_apply"];
/// The two passes that find, once a frame, which of the body's lines each
/// triangle can come near. They are given the frame's substeps as a
/// batch's count.
pub const NEAR_LINES: [&str; 2] = ["ends_pass", "near_lines"];
/// The pass that works out, once a frame before `NEAR_LINES`, the two ends
/// of every line for every set of capsules of the frame. It is given the
/// frame's substeps as a batch's count.
pub const LINE_ENDS: &str = "line_ends";
/// The triangles off the body's lines a cheaper way, in place of
/// `lines_pass` (`KJK_LOOSE_GPU=try=64`): a line moves the nearest of seven
/// points of a triangle, as it would move a particle.
pub const LINES_POINTS: &str = "lines_points";
/// The same for all triangles at once, in place of the first pass of
/// `LINES_MEAN`.
pub const LINES_POINTS_ALL: &str = "lines_points_all";
/// Changes that are being tried (`KJK_LOOSE_GPU=try=`): the folds by the
/// mean in two passes, and the edge damping with the stretch limit as one
/// pass for each batch of edges.
pub const FOLDS_MEAN: [&str; 2] = ["folds_mean", "folds_apply"];
pub const TAME: &str = "tame_pass";
/// How many entries of the shader's `LISTS` each particle and each edge
/// has.
pub const LIST_WORDS: usize = 16;
pub const APART: &str = "apart_pass";
pub const SLOTS_APART: [u32; 2] = [8, 5];
/// The last pass of a substep. The batch it is given holds the slot it
/// reads as its first entry.
pub const RESPOND: &str = "respond";
/// One step solved many times in one pass with a barrier after each time,
/// for the measurement `Runner::probe`.
pub const MANY: &str = "many";
/// A body's whole substep up to its collision with the body as one pass
/// (`KJK_LOOSE_GPU=one=1`), in place of `INTEGRATE`, `EDGES`, `FOLDS` and
/// `PASSES`. Each workgroup of `SUBSTEP_THREADS` threads takes one body.
pub const SUBSTEP: &str = "substep";
pub const SUBSTEP_THREADS: u32 = 256;
/// The rest of a substep as one pass, after `SUBSTEP`: the cloth's own
/// collision and the response to the body, in place of `MEET`, `APART` and
/// `RESPOND`. Each workgroup of `SELF_THREADS` threads takes one body.
pub const SUBSTEP_SELF: &str = "substep_self";
pub const SELF_THREADS: u32 = 1024;
/// The body collision that looks at every capsule of a particle, for
/// `Runner::probe` to compare.
pub const COLLIDE_PLAIN: &str = "collide_plain";

/// How often a pass runs in a substep: once, or once for each batch of
/// edges or of triangles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Runs {
    Once,
    Edges,
    Triangles,
}
/// How many capsules a body has room for.
pub const CAPSULES: usize = 16;
/// How many values the shader keeps for each particle (`D`).
pub const SLOTS: usize = 14;
/// The slots of `D` that hold the particles' places and their places a
/// substep before.
pub const SLOT_PLACES: usize = 0;
pub const SLOT_BEFORE: usize = 1;
/// The slots of `D` that hold the skinned places of the frame before and
/// of this frame.
pub const SLOT_TARGETS_WAS: usize = 12;
pub const SLOT_TARGETS: usize = 13;
/// The words of one substep of one body (`Step` in the shader).
pub const STEP_WORDS: usize = 32;
/// The words of one capsule (`Capsule` in the shader).
pub const CAPSULE_WORDS: usize = 16;

const NONE: u32 = u32::MAX;

/// The patterns of every body that the graphics card solves, one after
/// another, as the shader reads them.
#[derive(Debug, Clone, Default)]
pub struct Layout {
    pub bodies: Vec<u32>,
    pub particles: Vec<u32>,
    pub edge_refs: Vec<u32>,
    pub edges: Vec<u32>,
    pub hinges: Vec<u32>,
    pub hinge_refs: Vec<u32>,
    pub tris: Vec<u32>,
    pub tri_refs: Vec<u32>,
    pub contacts: Vec<u32>,
    pub lines: Vec<u32>,
    pub parts: Vec<u32>,
    pub shapes: Vec<u32>,
    /// The edges of each batch, then the hinges of each batch.
    edge_batches: Vec<Vec<u32>>,
    hinge_batches: Vec<Vec<u32>>,
    tri_batches: Vec<Vec<u32>>,
    /// Each body's first hinge and how many it has.
    hinge_ranges: Vec<(u32, u32)>,
    /// How many particles and pinned particles all the bodies have.
    pub particle_count: u32,
    pub pin_count: u32,
}

/// Where one body lies in a `Layout`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    pub body: u32,
    pub particles: (u32, u32),
    pub pins: (u32, u32),
}

/// The batch of each of `items`, the particles that an edge or a hinge
/// moves, among `count` particles. Each takes the first batch that holds
/// none of its particles yet, so no two of a batch share a particle.
pub(super) fn batch_of_each(count: usize, items: impl Iterator<Item = Vec<u32>>) -> Vec<usize> {
    let mut taken: Vec<u64> = vec![0; count];
    items
        .map(|corners| {
            let used = (corners.iter()).fold(0u64, |used, &k| used | taken[k as usize]);
            let batch = (!used).trailing_zeros().min(63);
            for &k in &corners {
                taken[k as usize] |= 1 << batch;
            }
            batch as usize
        })
        .collect()
}

fn bits(value: f32) -> u32 {
    value.to_bits()
}

impl Layout {
    /// How many triangles and edges all the bodies have.
    pub fn sizes(&self) -> (u32, u32) {
        ((self.tris.len() / 8) as u32, (self.edges.len() / 4) as u32)
    }

    /// How many bodies it holds.
    pub fn body_count(&self) -> u32 {
        (self.bodies.len() / 8) as u32
    }

    /// The fabric and the settings as the shader's `Globals`.
    pub fn globals(&self, fabric: &Fabric, settings: &Settings, relax: f32) -> Vec<u32> {
        vec![
            self.particle_count,
            self.body_count(),
            self.pin_count,
            crate::switches::value_or("skip", 0.0) as u32,
            bits(fabric.stretch),
            bits(fabric.most_stretch),
            bits(fabric.bend),
            bits(fabric.damping),
            bits(fabric.edge_damping),
            bits(fabric.inertia),
            bits(fabric.aero),
            bits(fabric.thickness),
            bits(fabric.fold),
            bits(fabric.self_friction),
            bits(fabric.untangle),
            bits(fabric.along),
            bits(settings.max_step),
            bits(FRICTION),
            bits(relax),
            bits(crate::switches::value_or("edge", -1e-5)),
            (self.tris.len() / 8) as u32,
            (self.edges.len() / 4) as u32,
            0,
            0,
            self.edge_batches.len() as u32,
            self.hinge_batches.len() as u32,
            self.tri_batches.len() as u32,
            0,
            0,
            0,
            0,
            0,
        ]
    }

    /// Where each body's share of each batch lies in the order of
    /// `batches`: its first entry and how many it has. A body's batches
    /// follow one another, those of edges, then of hinges, then of
    /// triangles. Also the most particles, or edges, hinges or triangles of
    /// one batch, that a body has: `SUBSTEP` gives a body that many threads.
    pub fn body_batches(&self) -> (Vec<u32>, u32) {
        let bodies = self.body_count() as usize;
        let mut table = Vec::new();
        let mut most = 0;
        for body in 0..bodies {
            let words = &self.bodies[body * 8..body * 8 + 8];
            let ranges = [
                (words[2], words[3]),
                self.hinge_ranges[body],
                (words[4], words[5]),
            ];
            most = most.max(words[1]).max(words[5]);
            let mut first = 0u32;
            let mut starts = Vec::new();
            for batches in [&self.edge_batches, &self.hinge_batches, &self.tri_batches] {
                starts.push(first);
                first += batches.iter().map(|batch| batch.len() as u32).sum::<u32>();
            }
            for (kind, batches) in [&self.edge_batches, &self.hinge_batches, &self.tri_batches]
                .into_iter()
                .enumerate()
            {
                let (from, count) = ranges[kind];
                let mut at = starts[kind];
                for batch in batches {
                    let before = batch.iter().filter(|&&item| item < from).count() as u32;
                    let own = (batch.iter())
                        .filter(|&&item| item >= from && item < from + count)
                        .count() as u32;
                    table.extend([at + before, own]);
                    most = most.max(own);
                    at += batch.len() as u32;
                }
            }
        }
        (table, most)
    }

    /// The edges, the hinges and the triangles in the order of their
    /// batches, and where each batch of edges, of hinges and of triangles
    /// lies in that list: its first entry and how many it has.
    pub fn batches(&self) -> (Vec<u32>, [Vec<(u32, u32)>; 3]) {
        let mut order = Vec::new();
        let mut ranges = |batches: &[Vec<u32>]| -> Vec<(u32, u32)> {
            (batches.iter())
                .map(|batch| {
                    let first = order.len() as u32;
                    order.extend(batch);
                    (first, batch.len() as u32)
                })
                .collect()
        };
        let edges = ranges(&self.edge_batches);
        let hinges = ranges(&self.hinge_batches);
        let tris = ranges(&self.tri_batches);
        (order, [edges, hinges, tris])
    }

    /// One more body, which wears `pattern`. `None` when the body has more
    /// capsules than the shader has room for.
    pub fn add(&mut self, pattern: &Pattern) -> Option<Placed> {
        let parts = &pattern.body.parts;
        if parts.len() > CAPSULES {
            return None;
        }
        let count = pattern.places.len();
        let body = self.body_count();
        let first = self.particle_count;
        let first_edge = (self.edges.len() / 4) as u32;
        let first_hinge = (self.hinges.len() / 8) as u32;
        let first_tri = (self.tris.len() / 8) as u32;
        let first_part = (self.parts.len() / 16) as u32;
        let first_line = (self.lines.len() / 8) as u32;
        let first_pin = self.pin_count;

        for part in 0..parts.len() {
            let p = &parts[part];
            let mut flags = 0;
            flags |= u32::from(p.trunk);
            flags |= u32::from(p.head) << 1;
            flags |= u32::from(p.leg) << 2;
            flags |= u32::from(pattern.body.lower_leg(part)) << 3;
            flags |= u32::from(p.shape.is_some()) << 4;
            let axis = p.ends[1] - p.ends[0];
            let across = p.shape.map_or([Vec3::ZERO; 2], |shape| shape.across);
            self.parts
                .extend([flags, (self.shapes.len() / 128) as u32, 0, 0]);
            for v in [axis, across[0], across[1]] {
                self.parts.extend([bits(v.x), bits(v.y), bits(v.z), 0]);
            }
            if let Some(shape) = &p.shape {
                self.shapes
                    .extend(shape.radii.iter().flatten().map(|&r| bits(r)));
            }
        }
        for line in &pattern.lines {
            self.lines.extend([
                line.ends[0].0 as u32,
                line.ends[0].1 as u32,
                line.ends[1].0 as u32,
                line.ends[1].1 as u32,
                bits(line.radii[0]),
                body,
                bits(line.bare),
                line.capsule as u32,
            ]);
        }

        let batches = batch_of_each(count, pattern.edges.iter().map(|e| vec![e.a, e.b]));
        for (index, batch) in batches.into_iter().enumerate() {
            if self.edge_batches.len() <= batch {
                self.edge_batches.resize(batch + 1, Vec::new());
            }
            self.edge_batches[batch].push(first_edge + index as u32);
        }
        let batches = batch_of_each(count, pattern.bends.iter().map(|h| h.corners.to_vec()));
        for (index, batch) in batches.into_iter().enumerate() {
            if self.hinge_batches.len() <= batch {
                self.hinge_batches.resize(batch + 1, Vec::new());
            }
            self.hinge_batches[batch].push(first_hinge + index as u32);
        }
        let batches = batch_of_each(count, pattern.triangles.iter().map(|t| t.to_vec()));
        for (index, batch) in batches.into_iter().enumerate() {
            if self.tri_batches.len() <= batch {
                self.tri_batches.resize(batch + 1, Vec::new());
            }
            self.tri_batches[batch].push(first_tri + index as u32);
        }
        let mut edges_of: Vec<Vec<[u32; 4]>> = vec![Vec::new(); count];
        for (index, edge) in pattern.edges.iter().enumerate() {
            let apart = u32::from(pattern.edges_apart[index]);
            let global = first_edge + index as u32;
            self.edges
                .extend([first + edge.a, first + edge.b, bits(edge.rest), apart]);
            edges_of[edge.a as usize].push([first + edge.b, bits(edge.rest), global, apart]);
            edges_of[edge.b as usize].push([first + edge.a, bits(edge.rest), global, apart]);
        }
        let mut hinges_of: Vec<Vec<[u32; 2]>> = vec![Vec::new(); count];
        for (index, hinge) in pattern.bends.iter().enumerate() {
            self.hinges.extend(hinge.corners.map(|k| first + k));
            self.hinges
                .extend([bits(hinge.rest), bits(hinge.shape), bits(hinge.damping), 0]);
            for (slot, &corner) in hinge.corners.iter().enumerate() {
                hinges_of[corner as usize].push([first_hinge + index as u32, slot as u32]);
            }
        }
        let mut tris_of: Vec<Vec<[u32; 2]>> = vec![Vec::new(); count];
        for (index, corners) in pattern.triangles.iter().enumerate() {
            let faces = &pattern.faces[index];
            let first_face = (self.contacts.len() / 8) as u32;
            for face in faces {
                let line = &pattern.lines[face.capsule];
                let axis = line.ends == [(line.capsule, 0), (line.capsule, 1)];
                let shaped = axis && parts[line.capsule].shape.is_some();
                self.contacts.extend([
                    first_line + face.capsule as u32,
                    bits(face.radius),
                    bits(face.bare),
                    u32::from(shaped) | (line.capsule as u32) << 8,
                    0,
                    0,
                    0,
                    0,
                ]);
            }
            self.tris.extend(corners.map(|k| first + k));
            let free = |corner: usize| u32::from(pattern.weights[corners[corner] as usize] > 0.0);
            self.tris.extend([
                u32::from(pattern.faces_one_sided[index]) | free(0) << 1 | free(1) << 2 | free(2) << 3,
                first_face,
                faces.len() as u32,
                body,
                0,
            ]);
            for (slot, &corner) in corners.iter().enumerate() {
                tris_of[corner as usize].push([first_tri + index as u32, slot as u32]);
            }
        }
        let mut roots = vec![(NONE, 0.0f32); count];
        for tether in &pattern.tethers {
            roots[tether.b as usize] = (first + tether.a, tether.rest);
        }
        let unpushed: Vec<bool> = {
            let mut list = vec![false; count];
            for &k in &pattern.unpushed {
                list[k as usize] = true;
            }
            list
        };
        let mut pins = 0;
        for index in 0..count {
            let is_free = pattern.weights[index] > 0.0;
            let mut flags = u32::from(is_free);
            flags |= u32::from(pattern.one_sided[index]) << 1;
            flags |= u32::from(unpushed[index]) << 2;
            let pin = match is_free {
                true => NONE,
                false => {
                    pins += 1;
                    first_pin + pins - 1
                }
            };
            let hang = pattern.hangs[index];
            let reach = match hang < 1.0 {
                true => pattern.paths[index] * hang / (1.0 - hang),
                false => -1.0,
            };
            let lists = [
                (self.edge_refs.len() / 4, edges_of[index].len()),
                (self.hinge_refs.len() / 2, hinges_of[index].len()),
                (self.tri_refs.len() / 2, tris_of[index].len()),
                (
                    self.contacts.len() / 8,
                    pattern.collision.contacts[index].len(),
                ),
            ];
            self.edge_refs.extend(edges_of[index].iter().flatten());
            self.hinge_refs.extend(hinges_of[index].iter().flatten());
            self.tri_refs.extend(tris_of[index].iter().flatten());
            let sides = &pattern.sides[index];
            for (contact, side) in pattern.collision.contacts[index].iter().zip(sides) {
                let way = side.unwrap_or(Vec3::ZERO);
                let part = &parts[contact.capsule];
                let reach = match part.shape {
                    Some(_) => {
                        contact.radius.max(contact.bare).max(part.radius) + crate::body::FIT_MOST
                    }
                    None => contact.radius,
                };
                self.contacts.extend([
                    contact.capsule as u32,
                    bits(contact.radius),
                    bits(contact.bare),
                    u32::from(side.is_some()),
                    bits(way.x),
                    bits(way.y),
                    bits(way.z),
                    bits(reach),
                ]);
            }
            let stop = pattern.collision.backstops[index];
            self.particles.extend([
                body,
                flags,
                pin,
                roots[index].0,
                bits(roots[index].1),
                bits(pattern.lifts[index]),
                bits(pattern.floor_drops[index]),
                bits(reach),
            ]);
            for (start, len) in lists {
                self.particles.extend([start as u32, len as u32]);
            }
            self.particles.extend([
                stop.map_or(NONE, |stop| stop.capsule as u32),
                bits(stop.map_or(0.0, |stop| stop.radius)),
                bits(stop.map_or(0.0, |stop| stop.bare)),
                0,
            ]);
        }
        self.hinge_ranges
            .push((first_hinge, pattern.bends.len() as u32));
        self.bodies.extend([
            first,
            count as u32,
            first_edge,
            pattern.edges.len() as u32,
            first_tri,
            pattern.triangles.len() as u32,
            first_part,
            first_pin,
        ]);
        self.particle_count += count as u32;
        self.pin_count += pins;
        Some(Placed {
            body,
            particles: (first, count as u32),
            pins: (first_pin, pins),
        })
    }
}

/// What the graphics card needs of one body for one frame
/// (`Cloth::begin`).
#[derive(Debug, Clone, Default)]
pub struct Inputs {
    /// Whether the particles start over from `places`, with no speed.
    pub reset: bool,
    pub substeps: u32,
    /// Each particle's place in the anchor's space, four words each, when
    /// `reset`.
    pub places: Vec<f32>,
    /// `STEP_WORDS` for each substep.
    pub steps: Vec<f32>,
    /// The body's capsules at the start of the first substep, then at the
    /// end of each substep: `CAPSULES` times `CAPSULE_WORDS` each time.
    pub capsules: Vec<f32>,
    /// Each pinned particle's place at the end of each substep, four words
    /// each, a substep after another.
    pub pins: Vec<f32>,
    /// Each particle's skinned place in the frame before and in this
    /// frame, four words each.
    pub targets_was: Vec<f32>,
    pub targets: Vec<f32>,
}

/// What `Cloth::begin` leaves for `Cloth::finish`.
#[derive(Debug, Clone, Default)]
pub(super) struct Pending {
    /// The substeps, their length, the time they span and the anchor.
    frame: Option<(u32, f32, Option<f32>, Frame)>,
    /// The graphics card's particles must start over on the next frame.
    start_over: bool,
    /// The particles started over in this frame.
    reset: bool,
}

fn four(list: &mut Vec<f32>, v: Vec3, w: f32) {
    list.extend([v.x, v.y, v.z, w]);
}

fn turn(list: &mut Vec<f32>, q: Quat) {
    list.extend([q.x, q.y, q.z, q.w]);
}

impl Cloth {
    /// Each particle's place in the anchor's space, and its place a substep
    /// before. It is a debugging aid.
    pub fn state(&self) -> (&[Vec3], &[Vec3]) {
        (&self.positions, &self.previous)
    }

    /// The particles put at `places`, with `before` their places a substep
    /// before. It is a debugging aid.
    pub fn set_state(&mut self, places: &[Vec3], before: &[Vec3]) {
        self.positions.copy_from_slice(places);
        self.previous.copy_from_slice(before);
    }

    /// The fabric the cloth is made of.
    pub fn fabric(&self) -> &Fabric {
        &self.fabric
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// The first half of a step of `seconds` of game time, as `Cloth::step`,
    /// for a graphics card that runs the substeps: `inputs` takes what it
    /// needs. `Cloth::finish` is the second half.
    pub fn begin(
        &mut self,
        seconds: f32,
        model: Frame,
        locals: &[Frame],
        floor: Option<f32>,
        inputs: &mut Inputs,
    ) {
        assert_eq!(
            locals.len(),
            self.pattern.parents.len(),
            "a step has one frame for each node of the skeleton"
        );
        let mut frames = std::mem::take(&mut self.frames);
        walk(&self.pattern.parents, locals, &mut frames);
        let anchor = model.then(frames[self.pattern.anchor]);
        self.anchor_world = anchor;
        let to_anchor = frames[self.pattern.anchor].inverse();
        self.skin_targets(&frames, to_anchor);
        let mut capsules = std::mem::take(&mut self.capsules);
        (self.pattern.body).pose(|node| to_anchor.then(frames[node]), &mut capsules);
        self.frames = frames;

        inputs.reset = false;
        inputs.substeps = 0;
        for list in [
            &mut inputs.places,
            &mut inputs.steps,
            &mut inputs.capsules,
            &mut inputs.pins,
            &mut inputs.targets_was,
            &mut inputs.targets,
        ] {
            list.clear();
        }
        self.pending.frame = None;
        self.pending.reset = false;
        let jumped = self.before.as_ref().is_none_or(|before| {
            before.anchor.translation.distance(anchor.translation) > self.settings.teleport
        });
        let bad_time = !seconds.is_finite() || !(0.0..=1.0).contains(&seconds);
        if jumped || bad_time || self.pending.start_over {
            self.pending.start_over = false;
            self.pending.reset = true;
            self.start_over(anchor, &capsules);
            inputs.reset = true;
            for &place in &self.positions {
                four(&mut inputs.places, place, 0.0);
            }
            self.capsules = capsules;
            return;
        }
        if seconds == 0.0 {
            self.capsules = capsules;
            return;
        }
        let most = self.settings.most.max(1);
        let (substeps, h, span) = schedule(&mut self.carried, seconds, self.settings.rate, most);
        self.waist_slide = WAIST_SPEED * h * substeps as f32;
        let before = self
            .before
            .take()
            .expect("a step after the first has the frame before");
        for (&was, &now) in before.targets.iter().zip(&self.targets) {
            four(&mut inputs.targets_was, was, 0.0);
            four(&mut inputs.targets, now, 0.0);
        }
        let share = |k: u32| match span {
            Some(due) => (k as f32 * h / due).min(1.0),
            None => k as f32 / substeps as f32,
        };
        let pattern = Arc::clone(&self.pattern);
        let posed_at = |cloth: &mut Cloth, to: f32| {
            cloth.capsules_now.clear();
            cloth.capsules_now.extend(
                before
                    .capsules
                    .iter()
                    .zip(&capsules)
                    .map(|(a, b)| a.lerp(b, to)),
            );
            cloth.turn_capsules();
        };
        let pack = |cloth: &Cloth, list: &mut Vec<f32>| {
            for c in 0..CAPSULES {
                match cloth.capsules_now.get(c) {
                    Some(capsule) => {
                        let arc = cloth.turns.get(c).copied().flatten();
                        four(list, capsule.ends[0], capsule.radius);
                        four(list, capsule.ends[1], f32::from(u8::from(arc.is_some())));
                        turn(list, capsule.turn);
                        turn(list, arc.unwrap_or(Quat::IDENTITY));
                    }
                    None => list.extend([0.0; CAPSULE_WORDS]),
                }
            }
        };
        posed_at(self, share(0));
        pack(self, &mut inputs.capsules);
        for k in 0..substeps {
            let (from, to) = (share(k), share(k + 1));
            let anchor_from = blend(before.anchor, anchor, from);
            let anchor_to = blend(before.anchor, anchor, to);
            let delta = anchor_to.inverse().then(anchor_from);
            let felt = limited(delta, &self.settings);
            posed_at(self, to);
            pack(self, &mut inputs.capsules);
            let gravity = anchor_to.rotation.inverse()
                * self.settings.gravity
                * (1.0 + 1e-6 * crate::switches::value_or("nudge", 0.0));
            self.air.tick(h);
            let wind = anchor_to.rotation.inverse() * self.air.at(anchor_to.translation);
            for (index, &w) in pattern.weights.iter().enumerate() {
                if w > 0.0 {
                    continue;
                }
                let target = before.targets[index].lerp(self.targets[index], to);
                let place = slide_out_of_thighs(
                    target,
                    (&pattern.pinned_thighs[index], &self.capsules_now),
                    (
                        &mut self.pinned_ways[index],
                        &mut self.pinned_offsets[index],
                    ),
                    WAIST_SPEED * h,
                );
                four(&mut inputs.pins, place, 0.0);
            }
            let (up, height) = match floor {
                Some(height) => (
                    anchor_to.rotation.inverse() * Vec3::Z,
                    height - anchor_to.translation.z,
                ),
                None => (Vec3::Z, 0.0),
            };
            let steps = &mut inputs.steps;
            four(steps, felt.translation, 1.0);
            turn(steps, felt.rotation);
            four(steps, delta.translation, self.h_was);
            turn(steps, delta.rotation);
            four(steps, gravity, h);
            four(steps, wind, f32::from(u8::from(floor.is_some())));
            four(steps, up, height);
            steps.extend([to, 0.0, 0.0, 0.0]);
            self.h_was = h;
        }
        inputs.substeps = substeps;
        self.before = Some(before);
        self.capsules = capsules;
        self.pending.frame = Some((substeps, h, span, anchor));
    }

    /// The second half of a step: `places` are the particles' places in the
    /// anchor's space after the substeps, as the graphics card left them.
    pub fn finish(&mut self, places: &[Vec3]) -> ClothStep {
        let Some((substeps, h, span, anchor)) = self.pending.frame.take() else {
            self.place_drawn();
            return ClothStep {
                substeps: 0,
                reset: self.pending.reset,
            };
        };
        self.positions.copy_from_slice(places);
        let capsules = std::mem::take(&mut self.capsules);
        let finite = self.positions.iter().all(|p| p.is_finite());
        if !finite {
            self.start_over(anchor, &capsules);
            self.pending.start_over = true;
        } else {
            match span {
                Some(due) => {
                    self.remember_part(anchor, &capsules, (substeps as f32 * h / due).min(1.0))
                }
                None => self.remember(anchor, &capsules),
            }
        }
        self.capsules = capsules;
        self.place_drawn();
        ClothStep {
            substeps,
            reset: !finite,
        }
    }
}
