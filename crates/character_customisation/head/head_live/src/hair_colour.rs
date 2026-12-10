//! The hair colours a player picks in the character designer, and the brows that go with each.
//!
//! The designer's hair colour choice is one of `HAIR_COLOURS`. A brow that matches the hair takes that colour's `brow`, a shade darker
//! than the hair, and at least its share of grey hairs. A brow that does not match the hair can take any of the same colours as a
//! swatch.

/// The id of the designer's hair colour among a head record's settings (`crate::record::Record`).
pub const LOOK_ID: &str = "look.hair_colour";

/// One hair colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HairColour {
    pub name: &'static str,
    /// The colour the designer's swatch shows, in sRGB from 0 to 1.
    pub swatch: [f32; 3],
    /// The colour of the brow's hairs that are not grey, as L*, hue in degrees and chroma.
    pub brow: [f64; 3],
    /// The share of the brow's hairs that are grey or white.
    pub grey: f64,
}

pub const HAIR_COLOURS: [HairColour; 7] = [
    HairColour { name: "Black", swatch: [0.08, 0.07, 0.07], brow: [5.0, 20.0, 1.0], grey: 0.0 },
    HairColour { name: "Dark brown", swatch: [0.23, 0.15, 0.10], brow: [14.0, 58.0, 12.0], grey: 0.0 },
    HairColour { name: "Brown", swatch: [0.40, 0.27, 0.16], brow: [25.0, 64.0, 20.0], grey: 0.0 },
    HairColour { name: "Auburn", swatch: [0.52, 0.24, 0.13], brow: [22.0, 45.0, 22.0], grey: 0.0 },
    HairColour { name: "Blond", swatch: [0.85, 0.72, 0.45], brow: [48.0, 70.0, 18.0], grey: 0.0 },
    HairColour { name: "Grey", swatch: [0.62, 0.62, 0.62], brow: [22.0, 60.0, 8.0], grey: 0.6 },
    HairColour { name: "White", swatch: [0.92, 0.92, 0.90], brow: [55.0, 80.0, 4.0], grey: 0.95 },
];

/// The names of `HAIR_COLOURS`, in their order.
pub const HAIR_COLOUR_NAMES: [&str; 7] = {
    let mut names = [""; 7];
    let mut k = 0;
    while k < 7 {
        names[k] = HAIR_COLOURS[k].name;
        k += 1;
    }
    names
};

/// A colour given as L*, hue in degrees and chroma, in sRGB from 0 to 1, for a swatch.
pub fn lch_to_srgb(lch: [f64; 3]) -> [f32; 3] {
    let [l, h, c] = lch;
    let (a, b) = (c * h.to_radians().cos(), c * h.to_radians().sin());
    let fy = (l + 16.0) / 116.0;
    let (fx, fz) = (fy + a / 500.0, fy - b / 200.0);
    let back = |f: f64| if f.powi(3) > 0.008856 { f.powi(3) } else { (f - 16.0 / 116.0) / 7.787 };
    let (x, y, z) = (0.95047 * back(fx), back(fy), 1.08883 * back(fz));
    let linear = [3.2406 * x - 1.5372 * y - 0.4986 * z, -0.9689 * x + 1.8758 * y + 0.0415 * z, 0.0557 * x - 0.2040 * y + 1.0570 * z];
    linear.map(|v| {
        let v = v.clamp(0.0, 1.0);
        (if v <= 0.0031308 { 12.92 * v } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }) as f32
    })
}

/// The lash's colours at its root and at its tip, in sRGB from 0 to 255, for the hair colour `colour` (a place in `HAIR_COLOURS`) and the
/// lash's mascara from 0 to 1. Lashes look darker than the brow, as they are packed closer and seen against the eye's shadow: the root
/// takes the brow's colour at three quarters of its lightness, and the tip is a little lighter and greyer. Grey and white hair turn the
/// lash grey by their share of grey hairs. Mascara brings both toward near black.
pub fn lash_colours(colour: usize, mascara: f64) -> ([u8; 3], [u8; 3]) {
    let c = HAIR_COLOURS[colour.min(HAIR_COLOURS.len() - 1)];
    let lerp = |a: [f64; 3], b: [f64; 3], t: f64| [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
    let root = lerp([c.brow[0] * 0.75, c.brow[1], c.brow[2]], [50.0, c.brow[1], 0.0], 0.7 * c.grey);
    let tip = [root[0] + 8.0, root[1], root[2] * 0.8];
    // near black in the lash's own hue, so that the hue never turns on the way
    let black = |lch: [f64; 3]| [7.0, lch[1], 1.0];
    let srgb = |lch: [f64; 3]| lch_to_srgb(lch).map(|v| (v * 255.0).round() as u8);
    (srgb(lerp(root, black(root), mascara)), srgb(lerp(tip, black(tip), 0.8 * mascara)))
}

/// The hair colour a name gives, ignoring case, or the one at a number in `HAIR_COLOURS`.
pub fn named(text: &str) -> Option<usize> {
    let text = text.trim();
    text.parse().ok().filter(|&k: &usize| k < HAIR_COLOURS.len()).or_else(|| HAIR_COLOURS.iter().position(|c| c.name.eq_ignore_ascii_case(text)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A brow is never lighter than the hair it matches, so that "a shade darker" holds.
    #[test]
    fn brows_are_darker_than_their_hair() {
        for c in HAIR_COLOURS {
            let lin = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
            let y = 0.2126 * lin(c.swatch[0]) + 0.7152 * lin(c.swatch[1]) + 0.0722 * lin(c.swatch[2]);
            let l = if y > 0.008856 { 116.0 * y.cbrt() - 16.0 } else { 903.3 * y };
            assert!(c.brow[0] <= f64::from(l), "{}: brow {} against hair {l}", c.name, c.brow[0]);
        }
        assert_eq!(named("blond"), Some(4));
        assert_eq!(named("6"), Some(6));
        assert_eq!(named("green"), None);
        let white = lch_to_srgb([100.0, 0.0, 0.0]);
        assert!(white.iter().all(|v| (v - 1.0).abs() < 0.01), "{white:?}");
    }
}
