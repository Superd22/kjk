//! The tongue. 51 of KOTOR's 57 test heads have one: a sheet of about 30 triangles, about 45 mm wide, lying at the height of the lip line
//! from about 14 to 50 mm behind the lips. Its bone, `f_tonguetip_g`, sits at the sheet's back end and is a child of the jaw, so the talk
//! clip lifts the front of the tongue by turning the bone up to 49 degrees. Our tongue runs from the tongue bone to 4 mm behind the
//! lower front teeth, as wide as the lower teeth. Its top is a domed sheet. Under it the tongue has a body as deep as `THICK`, closed
//! at its tip and its back, so that a view from under the lip line meets the tongue and not the throat behind it. Its back follows
//! the jaw and its front the tongue bone, as on Bastila's KOTOR head.

use crate::V3;
use crate::shade::DEEP;

/// The gap between the tip of the tongue and the back of the lower front teeth, in metres.
const BEHIND_TEETH: f64 = 0.004;
/// How far the tongue's middle stands above its sides, and how far its top lies below the lower teeth's top, in metres. The middle
/// of its top lies 2 mm under the lower teeth's top, so that the lower teeth stand in front of it.
const DOME: f64 = 0.003;
const BELOW_TEETH: f64 = 0.005;
/// How far the tongue's back falls toward the throat, in metres. A flat tongue seen from above the lips filled the open mouth up to
/// the upper lip, and the dark throat behind it did not show.
const FALL: f64 = 0.012;
/// How far the tongue's underside lies below the top of its sides, and how much narrower it is than its top, in metres and as a share.
const THICK: f64 = 0.006;
const UNDER_WIDTH: f64 = 0.85;
/// The tongue's own colour before the mouth's darkness: a muted pink.
const PINK: V3 = [0.78, 0.45, 0.43];
/// How far the back of the tongue goes toward the mouth's darkness, so that the whole tongue still reads as pink when the mouth opens.
pub const SHADOW: f64 = 0.45;
const ACROSS: usize = 9;
const ALONG: usize = 8;

pub struct Tongue {
    /// Unshared triangle corners, three numbers each.
    pub positions: Vec<f32>,
    /// Each corner's weight on the tongue bone. The rest of its weight is on the jaw.
    pub weight: Vec<f32>,
    /// Each corner's colour, darker deeper behind the lips.
    pub colour: Vec<f32>,
    /// How far each corner's colour has gone from the tongue's pink to the mouth's darkness, from 0 to 1.
    pub dark: Vec<f32>,
    /// Each corner's place on the tongue's picture: across the tongue from its left side (0) to its right (1), and along it from
    /// its back (0) to its tip (1), which is the picture's top row.
    pub uv: Vec<f32>,
}

/// The colour a corner of the tongue takes when its darkness is `dark`, from 0 (the tongue's pink) to 1 (the mouth's darkness).
pub fn colour(dark: f64) -> V3 {
    [0, 1, 2].map(|k| PINK[k] * (1.0 + (DEEP[k] / PINK[k] - 1.0) * dark))
}

fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The tongue of a head in the head's axes (+Y up, +Z forward), from the tongue bone's place, the tops of the lower teeth from left to
/// right, and the depth of the lips' front.
pub fn tongue(bone: V3, lower_teeth_tops: &[V3], lip_front_z: f64) -> Tongue {
    let n = lower_teeth_tops.len();
    let middle = lower_teeth_tops[n / 2];
    let half_width = (lower_teeth_tops[n - 1][0] - lower_teeth_tops[0][0]).abs() / 2.0;
    let centre_x = (lower_teeth_tops[n - 1][0] + lower_teeth_tops[0][0]) / 2.0;
    let front = middle[2] - BEHIND_TEETH;
    let back = bone[2].min(front - 0.02);
    let top = middle[1] - BELOW_TEETH;
    let point = |i: usize, j: usize, under: bool| -> V3 {
        let u = 2.0 * i as f64 / (ACROSS - 1) as f64 - 1.0;
        let v = j as f64 / (ALONG - 1) as f64;
        let tip = ((v - 0.6) / 0.4).max(0.0);
        let narrow = if under { UNDER_WIDTH } else { 1.0 };
        let x = centre_x + u * half_width * (1.0 - 0.6 * tip * tip) * narrow;
        let follow = (bone[1] - top).min(0.0) * (1.0 - v) * 0.5 - FALL * (1.0 - v).powi(2);
        let y = if under { top - 0.004 - THICK } else { top + DOME * (1.0 - u * u) - 0.004 * u.powi(4) };
        [x, y + follow, back + (front - back) * v]
    };
    // Each cross-section of the tongue is a ring: the top from its left side to its right, then the underside from right to left.
    let ring = |j: usize| -> Vec<(V3, f32)> {
        let top = (0..ACROSS).map(|i| (point(i, j, false), i as f32 / (ACROSS - 1) as f32));
        let under = (0..ACROSS).rev().map(|i| (point(i, j, true), i as f32 / (ACROSS - 1) as f32));
        top.chain(under).collect()
    };
    let mut out = Tongue {
        positions: Vec::new(),
        weight: Vec::new(),
        colour: Vec::new(),
        dark: Vec::new(),
        uv: Vec::new(),
    };
    let corner = |out: &mut Tongue, p: V3, uv: [f32; 2]| {
        out.uv.extend(uv);
        out.positions.extend(p.map(|x| x as f32));
        out.weight.push(smoothstep(back, back + 0.6 * (front - back), p[2]) as f32);
        let dark = SHADOW * smoothstep(0.01, 0.045, lip_front_z - p[2]);
        out.colour.extend(colour(dark).map(|c| c as f32));
        out.dark.push(dark as f32);
    };
    let along = |j: usize| j as f32 / (ALONG - 1) as f32;
    for j in 0..ALONG - 1 {
        let (near, far) = (ring(j), ring(j + 1));
        for k in 0..near.len() {
            let l = (k + 1) % near.len();
            let (a, b, c, d) = ((near[k], along(j)), (near[l], along(j)), (far[l], along(j + 1)), (far[k], along(j + 1)));
            for ((p, u), v) in [a, c, b, a, d, c] {
                corner(&mut out, p, [u, v]);
            }
        }
    }
    // the tip and the back, each closed by a fan round the middle of its ring, wound to face away from the tongue
    for (j, outward) in [(ALONG - 1, true), (0, false)] {
        let edge = ring(j);
        let middle = edge.iter().fold([0.0; 3], |m, (p, _)| [0, 1, 2].map(|k| m[k] + p[k] / edge.len() as f64));
        for k in 0..edge.len() {
            let l = (k + 1) % edge.len();
            let (b, c) = if outward { (edge[l], edge[k]) } else { (edge[k], edge[l]) };
            corner(&mut out, middle, [0.5, along(j)]);
            corner(&mut out, b.0, [b.1, along(j)]);
            corner(&mut out, c.0, [c.1, along(j)]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn teeth() -> Vec<V3> {
        (0..5)
            .map(|i| {
                [
                    -0.02 + 0.01 * i as f64,
                    0.66,
                    0.14 - 0.01 * (i as f64 - 2.0).abs(),
                ]
            })
            .collect()
    }

    #[test]
    fn the_tongue_lies_behind_the_teeth_and_in_front_of_its_bone() {
        let t = tongue([0.0, 0.66, 0.10], &teeth(), 0.15);
        let z: Vec<f32> = t.positions.chunks(3).map(|p| p[2]).collect();
        let max = z.iter().copied().fold(f32::MIN, f32::max);
        let min = z.iter().copied().fold(f32::MAX, f32::min);
        assert!((max - 0.136).abs() < 1e-6, "{max}");
        assert!((min - 0.10).abs() < 1e-6, "{min}");
    }

    #[test]
    fn the_back_follows_the_jaw_and_the_front_the_tongue_bone() {
        let t = tongue([0.0, 0.66, 0.10], &teeth(), 0.15);
        let at = |z: f32| {
            t.positions
                .chunks(3)
                .zip(&t.weight)
                .find(|(p, _)| (p[2] - z).abs() < 1e-6)
                .map(|(_, w)| *w)
                .unwrap()
        };
        assert_eq!(at(0.10), 0.0);
        assert_eq!(at(0.136), 1.0);
    }
}
