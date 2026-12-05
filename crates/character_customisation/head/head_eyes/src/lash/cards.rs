//! The lash drawn as cards, a prototype beside the band (`lash::build`) and the single hairs (`hairs`): a thin strip along each lid's
//! edge that carries a picture of overlapping wisps, as games draw lashes.
//!
//! In the eye's frame (`lid`): mm, x toward the temple, y up and z forward.
//!
//! 1. Every `STEP` mm along each lid's edge from `Row::start`, a line leaves the lid the way a hair of `hairs` does there: forward,
//!    turned away from the eye by `Row::lift`, fanned toward the nose or the temple by up to `Row::splay` at the ends, and bent evenly
//!    away from the eye by `Row::curl`. It is as long as such a hair: shortest at the inner corner, longest two thirds of the way out.
//! 2. The lines side by side make the strip. Its first texture coordinate is the way along the lid in widths of the picture
//!    (`Card::tile` mm each), and its second runs from 0 at the root to 1 at the free edge.
//! 3. Each upper row has `LAYERS` strips, each a little shorter, more turned up and further along the picture than the one before, so
//!    that the wisps of one show between the wisps of the next.
//! 4. No point of a strip lies behind the front-most skin: where the lid's skin overhangs the edge, the strip comes forward with it.
//! 5. An upper strip hangs from the lid bone with its root's weight and shortens toward its root by `SHUT_SHORTEN` as the lid closes.
//!    A lower strip does not move.

use super::hairs::Row;
use super::{Edge, Lash, Sliders, add, build, dot, scale, sub, unit};
use crate::lid::V3;

/// The lash's strips.
#[derive(Clone, Copy, Debug)]
pub struct Card {
    pub upper: Row,
    pub lower: Row,
    /// How many mm along the lid one width of the wisps' picture covers: wider spreads the wisps out.
    pub tile: f64,
}

pub const WOMAN: Card = Card {
    upper: Row { count: 0, length: 8.5, lift: 25.0, curl: 45.0, splay: 35.0, start: 0.04 },
    lower: Row { count: 0, length: 3.5, lift: 35.0, curl: 15.0, splay: 30.0, start: 0.1 },
    tile: 6.0,
};

pub const MAN: Card = Card {
    upper: Row { count: 0, length: 6.5, lift: 30.0, curl: 30.0, splay: 30.0, start: 0.06 },
    lower: Row { count: 0, length: 2.5, lift: 35.0, curl: 10.0, splay: 25.0, start: 0.14 },
    tile: 7.5,
};

/// The spacing of the strip's lines along the lid, in mm.
const STEP: f64 = 0.25;
/// The points along each line, root and tip included.
const POINTS: usize = 6;
/// How many strips the upper row has.
const LAYERS: usize = 2;
/// How far in front of the lid's edge a root sits, in mm.
const ROOT_LIFT: f64 = 0.05;
/// The share of its length an upper strip loses toward its root when the lid is fully closed.
const SHUT_SHORTEN: f64 = 0.35;

/// How long the line at `t` is, its place along the row from the inner corner (0) to the outer one (1), as a share of the longest.
fn length_at(t: f64) -> f64 {
    let rise = (t / 0.65).clamp(0.0, 1.0);
    let fall = ((t - 0.85) / 0.15).clamp(0.0, 1.0);
    let ends = (t / 0.06).clamp(0.0, 1.0).min(((1.0 - t) / 0.04).clamp(0.0, 1.0));
    (0.45 + 0.55 * rise * rise * (3.0 - 2.0 * rise)) * (1.0 - 0.25 * fall) * (0.3 + 0.7 * ends)
}

/// One strip: `line` gives a place and a weight at a share of the row's lid edge, `away` is the way out of the eye across the face (up
/// for the upper row, down for the lower one), `layer` how far this strip is down the row's stack, and `shuts` whether it shortens as
/// the lid closes. `edge_skin` gives the front-most skin's depth in front of a point, which the strip stays in front of.
#[allow(clippy::too_many_arguments)]
fn strip(
    out: &mut Lash,
    row: &Row,
    line: &dyn Fn(f64) -> (V3, f64),
    edge_skin: &dyn Fn(V3) -> Option<f64>,
    span: f64,
    away: f64,
    tile: f64,
    layer: usize,
    shuts: bool,
) {
    let stations = ((span * (1.0 - row.start)) / STEP).ceil().max(2.0) as usize;
    let first = out.positions.len() as u32;
    let mut along_mm = 0.0;
    let mut last_root: Option<V3> = None;
    let l = layer as f64;
    for i in 0..=stations {
        let t = row.start + (1.0 - row.start) * i as f64 / stations as f64;
        let (root, w) = line(t);
        let (a, _) = line((t + 0.01).min(1.0));
        let (b, _) = line((t - 0.01).max(0.0));
        if let Some(r) = last_root {
            along_mm += dot(sub(root, r), sub(root, r)).sqrt();
        }
        last_root = Some(root);
        let along = unit([a[0] - b[0], a[1] - b[1], 0.0]).unwrap_or([1.0, 0.0, 0.0]);
        let out_dir = [-along[1] * away, along[0] * away, 0.0];
        let lift = (row.lift + 12.0 * l).to_radians();
        let fan = (row.splay * (2.0 * t - 1.0)).to_radians();
        let d = unit(add(add(scale([0.0, 0.0, 1.0], lift.cos()), scale(out_dir, lift.sin())), scale(along, fan.tan()))).unwrap_or([0.0, 0.0, 1.0]);
        let n = unit(sub(out_dir, scale(d, dot(out_dir, d)))).unwrap_or(out_dir);
        let length = row.length * length_at(t) * (1.0 - 0.18 * l);
        let curl = row.curl.to_radians();
        let step = length / (POINTS - 1) as f64;
        let mut p = add(root, [0.0, 0.0, ROOT_LIFT + 0.03 * l]);
        let normal = unit(add([0.0, 0.0, 1.0], scale(out_dir, 0.5))).unwrap_or([0.0, 0.0, 1.0]);
        for j in 0..POINTS {
            if j > 0 {
                let s = (j as f64 - 0.5) / (POINTS - 1) as f64;
                p = add(p, scale(add(scale(d, (curl * s).cos()), scale(n, (curl * s).sin())), step));
            }
            // where the lid's skin overhangs the edge, the strip comes out in front of it
            if let Some(z) = edge_skin(p) {
                p[2] = p[2].max(z + ROOT_LIFT);
            }
            out.positions.push(p);
            out.roots.push(root);
            out.on_lower.push(!shuts);
            out.weights.push(w);
            out.shut.push(if shuts { scale(sub(root, p), SHUT_SHORTEN) } else { [0.0; 3] });
            out.strands.push([along_mm / tile + 0.37 * l, j as f64 / (POINTS - 1) as f64]);
            out.hair_normals.push(normal);
        }
    }
    let at = |i: usize, j: usize| first + (i * POINTS + j) as u32;
    for i in 1..=stations {
        for j in 1..POINTS {
            out.triangles.push([at(i - 1, j - 1), at(i, j - 1), at(i - 1, j)]);
            out.triangles.push([at(i - 1, j), at(i, j - 1), at(i, j)]);
        }
    }
}

/// One eye's lash as cards.
pub fn build_cards(edge: &Edge, card: &Card) -> Lash {
    let last = (edge.points.len() - 1) as f64;
    let upper_line = |t: f64| edge.at(t * last);
    let lower = &edge.lower;
    let lower_line = |t: f64| {
        let f = t * (lower.len() - 1) as f64;
        let i = (f.floor() as usize).min(lower.len() - 2);
        let u = f - i as f64;
        let p = add(scale(lower[i], 1.0 - u), scale(lower[i + 1], u));
        let z = edge.skin_depth(p[0], p[1]).map_or(p[2], |z| z.max(p[2]));
        ([p[0], p[1], z], 0.0)
    };
    let skin = |p: V3| edge.skin_depth(p[0], p[1]);
    let mut out = Lash { hairs: true, skirt: build(edge, &Sliders::default()).skirt, ..Lash::default() };
    for layer in 0..LAYERS {
        strip(&mut out, &card.upper, &upper_line, &skin, edge.length(), 1.0, card.tile, layer, true);
    }
    if lower.len() >= 2 {
        let span: f64 = lower.windows(2).map(|w| dot(sub(w[1], w[0]), sub(w[1], w[0])).sqrt()).sum();
        strip(&mut out, &card.lower, &lower_line, &skin, span, -1.0, card.tile * 0.8, 0, false);
    }
    out
}
