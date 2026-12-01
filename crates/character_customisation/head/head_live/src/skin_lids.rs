//! The upper lids of the head's own skin (`head_eyes::lid_close`): each eye's lid bone (`eyellid` for the eye "L", `eyerlid` for "R")
//! is placed at a hinge found on the new shape, and the skin of the upper lid is hung from it, so the body clips' turn of those bones
//! closes the eye with no lid piece.
//!
//! Each eye is read in its own frame round its eyeball's centre, in the head frame the readings use (`Kit::lid_frame`), as the lid
//! pieces are (`lids`).

use crate::Kit;
use crate::lids::Frame;
use head_eyes::lid_close::{Rings, rig};

/// The turn of the lid bones that closes the upper lids, in degrees.
pub use head_eyes::lid::CLIP_TURN_DEG;

type V3 = [f64; 3];

/// Both eyes' closing lids.
pub struct SkinLids {
    /// Each eye's hinge, where its lid bone goes, in the KOTOR head model's space.
    pub pivots: [[f32; 3]; 2],
    /// Each eye's moved vertices of the head, with their weights on its lid bone.
    pub weights: [Vec<(usize, f32)>; 2],
}

impl Kit {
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
            weights: [Vec::new(), Vec::new()],
        };
        for e in 0..2 {
            // the eyeball's centre moves and scales with the eye's centre vertices, as the eyeballs do
            let ((was, r0), (now, r1)) = (self.own_eyes[e], self.eye(world, e));
            let s = (r1 / r0.max(1e-9)) as f32;
            let own = [0, 1, 2].map(|k| self.eyeball_centres[3 * e + k]);
            let centre =
                frame.local(self.from_kotor([0, 1, 2].map(|k| now[k] + (own[k] - was[k]) * s)));
            let mx = if centre[0] >= 0.0 { 1.0 } else { -1.0 };
            let to = |p: V3| [(p[0] - centre[0]) * mx, p[1] - centre[1], p[2] - centre[2]];
            let radii = [0, 1, 2]
                .map(|k| f64::from(self.eyeball_radii[3 * e + k]) * f64::from(s) * frame.scale());
            let r = &rings[usize::from(mx < 0.0)];
            if r.at.iter().flatten().flatten().any(|&i| i >= world.len()) {
                return None;
            }
            let lid = rig(r, &|i| to(frame.local(world[i])), radii);
            out.pivots[e] = self.point(frame.world([
                centre[0],
                lid.hinge[0] + centre[1],
                lid.hinge[1] + centre[2],
            ]));
            out.weights[e] = lid.weights.iter().map(|&(i, w)| (i, w as f32)).collect();
        }
        Some(out)
    }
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
