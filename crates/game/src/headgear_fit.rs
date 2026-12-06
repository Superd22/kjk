//! Headgear fitted to our head (issue 51, plan in
//! docs/research/2026-12-06-headgear-and-head-size.md). KOTOR hangs every
//! mask, rigid and unscaled, on the head model's `gogglehook`, placed for
//! that KOTOR head. Our head keeps the KOTOR head's node tree, so without
//! this its masks would hang where the KOTOR head had its brow, at the
//! KOTOR head's size, whatever the sliders do.
//!
//! Before our meshes replace the KOTOR head's, `note_kotor` measures that
//! head: its brow bone, its hook and its skull's size. Each time our head
//! takes a new shape, `fit` moves the hook to keep the place it had from
//! the brow, with that offset scaled by how much bigger or smaller our skull
//! is along each axis than the KOTOR skull, and scales the mask by the
//! same amount. It then pushes every vertex of the mask that sits inside
//! our skin, or closer to it than `GAP_MM`, back out along the skin's
//! normal, with a smooth fall-off so the mask does not crease.

use std::collections::BTreeMap;
use std::sync::Mutex;

use asset_odyssey::model::ModelIr;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use crate::scene::SceneModel;

/// The bone our head's brow is read from.
const BROW: &str = "f_mdbrw_g";

/// The smallest gap left between a mask and our skin, in metres.
const GAP: f32 = GAP_MM / 1000.0;
const GAP_MM: f32 = 1.5;
/// How far above `GAP` the push starts to fade in, in metres.
const BLEND: f32 = 0.004;
/// How far from the skin a mask vertex may be and still be pushed.
const REACH: f32 = 0.04;
/// The skull may scale a mask by no less and no more than this.
const SCALES: (f32, f32) = (0.75, 1.35);

/// A KOTOR head as its masks were made for: its brow bone's place, its
/// hook's rest transform and its skull's size, in the head model's space.
#[derive(Clone, Copy, Debug)]
pub struct KotorFit {
    brow: Vec3,
    hook: Mat4,
    skull: Vec3,
}

/// Our head's shape as last built: its skin's vertices and normals, its
/// brow bone's place, and the rest transform of the hook's parent, in the
/// head model's space.
#[derive(Clone, Debug, Default)]
pub struct Shape {
    pub skin: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub brow: Vec3,
    pub parent: Mat4,
}

/// The headgear fit of one head: the KOTOR head it replaced, its hook's
/// node, our shape, and whether the hook and its mask follow that shape.
#[derive(Clone, Debug)]
pub struct Gear {
    kotor: KotorFit,
    pub hook: usize,
    pub parent: Option<usize>,
    pub shape: Option<Shape>,
    pub fitted: bool,
}

/// The KOTOR heads measured so far, by model name.
static KOTOR: Mutex<BTreeMap<String, KotorFit>> = Mutex::new(BTreeMap::new());

/// Measures the KOTOR head `ir` before our meshes replace its own, so that
/// its masks can be moved onto our head later (`gear_of`).
pub fn note_kotor(ir: &ModelIr) {
    let world = |i: usize| crate::scene::to_mat4(&ir.nodes[i].world);
    let (Some(brow), Some(hook)) = (
        ir.node_index(BROW),
        ir.node_index(asset_odyssey::hooks::HEADGEAR_HOOK),
    ) else {
        return;
    };
    let brow = world(brow).w_axis.truncate();
    let points = ir.meshes.iter().flat_map(|mesh| {
        let at = world(mesh.node);
        mesh.positions
            .iter()
            .map(move |p| at.transform_point3(Vec3::from_array(*p)))
    });
    let Some(skull) = skull(points, brow) else {
        return;
    };
    let fit = KotorFit {
        brow,
        hook: world(hook),
        skull,
    };
    KOTOR
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert(ir.name.to_ascii_lowercase(), fit);
}

/// The headgear fit of a head model `ir` whose meshes are ours, with the
/// shape its meshes and bones have now (`skin`, its vertices and normals):
/// none when the KOTOR head it replaced was not measured or has no hook.
pub fn gear_of(ir: &ModelIr, skin: Option<(Vec<Vec3>, Vec<Vec3>)>) -> Option<Gear> {
    let kotor = *KOTOR
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&ir.name.to_ascii_lowercase())?;
    let hook = ir.node_index(asset_odyssey::hooks::HEADGEAR_HOOK)?;
    let parent = ir.nodes[hook].parent;
    let world = |i: usize| crate::scene::to_mat4(&ir.nodes[i].world);
    let shape = skin.and_then(|(skin, normals)| {
        Some(Shape {
            skin,
            normals,
            brow: world(ir.node_index(BROW)?).w_axis.truncate(),
            parent: parent.map_or(Mat4::IDENTITY, world),
        })
    });
    Some(Gear {
        kotor,
        hook,
        parent,
        fitted: false,
        shape,
    })
}

/// The skull's size: the width and depth of the points above the brow, and
/// the height of the highest one over it. None without such points.
fn skull(points: impl Iterator<Item = Vec3>, brow: Vec3) -> Option<Vec3> {
    let (low, high) = points
        .filter(|p| p.z >= brow.z)
        .fold(None, |bounds: Option<(Vec3, Vec3)>, p| {
            Some(bounds.map_or((p, p), |(low, high)| (low.min(p), high.max(p))))
        })?;
    Some(Vec3::new(high.x - low.x, high.y - low.y, high.z - brow.z))
}

/// Where the hook goes on `shape`, as a transform in the head model's
/// space, and the scale along the head's axes it gives its mask.
fn hook_on(kotor: &KotorFit, shape: &Shape) -> Option<(Mat4, Vec3)> {
    let ours = skull(shape.skin.iter().copied(), shape.brow)?;
    let scale = (ours / kotor.skull.max(Vec3::splat(1e-4))).clamp(Vec3::splat(SCALES.0), Vec3::splat(SCALES.1));
    let (_, turn, place) = kotor.hook.to_scale_rotation_translation();
    let place = shape.brow + scale * (place - kotor.brow);
    Some((Mat4::from_rotation_translation(turn, place), scale))
}

/// The scale along the head's axes `scale`, as a scale along the axes of
/// a node turned by `turn`, as near as a scale along its own axes can be.
fn local_scale(turn: Quat, scale: Vec3) -> Vec3 {
    let axes = Mat3::from_quat(turn);
    Vec3::from_array([axes.x_axis, axes.y_axis, axes.z_axis].map(|axis| (axis * axis).dot(scale)))
}

/// The rest places of a mask's mesh vertices, kept the first time the mask
/// is fitted, so that each fit starts again from the mask as made.
#[derive(Component)]
pub struct MaskRest(Vec<[f32; 3]>);

/// Each head whose shape changed: its hook moved and scaled onto that
/// shape, and the mask that hangs on it pushed out of the skin.
#[allow(clippy::type_complexity)]
pub fn fit(
    mut commands: Commands,
    mut heads: Query<&mut crate::our_head::OurHeadModel>,
    mut transforms: Query<&mut Transform>,
    (children, parents): (Query<&Children>, Query<&ChildOf>),
    models: Query<&SceneModel>,
    parts: Query<(&Mesh3d, Option<&MaskRest>)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for mut head in &mut heads {
        let Some(hook_entity) = head.node(head.gear.as_ref().map(|gear| gear.hook)) else {
            continue;
        };
        let Some(gear) = head.gear.as_mut().filter(|gear| !gear.fitted) else {
            continue;
        };
        let Some(shape) = &gear.shape else {
            continue;
        };
        let Some((hook, scale)) = hook_on(&gear.kotor, shape) else {
            continue;
        };
        gear.fitted = true;
        let (_, turn, _) = hook.to_scale_rotation_translation();
        let local = shape.parent.inverse() * hook;
        let (_, local_turn, local_place) = local.to_scale_rotation_translation();
        let size = local_scale(turn, scale);
        if let Ok(mut transform) = transforms.get_mut(hook_entity) {
            *transform = Transform {
                translation: local_place,
                rotation: local_turn,
                scale: size,
            };
        }
        let hook = hook * Mat4::from_scale(size);
        let near = Near::of(&shape.skin);
        for mask in children.get(hook_entity).into_iter().flatten() {
            let Ok(model) = models.get(*mask) else {
                continue;
            };
            for &node in &model.nodes {
                let Some(within) = within(node, *mask, (&transforms, &parents)) else {
                    continue;
                };
                for part in children.get(node).into_iter().flatten() {
                    let Ok((mesh, rest)) = parts.get(*part) else {
                        continue;
                    };
                    let own = transforms.get(*part).map_or(Mat4::IDENTITY, |t| t.to_matrix());
                    let to_head = hook * within * own;
                    // the first fit gives the mask a mesh of its own, as
                    // the same mask on another head shares the one it has
                    let (handle, rest) = match rest {
                        Some(rest) => (mesh.0.clone(), rest.0.clone()),
                        None => {
                            let Some(own) = meshes.get(&mesh.0).cloned() else {
                                continue;
                            };
                            let Some(VertexAttributeValues::Float32x3(rest)) =
                                own.attribute(Mesh::ATTRIBUTE_POSITION).cloned()
                            else {
                                continue;
                            };
                            let handle = meshes.add(own);
                            commands
                                .entity(*part)
                                .insert((Mesh3d(handle.clone()), MaskRest(rest.clone())));
                            (handle, rest)
                        }
                    };
                    let Some(mut mesh) = meshes.get_mut(&handle) else {
                        continue;
                    };
                    let pushed = pushed(&rest, to_head, (&near, shape));
                    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, VertexAttributeValues::Float32x3(pushed));
                }
            }
        }
    }
}

/// The transform of node entity `node` within its mask model, whose root
/// is `root`: its parents' rest transforms up to the root.
fn within(node: Entity, root: Entity, (transforms, parents): (&Query<&mut Transform>, &Query<&ChildOf>)) -> Option<Mat4> {
    let mut at = Mat4::IDENTITY;
    let mut entity = node;
    while entity != root {
        at = transforms.get(entity).ok()?.to_matrix() * at;
        entity = parents.get(entity).ok()?.parent();
    }
    Some(at)
}

/// The vertices `rest` of a mask mesh, which `to_head` takes into the head
/// model's space, each pushed out of the skin of `shape` as far as it is
/// closer to it than `GAP`, with the push fading out by `GAP + BLEND`.
fn pushed(rest: &[[f32; 3]], to_head: Mat4, (near, shape): (&Near, &Shape)) -> Vec<[f32; 3]> {
    let back = to_head.inverse();
    let edge = GAP + BLEND;
    rest.iter()
        .map(|p| {
            let at = to_head.transform_point3(Vec3::from_array(*p));
            let Some(k) = near.nearest(at, &shape.skin) else {
                return *p;
            };
            let (skin, normal) = (shape.skin[k], shape.normals[k].normalize_or_zero());
            let off = at - skin;
            let gap = off.dot(normal);
            if off.length() > REACH || gap >= edge {
                return *p;
            }
            // continuous with the vertex's own gap at `edge`, with the same
            // slope there, and nearing `GAP` as the vertex sinks deeper
            let wanted = GAP + BLEND * ((gap - edge) / BLEND).exp();
            back.transform_point3(at + normal * (wanted - gap)).to_array()
        })
        .collect()
}

/// The skin's vertices sorted into cubes `CELL` wide, to find the nearest
/// one to a point quickly.
struct Near {
    cells: BTreeMap<[i32; 3], Vec<usize>>,
}

const CELL: f32 = 0.02;

impl Near {
    fn of(points: &[Vec3]) -> Near {
        let mut cells: BTreeMap<[i32; 3], Vec<usize>> = BTreeMap::new();
        for (i, p) in points.iter().enumerate() {
            cells.entry(Near::cell(*p)).or_default().push(i);
        }
        Near { cells }
    }

    fn cell(p: Vec3) -> [i32; 3] {
        (p / CELL).floor().as_ivec3().to_array()
    }

    /// The nearest of `points` to `at` within `REACH`, as far as the cubes
    /// around it hold one.
    fn nearest(&self, at: Vec3, points: &[Vec3]) -> Option<usize> {
        let [x, y, z] = Near::cell(at);
        let span = (REACH / CELL).ceil() as i32;
        let mut best: Option<(usize, f32)> = None;
        for dx in -span..=span {
            for dy in -span..=span {
                for dz in -span..=span {
                    for &i in self.cells.get(&[x + dx, y + dy, z + dz]).into_iter().flatten() {
                        let d = points[i].distance_squared(at);
                        if best.is_none_or(|(_, b)| d < b) {
                            best = Some((i, d));
                        }
                    }
                }
            }
        }
        best.map(|(i, _)| i)
    }
}
