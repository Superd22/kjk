//! Makes our facial expressions (`head_live::expressions`) from MakeHuman's CC0 face pose units and expression presets, solved for
//! KOTOR's own face bones on KOTOR's own heads, so that one expression reads on every head that has KOTOR's face skeleton.
//!
//! `expression_solve <MakeHuman data folder> <out.json> [<report.json>]`
//! `expression_solve --weights <face_weights.json> <MakeHuman data folder>`
//!
//! The MakeHuman data folder is the `data` folder of MakeHuman Community 1.2.0 (`head_live::makehuman`). The KOTOR heads are read
//! from the installed games. Where each head's features are comes from its free fit, our MakeHuman mesh fitted onto it
//! (`~/.claude/tools/likeness-fit-data/mhonly/kfit/mh0`, or `$LIKENESS_DATA`).
//!
//! Each unit poses MakeHuman's base mesh, and the move of each feature is read: the brows' inner ends, middles and outer ends, the
//! mouth's corners, the lips' middles and sides, the lower lids, the nostrils' wings and the chin. Each feature's vertex is the one
//! of MakeHuman's mesh that its own unit moves furthest. A move is relative to the face's size: on a KOTOR head it is scaled by the
//! distance between that head's eyes against MakeHuman's. The moves and turns of KOTOR's face bones that bring the features of
//! every solved head nearest those targets are found by least squares (Gauss-Newton over each head's own skinning), one set of moves
//! for all heads. The upper lids turn by the unit's share of a closed lid, as a share of `LID_CLOSED`. The eyeballs take the turn
//! of MakeHuman's eye bones.
//!
//! The report, when asked for, tells for each slot's expression and each head (the solved ones, other KOTOR heads, and our head) how
//! much of each feature's target move the head makes, and the largest move and turn of each bone.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use head_live::expressions::{Expression, Expressions, Move, Unit};
use head_live::makehuman::{I3, M3, MakeHuman, V3, add, apply, dot, exp, matrix_of, mul, quat_of, scale, sub, transpose};
use serde_json::json;
use vfs::resolver::{Resolver, TextureQuality};
use vfs::{DirIndex, Game};

/// How a slot's face is made: a MakeHuman preset scaled, with a plain description of the face, or a mix of MakeHuman's units
/// written from such a description.
enum Made {
    Scaled(&'static str, f32, &'static str),
    Described(&'static str, &'static [(&'static str, f32)]),
}

/// The 16 slots of the designer's expressions, in the order the designer lists them, similar faces next to each other, each with
/// the name the designer shows and how its face is made.
const SLOTS: [(&str, Made); 16] = [
    (
        "Satisfied",
        Made::Described(
            "A calm, contented face. The mouth corners rise a little with the lips closed, and the lower lids lift slightly.",
            &[("MouthLeftPullUp", 0.4), ("MouthRightPullUp", 0.4), ("LeftLowerLidUp", 0.2), ("RightLowerLidUp", 0.2)],
        ),
    ),
    (
        "Smile 1",
        Made::Described(
            "A gentle smile. The mouth corners are pulled up and a little outward with the lips closed, and the cheeks rise a little.",
            &[
                ("MouthLeftPullUp", 0.7),
                ("MouthRightPullUp", 0.7),
                ("MouthLeftPullSide", 0.3),
                ("MouthRightPullSide", 0.3),
                ("LeftCheekUp", 0.4),
                ("RightCheekUp", 0.4),
                ("LeftLowerLidUp", 0.3),
                ("RightLowerLidUp", 0.3),
            ],
        ),
    ),
    (
        "Smile 2",
        Made::Described(
            "A warm, open smile. The mouth corners are pulled up and back, the cheeks rise, the lower lids push up, and the lips part a \
             little.",
            &[
                ("MouthLeftPullUp", 1.0),
                ("MouthRightPullUp", 1.0),
                ("MouthLeftPullSide", 0.5),
                ("MouthRightPullSide", 0.5),
                ("LeftCheekUp", 0.8),
                ("RightCheekUp", 0.8),
                ("LeftLowerLidUp", 0.5),
                ("RightLowerLidUp", 0.5),
                ("UpperLipUp", 0.3),
                ("lowerLipDown", 0.2),
            ],
        ),
    ),
    (
        "Smile 3",
        Made::Scaled(
            "smile05",
            1.0,
            "A broad grin. The cheeks rise, the folds from the nose to the mouth deepen, the upper lip stretches wide, and the lower \
             lip drops and draws back from the teeth. It is MakeHuman's smile05 at its full weights. A mix that pulls the mouth \
             corners wider tears the lips of KOTOR's heads at the corners.",
        ),
    ),
    (
        "Smirk",
        Made::Described(
            "A one-sided smile. Only the left mouth corner is pulled up and back, the mouth shifts a little to that side, the left \
             cheek rises a little, and the left brow rises slightly.",
            &[
                ("MouthLeftPullUp", 0.9),
                ("MouthLeftPullSide", 0.4),
                ("MouthMoveLeft", 0.2),
                ("LeftCheekUp", 0.4),
                ("LeftLowerLidUp", 0.2),
                ("LeftOuterBrowUp", 0.35),
                ("LeftInnerBrowUp", 0.15),
            ],
        ),
    ),
    (
        "Sceptical",
        Made::Described(
            "Doubt. One brow is raised while the other is lowered, and the lips press together with one corner pulled to the side.",
            &[("LeftOuterBrowUp", 0.9), ("LeftInnerBrowUp", 0.4), ("RightBrowDown", 0.6), ("MouthRightPullSide", 0.3), ("lowerLipUp", 0.3)],
        ),
    ),
    (
        "Thoughtful",
        Made::Described(
            "Thinking. The brows draw down slightly, the eyes look up and to the side, and the lips press together and push forward a \
             little.",
            &[
                ("LeftBrowDown", 0.3),
                ("RightBrowDown", 0.3),
                ("LeftEyeUp", 0.5),
                ("RightEyeUp", 0.5),
                ("LeftEyeturnRight", 0.4),
                ("RightEyeturnRight", 0.4),
                ("lowerLipUp", 0.4),
                ("LipsKiss", 0.2),
            ],
        ),
    ),
    (
        "Frown",
        Made::Described(
            "A stern frown. The brows are lowered and drawn in, and the mouth corners are pulled down with the lips pressed together.",
            &[
                ("LeftBrowDown", 0.7),
                ("RightBrowDown", 0.7),
                ("NoseWrinkler", 0.2),
                ("MouthLeftPullDown", 0.5),
                ("MouthRightPullDown", 0.5),
                ("lowerLipUp", 0.3),
            ],
        ),
    ),
    ("Angry", Made::Described(DESCRIBED[3].0, DESCRIBED[3].1)),
    (
        "Menacing",
        Made::Described(
            "A cold, threatening look. The brows are lowered hard, the upper and lower lids close in to narrow the eyes, and one corner \
             of the mouth lifts in a slight sneer.",
            &[
                ("LeftBrowDown", 1.0),
                ("RightBrowDown", 1.0),
                ("LeftUpperLidClosed", 0.3),
                ("RightUpperLidClosed", 0.3),
                ("LeftLowerLidUp", 0.4),
                ("RightLowerLidUp", 0.4),
                ("MouthLeftPullUp", 0.4),
                ("UpperLipUp", 0.3),
            ],
        ),
    ),
    (
        "Disgusted",
        Made::Described(
            "Disgust. The nose wrinkles, the upper lip is raised, the brows lower, the cheeks rise, and the lower lip pushes up.",
            &[
                ("NoseWrinkler", 1.0),
                ("UpperLipUp", 0.8),
                ("LeftBrowDown", 0.5),
                ("RightBrowDown", 0.5),
                ("LeftCheekUp", 0.5),
                ("RightCheekUp", 0.5),
                ("LeftLowerLidUp", 0.3),
                ("RightLowerLidUp", 0.3),
                ("lowerLipUp", 0.4),
            ],
        ),
    ),
    ("Sad", Made::Described(DESCRIBED[2].0, DESCRIBED[2].1)),
    (
        "Worried",
        Made::Described(
            "Worry. The inner brows rise and draw together, the lips press together, and the mouth stretches a little to the sides.",
            &[
                ("LeftInnerBrowUp", 0.8),
                ("RightInnerBrowUp", 0.8),
                ("LeftBrowDown", 0.2),
                ("RightBrowDown", 0.2),
                ("lowerLipUp", 0.3),
                ("MouthLeftPullSide", 0.3),
                ("MouthRightPullSide", 0.3),
                ("MouthLeftPlatysma", 0.2),
                ("MouthRightPlatysma", 0.2),
            ],
        ),
    ),
    (
        "Afraid",
        Made::Described(
            "Fear. The brows rise and draw together, the upper lids open wide, the lips stretch sideways, and the jaw drops a little.",
            &[
                ("LeftInnerBrowUp", 1.0),
                ("RightInnerBrowUp", 1.0),
                ("LeftOuterBrowUp", 0.5),
                ("RightOuterBrowUp", 0.5),
                ("LeftUpperLidOpen", 1.0),
                ("RightUpperLidOpen", 1.0),
                ("MouthLeftPullSide", 0.6),
                ("MouthRightPullSide", 0.6),
                ("MouthLeftPlatysma", 0.5),
                ("MouthRightPlatysma", 0.5),
                ("JawDrop", 0.3),
                ("lowerLipDown", 0.3),
            ],
        ),
    ),
    ("Surprised", Made::Described(DESCRIBED[1].0, DESCRIBED[1].1)),
    (
        "Shocked",
        Made::Described(
            "Shock at something bad. The inner and outer brows rise as high as they go, the upper lids open wide, the jaw drops about \
             half as far as it can, and the mouth corners are pulled down and stretched, so the open mouth turns down at its ends.",
            &[
                ("LeftInnerBrowUp", 1.0),
                ("RightInnerBrowUp", 1.0),
                ("LeftOuterBrowUp", 1.0),
                ("RightOuterBrowUp", 1.0),
                ("LeftUpperLidOpen", 1.0),
                ("RightUpperLidOpen", 1.0),
                ("JawDrop", 0.5),
                ("MouthLeftPullDown", 0.7),
                ("MouthRightPullDown", 0.7),
                ("MouthLeftPlatysma", 0.6),
                ("MouthRightPlatysma", 0.6),
                ("lowerLipDown", 0.3),
            ],
        ),
    ),
];

/// The heads the bones are solved on: KOTOR 1's and KOTOR 2's, women and men, and the game each is read from.
const SOLVED: [(&str, Game); 6] = [
    ("p_bastilah", Game::Kotor1),
    ("p_carthh", Game::Kotor1),
    ("pfha06", Game::Kotor2),
    ("pmha06", Game::Kotor2),
    ("pfha02", Game::Kotor2),
    ("pmhc04", Game::Kotor1),
];
/// Heads only checked.
const CHECKED: [(&str, Game); 4] = [("p_kreiah", Game::Kotor2), ("p_baodurh", Game::Kotor2), ("pfhb04", Game::Kotor1), ("pmha02", Game::Kotor1)];

/// The bones that move, as KOTOR's clips move them.
const MOVED: [&str; 12] = [
    "f_um_g", "f_lmc_g", "f_rmc_g", "f_llm_g", "f_rlm_g", "f_mdbrw_g", "f_lbrw_g", "f_rbrw_g", "f_llweye_g", "f_rlweye_g", "f_lns_g",
    "f_rns_g",
];
/// The moved bones that also turn: the brows, whose turn tilts them between their inner and outer ends. The lips, the lower lids
/// and the nostrils have too few features each to fix a turn, so they only move.
const TURNED: [&str; 3] = ["f_mdbrw_g", "f_lbrw_g", "f_rbrw_g"];
/// The bones of the lips' middles, which sit in front of KOTOR's teeth. KOTOR's teeth are rigid pieces on the jaw and the head, so
/// these bones move back no further than `LIP_BACK` (along the head's forward axis, +Y), or the teeth show through the lips.
const FRONT_OF_TEETH: [&str; 3] = ["f_um_g", "f_llm_g", "f_rlm_g"];
const LIP_BACK: f64 = 0.0015;
const JAW: &str = "f_jaw_g";
const LIDS: [&str; 2] = ["eyellid", "eyerlid"];
const EYES: [&str; 2] = ["eyela", "eyera"];
const MH_EYES: [&str; 2] = ["eye.L", "eye.R"];
/// The upper lids' turn that closes them, in degrees, about the head's across axis: between KOTOR's women's lids (16 to 22) and
/// its men's (33 to 34).
const LID_CLOSED: f64 = 25.0;
/// The largest move and turn the bones are held to, from the largest that KOTOR's own clips make: 2.6 cm and 58 degrees.
const MOST_MOVE: f64 = 0.026;
const MOST_TURN: f64 = 58.0;
/// How much the solve holds each move and turn back, as a share of how strongly the features pull on it.
const HOLD: f64 = 0.02;
/// What a bone's move costs, as the miss of a feature by the same share of the eyes' distance times this, and what a turn of one
/// radian costs, as a miss of that share of the eyes' distance. A turn of a bone moves the skin a centimetre from it by a sixth of
/// the eyes' distance per radian, so the two are held alike.
const HOLD_MOVE: f64 = 0.15;
const HOLD_TURN: f64 = 0.025;
/// How much a feature's move toward or away from the face counts, against its moves up, down and across.
const DEPTH: f64 = 0.5;

/// A feature: its name, the unit that moves it furthest, and its side (1 the character's left, -1 the right, 0 the middle).
const FEATURES: [(&str, &str, i8); 19] = [
    ("brow inner L", "LeftInnerBrowUp", 1),
    ("brow inner R", "RightInnerBrowUp", -1),
    ("brow outer L", "LeftOuterBrowUp", 1),
    ("brow outer R", "RightOuterBrowUp", -1),
    ("brow middle L", "LeftBrowDown", 1),
    ("brow middle R", "RightBrowDown", -1),
    ("between brows", "NoseWrinkler", 0),
    ("mouth corner L", "MouthLeftPullSide", 1),
    ("mouth corner R", "MouthRightPullSide", -1),
    ("upper lip", "UpperLipUp", 0),
    ("lower lip", "lowerLipDown", 0),
    ("upper lip L", "MouthLeftPullUp", 1),
    ("upper lip R", "MouthRightPullUp", -1),
    ("lower lip L", "MouthLeftPullDown", 1),
    ("lower lip R", "MouthRightPullDown", -1),
    ("lower lid L", "LeftLowerLidUp", 1),
    ("lower lid R", "RightLowerLidUp", -1),
    ("nostril L", "NoseWrinkler", 1),
    ("chin", "JawDrop", 0),
];

/// A head with KOTOR's face bones: its bones' rest places and parents, its skin, and where its features are on the skin.
struct Head {
    name: String,
    bones: Vec<String>,
    parents: Vec<Option<usize>>,
    places: Vec<V3>,
    skin: Vec<V3>,
    joints: Vec<[usize; 4]>,
    weights: Vec<[f64; 4]>,
    /// Each feature's skin vertices and their shares.
    features: Vec<Vec<(usize, f64)>>,
    /// The distance between the eyeballs' centres.
    eyes: f64,
    /// Seen from the side, whether a positive turn about the across axis lowers this head's upper lids.
    lid_sign: f64,
    /// The factor this head plays the bones' moves at: 1 for KOTOR's heads, the rig's key scale for ours.
    key_scale: f64,
    /// Its free fit, moved onto its skin, for KOTOR's heads.
    fit: Vec<V3>,
    /// Each node's rest place and turn in its parent, for KOTOR's heads, which its clips start from.
    local: Vec<(V3, [f64; 4])>,
}

impl Head {
    fn bone(&self, name: &str) -> Option<usize> {
        self.bones.iter().position(|b| b.eq_ignore_ascii_case(name))
    }

    /// Each bone's skinning matrix for the moves: its parent's, then its own turn about its rest place, then its move.
    fn mats(&self, moves: &BTreeMap<usize, (V3, M3)>) -> Vec<(M3, V3)> {
        let mut out: Vec<(M3, V3)> = Vec::with_capacity(self.bones.len());
        for b in 0..self.bones.len() {
            let own = moves.get(&b).map_or((I3, [0.0; 3]), |&(t, r)| (r, add(sub(self.places[b], apply(&r, self.places[b])), t)));
            out.push(match self.parents[b] {
                Some(p) => {
                    let (pr, pt) = out[p];
                    (mul(&pr, &own.0), add(apply(&pr, own.1), pt))
                }
                None => own,
            });
        }
        out
    }

    fn skinned(&self, mats: &[(M3, V3)], v: usize) -> V3 {
        (0..4).filter(|&k| self.weights[v][k] > 0.0).fold([0.0; 3], |acc, k| {
            let (r, t) = mats[self.joints[v][k]];
            add(acc, scale(add(apply(&r, self.skin[v]), t), self.weights[v][k]))
        })
    }

    /// Each feature's place for the moves.
    fn features(&self, moves: &BTreeMap<usize, (V3, M3)>) -> Vec<V3> {
        let mats = self.mats(moves);
        self.features.iter().map(|f| f.iter().fold([0.0; 3], |acc, &(v, w)| add(acc, scale(self.skinned(&mats, v), w)))).collect()
    }

    /// Each feature's place as `clip` poses the head `at` seconds in: each node at its rest place plus the clip's position key and
    /// at the clip's turn, else its rest turn, its parent's pose carrying it.
    fn features_in(&self, clip: &asset_odyssey::anim::AnimationIr, at: f32) -> Vec<V3> {
        let chain = |posed: bool| -> Vec<(M3, V3)> {
            let mut out: Vec<(M3, V3)> = Vec::with_capacity(self.bones.len());
            for b in 0..self.bones.len() {
                let track = posed.then(|| clip.tracks.iter().find(|t| t.node.eq_ignore_ascii_case(&self.bones[b]))).flatten();
                let place = track.and_then(|t| asset_odyssey::anim::sample_position(&t.positions, at)).map_or([0.0; 3], |k| k.map(f64::from));
                let turn = track.and_then(|t| asset_odyssey::anim::sample_orientation(&t.orientations, at)).map_or(self.local[b].1, |k| k.map(f64::from));
                let own = (matrix_of(turn), add(self.local[b].0, place));
                out.push(match self.parents[b] {
                    Some(p) if p < b => (mul(&out[p].0, &own.0), add(apply(&out[p].0, own.1), out[p].1)),
                    _ => own,
                });
            }
            out
        };
        let (rest, posed) = (chain(false), chain(true));
        let mats: Vec<(M3, V3)> = rest
            .iter()
            .zip(&posed)
            .map(|((rr, rt), (pr, pt))| {
                let r = mul(pr, &transpose(rr));
                (r, sub(*pt, apply(&r, *rt)))
            })
            .collect();
        self.features.iter().map(|f| f.iter().fold([0.0; 3], |acc, &(v, w)| add(acc, scale(self.skinned(&mats, v), w)))).collect()
    }

    /// The moves of named bones as this head's bones, leaving out bones it lacks.
    fn by_index(&self, named: &[(String, V3, M3)]) -> BTreeMap<usize, (V3, M3)> {
        named.iter().filter_map(|(n, t, r)| Some((self.bone(n)?, (*t, *r)))).collect()
    }
}

fn data() -> PathBuf {
    std::env::var("LIKENESS_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").expect("HOME")).join(".claude/tools/likeness-fit-data"))
}

/// The free fit of head `name` in the head model's space, or nothing.
fn free_fit(name: &str, to_kotor: &[f32; 12]) -> Option<Vec<V3>> {
    let bytes = std::fs::read(data().join("mhonly/kfit/mh0").join(format!("{name}.bin"))).ok()?;
    let m = to_kotor.map(f64::from);
    Some(
        bytes
            .as_chunks::<12>()
            .0
            .iter()
            .map(|c| {
                let p = [0, 1, 2].map(|k| f64::from(f32::from_le_bytes(c[4 * k..4 * k + 4].try_into().unwrap())));
                [0, 1, 2].map(|r| (0..3).map(|c| m[4 * r + c] * p[c]).sum::<f64>() + m[4 * r + 3])
            })
            .collect(),
    )
}

/// `fit` moved, turned and scaled onto `skin` by iterative closest points: each round pairs every fourth point with its nearest skin
/// vertex, drops the furthest fifth of the pairs, and takes the turn, scale and move that bring the rest nearest (Horn's method).
fn align(mut fit: Vec<V3>, skin: &[V3]) -> Vec<V3> {
    for _ in 0..12 {
        let mut pairs: Vec<(V3, V3, f64)> = fit.iter().step_by(4).map(|p| {
            let (n, d) = nearest(skin, *p);
            (*p, skin[n[0].0], d)
        }).collect();
        pairs.sort_by(|a, b| a.2.total_cmp(&b.2));
        pairs.truncate(pairs.len() * 4 / 5);
        let n = pairs.len() as f64;
        let ca = scale(pairs.iter().fold([0.0; 3], |c, p| add(c, p.0)), 1.0 / n);
        let cb = scale(pairs.iter().fold([0.0; 3], |c, p| add(c, p.1)), 1.0 / n);
        let mut m = [[0.0; 3]; 3];
        let (mut sa, mut sb) = (0.0, 0.0);
        for (a, b, _) in &pairs {
            let (a, b) = (sub(*a, ca), sub(*b, cb));
            for i in 0..3 {
                for j in 0..3 {
                    m[i][j] += a[i] * b[j];
                }
            }
            sa += dot(a, a);
            sb += dot(b, b);
        }
        let k = [
            [m[0][0] + m[1][1] + m[2][2], m[1][2] - m[2][1], m[2][0] - m[0][2], m[0][1] - m[1][0]],
            [m[1][2] - m[2][1], m[0][0] - m[1][1] - m[2][2], m[0][1] + m[1][0], m[2][0] + m[0][2]],
            [m[2][0] - m[0][2], m[0][1] + m[1][0], -m[0][0] + m[1][1] - m[2][2], m[1][2] + m[2][1]],
            [m[0][1] - m[1][0], m[2][0] + m[0][2], m[1][2] + m[2][1], -m[0][0] - m[1][1] + m[2][2]],
        ];
        // the largest eigenvector by power iteration on k shifted to be positive
        let shift = k.iter().map(|r| r.iter().map(|x| x.abs()).sum::<f64>()).fold(0.0, f64::max);
        let mut q = [1.0, 0.0, 0.0, 0.0];
        for _ in 0..200 {
            let mut nq = [0.0; 4];
            for i in 0..4 {
                nq[i] = (0..4).map(|j| k[i][j] * q[j]).sum::<f64>() + shift * q[i];
            }
            let l = nq.iter().map(|x| x * x).sum::<f64>().sqrt();
            q = nq.map(|x| x / l);
        }
        let r = matrix_of([q[1], q[2], q[3], q[0]]);
        let sc = (sb / sa).sqrt();
        let t = sub(cb, scale(apply(&r, ca), sc));
        fit = fit.iter().map(|p| add(scale(apply(&r, *p), sc), t)).collect();
    }
    fit
}

/// The skin vertices nearest `p`, three of them, by the inverse of their distance.
fn nearest(skin: &[V3], p: V3) -> (Vec<(usize, f64)>, f64) {
    nearest_of(skin, p, |_| true)
}

/// The same among the vertices `keep` keeps.
fn nearest_of(skin: &[V3], p: V3, keep: impl Fn(usize) -> bool) -> (Vec<(usize, f64)>, f64) {
    let mut d: Vec<(f64, usize)> =
        skin.iter().enumerate().filter(|(i, _)| keep(*i)).map(|(i, q)| (dot(sub(*q, p), sub(*q, p)).sqrt(), i)).collect();
    d.sort_by(|a, b| a.0.total_cmp(&b.0));
    let near = &d[..3];
    let w: Vec<f64> = near.iter().map(|x| 1.0 / (x.0 + 1e-4)).collect();
    let total: f64 = w.iter().sum();
    (near.iter().zip(&w).map(|(x, w)| (x.1, w / total)).collect(), near[0].0)
}

/// Each vertex's share of the jaw and the bones it carries, from each vertex's bones and weights and the bones' names and parents.
fn jaw_shares(joints: &[[usize; 4]], weights: &[[f64; 4]], bones: &[String], parents: &[Option<usize>]) -> Vec<f64> {
    let carried: Vec<bool> = (0..bones.len())
        .map(|b| {
            let mut at = Some(b);
            while let Some(i) = at {
                if bones[i].eq_ignore_ascii_case(JAW) {
                    return true;
                }
                at = parents[i];
            }
            false
        })
        .collect();
    joints.iter().zip(weights).map(|(j, w)| (0..4).filter(|&k| carried[j[k]]).map(|k| w[k]).sum()).collect()
}

/// Each feature's skin vertices: those nearest the feature's point on the same side of the lips, a feature the jaw carries taking
/// only vertices that hang mostly from the jaw and the bones it carries, and any other feature only vertices that do not.
fn bind(skin: &[V3], jaw: &[f64], points: &[V3], carried: &[bool]) -> Vec<Vec<(usize, f64)>> {
    points.iter().zip(carried).map(|(p, &c)| nearest_of(skin, *p, |v| (jaw[v] > 0.5) == c).0).collect()
}

fn kotor_head(resolver: &Resolver, name: &str, features: &[usize], carried: &[bool], to_kotor: &[f32; 12]) -> Result<Head, String> {
    let model = kjk_game::viewer::model(resolver, name)?.ok_or(format!("no model {name}"))?;
    let at = |m: &asset_odyssey::model::Matrix| ([0, 1, 2].map(|r| [0, 1, 2].map(|c| f64::from(m[r][c]))), [0, 1, 2].map(|r| f64::from(m[r][3])));
    let bones: Vec<String> = model.nodes.iter().map(|n| n.name.to_ascii_lowercase()).collect();
    let parents = model.nodes.iter().map(|n| n.parent).collect();
    let places: Vec<V3> = model.nodes.iter().map(|n| at(&n.world).1).collect();
    let (mut skin, mut joints, mut weights) = (Vec::new(), Vec::new(), Vec::new());
    for mesh in model.meshes.iter().filter(|m| m.skin.is_some() && m.positions.len() > 200) {
        let s = mesh.skin.as_ref().unwrap();
        let (r, t) = at(&model.nodes[mesh.node].world);
        for (i, p) in mesh.positions.iter().enumerate() {
            skin.push(add(apply(&r, p.map(f64::from)), t));
            joints.push(s.vertex_joints[i].map(|j| s.joints.get(usize::from(j)).copied().unwrap_or(0)));
            weights.push(s.vertex_weights[i].map(f64::from));
        }
    }
    if skin.is_empty() {
        return Err(format!("{name} has no skin"));
    }
    let fit = align(free_fit(name, to_kotor).ok_or(format!("{name} has no free fit"))?, &skin);
    let gaps: Vec<f64> = fit.iter().step_by(7).map(|p| nearest(&skin, *p).1).collect();
    let mut sorted = gaps.clone();
    sorted.sort_by(f64::total_cmp);
    eprintln!("{name}: its free fit stands {:.1} mm from its skin at the median", sorted[sorted.len() / 2] * 1000.0);
    let jaw = jaw_shares(&joints, &weights, &bones, &model.nodes.iter().map(|n| n.parent).collect::<Vec<_>>());
    let features = bind(&skin, &jaw, &features.iter().map(|&i| fit[i]).collect::<Vec<_>>(), carried);
    let eye = |n: &str| bones.iter().position(|b| b == n).map(|b| places[b]);
    let eyes = match (eye("eyela"), eye("eyera")) {
        (Some(a), Some(b)) => dot(sub(a, b), sub(a, b)).sqrt(),
        _ => return Err(format!("{name} has no eyes")),
    };
    // the upper lid's lowest point, turned a little each way about the across axis through its bone
    let lid_sign = (|| {
        let lid = bones.iter().position(|b| b == "eyellid")?;
        let mesh = model.meshes.iter().find(|m| m.node == lid)?;
        let (r, t) = at(&model.nodes[mesh.node].world);
        let pts: Vec<V3> = mesh.positions.iter().map(|p| add(apply(&r, p.map(f64::from)), t)).collect();
        let low = |turn: f64| {
            let m = exp([turn.to_radians(), 0.0, 0.0]);
            pts.iter().map(|p| add(apply(&m, sub(*p, places[lid])), places[lid])[2]).fold(f64::MAX, f64::min)
        };
        Some(if low(5.0) < low(-5.0) { 1.0 } else { -1.0 })
    })()
    .unwrap_or(1.0);
    let local = model.nodes.iter().map(|n| (n.translation.map(f64::from), n.rotation.map(f64::from))).collect();
    Ok(Head { name: name.into(), bones, parents, places, skin, joints, weights, features, eyes, lid_sign, key_scale: 1.0, fit, local })
}

fn our_head(features: &[usize], carried: &[bool]) -> Head {
    let folder = ui::catalogue::designer_head();
    let kit = head_live::Kit::read(&folder).unwrap_or_else(|e| panic!("{e}"));
    let rig = head_live::rig::FaceRig::read(&folder, &kit).unwrap_or_else(|e| panic!("{e}"));
    let built = kit.build_rigged(&kit.meta.values(), &rig);
    let skin: Vec<V3> = built.skin.iter().map(|p| p.map(f64::from)).collect();
    let world = kit.world(&kit.meta.values());
    let joints: Vec<[usize; 4]> = built.joints.iter().map(|j| j.map(usize::from)).collect();
    let weights: Vec<[f64; 4]> = built.weights.iter().map(|w| w.map(f64::from)).collect();
    let parents: Vec<Option<usize>> = kit.meta.bone_parents.iter().map(|&p| usize::try_from(p).ok()).collect();
    let jaw = jaw_shares(&joints, &weights, &kit.meta.bones, &parents);
    let points: Vec<V3> = features.iter().map(|&i| kit.point(world[i]).map(f64::from)).collect();
    let features = bind(&skin, &jaw, &points, carried);
    let places: Vec<V3> = built.bones.as_ref().expect("a rig").iter().map(|p| p.map(f64::from)).collect();
    let eyes = {
        let (a, b) = (places[kit.meta.bones.iter().position(|b| b == "eyela").unwrap()], places[kit.meta.bones.iter().position(|b| b == "eyera").unwrap()]);
        dot(sub(a, b), sub(a, b)).sqrt()
    };
    Head {
        name: "ours (woman)".into(),
        bones: kit.meta.bones.clone(),
        parents,
        places,
        skin,
        joints,
        weights,
        features,
        eyes,
        lid_sign: 1.0,
        key_scale: f64::from(built.key_scale),
        fit: Vec::new(),
        local: Vec::new(),
    }
}

/// The solve's unknowns: a move and a turn for each moved bone, and the jaw's turn.
fn moves_of(x: &[f64]) -> Vec<(String, V3, M3)> {
    let mut out: Vec<(String, V3, M3)> = MOVED
        .iter()
        .enumerate()
        .map(|(k, n)| ((*n).to_string(), [x[6 * k], x[6 * k + 1], x[6 * k + 2]], exp([x[6 * k + 3], x[6 * k + 4], x[6 * k + 5]])))
        .collect();
    let at = 6 * MOVED.len();
    out.push((JAW.into(), [0.0; 3], exp([x[at], x[at + 1], x[at + 2]])));
    out
}
const UNKNOWNS: usize = 6 * MOVED.len() + 3;

/// Every head's features against their targets, each as `[across, up, depth]` weighted.
fn residual(heads: &[&Head], targets: &[Vec<V3>], rests: &[Vec<V3>], x: &[f64], depth_axis: V3) -> Vec<f64> {
    let named = moves_of(x);
    let mut out = Vec::new();
    for ((head, target), rest) in heads.iter().zip(targets).zip(rests) {
        for (now, (t, r)) in head.features(&head.by_index(&named)).iter().zip(target.iter().zip(rest)) {
            let miss = sub(sub(*now, *r), *t);
            let along = dot(miss, depth_axis);
            let flat = sub(miss, scale(depth_axis, along));
            out.extend(flat.iter().map(|m| m / head.eyes));
            out.push(along * DEPTH / head.eyes);
        }
    }
    out
}

#[allow(clippy::needless_range_loop)]
fn solve_spd(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    for i in 0..n {
        let p = a[i][i];
        for j in i + 1..n {
            let f = a[j][i] / p;
            for k in i..n {
                a[j][k] -= f * a[i][k];
            }
            b[j] -= f * b[i];
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        x[i] = (b[i] - (i + 1..n).map(|k| a[i][k] * x[k]).sum::<f64>()) / a[i][i];
    }
    x
}

/// The bones' moves that bring every head's features nearest their targets, held within KOTOR's largest moves and turns.
fn solve(heads: &[&Head], targets: &[Vec<V3>], rests: &[Vec<V3>], depth_axis: V3) -> Vec<f64> {
    let mut x = vec![0.0; UNKNOWNS];
    for _ in 0..8 {
        let r0 = residual(heads, targets, rests, &x, depth_axis);
        let h = 1e-5;
        let cols: Vec<Vec<f64>> = (0..UNKNOWNS)
            .map(|j| {
                let mut xj = x.clone();
                xj[j] += h;
                residual(heads, targets, rests, &xj, depth_axis).iter().zip(&r0).map(|(a, b)| (a - b) / h).collect()
            })
            .collect();
        let mut a = vec![vec![0.0; UNKNOWNS]; UNKNOWNS];
        let mut g = vec![0.0; UNKNOWNS];
        for i in 0..UNKNOWNS {
            for j in i..UNKNOWNS {
                let s: f64 = cols[i].iter().zip(&cols[j]).map(|(p, q)| p * q).sum();
                a[i][j] = s;
                a[j][i] = s;
            }
            g[i] = -cols[i].iter().zip(&r0).map(|(p, q)| p * q).sum::<f64>();
        }
        let eyes = heads.iter().map(|h| h.eyes).sum::<f64>() / heads.len() as f64;
        for i in 0..UNKNOWNS {
            let turn = i >= 6 * MOVED.len() || i % 6 >= 3;
            let fixed = i < 6 * MOVED.len() && turn && !TURNED.contains(&MOVED[i / 6]);
            let cost = if fixed { 1e3 } else if turn { HOLD_TURN } else { HOLD_MOVE / eyes };
            let hold = HOLD * a[i][i] + cost * cost * heads.len() as f64;
            a[i][i] += hold;
            g[i] -= hold * x[i];
        }
        let step = solve_spd(a, g);
        x.iter_mut().zip(&step).for_each(|(xi, s)| *xi += s);
        for k in 0..MOVED.len() {
            clamp(&mut x[6 * k..6 * k + 3], MOST_MOVE);
            clamp(&mut x[6 * k + 3..6 * k + 6], MOST_TURN.to_radians());
            if !TURNED.contains(&MOVED[k]) {
                x[6 * k + 3..6 * k + 6].fill(0.0);
            }
            if FRONT_OF_TEETH.contains(&MOVED[k]) {
                x[6 * k + 1] = x[6 * k + 1].max(-LIP_BACK);
            }
        }
        let at = 6 * MOVED.len();
        clamp(&mut x[at..at + 3], MOST_TURN.to_radians());
        if step.iter().map(|s| s * s).sum::<f64>().sqrt() < 1e-8 {
            break;
        }
    }
    x
}

fn clamp(v: &mut [f64], most: f64) {
    let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    if n > most {
        v.iter_mut().for_each(|x| *x *= most / n);
    }
}

/// How much of the targets' moves `now` makes, along the targets, over the features whose target is at least a third of the
/// furthest, per group of features. Groups: brows, mouth, lower lids, nose.
fn reach(now: &[V3], rest: &[V3], target: &[V3]) -> BTreeMap<&'static str, f64> {
    let far = target.iter().map(|t| dot(*t, *t)).fold(0.0, f64::max);
    let mut sums: BTreeMap<&'static str, (f64, f64)> = BTreeMap::new();
    for (k, (name, _, _)) in FEATURES.iter().enumerate() {
        let t = target[k];
        if dot(t, t) < far / 9.0 || far < 1e-12 {
            continue;
        }
        let group = if name.contains("brow") {
            "brows"
        } else if name.contains("lid") {
            "lower lids"
        } else if name.contains("nostril") {
            "nose"
        } else {
            "mouth"
        };
        let e = sums.entry(group).or_default();
        e.0 += dot(t, sub(now[k], rest[k]));
        e.1 += dot(t, t);
    }
    sums.into_iter().map(|(g, (a, w))| (g, (a / w * 100.0).round() / 100.0)).collect()
}

/// KOTOR's face bones whose shares of our face's skin are taken from KOTOR's heads (`weights`). The lids and eyes are left to our
/// own lids, which KOTOR draws as pieces of their own. The mouth and the jaw keep the rig's own weights: KOTOR's few large lip
/// triangles take their shares without showing a fold, but on our finer, rounder lips the same shares fold the skin in the smiles and
/// the smirk.
const FACE: [&str; 7] = ["f_mdbrw_g", "f_lbrw_g", "f_rbrw_g", "f_llweye_g", "f_rlweye_g", "f_lns_g", "f_rns_g"];

/// Our face's shares of KOTOR's face bones, as KOTOR's heads give them: for each vertex of our head, the mean over every KOTOR head
/// that has a free fit of the shares its skin vertices nearest the same vertex of the fit give each face bone, on the same side of the
/// lips as our vertex. Each of our drawn vertices before the midpoints whose mean share of the face bones is at least 1% is listed.
fn weights(heads: &[(Head, Vec<V3>)]) -> head_live::FaceWeights {
    let folder = ui::catalogue::designer_head();
    let mut kit = head_live::Kit::read(&folder).unwrap_or_else(|e| panic!("{e}"));
    kit.face_weights = None;
    let rig = head_live::rig::FaceRig::read(&folder, &kit).unwrap_or_else(|e| panic!("{e}"));
    let built = kit.build_rigged(&kit.meta.values(), &rig);
    let joints: Vec<[usize; 4]> = built.joints.iter().map(|j| j.map(usize::from)).collect();
    let weights: Vec<[f64; 4]> = built.weights.iter().map(|w| w.map(f64::from)).collect();
    let parents: Vec<Option<usize>> = kit.meta.bone_parents.iter().map(|&p| usize::try_from(p).ok()).collect();
    let ours_jaw = jaw_shares(&joints, &weights, &kit.meta.bones, &parents);
    let jaws: Vec<Vec<f64>> = heads.iter().map(|(h, _)| jaw_shares(&h.joints, &h.weights, &h.bones, &h.parents)).collect();
    let mut shares = Vec::new();
    for (d, &v) in kit.viewer_map.iter().enumerate() {
        let side = ours_jaw[d] > 0.5;
        let mut mean = [0.0; FACE.len()];
        for ((head, fit), jaw) in heads.iter().zip(&jaws) {
            for (k, w) in nearest_of(&head.skin, fit[v as usize], |i| (jaw[i] > 0.5) == side).0 {
                for slot in 0..4 {
                    if let Some(f) = FACE.iter().position(|n| head.bones[head.joints[k][slot]].eq_ignore_ascii_case(n)) {
                        mean[f] += w * head.weights[k][slot] / heads.len() as f64;
                    }
                }
            }
        }
        if mean.iter().sum::<f64>() >= 0.01 {
            shares.push((d as u32, mean.map(|x| ((x * 1e4).round() / 1e4) as f32).to_vec()));
        }
    }
    head_live::FaceWeights {
        about: format!(
            "Our face's shares of KOTOR's face bones, the mean of what {} KOTOR heads give the same places, made by \
             crates/game/examples/expression_solve.rs --weights.",
            heads.len()
        ),
        drawn: kit.viewer_map.len(),
        bones: FACE.iter().map(|b| (*b).to_string()).collect(),
        shares,
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let weights_out = match args.first().map(String::as_str) {
        Some("--weights") => {
            args.remove(0);
            Some(PathBuf::from(args.remove(0)))
        }
        _ => None,
    };
    let options_out = match args.first().map(String::as_str) {
        Some("--options") => {
            args.remove(0);
            Some(PathBuf::from(args.remove(0)))
        }
        _ => None,
    };
    let mh = MakeHuman::read(Path::new(&args[0]));
    let out = args.get(1).map(PathBuf::from);
    let report = args.get(2).map(PathBuf::from);
    let folder = ui::catalogue::designer_head();
    let kit = head_live::Kit::read(&folder).unwrap_or_else(|e| panic!("{e}"));
    let rest = mh.pose(&vec![I3; mh.bones.len()]);
    let order = mh.kit_order();

    // each feature's vertex: the one of the kit's head that its unit moves furthest, on its side
    let features: Vec<usize> = FEATURES
        .iter()
        .map(|(name, unit, side)| {
            let posed = mh.pose(&mh.units[mh.unit(unit)].1);
            let (i, _) = order
                .iter()
                .enumerate()
                .filter(|(_, v)| {
                    let x = rest[**v][0];
                    match side {
                        1 => x > 0.004,
                        -1 => x < -0.004,
                        _ => x.abs() < 0.002,
                    }
                })
                .map(|(i, &v)| (i, dot(sub(posed[v], rest[v]), sub(posed[v], rest[v]))))
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .unwrap_or_else(|| panic!("no vertex for {name}"));
            i
        })
        .collect();

    // a feature the jaw carries is one that MakeHuman's jaw drop moves at least half as far as the chin
    let carried: Vec<bool> = {
        let posed = mh.pose(&mh.units[mh.unit("JawDrop")].1);
        let moved = |i: usize| dot(sub(posed[order[i]], rest[order[i]]), sub(posed[order[i]], rest[order[i]])).sqrt();
        let chin = moved(features[FEATURES.iter().position(|f| f.0 == "chin").unwrap()]);
        features.iter().map(|&i| moved(i) > chin / 2.0).collect()
    };
    eprintln!("carried by the jaw: {:?}", FEATURES.iter().zip(&carried).filter(|(_, c)| **c).map(|(f, _)| f.0).collect::<Vec<_>>());
    let axes: M3 = [0, 1, 2].map(|r| [0, 1, 2].map(|c| f64::from(kit.to_kotor[4 * r + c])));
    let det = axes[0][0] * (axes[1][1] * axes[2][2] - axes[1][2] * axes[2][1]) - axes[0][1] * (axes[1][0] * axes[2][2] - axes[1][2] * axes[2][0])
        + axes[0][2] * (axes[1][0] * axes[2][1] - axes[1][1] * axes[2][0]);
    let unit_axes: M3 = axes.map(|row| row.map(|x| x / det.abs().cbrt()));
    let depth_axis = apply(&unit_axes, [0.0, 0.0, 1.0]);
    let mh_eyes = {
        let e: Vec<V3> = MH_EYES.iter().map(|n| mh.bones.iter().find(|b| b.0 == *n).unwrap().2).collect();
        dot(sub(e[0], e[1]), sub(e[0], e[1])).sqrt()
    };

    let mut resolvers: BTreeMap<Game, Resolver> = BTreeMap::new();
    let discovery = vfs::discover(|var| std::env::var(var).ok());
    let mut load = |name: &str, game: Game| -> Option<Head> {
        let resolver = resolvers.entry(game).or_insert_with(|| {
            let install = discovery.get(game).expect("install");
            let index = DirIndex::of_install(install).expect("index");
            Resolver::base(game, &index, TextureQuality::Low).expect("resolver")
        });
        kotor_head(resolver, name, &features, &carried, &kit.to_kotor).inspect_err(|e| eprintln!("{e}")).ok()
    };
    if let Some(path) = weights_out {
        let names: Vec<String> = std::fs::read_dir(data().join("mhonly/kfit/mh0"))
            .expect("free fits")
            .filter_map(|e| e.ok()?.path().file_stem()?.to_str().map(String::from))
            .filter(|n| n != "report" && !n.starts_with("mod_"))
            .collect();
        let heads: Vec<(Head, Vec<V3>)> = names
            .iter()
            .filter_map(|n| load(n, Game::Kotor2).or_else(|| load(n, Game::Kotor1)))
            .map(|h| {
                let fit = h.fit.clone();
                (h, fit)
            })
            .collect();
        eprintln!("taking the weights from {} heads", heads.len());
        std::fs::write(&path, serde_json::to_string(&weights(&heads)).unwrap() + "\n").expect("face weights");
        return;
    }
    let solved: Vec<Head> = SOLVED.iter().filter_map(|&(n, g)| load(n, g)).collect();
    let checked: Vec<Head> = CHECKED.iter().filter_map(|&(n, g)| load(n, g)).collect();
    let ours = our_head(&features, &carried);
    let solved_refs: Vec<&Head> = solved.iter().collect();
    let rests: Vec<Vec<V3>> = solved.iter().map(|h| h.features(&BTreeMap::new())).collect();

    // the eye bone's turn in the world, its parents' turns included, in the head model's axes
    let eye_turn = |turns: &[M3], mh_eye: &str| -> M3 {
        let mut b = mh.bones.iter().position(|x| x.0 == mh_eye);
        let mut chain = Vec::new();
        while let Some(i) = b {
            chain.push(i);
            b = mh.bones[i].1;
        }
        let world = chain.iter().rev().fold(I3, |acc, &i| mul(&acc, &turns[i]));
        mul(&mul(&unit_axes, &world), &transpose(&unit_axes))
    };
    // how far the upper lid closes, as a share of the eye's opening
    let lid_vertex = |unit: &str| features_of_unit(&mh, &order, &rest, unit);
    let (upper, lower) = (lid_vertex("LeftUpperLidClosed"), lid_vertex("LeftLowerLidUp"));
    let opening = (rest[upper][1] - rest[lower][1]).abs();

    if let Some(dir) = options_out {
        let emotions = |model: &str| -> asset_odyssey::anim::AnimationIr {
            let r = resolvers.get(&Game::Kotor2).expect("KOTOR 2");
            let m = kjk_game::viewer::model(r, model).expect("read").expect("supermodel");
            m.animations.into_iter().find(|c| c.name == "emotions").expect("emotions")
        };
        let clips = [emotions("s_female03"), emotions("s_male02")];
        options(&dir, &mh, &order, &rest, &features, &unit_axes, mh_eyes, solved.iter().chain(&checked).collect(), &clips);
        return;
    }
    let mut units = Vec::new();
    for u in 1..mh.units.len() {
        let (name, turns) = (&mh.units[u].0, &mh.units[u].1);
        let posed = mh.pose(turns);
        let mh_moves: Vec<V3> = features.iter().map(|&i| apply(&unit_axes, sub(posed[order[i]], rest[order[i]]))).collect();
        let targets: Vec<Vec<V3>> = solved.iter().map(|h| mh_moves.iter().map(|m| scale(*m, h.eyes / mh_eyes)).collect()).collect();
        let any = mh_moves.iter().any(|m| dot(*m, *m) > 1e-10);
        let x = if any { solve(&solved_refs, &targets, &rests, depth_axis) } else { vec![0.0; UNKNOWNS] };
        if std::env::var("EXPRESSION_DEBUG").is_ok_and(|d| &d == name) {
            for (h, head) in solved.iter().enumerate() {
                let now = head.features(&head.by_index(&moves_of(&x)));
                for (k, (f, _, _)) in FEATURES.iter().enumerate() {
                    let mm = |v: V3| v.map(|c| (c * 1e4).round() / 10.0);
                    eprintln!("{:12} {:16} target {:?} made {:?}", head.name, f, mm(targets[h][k]), mm(sub(now[k], rests[h][k])));
                }
            }
        }
        let mut moves: Vec<Move> = moves_of(&x)
            .into_iter()
            .filter(|(_, t, r)| dot(*t, *t) > 1e-12 || (r[0][0] + r[1][1] + r[2][2]) < 3.0 - 1e-9)
            .map(|(bone, t, r)| Move { bone, offset: t.map(|v| v as f32), turn: quat_of(&r).map(|v| v as f32) })
            .collect();
        for (e, (lid, side)) in LIDS.iter().zip(["Left", "Right"]).enumerate() {
            let closed = |unit: &str| -> f64 {
                let p = mh.pose(&mh.units[mh.unit(unit)].1);
                let v = lid_vertex(unit);
                (rest[v][1] - p[v][1]) / opening
            };
            let share = if name == &format!("{side}UpperLidClosed") {
                closed(name)
            } else if name == &format!("{side}UpperLidOpen") {
                -(mh.pose(turns)[lid_vertex(name)][1] - rest[lid_vertex(name)][1]) / opening
            } else {
                0.0
            };
            if share.abs() > 1e-4 {
                let sign = solved.iter().map(|h| h.lid_sign).sum::<f64>().signum();
                let turn = exp([sign * share * LID_CLOSED.to_radians(), 0.0, 0.0]);
                moves.push(Move { bone: (*lid).into(), offset: [0.0; 3], turn: quat_of(&turn).map(|v| v as f32) });
            }
            let eye = eye_turn(turns, MH_EYES[e]);
            if (eye[0][0] + eye[1][1] + eye[2][2]) < 3.0 - 1e-9 {
                moves.push(Move { bone: EYES[e].into(), offset: [0.0; 3], turn: quat_of(&eye).map(|v| v as f32) });
            }
        }
        units.push(Unit { name: name.clone(), moves });
    }

    let expressions: Vec<Expression> = SLOTS
        .iter()
        .enumerate()
        .map(|(id, (name, made))| {
            let (source, description, units): (String, String, Vec<(String, f32)>) = match made {
                Made::Scaled(p, by, text) => (
                    (*p).into(),
                    (*text).into(),
                    mh.presets[*p].iter().map(|(u, w)| (u.clone(), ((*w as f32 * by) * 1000.0).round() / 1000.0)).collect(),
                ),
                Made::Described(text, mix) => ("described".into(), (*text).into(), mix.iter().map(|(u, w)| ((*u).into(), *w)).collect()),
            };
            Expression { id: id as u8, name: (*name).into(), source, description, units }
        })
        .collect();
    let shipped = Expressions {
        about: "Facial expressions for any head with KOTOR's face bones, made from MakeHuman's face pose units and expression presets \
                (MakeHuman Community 1.2.0, files.makehumancommunity.org/releases/makehuman-community-1.2.0-macos.zip, data/poseunits \
                and data/expressions, all marked CC0) by crates/game/examples/expression_solve.rs. This file is CC0 too."
            .into(),
        units,
        expressions,
    };
    if let Some(out) = out {
        std::fs::write(&out, serde_json::to_string_pretty(&shipped).unwrap() + "\n").expect("out.json");
    }

    if let Some(report) = report {
        let mut rows = serde_json::Map::new();
        for e in &shipped.expressions {
            let pose: Vec<(String, V3, M3)> =
                shipped.pose(e.id, 1.0).into_iter().map(|(b, t, q)| (b, t.map(f64::from), matrix_of(q.map(f64::from)))).collect();
            let weights: Vec<(usize, f64)> = e.units.iter().map(|(u, w)| (mh.unit(u), f64::from(*w))).collect();
            let posed = mh.pose(&mh.blend(&weights));
            let mh_moves: Vec<V3> = features.iter().map(|&i| apply(&unit_axes, sub(posed[order[i]], rest[order[i]]))).collect();
            let mut per_head = serde_json::Map::new();
            for head in solved.iter().chain(&checked).chain([&ours]) {
                let rest_f = head.features(&BTreeMap::new());
                let scaled: Vec<(String, V3, M3)> = pose.iter().map(|(b, t, r)| (b.clone(), scale(*t, head.key_scale), *r)).collect();
                let now = head.features(&head.by_index(&scaled));
                let target: Vec<V3> = mh_moves.iter().map(|m| scale(*m, head.eyes / mh_eyes)).collect();
                per_head.insert(head.name.clone(), json!(reach(&now, &rest_f, &target)));
            }
            let largest: BTreeMap<String, (f64, f64)> = pose
                .iter()
                .map(|(b, t, r)| {
                    let angle = ((r[0][0] + r[1][1] + r[2][2] - 1.0) / 2.0).clamp(-1.0, 1.0).acos().to_degrees();
                    (b.clone(), ((dot(*t, *t).sqrt() * 1000.0).round() / 10.0, angle.round()))
                })
                .collect();
            rows.insert(format!("{} {}", e.id + 1, e.source), json!({ "reach": per_head, "bones_cm_deg": largest }));
        }
        std::fs::write(report, serde_json::to_string_pretty(&rows).unwrap()).unwrap();
    }
}

/// The vertex of the base mesh, among the kit's head's, that `unit` moves furthest.
fn features_of_unit(mh: &MakeHuman, order: &[usize], rest: &[V3], unit: &str) -> usize {
    let posed = mh.pose(&mh.units[mh.unit(unit)].1);
    *order.iter().max_by(|&&a, &&b| dot(sub(posed[a], rest[a]), sub(posed[a], rest[a])).total_cmp(&dot(sub(posed[b], rest[b]), sub(posed[b], rest[b])))).unwrap()
}

/// The slots the options compare, counted from 0: the grin, the surprise, the sad face and the anger.
const OPTION_SLOTS: [usize; 4] = [3, 6, 11, 15];

/// MakeHuman's units built into each compared slot from a plain description of the face (option C), with the description.
const DESCRIBED: [(&str, &[(&str, f32)]); 4] = [
    (
        "Grin: mouth corners pulled up and back, cheeks raised, lower lids pushed up, lips parted showing the upper teeth.",
        &[
            ("MouthLeftPullUp", 1.0),
            ("MouthRightPullUp", 1.0),
            ("MouthLeftPullSide", 0.6),
            ("MouthRightPullSide", 0.6),
            ("LeftCheekUp", 1.0),
            ("RightCheekUp", 1.0),
            ("LeftLowerLidUp", 0.7),
            ("RightLowerLidUp", 0.7),
            ("UpperLipUp", 0.7),
            ("lowerLipDown", 0.4),
        ],
    ),
    (
        "Surprise. The inner and outer brows rise high, the upper lids open wide, and the jaw drops.",
        &[
            ("LeftInnerBrowUp", 1.0),
            ("RightInnerBrowUp", 1.0),
            ("LeftOuterBrowUp", 1.0),
            ("RightOuterBrowUp", 1.0),
            ("LeftUpperLidOpen", 1.0),
            ("RightUpperLidOpen", 1.0),
            ("JawDrop", 0.8),
        ],
    ),
    (
        "Sadness. The inner brows rise, the mouth corners pull down, and the chin pushes the lower lip up. MakeHuman has no unit that \
         draws the brows together, so the inner brows only rise.",
        &[
            ("LeftInnerBrowUp", 1.0),
            ("RightInnerBrowUp", 1.0),
            ("MouthLeftPullDown", 1.0),
            ("MouthRightPullDown", 1.0),
            ("lowerLipUp", 0.6),
            ("ChinForward", 0.3),
        ],
    ),
    (
        "Anger. The brows are lowered and drawn together, the upper lids open wide, the upper lip is raised, and the nostrils lift. \
         MakeHuman's nose wrinkler stands in for drawing the brows together and flaring the nostrils.",
        &[
            ("LeftBrowDown", 1.0),
            ("RightBrowDown", 1.0),
            ("NoseWrinkler", 0.6),
            ("LeftUpperLidOpen", 0.6),
            ("RightUpperLidOpen", 0.6),
            ("UpperLipUp", 0.8),
        ],
    ),
];

/// Writes three files of expressions to `dir`, the shipped ones with the compared slots made three ways: A, a mix of MakeHuman's
/// units whose feature moves come nearest KOTOR's own key in that slot; B, the slot's preset scaled until its largest feature move
/// is the mean largest move of KOTOR's keys; C, a mix written from a plain description of the face. Feature moves are relative to
/// the distance between the eyes. KOTOR's are measured on `heads` from its unused `emotions` clip (`clips`: the women's, the
/// men's), each key against key 1, which is KOTOR's rest face.
#[allow(clippy::too_many_arguments)]
fn options(dir: &Path, mh: &MakeHuman, order: &[usize], rest: &[V3], features: &[usize], axes: &M3, mh_eyes: f64, heads: Vec<&Head>, clips: &[asset_odyssey::anim::AnimationIr; 2]) {
    std::fs::create_dir_all(dir).unwrap();
    if let Some(h) = heads.first() {
        let f = h.features(&BTreeMap::new());
        eprintln!("{}: eyela {:?} jaw {:?} chin {:?} brow inner L {:?} mouth corner L {:?}", h.name, h.bone("eyela").map(|b| h.places[b]), h.bone("f_jaw_g").map(|b| h.places[b]), f[18], f[0], f[7]);
        eprintln!("axes: MakeHuman up goes to {:?}, forward to {:?}", apply(axes, [0.0, 1.0, 0.0]), apply(axes, [0.0, 0.0, 1.0]));
    }
    // KOTOR's keys, as relative feature moves, the mean over the heads
    let mut kotor = vec![vec![[0.0; 3]; FEATURES.len()]; 16];
    for head in &heads {
        let woman = head.name.contains("f") && !head.name.contains("carth") || head.name.contains("bastila") || head.name.contains("kreia");
        let clip = &clips[usize::from(!woman)];
        let at0 = head.features_in(clip, 0.0);
        for (k, key) in kotor.iter_mut().enumerate() {
            let now = head.features_in(clip, k as f32 / 30.0);
            for (f, m) in key.iter_mut().enumerate() {
                *m = add(*m, scale(sub(now[f], at0[f]), 1.0 / head.eyes / heads.len() as f64));
            }
        }
    }
    let size = |moves: &[V3]| moves.iter().map(|m| dot(*m, *m).sqrt()).fold(0.0, f64::max);
    let target_size = kotor[1..].iter().map(|k| size(k)).sum::<f64>() / 15.0;
    eprintln!("KOTOR's keys move their furthest feature by {:.3} of the eyes' distance on average", target_size);
    // each unit's relative feature moves on MakeHuman
    let moves_of = |turns: &[M3]| -> Vec<V3> {
        let posed = mh.pose(turns);
        features.iter().map(|&i| scale(apply(axes, sub(posed[order[i]], rest[order[i]])), 1.0 / mh_eyes)).collect()
    };
    let usable: Vec<usize> = (1..mh.units.len()).filter(|&u| !mh.units[u].0.starts_with("Tongue") && !mh.units[u].0.contains("Eye")).collect();
    let unit_moves: Vec<Vec<V3>> = usable.iter().map(|&u| moves_of(&mh.units[u].1)).collect();
    let weigh = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + DEPTH * DEPTH * a[2] * b[2];
    let shipped: Expressions = serde_json::from_str(&std::fs::read_to_string(ui::catalogue::designer_head().join("expressions.json")).unwrap()).unwrap();
    let mut files = [shipped.clone(), shipped.clone(), shipped.clone()];
    let mut notes = serde_json::Map::new();
    for (n, &slot) in OPTION_SLOTS.iter().enumerate() {
        let preset: Vec<(String, f32)> = shipped.expressions[slot].units.clone();
        // A: weights from 0 to 3 that bring the units' summed feature moves nearest KOTOR's key, by coordinate descent
        let target = &kotor[slot];
        let gram: Vec<Vec<f64>> = unit_moves.iter().map(|a| unit_moves.iter().map(|b| a.iter().zip(b).map(|(p, q)| weigh(*p, *q)).sum()).collect()).collect();
        let towards: Vec<f64> = unit_moves.iter().map(|a| a.iter().zip(target).map(|(p, q)| weigh(*p, *q)).sum()).collect();
        let ridge = 3e-2 * gram.iter().enumerate().map(|(i, r)| r[i]).sum::<f64>() / gram.len() as f64;
        let mut w = vec![0.0; usable.len()];
        for _ in 0..2000 {
            for i in 0..w.len() {
                let off: f64 = (0..w.len()).filter(|&j| j != i).map(|j| gram[i][j] * w[j]).sum();
                w[i] = ((towards[i] - off) / (gram[i][i] + ridge)).clamp(0.0, 3.0);
            }
        }
        let a: Vec<(String, f32)> =
            usable.iter().zip(&w).filter(|(_, w)| **w > 0.01).map(|(&u, w)| (mh.units[u].0.clone(), ((w * 1000.0).round() / 1000.0) as f32)).collect();
        // B: the preset scaled to KOTOR's size
        let preset_moves = moves_of(&mh.blend(&preset.iter().map(|(u, w)| (mh.unit(u), f64::from(*w))).collect::<Vec<_>>()));
        let by = target_size / size(&preset_moves).max(1e-9);
        let b: Vec<(String, f32)> = preset.iter().map(|(u, w)| (u.clone(), ((f64::from(*w) * by * 1000.0).round() / 1000.0) as f32)).collect();
        // C: from the description
        let c: Vec<(String, f32)> = DESCRIBED[n].1.iter().map(|(u, w)| ((*u).to_string(), *w)).collect();
        let reach = |weights: &[(String, f32)]| -> f64 {
            let m = moves_of(&mh.blend(&weights.iter().map(|(u, w)| (mh.unit(u), f64::from(*w))).collect::<Vec<_>>()));
            let (mut along, mut whole) = (0.0, 0.0);
            for (p, t) in m.iter().zip(target) {
                along += weigh(*p, *t);
                whole += weigh(*t, *t);
            }
            (along / whole.max(1e-12) * 100.0).round() / 100.0
        };
        notes.insert(
            format!("slot {}", slot + 1),
            json!({
                "kotor_largest_move": size(target),
                "kotor_moves": FEATURES.iter().zip(target).map(|(f, m)| (f.0, m.map(|x| (x * 1000.0).round() / 1000.0))).collect::<Vec<_>>(),
                "preset_moves": FEATURES.iter().zip(&preset_moves).map(|(f, m)| (f.0, m.map(|x| (x * 1000.0).round() / 1000.0))).collect::<Vec<_>>(),
                "a": { "weights": a, "share_of_kotor_key": reach(&a) },
                "b": { "scale": by, "weights": b, "share_of_kotor_key": reach(&b) },
                "c": { "description": DESCRIBED[n].0, "weights": c, "share_of_kotor_key": reach(&c) },
                "preset": { "share_of_kotor_key": reach(&preset) },
            }),
        );
        files[0].expressions[slot].units = a;
        files[1].expressions[slot].units = b;
        files[2].expressions[slot].units = c;
    }
    for (file, name) in files.iter().zip(["a", "b", "c"]) {
        std::fs::write(dir.join(format!("expressions-{name}.json")), serde_json::to_string_pretty(file).unwrap()).unwrap();
    }
    notes.insert("kotor_mean_largest_move".into(), json!(target_size));
    std::fs::write(dir.join("options.json"), serde_json::to_string_pretty(&notes).unwrap()).unwrap();
}
