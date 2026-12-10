//! Facial expressions for our head, as data (`data/head/expressions.json`, CC0): the face pose units, each a move and a turn of some
//! of our face bones, and the expressions, each a mix of units by weight. The game's example `expression_solve` makes the file from
//! MakeHuman's CC0 face pose units and expression presets.
//!
//! An expression is known by its `id`, which never changes once shipped: a saved portrait keeps it, and a later emote could send it
//! with a strength. `Expressions::pose` turns an id and a strength into the moves of the face bones, which any head with our face
//! bones plays (`game::expressions`).
//!
//! A bone's move and turn are in the head model's axes (+Y forward, +Z up, the character's left at -X). The move is in metres for a
//! head of key scale 1, so a head plays it scaled by its own key scale, as it plays KOTOR's clips. The turn is about the bone's own
//! place.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// The shipped file's text. The portrait's picture names it (`crate::portrait::file_name`), so that new expressions draw it again.
pub(crate) const TEXT: &str = include_str!("../../../../../data/head/expressions.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Expressions {
    /// Where the file comes from and its license.
    pub about: String,
    pub units: Vec<Unit>,
    pub expressions: Vec<Expression>,
}

/// A face pose unit, named as MakeHuman names it, and the moves of the bones it moves.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Unit {
    pub name: String,
    pub moves: Vec<Move>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Move {
    pub bone: String,
    pub offset: [f32; 3],
    /// A unit quaternion, x, y, z, w.
    pub turn: [f32; 4],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Expression {
    pub id: u8,
    /// The name the designer shows.
    pub name: String,
    /// Where the weights come from: a MakeHuman preset, or a mix written from `description`.
    pub source: String,
    /// What the face is meant to be, in plain words: the moves of the brows, lids, cheeks, mouth and jaw the mix is written from.
    #[serde(default)]
    pub description: String,
    /// Each unit by name, and its weight.
    pub units: Vec<(String, f32)>,
}

/// A face bone's move and turn in a pose: its name, its move and its turn, as in `Move`.
pub type BonePose = (String, [f32; 3], [f32; 4]);

impl Expressions {
    /// The expressions the game ships, or for a test the file `KJK_EXPRESSIONS` names, so that pictures can compare other
    /// expressions without a new build.
    pub fn shipped() -> &'static Expressions {
        static SHIPPED: OnceLock<Expressions> = OnceLock::new();
        SHIPPED.get_or_init(|| {
            let asked = std::env::var_os("KJK_EXPRESSIONS").and_then(|path| std::fs::read_to_string(path).ok());
            serde_json::from_str(asked.as_deref().unwrap_or(TEXT)).expect("the expressions' file")
        })
    }

    pub fn get(&self, id: u8) -> Option<&Expression> {
        self.expressions.iter().find(|e| e.id == id)
    }

    /// The face bones' moves for expression `id` at `strength`, 0 for none and 1 for the whole expression. The units' moves add up
    /// by weight. Their turns are each taken toward no turn by its weight and then applied one after the other, as MakeHuman blends
    /// them. Nothing for an unknown id.
    pub fn pose(&self, id: u8, strength: f32) -> Vec<BonePose> {
        let Some(expression) = self.get(id) else {
            return Vec::new();
        };
        let mut out: Vec<BonePose> = Vec::new();
        for (name, weight) in &expression.units {
            let Some(unit) = self.units.iter().find(|u| &u.name == name) else {
                continue;
            };
            let weight = weight * strength;
            for m in &unit.moves {
                let i = match out.iter().position(|b| b.0 == m.bone) {
                    Some(i) => i,
                    None => {
                        out.push((m.bone.clone(), [0.0; 3], [0.0, 0.0, 0.0, 1.0]));
                        out.len() - 1
                    }
                };
                let bone = &mut out[i];
                for k in 0..3 {
                    bone.1[k] += weight * m.offset[k];
                }
                bone.2 = multiply(toward(m.turn, weight), bone.2);
            }
        }
        out
    }
}

/// `turn` taken toward no turn: its angle times `share`, about the same axis.
fn toward(turn: [f32; 4], share: f32) -> [f32; 4] {
    let turn = if turn[3] < 0.0 { turn.map(|x| -x) } else { turn };
    let half = turn[3].clamp(-1.0, 1.0).acos();
    let s = half.sin();
    if s.abs() < 1e-7 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let (ns, nc) = (half * share).sin_cos();
    [turn[0] / s * ns, turn[1] / s * ns, turn[2] / s * ns, nc]
}

/// The turn `a` applied after the turn `b`.
fn multiply(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_slot_is_shipped_and_every_unit_known() {
        let shipped = Expressions::shipped();
        for id in 0..16 {
            let e = shipped.get(id).unwrap_or_else(|| panic!("no expression {id}"));
            for (unit, _) in &e.units {
                assert!(shipped.units.iter().any(|u| &u.name == unit), "{} uses an unknown unit {unit}", e.source);
            }
            assert!(!shipped.pose(id, 1.0).is_empty(), "{} moves no bone", e.source);
        }
    }

    #[test]
    fn strength_scales_the_moves() {
        let shipped = Expressions::shipped();
        let (full, half) = (shipped.pose(1, 1.0), shipped.pose(1, 0.5));
        for (a, b) in full.iter().zip(&half) {
            for k in 0..3 {
                assert!((a.1[k] / 2.0 - b.1[k]).abs() < 1e-6);
            }
        }
        assert!(shipped.pose(1, 0.0).iter().all(|b| b.1 == [0.0; 3] && (b.2[3] - 1.0).abs() < 1e-6));
    }
}
