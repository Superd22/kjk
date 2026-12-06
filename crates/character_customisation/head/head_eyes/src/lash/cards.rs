//! The lash drawn as cards, a prototype beside the band (`lash::build`) and the single hairs (`hairs`): a thin strip along each lid's
//! rim that carries a picture of overlapping wisps, as games draw lashes.
//!
//! In the eye's frame (`lid`): mm, x toward the temple, y up and z forward.
//!
//! 1. Every `STEP` mm along each lid's rim (`Edge::rim_at`: the skin's own vertices round the opening) from `Row::start`, a line leaves
//!    the rim: forward, turned away from the eye by `Row::lift`, fanned toward the nose or the temple by up to `Row::splay` at the ends,
//!    and bent evenly away from the eye by `Row::curl`. It is shortest at the inner corner and longest two thirds of the way out.
//! 2. Each line's root is glued to the rim (`Glue`): it lies on the mesh's edge between two of the rim's vertices, and the game hangs
//!    the whole line from those two vertices' bones, so that the root moves with the rim as the skin does.
//! 3. Past its root, no point of a line lies less than `CLEAR` in front of the front-most skin (`Edge::front_skin`): where the lid's
//!    skin overhangs the rim, or the lower lid curves forward at the inner corner, the line comes out from under it.
//! 4. The lines side by side make the strip. Its first texture coordinate is the way along the rim in widths of the picture
//!    (`Card::tile` mm each for the upper strips, `LOWER_TILE` for the lower one). The picture holds the upper strips' wisps in
//!    its bottom half and the lower strip's in its top half (`head_live::lash::wisp_picture`), so the second coordinate runs from the
//!    bottom of the strip's half at the root to `TIP_V` of the half at the free edge, short of the half's top so that its smoothing
//!    never reaches the other half.
//! 5. The upper row has `LAYERS` strips, each a little shorter, more turned up and further along the picture than the one before, so
//!    that the wisps of one show between the wisps of the next.
//! 6. As the lid closes, each line of an upper strip folds down about its root by the share of the closing turn that its root does not
//!    make (its root's weight on the lid bone is under 1), and `FOLD` degrees more, and shortens toward its root by `SHUT_SHORTEN`. The
//!    skin above the rim makes the whole turn, so without the fold it comes down over lashes that still point up, and they show through
//!    it. Where a point, at a quarter, half, three quarters of the blink or fully closed, would lie less than `CLEAR` in front of the
//!    skin, its closed move is brought forward until it does not, so that the closed lashes lie on the closed lids instead of going into them. A lower strip does not move.
//!    Fully closed, an upper line reaches no further down than `OVERLAP` of the lower row's length below the lower lid's edge, or below
//!    its own closed root where the closed lid comes down past the lower lid's edge: where it would, the closed line is shortened
//!    toward its closed root, so that the closed upper lashes lie over the lower ones and never
//!    run on into the lower lid.
//! 7. The upper row stops `CORNER_GAP` of the rim short of the outer corner, where the rim turns down into the corner, and each line
//!    takes its way across the face from the rim no further out than `TANGENT_UNTIL`, so that the last lashes point out along the lid
//!    instead of turning down round the corner. The skirt has no wing.

use super::hairs::Row;
use super::{Edge, Lash, Sliders, add, build, dot, scale, sub, unit};
use crate::lid::{CLIP_TURN_DEG, V3, turn};
use crate::lid_close::height_at;

/// Where the point `p`, hanging from the lid bone with weight `w`, lies with the lid fully closed: skinning moves it by (1 - w) + w turn.
fn closed(edge: &Edge, p: V3, w: f64) -> V3 {
    add(p, scale(sub(turn(p, edge.pivot(), CLIP_TURN_DEG), p), w))
}

/// The open point whose closed place (`closed`) is `c`.
fn opened(edge: &Edge, c: V3, w: f64) -> V3 {
    let pivot = edge.pivot();
    let (sin, cos) = CLIP_TURN_DEG.to_radians().sin_cos();
    let (a, b) = (1.0 - w + w * cos, w * sin);
    let (y, z) = (c[1] - pivot[1], c[2] - pivot[2]);
    let k = a * a + b * b;
    [c[0], pivot[1] + (a * y + b * z) / k, pivot[2] + (a * z - b * y) / k]
}

/// `shut` brought forward where the point `p`, which hangs from the lid bone with weight `w`, would lie less than `CLEAR` in front of the
/// skin at any of the shares of the blink the edge holds (`Edge::blink_fronts`). Partway through, the point is `p` moved by that share
/// of `shut` and then skinned, and skinning moves an offset by (1 - w) + w turn, so the move that comes out straight forward is solved
/// through that and divided by the share.
fn shut_clear(edge: &Edge, p: V3, w: f64, mut shut: V3) -> V3 {
    let pivot = edge.pivot();
    for _ in 0..2 {
        for (share, fine) in edge.blink_fronts() {
            let deg = share * CLIP_TURN_DEG;
            let q = add(p, scale(shut, share));
            let c = add(q, scale(sub(turn(q, pivot, deg), q), w));
            let Some(z) = fine.front(c[0], c[1]) else { continue };
            let short = z + CLEAR - c[2];
            if short <= 0.0 {
                continue;
            }
            let (sin, cos) = deg.to_radians().sin_cos();
            let (a, b) = (1.0 - w + w * cos, w * sin);
            shut = add(shut, scale([0.0, b, a], short / (a * a + b * b) / share));
        }
    }
    shut
}

/// The lash's strips.
#[derive(Clone, Copy, Debug)]
pub struct Card {
    pub upper: Row,
    pub lower: Row,
    /// How many mm along the lid one width of the wisps' picture covers on the upper strips: wider spreads the wisps out.
    pub tile: f64,
    /// How many of the picture's wisps the lower strip keeps, from sparse (0) to dense (1) (`head_live::lash::wisp_picture`).
    pub lower_density: f64,
    /// Mascara, from 0 to 1: how much thicker and denser the wisps are and how heavy the line at their roots is (`wisp_picture`).
    pub mascara: f64,
    /// Flick, from 0 to 1: how much longer the outer third of the upper lashes is, and how much further it fans out toward the temple,
    /// so that the lash ends in a wing.
    pub flick: f64,
}

pub const COUNT: usize = 9;

/// Each slider's name, its plain description, its range and its value on a new head. The lower row takes its curl and spread from
/// the upper row's.
pub const SLIDERS: [(&str, &str, f64, f64, f64); COUNT] = [
    ("Length", "How long the longest upper lashes are, in mm. The lashes are shortest at the inner corner and longest two thirds of the way out.", 3.0, 14.0, 8.5),
    ("Lower length", "How long the lower lashes are, as a share of the upper ones.", 0.0, 1.0, 0.41),
    ("Lift", "How far the lashes turn away from the eye as they leave the lid, in degrees: at 0 they point straight out of the face.", -10.0, 60.0, 25.0),
    ("Curl", "How far the upper lashes bend away from the eye between root and tip, in degrees. The lower lashes bend a third as far.", 0.0, 90.0, 45.0),
    ("Spread", "How far the lashes at the two ends fan out toward the nose and the temple, in degrees.", 0.0, 60.0, 35.0),
    ("Mascara", "How thick and dense the lashes are, and how heavy the dark line at their roots is. At 1 the lashes are 2.5 times as thick and twice as many.", 0.0, 1.0, 0.0),
    ("Flick", "How much the outer third of the upper lashes grows and fans out toward the temple, so that the lash ends in a wing. At 1 the outer lashes are half as long again and fan 30 degrees further.", 0.0, 1.0, 0.0),
    ("Density", "How close together the upper lashes are, from sparse (0) to dense (1).", 0.0, 1.0, 0.6),
    ("Lower density", "How close together the lower lashes are, from sparse (0) to dense (1).", 0.0, 1.0, 0.6),
];

impl Card {
    /// The lash from its sliders' values, each held in its range. A missing or broken value takes the slider's value on a new head.
    pub fn from_values(v: &[f64]) -> Card {
        let at = |k: usize| v.get(k).copied().filter(|x| x.is_finite()).unwrap_or(SLIDERS[k].4).clamp(SLIDERS[k].2, SLIDERS[k].3);
        let (length, lower, lift, curl, spread) = (at(0), at(1), at(2), at(3), at(4));
        Card {
            upper: Row { count: 0, length, lift, curl, splay: spread, start: 0.04 },
            lower: Row { count: 0, length: length * lower, lift: 35.0, curl: curl / 3.0, splay: 0.85 * spread, start: 0.03 },
            tile: 9.0 - 5.0 * at(7),
            lower_density: at(8),
            mascara: at(5),
            flick: at(6),
        }
    }
}

/// The sliders' values of a natural woman's lash, a man's, and Bastila's heavy lash that stands off the eye like a shelf and ends in a
/// wing.
pub const WOMAN: [f64; COUNT] = [8.5, 0.41, 25.0, 45.0, 35.0, 0.0, 0.0, 0.6, 0.6];
pub const MAN: [f64; COUNT] = [6.5, 0.45, 30.0, 30.0, 30.0, 0.0, 0.0, 0.3, 0.1];
pub const BASTILA: [f64; COUNT] = [9.5, 0.66, 15.0, 35.0, 40.0, 1.0, 0.8, 0.8, 0.7];

/// The sliders' values that match the lash of each of KOTOR's starting heads, read from close-ups of the heads in the original game.
/// The women with a heavy black lash (pfha02, pfha05, pfhb04) take full mascara and a wing as long as theirs. The men's lash is short
/// and sparse, a little denser and darker where KOTOR paints a dark line on the lid (pmha01, pmha06).
pub const STARTING_HEADS: [(&str, [f64; COUNT]); 13] = [
    ("pfha02", [10.0, 0.3, 15.0, 35.0, 40.0, 1.0, 0.6, 0.9, 0.5]),
    ("pfha05", [10.0, 0.3, 15.0, 30.0, 45.0, 1.0, 1.0, 0.9, 0.5]),
    ("pfha06", [8.0, 0.4, 25.0, 40.0, 35.0, 0.4, 0.2, 0.6, 0.6]),
    ("pfhb04", [10.5, 0.3, 15.0, 35.0, 40.0, 1.0, 0.6, 1.0, 0.55]),
    ("pfhc02", [9.0, 0.45, 20.0, 40.0, 38.0, 0.6, 0.5, 0.75, 0.6]),
    ("pmha01", [7.0, 0.5, 25.0, 30.0, 30.0, 0.2, 0.0, 0.5, 0.3]),
    ("pmha02", [6.0, 0.45, 30.0, 25.0, 28.0, 0.0, 0.0, 0.3, 0.1]),
    ("pmha04", [5.5, 0.42, 30.0, 20.0, 25.0, 0.0, 0.0, 0.25, 0.05]),
    ("pmha05", [6.0, 0.42, 30.0, 25.0, 28.0, 0.0, 0.0, 0.3, 0.1]),
    ("pmha06", [7.0, 0.45, 25.0, 30.0, 30.0, 0.3, 0.1, 0.5, 0.15]),
    ("pmhc01", [6.0, 0.45, 30.0, 25.0, 28.0, 0.15, 0.0, 0.4, 0.1]),
    ("pmhc03", [5.5, 0.42, 30.0, 20.0, 25.0, 0.0, 0.0, 0.3, 0.05]),
    ("pmhc04", [6.5, 0.45, 30.0, 30.0, 30.0, 0.0, 0.0, 0.3, 0.1]),
];

/// The sliders' values of a head's lash: its starting head's, else the woman's or the man's.
pub fn for_head(head: &str, female: bool) -> [f64; COUNT] {
    STARTING_HEADS.iter().find(|(name, _)| *name == head).map(|(_, v)| *v).unwrap_or(if female { WOMAN } else { MAN })
}

/// The spacing of the strip's lines along the rim, in mm.
const STEP: f64 = 0.25;
/// The points along each line, root and tip included.
const POINTS: usize = 6;
/// How many strips the upper row has.
const LAYERS: usize = 2;
/// How far in front of the skin a line's points past its root stay, in mm: a strip lying closer than this along the skin is cut into
/// dashes by the skin in front of it.
const CLEAR: f64 = 0.15;
/// The share of its length an upper strip loses toward its root when the lid is fully closed, and how many degrees further than the
/// skin it folds down.
const SHUT_SHORTEN: f64 = 0.2;
const FOLD: f64 = 15.0;
/// How far below the lower lid's edge a closed upper line may reach, as a share of the lower row's longest line.
const OVERLAP: f64 = 0.8;
/// The share of the upper rim left bare at the outer corner, and the furthest share out that a line's way across the face is read at.
const CORNER_GAP: f64 = 0.05;
const TANGENT_UNTIL: f64 = 0.85;
/// At a flick of 1, the outer end's lashes are this much longer than the row's longest, and fan this many more degrees toward the temple.
const FLICK_LENGTH: f64 = 0.5;
const FLICK_FAN: f64 = 30.0;
/// How many mm along the lid one width of the wisps' picture covers on the lower strip.
const LOWER_TILE: f64 = 6.0;
/// The second texture coordinate at a strip's free edge.
pub const TIP_V: f64 = 0.94;

/// How long the line at `t` is, its place along the row from the inner corner (0) to the outer one (1), as a share of the longest.
/// A flick lengthens the outer third instead of letting it fall, up to 1 + `FLICK_LENGTH` times.
fn length_at(t: f64, flick: f64) -> f64 {
    let rise = (t / 0.65).clamp(0.0, 1.0);
    let fall = ((t - 0.85) / 0.15).clamp(0.0, 1.0);
    let ends = (t / 0.06).clamp(0.0, 1.0).min(((1.0 - t) / 0.04).clamp(0.0, 1.0));
    let outer = ((t - 0.65) / 0.35).clamp(0.0, 1.0);
    (0.45 + 0.55 * rise * rise * (3.0 - 2.0 * rise)) * (1.0 - 0.25 * fall * (1.0 - flick)) * (1.0 + FLICK_LENGTH * flick * outer) * (0.3 + 0.7 * ends.max(flick * outer))
}

/// One strip along the upper rim, or the lower one when `lower`; `layer` is how far this strip is down the row's stack.
fn strip(out: &mut Lash, edge: &Edge, row: &Row, lower: bool, tile: f64, layer: usize, flick: f64, reach: f64) {
    let end = if lower { 1.0 } else { 1.0 - CORNER_GAP };
    let stations = ((edge.rim_length(lower) * (end - row.start)) / STEP).ceil().max(2.0) as usize;
    let away = if lower { -1.0 } else { 1.0 };
    let first = out.positions.len() as u32;
    let mut along_mm = 0.0;
    let mut last_root: Option<V3> = None;
    let l = layer as f64;
    for i in 0..=stations {
        let t = row.start + (end - row.start) * i as f64 / stations as f64;
        let (root, w, glue) = edge.rim_at(lower, t);
        let ta = if lower { t } else { t.min(TANGENT_UNTIL) };
        let a = edge.rim_at(lower, (ta + 0.02).min(1.0)).0;
        let b = edge.rim_at(lower, (ta - 0.02).max(0.0)).0;
        if let Some(r) = last_root {
            along_mm += dot(sub(root, r), sub(root, r)).sqrt();
        }
        last_root = Some(root);
        let along = unit([a[0] - b[0], a[1] - b[1], 0.0]).unwrap_or([1.0, 0.0, 0.0]);
        let out_dir = [-along[1] * away, along[0] * away, 0.0];
        let lift = (row.lift + 12.0 * l).to_radians();
        let fan = (row.splay * (2.0 * t - 1.0) + FLICK_FAN * flick * ((t - 0.65) / 0.35).clamp(0.0, 1.0)).to_radians();
        let d = unit(add(add(scale([0.0, 0.0, 1.0], lift.cos()), scale(out_dir, lift.sin())), scale(along, fan.tan()))).unwrap_or([0.0, 0.0, 1.0]);
        let n = unit(sub(out_dir, scale(d, dot(out_dir, d)))).unwrap_or(out_dir);
        let length = row.length * length_at(t, flick) * (1.0 - 0.18 * l);
        let curl = row.curl.to_radians();
        let step = length / (POINTS - 1) as f64;
        let normal = unit(add([0.0, 0.0, 1.0], scale(out_dir, 0.5))).unwrap_or([0.0, 0.0, 1.0]);
        let mut p = root;
        let mut line = Vec::with_capacity(POINTS);
        for j in 0..POINTS {
            if j > 0 {
                let s = (j as f64 - 0.5) / (POINTS - 1) as f64;
                p = add(p, scale(add(scale(d, (curl * s).cos()), scale(n, (curl * s).sin())), step));
                if let Some(z) = edge.front_skin(p[0], p[1]) {
                    p[2] = p[2].max(z + CLEAR);
                }
            }
            let folded = turn(p, root, (1.0 - w) * CLIP_TURN_DEG + FOLD);
            line.push((p, closed(edge, add(root, scale(sub(folded, root), 1.0 - SHUT_SHORTEN)), w)));
        }
        if !lower {
            let c_root = line[0].1;
            let floor = (height_at(&edge.lower, root[0]) - reach).min(c_root[1] - reach);
            let lowest = line.iter().map(|(_, c)| c[1]).fold(f64::MAX, f64::min);
            if lowest < floor {
                let k = (c_root[1] - floor) / (c_root[1] - lowest);
                for (_, c) in line.iter_mut() {
                    *c = add(c_root, scale(sub(*c, c_root), k));
                }
            }
        }
        for (j, &(p, c)) in line.iter().enumerate() {
            out.positions.push(p);
            out.glue.push(glue);
            out.weights.push(w);
            out.shut.push(if lower {
                [0.0; 3]
            } else {
                let shut = sub(opened(edge, c, w), p);
                if j == 0 { shut } else { shut_clear(edge, p, w, shut) }
            });
            let half = if lower { 0.5 } else { 0.0 };
            out.strands.push([along_mm / tile + 0.37 * l, half + 0.5 * TIP_V * j as f64 / (POINTS - 1) as f64]);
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
    let skirt = build(edge, &Sliders { wing: 0.0, ..Sliders::default() }).skirt;
    let mut out = Lash { hairs: true, skirt, ..Lash::default() };
    for layer in 0..LAYERS {
        strip(&mut out, edge, &card.upper, false, card.tile, layer, card.flick, OVERLAP * card.lower.length);
    }
    strip(&mut out, edge, &card.lower, true, LOWER_TILE, 0, 0.0, 0.0);
    out
}
