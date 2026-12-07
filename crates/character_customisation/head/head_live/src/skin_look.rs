//! The look of the painted skin that the designer sets: which painted face the skin is, whose lips it wears, its skin tone, undertone and
//! colour, how much of its blush and eye shadow shows, and its age. The painter (`paint::Painter::set_skin_look`) paints it.

use crate::Meta;

/// The painted face of each fitted starting head, as the face's id in `face_<id>_<tone>.png`, and how much of its painted blush and eye shadow
/// shows. Faces repeat among the men, who are more than the six faces, but with another skin tone each time. The light women's faces
/// keep less than half their blush, which was too pink on pfha02, pfha05 and pfhc02.
pub const PAINTED_FACES: [(&str, &str, f32); 14] = [
    ("pfha02", "f2", 0.4),
    ("pfha05", "f5", 0.4),
    ("pfha06", "f6", 0.6),
    ("pfhb04", "f3", 0.8),
    ("pfhc02", "f1", 0.35),
    ("pmba01", "m2", 1.0),
    ("pmha01", "m5", 1.0),
    ("pmha02", "m3", 1.0),
    ("pmha04", "m4", 1.0),
    ("pmha05", "m6", 1.0),
    ("pmha06", "m1", 1.0),
    ("pmhc01", "m1", 1.0),
    ("pmhc03", "m3", 1.0),
    ("pmhc04", "m6", 1.0),
];

/// Every painted face, in the order the designer lists them, with the name it shows for each.
pub const FACES: [(&str, &str); 12] = [
    ("f1", "Woman 1"),
    ("f2", "Woman 2"),
    ("f3", "Woman 3"),
    ("f4", "Woman 4"),
    ("f5", "Woman 5"),
    ("f6", "Woman 6"),
    ("m1", "Man 1"),
    ("m2", "Man 2"),
    ("m3", "Man 3"),
    ("m4", "Man 4"),
    ("m5", "Man 5"),
    ("m6", "Man 6"),
];

/// The hue a skin colour starts at in the designer, in degrees round OKLab's colour plane: a Chiss's blue.
pub const START_HUE: f32 = 255.0;

/// The painted skin's look.
#[derive(Debug, Clone, PartialEq)]
pub struct SkinLook {
    /// The painted face the skin is, its id among `FACES`.
    pub face: String,
    /// The painted face whose lips the skin wears, or None for the face's own.
    pub lips: Option<String>,
    /// The skin tone, from 0 (the face's light picture) to 1 (its dark one).
    pub tone: f32,
    /// From -1 (cool and rosy) to 1 (warm and golden).
    pub undertone: f32,
    /// The hue of the skin's colour, in degrees round OKLab's colour plane (`head_paint::skin::OklabSkin::with_colour`).
    pub hue: f32,
    /// How far the skin turns toward that hue, from 0 (its own colour) to 1.
    pub colour: f32,
    /// How much of the face's painted blush shows, from 0 to 1.
    pub flush: f32,
    /// How much of the face's painted eye shadow shows, from 0 to 1.
    pub eye_shadow: f32,
    /// From 0 (young) through 0.5 (45 years) to 1 (70 years).
    pub age: f32,
}

impl SkinLook {
    /// The look the head data `meta` starts with: the painted face of the KOTOR head it starts from, with that face's blush, and its
    /// paint's skin tone and undertone.
    pub fn of_meta(meta: &Meta) -> SkinLook {
        let male = meta.head.starts_with("pm")
            || meta.head.starts_with("p_carth")
            || meta.head.starts_with("p_cand");
        let listed = PAINTED_FACES.iter().find(|(name, _, _)| *name == meta.head);
        let face = listed
            .map_or(if male { "m1" } else { "f1" }, |(_, face, _)| face)
            .to_string();
        let flush = listed.map_or(if male { 1.0 } else { 0.6 }, |(_, _, flush)| *flush);
        let paint = |id: &str| {
            meta.paint
                .iter()
                .find(|(own, _)| own == id)
                .map(|(_, v)| *v as f32)
        };
        SkinLook {
            face,
            lips: None,
            tone: paint("melanin").map_or(0.0, tone_of_melanin),
            undertone: paint("undertone_degrees")
                .map_or(0.0, |degrees| (degrees / 15.0).clamp(-1.0, 1.0)),
            hue: START_HUE,
            colour: 0.0,
            flush,
            eye_shadow: flush,
            age: 0.0,
        }
    }
}

/// The skin tone of the paint's melanin, as the painted skin reads it.
pub fn tone_of_melanin(melanin: f32) -> f32 {
    ((melanin - 0.02) / 0.30).clamp(0.0, 1.0)
}
