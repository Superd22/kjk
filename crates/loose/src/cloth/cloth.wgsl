// The cloth's substep on the graphics card (`cloth::gpu`). Every pass
// reads what the pass before wrote and writes its own slot, so no particle
// waits for another within a pass. A rule that the processor's solver runs
// over the pairs in order runs here once for each particle of the pair,
// and the particle takes the mean of what its pairs ask of it.

const NONE: u32 = 0xffffffffu;
const CAPS: u32 = 16u;
const TAU: f32 = 6.283185307179586;
const PI: f32 = 3.141592653589793;

const INSIDE_MARGIN: f32 = 0.005;
const FIT_MOST: f32 = 0.06;
const FLOOR_MARGIN: f32 = 0.01;
const THROUGH: f32 = 0.5;
const MEETING: f32 = 0.02;
const FACING: f32 = 1e-4;
const THIN: f32 = 1e-3;
const AERO_LIFT: f32 = 0.5;
// How much farther than a capsule's reach a particle may lie and still have
// the capsule looked at in the body collision. Another capsule may push the
// particle that far toward it within the substep.
const NEAR: f32 = 0.06;
// How much farther than a line's reach a triangle may lie at both ends of
// a frame and still have the line looked at in that frame (metres).
const NEAR_LINE: f32 = 0.08;
// The places of a triangle that a line may push in `lines_points`, as shares
// of its corners: the corners, the middles of the edges and the middle.
const POINTS = array<vec3<f32>, 7>(
    vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0),
    vec3<f32>(0.5, 0.5, 0.0), vec3<f32>(0.0, 0.5, 0.5), vec3<f32>(0.5, 0.0, 0.5),
    vec3<f32>(1.0 / 3.0),
);


const FREE: u32 = 1u;
const ONE_SIDED: u32 = 2u;
const UNPUSHED: u32 = 4u;

const TRUNK: u32 = 1u;
const HEAD: u32 = 2u;
const LEG: u32 = 4u;
const LOWER_LEG: u32 = 8u;
const SHAPED: u32 = 16u;

// The slots of `D`, each one value for every particle.
const S_POS: u32 = 0u;
const S_PREV: u32 = 1u;
const S_A: u32 = 2u;
const S_START: u32 = 3u;
const S_NORMAL: u32 = 4u;
// The cloth's own collision reads `S_E` and writes here, then back.
const S_F: u32 = 5u;
const S_C: u32 = 6u;
// Where each particle would lie at the frame's end if nothing but the
// anchor's move acted on it (`ends_pass`).
const S_END: u32 = 6u;
const S_D: u32 = 7u;
const S_E: u32 = 8u;
const S_TOUCH_WAY: u32 = 9u;
const S_TOUCH: u32 = 10u;
const S_TANGLED: u32 = 11u;
const S_TARGET_WAS: u32 = 12u;
const S_TARGET: u32 = 13u;

struct Globals {
    particles: u32,
    bodies: u32,
    pins: u32,
    // The parts of the substep left out, a bit each, as the processor's
    // switch `skip`.
    skip: u32,
    stretch: f32,
    most_stretch: f32,
    bend: f32,
    damping: f32,
    edge_damping: f32,
    inertia: f32,
    aero: f32,
    thickness: f32,
    fold: f32,
    self_friction: f32,
    untangle: f32,
    along: f32,
    max_step: f32,
    friction: f32,
    relax: f32,
    // How far outside a capsule a point still counts as inside it. A point
    // that a capsule just pushed out lies at the capsule's radius, and
    // whether it then counts as inside would follow the last bit of the sum.
    edge: f32,
    // How many triangles and edges all the bodies have.
    tris: u32,
    edges: u32,
    // Changes that are being tried, a bit each (`KJK_LOOSE_GPU=try=`).
    // 4: the edge damping and the stretch limit run every second substep.
    // 32: the folds run every second substep and count twice its length.
    // 128: with the folds solved at once, a particle takes `fold_relax` of
    // the sum of what its folds ask, not of the mean.
    tries: u32,
    // The share of the mean that a particle takes in `folds_apply`.
    fold_relax: f32,
    // For `substep`: how many batches of edges, of hinges and of triangles
    // there are, how often a substep goes over the edges' lengths, and how
    // often all triangles keep off the body's lines at once (0 when they do
    // it batch by batch).
    edge_batches: u32,
    hinge_batches: u32,
    tri_batches: u32,
    sweeps: u32,
    line_rounds: u32,
    // Where, in `order`, each body's share of each batch is listed after
    // the batches themselves: its first entry in `order` and how many it
    // has. A body's batches follow one another: those of edges, then of
    // hinges, then of triangles.
    body_batches: u32,
    // For `substep_self`: how often a substep solves the cloth's own
    // collision.
    selfs: u32,
    pad2: u32,
}

struct Sub {
    k: u32,
    pad0: u32,
    pad1: u32,
    pad2: u32,
}

// The edges or the hinges that one pass solves: where they lie in `order`.
struct Batch {
    first: u32,
    count: u32,
    // For the measurement `many`: which step it solves, and how often.
    kind: u32,
    steps: u32,
}

struct Particle {
    body: u32,
    flags: u32,
    pin: u32,
    root: u32,
    tether: f32,
    lift: f32,
    floor_drop: f32,
    reach: f32,
    edges: u32,
    edge_count: u32,
    hinges: u32,
    hinge_count: u32,
    tris: u32,
    tri_count: u32,
    contacts: u32,
    contact_count: u32,
    stop: u32,
    stop_radius: f32,
    stop_bare: f32,
    pad: u32,
}

struct EdgeRef {
    other: u32,
    rest: f32,
    edge: u32,
    flags: u32,
}

struct Edge {
    a: u32,
    b: u32,
    rest: f32,
    flags: u32,
}

struct Hinge {
    corners: vec4<u32>,
    rest: f32,
    shape: f32,
    damping: f32,
    pad: u32,
}

struct Tri {
    a: u32,
    b: u32,
    c: u32,
    // 1: one-sided. 2, 4 and 8: the first, second and third corner is free.
    flags: u32,
    faces: u32,
    face_count: u32,
    body: u32,
    pad1: u32,
}

struct Contact {
    capsule: u32,
    radius: f32,
    bare: f32,
    // Of a particle's contact: 1 when it has a side. Of a triangle's: 1
    // when its line is the axis of a capsule with a drawn shape, and from
    // the ninth bit on the capsule that a push off the line touches.
    flags: u32,
    side_x: f32,
    side_y: f32,
    side_z: f32,
    // No radius that the capsule keeps the particle at is larger than this
    // plus the cloth's thickness.
    reach: f32,
}

struct Line {
    from_capsule: u32,
    from_end: u32,
    to_capsule: u32,
    to_end: u32,
    from_radius: f32,
    body: u32,
    bare: f32,
    capsule: u32,
}

struct Part {
    flags: u32,
    shape: u32,
    pad0: u32,
    pad1: u32,
    axis: vec4<f32>,
    across0: vec4<f32>,
    across1: vec4<f32>,
}

struct Body {
    particles: u32,
    particle_count: u32,
    edges: u32,
    edge_count: u32,
    tris: u32,
    tri_count: u32,
    parts: u32,
    pins: u32,
}

struct Step {
    // xyz: the anchor's limited move. w: 1 when the body takes this substep.
    felt_t: vec4<f32>,
    felt_r: vec4<f32>,
    // xyz: the anchor's whole move. w: the length of the substep before.
    delta_t: vec4<f32>,
    delta_r: vec4<f32>,
    // xyz: gravity in the anchor's space. w: the substep's length.
    gravity: vec4<f32>,
    // xyz: the wind in the anchor's space. w: 1 when there is a floor.
    wind: vec4<f32>,
    // xyz: up in the anchor's space. w: the floor's height there.
    up: vec4<f32>,
    // x: the share of the way to this frame's skinned places.
    shares: vec4<f32>,
}

struct Capsule {
    // xyz: the first end. w: the radius.
    a: vec4<f32>,
    // xyz: the second end. w: 1 when `arc` is known.
    b: vec4<f32>,
    turn: vec4<f32>,
    // The turn from the capsule's axis at rest to its axis now.
    arc: vec4<f32>,
}

@group(0) @binding(0) var<uniform> G: Globals;
@group(0) @binding(1) var<uniform> SUB: Sub;
@group(0) @binding(2) var<storage, read> particles: array<Particle>;
@group(0) @binding(3) var<storage, read> edge_refs: array<EdgeRef>;
@group(0) @binding(4) var<storage, read> edges: array<Edge>;
@group(0) @binding(5) var<storage, read> hinges: array<Hinge>;
@group(0) @binding(6) var<storage, read> hinge_refs: array<vec2<u32>>;
@group(0) @binding(7) var<storage, read> tris: array<Tri>;
@group(0) @binding(8) var<storage, read> tri_refs: array<vec2<u32>>;
@group(0) @binding(9) var<storage, read> contacts: array<Contact>;
@group(0) @binding(10) var<storage, read> lines: array<Line>;
@group(0) @binding(11) var<storage, read> parts: array<Part>;
@group(0) @binding(12) var<storage, read> shapes: array<f32>;
@group(0) @binding(13) var<storage, read> bodies: array<Body>;
@group(0) @binding(14) var<storage, read> steps: array<Step>;
@group(0) @binding(15) var<storage, read> capsules: array<Capsule>;
@group(0) @binding(16) var<storage, read> pins: array<vec4<f32>>;
@group(0) @binding(17) var<storage, read_write> D: array<vec4<f32>>;
@group(0) @binding(18) var<uniform> BATCH: Batch;
@group(0) @binding(19) var<storage, read> order: array<u32>;
// Whether each particle is part of a crossing of the sheet through itself,
// found at the start of the frame (`tangles`).
@group(0) @binding(20) var<storage, read_write> TANGLED: array<atomic<u32>>;
// What the cloth's meetings with itself ask of each particle: the sum of
// the moves, in `ACC_SCALE` parts of a metre, and how many they are.
@group(0) @binding(21) var<storage, read_write> ACC: array<atomic<i32>>;
// A ball around each triangle, then around each edge: its middle and its
// radius (`bounds_pass`). An edge that only meets marked edges has
// -1 - radius in place of the radius.
@group(0) @binding(22) var<storage, read_write> BOUNDS: array<vec4<f32>>;
// What each particle, then each edge, can meet in this frame
// (`near_pass`): `LISTED + 1` entries each, how many and then which
// triangles or edges.
@group(0) @binding(23) var<storage, read_write> LISTS: array<u32>;
// The farthest move that a triangle asks of each particle in `lines_mean`:
// how far in 16 bits, then which corner of which triangle of the body
// (three times the triangle plus the corner).
@group(0) @binding(24) var<storage, read_write> PUSHED: array<atomic<u32>>;
// What each triangle asks of each of its corners in `lines_mean`, two
// entries each: the move and the capsule, then the way and where along
// the capsule.
@group(0) @binding(25) var<storage, read_write> ASKS: array<vec4<f32>>;
// Two entries for each triangle. Which of its lines can come within reach
// of it in this frame, a bit each (`near_lines`). Then, a bit each, the
// lines that the triangle keeps off on the side its face points to
// (`near_lines`).
@group(0) @binding(26) var<storage, read_write> NEAR_LINES: array<u32>;
// The two ends of each line for each set of capsules of the frame
// (`line_ends`): those of line `l` in set `k` start at
// `2 * (k * lines + l)`.
@group(0) @binding(27) var<storage, read_write> LINE_ENDS: array<vec4<f32>>;
// The middle of each triangle's skinned corners in the frame before, then
// in this frame (`near_lines`).
@group(0) @binding(28) var<storage, read_write> TRI_GOALS: array<vec4<f32>>;
// For each line of each triangle, beside its entry in `contacts`: the
// radius that the triangle keeps off the line in this frame (`near_lines`).
@group(0) @binding(29) var<storage, read_write> FACE_RADII: array<f32>;

const ACC_SCALE: f32 = 1048576.0;
// The most triangles, or edges, whose ball `near_pass` looks closer at for
// one particle, or one edge.
const MEETS: u32 = 64u;
// The most triangles that a particle, or edges that an edge, can meet in a
// frame.
const LISTED: u32 = 15u;
// How much farther apart than the fold two parts of the cloth may lie at
// the start of a frame and still meet within it (metres).
const NEAR_SELF: f32 = 0.04;

fn at(slot: u32, i: u32) -> vec3<f32> {
    return D[slot * G.particles + i].xyz;
}

fn put(slot: u32, i: u32, value: vec3<f32>) {
    D[slot * G.particles + i] = vec4<f32>(value, 0.0);
}

fn step_of(body: u32) -> Step {
    return steps[SUB.k * G.bodies + body];
}

// Capsule `c` of `body` when the substep ends (`ahead` 1) or starts (0).
fn capsule_of(body: u32, c: u32, ahead: u32) -> Capsule {
    return capsules[((SUB.k + ahead) * G.bodies + body) * CAPS + c];
}

fn skips(bit: u32) -> bool {
    return (G.skip & (1u << bit)) != 0u;
}

fn side_of(contact: Contact) -> vec3<f32> {
    return vec3<f32>(contact.side_x, contact.side_y, contact.side_z);
}

fn free(i: u32) -> f32 {
    return f32(particles[i].flags & FREE);
}

fn turned_by(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v);
}

fn turned_back(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    return turned_by(vec4<f32>(-q.xyz, q.w), v);
}

fn unit_or_zero(v: vec3<f32>) -> vec3<f32> {
    let long = length(v);
    if long > 1e-20 {
        return v / long;
    }
    return vec3<f32>(0.0);
}

fn capped(v: vec3<f32>, most: f32) -> vec3<f32> {
    let long = length(v);
    if long > most && long > 0.0 {
        return v * (most / long);
    }
    return v;
}

fn target_now(i: u32, st: Step) -> vec3<f32> {
    return mix(at(S_TARGET_WAS, i), at(S_TARGET, i), st.shares.x);
}

fn on_segment(p: vec3<f32>, a: vec3<f32>, b: vec3<f32>) -> vec3<f32> {
    let ab = b - a;
    let t = clamp(dot(p - a, ab) / max(dot(ab, ab), 1e-12), 0.0, 1.0);
    return a + ab * t;
}

fn axis_share(p: vec3<f32>, a: vec3<f32>, b: vec3<f32>) -> f32 {
    let ab = b - a;
    return clamp(dot(p - a, ab) / max(dot(ab, ab), 1e-12), 0.0, 1.0);
}

fn contact_now(radius: f32, bare: f32, a: vec3<f32>, b: vec3<f32>, goal: vec3<f32>) -> f32 {
    if radius <= bare {
        return radius;
    }
    let skinned = distance(goal, on_segment(goal, a, b)) - INSIDE_MARGIN;
    return max(min(radius, skinned), bare);
}

fn shape_radius(part: Part, off: vec3<f32>) -> f32 {
    let axis = part.axis.xyz;
    let share = clamp(dot(off, axis) / max(dot(axis, axis), 1e-12), 0.0, 1.0);
    let angle = atan2(dot(off, part.across1.xyz), dot(off, part.across0.xyz));
    let row = clamp(share * 8.0 - 0.5, 0.0, 7.0);
    let column = fract(angle / TAU) * 16.0 - 0.5;
    let r0 = u32(floor(row));
    let c0f = floor(column);
    let rt = row - f32(r0);
    let ct = column - c0f;
    let r1 = min(r0 + 1u, 7u);
    let c0 = u32((i32(c0f) % 16 + 16) % 16);
    let c1 = (c0 + 1u) % 16u;
    let first = part.shape * 128u;
    let near = mix(shapes[first + r0 * 16u + c0], shapes[first + r0 * 16u + c1], ct);
    let far = mix(shapes[first + r1 * 16u + c0], shapes[first + r1 * 16u + c1], ct);
    return mix(near, far, rt);
}

// `Body::keep`.
fn kept(radius: f32, bare: f32, part: Part, posed: Capsule, p: vec3<f32>, goal: vec3<f32>) -> f32 {
    let a = posed.a.xyz;
    let b = posed.b.xyz;
    let round = contact_now(radius, bare, a, b, goal);
    if (part.flags & SHAPED) == 0u {
        return round;
    }
    let drawn = shape_radius(part, turned_back(posed.turn, p - a));
    let skinned = distance(goal, on_segment(goal, a, b)) - INSIDE_MARGIN;
    let shaped = max(min(drawn + G.thickness, skinned), bare);
    if (part.flags & LOWER_LEG) != 0u {
        return shaped;
    }
    return max(shaped, round);
}

fn pushed_out(p: vec3<f32>, goal: vec3<f32>, a: vec3<f32>, b: vec3<f32>, radius: f32) -> vec3<f32> {
    let closest = on_segment(p, a, b);
    let out = p - closest;
    let far = length(out);
    if far >= radius {
        return p;
    }
    var way = vec3<f32>(0.0, 0.0, 1.0);
    if far > 1e-6 {
        way = out / far;
    } else {
        let toward = goal - closest;
        if length(toward) > 1e-20 {
            way = normalize(toward);
        }
    }
    return closest + way * radius;
}

struct Maybe {
    some: bool,
    value: f32,
}

fn leaves(start: vec3<f32>, way: vec3<f32>, radius: f32) -> Maybe {
    let a = dot(way, way);
    if a < 1e-12 {
        return Maybe(false, 0.0);
    }
    let half = dot(start, way);
    let c = dot(start, start) - radius * radius;
    let disc = half * half - a * c;
    if disc < 0.0 {
        return Maybe(false, 0.0);
    }
    return Maybe(true, (-half + sqrt(disc)) / a);
}

struct Moved {
    some: bool,
    place: vec3<f32>,
}

fn out_along(p: vec3<f32>, a: vec3<f32>, b: vec3<f32>, radius: f32, way: vec3<f32>) -> Moved {
    let ab = b - a;
    let t = clamp(dot(p - a, ab) / max(dot(ab, ab), 1e-8), 0.0, 1.0);
    let out = p - (a + ab * t);
    if length(out) >= radius || dot(out, way) < 0.0 {
        return Moved(false, p);
    }
    var exit = 0.0;
    let first = leaves(p - a, way, radius);
    if first.some {
        exit = max(exit, first.value);
    }
    let second = leaves(p - b, way, radius);
    if second.some {
        exit = max(exit, second.value);
    }
    let long = length(ab);
    if long > 1e-20 {
        let axis = ab / long;
        let flat_from = (p - a) - axis * dot(p - a, axis);
        let flat_way = way - axis * dot(way, axis);
        let side = leaves(flat_from, flat_way, radius);
        if side.some {
            let along = dot(p + way * side.value - a, axis);
            if along >= 0.0 && along <= long {
                exit = max(exit, side.value);
            }
        }
    }
    return Moved(true, p + way * exit);
}

fn backstop(p: vec3<f32>, goal: vec3<f32>, a: vec3<f32>, b: vec3<f32>, radius: f32) -> vec3<f32> {
    let closest = on_segment(p, a, b);
    let out = p - closest;
    if length(out) >= radius * THROUGH {
        return p;
    }
    let toward = goal - on_segment(goal, a, b);
    if length(toward) <= 1e-20 {
        return p;
    }
    let side = normalize(toward);
    if dot(out, side) < 0.0 {
        return closest + side * radius;
    }
    return p;
}

fn out_toward(p: vec3<f32>, way_in: vec3<f32>, a: vec3<f32>, b: vec3<f32>, radius: f32) -> vec3<f32> {
    let on_axis = on_segment(p, a, b);
    if distance(p, on_axis) >= radius + G.edge {
        return p;
    }
    let share = axis_share(p, a, b);
    var way = way_in;
    let ab = b - a;
    let long = length(ab);
    if long > 1e-20 && share > 0.0 && share < 1.0 {
        let axis = ab / long;
        let flat = way - axis * dot(way, axis);
        if length(flat) > 1e-20 {
            way = normalize(flat);
        }
    }
    return on_axis + way * radius;
}

fn on_far_half(p: vec3<f32>, side: vec3<f32>, a: vec3<f32>, b: vec3<f32>) -> bool {
    let share = axis_share(p, a, b);
    return share > 0.0 && share < 1.0 && dot(p - on_segment(p, a, b), side) < 0.0;
}

fn on_own_side(p: vec3<f32>, goal: vec3<f32>, a: vec3<f32>, b: vec3<f32>) -> bool {
    return dot(p - on_segment(p, a, b), goal - on_segment(goal, a, b)) >= 0.0;
}

struct Shares {
    some: bool,
    shares: vec3<f32>,
}

fn inside(p: vec3<f32>, a: vec3<f32>, b: vec3<f32>, c: vec3<f32>) -> Shares {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d00 = dot(ab, ab);
    let d01 = dot(ab, ac);
    let d11 = dot(ac, ac);
    let d20 = dot(ap, ab);
    let d21 = dot(ap, ac);
    let denominator = d00 * d11 - d01 * d01;
    if abs(denominator) < 1e-12 {
        return Shares(false, vec3<f32>(0.0));
    }
    let v = (d11 * d20 - d01 * d21) / denominator;
    let w = (d00 * d21 - d01 * d20) / denominator;
    let u = 1.0 - v - w;
    return Shares(u >= 0.0 && v >= 0.0 && w >= 0.0, vec3<f32>(u, v, w));
}

fn crosses(p: vec3<f32>, q: vec3<f32>, a: vec3<f32>, b: vec3<f32>, c: vec3<f32>) -> bool {
    let normal = cross(b - a, c - a);
    let dp = dot(p - a, normal);
    let dq = dot(q - a, normal);
    if dp * dq > 0.0 || dp == dq {
        return false;
    }
    return inside(p + (q - p) * (dp / (dp - dq)), a, b, c).some;
}

struct Closest {
    share: f32,
    on_first: vec3<f32>,
    on_second: vec3<f32>,
}

fn closest_between(p0: vec3<f32>, p1: vec3<f32>, q0: vec3<f32>, q1: vec3<f32>) -> Closest {
    let tiny = 1e-12;
    let dp = p1 - p0;
    let dq = q1 - q0;
    let r = p0 - q0;
    let a = dot(dp, dp);
    let e = dot(dq, dq);
    let f = dot(dq, r);
    var s = 0.0;
    var t = 0.0;
    if a <= tiny && e <= tiny {
        s = 0.0;
        t = 0.0;
    } else if a <= tiny {
        t = clamp(f / e, 0.0, 1.0);
    } else {
        let c = dot(dp, r);
        if e <= tiny {
            s = clamp(-c / a, 0.0, 1.0);
        } else {
            let b = dot(dp, dq);
            let denominator = a * e - b * b;
            if denominator > tiny {
                s = clamp((b * f - c * e) / denominator, 0.0, 1.0);
            }
            t = (b * s + f) / e;
            if t < 0.0 {
                s = clamp(-c / a, 0.0, 1.0);
                t = 0.0;
            } else if t > 1.0 {
                s = clamp((b - c) / a, 0.0, 1.0);
                t = 1.0;
            }
        }
    }
    return Closest(s, p0 + dp * s, q0 + dq * t);
}

fn closest_on_triangle(p: vec3<f32>, a: vec3<f32>, b: vec3<f32>, c: vec3<f32>) -> vec3<f32> {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return vec3<f32>(1.0, 0.0, 0.0);
    }
    let bp = p - b;
    let d3 = dot(ab, bp);
    let d4 = dot(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        return vec3<f32>(0.0, 1.0, 0.0);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return vec3<f32>(1.0 - v, v, 0.0);
    }
    let cp = p - c;
    let d5 = dot(ab, cp);
    let d6 = dot(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        return vec3<f32>(0.0, 0.0, 1.0);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return vec3<f32>(1.0 - w, 0.0, w);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return vec3<f32>(0.0, 1.0 - w, w);
    }
    let denominator = 1.0 / (va + vb + vc);
    let v = vb * denominator;
    let w = vc * denominator;
    return vec3<f32>(1.0 - v - w, v, w);
}

struct Nearest {
    shares: vec3<f32>,
    on_line: vec3<f32>,
}

fn nearest_to_segment(p: vec3<f32>, q: vec3<f32>, a: vec3<f32>, b: vec3<f32>, c: vec3<f32>) -> Nearest {
    let normal = cross(b - a, c - a);
    let dp = dot(p - a, normal);
    let dq = dot(q - a, normal);
    if dp * dq <= 0.0 && dp != dq {
        let x = p + (q - p) * (dp / (dp - dq));
        let through = inside(x, a, b, c);
        if through.some {
            return Nearest(through.shares, x);
        }
    }
    var best = 3.0e38;
    var shares = vec3<f32>(1.0, 0.0, 0.0);
    var on_line = p;
    for (var e = 0u; e < 2u; e++) {
        let end = select(q, p, e == 0u);
        let s = closest_on_triangle(end, a, b, c);
        let on = a * s.x + b * s.y + c * s.z;
        let far = dot(end - on, end - on);
        if far < best {
            best = far;
            shares = s;
            on_line = end;
        }
    }
    var corners = array<vec3<f32>, 3>(a, b, c);
    for (var i = 0u; i < 3u; i++) {
        let j = (i + 1u) % 3u;
        let between = closest_between(corners[i], corners[j], p, q);
        let off = between.on_first - between.on_second;
        let far = dot(off, off);
        if far < best {
            best = far;
            var s = vec3<f32>(0.0);
            s[i] = 1.0 - between.share;
            s[j] = between.share;
            shares = s;
            on_line = between.on_second;
        }
    }
    return Nearest(shares, on_line);
}

struct Touch {
    // -1: nothing. -2: the floor. Otherwise the capsule.
    what: i32,
    way: vec3<f32>,
    along: f32,
}

fn touch_capsule(c: u32, a: vec3<f32>, b: vec3<f32>, p: vec3<f32>) -> Touch {
    let out = p - on_segment(p, a, b);
    if length(out) <= 1e-20 {
        return Touch(-1, vec3<f32>(0.0), 0.0);
    }
    return Touch(i32(c), normalize(out), axis_share(p, a, b));
}

// A particle's skinned place moved out of the capsules it meets
// (`clear_of`).
fn clear_of(i: u32, P: Particle, st: Step, toward: vec3<f32>) -> vec3<f32> {
    let goal = target_now(i, st);
    var p = goal;
    for (var j = 0u; j < P.contact_count; j++) {
        let contact = contacts[P.contacts + j];
        let posed = capsule_of(P.body, contact.capsule, 1u);
        let a = posed.a.xyz;
        let b = posed.b.xyz;
        let on_axis = on_segment(p, a, b);
        let radius = contact_now(contact.radius, contact.bare, a, b, goal);
        if distance(p, on_axis) >= radius {
            continue;
        }
        var way = vec3<f32>(0.0);
        var known = false;
        if contact.flags != 0u && posed.b.w > 0.0 {
            way = turned_by(posed.arc, side_of(contact));
            known = true;
        }
        if !known {
            let off = toward - on_segment(toward, a, b);
            if length(off) > 1e-20 {
                way = normalize(off);
                known = true;
            }
        }
        if !known {
            let off = p - on_axis;
            if length(off) > 1e-20 {
                way = normalize(off);
                known = true;
            }
        }
        if known {
            p = out_toward(p, way, a, b, radius);
        }
    }
    return p;
}

// Pass T0, once a frame: no particle is part of a crossing yet.
@compute @workgroup_size(64)
fn tangles_clear(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x < G.particles {
        atomicStore(&TANGLED[id.x], 0u);
    }
}

// Pass T, once a frame: each edge that passes through a triangle of its
// body marks its ends and the triangle's corners (`Cloth::find_tangles`).
fn tangles_at(id: vec3<u32>) {
    if id.x >= G.edges {
        return;
    }
    let edge = edges[id.x];
    let body = bodies[particles[edge.a].body];
    if step_of(particles[edge.a].body).felt_t.w == 0.0 {
        return;
    }
    let p = at(S_POS, edge.a);
    let q = at(S_POS, edge.b);
    let low = min(p, q);
    let high = max(p, q);
    for (var t = body.tris; t < body.tris + body.tri_count; t++) {
        let tri = tris[t];
        if tri.a == edge.a || tri.b == edge.a || tri.c == edge.a || tri.a == edge.b || tri.b == edge.b || tri.c == edge.b {
            continue;
        }
        let a = at(S_POS, tri.a);
        let b = at(S_POS, tri.b);
        let c = at(S_POS, tri.c);
        if any(high < min(a, min(b, c))) || any(low > max(a, max(b, c))) {
            continue;
        }
        if crosses(p, q, a, b, c) {
            atomicStore(&TANGLED[edge.a], 1u);
            atomicStore(&TANGLED[edge.b], 1u);
            atomicStore(&TANGLED[tri.a], 1u);
            atomicStore(&TANGLED[tri.b], 1u);
            atomicStore(&TANGLED[tri.c], 1u);
        }
    }
}

fn carried(p: vec3<f32>, st: Step) -> vec3<f32> {
    return p + (turned_by(st.felt_r, p) + st.felt_t.xyz - p) * G.inertia;
}

fn aerodynamic(velocity: vec3<f32>, air: vec3<f32>, face: vec3<f32>, lift_share: f32, h: f32) -> vec3<f32> {
    let against = air - velocity;
    let on_face = face * dot(against, face);
    let along = against - on_face;
    var out = velocity
        + on_face * (1.0 - exp(-G.aero * length(on_face) * h))
        + along * (1.0 - exp(-G.aero * G.along * length(along) * h));
    let speed = length(against);
    let across = cross(cross(against, face), against);
    if length(across) > 1e-20 {
        let lift = normalize(across) * (G.aero * AERO_LIFT * lift_share * dot(against, face) * length(along) * h);
        out += capped(lift, 0.5 * speed);
    }
    return out;
}

// Pass A: the anchor's movement, gravity and the air.
fn integrate_at(id: vec3<u32>) {
    let i = id.x;
    if i >= G.particles {
        return;
    }
    let P = particles[i];
    let st = step_of(P.body);
    if st.felt_t.w == 0.0 {
        return;
    }
    let h = st.gravity.w;
    let start = carried(at(S_POS, i), st);
    if (P.flags & FREE) == 0u {
        let pinned = pins[SUB.k * G.pins + P.pin].xyz;
        put(S_START, i, start);
        put(S_A, i, pinned);
        put(S_F, i, pinned);
        put(S_C, i, pinned);
        put(S_D, i, pinned);
        put(S_E, i, pinned);
        put(S_NORMAL, i, vec3<f32>(0.0));
        return;
    }
    let before = carried(at(S_PREV, i), st);
    var normal = vec3<f32>(0.0);
    for (var r = 0u; r < P.tri_count; r++) {
        let tri = tris[tri_refs[P.tris + r].x];
        let a = carried(at(S_POS, tri.a), st);
        let b = carried(at(S_POS, tri.b), st);
        let c = carried(at(S_POS, tri.c), st);
        normal += cross(b - a, c - a);
    }
    let keep = exp(-G.damping * h);
    var velocity = (start - before) / st.delta_t.w * keep + st.gravity.xyz * h;
    if G.aero > 0.0 {
        let felt_move = (turned_by(st.felt_r, start) + st.felt_t.xyz - start) * G.inertia;
        let whole = turned_by(st.delta_r, start) + st.delta_t.xyz;
        let air = (whole - start - felt_move) / h + st.wind.xyz;
        if length(normal) > 1e-20 {
            velocity = aerodynamic(velocity, air, normalize(normal), P.lift, h);
        }
    }
    put(S_START, i, start);
    put(S_A, i, start + velocity * h);
    put(S_NORMAL, i, normal);
    D[S_TOUCH * G.particles + i] = vec4<f32>(-1.0, 0.0, 0.0, 0.0);
}

// Pass B, once for each batch of edges: each edge's length
// (`keep_distance`). No two edges of a batch share a particle.
fn edges_pass_at(id: vec3<u32>, batch: vec2<u32>) {
    if id.x >= batch.y || skips(0u) {
        return;
    }
    let edge = edges[order[batch.x + id.x]];
    let st = step_of(particles[edge.a].body);
    if st.felt_t.w == 0.0 {
        return;
    }
    let h = st.gravity.w;
    let wa = free(edge.a);
    let wb = free(edge.b);
    let pa = at(S_A, edge.a);
    let pb = at(S_A, edge.b);
    let between = pb - pa;
    let long = length(between);
    if wa + wb == 0.0 || long < 1e-9 {
        return;
    }
    let way = between / long;
    let lambda = -(long - edge.rest) / (wa + wb + G.stretch / (h * h));
    if wa > 0.0 {
        put(S_A, edge.a, pa - way * (lambda * wa));
    }
    if wb > 0.0 {
        put(S_A, edge.b, pb + way * (lambda * wb));
    }
}

// What a fold asks of its four corners (`keep_fold`).
struct Fold {
    some: bool,
    a: vec3<f32>,
    b: vec3<f32>,
    c: vec3<f32>,
    d: vec3<f32>,
    // Where the four corners lie now.
    at_a: vec3<f32>,
    at_b: vec3<f32>,
    at_c: vec3<f32>,
    at_d: vec3<f32>,
}

fn fold_of(hinge: Hinge) -> Fold {
    let zero = vec3<f32>(0.0);
    let none = Fold(false, zero, zero, zero, zero, zero, zero, zero, zero);
    let k = hinge.corners;
    let st = step_of(particles[k.x].body);
    if st.felt_t.w == 0.0 {
        return none;
    }
    var h = st.gravity.w;
    if (G.tries & 32u) != 0u {
        h *= 2.0;
    }
    let w = vec4<f32>(free(k.x), free(k.y), free(k.z), free(k.w));
    if w.x + w.y + w.z + w.w == 0.0 {
        return none;
    }
    let a = at(S_A, k.x);
    let b = at(S_A, k.y);
    let c = at(S_A, k.z);
    let d = at(S_A, k.w);
    let edge = b - a;
    let long = length(edge);
    var one = cross(edge, c - a);
    var other = cross(d - a, edge);
    let one_squared = dot(one, one);
    let other_squared = dot(other, other);
    let thin = (THIN * long * long) * (THIN * long * long);
    if long < 1e-9 || one_squared < thin || other_squared < thin {
        return none;
    }
    let along = edge / long;
    let angle = atan2(dot(cross(one, other), along), dot(one, other));
    var error = angle - hinge.rest;
    if error > PI {
        error -= TAU;
    } else if error < -PI {
        error += TAU;
    }
    one = one / one_squared;
    other = other / other_squared;
    let ga = -(one * dot(c - b, along) + other * dot(d - b, along));
    let gb = one * dot(c - a, along) + other * dot(d - a, along);
    let gc = -one * long;
    let gd = -other * long;
    let sum = w.x * dot(ga, ga) + w.y * dot(gb, gb) + w.z * dot(gc, gc) + w.w * dot(gd, gd);
    let alpha = G.bend / (h * h) / hinge.shape;
    let gamma = alpha * hinge.damping * h;
    let moved = dot(ga, a - at(S_START, k.x)) + dot(gb, b - at(S_START, k.y))
        + dot(gc, c - at(S_START, k.z)) + dot(gd, d - at(S_START, k.w));
    let lambda = -(error + gamma * moved) / ((1.0 + gamma) * sum + alpha);
    return Fold(true, ga * lambda * w.x, gb * lambda * w.y, gc * lambda * w.z, gd * lambda * w.w, a, b, c, d);
}

// Pass B2, once for each batch of hinges: each fold's angle (`keep_fold`).
// No two hinges of a batch share a particle.
fn folds_pass_at(id: vec3<u32>, batch: vec2<u32>) {
    if id.x >= batch.y || skips(1u) {
        return;
    }
    let hinge = hinges[order[batch.x + id.x]];
    let k = hinge.corners;
    let fold = fold_of(hinge);
    if !fold.some {
        return;
    }
    if any(fold.a != vec3<f32>(0.0)) {
        put(S_A, k.x, fold.at_a + fold.a);
    }
    if any(fold.b != vec3<f32>(0.0)) {
        put(S_A, k.y, fold.at_b + fold.b);
    }
    if any(fold.c != vec3<f32>(0.0)) {
        put(S_A, k.z, fold.at_c + fold.c);
    }
    if any(fold.d != vec3<f32>(0.0)) {
        put(S_A, k.w, fold.at_d + fold.d);
    }
}

// Pass B2 another way, once a substep for all hinges: what each fold asks
// of its corners goes to `ACC`, and each particle then takes
// `G.fold_relax` of the mean (`folds_apply`).
fn folds_mean_at(id: vec3<u32>) {
    if id.x >= arrayLength(&hinges) || skips(1u) {
        return;
    }
    let hinge = hinges[id.x];
    let k = hinge.corners;
    if k.x == k.y {
        return;
    }
    let fold = fold_of(hinge);
    if !fold.some {
        return;
    }
    if any(fold.a != vec3<f32>(0.0)) {
        ask(k.x, fold.a);
    }
    if any(fold.b != vec3<f32>(0.0)) {
        ask(k.y, fold.b);
    }
    if any(fold.c != vec3<f32>(0.0)) {
        ask(k.z, fold.c);
    }
    if any(fold.d != vec3<f32>(0.0)) {
        ask(k.w, fold.d);
    }
}

fn folds_apply_at(id: vec3<u32>) {
    let i = id.x;
    if i >= G.particles {
        return;
    }
    let sum = vec3<f32>(vec3<i32>(
        atomicExchange(&ACC[i * 4u], 0),
        atomicExchange(&ACC[i * 4u + 1u], 0),
        atomicExchange(&ACC[i * 4u + 2u], 0),
    )) / ACC_SCALE;
    let count = f32(atomicExchange(&ACC[i * 4u + 3u], 0));
    if count > 0.0 {
        var share = G.fold_relax;
        if (G.tries & 128u) == 0u {
            share /= count;
        }
        put(S_A, i, at(S_A, i) + sum * share);
    }
}

// Pass C: the pull back from the far half of a thigh.
fn settle_at(id: vec3<u32>) {
    let i = id.x;
    if i >= G.particles {
        return;
    }
    let P = particles[i];
    let st = step_of(P.body);
    if st.felt_t.w == 0.0 || (P.flags & FREE) == 0u || skips(2u) {
        return;
    }
    let h = st.gravity.w;
    let here = at(S_A, i);
    var across = false;
    for (var j = 0u; j < P.contact_count; j++) {
        let contact = contacts[P.contacts + j];
        if contact.flags == 0u {
            continue;
        }
        let posed = capsule_of(P.body, contact.capsule, 1u);
        if posed.b.w > 0.0 && on_far_half(here, turned_by(posed.arc, side_of(contact)), posed.a.xyz, posed.b.xyz) {
            across = true;
            break;
        }
    }
    if across {
        let goal = clear_of(i, P, st, here);
        put(S_A, i, here - (here - goal) * (1.0 / (1.0 + G.untangle / (h * h))));
    }
}

// Pass C2, once for each batch of edges: the edges' damping.
fn damp_pass_at(id: vec3<u32>) {
    if id.x >= BATCH.count || skips(3u) {
        return;
    }
    let edge = edges[order[BATCH.first + id.x]];
    let st = step_of(particles[edge.a].body);
    if st.felt_t.w == 0.0 {
        return;
    }
    let damped = damping_of(st);
    let wa = free(edge.a);
    let wb = free(edge.b);
    let pa = at(S_A, edge.a);
    let pb = at(S_A, edge.b);
    let between = pb - pa;
    let long = length(between);
    if damped <= 0.0 || long <= 1e-20 || wa + wb == 0.0 {
        return;
    }
    let way = between / long;
    let apart = dot((pb - at(S_START, edge.b)) - (pa - at(S_START, edge.a)), way) * damped / (wa + wb);
    if wa > 0.0 {
        put(S_A, edge.a, pa + way * (apart * wa));
    }
    if wb > 0.0 {
        put(S_A, edge.b, pb - way * (apart * wb));
    }
}

fn damping_of(st: Step) -> f32 {
    var h = st.gravity.w;
    if (G.tries & 4u) != 0u {
        h *= 2.0;
    }
    return 1.0 - exp(-G.edge_damping * h);
}

// Passes C2 and C4 as one, once for each batch of edges: an edge's damping
// and then the most it stretches.
fn tame_pass_at(id: vec3<u32>, batch: vec2<u32>) {
    if id.x >= batch.y {
        return;
    }
    let edge = edges[order[batch.x + id.x]];
    let st = step_of(particles[edge.a].body);
    if st.felt_t.w == 0.0 {
        return;
    }
    let wa = free(edge.a);
    let wb = free(edge.b);
    if wa + wb == 0.0 {
        return;
    }
    var pa = at(S_A, edge.a);
    var pb = at(S_A, edge.b);
    var between = pb - pa;
    var long = length(between);
    let damped = damping_of(st);
    if damped > 0.0 && long > 1e-20 && !skips(3u) {
        let way = between / long;
        let apart = dot((pb - at(S_START, edge.b)) - (pa - at(S_START, edge.a)), way) * damped / (wa + wb);
        pa += way * (apart * wa);
        pb -= way * (apart * wb);
        between = pb - pa;
        long = length(between);
    }
    let most = edge.rest * (1.0 + G.most_stretch);
    if long > most && long >= 1e-9 && !skips(4u) {
        let way = between / long;
        let lambda = -(long - most) / (wa + wb);
        pa -= way * (lambda * wa);
        pb += way * (lambda * wb);
    }
    if wa > 0.0 {
        put(S_A, edge.a, pa);
    }
    if wb > 0.0 {
        put(S_A, edge.b, pb);
    }
}

// Pass C3: the most a particle moves in a substep.
fn clamp_pass_at(id: vec3<u32>) {
    let i = id.x;
    if i >= G.particles {
        return;
    }
    let P = particles[i];
    let st = step_of(P.body);
    if st.felt_t.w == 0.0 || (P.flags & FREE) == 0u {
        return;
    }
    let start = at(S_START, i);
    put(S_A, i, start + capped(at(S_A, i) - start, G.max_step));
}

// Pass C4, once for each batch of edges: the most an edge stretches.
fn stretch_pass_at(id: vec3<u32>) {
    if id.x >= BATCH.count || skips(4u) {
        return;
    }
    let edge = edges[order[BATCH.first + id.x]];
    let st = step_of(particles[edge.a].body);
    if st.felt_t.w == 0.0 {
        return;
    }
    let wa = free(edge.a);
    let wb = free(edge.b);
    let pa = at(S_A, edge.a);
    let pb = at(S_A, edge.b);
    let between = pb - pa;
    let long = length(between);
    let most = edge.rest * (1.0 + G.most_stretch);
    if long <= most || wa + wb == 0.0 || long < 1e-9 {
        return;
    }
    let way = between / long;
    let lambda = -(long - most) / (wa + wb);
    if wa > 0.0 {
        put(S_A, edge.a, pa - way * (lambda * wa));
    }
    if wb > 0.0 {
        put(S_A, edge.b, pb + way * (lambda * wb));
    }
}

// Pass D: the tether to the pinned band, and the reach of a legs skirt's
// particle from its skinned place. `S_D` keeps the place before the body
// pushes the particle.
fn limit_at(id: vec3<u32>) {
    let i = id.x;
    if i >= G.particles {
        return;
    }
    let P = particles[i];
    let st = step_of(P.body);
    if st.felt_t.w == 0.0 || (P.flags & FREE) == 0u {
        return;
    }
    var p = at(S_A, i);
    if !skips(4u) {
        if P.root != NONE {
            let root = at(S_A, P.root);
            let off = p - root;
            let long = length(off);
            if long > P.tether && long >= 1e-9 {
                p = root + off / long * P.tether;
            }
        }
        if P.reach >= 0.0 {
            let goal = clear_of(i, P, st, p);
            p = goal + capped(p - goal, P.reach);
        }
    }
    put(S_A, i, p);
    put(S_D, i, p);
}

// Pass E1, once for each batch of triangles: each triangle keeps off the
// body's lines (`Cloth::keep_off_lines`). No two triangles of a batch
// share a particle.
// Pass L0, once a frame: where each particle would lie at the frame's end
// if nothing but the anchor's move acted on it. `BATCH.count` is how many
// substeps the frame has.
fn ends_pass_at(id: vec3<u32>) {
    let i = id.x;
    if i >= G.particles {
        return;
    }
    let body = particles[i].body;
    var p = at(S_POS, i);
    for (var k = 0u; k < BATCH.count; k++) {
        let st = steps[k * G.bodies + body];
        if st.felt_t.w != 0.0 {
            p = carried(p, st);
        }
    }
    put(S_END, i, p);
}

// Pass L, once a frame after `ends_pass`: which of its lines each triangle
// can come within reach of in this frame. A line counts when it lies
// within its reach and `NEAR_LINE` of the triangle at the frame's start or
// at its end.
fn near_lines_at(id: vec3<u32>) {
    if id.x >= G.tris {
        return;
    }
    let tri = tris[id.x];
    let body = particles[tri.a].body;
    let a = at(S_POS, tri.a);
    let b = at(S_POS, tri.b);
    let c = at(S_POS, tri.c);
    let middle = (a + b + c) / 3.0;
    let middle_end = (at(S_END, tri.a) + at(S_END, tri.b) + at(S_END, tri.c)) / 3.0;
    let radius = max(distance(middle, a), max(distance(middle, b), distance(middle, c)));
    TRI_GOALS[2u * id.x] = vec4<f32>(
        (at(S_TARGET_WAS, tri.a) + at(S_TARGET_WAS, tri.b) + at(S_TARGET_WAS, tri.c)) / 3.0, 0.0);
    TRI_GOALS[2u * id.x + 1u] = vec4<f32>(
        (at(S_TARGET, tri.a) + at(S_TARGET, tri.b) + at(S_TARGET, tri.c)) / 3.0, 0.0);
    let first = body * CAPS;
    let last = (BATCH.count * G.bodies + body) * CAPS;
    var near = 0u;
    var sides = 0u;
    for (var f = 0u; f < min(tri.face_count, 32u); f++) {
        let contact = contacts[tri.faces + f];
        let line = lines[contact.capsule];
        let most = max(contact.radius, contact.bare) + FIT_MOST + G.thickness + radius + NEAR_LINE;
        var p = capsules[first + line.from_capsule].a.xyz;
        if line.from_end == 1u {
            p = capsules[first + line.from_capsule].b.xyz;
        }
        var q = capsules[first + line.to_capsule].a.xyz;
        if line.to_end == 1u {
            q = capsules[first + line.to_capsule].b.xyz;
        }
        let nearest = on_segment(middle, p, q);
        var reached = distance(middle, nearest) <= most;
        if !reached {
            var p_end = capsules[last + line.from_capsule].a.xyz;
            if line.from_end == 1u {
                p_end = capsules[last + line.from_capsule].b.xyz;
            }
            var q_end = capsules[last + line.to_capsule].a.xyz;
            if line.to_end == 1u {
                q_end = capsules[last + line.to_capsule].b.xyz;
            }
            reached = distance(middle_end, on_segment(middle_end, p_end, q_end)) <= most;
        }
        if !reached {
            continue;
        }
        // (the side of the triangle that the line lies on as the frame
        // starts; a line that goes through the triangle already asks
        // nothing of it in this frame)
        let side = kept_side(p, q, a, b, c);
        if side == 0.0 && (G.tries & 64u) != 0u {
            continue;
        }
        // (the radius that the triangle keeps off the line, as things are
        // when the frame starts)
        let goal = TRI_GOALS[2u * id.x].xyz;
        var kept_radius = contact_now(contact.radius, contact.bare, p, q, goal);
        if (contact.flags & 1u) != 0u {
            let owner = contact.flags >> 8u;
            kept_radius = kept(contact.radius, contact.bare, parts[bodies[body].parts + owner],
                capsules[first + owner], middle, goal);
        }
        FACE_RADII[tri.faces + f] = kept_radius;
        near |= 1u << f;
        if side > 0.0 {
            sides |= 1u << f;
        }
    }
    NEAR_LINES[2u * id.x] = near;
    NEAR_LINES[2u * id.x + 1u] = sides;
}

// Pass L00, once a frame: the two ends of every line for every set of
// capsules of the frame. `BATCH.count` is how many substeps the frame has.
fn line_ends_at(id: vec3<u32>) {
    let count = arrayLength(&lines);
    let l = id.x % count;
    let k = id.x / count;
    if k > BATCH.count {
        return;
    }
    let line = lines[l];
    let first = (k * G.bodies + line.body) * CAPS;
    let one = capsules[first + line.from_capsule];
    let other = capsules[first + line.to_capsule];
    LINE_ENDS[2u * id.x] = select(one.a, one.b, line.from_end == 1u);
    LINE_ENDS[2u * id.x + 1u] = select(other.a, other.b, line.to_end == 1u);
}

// What the body's lines ask of triangle `tri`'s corners (`at3` goes in as
// their places and comes out moved), and whether they ask anything.
// `touches` takes, for each corner that a line moved, the last such line's
// way and where along its capsule, and `whats` that capsule.
fn off_lines(
    tri: Tri,
    near: u32,
    at3: ptr<function, array<vec3<f32>, 3>>,
    touches: ptr<function, array<vec4<f32>, 3>>,
    whats: ptr<function, array<u32, 3>>,
) -> bool {
    let body = particles[tri.a].body;
    let st = step_of(body);
    let goal = (target_now(tri.a, st) + target_now(tri.b, st) + target_now(tri.c, st)) / 3.0;
    let s0 = at(S_START, tri.a);
    let s1 = at(S_START, tri.b);
    let s2 = at(S_START, tri.c);
    let w = vec3<f32>(free(tri.a), free(tri.b), free(tri.c));
    let part_base = bodies[body].parts;
    var pushed = false;
    for (var left = near; left != 0u; left &= left - 1u) {
        let f = countTrailingZeros(left);
        let contact = contacts[tri.faces + f];
        let line = lines[contact.capsule];
        let from_now = capsule_of(body, line.from_capsule, 1u);
        let to_now = capsule_of(body, line.to_capsule, 1u);
        let p = select(from_now.a.xyz, from_now.b.xyz, line.from_end == 1u);
        let q = select(to_now.a.xyz, to_now.b.xyz, line.to_end == 1u);
        let part = parts[part_base + line.capsule];
        let own = line.from_capsule == line.capsule && line.from_end == 0u
            && line.to_capsule == line.capsule && line.to_end == 1u;
        let shaped = own && (part.flags & SHAPED) != 0u;
        var bound = contact_now(contact.radius, contact.bare, p, q, goal);
        if shaped {
            bound = max(contact.radius, contact.bare) + FIT_MOST + G.thickness;
        }
        let p0 = (*at3)[0];
        let p1 = (*at3)[1];
        let p2 = (*at3)[2];
        if (tri.flags & 1u) != 0u {
            if !on_own_side((p0 + p1 + p2) / 3.0, goal, p, q) {
                continue;
            }
        }
        let low = min(p0, min(p1, p2)) - vec3<f32>(bound);
        let high = max(p0, max(p1, p2)) + vec3<f32>(bound);
        if any(min(p, q) > high) || any(max(p, q) < low) {
            continue;
        }
        let from_was = capsule_of(body, line.from_capsule, 0u);
        let to_was = capsule_of(body, line.to_capsule, 0u);
        let was_p = select(from_was.a.xyz, from_was.b.xyz, line.from_end == 1u);
        let was_q = select(to_was.a.xyz, to_was.b.xyz, line.to_end == 1u);
        // (nothing comes of a line that lies farther than its reach from
        // the triangle, on the same side of it as when the substep began)
        let middle = (p0 + p1 + p2) / 3.0;
        let around = max(distance(middle, p0), max(distance(middle, p1), distance(middle, p2)));
        if distance(middle, on_segment(middle, p, q)) >= around + bound {
            let face = cross(p1 - p0, p2 - p0);
            let face_was = cross(s1 - s0, s2 - s0);
            let turned = dot(face, face_was);
            let now = vec2<f32>(dot(p - p0, face), dot(q - p0, face));
            let then = vec2<f32>(dot(was_p - s0, face_was), dot(was_q - s0, face_was)) * turned;
            if (all(now > vec2<f32>(0.0)) && all(then > vec2<f32>(0.0)))
                || (all(now < vec2<f32>(0.0)) && all(then < vec2<f32>(0.0))) {
                continue;
            }
        }
        if crosses(was_p, was_q, s0, s1, s2) {
            continue;
        }
        let across = cross(p1 - p0, p2 - p0);
        if length(across) <= 1e-20 {
            continue;
        }
        let normal = normalize(across);
        let near = nearest_to_segment(p, q, p0, p1, p2);
        let on = p0 * near.shares.x + p1 * near.shares.y + p2 * near.shares.z;
        let away = on - near.on_line;
        var radius = bound;
        if shaped {
            radius = kept(contact.radius, contact.bare, part, capsule_of(body, line.capsule, 1u), on, goal);
        }
        let started = nearest_to_segment(was_p, was_q, s0, s1, s2);
        let start_on = s0 * started.shares.x + s1 * started.shares.y + s2 * started.shares.z;
        let start_normal = cross(s1 - s0, s2 - s0);
        let side = dot(start_on - started.on_line, start_normal) * dot(normal, start_normal);
        var way = normal;
        if side < 0.0 {
            way = -normal;
        }
        var depth = 0.0;
        if crosses(p, q, p0, p1, p2) {
            depth = max(dot(p - on, way), dot(q - on, way)) + radius;
        } else if all(near.shares > vec3<f32>(FACING)) {
            depth = radius - dot(away, way);
        } else {
            let far = length(away);
            if dot(away, way) <= 0.0 || far < 1e-6 {
                continue;
            }
            way = away / far;
            depth = radius - far;
        }
        depth = min(depth, G.max_step);
        let split = w * near.shares;
        let sum = dot(split, near.shares);
        if depth <= 0.0 || sum < 1e-9 {
            continue;
        }
        let posed = capsule_of(body, line.capsule, 1u);
        let along = axis_share(near.on_line, posed.a.xyz, posed.b.xyz);
        for (var c = 0u; c < 3u; c++) {
            if split[c] == 0.0 {
                continue;
            }
            (*at3)[c] += way * (depth * min(split[c] / sum, 1.0));
            (*touches)[c] = vec4<f32>(way, along);
            (*whats)[c] = line.capsule;
            pushed = true;
        }
    }
    return pushed;
}

fn lines_pass_at(id: vec3<u32>, batch: vec2<u32>) {
    if id.x >= batch.y || skips(5u) {
        return;
    }
    let t = order[batch.x + id.x];
    let near = NEAR_LINES[2u * t];
    if near == 0u {
        return;
    }
    let tri = tris[t];
    if step_of(particles[tri.a].body).felt_t.w == 0.0 {
        return;
    }
    var k = array<u32, 3>(tri.a, tri.b, tri.c);
    var at3 = array<vec3<f32>, 3>(at(S_A, tri.a), at(S_A, tri.b), at(S_A, tri.c));
    var touches: array<vec4<f32>, 3>;
    var whats = array<u32, 3>(NONE, NONE, NONE);
    if off_lines(tri, near, &at3, &touches, &whats) {
        for (var c = 0u; c < 3u; c++) {
            if whats[c] != NONE {
                D[S_TOUCH_WAY * G.particles + k[c]] = touches[c];
                D[S_TOUCH * G.particles + k[c]] = vec4<f32>(f32(whats[c]), 0.0, 0.0, 0.0);
            }
            if free(k[c]) > 0.0 {
                put(S_A, k[c], at3[c]);
            }
        }
    }
}

// Which of a triangle's `POINTS` lies nearest to the line from `p` to `q`:
// its shares, the way to it from the line, and how far that is, squared.
struct NearPoint {
    shares: vec3<f32>,
    off: vec3<f32>,
    far: f32,
}

fn nearest_point(p: vec3<f32>, q: vec3<f32>, a: vec3<f32>, b: vec3<f32>, c: vec3<f32>) -> NearPoint {
    var best = NearPoint(vec3<f32>(0.0), vec3<f32>(0.0), 3.0e38);
    for (var j = 0u; j < 7u; j++) {
        let s = POINTS[j];
        let x = a * s.x + b * s.y + c * s.z;
        let off = x - on_segment(x, p, q);
        let far = dot(off, off);
        if far < best.far {
            best = NearPoint(s, off, far);
        }
    }
    return best;
}

// Where the line from `p` to `q` goes through the triangle `a b c`: the
// triangle's shares there, and the line's share.
struct Through {
    some: bool,
    shares: vec3<f32>,
    share: f32,
}

fn goes_through(p: vec3<f32>, q: vec3<f32>, a: vec3<f32>, b: vec3<f32>, c: vec3<f32>) -> Through {
    let normal = cross(b - a, c - a);
    let dp = dot(p - a, normal);
    let dq = dot(q - a, normal);
    if dp * dq > 0.0 || dp == dq {
        return Through(false, vec3<f32>(0.0), 0.0);
    }
    let share = dp / (dp - dq);
    let on = inside(p + (q - p) * share, a, b, c);
    return Through(on.some, on.shares, share);
}

// The side of the triangle `a b c` that the line from `p` to `q` lies on:
// 1 when the triangle's face points away from the line, -1 when it points
// to it, and 0 when the line goes through the triangle. The one of the
// triangle's `POINTS` nearest to the line says.
fn kept_side(p: vec3<f32>, q: vec3<f32>, a: vec3<f32>, b: vec3<f32>, c: vec3<f32>) -> f32 {
    if goes_through(p, q, a, b, c).some {
        return 0.0;
    }
    let near = nearest_point(p, q, a, b, c);
    return select(-1.0, 1.0, dot(near.off, cross(b - a, c - a)) > 0.0);
}

// One point of a triangle kept off a line (`lines_points`). `shares` are
// the point's shares of the triangle's corners `c0`, `c1` and `c2`, and
// `w` says which corners are free. A point that lies within `radius` of
// the line from `p` to `q`, on the side `kept_way` of it, moves straight
// away from the line, and the corners move with it.
struct PointOff {
    moved: bool,
    way: vec3<f32>,
    // The place of the line that the point moved away from.
    on_line: vec3<f32>,
}

fn point_off_line(
    shares: vec3<f32>,
    p: vec3<f32>,
    q: vec3<f32>,
    radius: f32,
    kept_way: vec3<f32>,
    w: vec3<f32>,
    c0: ptr<function, vec3<f32>>,
    c1: ptr<function, vec3<f32>>,
    c2: ptr<function, vec3<f32>>,
) -> PointOff {
    let x = *c0 * shares.x + *c1 * shares.y + *c2 * shares.z;
    let on_line = on_segment(x, p, q);
    let off = x - on_line;
    let far = length(off);
    let split = w * shares;
    let sum = dot(split, shares);
    if far < 1e-6 || far >= radius || dot(off, kept_way) <= 0.0 || sum < 1e-9 {
        return PointOff(false, kept_way, on_line);
    }
    let way = off / far;
    let push = min(radius - far, G.max_step) * min(split / sum, vec3<f32>(1.0));
    *c0 += way * push.x;
    *c1 += way * push.y;
    *c2 += way * push.z;
    return PointOff(true, way, on_line);
}

// Pass E1 a cheaper way, once for each batch of triangles (`try=64`). In
// place of the nearest places of a triangle and a line, seven points of
// the triangle are each kept off the line as a particle would be: its
// corners, the middles of its edges and its middle. A line that goes
// through the triangle moves the place it goes through instead. The side
// that the triangle keeps the line on, and the radius it keeps off it, are
// the ones `near_lines` found when the frame started, and not the ones of
// the substep.
//
// What the lines `near` ask of triangle `t`. Its corners' places come in
// as `c0`, `c1` and `c2` and go out moved. `touches` takes, for each corner
// that a line moved, the last such line's way and where along its capsule,
// and `whats` that capsule.
struct Touches {
    first: vec4<f32>,
    second: vec4<f32>,
    third: vec4<f32>,
    whats: vec3<u32>,
}

fn points_off_lines(
    t: u32,
    tri: Tri,
    near: u32,
    c0: ptr<function, vec3<f32>>,
    c1: ptr<function, vec3<f32>>,
    c2: ptr<function, vec3<f32>>,
) -> Touches {
    let body = tri.body;
    let step_at = SUB.k * G.bodies + body;
    let sides = NEAR_LINES[2u * t + 1u];
    let w = vec3<f32>(vec3<u32>(tri.flags >> 1u, tri.flags >> 2u, tri.flags >> 3u) & vec3<u32>(1u));
    var p0 = *c0;
    var p1 = *c1;
    var p2 = *c2;
    let ends_at = 2u * (SUB.k + 1u) * arrayLength(&lines);
    var touch0 = vec4<f32>(0.0);
    var touch1 = vec4<f32>(0.0);
    var touch2 = vec4<f32>(0.0);
    var whats = vec3<u32>(NONE);
    for (var left = near; left != 0u; left &= left - 1u) {
        let f = countTrailingZeros(left);
        let asked = contacts[tri.faces + f];
        let radius = FACE_RADII[tri.faces + f];
        let p = LINE_ENDS[ends_at + 2u * asked.capsule].xyz;
        let q = LINE_ENDS[ends_at + 2u * asked.capsule + 1u].xyz;
        // (nothing comes of a line that lies farther than its radius from
        // the ball around the triangle)
        let middle = (p0 + p1 + p2) / 3.0;
        let around = sqrt(max(dot(p0 - middle, p0 - middle),
            max(dot(p1 - middle, p1 - middle), dot(p2 - middle, p2 - middle))));
        let from_line = middle - on_segment(middle, p, q);
        if dot(from_line, from_line) >= (radius + around) * (radius + around) {
            continue;
        }
        if (tri.flags & 1u) != 0u {
            let goal = mix(TRI_GOALS[2u * t].xyz, TRI_GOALS[2u * t + 1u].xyz, steps[step_at].shares.x);
            if !on_own_side(middle, goal, p, q) {
                continue;
            }
        }
        let face = cross(p1 - p0, p2 - p0);
        let squared = dot(face, face);
        if squared <= 1e-24 {
            continue;
        }
        let side = select(-1.0, 1.0, (sides & (1u << f)) != 0u);
        let kept_way = face * (side / sqrt(squared));
        let owner = asked.flags >> 8u;
        let posed = capsule_of(body, owner, 1u);
        let through = goes_through(p, q, p0, p1, p2);
        if through.some {
            let shares = through.shares;
            let on = p0 * shares.x + p1 * shares.y + p2 * shares.z;
            let depth = min(radius + max(dot(p - on, kept_way), dot(q - on, kept_way)), G.max_step);
            let split = w * shares;
            let sum = dot(split, shares);
            if depth <= 0.0 || sum < 1e-9 {
                continue;
            }
            let push = depth * min(split / sum, vec3<f32>(1.0));
            p0 += kept_way * push.x;
            p1 += kept_way * push.y;
            p2 += kept_way * push.z;
            let touch = vec4<f32>(kept_way, axis_share(mix(p, q, through.share), posed.a.xyz, posed.b.xyz));
            let moved = split != vec3<f32>(0.0);
            touch0 = select(touch0, touch, moved.x);
            touch1 = select(touch1, touch, moved.y);
            touch2 = select(touch2, touch, moved.z);
            whats = select(whats, vec3<u32>(owner), moved);
            continue;
        }
        let a = point_off_line(vec3<f32>(1.0, 0.0, 0.0), p, q, radius, kept_way, w, &p0, &p1, &p2);
        if a.moved {
            touch0 = vec4<f32>(a.way, axis_share(a.on_line, posed.a.xyz, posed.b.xyz));
            whats.x = owner;
        }
        let b = point_off_line(vec3<f32>(0.0, 1.0, 0.0), p, q, radius, kept_way, w, &p0, &p1, &p2);
        if b.moved {
            touch1 = vec4<f32>(b.way, axis_share(b.on_line, posed.a.xyz, posed.b.xyz));
            whats.y = owner;
        }
        let c = point_off_line(vec3<f32>(0.0, 0.0, 1.0), p, q, radius, kept_way, w, &p0, &p1, &p2);
        if c.moved {
            touch2 = vec4<f32>(c.way, axis_share(c.on_line, posed.a.xyz, posed.b.xyz));
            whats.z = owner;
        }
        let ab = point_off_line(vec3<f32>(0.5, 0.5, 0.0), p, q, radius, kept_way, w, &p0, &p1, &p2);
        if ab.moved {
            let touch = vec4<f32>(ab.way, axis_share(ab.on_line, posed.a.xyz, posed.b.xyz));
            touch0 = select(touch0, touch, w.x != 0.0);
            touch1 = select(touch1, touch, w.y != 0.0);
            whats = select(whats, vec3<u32>(owner), vec3<bool>(w.x != 0.0, w.y != 0.0, false));
        }
        let bc = point_off_line(vec3<f32>(0.0, 0.5, 0.5), p, q, radius, kept_way, w, &p0, &p1, &p2);
        if bc.moved {
            let touch = vec4<f32>(bc.way, axis_share(bc.on_line, posed.a.xyz, posed.b.xyz));
            touch1 = select(touch1, touch, w.y != 0.0);
            touch2 = select(touch2, touch, w.z != 0.0);
            whats = select(whats, vec3<u32>(owner), vec3<bool>(false, w.y != 0.0, w.z != 0.0));
        }
        let ca = point_off_line(vec3<f32>(0.5, 0.0, 0.5), p, q, radius, kept_way, w, &p0, &p1, &p2);
        if ca.moved {
            let touch = vec4<f32>(ca.way, axis_share(ca.on_line, posed.a.xyz, posed.b.xyz));
            touch0 = select(touch0, touch, w.x != 0.0);
            touch2 = select(touch2, touch, w.z != 0.0);
            whats = select(whats, vec3<u32>(owner), vec3<bool>(w.x != 0.0, false, w.z != 0.0));
        }
        let abc = point_off_line(vec3<f32>(1.0 / 3.0), p, q, radius, kept_way, w, &p0, &p1, &p2);
        if abc.moved {
            let touch = vec4<f32>(abc.way, axis_share(abc.on_line, posed.a.xyz, posed.b.xyz));
            touch0 = select(touch0, touch, w.x != 0.0);
            touch1 = select(touch1, touch, w.y != 0.0);
            touch2 = select(touch2, touch, w.z != 0.0);
            whats = select(whats, vec3<u32>(owner), w != vec3<f32>(0.0));
        }
    }
    *c0 = p0;
    *c1 = p1;
    *c2 = p2;
    return Touches(touch0, touch1, touch2, whats);
}

fn lines_points_at(id: vec3<u32>, batch: vec2<u32>) {
    if id.x >= batch.y || skips(5u) {
        return;
    }
    let t = order[batch.x + id.x];
    let near = NEAR_LINES[2u * t];
    if near == 0u {
        return;
    }
    let tri = tris[t];
    if steps[SUB.k * G.bodies + tri.body].felt_t.w == 0.0 {
        return;
    }
    var p0 = at(S_A, tri.a);
    var p1 = at(S_A, tri.b);
    var p2 = at(S_A, tri.c);
    let touched = points_off_lines(t, tri, near, &p0, &p1, &p2);
    if touched.whats.x != NONE {
        put(S_A, tri.a, p0);
        D[S_TOUCH_WAY * G.particles + tri.a] = touched.first;
        D[S_TOUCH * G.particles + tri.a] = vec4<f32>(f32(touched.whats.x), 0.0, 0.0, 0.0);
    }
    if touched.whats.y != NONE {
        put(S_A, tri.b, p1);
        D[S_TOUCH_WAY * G.particles + tri.b] = touched.second;
        D[S_TOUCH * G.particles + tri.b] = vec4<f32>(f32(touched.whats.y), 0.0, 0.0, 0.0);
    }
    if touched.whats.z != NONE {
        put(S_A, tri.c, p2);
        D[S_TOUCH_WAY * G.particles + tri.c] = touched.third;
        D[S_TOUCH * G.particles + tri.c] = vec4<f32>(f32(touched.whats.z), 0.0, 0.0, 0.0);
    }
}

// The same once a substep for all triangles, as `lines_mean` is to
// `lines_pass`: every triangle asks, and `lines_apply` then moves each
// particle as the triangle that asks the farthest move of it says.
fn lines_points_all_at(id: vec3<u32>) {
    let t = id.x;
    if t >= G.tris || skips(5u) {
        return;
    }
    let near = NEAR_LINES[2u * t];
    if near == 0u {
        return;
    }
    let tri = tris[t];
    if steps[SUB.k * G.bodies + tri.body].felt_t.w == 0.0 {
        return;
    }
    var k = array<u32, 3>(tri.a, tri.b, tri.c);
    var was = array<vec3<f32>, 3>(at(S_A, tri.a), at(S_A, tri.b), at(S_A, tri.c));
    var p0 = was[0];
    var p1 = was[1];
    var p2 = was[2];
    let touched = points_off_lines(t, tri, near, &p0, &p1, &p2);
    var now = array<vec3<f32>, 3>(p0, p1, p2);
    var touches = array<vec4<f32>, 3>(touched.first, touched.second, touched.third);
    for (var c = 0u; c < 3u; c++) {
        if touched.whats[c] == NONE {
            continue;
        }
        let slot = (t - bodies[tri.body].tris) * 3u + c;
        ASKS[2u * (t * 3u + c)] = vec4<f32>(now[c] - was[c], f32(touched.whats[c]));
        ASKS[2u * (t * 3u + c) + 1u] = touches[c];
        let far = min(u32(distance(now[c], was[c]) * 262144.0) + 1u, 65535u);
        atomicMax(&PUSHED[k[c]], (far << 16u) | (slot & 65535u));
    }
}

// Pass E1 another way, once a substep for all triangles: what the body's
// lines ask of each triangle's corners goes to `ASKS`, and each particle
// then moves as the triangle that asks the farthest move of it says
// (`lines_apply`). In `lines_pass` a triangle sees what the ones before
// it did, so the last word is close to the largest.
fn lines_mean_at(id: vec3<u32>) {
    if id.x >= G.tris || skips(5u) {
        return;
    }
    let near = NEAR_LINES[2u * id.x];
    if near == 0u {
        return;
    }
    let tri = tris[id.x];
    let body = particles[tri.a].body;
    if step_of(body).felt_t.w == 0.0 {
        return;
    }
    var k = array<u32, 3>(tri.a, tri.b, tri.c);
    var was = array<vec3<f32>, 3>(at(S_A, tri.a), at(S_A, tri.b), at(S_A, tri.c));
    var at3 = was;
    var touches: array<vec4<f32>, 3>;
    var whats = array<u32, 3>(NONE, NONE, NONE);
    if !off_lines(tri, near, &at3, &touches, &whats) {
        return;
    }
    for (var c = 0u; c < 3u; c++) {
        if whats[c] == NONE {
            continue;
        }
        let slot = (id.x - bodies[body].tris) * 3u + c;
        ASKS[2u * (id.x * 3u + c)] = vec4<f32>(at3[c] - was[c], f32(whats[c]));
        ASKS[2u * (id.x * 3u + c) + 1u] = touches[c];
        let far = min(u32(distance(at3[c], was[c]) * 262144.0) + 1u, 65535u);
        atomicMax(&PUSHED[k[c]], (far << 16u) | (slot & 65535u));
    }
}

fn lines_apply_at(id: vec3<u32>) {
    let i = id.x;
    if i >= G.particles {
        return;
    }
    let farthest = atomicExchange(&PUSHED[i], 0u);
    if farthest == 0u {
        return;
    }
    let slot = bodies[particles[i].body].tris * 3u + (farthest & 65535u);
    let asked = ASKS[2u * slot];
    put(S_A, i, at(S_A, i) + asked.xyz);
    D[S_TOUCH_WAY * G.particles + i] = ASKS[2u * slot + 1u];
    D[S_TOUCH * G.particles + i] = vec4<f32>(asked.w, 0.0, 0.0, 0.0);
}

// Pass E: the body. Each particle keeps off the floor, the trunk's
// backstop and its capsules (`Cloth::collide`).
fn collide_at(id: vec3<u32>) {
    if id.x < G.particles {
        collide_one(id.x, !skips(15u));
    }
}

// `culled`: only the capsules that lie within reach of the particle are
// looked at, each thread going through its own short list of them. Threads
// that run side by side then do their work in the same turns of the loop.
fn collide_one(i: u32, culled: bool) {
    let P = particles[i];
    let st = step_of(P.body);
    if st.felt_t.w == 0.0 || (P.flags & FREE) == 0u {
        return;
    }
    let touched = D[S_TOUCH_WAY * G.particles + i];
    var touch = Touch(i32(D[S_TOUCH * G.particles + i].x), touched.xyz, touched.w);
    var p = at(S_A, i);
    let goal = target_now(i, st);
    if skips(6u) {
        put(S_E, i, p);
        D[S_TOUCH_WAY * G.particles + i] = vec4<f32>(touch.way, touch.along);
        D[S_TOUCH * G.particles + i] = vec4<f32>(f32(touch.what), 0.0, 0.0, 0.0);
        return;
    }
    if st.wind.w > 0.0 && !skips(10u) {
        let up = st.up.xyz;
        let margin = max(G.thickness, FLOOR_MARGIN);
        let height = max(min(st.up.w, dot(goal, up) - margin), st.up.w - P.floor_drop);
        let above = dot(p, up) - height;
        if above < margin {
            p += up * (margin - above);
            touch = Touch(-2, up, 0.0);
        }
    }
    if P.stop != NONE && (P.flags & ONE_SIDED) == 0u && !skips(11u) {
        let posed = capsule_of(P.body, P.stop, 1u);
        let a = posed.a.xyz;
        let b = posed.b.xyz;
        let was = p;
        p = backstop(p, goal, a, b, contact_now(P.stop_radius, P.stop_bare, a, b, goal));
        if any(p != was) {
            touch = touch_capsule(P.stop, a, b, p);
        }
    }
    let outward = unit_or_zero(at(S_NORMAL, i));
    let part_base = bodies[P.body].parts;
    let count = min(P.contact_count, CAPS);
    let capsule_base = ((SUB.k + 1u) * G.bodies + P.body) * CAPS;
    var near = (1u << count) - 1u;
    if culled {
        near = 0u;
        for (var j = 0u; j < count; j++) {
            let k = capsule_base + contacts[P.contacts + j].capsule;
            let far = distance(p, on_segment(p, capsules[k].a.xyz, capsules[k].b.xyz));
            if far < contacts[P.contacts + j].reach + G.thickness + NEAR {
                near |= 1u << j;
            }
        }
    }
    var radii: array<f32, 16>;
    for (var left = near; left != 0u; left &= left - 1u) {
        let j = countTrailingZeros(left);
        let contact = contacts[P.contacts + j];
        let posed = capsule_of(P.body, contact.capsule, 1u);
        radii[j] = kept(contact.radius, contact.bare, parts[part_base + contact.capsule], posed, p, goal);
    }
    for (var lap = 0u; lap < 2u; lap++) {
        let started = p;
        for (var left = near; left != 0u; left &= left - 1u) {
            let j = countTrailingZeros(left);
            let contact = contacts[P.contacts + j];
            let posed = capsule_of(P.body, contact.capsule, 1u);
            let a = posed.a.xyz;
            let b = posed.b.xyz;
            if (P.flags & ONE_SIDED) != 0u && !on_own_side(p, goal, a, b) {
                continue;
            }
            let was = p;
            var along = p;
            if (parts[part_base + contact.capsule].flags & LOWER_LEG) != 0u && !skips(13u) {
                let out = out_along(p, a, b, radii[j], outward);
                if out.some {
                    along = out.place;
                }
            }
            p = pushed_out(along, goal, a, b, radii[j]);
            if any(p != was) && contact.flags != 0u && posed.b.w > 0.0 && !skips(12u) {
                let side = turned_by(posed.arc, side_of(contact));
                if on_far_half(p, side, a, b) {
                    p = out_toward(p, side, a, b, radii[j]);
                }
            }
            if any(p != was) {
                touch = touch_capsule(contact.capsule, a, b, p);
            }
        }
        if all(p == started) {
            break;
        }
    }
    // Still inside two capsules, such as thighs pressed together
    // (`between`).
    var found = 0u;
    var one = vec3<f32>(0.0);
    var other = vec3<f32>(0.0);
    for (var left = near; left != 0u && found < 2u; left &= left - 1u) {
        let j = countTrailingZeros(left);
        let contact = contacts[P.contacts + j];
        let posed = capsule_of(P.body, contact.capsule, 1u);
        let on_axis = on_segment(p, posed.a.xyz, posed.b.xyz);
        if distance(p, on_axis) < radii[j] + G.edge {
            if found == 0u {
                one = on_axis;
            } else {
                other = on_axis;
            }
            found += 1u;
        }
    }
    if found == 2u && !skips(14u) {
        var apart = vec3<f32>(0.0);
        if distance(one, other) > MEETING {
            apart = unit_or_zero(one - other);
        }
        let middle = (one + other) / 2.0;
        var off = p - middle;
        var way = off - apart * dot(off, apart);
        if length(way) <= 1e-20 {
            off = goal - middle;
            way = off - apart * dot(off, apart);
        }
        if length(way) > 1e-20 {
            way = normalize(way);
            for (var left = near; left != 0u; left &= left - 1u) {
                let j = countTrailingZeros(left);
                let contact = contacts[P.contacts + j];
                let posed = capsule_of(P.body, contact.capsule, 1u);
                let out = out_along(p, posed.a.xyz, posed.b.xyz, radii[j], way);
                if out.some {
                    p = out.place;
                    touch = Touch(i32(contact.capsule), way, axis_share(p, posed.a.xyz, posed.b.xyz));
                }
            }
        }
    }
    put(S_E, i, p);
    D[S_TOUCH_WAY * G.particles + i] = vec4<f32>(touch.way, touch.along);
    D[S_TOUCH * G.particles + i] = vec4<f32>(f32(touch.what), 0.0, 0.0, 0.0);
}

fn tangled(i: u32) -> bool {
    return atomicLoad(&TANGLED[i]) != 0u;
}

// The meeting of particle `point` and triangle `tri`, with the places of
// slot `src` (`Cloth::separate`): what it asks of the point, and of each
// corner as `-way * corners`.
struct OnTriangle {
    hit: bool,
    moved: vec3<f32>,
    way: vec3<f32>,
    corners: vec3<f32>,
}

fn on_triangle(point: u32, tri: Tri, src: u32) -> OnTriangle {
    var none = OnTriangle(false, vec3<f32>(0.0), vec3<f32>(0.0), vec3<f32>(0.0));
    if tri.a == point || tri.b == point || tri.c == point {
        return none;
    }
    let w = free(point);
    if w == 0.0 {
        return none;
    }
    if tangled(point) && (tangled(tri.a) || tangled(tri.b) || tangled(tri.c)) {
        return none;
    }
    let p = at(src, point);
    let pa = at(src, tri.a);
    let pb = at(src, tri.b);
    let pc = at(src, tri.c);
    let reach = vec3<f32>(G.fold);
    if any(p < min(pa, min(pb, pc)) - reach) || any(p > max(pa, max(pb, pc)) + reach) {
        return none;
    }
    let across = cross(pb - pa, pc - pa);
    if length(across) <= 1e-20 {
        return none;
    }
    let normal = normalize(across);
    let height = dot(p - pa, normal);
    if abs(height) > G.fold {
        return none;
    }
    let on = inside(p - normal * height, pa, pb, pc);
    if !on.some {
        return none;
    }
    let qa = at(S_START, tri.a);
    let qb = at(S_START, tri.b);
    let qc = at(S_START, tri.c);
    let start = at(S_START, point);
    let was = dot(start - qa, cross(qb - qa, qc - qa));
    var side = 1.0;
    if was < 0.0 {
        side = -1.0;
    }
    let gap = side * height - G.fold;
    if gap >= 0.0 {
        return none;
    }
    let corner = vec3<f32>(free(tri.a), free(tri.b), free(tri.c));
    let sum = w + dot(on.shares * on.shares, corner);
    if sum < 1e-9 {
        return none;
    }
    let lambda = -gap / sum;
    let way = normal * side;
    let corners = lambda * corner * on.shares;
    let surface_moved = (pa - way * corners.x - qa) * on.shares.x
        + (pb - way * corners.y - qb) * on.shares.y
        + (pc - way * corners.z - qc) * on.shares.z;
    var moved = way * (lambda * w);
    let relative = p + moved - start - surface_moved;
    let sliding = relative - way * dot(relative, way);
    let long = length(sliding);
    if long > 1e-9 {
        moved -= sliding * (min(G.self_friction * (-gap), long) / long);
    }
    return OnTriangle(true, moved, way, corners);
}

// The meeting of the edges `a b` and `c d`, with the places of slot `src`
// (`Cloth::separate_edges`): the way, and how far along it each of the
// four ends is asked to move.
struct OnEdge {
    hit: bool,
    way: vec3<f32>,
    ends: vec4<f32>,
}

fn on_edge(a: u32, b: u32, c: u32, d: u32, st: Step, src: u32) -> OnEdge {
    var none = OnEdge(false, vec3<f32>(0.0), vec4<f32>(0.0));
    if a == c || a == d || b == c || b == d {
        return none;
    }
    let pa = at(src, a);
    let pb = at(src, b);
    let pc = at(src, c);
    let pd = at(src, d);
    let space = max(max(min(pa, pb) - max(pc, pd), min(pc, pd) - max(pa, pb)), vec3<f32>(0.0));
    if dot(space, space) > G.fold * G.fold {
        return none;
    }
    if (tangled(a) || tangled(b)) && (tangled(c) || tangled(d)) {
        return none;
    }
    let w = vec4<f32>(free(a), free(b), free(c), free(d));
    if w.x + w.y + w.z + w.w == 0.0 {
        return none;
    }
    let near = closest_between(pa, pb, pc, pd);
    let s = near.share;
    let apart = near.on_first - near.on_second;
    if dot(apart, apart) > G.fold * G.fold {
        return none;
    }
    let cd = pd - pc;
    var t = 0.0;
    if dot(cd, cd) > 0.0 {
        t = clamp(dot(near.on_second - pc, cd) / dot(cd, cd), 0.0, 1.0);
    }
    let was = mix(at(S_START, a), at(S_START, b), s) - mix(at(S_START, c), at(S_START, d), t);
    var way = was;
    if length(way) <= 1e-20 {
        way = apart;
    }
    if length(way) <= 1e-20 {
        return none;
    }
    way = normalize(way);
    let skinned = mix(target_now(a, st), target_now(b, st), s) - mix(target_now(c, st), target_now(d, st), t);
    let fold = min(G.fold, length(skinned));
    let gap = dot(apart, way) - fold;
    if gap >= 0.0 {
        return none;
    }
    let shares = vec4<f32>(1.0 - s, s, -(1.0 - t), -t);
    let sum = dot(shares * shares, w);
    if sum < 1e-9 {
        return none;
    }
    return OnEdge(true, way, -gap * clamp(w * shares / sum, vec4<f32>(-1.0), vec4<f32>(1.0)));
}

// One more move asked of particle `i`.
fn ask(i: u32, move_: vec3<f32>) {
    let parts_ = vec3<i32>(round(move_ * ACC_SCALE));
    atomicAdd(&ACC[i * 4u], parts_.x);
    atomicAdd(&ACC[i * 4u + 1u], parts_.y);
    atomicAdd(&ACC[i * 4u + 2u], parts_.z);
    atomicAdd(&ACC[i * 4u + 3u], 1);
}

// Pass N0, once a frame: the ball around each triangle and each edge, with
// the places of slot `BATCH.first`.
fn bounds_pass_at(id: vec3<u32>) {
    let src = BATCH.first;
    if id.x < G.tris {
        let tri = tris[id.x];
        let a = at(src, tri.a);
        let b = at(src, tri.b);
        let c = at(src, tri.c);
        let middle = (a + b + c) / 3.0;
        let radius = max(distance(middle, a), max(distance(middle, b), distance(middle, c)));
        BOUNDS[id.x] = vec4<f32>(middle, radius);
    } else if id.x < G.tris + G.edges {
        let edge = edges[id.x - G.tris];
        let a = at(src, edge.a);
        let b = at(src, edge.b);
        var radius = distance(a, b) / 2.0;
        if edge.flags == 0u {
            radius = -1.0 - radius;
        }
        BOUNDS[id.x] = vec4<f32>((a + b) / 2.0, radius);
    }
}

// Pass N, once a frame after `bounds_pass`: what each particle and each
// edge can meet in this frame. A particle lists the triangles of its body
// that lie within the fold and `NEAR_SELF` of it, and an edge the later
// edges of its body. A thread first notes those whose ball is within
// reach, which costs little each. It then measures the true distance to
// each of them, so that threads side by side do that work in the same
// turns.
fn near_pass_at(id: vec3<u32>) {
    let src = BATCH.first;
    let reach = G.fold + NEAR_SELF;
    var list: array<u32, 64>;
    var noted = 0u;
    if id.x < G.particles {
        let i = id.x;
        let at_list = i * (LISTED + 1u);
        var kept = 0u;
        let P = particles[i];
        if step_of(P.body).felt_t.w != 0.0 && (P.flags & FREE) != 0u {
            let body = bodies[P.body];
            let p = at(src, i);
            for (var t = body.tris; t < body.tris + body.tri_count; t++) {
                let ball = BOUNDS[t];
                let off = p - ball.xyz;
                let far = ball.w + reach;
                if dot(off, off) <= far * far && noted < MEETS {
                    list[noted] = t;
                    noted++;
                }
            }
            for (var k = 0u; k < noted; k++) {
                let tri = tris[list[k]];
                if tri.a == i || tri.b == i || tri.c == i {
                    continue;
                }
                let on = closest_on_triangle(p, at(src, tri.a), at(src, tri.b), at(src, tri.c));
                if distance(p, on) <= reach && kept < LISTED {
                    kept++;
                    LISTS[at_list + kept] = list[k];
                }
            }
        }
        LISTS[at_list] = kept;
    } else if id.x < G.particles + G.edges {
        let e = id.x - G.particles;
        let at_list = id.x * (LISTED + 1u);
        var kept = 0u;
        let edge = edges[e];
        if step_of(particles[edge.a].body).felt_t.w != 0.0 {
            let body = bodies[particles[edge.a].body];
            let own = BOUNDS[G.tris + e];
            let radius = max(own.w, -1.0 - own.w);
            for (var j = e + 1u; j < body.edges + body.edge_count; j++) {
                let ball = BOUNDS[G.tris + j];
                if edge.flags == 0u && ball.w < 0.0 {
                    continue;
                }
                let off = own.xyz - ball.xyz;
                let far = radius + max(ball.w, -1.0 - ball.w) + reach;
                if dot(off, off) <= far * far && noted < MEETS {
                    list[noted] = j;
                    noted++;
                }
            }
            let pa = at(src, edge.a);
            let pb = at(src, edge.b);
            for (var k = 0u; k < noted; k++) {
                let other = edges[list[k]];
                if edge.a == other.a || edge.a == other.b || edge.b == other.a || edge.b == other.b {
                    continue;
                }
                let near = closest_between(pa, pb, at(src, other.a), at(src, other.b));
                if distance(near.on_first, near.on_second) <= reach && kept < LISTED {
                    kept++;
                    LISTS[at_list + kept] = list[k];
                }
            }
        }
        LISTS[at_list] = kept;
    }
}

// Pass F1, as often as the cloth's own collision is solved in a substep:
// each particle against the triangles, and each edge against the edges,
// that `near_pass` listed for it, with the places of slot `BATCH.first`.
// What each meeting asks of its four particles goes to `ACC`.
fn meet_pass_at(id: vec3<u32>, slots: vec2<u32>) {
    let src = slots.x;
    if id.x < G.particles {
        if skips(7u) {
            return;
        }
        let i = id.x;
        let at_list = i * (LISTED + 1u);
        let listed = LISTS[at_list];
        if listed == 0u || step_of(particles[i].body).felt_t.w == 0.0 {
            return;
        }
        for (var k = 1u; k <= listed; k++) {
            let tri = tris[LISTS[at_list + k]];
            let met = on_triangle(i, tri, src);
            if !met.hit {
                continue;
            }
            ask(i, met.moved);
            if met.corners.x != 0.0 {
                ask(tri.a, -met.way * met.corners.x);
            }
            if met.corners.y != 0.0 {
                ask(tri.b, -met.way * met.corners.y);
            }
            if met.corners.z != 0.0 {
                ask(tri.c, -met.way * met.corners.z);
            }
        }
    } else if id.x < G.particles + G.edges {
        if skips(8u) {
            return;
        }
        let at_list = id.x * (LISTED + 1u);
        let listed = LISTS[at_list];
        if listed == 0u {
            return;
        }
        let edge = edges[id.x - G.particles];
        let st = step_of(particles[edge.a].body);
        if st.felt_t.w == 0.0 {
            return;
        }
        for (var k = 1u; k <= listed; k++) {
            let other = edges[LISTS[at_list + k]];
            let met = on_edge(edge.a, edge.b, other.a, other.b, st, src);
            if !met.hit {
                continue;
            }
            if met.ends.x != 0.0 {
                ask(edge.a, met.way * met.ends.x);
            }
            if met.ends.y != 0.0 {
                ask(edge.b, met.way * met.ends.y);
            }
            if met.ends.z != 0.0 {
                ask(other.a, met.way * met.ends.z);
            }
            if met.ends.w != 0.0 {
                ask(other.b, met.way * met.ends.w);
            }
        }
    }
}

// Pass F2, after each `meet_pass`: each particle takes `G.relax` of the
// mean of what its meetings asked of it. It reads the slot `BATCH.first`
// and writes the slot `BATCH.count`.
fn apart_pass_at(id: vec3<u32>, slots: vec2<u32>) {
    let i = id.x;
    if i >= G.particles {
        return;
    }
    let P = particles[i];
    if step_of(P.body).felt_t.w == 0.0 {
        return;
    }
    var p = at(slots.x, i);
    let sum = vec3<f32>(vec3<i32>(
        atomicExchange(&ACC[i * 4u], 0),
        atomicExchange(&ACC[i * 4u + 1u], 0),
        atomicExchange(&ACC[i * 4u + 2u], 0),
    )) / ACC_SCALE;
    let count = f32(atomicExchange(&ACC[i * 4u + 3u], 0));
    if count > 0.0 && (P.flags & (FREE | UNPUSHED)) == FREE {
        p += sum / count * G.relax;
    }
    put(slots.y, i, p);
}

// Pass G: each particle that the body pushed keeps none of the push as
// speed (`Cloth::respond_contacts`). It reads the slot `BATCH.first`.
fn respond_at(id: vec3<u32>, slots: vec2<u32>) {
    let i = id.x;
    if i >= G.particles {
        return;
    }
    let P = particles[i];
    let st = step_of(P.body);
    if st.felt_t.w == 0.0 {
        return;
    }
    let p = at(slots.x, i);
    let start = at(S_START, i);
    var before = start;
    let what = i32(D[S_TOUCH * G.particles + i].x);
    if (P.flags & FREE) != 0u && what != -1 && !skips(9u) {
        let touched = D[S_TOUCH_WAY * G.particles + i];
        let uncollided = at(S_D, i);
        let depth = distance(at(S_E, i), uncollided);
        var surface = vec3<f32>(0.0);
        if what == -2 {
            surface = turned_by(st.delta_r, uncollided) + st.delta_t.xyz - carried(uncollided, st);
        } else {
            let was = capsule_of(P.body, u32(what), 0u);
            let now = capsule_of(P.body, u32(what), 1u);
            surface = mix(now.a.xyz, now.b.xyz, touched.w) - carried(mix(was.a.xyz, was.b.xyz, touched.w), st);
        }
        let relative = p - before - surface;
        let out = dot(relative, touched.xyz);
        if out > 0.0 {
            before += touched.xyz * out;
        }
        let sliding = relative - touched.xyz * out;
        let long = length(sliding);
        if long > 1e-9 {
            before += sliding * (min(G.friction * depth, long) / long);
        }
    }
    put(S_POS, i, p);
    put(S_PREV, i, before);
}

@compute @workgroup_size(64)
fn tangles(@builtin(global_invocation_id) id: vec3<u32>) { tangles_at(id); }
@compute @workgroup_size(64)
fn integrate(@builtin(global_invocation_id) id: vec3<u32>) { integrate_at(id); }
@compute @workgroup_size(64)
fn edges_pass(@builtin(global_invocation_id) id: vec3<u32>) { edges_pass_at(id, vec2<u32>(BATCH.first, BATCH.count)); }
@compute @workgroup_size(64)
fn folds_pass(@builtin(global_invocation_id) id: vec3<u32>) { folds_pass_at(id, vec2<u32>(BATCH.first, BATCH.count)); }
@compute @workgroup_size(64)
fn settle(@builtin(global_invocation_id) id: vec3<u32>) { settle_at(id); }
@compute @workgroup_size(64)
fn damp_pass(@builtin(global_invocation_id) id: vec3<u32>) { damp_pass_at(id); }
@compute @workgroup_size(64)
fn clamp_pass(@builtin(global_invocation_id) id: vec3<u32>) { clamp_pass_at(id); }
@compute @workgroup_size(64)
fn stretch_pass(@builtin(global_invocation_id) id: vec3<u32>) { stretch_pass_at(id); }
@compute @workgroup_size(64)
fn limit(@builtin(global_invocation_id) id: vec3<u32>) { limit_at(id); }
@compute @workgroup_size(64)
fn lines_pass(@builtin(global_invocation_id) id: vec3<u32>) { lines_pass_at(id, vec2<u32>(BATCH.first, BATCH.count)); }
@compute @workgroup_size(64)
fn collide(@builtin(global_invocation_id) id: vec3<u32>) { collide_at(id); }
@compute @workgroup_size(64)
fn collide_plain(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x < G.particles {
        collide_one(id.x, false);
    }
}
@compute @workgroup_size(64)
fn bounds_pass(@builtin(global_invocation_id) id: vec3<u32>) { bounds_pass_at(id); }
@compute @workgroup_size(64)
fn folds_mean(@builtin(global_invocation_id) id: vec3<u32>) { folds_mean_at(id); }
@compute @workgroup_size(64)
fn folds_apply(@builtin(global_invocation_id) id: vec3<u32>) { folds_apply_at(id); }
@compute @workgroup_size(64)
fn tame_pass(@builtin(global_invocation_id) id: vec3<u32>) { tame_pass_at(id, vec2<u32>(BATCH.first, BATCH.count)); }
@compute @workgroup_size(64)
fn ends_pass(@builtin(global_invocation_id) id: vec3<u32>) { ends_pass_at(id); }
@compute @workgroup_size(64)
fn near_lines(@builtin(global_invocation_id) id: vec3<u32>) { near_lines_at(id); }
@compute @workgroup_size(64)
fn line_ends(@builtin(global_invocation_id) id: vec3<u32>) { line_ends_at(id); }
@compute @workgroup_size(64)
fn lines_points(@builtin(global_invocation_id) id: vec3<u32>) { lines_points_at(id, vec2<u32>(BATCH.first, BATCH.count)); }
@compute @workgroup_size(64)
fn lines_points_all(@builtin(global_invocation_id) id: vec3<u32>) { lines_points_all_at(id); }
@compute @workgroup_size(64)
fn lines_mean(@builtin(global_invocation_id) id: vec3<u32>) { lines_mean_at(id); }
@compute @workgroup_size(64)
fn lines_apply(@builtin(global_invocation_id) id: vec3<u32>) { lines_apply_at(id); }
@compute @workgroup_size(64)
fn near_pass(@builtin(global_invocation_id) id: vec3<u32>) { near_pass_at(id); }
@compute @workgroup_size(64)
fn meet_pass(@builtin(global_invocation_id) id: vec3<u32>) { meet_pass_at(id, vec2<u32>(BATCH.first, BATCH.count)); }
@compute @workgroup_size(64)
fn apart_pass(@builtin(global_invocation_id) id: vec3<u32>) { apart_pass_at(id, vec2<u32>(BATCH.first, BATCH.count)); }
@compute @workgroup_size(64)
fn respond(@builtin(global_invocation_id) id: vec3<u32>) { respond_at(id, vec2<u32>(BATCH.first, BATCH.count)); }

// Batch `j` of body `body`, counting the batches of edges, then of hinges,
// then of triangles: its first entry in `order` and how many it has.
fn body_batch(body: u32, j: u32) -> vec2<u32> {
    let all = G.edge_batches + G.hinge_batches + G.tri_batches;
    let listed = G.body_batches + 2u * (body * all + j);
    return vec2<u32>(order[listed], order[listed + 1u]);
}

// A substep of one body up to its collision with the body, as the steps of
// one pass: each workgroup takes a body, its threads take the body's
// particles, or the edges, hinges or triangles of one of its batches, and a
// barrier ends each step. The passes of the cloth's own collision follow as
// passes of their own. It does what `integrate`, `edges_pass`,
// `folds_pass`, `settle`, `tame_pass`, `clamp_pass`, `limit`, the lines'
// passes and `collide` do one after the other.
@compute @workgroup_size(256)
fn substep(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) thread: u32) {
    let body = bodies[group.x];
    let particle = vec3<u32>(body.particles + thread, 0u, 0u);
    let has_particle = thread < body.particle_count;
    let item = vec3<u32>(thread, 0u, 0u);
    if has_particle {
        integrate_at(particle);
    }
    storageBarrier();
    for (var sweep = 0u; sweep < G.sweeps; sweep++) {
        for (var j = 0u; j < G.edge_batches; j++) {
            edges_pass_at(item, body_batch(group.x, j));
            storageBarrier();
        }
    }
    for (var j = 0u; j < G.hinge_batches; j++) {
        folds_pass_at(item, body_batch(group.x, G.edge_batches + j));
        storageBarrier();
    }
    if has_particle {
        settle_at(particle);
    }
    storageBarrier();
    if has_particle {
        clamp_pass_at(particle);
    }
    storageBarrier();
    for (var j = 0u; j < G.edge_batches; j++) {
        tame_pass_at(item, body_batch(group.x, j));
        storageBarrier();
    }
    if has_particle {
        limit_at(particle);
    }
    storageBarrier();
    let points = (G.tries & 64u) != 0u;
    for (var round = 0u; round < G.line_rounds; round++) {
        if thread < body.tri_count {
            lines_points_all_at(vec3<u32>(body.tris + thread, 0u, 0u));
        }
        storageBarrier();
        if has_particle {
            lines_apply_at(particle);
        }
        storageBarrier();
    }
    if G.line_rounds == 0u {
        for (var j = 0u; j < G.tri_batches; j++) {
            let batch = body_batch(group.x, G.edge_batches + G.hinge_batches + j);
            if points {
                lines_points_at(item, batch);
            } else {
                lines_pass_at(item, batch);
            }
            storageBarrier();
        }
    }
    if has_particle {
        collide_at(particle);
    }
}

// The rest of a body's substep as the steps of one pass, after `substep`:
// the cloth's own collision as often as `G.selfs` says, then the response
// to the body. A workgroup takes a body. Its first threads take the body's
// particles and the next ones its edges, as `meet_pass` has them. The
// places go from slot `S_E` to `S_F` and back, as the separate passes have
// them.
@compute @workgroup_size(1024)
fn substep_self(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) thread: u32) {
    let body = bodies[group.x];
    let particle = vec3<u32>(body.particles + thread, 0u, 0u);
    let has_particle = thread < body.particle_count;
    let edge = vec3<u32>(G.particles + body.edges + thread - body.particle_count, 0u, 0u);
    let has_edge = !has_particle && thread < body.particle_count + body.edge_count;
    var slots = vec2<u32>(S_E, S_F);
    for (var turn = 0u; turn < G.selfs; turn++) {
        if has_particle {
            meet_pass_at(particle, slots);
        } else if has_edge {
            meet_pass_at(edge, slots);
        }
        storageBarrier();
        if has_particle {
            apart_pass_at(particle, slots);
        }
        storageBarrier();
        slots = slots.yx;
    }
    if has_particle {
        respond_at(particle, slots);
    }
}

// A measurement of what a read costs, for `many`: each thread of a
// particle makes `count` reads and writes their sum. `kind` says what it
// reads. 30: a place's four numbers, at places far apart that are known
// ahead. 31: the same at places next to each other. 32: a whole particle
// record of 20 words. 33: one word of `order`, at the place the read
// before gave. 34: one word of `order` at places known ahead. 35: nothing.
// 36: as 30, one number of the four. 37 and 38: as 30 and 31 from `KEPT`,
// the workgroup's own memory. 39: as 30 within the first `KEPT_SIZE`
// places of the buffer.
var<workgroup> KEPT: array<vec4<f32>, KEPT_SIZE>;
const KEPT_SIZE: u32 = 1000u;

fn reads_at(id: vec3<u32>, kind: u32, count: u32) {
    let i = id.x;
    if i >= G.particles {
        return;
    }
    let size = 14u * G.particles;
    var sum = 0.0;
    var place = i;
    if kind == 37u || kind == 38u {
        KEPT[i % KEPT_SIZE] = vec4<f32>(f32(i));
    }
    for (var j = 0u; j < count; j++) {
        let far = i * 7u + j * 977u;
        switch kind {
            case 37u {
                let v = KEPT[far % KEPT_SIZE];
                sum += v.x + v.y + v.z + v.w;
            }
            case 38u {
                let v = KEPT[(i + j) % KEPT_SIZE];
                sum += v.x + v.y + v.z + v.w;
            }
            case 39u {
                let v = D[far % KEPT_SIZE];
                sum += v.x + v.y + v.z + v.w;
            }
            case 30u {
                let v = D[far % size];
                sum += v.x + v.y + v.z + v.w;
            }
            case 31u {
                let v = D[(i + j) % size];
                sum += v.x + v.y + v.z + v.w;
            }
            case 32u {
                let P = particles[far % G.particles];
                sum += f32(P.body + P.flags + P.pin + P.root + P.edges + P.edge_count + P.hinges + P.hinge_count);
                sum += f32(P.tris + P.tri_count + P.contacts + P.contact_count + P.stop + P.pad);
                sum += P.tether + P.lift + P.floor_drop + P.reach + P.stop_radius + P.stop_bare;
            }
            case 33u {
                place = order[place % G.edges];
                sum += f32(place);
            }
            case 34u {
                sum += f32(order[far % G.edges]);
            }
            case 36u {
                sum += D[far % size].x;
            }
            default {
                sum += f32(far % 7u);
            }
        }
    }
    D[S_A * G.particles + i] = vec4<f32>(sum);
}

// A measurement for `Runner::probe`: the step `BATCH.kind` solved
// `BATCH.steps` times in one pass, with a barrier after each time.
@compute @workgroup_size(256)
fn many(@builtin(global_invocation_id) id: vec3<u32>) {
    for (var phase = 0u; phase < BATCH.steps; phase++) {
        switch BATCH.kind {
            case 0u { integrate_at(id); }
            case 1u { edges_pass_at(id, vec2<u32>(BATCH.first, BATCH.count)); }
            case 2u { folds_pass_at(id, vec2<u32>(BATCH.first, BATCH.count)); }
            case 3u { settle_at(id); }
            case 4u { damp_pass_at(id); }
            case 5u { clamp_pass_at(id); }
            case 6u { stretch_pass_at(id); }
            case 7u { limit_at(id); }
            case 8u { lines_pass_at(id, vec2<u32>(BATCH.first, BATCH.count)); }
            case 9u { collide_at(id); }
            case 10u {
                meet_pass_at(id, vec2<u32>(BATCH.first, BATCH.count));
                storageBarrier();
                apart_pass_at(id, vec2<u32>(BATCH.first, BATCH.count));
            }
            case 11u { respond_at(id, vec2<u32>(BATCH.first, BATCH.count)); }
            case 12u { tangles_at(id); }
            case 13u {
                if id.x < G.particles {
                    collide_one(id.x, false);
                }
            }
            case 15u {
                lines_mean_at(id);
                storageBarrier();
                lines_apply_at(id);
            }
            case 17u { tame_pass_at(id, vec2<u32>(BATCH.first, BATCH.count)); }
            case 18u { lines_points_at(id, vec2<u32>(BATCH.first, BATCH.count)); }
            case 20u {
                lines_points_all_at(id);
                storageBarrier();
                lines_apply_at(id);
            }
            case 19u { line_ends_at(id); }
            case 16u {
                ends_pass_at(id);
                storageBarrier();
                near_lines_at(id);
            }
            case 14u {
                bounds_pass_at(id);
                storageBarrier();
                near_pass_at(id);
            }
            case 30u, 31u, 32u, 33u, 34u, 35u, 36u, 37u, 38u, 39u { reads_at(id, BATCH.kind, BATCH.first); }
            default {}
        }
        storageBarrier();
    }
}
