//! The portrait the player takes of their head in the designer (Superd22/kjk issue 53): what it shows, as the head record keeps it.
//!
//! The record keeps three settings under `PREFIX`: the face's expression (`EXPRESSION`, an index into `EXPRESSIONS`), the body's pose
//! (`POSE`, an index into `POSES`) and the head's turn (`TURN`, in degrees, positive to the character's left). They are not part of the
//! head's cache key (`record::Record::key`), so a new portrait never builds or paints the head again. The picture is kept in the head's
//! bake folder as `file_name`, which names the portrait's own settings, and is rendered again whenever it is missing. Saves never hold it.

use crate::record::Record;

/// The prefix of the portrait's settings in the head record.
pub const PREFIX: &str = "look.portrait.";
pub const EXPRESSION: &str = "look.portrait.expression";
pub const POSE: &str = "look.portrait.pose";
pub const TURN: &str = "look.portrait.turn";

/// The portrait's width and height in pixels.
pub const SIZE: u32 = 512;

/// How the head's face is held for the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    /// The body's pose sets the face, as it does in play.
    Pose,
    /// One of the talking clips both games have, held at `Expression::at` of its length.
    Talk(&'static str),
    /// One of the 16 keys of KOTOR 2's unused `emotions` clip, counted from 0. Both games offer them: KOTOR 1 has no such clip, so
    /// it takes KOTOR 2's.
    Emotion(u8),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Expression {
    /// The name the designer shows.
    pub name: &'static str,
    pub face: Face,
    /// Where the clip is held, as a share of its length.
    pub at: f32,
}

/// The expressions, in the designer's order. The index is the value `EXPRESSION` keeps, so new ones go at the end.
pub const EXPRESSIONS: [Expression; 22] = [
    Expression { name: "Still", face: Face::Pose, at: 0.0 },
    Expression { name: "Talking", face: Face::Talk("tlknorm"), at: 0.5 },
    Expression { name: "Laughing", face: Face::Talk("tlklaugh"), at: 0.5 },
    Expression { name: "Sad", face: Face::Talk("tlksad"), at: 0.5 },
    Expression { name: "Pleading", face: Face::Talk("tlkplead"), at: 0.5 },
    Expression { name: "Forceful", face: Face::Talk("tlkforce"), at: 0.5 },
    Expression { name: "Expression 1", face: Face::Emotion(0), at: 0.0 },
    Expression { name: "Expression 2", face: Face::Emotion(1), at: 0.0 },
    Expression { name: "Expression 3", face: Face::Emotion(2), at: 0.0 },
    Expression { name: "Expression 4", face: Face::Emotion(3), at: 0.0 },
    Expression { name: "Expression 5", face: Face::Emotion(4), at: 0.0 },
    Expression { name: "Expression 6", face: Face::Emotion(5), at: 0.0 },
    Expression { name: "Expression 7", face: Face::Emotion(6), at: 0.0 },
    Expression { name: "Expression 8", face: Face::Emotion(7), at: 0.0 },
    Expression { name: "Expression 9", face: Face::Emotion(8), at: 0.0 },
    Expression { name: "Expression 10", face: Face::Emotion(9), at: 0.0 },
    Expression { name: "Expression 11", face: Face::Emotion(10), at: 0.0 },
    Expression { name: "Expression 12", face: Face::Emotion(11), at: 0.0 },
    Expression { name: "Expression 13", face: Face::Emotion(12), at: 0.0 },
    Expression { name: "Expression 14", face: Face::Emotion(13), at: 0.0 },
    Expression { name: "Expression 15", face: Face::Emotion(14), at: 0.0 },
    Expression { name: "Expression 16", face: Face::Emotion(15), at: 0.0 },
];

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

/// The portrait a record asks for. Unknown or missing values fall back to the first expression and pose and no turn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Portrait {
    pub expression: Expression,
    pub pose: Pose,
    pub turn: f32,
}

impl Portrait {
    pub fn of(record: &Record) -> Portrait {
        let index = |id: &str| record.settings.get(id).map_or(0, |v| v.max(0.0) as usize);
        Portrait::chosen(index(EXPRESSION), index(POSE), record.settings.get(TURN).copied().unwrap_or(0.0) as f32)
    }

    /// The portrait of expression `expression` and pose `pose`, by their places in `EXPRESSIONS` and `POSES`, the head turned `turn`
    /// degrees, as the designer shows a choice before it is kept in the record.
    pub fn chosen(expression: usize, pose: usize, turn: f32) -> Portrait {
        Portrait {
            expression: EXPRESSIONS.get(expression).copied().unwrap_or(EXPRESSIONS[0]),
            pose: POSES.get(pose).copied().unwrap_or(POSES[0]),
            turn,
        }
    }

    /// The picture's file name in the head's bake folder: it names the portrait's settings, so that a new portrait is a new file.
    pub fn file_name(record: &Record) -> String {
        let mut hasher = blake3::Hasher::new();
        hasher.update(&SIZE.to_le_bytes());
        for (id, value) in record.settings.iter().filter(|(id, _)| id.starts_with(PREFIX)) {
            hasher.update(id.as_bytes());
            hasher.update(&value.to_bits().to_le_bytes());
        }
        format!("portrait-{}.png", &hasher.finalize().to_hex()[..16])
    }
}
