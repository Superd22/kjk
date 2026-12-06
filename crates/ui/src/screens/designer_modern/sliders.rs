//! The sliders and choices of the character designer
//! (`screens::designer_modern`), and the values a design gives them.
//!
//! The panel lists the sliders of our head's kit (`head_live`), the head
//! viewer's sliders, in the viewer's tabs. A slider of the left side and
//! the same slider of the right side share a row. Without a kit, the panel
//! lists MakeHuman's face and head sliders as the head viewer once had
//! them, in ten groups, which move no head. A last group holds the skin,
//! eye and hair colours.

use head_paint::hair_groups::{GroupKind, HairGroup, HairGroups};

/// One of MakeHuman's sliders: its words and its range.
#[derive(Debug, Clone, Copy)]
pub struct Slider {
    pub label: &'static str,
    pub low: f32,
    pub high: f32,
}

/// A group of sliders, which one of the designer's group tabs shows.
#[derive(Debug, Clone, Copy)]
pub struct Group {
    pub name: &'static str,
    pub about: &'static str,
    /// Each slider is a pair, a left one and a right one.
    pub paired: bool,
    pub sliders: &'static [Slider],
}

/// A row of the panel: a slider, or a pair of sliders of the left side and
/// the right side.
#[derive(Debug, Clone)]
pub struct Row {
    /// The kit's slider id of the row, or of its left slider. Empty
    /// without a kit.
    pub id: String,
    pub label: String,
    pub about: String,
    pub unit: String,
    pub low: f32,
    pub high: f32,
    /// The kit's slider of each side, the left one or the only one first.
    /// None of either without a kit.
    pub kit: [Option<usize>; 2],
    pub paired: bool,
}

/// A tab of the panel and its rows.
#[derive(Debug, Clone)]
pub struct Tab {
    /// The kit's tab key, or the group's name without a kit.
    pub key: String,
    pub name: String,
    pub about: String,
    /// Its icon, one of `icons::FACE_PARTS`.
    pub icon: String,
    pub rows: Vec<Row>,
}

/// The panel's tabs, and the kit's words and numbers when there is a kit in
/// `folder`.
pub fn panel(folder: &std::path::Path) -> (Vec<Tab>, Option<head_live::Meta>) {
    match head_live::Meta::read(folder) {
        Ok(meta) => (kit_tabs(&meta), Some(meta)),
        Err(_) => (makehuman_tabs(), None),
    }
}

/// The hair groups of the kit in `folder`, as its file holds them, with a
/// brow: the kit's own, or a new one of the Natural style that matches the
/// hair.
pub fn hair(folder: &std::path::Path) -> HairGroups {
    let mut groups = std::fs::read_to_string(folder.join(head_live::HAIR_GROUPS))
        .ok()
        .and_then(|text| HairGroups::from_json(&text))
        .unwrap_or_default();
    if !groups.groups.iter().any(|g| g.kind == GroupKind::Brow) {
        groups.groups.push(HairGroup::natural_brow());
    }
    groups
}

/// The brow ridge's sliders by their kit ids, with the names and the words
/// the designer gives them. They move the skin of the ridge under the brow,
/// not the brow's hair (`head_paint::brows`).
pub const RIDGE: [(&str, &str, &str); 3] = [
    (
        "brow.eyebrows_angle_down_up",
        "Ridge angle",
        "Tilts the brow ridge, so that its outer end sits lower or higher. It moves the skin, and the brow's hair moves with it.",
    ),
    (
        "brow.eyebrows_position_down_up",
        "Ridge height",
        "Moves the brow ridge down or up. It moves the skin, and the brow's hair moves with it.",
    ),
    (
        "brow.eyebrows_position_back_forward",
        "Ridge depth",
        "Moves the brow ridge back or forward, so that it juts out more or less over the eyes. It moves the skin, and the brow's hair moves with it.",
    ),
];

/// MakeHuman's groups as tabs, with the icons in their order.
fn makehuman_tabs() -> Vec<Tab> {
    (GROUPS.iter().zip(crate::icons::FACE_PARTS))
        .map(|(group, icon)| Tab {
            key: group.name.into(),
            name: group.name.into(),
            about: group.about.into(),
            icon: icon.into(),
            rows: (group.sliders.iter())
                .map(|slider| Row {
                    id: String::new(),
                    label: slider.label.into(),
                    about: String::new(),
                    unit: String::new(),
                    low: slider.low,
                    high: slider.high,
                    kit: [None, None],
                    paired: group.paired,
                })
                .collect(),
        })
        .collect()
}

/// The kit's tabs, each with its sliders in the kit's order, a left
/// slider and its right one on one row.
fn kit_tabs(meta: &head_live::Meta) -> Vec<Tab> {
    const LEFT: &str = " (left)";
    const RIGHT: &str = " (right)";
    (meta.tabs.iter())
        .map(|tab| {
            let mut rows: Vec<Row> = Vec::new();
            for (at, slider) in meta
                .sliders
                .iter()
                .enumerate()
                .filter(|(_, s)| s.tab == tab.key)
            {
                if let Some(base) = slider.name.strip_suffix(RIGHT)
                    && let Some(row) = rows
                        .iter_mut()
                        .find(|row| row.label == base && row.kit[1].is_none())
                {
                    row.kit[1] = Some(at);
                    row.paired = true;
                    continue;
                }
                let renamed = RIDGE.iter().find(|(id, ..)| *id == slider.id);
                rows.push(Row {
                    id: slider.id.clone(),
                    label: renamed.map_or_else(
                        || slider.name.strip_suffix(LEFT).unwrap_or(&slider.name).into(),
                        |(_, label, _)| (*label).into(),
                    ),
                    about: renamed.map_or_else(|| slider.hint.clone(), |(.., about)| (*about).into()),
                    unit: slider.unit.clone(),
                    low: slider.low,
                    high: slider.high,
                    kit: [Some(at), None],
                    paired: false,
                });
            }
            Tab {
                key: tab.key.clone(),
                name: tab.title.clone(),
                about: String::new(),
                icon: tab.icon.clone(),
                rows,
            }
        })
        .collect()
}

/// A choice of the colouring group, stepped through with its button.
pub struct Choice {
    pub label: &'static str,
    pub about: &'static str,
    pub options: &'static [&'static str],
}

/// The colouring group, the last line of the list. Its choices are
/// stand-ins for the paint and hair work.
pub const COLOURING: &str = "Skin and hair";
pub const CHOICES: [Choice; 4] = [
    Choice {
        label: "Skin tone",
        about: "The colour of the skin, from the palest to the darkest.",
        options: &["Pale", "Fair", "Light", "Olive", "Tan", "Brown", "Dark"],
    },
    Choice {
        label: "Eye colour",
        about: "The colour of the irises.",
        options: &["Brown", "Hazel", "Green", "Blue", "Grey", "Amber"],
    },
    Choice {
        label: "Hair",
        about: "The hair on the head. A helmet or a mask hides it.",
        options: &["KOTOR's", "Short", "Cropped", "Long", "Tied back", "None"],
    },
    Choice {
        label: "Hair colour",
        about: "The colour of the hair, the eyebrows and the beard.",
        options: &head_live::hair_colour::HAIR_COLOUR_NAMES,
    },
];
/// The colouring group's sliders, after its choices.
pub const SKIN_SLIDERS: [Slider; 3] = [
    Slider {
        label: "Skin smoothness",
        low: 0.0,
        high: 1.0,
    },
    Slider {
        label: "Skin detail",
        low: 0.0,
        high: 1.0,
    },
    Slider {
        label: "Wrinkles",
        low: 0.0,
        high: 1.0,
    },
];
/// The ids a head record stores the colouring group's choices and sliders
/// by (`head_live::record`), in the order of `CHOICES` and `SKIN_SLIDERS`.
pub const CHOICE_IDS: [&str; 4] = [
    "look.skin_tone",
    "look.eye_colour",
    "look.hair",
    head_live::hair_colour::LOOK_ID,
];
pub const SKIN_IDS: [&str; 3] = ["look.skin_smoothness", "look.skin_detail", "look.wrinkles"];
pub const SKIN_ABOUT: [&str; 3] = [
    "How smooth the skin looks. KOTOR's heads are smooth.",
    "How much grain and how many pores the skin shows.",
    "The lines of age on the face. The features stay as they are.",
];

/// How far Random moves a slider from the KOTOR head's value, as a share
/// of its range.
pub const RANDOM_REACH: f32 = 0.35;

/// The head's values: per tab, per row, a left and a right value (the
/// same twice for a row of one slider).
#[derive(Debug, Clone, PartialEq)]
pub struct Values {
    pub sliders: Vec<Vec<[f32; 2]>>,
    pub skin: [f32; 3],
    pub choices: [usize; 4],
    /// The head's hair groups, with its brow.
    pub hair: HairGroups,
    /// The portrait's choice the 3D view shows.
    pub portrait: Portrait,
    /// The portrait's choice when its picture was last taken, and the
    /// picture's number. The head record keeps this one.
    pub taken: Option<(Portrait, u32)>,
}

/// A choice of the portrait (`head_live::portrait`): the expression and
/// the pose by their places in `EXPRESSIONS` and `POSES`, and the head's
/// turn in degrees, positive to the character's left.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Portrait {
    pub expression: usize,
    pub pose: usize,
    pub turn: f32,
    /// The background the player chose. None keeps the KOTOR portrait's the design starts from.
    pub background: Option<head_live::portrait::Background>,
}

/// How far the portrait's head turns at most, each way (degrees).
pub const PORTRAIT_TURN: f32 = 30.0;

impl Values {
    /// The colouring group's choices and sliders by their ids, for a head
    /// record.
    pub fn look(&self) -> Vec<(&'static str, f64)> {
        let choices = (CHOICE_IDS.iter()).zip(self.choices.map(|choice| choice as f64));
        let skin = (SKIN_IDS.iter()).zip(self.skin.map(f64::from));
        let mut look: Vec<(&'static str, f64)> = choices.chain(skin).map(|(id, value)| (*id, value)).collect();
        if let Some((taken, _)) = self.taken {
            use head_live::portrait::{EXPRESSION, POSE, TURN};
            look.extend([
                (EXPRESSION, taken.expression as f64),
                (POSE, taken.pose as f64),
                (TURN, f64::from(taken.turn)),
            ]);
            look.extend(taken.background.iter().flat_map(head_live::portrait::Background::settings));
        }
        look
    }

    /// The values of `tabs` from the kit's `start`, or 0 without a kit.
    pub fn of(tabs: &[Tab], start: Option<&[f32]>) -> Values {
        let at = |kit: Option<usize>| kit.and_then(|k| start?.get(k).copied());
        Values {
            sliders: (tabs.iter())
                .map(|tab| {
                    (tab.rows.iter())
                        .map(|row| {
                            let left = at(row.kit[0]).unwrap_or(0.0);
                            [left, at(row.kit[1]).unwrap_or(left)]
                        })
                        .collect()
                })
                .collect(),
            skin: [0.5, 0.5, 0.0],
            choices: [2, 0, 0, 1],
            hair: HairGroups::default(),
            portrait: Portrait::default(),
            taken: None,
        }
    }

    /// The kit's values, `count` of them, from the rows of `tabs`.
    pub fn kit(&self, tabs: &[Tab], count: usize) -> Vec<f32> {
        let mut out = vec![0.0; count];
        for (tab, pairs) in tabs.iter().zip(&self.sliders) {
            for (row, pair) in tab.rows.iter().zip(pairs) {
                for (side, kit) in row.kit.iter().enumerate() {
                    if let Some(slot) = kit.and_then(|k| out.get_mut(k)) {
                        *slot = pair[side];
                    }
                }
            }
        }
        out
    }
}

pub fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

const fn s(label: &'static str, low: f32, high: f32) -> Slider {
    Slider { label, low, high }
}

pub const GROUPS: [Group; 10] = [
    Group {
        name: "Head",
        about: "The skull's size and its overall shape.",
        paired: false,
        sliders: &[
            s("Height", -1.00, 1.00),
            s("Back depth", -1.00, 1.00),
            s("Depth", -1.00, 1.00),
            s("Width", -1.00, 1.00),
            s("Fat", -1.00, 1.00),
            s("Inverted triangle", 0.00, 1.00),
            s("Diamond", -0.93, 1.00),
            s("Oval", 0.00, 1.00),
            s("Rectangle", -0.66, 1.00),
            s("Round", 0.00, 1.00),
            s("Age", -1.00, 1.00),
            s("Triangle", -0.68, 1.00),
            s("Square", -0.88, 1.00),
            s("Angle (in / out)", -1.00, 1.00),
            s("Position (back / forward)", -1.00, 1.00),
            s("Position (down / up)", -1.00, 1.00),
            s("Position (in / out)", -1.00, 1.00),
        ],
    },
    Group {
        name: "Forehead",
        about: "The forehead's height, slope and temples.",
        paired: false,
        sliders: &[
            s("Height", -1.00, 1.00),
            s("Temple", -1.00, 1.00),
            s("Nubian", -1.00, 1.00),
            s("Position (back / forward)", -1.00, 1.00),
        ],
    },
    Group {
        name: "Eyebrows",
        about: "The brow ridge's height, angle and depth.",
        paired: false,
        sliders: &[
            s("Angle (down / up)", -1.00, 1.00),
            s("Position (down / up)", -1.00, 1.00),
            s("Position (back / forward)", -1.00, 1.00),
        ],
    },
    Group {
        name: "Eyes",
        about: "The eye opening, the lids and the bags under the eyes.",
        paired: true,
        sliders: &[
            s("Inner height", -1.00, 1.00),
            s("Size", -1.00, 1.00),
            s("Outer height", -1.00, 1.00),
            s("Middle height", -1.00, 1.00),
            s("Bags height", -1.00, 1.00),
            s("Inner corner (down / up)", -1.00, 1.00),
            s("Inner push (in / out)", -1.00, 1.00),
            s("Eye fold (down / up)", -1.00, 1.00),
            s("Bags", -1.00, 1.00),
            s("Outer push (in / out)", -1.00, 1.00),
            s("Epicanthus (in / out)", -1.00, 1.00),
            s("Eye fold angle (down / up)", -1.00, 1.00),
            s("Bags (in / out)", -1.00, 1.00),
            s("Outer corner (down / up)", -1.00, 1.00),
            s("Eye fold (concave / convex)", -1.00, 1.00),
            s("Position (down / up)", -1.00, 1.00),
            s("Position (in / out)", -1.00, 1.00),
        ],
    },
    Group {
        name: "Nose",
        about: "The nose's bridge, tip and nostrils.",
        paired: false,
        sliders: &[
            s("Depth", -1.00, 1.00),
            s("Height", -1.00, 1.00),
            s("Tip width", -1.00, 1.00),
            s("Width", -1.00, 1.00),
            s("Bridge width", -1.00, 1.00),
            s("Nostrils width", -1.00, 1.00),
            s("Middle width", -1.00, 1.00),
            s("Lower width", -1.00, 1.00),
            s("Nostrils angle (down / up)", -1.00, 1.00),
            s("Flaring", -1.00, 1.00),
            s("Curve (concave / convex)", -1.00, 1.00),
            s("Hump", -1.00, 1.00),
            s("Greek", -1.00, 1.00),
            s("Tip (down / up)", -1.00, 1.00),
            s("Septum angle", -1.00, 1.00),
            s("Base (down / up)", -1.00, 1.00),
            s("Compression", -1.00, 1.00),
            s("Volume", -1.00, 1.00),
            s("Position (back / forward)", -1.00, 1.00),
            s("Position (down / up)", -1.00, 1.00),
            s("Position (in / out)", -1.00, 1.00),
        ],
    },
    Group {
        name: "Mouth",
        about: "The lips, the mouth's corners and the lines beside the mouth.",
        paired: false,
        sliders: &[
            s("Lower lip height", -1.00, 1.00),
            s("Width", -1.00, 1.00),
            s("Depth", -1.00, 1.00),
            s("Lower lip width", -1.00, 1.00),
            s("Upper lip width", -1.00, 1.00),
            s("Height", -1.00, 1.00),
            s("Upper lip height", -1.00, 1.00),
            s("Cupid's bow width", -1.00, 1.00),
            s("Cupid's bow", -1.00, 1.00),
            s("Laugh lines (in / out)", -1.00, 1.00),
            s("Lower lip volume", -1.00, 1.00),
            s("Corners (down / up)", -1.00, 1.00),
            s("Upper lip extent (down / up)", -1.00, 1.00),
            s("Dimples (in / out)", -1.00, 1.00),
            s("Upper lip volume", -1.00, 1.00),
            s("Lower lip extent (down / up)", -1.00, 1.00),
            s("Upper lip middle (down / up)", -1.00, 1.00),
            s("Lower lip middle (down / up)", -1.00, 1.00),
            s("Philtrum volume", -1.00, 1.00),
            s("Position (back / forward)", -1.00, 1.00),
            s("Position (down / up)", -1.00, 1.00),
            s("Position (in / out)", -1.00, 1.00),
        ],
    },
    Group {
        name: "Cheeks",
        about: "The cheekbones and the cheeks' fullness.",
        paired: true,
        sliders: &[
            s("Volume", -1.00, 1.00),
            s("Inner", -1.00, 1.00),
            s("Bones", -1.00, 1.00),
            s("Position (down / up)", -1.00, 1.00),
        ],
    },
    Group {
        name: "Ears",
        about: "The ears' size, shape and position.",
        paired: true,
        sliders: &[
            s("Height", -1.00, 1.00),
            s("Size", -1.00, 1.00),
            s("Depth", -1.00, 1.00),
            s("Lobe", -1.00, 1.00),
            s("Shape (square / round)", -1.00, 1.00),
            s("Flap", -1.00, 1.00),
            s("Shape (pointed / triangle)", -1.00, 1.00),
            s("Wing", -1.00, 1.00),
            s("Position (back / forward)", -1.00, 1.00),
            s("Rotation (back / forward)", -1.00, 1.00),
            s("Position (down / up)", -1.00, 1.00),
        ],
    },
    Group {
        name: "Chin",
        about: "The chin and the line of the jaw.",
        paired: false,
        sliders: &[
            s("Height", -1.00, 1.00),
            s("Width", -1.00, 1.00),
            s("Jaw drop", -1.00, 1.00),
            s("Prominent", -1.00, 1.00),
            s("Bones", -1.00, 1.00),
            s("Cleft", -1.00, 1.00),
            s("Triangle", 0.00, 1.00),
            s("Prognathism", -1.00, 1.00),
        ],
    },
    Group {
        name: "Neck",
        about: "The neck's length and thickness.",
        paired: false,
        sliders: &[
            s("Thickness", -1.00, 1.00),
            s("Length", -1.00, 1.00),
            s("Depth", -1.00, 1.00),
            s("Back depth", -1.00, 1.00),
            s("Width", -1.00, 1.00),
            s("Height", -1.00, 1.00),
            s("Double", -1.00, 1.00),
            s("Position (back / forward)", -1.00, 1.00),
            s("Position (in / out)", -1.00, 1.00),
            s("Position (down / up)", -1.00, 1.00),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn look_ids_are_unique() {
        let mut ids = std::collections::BTreeSet::new();
        for id in CHOICE_IDS.iter().chain(&SKIN_IDS) {
            assert!(id.starts_with("look."), "{id} has no look. prefix");
            assert!(ids.insert(id), "two designer settings have the id {id}");
        }
        assert_eq!((CHOICE_IDS.len(), SKIN_IDS.len()), (CHOICES.len(), SKIN_SLIDERS.len()));
    }
}
