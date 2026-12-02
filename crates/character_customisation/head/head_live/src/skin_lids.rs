//! The upper lids of the head's own skin (`head_eyes::lid_close`): each eye's lid bone (`eyellid` for the eye "L", `eyerlid` for "R")
//! is placed at a hinge found on the new shape, and the skin of the upper lid is hung from it, so the body clips' turn of those bones
//! closes the eye with no lid piece.
//!
//! Each eye is read in its own frame round its eyeball's centre, in the head frame the readings use (`Kit::lid_frame`), as the lid
//! pieces are (`lids`).

use crate::Kit;
use crate::lids::Frame;
use head_eyes::lid_close::{Rings, hood, rig};

/// The turn of the lid bones that closes the upper lids, in degrees.
pub use head_eyes::lid::CLIP_TURN_DEG;

type V3 = [f64; 3];

/// Per eye ("L" first), the skin's vertices that hang from its lid bone and the normal each takes when the lid is closed.
pub type ShutNormals = [Vec<(u32, [f32; 3])>; 2];

/// Both eyes' closing lids.
pub struct SkinLids {
    /// Each eye's hinge, where its lid bone goes, in the KOTOR head model's space.
    pub pivots: [[f32; 3]; 2],
    /// Each eye's hinge line in the KOTOR head model's space, a unit vector: the lid closes by a turn of `CLIP_TURN_DEG` about it,
    /// counterclockwise seen from its tip.
    pub axes: [[f64; 3]; 2],
    /// Each eye's moved vertices of the head, with their weights on its lid bone.
    pub weights: [Vec<(usize, f32)>; 2],
    /// The vertices of the head the hood rule moves (`head_eyes::lid_close::hood`) and their new places, in viewer 2's frame: where
    /// the upper lid's edge stands far in front of the lower lid's, the edge moves back so that it can close onto it.
    pub moved: Vec<(usize, V3)>,
}

/// An eye in its own frame, round its eyeball's centre in the head frame (`Kit::lid_frame`), the eye "L" first: x toward the temple,
/// y up and z forward, in mm.
pub(crate) struct EyeFrame {
    pub(crate) centre: V3,
    /// -1 for the eye whose frame is mirrored.
    pub(crate) mx: f64,
    pub(crate) radii: V3,
}

impl EyeFrame {
    pub(crate) fn to(&self, frame: &Frame, p: V3) -> V3 {
        let l = frame.local(p);
        [(l[0] - self.centre[0]) * self.mx, l[1] - self.centre[1], l[2] - self.centre[2]]
    }

    pub(crate) fn back(&self, frame: &Frame, q: V3) -> V3 {
        frame.world([q[0] * self.mx + self.centre[0], q[1] + self.centre[1], q[2] + self.centre[2]])
    }
}

impl Kit {
    /// The line the lid turns about through `hinge` in the eye's frame, in the KOTOR head model's space: the frame's x, turned round
    /// if the frame is mirrored there, so that the turn that closes the lid is counterclockwise about it.
    fn hinge_axis(&self, eye: &EyeFrame, frame: &Frame, hinge: V3) -> [f64; 3] {
        let at = |q: V3| self.point(eye.back(frame, q)).map(f64::from);
        let pivot = at(hinge);
        let axis = unit(sub(at([hinge[0] + 1.0, hinge[1], hinge[2]]), pivot));
        let probe = [hinge[0], hinge[1] + 5.0, hinge[2] + 5.0];
        let (from, to) = (at(probe), at(head_eyes::lid::turn(probe, hinge, CLIP_TURN_DEG)));
        let miss = |axis: [f64; 3]| dist(add(pivot, rotate(sub(from, pivot), axis, CLIP_TURN_DEG)), to);
        if miss(axis) <= miss(axis.map(|x| -x)) { axis } else { axis.map(|x| -x) }
    }

    /// Eye `e`'s frame on the head whose vertices are `world` (viewer 2's frame): the eyeball's centre moves and scales with the eye's
    /// centre vertices, as the eyeballs do.
    pub(crate) fn eye_frame(&self, world: &[V3], frame: &Frame, e: usize) -> EyeFrame {
        let ((was, r0), (now, r1)) = (self.own_eyes[e], self.eye(world, e));
        let s = (r1 / r0.max(1e-9)) as f32;
        let own = [0, 1, 2].map(|k| self.eyeball_centres[3 * e + k]);
        let centre = frame.local(self.from_kotor([0, 1, 2].map(|k| now[k] + (own[k] - was[k]) * s)));
        let mx = if centre[0] >= 0.0 { 1.0 } else { -1.0 };
        let radii = [0, 1, 2].map(|k| f64::from(self.eyeball_radii[3 * e + k]) * f64::from(s) * frame.scale());
        EyeFrame { centre, mx, radii }
    }

    /// Both eyes' closing lids on the head whose vertices are `world` (viewer 2's frame). None when the kit does not hold the eyeballs'
    /// centres and radii.
    pub fn skin_lids(&self, world: &[V3]) -> Option<SkinLids> {
        if self.lid_frame.len() != 13
            || self.eyeball_centres.len() != 6
            || self.eyeball_radii.len() != 6
        {
            return None;
        }
        let frame = Frame::of(&self.lid_frame);
        let rings = Rings::both();
        let mut out = SkinLids {
            pivots: [[0.0; 3]; 2],
            axes: [[0.0; 3]; 2],
            weights: [Vec::new(), Vec::new()],
            moved: Vec::new(),
        };
        for e in 0..2 {
            let eye = self.eye_frame(world, &frame, e);
            let r = &rings[usize::from(eye.mx < 0.0)];
            if r.at.iter().flatten().flatten().any(|&i| i >= world.len()) {
                return None;
            }
            let moved = hood(r, &|i| eye.to(&frame, world[i]), eye.radii);
            let at: std::collections::HashMap<usize, V3> = moved.iter().copied().collect();
            let lid = rig(r, &|i| at.get(&i).copied().unwrap_or_else(|| eye.to(&frame, world[i])), eye.radii);
            let hinge = [0.0, lid.hinge[0], lid.hinge[1]];
            out.pivots[e] = self.point(eye.back(&frame, hinge));
            out.axes[e] = self.hinge_axis(&eye, &frame, hinge);
            out.weights[e] = lid.weights.iter().map(|&(i, w)| (i, w as f32)).collect();
            out.moved.extend(moved.iter().map(|&(i, q)| (i, eye.back(&frame, q))));
        }
        Some(out)
    }
}

/// The normals the skin's vertices on the lid bones need, in the KOTOR head model's space, so that once the lids are closed and the
/// skin is skinned, each normal is the closed skin's own: per eye, each of its vertices and that normal. `skin` are the open skin's
/// places, `joints` and `weights` each vertex's bones, `bones` the lid bones' places in `Meta::bones` for "L" and "R", and `normals`
/// gives a skin's normals from its places.
pub(crate) fn shut_normals(
    lids: &SkinLids,
    skin: &[[f32; 3]],
    (joints, weights): (&[[u16; 4]], &[[f32; 4]]),
    bones: [Option<u16>; 2],
    normals: impl Fn(&[[f32; 3]]) -> Vec<[f32; 3]>,
) -> ShutNormals {
    let share = |i: usize, e: usize| -> f64 { (0..4).filter(|&k| Some(joints[i][k]) == bones[e]).map(|k| f64::from(weights[i][k])).sum() };
    let mut closed = skin.to_vec();
    for (i, place) in closed.iter_mut().enumerate() {
        for e in 0..2 {
            let w = share(i, e);
            if w > 0.0 {
                let (p, pivot) = (place.map(f64::from), lids.pivots[e].map(f64::from));
                let shut = add(pivot, rotate(sub(p, pivot), lids.axes[e], CLIP_TURN_DEG));
                *place = add(p, scale(sub(shut, p), w)).map(|x| x as f32);
            }
        }
    }
    let mut out = [Vec::new(), Vec::new()];
    for (i, normal) in normals(&closed).into_iter().enumerate() {
        for (e, list) in out.iter_mut().enumerate() {
            let w = share(i, e);
            if w <= 0.0 {
                continue;
            }
            // the skinning turns a normal by the weights' blend of the bones' turns: undo that blend
            let blend = |v: [f64; 3]| add(scale(rotate(v, lids.axes[e], CLIP_TURN_DEG), w), scale(v, 1.0 - w));
            let columns = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(blend);
            let Some(undone) = solve(columns, normal.map(f64::from)) else { continue };
            list.push((i as u32, unit(undone).map(|x| x as f32)));
        }
    }
    out
}

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: V3, s: f64) -> V3 {
    a.map(|x| x * s)
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dist(a: V3, b: V3) -> f64 {
    dot(sub(a, b), sub(a, b)).sqrt()
}

fn unit(a: V3) -> V3 {
    scale(a, 1.0 / dot(a, a).sqrt().max(1e-12))
}

/// `v` turned by `deg` degrees counterclockwise about the unit vector `axis` (Rodrigues).
fn rotate(v: V3, axis: V3, deg: f64) -> V3 {
    let (s, c) = deg.to_radians().sin_cos();
    add(add(scale(v, c), scale(cross(axis, v), s)), scale(axis, dot(axis, v) * (1.0 - c)))
}

/// The x for which the matrix of `columns` times x is `b`, or None when the matrix has no inverse.
fn solve(columns: [V3; 3], b: V3) -> Option<V3> {
    let det = dot(columns[0], cross(columns[1], columns[2]));
    if det.abs() < 1e-9 {
        return None;
    }
    Some([
        dot(b, cross(columns[1], columns[2])) / det,
        dot(columns[0], cross(b, columns[2])) / det,
        dot(columns[0], cross(columns[1], b)) / det,
    ])
}

/// A vertex's four bones and their weights with the share `w` on `bone`, and no more: whatever the vertex held on that bone before
/// is dropped. The other bones keep the rest in their own proportions, and the smallest of them gives its place up.
pub(crate) fn hung(own: ([u16; 4], [f32; 4]), bone: u16, w: f32) -> ([u16; 4], [f32; 4]) {
    let (mut joints, mut shares) = own;
    let held = (0..4).any(|k| joints[k] == bone && shares[k] > 0.0);
    if !held && w <= 0.0 {
        return own;
    }
    for k in 0..4 {
        if joints[k] == bone {
            shares[k] = 0.0;
        }
    }
    let least = (0..4)
        .min_by(|&a, &b| shares[a].total_cmp(&shares[b]))
        .expect("four bones");
    shares[least] = 0.0;
    if shares.iter().sum::<f32>() <= 0.0 {
        // a vertex that no other bone holds stays with its first bone for the rest
        shares[usize::from(least == 0)] = 1.0;
    }
    let rest: f32 = shares.iter().sum();
    for s in &mut shares {
        *s *= (1.0 - w) / rest;
    }
    joints[least] = bone;
    shares[least] = w;
    (joints, shares)
}

#[cfg(test)]
mod tests {
    use super::hung;

    #[test]
    fn a_hung_vertex_keeps_its_other_bones_in_proportion() {
        let (joints, shares) = hung(([4, 7, 9, 0], [0.6, 0.3, 0.1, 0.0]), 21, 0.5);
        assert_eq!(joints, [4, 7, 9, 21]);
        for (got, want) in shares.iter().zip([0.3, 0.15, 0.05, 0.5]) {
            assert!((got - want).abs() < 1e-6);
        }
    }

    #[test]
    fn a_share_the_vertex_already_held_on_the_bone_is_replaced() {
        let (joints, shares) = hung(([4, 21, 0, 0], [0.5, 0.5, 0.0, 0.0]), 21, 0.2);
        assert!(
            (joints
                .iter()
                .zip(&shares)
                .filter(|(j, _)| **j == 21)
                .map(|(_, s)| s)
                .sum::<f32>()
                - 0.2)
                .abs()
                < 1e-6
        );
        assert!((shares.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        let (_, shares) = hung(([4, 21, 0, 0], [0.5, 0.5, 0.0, 0.0]), 21, 0.0);
        assert!((shares[0] - 1.0).abs() < 1e-6);
    }
}
