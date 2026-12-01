//! The border of the eye opening put in order, before the lids are made to close.
//!
//! The skin round each eye is MakeHuman's grid of rings and spokes (`lid_close::Rings`). Ring 3 is the lids' edge, and rings 2 and 1
//! are the lining that runs from the edge back to the eyeball, behind the lid. Sliders move the lid and its lining apart: on some
//! heads the lining sticks out past the edge into the opening, and the lid looks crumpled on itself. `tidy` makes the edge the
//! outermost line again, where the opening's outline was, and lays the lining behind it.
//!
//! Everything is in the eye's frame (`lid`): mm, the origin at the eyeball's centre, x toward the temple, y up, z forward.

use crate::lid::V3;
use crate::lid_close::{MARGIN, Rings};

/// How far a ring of the lining must stick out past the edge, in mm seen from the front, before the spoke is put in order.
const OUT: f64 = 0.5;
/// How far behind the edge, seen from the front, the back of the edge (ring 2) and the lining (ring 1) are laid, in mm.
const BEHIND: [f64; 2] = [0.8, 0.3];
/// How far in front of the eyeball the lining is laid, and the least the edge stands in front of it, in mm.
const ON_BALL: f64 = 0.3;
const EDGE_ON_BALL: f64 = 0.8;

/// Per spoke, how far the lining (rings 1 and 2) sticks out past the lids' edge into the opening, in mm seen from the front, the ring
/// that sticks out furthest, and the way into the opening there. `at` gives a head vertex's place in the eye's frame.
pub fn sticking_out(r: &Rings, at: &dyn Fn(usize) -> V3) -> Vec<Out> {
    let n = r.upper.len();
    let p = |k: usize, s: usize| at(r.at[k][s][0]);
    let edge: Vec<V3> = (0..n).map(|s| p(MARGIN, s)).collect();
    let middle = edge.iter().fold([0.0; 2], |m, q| {
        [m[0] + q[0] / n as f64, m[1] + q[1] / n as f64]
    });
    (0..n)
        .map(|s| {
            // the way into the opening, seen from the front: across the edge, toward the opening's middle
            let (a, b) = (edge[(s + n - 1) % n], edge[(s + 1) % n]);
            let along = [b[0] - a[0], b[1] - a[1]];
            let length = along[0].hypot(along[1]).max(1e-9);
            let mut inward = [-along[1] / length, along[0] / length];
            if inward[0] * (middle[0] - edge[s][0]) + inward[1] * (middle[1] - edge[s][1]) < 0.0 {
                inward = [-inward[0], -inward[1]];
            }
            let past = |q: V3| (q[0] - edge[s][0]) * inward[0] + (q[1] - edge[s][1]) * inward[1];
            let (ring, by) = (1..MARGIN)
                .map(|k| (k, past(p(k, s))))
                .fold((MARGIN, 0.0), |m, c| if c.1 > m.1 { c } else { m });
            Out { ring, by, inward }
        })
        .collect()
}

/// How the lining sticks out past the edge at one spoke (`sticking_out`).
pub struct Out {
    pub ring: usize,
    pub by: f64,
    pub inward: [f64; 2],
}

/// The vertices of the head that move, with their new places. `at` gives a head vertex's place, and `radii` are the eyeball's.
pub fn tidy(r: &Rings, at: &dyn Fn(usize) -> V3, radii: V3) -> Vec<(usize, V3)> {
    let n = r.upper.len();
    let p = |k: usize, s: usize| at(r.at[k][s][0]);
    let edge: Vec<V3> = (0..n).map(|s| p(MARGIN, s)).collect();
    let middle = edge.iter().fold([0.0; 2], |m, q| {
        [m[0] + q[0] / n as f64, m[1] + q[1] / n as f64]
    });
    // the eyeball's front at a place seen from the front
    let ball = |x: f64, y: f64| {
        radii[2]
            * (1.0 - (x / radii[0]).powi(2) - (y / radii[1]).powi(2))
                .max(0.0)
                .sqrt()
    };
    let mut out = Vec::new();
    for s in 0..n {
        // the way into the opening, seen from the front: across the edge, toward the opening's middle
        let (a, b) = (edge[(s + n - 1) % n], edge[(s + 1) % n]);
        let along = [b[0] - a[0], b[1] - a[1]];
        let length = along[0].hypot(along[1]);
        if length < 1e-6 {
            continue;
        }
        let mut inward = [-along[1] / length, along[0] / length];
        if inward[0] * (middle[0] - edge[s][0]) + inward[1] * (middle[1] - edge[s][1]) < 0.0 {
            inward = [-inward[0], -inward[1]];
        }
        let past = |q: V3| (q[0] - edge[s][0]) * inward[0] + (q[1] - edge[s][1]) * inward[1];
        let (furthest, by) = (1..MARGIN)
            .map(|k| (k, past(p(k, s))))
            .fold((MARGIN, 0.0), |m, c| if c.1 > m.1 { c } else { m });
        if by < OUT {
            continue;
        }
        // the edge goes where the lining stuck out, and the lining behind it, down to the eyeball
        let new = p(furthest, s);
        let new = [
            new[0],
            new[1],
            new[2].max(ball(new[0], new[1]) + EDGE_ON_BALL),
        ];
        let lay = |back: f64, share: f64| {
            let (x, y) = (new[0] - back * inward[0], new[1] - back * inward[1]);
            let on = ball(x, y) + ON_BALL;
            [x, y, on + share * (new[2] - on).max(0.0)]
        };
        let places = [lay(BEHIND[0], 0.0), lay(BEHIND[1], 0.5), new];
        for (k, place) in (1..=MARGIN).zip(places) {
            out.extend(r.at[k][s].iter().map(|&i| (i, place)));
        }
    }
    out
}
