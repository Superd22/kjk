//! The lip sliders: the numbers our head's lip part is built from (`kjk_game::lip_part`), as sliders of the Mouth tab that move no
//! vertex. The game finds three of the part's numbers on each head's skin: how wide its mouth is, how wide its Cupid's bow is, and
//! where its corners stand. Their sliders move the found value by their own, so they start at 0 on every head.
//!
//! Each starting head of the designer has lip numbers of its own, fitted to its KOTOR head's mouth (`PRESETS`).

use crate::{Meta, Slider};
use std::path::Path;

/// One lip slider.
pub struct Lip {
    /// The lip part's name for its number, which the slider also shows.
    pub name: &'static str,
    pub hint: &'static str,
    pub unit: &'static str,
    pub low: f32,
    pub high: f32,
    /// Whether the slider moves the value the game finds on the head, rather than setting the number.
    pub moves: bool,
}

const fn lip(name: &'static str, hint: &'static str, unit: &'static str, low: f32, high: f32, moves: bool) -> Lip {
    Lip { name, hint, unit, low, high, moves }
}

/// The lip sliders, in the order the Mouth tab lists them.
pub const SLIDERS: [Lip; 13] = [
    lip("Mouth width", "How much wider or narrower the mouth is than the face's own.", "mm", -6.0, 6.0, true),
    lip("Mouth corners", "How much higher or lower the mouth's corners stand than the face's own.", "mm", -5.0, 5.0, true),
    lip("Upper lip height", "How tall the upper lip is, from its top edge to the line between the lips.", "mm", 1.0, 11.0, false),
    lip("Lower lip height", "How tall the lower lip is, from the line between the lips to its lower edge.", "mm", 2.0, 15.0, false),
    lip("Upper lip fullness", "How far the upper lip stands out in front of the skin above it.", "mm", 0.0, 10.0, false),
    lip("Lower lip fullness", "How far the lower lip stands out in front of the skin under it.", "mm", 0.0, 10.0, false),
    lip("Cupid's bow", "How deep the dip in the middle of the upper lip's top edge is.", "mm", 0.0, 4.0, false),
    lip("Cupid's bow width", "How much farther apart or closer together the two peaks of the upper lip are than the face's own.", "", -0.15, 0.15, true),
    lip("Upper lip ends", "How late the upper lip thins toward the mouth's corners. A higher value keeps it full farther out.", "", 1.0, 6.0, false),
    lip("Lower lip ends", "How late the lower lip thins toward the mouth's corners. A higher value keeps it full farther out.", "", 1.0, 6.0, false),
    lip("Mouth line", "How far down the dark line between the lips lies under the upper lip's front edge.", "mm", 0.0, 5.0, false),
    lip("Lower lip roll", "How far forward the lower lip's lower edge stands. A higher value rolls the lower lip outward.", "", 0.0, 1.2, false),
    lip("Upper lip overhang", "How far forward the upper lip's lower edge stands over the lower lip.", "", 0.0, 1.2, false),
];

/// The tab the lip sliders are shown under.
pub const TAB: &str = "mh_mouth";

/// The ids of the Mouth tab's MakeHuman sliders that shaped the lips before the lip part. The designer does not show them, and a
/// head keeps its own values for them.
pub const REPLACED: [&str; 14] = [
    "mouth.width",
    "mouth.corners_down_up",
    "mouth.lower_lip_height",
    "mouth.cupid_s_bow",
    "mouth.lower_lip_volume",
    "mouth.upper_lip_extent_down_up",
    "mouth.lower_lip_width",
    "mouth.upper_lip_width",
    "mouth.upper_lip_height",
    "mouth.upper_lip_volume",
    "mouth.cupid_s_bow_width",
    "mouth.lower_lip_extent_down_up",
    "mouth.upper_lip_middle_down_up",
    "mouth.lower_lip_middle_down_up",
];

/// The id a head record keeps a lip slider's value by.
pub fn id(lip: &Lip) -> String {
    crate::id_of("lips", lip.name)
}

/// The kit's own lips (`lips.json` in the kit's folder), as the lip part's numbers, which list the sliders' numbers by their names in
/// this order.
const NUMBERS: [&str; 14] = [
    "Mouth width",
    "Mouth curve",
    "Upper lip height",
    "Lower lip height",
    "Upper lip fullness",
    "Lower lip fullness",
    "Cupid's bow",
    "Cupid's bow width",
    "Mouth corners",
    "Upper lip ends",
    "Mouth line",
    "Lower lip ends",
    "Lower lip roll",
    "Upper lip overhang",
];

/// The lip numbers of our own head in the kit's folder `folder`, by name, none when it keeps no lips.
fn own_numbers(folder: &Path) -> Option<Vec<(&'static str, f32)>> {
    let kept: serde_json::Value = serde_json::from_slice(&std::fs::read(folder.join("lips.json")).ok()?).ok()?;
    let numbers = kept["numbers"].as_array()?;
    NUMBERS.iter().zip(numbers).map(|(name, v)| Some((*name, v.as_f64()? as f32))).collect()
}

/// Adds the lip sliders at the end of `meta`'s sliders, at the kit's own lips in `folder`, unless it has them, and keeps their place
/// (`Meta::lips`).
pub(crate) fn add(meta: &mut Meta, folder: &Path) {
    let first_id = id(&SLIDERS[0]);
    if let Some(at) = meta.sliders.iter().position(|s| s.id == first_id) {
        meta.lips = Some(at);
        return;
    }
    let own = own_numbers(folder);
    meta.lips = Some(meta.sliders.len());
    for lip in &SLIDERS {
        let value = if lip.moves { 0.0 } else { own.iter().flatten().find(|(name, _)| *name == lip.name).map_or((lip.low + lip.high) / 2.0, |(_, v)| *v) };
        meta.sliders.push(Slider {
            id: id(lip),
            tab: TAB.into(),
            name: lip.name.into(),
            hint: lip.hint.into(),
            unit: lip.unit.into(),
            low: lip.low,
            high: lip.high,
            value: value.clamp(lip.low, lip.high),
        });
    }
}

/// The lip sliders' values among a head's `values`, one per slider of `SLIDERS`, none when the kit has no lip sliders.
pub fn of<'a>(meta: &Meta, values: &'a [f32]) -> Option<&'a [f32]> {
    let first = meta.lips?;
    values.get(first..first + SLIDERS.len())
}

/// The lip numbers fitted to the mouths of KOTOR's player heads (`lip_part fit`), by head, in the order of `SLIDERS`. The sliders that
/// move a found value hold the head's value less the mean of the heads of its sex, so a preset with a wide mouth has a wider mouth than
/// our head's own.
pub const PRESETS: &str = "preset_lips.json";

/// The lip sliders' values of the starting head `head`, such as `pmhc01`, from the kit's folder `folder` (`PRESETS`), none when it has
/// none.
pub fn preset(folder: &Path, head: &str) -> Option<Vec<f32>> {
    let all: serde_json::Value = serde_json::from_slice(&std::fs::read(folder.join(PRESETS)).ok()?).ok()?;
    let values = all[head.to_ascii_lowercase()].as_array()?;
    (values.len() == SLIDERS.len()).then(|| values.iter().zip(&SLIDERS).map(|(v, lip)| (v.as_f64().unwrap_or(0.0) as f32).clamp(lip.low, lip.high)).collect())
}

/// The KOTOR head of a player portrait's texture: `po_pmhc1` is `pmhc01`, `po_pfha02` is `pfha02`.
pub fn head_of_portrait(texture: &str) -> String {
    let name = texture.to_ascii_lowercase();
    let name = name.strip_prefix("po_").unwrap_or(&name);
    let letters = name.trim_end_matches(|c: char| c.is_ascii_digit());
    let digits = &name[letters.len()..];
    format!("{letters}{digits:0>2}")
}
