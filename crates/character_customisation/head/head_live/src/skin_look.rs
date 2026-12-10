//! The look of the painted skin that the designer sets: which painted face the skin is, whose lips it wears, its skin tone, undertone and
//! colour, how much of its blush and eye shadow shows, and its age. The painter (`paint::Painter::set_skin_look`) paints it.

use crate::Meta;
use crate::record::Record;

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

/// The kinds of teeth, in the order the designer lists them: the kind's name in its picture file `teeth_<kind>.png` (none for the
/// default `teeth.png`), and the name the designer shows.
pub const TEETH: [(&str, &str); 5] = [("", "Natural"), ("white", "White"), ("stained", "Stained"), ("worn", "Worn"), ("darkside", "Dark Side")];

/// The name of the picture file of the kind of teeth at `kind` in `TEETH`.
pub fn teeth_picture(kind: usize) -> String {
    match TEETH.get(kind).map(|(file, _)| *file) {
        Some(file) if !file.is_empty() => format!("teeth_{file}.png"),
        _ => "teeth.png".into(),
    }
}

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
    /// The kind of teeth, a place in `TEETH`.
    pub teeth: usize,
    /// How strongly each mark of `MARKS` shows, from 0 to 1.
    pub marks: [f32; 5],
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
            teeth: 0,
            marks: [0.0; 5],
        }
    }
}

/// The ids a head record stores the look by (`crate::record`): the complexion, a place in `FACES`, and the lips, 0 for the complexion's
/// own or one more than a place in `FACES`.
pub const COMPLEXION_ID: &str = "look.complexion";
pub const LIPS_ID: &str = "look.lips";
/// The id a head record stores the kind of teeth by, a place in `TEETH`.
pub const TEETH_ID: &str = "look.teeth";
/// The ids of the look's sliders, in the order of `SkinLook::sliders`.
pub const SLIDER_IDS: [&str; 12] = [
    "look.skin_tone",
    "look.undertone",
    "look.skin_hue",
    "look.skin_colour",
    "look.flush",
    "look.eye_shadow",
    "look.age",
    "look.freckles",
    "look.moles",
    "look.pockmarks",
    "look.sunspots",
    "look.broken_veins",
];

/// The marks on the skin that the designer sets, each its id and the name the designer shows. A mark's id names its mark layer
/// `mark_<id>.png`, but the freckles go from the light layer through `mark_freckles.png` to the heavy one (`SkinLook::mark_layers`).
pub const MARKS: [(&str, &str); 5] =
    [("freckles", "Freckles"), ("moles", "Moles"), ("pockmarks", "Pockmarks"), ("sunspots", "Sunspots"), ("broken_veins", "Broken veins")];

impl SkinLook {
    /// The look's sliders: the skin tone, the undertone, the hue, the colour, the flush, the eye shadow, the age and the marks.
    pub fn sliders(&self) -> [f32; 12] {
        let [freckles, moles, pockmarks, sunspots, veins] = self.marks;
        [self.tone, self.undertone, self.hue, self.colour, self.flush, self.eye_shadow, self.age, freckles, moles, pockmarks, sunspots, veins]
    }

    /// The look's sliders set to `sliders`, in the order of `sliders`.
    pub fn set_sliders(&mut self, sliders: [f32; 12]) {
        let [tone, undertone, hue, colour, flush, eye_shadow, age, freckles, moles, pockmarks, sunspots, veins] = sliders;
        [self.tone, self.undertone, self.hue, self.colour, self.flush, self.eye_shadow, self.age] = [tone, undertone, hue, colour, flush, eye_shadow, age];
        self.marks = [freckles, moles, pockmarks, sunspots, veins];
    }

    /// The mark layers the look wears, each its id and strength. The freckles take the light layer up to a third of their slider, then
    /// pass to `mark_freckles.png` by two thirds, then to the heavy layer at the top.
    pub fn mark_layers(&self) -> Vec<(String, f32)> {
        let mut out = Vec::new();
        let f = self.marks[0].clamp(0.0, 1.0);
        let (light, middle, heavy) = if f <= 1.0 / 3.0 {
            (3.0 * f, 0.0, 0.0)
        } else if f <= 2.0 / 3.0 {
            (2.0 - 3.0 * f, 3.0 * f - 1.0, 0.0)
        } else {
            (0.0, 3.0 - 3.0 * f, 3.0 * f - 2.0)
        };
        out.extend([("freckles_light", light), ("freckles", middle), ("freckles_heavy", heavy)].map(|(id, v)| (id.to_string(), v)));
        out.extend(MARKS.iter().zip(self.marks).skip(1).map(|((id, _), v)| (id.to_string(), v)));
        out.retain(|(_, v)| *v > 0.0);
        out
    }

    /// The look `record` keeps, over the look of the head data `meta` for what it does not keep. A record made before the designer had
    /// a complexion keeps no look: its `look.skin_tone` was a choice of the stand-in row, not a skin tone.
    pub fn of_record(record: &Record, meta: &Meta) -> SkinLook {
        let mut look = SkinLook::of_meta(meta);
        let Some(&complexion) = record.settings.get(COMPLEXION_ID) else { return look };
        let face = |at: f64| FACES.get(at as usize).filter(|_| at >= 0.0).map(|(face, _)| face.to_string());
        look.face = face(complexion).unwrap_or(look.face);
        look.lips = record.settings.get(LIPS_ID).and_then(|&lips| face(lips - 1.0));
        look.teeth = record.settings.get(TEETH_ID).filter(|&&kind| kind >= 0.0 && (kind as usize) < TEETH.len()).map_or(0, |&kind| kind as usize);
        let mut sliders = look.sliders();
        for (value, id) in sliders.iter_mut().zip(SLIDER_IDS) {
            if let Some(&kept) = record.settings.get(id) {
                *value = kept as f32;
            }
        }
        look.set_sliders(sliders);
        look
    }
}

/// The skin tone of the paint's melanin, as the painted skin reads it.
pub fn tone_of_melanin(melanin: f32) -> f32 {
    ((melanin - 0.02) / 0.30).clamp(0.0, 1.0)
}
