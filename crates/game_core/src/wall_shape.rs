//! Real relief on rock walls. KOTOR's cliffs are a few large flat
//! triangles, so a rock material painted on them (`surface_walls`) looks
//! flat from the side however deep its normal map is: nothing sticks out
//! of the plane and the wall's outline stays straight. Here each rock wall
//! triangle is cut into small pieces and pushed into the rock, in bulges
//! and in layers. `kjk bake-walls` does it once for an area and writes the
//! result into a mod folder (`wall_bake`), which the game draws.
//!
//! The rock is only ever pushed in, so the paths, the walkmesh and what
//! stops a character stay where they were. The one exception is a pile of
//! soil at the foot of the wall (`soil_out`): the floor's soil seems to rise
//! against the rock, as if the rock had sunk into it. It stands up to
//! `SOIL_OUT_M` out over the floor, which only the eye sees. Where a rock wall
//! meets any other room face (the floor, a wall of another texture) it
//! does not move, and the push fades in over `FOOT_M` from that face, so
//! no gap opens between the wall and what it meets. That holds too where
//! KOTOR's wall goes on below the floor, which it often does: the floor's
//! edge would otherwise stand in the air in front of the moved wall.
//!
//! Neighbouring wall meshes must move alike, or cracks open between them.
//! So everything is decided from places in the game's space alone: a
//! corner moves along the mean of the normals of every rock wall face that
//! meets there (`AreaShape::build`, across the whole area), the push's
//! depth is a noise of the place, and an edge is cut by its length alone,
//! at its middle, so two triangles that share an edge cut it alike.
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use bevy::math::{Mat4, Vec3};
/// The size of the cells that sort the faces a wall stays on, in metres:
/// no fade reaches farther.
const FADE_M: f32 = 1.0;
/// Over how many metres from another face the push fades in. A longer fade
/// left a smooth band at the foot of every wall, which read as a plinth the
/// rock stood on, not as rock running into the floor.
const FOOT_M: f32 = 0.3;
/// Corners closer than this, in metres, are the same corner.
const WELD_M: f32 = 0.005;
/// How much the beds rise per metre along the game's X and Y.
const DIP: [f32; 2] = [0.07, 0.035];
/// The pile of soil at the foot of a wall: how far it stands out over the
/// floor, and how high it rises against the rock on average (from about
/// 0.45 to 1.55 times that along the wall).
pub const SOIL_OUT_M: f32 = 0.3;
pub const SOIL_HEIGHT_M: f32 = 0.35;
/// How far the pile sinks for each metre it stands out.
pub const SOIL_SINK: f32 = 0.4;
/// The most times a triangle is halved, so a huge one cannot make
/// millions of pieces.
const MOST_SPLITS: u32 = 10;
/// How the rock walls are shaped: from the rock's settings
/// (`surface_walls::Rock`).
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub depth: f32,
    pub size: f32,
    pub layer: f32,
    pub step: f32,
}
/// What the whole area tells each wall mesh: the mean normal of the rock
/// wall faces at each corner, and the faces a wall stays on or piles soil
/// against.
pub struct AreaShape {
    pub shape: Shape,
    /// The textures whose room faces are rock walls, in lower case.
    textures: Vec<String>,
    normals: HashMap<[i32; 3], Vec3>,
    /// Every room face that is not a rock wall: the wall stays put where it
    /// meets one. Those of the floor (the ground system's textures) are
    /// marked: the foot of a wall blends into them.
    faces: Faces,
}
/// A room face that is not a rock wall.
struct Face {
    corners: [Vec3; 3],
    /// Its normal turned upwards, for `Near::above`.
    up: Vec3,
    /// The lowest cell of `FADE_M` its box reaches, which decides which of
    /// two faces at the same distance `Near::above` reads (`Faces::near`).
    lo: [i32; 3],
    floor: bool,
}
/// The faces near the walls, sorted into cells of `FADE_M`. A cell holds
/// every face whose box comes within `FADE_M` of it, so one cell answers a
/// search. Only the cells a shaped wall can search are made: a search from
/// any other cell goes through every face, and is counted (`outside`).
struct Faces {
    faces: Vec<Face>,
    cells: HashMap<[i32; 3], Vec<u32>>,
    outside: AtomicUsize,
}
/// What lies within `FADE_M` of a place: the distance to the nearest face,
/// the distance to the nearest face of the floor (both `FADE_M` when none
/// is that close), and whether the place is above that floor face (on the
/// side its upward normal points to).
struct Near {
    pinned: f32,
    floor: f32,
    above: bool,
}
impl Faces {
    /// What lies within `FADE_M` of `p`.
    ///
    /// The cells of the first version of this code searched the 27 cells
    /// around `p` and took the first face they met at the smallest
    /// distance. A wall corner on a corner of the floor is at distance 0
    /// from several floor faces, and `above` depends on which one counts,
    /// so the same face is chosen here: the one whose box reaches the
    /// first of those cells (in X, then Y, then Z order), then the one
    /// added first.
    fn near(&self, p: Vec3) -> Near {
        todo!()
    }
    fn near_among(
        &self,
        p: Vec3,
        c: [i32; 3],
        ids: impl Iterator<Item = usize>,
    ) -> Near {
        todo!()
    }
}
fn weld_key(p: Vec3) -> [i32; 3] {
    todo!()
}
fn cell_key(p: Vec3) -> [i32; 3] {
    todo!()
}
/// Every cell of `FADE_M` from `lo` to `hi` that the slab within `reach` of
/// the plane of `t` crosses. A face whose plane is undefined, or a small
/// box, gives every cell of the box.
fn slab_cells(
    t: &[Vec3; 3],
    lo: [i32; 3],
    hi: [i32; 3],
    reach: f32,
    mut each: impl FnMut([i32; 3]),
) {
    todo!()
}
/// A room mesh as the area holds it: its triangles in the game's space.
pub struct RoomMesh<'a> {
    pub part: &'a asset_odyssey::model::MeshIr,
    pub to_game: Mat4,
}
impl RoomMesh<'_> {
    /// Its triangles in the game's space.
    fn triangles(&self) -> impl Iterator<Item = [Vec3; 3]> + '_ {
        let at = |i: u32| {
            self.to_game
                .transform_point3(Vec3::from_array(self.part.positions[i as usize]))
        };
        let count = self.part.positions.len();
        self.part
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .filter(move |t| t.iter().all(|&i| (i as usize) < count))
            .map(move |t| [at(t[0]), at(t[1]), at(t[2])])
    }
}
/// A shaped wall mesh, and how far each of its corners is from the floor
/// (`contact`), which `tangents` gives the shader.
pub struct Shaped {
    pub mesh: asset_odyssey::model::MeshIr,
    pub contact: Vec<f32>,
}
impl AreaShape {
    /// Reads every room mesh of the area (`rooms`), the rock walls among
    /// them by their texture (`textures`).
    /// `floor` names the ground's textures: the faces a wall's foot blends
    /// into. Without them, every face that is not a rock wall counts.
    /// `targets` are the meshes that will be shaped: only the faces near
    /// them are sorted into cells.
    pub fn build<'a>(
        shape: Shape,
        textures: &[String],
        floor: &[String],
        rooms: impl Iterator<Item = RoomMesh<'a>>,
        targets: &[RoomMesh],
    ) -> AreaShape {
        todo!()
    }
    /// Whether `part` is a rock wall this shapes.
    pub fn shapes(&self, part: &asset_odyssey::model::MeshIr) -> bool {
        todo!()
    }
    /// How many searches came from a place no cell was made for, and went
    /// through every face. More than none means `build` was given the wrong
    /// targets; the shape is still right.
    pub fn searches_outside(&self) -> usize {
        todo!()
    }
    /// The direction a corner at `p` (game space) moves out of the rock.
    fn normal_at(&self, p: Vec3, fallback: Vec3) -> Vec3 {
        todo!()
    }
    /// How high the soil piles against the rock at `p`.
    fn soil_height(&self, p: Vec3) -> f32 {
        todo!()
    }
    /// How far the pile of soil stands out from the rock at `p`, a curve
    /// that is `SOIL_OUT_M` (times its height's share) on the floor and
    /// meets the rock at the top of the pile. The distance is the shortest
    /// one to the floor in 3D, so the pile follows a path that climbs.
    fn soil_out(&self, p: Vec3, near: &Near) -> f32 {
        todo!()
    }
    /// How far `p` stands from the floor against twice its pile's height,
    /// from 0 on the floor to 1: the pile ends at 0.5. The shader paints
    /// the pile with the soil and fades it out above (`wall_surface`).
    fn contact(&self, p: Vec3) -> f32 {
        todo!()
    }
    /// How many metres the rock at `p` is pushed in, `pinned` metres from
    /// the nearest face that is not a rock wall.
    fn depth(&self, p: Vec3, pinned: f32) -> f32 {
        todo!()
    }
    /// One corner `c` moved into the rock: its place and normal in its
    /// node's space, and its `contact`.
    fn corner(
        &self,
        c: &Corner,
        to_game: Mat4,
        to_local: Mat4,
    ) -> ([f32; 3], [f32; 3], f32) {
        todo!()
    }
    /// `contact` for each corner of `part`, unshaped (`to_game` taking it
    /// to the game's space): a rock wall that keeps its shape, because it
    /// carries a light per corner, still blends into the soil.
    pub fn contacts(
        &self,
        part: &asset_odyssey::model::MeshIr,
        to_game: Mat4,
    ) -> Vec<f32> {
        todo!()
    }
    /// `part` (in its node's space, `to_game` taking it to the game's) cut
    /// into pieces and pushed into the rock, with normals that follow the
    /// new shape.
    pub fn shaped(&self, part: &asset_odyssey::model::MeshIr, to_game: Mat4) -> Shaped {
        todo!()
    }
    /// Every mesh of `targets` shaped, as `shaped`, on every core.
    pub fn shape_all(&self, targets: &[RoomMesh]) -> Vec<Shaped> {
        todo!()
    }
    /// The corners and triangles of `target` cut to the step.
    fn cut_mesh(&self, target: &RoomMesh) -> Cut {
        todo!()
    }
    /// Halves the edges of `t` longer than the step, then each piece again.
    fn cut(
        &self,
        t: [u32; 3],
        verts: &mut Vec<Corner>,
        middles: &mut HashMap<(u32, u32), u32>,
        out: &mut Vec<[u32; 3]>,
        depth: u32,
    ) {
        todo!()
    }
}
/// A mesh cut to the step: its corners and its triangles.
type Cut = (Vec<Corner>, Vec<[u32; 3]>);
#[derive(Clone, Copy)]
struct Corner {
    game: Vec3,
    out: Vec3,
    uv1: [f32; 2],
    uv2: [f32; 2],
}
impl Corner {
    /// The middle of the edge from `u` to `v`, the same whichever way it is
    /// walked.
    fn middle(u: &Corner, v: &Corner) -> Corner {
        todo!()
    }
}
/// The tangents the shader reads a wall's `contact` from: W carries it,
/// and XYZ is any direction along the surface, which nothing reads.
pub fn tangents(normals: &[[f32; 3]], contact: &[f32]) -> Vec<[f32; 4]> {
    todo!()
}
/// `work` for every number below `count`, on every core, `chunk` numbers
/// at a time, in order.
pub(crate) fn on_all_cores<T: Send>(
    count: usize,
    chunk: usize,
    work: impl Fn(usize) -> T + Sync,
) -> Vec<T> {
    todo!()
}
fn is_wall(textures: &[String], part: &asset_odyssey::model::MeshIr) -> bool {
    todo!()
}
/// A face's normal in the game's space, area weighted, turned to agree
/// with the mesh's own normals where it has them.
fn face_normal(
    part: &asset_odyssey::model::MeshIr,
    to_game: Mat4,
    t: &[u32],
    p: [Vec3; 3],
) -> Vec3 {
    todo!()
}
/// The distance from `p` to triangle `t` (Ericson, Real-Time Collision
/// Detection, 5.1.5).
fn triangle_distance(p: Vec3, t: &[Vec3; 3]) -> f32 {
    todo!()
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    todo!()
}
fn hash(x: i32, y: i32, z: i32) -> f32 {
    todo!()
}
/// Value noise from 0 to 1, smooth, one cell per unit.
fn value(p: Vec3) -> f32 {
    todo!()
}
/// How far a block of layer `layer` at `p` stands back, from 0 to 1. The
/// blocks are cells of a grid in the ground plane, 2 m on average, its
/// cells wandering in size, shifted for every layer. Inside a block the
/// value holds; it changes over the last 10 cm to the next block.
fn blocks(p: Vec3, layer: f32) -> f32 {
    todo!()
}
/// Octaves of `value`, each twice as fine and half as strong, from 0 to 1.
fn fbm(p: Vec3, octaves: u32) -> f32 {
    todo!()
}
