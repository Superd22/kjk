//! The colours under the skin (paint plan of 2026-11-30, step 1, `docs/research/2026-11-30-skin-look-in-kjk-plan.md`): soft zones of
//! red, yellow and blue placed from the head's landmarks, painted over the base tone in the artists' order of red, then yellow, then blue
//! and purple. Only the GPU painter paints them (`head_paint_gpu`, `shaders/skin.wgsl`).
//!
//! Skin painters lay these colours under the skin's own colour (the 3D Artist's Handbook and the 001AGT tutorial, read in
//! `2026-11-28-procedural-skin-that-reads-as-skin.md`). Blood shows red where it flows near the surface: the cheeks, the nose, the ears,
//! the chin and the upper lip. Bone close under the skin shows yellow: the forehead, the bridge of the nose and the chin. Veins under thin
//! skin show blue and purple under the eyes and at their inner corners, and a man's shaved beard shows blue-grey over the jaw.
//!
//! Each zone multiplies the skin's linear colour by a fixed tint, as a power of two per channel, scaled by its slider and by how far the
//! point lies inside the zone. The same slider value therefore changes a light skin and a dark skin by the same ratio. Each zone follows
//! the head's landmarks, so the shape sliders carry it along.

use crate::lips::Slider;

/// The zones' sliders, in the order of `ColourZones::values`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColourZones {
    pub cheeks_red: f64,
    pub nose_red: f64,
    pub ears_red: f64,
    pub mouth_chin_red: f64,
    pub bone_yellow: f64,
    pub eyes_blue: f64,
    pub jaw_blue: f64,
    pub size: f64,
    /// The strength of the painted light and shade (`crate::light_shade`), which sits with the colours because it is painted with them.
    pub light_shade: f64,
    /// How strongly the painted light and shade changes the skin's colour as well as its lightness. 1 is KOTOR's measured colour ramp.
    pub shade_colour: f64,
    /// How bright the thin highlights on small ridges of the skin are.
    pub ridge_light: f64,
}

/// What each colour zone does to the skin's linear red, green and blue at a slider of 1 in its middle, as powers of two.
/// - Red takes away green and blue and adds a little red: 0.93 times the green and blue and 1.04 times the red.
/// - Yellow takes away blue: 0.89 times the blue, and 1.02 times the red.
/// - Blue and purple darken the red and the green more than the blue: 0.93 times the red, 0.90 times the green, 0.99 times the blue.
/// - Blue-grey darkens the red most: 0.93 times the red, 0.96 times the green, and the blue kept.
pub const RED: [f64; 3] = [0.06, -0.10, -0.10];
pub const YELLOW: [f64; 3] = [0.03, 0.0, -0.17];
pub const BLUE: [f64; 3] = [-0.10, -0.15, -0.02];
pub const BLUE_GREY: [f64; 3] = [-0.10, -0.06, 0.0];

/// The sliders, with the part of the base tone group each one sits in.
pub const SLIDERS: [Slider; 11] = [
    Slider { id: "skin_under_cheeks_red", label: "Red cheeks", min: 0.0, max: 3.0, default: 0.0, step: 0.01, unit: "", help: "Red from the blood under the skin of the cheeks and the wings of the nose. At 1 the middle of each cheek keeps 0.93 times its green and blue light and gains 4% red." },
    Slider { id: "skin_under_nose_red", label: "Red nose", min: 0.0, max: 3.0, default: 0.0, step: 0.01, unit: "", help: "Red along the nose, most at its tip. At 1 the tip of the nose is as red as the middle of a cheek at 1." },
    Slider { id: "skin_under_ears_red", label: "Red ears", min: 0.0, max: 3.0, default: 0.0, step: 0.01, unit: "", help: "Red in the ears, which are thin and show the blood under them. At 1 the middle of each ear is as red as the middle of a cheek at 1." },
    Slider { id: "skin_under_mouth_chin_red", label: "Red chin and upper lip", min: 0.0, max: 3.0, default: 0.0, step: 0.01, unit: "", help: "Red on the front of the chin and on the skin between the nose and the upper lip. At 1 they are as red as the middle of a cheek at 1." },
    Slider { id: "skin_under_bone_yellow", label: "Yellow over bone", min: 0.0, max: 3.0, default: 0.0, step: 0.01, unit: "", help: "Yellow where bone lies close under the skin: the forehead, the bridge of the nose, and less on the chin. At 1 the middle of the forehead keeps 0.89 times its blue light and gains 2% red." },
    Slider { id: "skin_under_eyes_blue", label: "Blue under the eyes", min: 0.0, max: 3.0, default: 0.0, step: 0.01, unit: "", help: "Blue and purple from the veins under the thin skin below the eyes and at their inner corners. At 1 that skin keeps 0.93 times its red light, 0.90 times its green and 0.99 times its blue, so it is darker and cooler." },
    Slider { id: "skin_under_jaw_blue", label: "Blue-grey jaw", min: 0.0, max: 3.0, default: 0.0, step: 0.01, unit: "", help: "The blue-grey of a shaved beard under the skin, over the upper lip, the chin and the jaw. At 1 that skin keeps 0.93 times its red light and 0.96 times its green." },
    Slider { id: "skin_under_size", label: "Colour zone size", min: 0.5, max: 2.0, default: 1.0, step: 0.01, unit: "", help: "Multiplies the size of every colour zone under the skin. A larger size spreads each colour over more of the face with a softer border." },
    Slider { id: "skin_light_shade", label: "Painted light and shade", min: 0.0, max: 2.0, default: 0.0, step: 0.01, unit: "", help: "Paints light and shade into the skin the way KOTOR's artists did: lighter on the nose's ridge, the cheekbones and the skin under the eyes, darker under the brows, along the jaw and at the sides of the face. Light skin and dark skin follow different patterns, as KOTOR's do: dark skin is darker at the sides of the face and lighter down the nose's ridge and the middle of the forehead. At 1 the skin's lightness varies over the face as much as on KOTOR's player heads of the same skin. It follows the head's shape." },
    Slider { id: "skin_shade_colour", label: "Colour of the light and shade", min: 0.0, max: 2.0, default: 0.0, step: 0.01, unit: "", help: "How the painted light and shade changes the skin's colour. At 1 it follows KOTOR's player heads: on light skin each step of shade is redder and each step of light paler, and on dark skin the shade is duller. At 0 the shade only changes the lightness." },
    Slider { id: "skin_ridge_light", label: "Ridge highlights", min: 0.0, max: 2.0, default: 0.0, step: 0.01, unit: "", help: "Thin bright highlights where the skin curves outward over a few millimetres, such as the nose's ridge, the brow ridge and the cheekbones. At 1 the skin is 6 L* lighter for each millimetre a ridge stands out of the skin round it." },
];

/// The part of the base tone group each slider sits in.
pub fn part(k: usize) -> &'static str {
    if k >= 8 { "Painted light and shade" } else { "Colours under the skin" }
}

impl ColourZones {
    /// Every zone off.
    pub const NONE: ColourZones = ColourZones { cheeks_red: 0.0, nose_red: 0.0, ears_red: 0.0, mouth_chin_red: 0.0, bone_yellow: 0.0, eyes_blue: 0.0, jaw_blue: 0.0, size: 1.0, light_shade: 0.0, shade_colour: 0.0, ridge_light: 0.0 };

    /// The zones kjk's from-scratch paint starts from. They were chosen by eye on 2026-11-30, then raised by about 40% after two judges
    /// found them too weak on five heads in kjk. Then the red nose, the blue under the eyes and a man's blue-grey jaw were set so that
    /// their contrasts in a* and b* to the cheek match the median of KOTOR's player heads (`shade_measure`). A man also takes
    /// `JAW_BLUE_MAN` of the blue-grey jaw. The painted light and shade starts at 1, because since 2026-12-05 its gains are scaled so
    /// that at 1 its spread of L* over the face is KOTOR's (`head_paint::light_shade::GAINS_LIGHT_SKIN`).
    pub const START: ColourZones = ColourZones { cheeks_red: 1.4, nose_red: 1.5, ears_red: 1.6, mouth_chin_red: 0.85, bone_yellow: 1.4, eyes_blue: 0.5, jaw_blue: 0.0, size: 1.0, light_shade: 1.0, shade_colour: 1.0, ridge_light: 0.5 };

    /// The blue-grey jaw a man's head starts with. At 1.2 a man's jaw was 1.8 b* bluer than his cheek, as KOTOR's men are, but two judges
    /// saw the lower face of both men turn grey. At 0.5 it is about 1 b* bluer.
    pub const JAW_BLUE_MAN: f64 = 0.5;

    pub fn values(&self) -> [f64; 11] {
        [self.cheeks_red, self.nose_red, self.ears_red, self.mouth_chin_red, self.bone_yellow, self.eyes_blue, self.jaw_blue, self.size, self.light_shade, self.shade_colour, self.ridge_light]
    }

    pub fn field(&mut self, k: usize) -> &mut f64 {
        match k {
            0 => &mut self.cheeks_red,
            1 => &mut self.nose_red,
            2 => &mut self.ears_red,
            3 => &mut self.mouth_chin_red,
            4 => &mut self.bone_yellow,
            5 => &mut self.eyes_blue,
            6 => &mut self.jaw_blue,
            7 => &mut self.size,
            8 => &mut self.light_shade,
            9 => &mut self.shade_colour,
            _ => &mut self.ridge_light,
        }
    }

    /// Whether every zone and the painted light and shade are off.
    pub fn is_none(&self) -> bool {
        self.values()[..7].iter().all(|&v| v == 0.0) && self.light_shade == 0.0
    }
}

impl Default for ColourZones {
    fn default() -> Self {
        ColourZones::NONE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_slider_reaches_its_own_field() {
        let mut z = ColourZones::NONE;
        for k in 0..SLIDERS.len() {
            *z.field(k) = 100.0 + k as f64;
        }
        for (k, v) in z.values().iter().enumerate() {
            assert_eq!(*v, 100.0 + k as f64);
        }
        for (k, s) in SLIDERS.iter().enumerate() {
            assert_eq!(ColourZones::NONE.values()[k], s.default, "{}", s.id);
            assert!(s.id.starts_with("skin_"), "{}", s.id);
        }
        assert!(ColourZones::NONE.is_none() && !ColourZones::START.is_none());
    }
}
