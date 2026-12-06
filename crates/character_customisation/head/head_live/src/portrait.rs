//! The portrait the player takes of their head in the designer (Superd22/kjk issue 53): what it shows, as the head record keeps it.
//!
//! The player's choice is a `Choice`: the face's expression, the body's pose, the head's turn and the background's gradient. The
//! record keeps it in settings under `PREFIX` (`Choice::of`, `Choice::write`). A choice without a background takes the gradient of
//! the KOTOR portrait the head started from (`Background::of_kotor`). The settings are not part of the head's cache key
//! (`record::Record::key`), so a new portrait never builds or paints the head again. The picture is kept in the head's bake folder as
//! `file_name`, which names the portrait's own settings, and is rendered again whenever it is missing. Saves never hold it.

use serde::{Deserialize, Serialize};

use crate::record::Record;

pub(crate) const PREFIX: &str = "look.portrait.";
const EXPRESSION: &str = "look.portrait.expression";
const POSE: &str = "look.portrait.pose";
const TURN: &str = "look.portrait.turn";
/// The background's two colours, each as `0xRRGGBB`, and its direction in degrees.
const BACKGROUND_START: &str = "look.portrait.background_start";
const BACKGROUND_END: &str = "look.portrait.background_end";
const BACKGROUND_DIRECTION: &str = "look.portrait.background_direction";

/// The portrait's width and height in pixels.
pub const SIZE: u32 = 512;

/// How the head's face is held for the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    /// The body's pose sets the face, as it does in play.
    Pose,
    /// One of the talking clips both games have, held at `Expression::at` of its length.
    Talk(&'static str),
    /// One of our own facial expressions, by its id (`crate::expressions`). Both games play them the same.
    Expression(u8),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Expression {
    /// The name the designer shows, unless the expressions' data names it (`Expression::name`).
    pub label: &'static str,
    pub face: Face,
    /// Where the clip is held, as a share of its length.
    pub at: f32,
}

/// The expressions, in the designer's order. The index is the value `EXPRESSION` keeps, so new ones go at the end.
pub const EXPRESSIONS: [Expression; 22] = [
    Expression { label: "Still", face: Face::Pose, at: 0.0 },
    Expression { label: "Talking", face: Face::Talk("tlknorm"), at: 0.5 },
    Expression { label: "Laughing", face: Face::Talk("tlklaugh"), at: 0.5 },
    Expression { label: "Sad", face: Face::Talk("tlksad"), at: 0.5 },
    Expression { label: "Pleading", face: Face::Talk("tlkplead"), at: 0.5 },
    Expression { label: "Forceful", face: Face::Talk("tlkforce"), at: 0.5 },
    Expression { label: "Expression 1", face: Face::Expression(0), at: 0.0 },
    Expression { label: "Expression 2", face: Face::Expression(1), at: 0.0 },
    Expression { label: "Expression 3", face: Face::Expression(2), at: 0.0 },
    Expression { label: "Expression 4", face: Face::Expression(3), at: 0.0 },
    Expression { label: "Expression 5", face: Face::Expression(4), at: 0.0 },
    Expression { label: "Expression 6", face: Face::Expression(5), at: 0.0 },
    Expression { label: "Expression 7", face: Face::Expression(6), at: 0.0 },
    Expression { label: "Expression 8", face: Face::Expression(7), at: 0.0 },
    Expression { label: "Expression 9", face: Face::Expression(8), at: 0.0 },
    Expression { label: "Expression 10", face: Face::Expression(9), at: 0.0 },
    Expression { label: "Expression 11", face: Face::Expression(10), at: 0.0 },
    Expression { label: "Expression 12", face: Face::Expression(11), at: 0.0 },
    Expression { label: "Expression 13", face: Face::Expression(12), at: 0.0 },
    Expression { label: "Expression 14", face: Face::Expression(13), at: 0.0 },
    Expression { label: "Expression 15", face: Face::Expression(14), at: 0.0 },
    Expression { label: "Expression 16", face: Face::Expression(15), at: 0.0 },
];

impl Expression {
    /// The name the designer shows: our own expressions take the name their data gives them.
    pub fn name(&self) -> &'static str {
        match self.face {
            Face::Expression(id) => crate::expressions::Expressions::shipped().get(id).map_or(self.label, |e| e.name.as_str()),
            _ => self.label,
        }
    }
}

/// A body pose: a clip of the body's, held at `at` of its length.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub name: &'static str,
    pub clip: &'static str,
    pub at: f32,
    /// Only KOTOR 2's bodies have the clip.
    pub kotor2_only: bool,
}

const fn pose(name: &'static str, clip: &'static str, at: f32, kotor2_only: bool) -> Pose {
    Pose { name, clip, at, kotor2_only }
}

/// The poses, in the designer's order. The index is the value `POSE` keeps, so new ones go at the end.
pub const POSES: [Pose; 16] = [
    pose("Standing", "pause1", 0.0, false),
    pose("At ease", "pause2", 0.0, false),
    pose("Restless", "pause3", 0.0, false),
    pose("Listening", "listen", 0.3, false),
    pose("Salute", "salute", 0.5, false),
    pose("Bow", "bow", 0.25, false),
    pose("Greeting", "greeting", 0.5, false),
    pose("Taunt", "taunt", 0.5, false),
    pose("Victory", "victory", 0.5, false),
    pose("Flirt", "flirt", 0.5, false),
    pose("Meditate", "meditate", 0.5, false),
    pose("Horror", "horror", 0.5, false),
    pose("Hand on heart", "touchheart", 0.5, true),
    pose("Shrug", "shrug", 0.5, true),
    pose("Point", "point", 0.5, true),
    pose("Bored", "pausebrd", 0.0, true),
];

impl Pose {
    pub fn in_game(&self, kotor2: bool) -> bool {
        kotor2 || !self.kotor2_only
    }
}

/// The portrait's background: a straight gradient from `start` to `end`, in sRGB. `direction` is the way it runs across the picture,
/// in degrees: 0 runs from the left edge to the right edge, and 90 from the top edge to the bottom edge. The two colours sit in the
/// picture's corners furthest back and furthest along that way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Background {
    pub start: [u8; 3],
    pub end: [u8; 3],
    pub direction: i16,
}

const fn rgb(packed: u32) -> [u8; 3] {
    [(packed >> 16) as u8, (packed >> 8) as u8, packed as u8]
}

const fn bg(start: u32, end: u32, direction: i16) -> Background {
    Background { start: rgb(start), end: rgb(end), direction }
}

/// The gradient a portrait not in `KOTOR_BACKGROUNDS` takes: KOTOR 2's dark mauve to dusty rose, top to bottom.
pub const DEFAULT_BACKGROUND: Background = bg(0x42332c, 0x977967, 90);

/// The background of each player portrait of both games (`portraits.2da`'s rows with `forpc`), measured from its picture. Each is a
/// straight gradient fitted to the picture's background, within 1.2 to 3.6 of 255 on average. KOTOR 2's portraits use four pairs of
/// colours, each running along one of the picture's edges. KOTOR 1's each have their own colours and slant. The dark side's
/// pictures (`d1`, `d2`) darken and grey these colours, which Superd22/kjk issue 95 will add.
pub const KOTOR_BACKGROUNDS: [(&str, Background); 63] = [
    ("po_pfha1", bg(0x4c3523, 0xb98055, -170)),
    ("po_pfha2", bg(0x4b392c, 0xac8163, -176)),
    ("po_pfha3", bg(0x554d3c, 0xaf9e7b, -2)),
    ("po_pfha4", bg(0x4b3d28, 0xb3905e, 166)),
    ("po_pfha5", bg(0x825d40, 0xbe885f, -173)),
    ("po_pfhc1", bg(0xa88f57, 0xd5b56d, -156)),
    ("po_pfhc2", bg(0x4c392b, 0xa1795d, 177)),
    ("po_pfhc3", bg(0x463825, 0xb59261, 141)),
    ("po_pfhc4", bg(0x52462a, 0xa99057, -172)),
    ("po_pfhc5", bg(0x6b4c34, 0xbf8961, 7)),
    ("po_pfhb1", bg(0x674a30, 0xdaa068, -159)),
    ("po_pfhb2", bg(0x483a25, 0xaf8e5d, 172)),
    ("po_pfhb3", bg(0x4a4736, 0x9b9472, 9)),
    ("po_pfhb4", bg(0x463925, 0xad8c5c, -163)),
    ("po_pfhb5", bg(0x3b2f1f, 0xb08e5e, 147)),
    ("po_pmha1", bg(0x5f442d, 0xbb8354, -179)),
    ("po_pmha2", bg(0x3e3525, 0xa1875b, -173)),
    ("po_pmha3", bg(0x4b4326, 0x867743, -19)),
    ("po_pmha4", bg(0x463a27, 0x8f764b, -11)),
    ("po_pmha5", bg(0x54453a, 0xd3ae8e, -153)),
    ("po_pmhc1", bg(0x574e2c, 0x96854b, -15)),
    ("po_pmhc2", bg(0x585033, 0xb0a164, -172)),
    ("po_pmhc3", bg(0x3f3927, 0xa09161, 170)),
    ("po_pmhc4", bg(0x4e4331, 0xc8ac7b, -124)),
    ("po_pmhc5", bg(0x534a33, 0xceb87d, 170)),
    ("po_pmhb1", bg(0x503926, 0xb27d51, -96)),
    ("po_pmhb2", bg(0x2a261b, 0x9a8b5e, -140)),
    ("po_pmhb3", bg(0x4e4931, 0xdfd188, 139)),
    ("po_pmhb4", bg(0x292318, 0x897249, -139)),
    ("po_pmhb5", bg(0x524733, 0xc5a97a, -120)),
    ("po_pfha01", bg(0x39674d, 0xb5c894, 0)),
    ("po_pfha06", bg(0x534e32, 0xc6ba7c, -90)),
    ("po_pfha03", bg(0x42332c, 0x977967, 180)),
    ("po_pfha04", bg(0x583e2b, 0xaa764c, 180)),
    ("po_pfha05", bg(0x42332c, 0x977967, 180)),
    ("po_pfhc01", bg(0x42332c, 0x987a67, -90)),
    ("po_pfhc02", bg(0x36674d, 0xb6c895, -90)),
    ("po_pfhc07", bg(0x593f2b, 0xab774c, 0)),
    ("po_pfhc06", bg(0x41332b, 0x987a67, 90)),
    ("po_pfhc05", bg(0x583e2b, 0xab774c, -90)),
    ("po_pfhb01", bg(0x3a674d, 0xb5c894, 0)),
    ("po_pfhb02", bg(0x42332c, 0x997a68, 90)),
    ("po_pfhb03", bg(0x534e32, 0xc6ba7c, -90)),
    ("po_pfhb04", bg(0x534e32, 0xc6ba7c, -90)),
    ("po_pfhb05", bg(0x583e2b, 0xab774c, -89)),
    ("po_pmha01", bg(0x534f33, 0xc6ba7c, 180)),
    ("po_pmha05", bg(0x583e29, 0xab774d, -90)),
    ("po_pmha07", bg(0x39674d, 0xb5c894, 180)),
    ("po_pmha06", bg(0x42332c, 0x987a67, -90)),
    ("po_pmhc01", bg(0x544f33, 0xc6ba7b, 0)),
    ("po_pmhc06", bg(0x524d32, 0xc6ba7b, -90)),
    ("po_pmhc03", bg(0x583e2b, 0xab774c, 90)),
    ("po_pmhc04", bg(0x41332b, 0x997a68, 90)),
    ("po_pmhc07", bg(0x583e2b, 0xaa764c, 180)),
    ("po_pmhb06", bg(0x583e2a, 0xab774d, -90)),
    ("po_pmhb08", bg(0x39674d, 0xb5c894, 0)),
    ("po_pmhb10", bg(0x38664c, 0xb5cb97, 90)),
    ("po_pmhb07", bg(0x544f33, 0xc6b97b, 0)),
    ("po_pmhb09", bg(0x524d31, 0xc7ba7c, -90)),
    ("po_pmhh01", bg(0x36674d, 0xb5c894, -90)),
    ("po_pfhh01", bg(0x42332c, 0x987a67, -90)),
    ("po_pfhh02", bg(0x38674d, 0xb5ca96, 90)),
    ("po_pmhh02", bg(0x524d32, 0xc7bb7c, -90)),
];

/// The colours the designer offers for each end of the background, by name.
pub const BACKGROUND_COLOURS: [(&str, [u8; 3]); 22] = [
    ("Dark green", [0x39, 0x67, 0x4d]),
    ("Pale green", [0xb5, 0xc8, 0x94]),
    ("Dark olive", [0x53, 0x4e, 0x32]),
    ("Khaki", [0xc6, 0xba, 0x7c]),
    ("Dark rust", [0x58, 0x3e, 0x2b]),
    ("Tan", [0xab, 0x77, 0x4c]),
    ("Dark mauve", [0x42, 0x33, 0x2c]),
    ("Dusty rose", [0x97, 0x79, 0x67]),
    ("Slate", [0x2e, 0x2d, 0x35]),
    ("Grey violet", [0x56, 0x54, 0x61]),
    ("Black", [0x10, 0x10, 0x12]),
    ("Charcoal", [0x30, 0x32, 0x36]),
    ("Silver", [0xa8, 0xac, 0xb0]),
    ("Ivory", [0xe6, 0xe0, 0xcc]),
    ("Navy", [0x1c, 0x2a, 0x4a]),
    ("Steel blue", [0x4a, 0x6a, 0x8c]),
    ("Sky", [0x9c, 0xc0, 0xdc]),
    ("Crimson", [0x6a, 0x1c, 0x20]),
    ("Ember", [0xb5, 0x50, 0x2a]),
    ("Plum", [0x4a, 0x2a, 0x4a]),
    ("Teal", [0x1f, 0x5a, 0x5a]),
    ("Gold", [0xc8, 0xa0, 0x40]),
];

impl Background {
    /// The background of KOTOR portrait `portrait` (`portraits.2da`'s `baseresref`), or `DEFAULT_BACKGROUND` for one not measured.
    pub fn of_kotor(portrait: &str) -> Background {
        (KOTOR_BACKGROUNDS.iter())
            .find(|(name, _)| name.eq_ignore_ascii_case(portrait))
            .map_or(DEFAULT_BACKGROUND, |(_, background)| *background)
    }

    fn kept(record: &Record) -> Option<Background> {
        let colour = |id: &str| Some(rgb(record.settings.get(id)?.max(0.0) as u32));
        Some(Background {
            start: colour(BACKGROUND_START)?,
            end: colour(BACKGROUND_END)?,
            direction: record.settings.get(BACKGROUND_DIRECTION)?.round() as i16,
        })
    }

    fn settings(&self) -> [(&'static str, f64); 3] {
        let packed = |[r, g, b]: [u8; 3]| f64::from(u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b));
        [
            (BACKGROUND_START, packed(self.start)),
            (BACKGROUND_END, packed(self.end)),
            (BACKGROUND_DIRECTION, f64::from(self.direction)),
        ]
    }

    /// The colour at `(u, v)` across the picture, each from 0 at the left or top edge to 1 at the right or bottom edge.
    pub fn at(&self, u: f32, v: f32) -> [u8; 3] {
        let (dy, dx) = f32::from(self.direction).to_radians().sin_cos();
        let reach = 0.5 * (dx.abs() + dy.abs()).max(f32::EPSILON);
        let t = (0.5 + ((u - 0.5) * dx + (v - 0.5) * dy) / reach * 0.5).clamp(0.0, 1.0);
        std::array::from_fn(|c| (f32::from(self.start[c]) + (f32::from(self.end[c]) - f32::from(self.start[c])) * t).round() as u8)
    }

    /// The gradient as a picture `side` pixels square, RGBA, row by row from the top.
    pub fn rgba(&self, side: u32) -> Vec<u8> {
        let step = 1.0 / (side.max(2) - 1) as f32;
        (0..side)
            .flat_map(|y| (0..side).map(move |x| (x, y)))
            .flat_map(|(x, y)| {
                let [r, g, b] = self.at(x as f32 * step, y as f32 * step);
                [r, g, b, 255]
            })
            .collect()
    }
}

/// The player's choice of portrait: the expression and the pose by their places in `EXPRESSIONS` and `POSES`, the head's turn in
/// degrees, positive to the character's left, and the background, when the player chose one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Choice {
    pub expression: usize,
    pub pose: usize,
    pub turn: i8,
    pub background: Option<Background>,
}

impl Choice {
    /// The choice `record` keeps. Missing values are the first expression and pose, no turn and no background.
    pub fn of(record: &Record) -> Choice {
        let value = |id: &str| record.settings.get(id).copied();
        Choice {
            expression: value(EXPRESSION).map_or(0, |v| v.max(0.0) as usize),
            pose: value(POSE).map_or(0, |v| v.max(0.0) as usize),
            turn: value(TURN).map_or(0, |v| v.round() as i8),
            background: Background::kept(record),
        }
    }

    /// `record` keeps this choice from now on.
    pub fn write(&self, record: &mut Record) {
        record.settings.retain(|id, _| !id.starts_with(PREFIX));
        let mut kept = vec![(EXPRESSION, self.expression as f64), (POSE, self.pose as f64), (TURN, f64::from(self.turn))];
        kept.extend(self.background.iter().flat_map(Background::settings));
        record.settings.extend(kept.into_iter().map(|(id, value)| (id.to_string(), value)));
    }

    /// The choice as `game` shows it for a head started from KOTOR portrait `start`: a pose the game's bodies lack stands, and no
    /// background is the KOTOR portrait's.
    pub fn portrait(&self, kotor2: bool, start: &str) -> Portrait {
        Portrait {
            expression: EXPRESSIONS.get(self.expression).copied().unwrap_or(EXPRESSIONS[0]),
            pose: POSES.get(self.pose).copied().filter(|pose| pose.in_game(kotor2)).unwrap_or(POSES[0]),
            turn: f32::from(self.turn),
            background: self.background.unwrap_or_else(|| Background::of_kotor(start)),
        }
    }
}

/// A choice of portrait as it is drawn (`Choice::portrait`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Portrait {
    pub expression: Expression,
    pub pose: Pose,
    pub turn: f32,
    pub background: Background,
}

/// The picture's file name in the head's bake folder: it names the portrait's settings and the shipped expressions, so that a new
/// portrait is a new file.
pub fn file_name(record: &Record) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(&SIZE.to_le_bytes());
    hasher.update(crate::expressions::TEXT.as_bytes());
    for (id, value) in record.settings.iter().filter(|(id, _)| id.starts_with(PREFIX)) {
        hasher.update(id.as_bytes());
        hasher.update(&value.to_bits().to_le_bytes());
    }
    format!("portrait-{}.png", &hasher.finalize().to_hex()[..16])
}
