//! The sliders and choices of the character designer
//! (`screens::designer_modern`), and the values a design gives them.
//! MakeHuman's face and head sliders are listed as kjk's head viewer has
//! them, in ten groups, with a last group for the skin, eye and hair
//! colours.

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
        options: &[
            "Black",
            "Dark brown",
            "Brown",
            "Auburn",
            "Blond",
            "Grey",
            "White",
        ],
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
pub const SKIN_ABOUT: [&str; 3] = [
    "How smooth the skin looks. KOTOR's heads are smooth.",
    "How much grain and how many pores the skin shows.",
    "The lines of age on the face. The features stay as they are.",
];

/// How far Random moves a slider from the KOTOR head's value, as a share
/// of its range.
pub const RANDOM_REACH: f32 = 0.35;

/// The head's values: per group, per slider, a left and a right value
/// (the same twice for an unpaired group).
#[derive(Debug, Clone, PartialEq)]
pub struct Values {
    pub sliders: Vec<Vec<[f32; 2]>>,
    pub skin: [f32; 3],
    pub choices: [usize; 4],
}

impl Values {
    pub fn neutral() -> Values {
        Values {
            sliders: GROUPS
                .iter()
                .map(|group| vec![[0.0; 2]; group.sliders.len()])
                .collect(),
            skin: [0.5, 0.5, 0.0],
            choices: [2, 0, 0, 1],
        }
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
