//! The modern character designer's icons (`screens::designer_modern`): one
//! for each group of sliders, and a magnifying glass for the search box.
//! KOTOR has no pictures of the parts of a face, so they are line drawings
//! of our own, in the colours of KOTOR 2's layouts. A texture named
//! `kjkface_<part>_<look>` is part `part` (`FACE_PARTS`) drawn in the base
//! colour (`base`) or the highlight colour (`lit`).

use super::{Canvas, Rgba, length, to_segment};
use crate::paint::Palette;

pub(crate) const PREFIX: &str = "kjkface_";
const SIDE: u32 = 48;
const WIDTH: f32 = 3.0;

/// The parts drawn, in the order of the designer's groups, the search's
/// glass last.
pub const FACE_PARTS: [&str; 13] = [
    "head",
    "forehead",
    "eyebrows",
    "eyes",
    "nose",
    "mouth",
    "cheeks",
    "ears",
    "chin",
    "neck",
    "colouring",
    "portrait",
    "search",
];

/// The texture of part `part`, lit (focused or chosen) or not.
pub fn face_texture(part: &str, lit: bool) -> String {
    format!("{PREFIX}{part}_{}", if lit { "lit" } else { "base" })
}

/// The texture `name` names (`face_texture`), if it is one, in KOTOR 1's
/// colours when the interface is `recoloured`: its width, height and RGBA
/// bytes.
pub fn face_icon(name: &str, recoloured: bool) -> Option<(u32, u32, Vec<u8>)> {
    let (part, look) = name.strip_prefix(PREFIX)?.rsplit_once('_')?;
    let palette = if recoloured {
        Palette::K1
    } else {
        crate::skin::TSL_LAYOUT
    };
    let [r, g, b] = match look {
        "base" => palette.base,
        "lit" => palette.hilight,
        _ => return None,
    };
    let ink: Rgba = [r, g, b, 1.0];
    let faint: Rgba = [r, g, b, 0.45];
    let mut canvas = Canvas::new(SIDE, SIDE);
    match part {
        "head" => oval(&mut canvas, [24.0, 24.0], [13.0, 18.0], ink),
        "forehead" => {
            canvas.fill(faint, |p| {
                to_oval(p, [24.0, 24.0], [13.0, 18.0]).max(p[1] - 17.0)
            });
            oval(&mut canvas, [24.0, 24.0], [13.0, 18.0], ink);
        }
        "eyebrows" => {
            arc(&mut canvas, [15.0, 30.0], 9.0, (-150.0, -40.0), ink);
            arc(&mut canvas, [33.0, 30.0], 9.0, (-140.0, -30.0), ink);
            canvas.disc([15.0, 30.0], 2.5, faint);
            canvas.disc([33.0, 30.0], 2.5, faint);
        }
        "eyes" => {
            let lids = |p: [f32; 2]| {
                let (half_wide, half_tall) = (17.0f32, 9.0f32);
                let radius = (half_wide * half_wide + half_tall * half_tall) / (2.0 * half_tall);
                let up = length(p[0] - 24.0, p[1] - (24.0 - half_tall + radius)) - radius;
                let down = length(p[0] - 24.0, p[1] - (24.0 + half_tall - radius)) - radius;
                up.max(down)
            };
            canvas.fill(ink, move |p| lids(p).abs() - WIDTH / 2.0);
            canvas.disc([24.0, 24.0], 5.5, ink);
        }
        "nose" => polyline(
            &mut canvas,
            &[
                [24.0, 6.0],
                [27.0, 22.0],
                [33.0, 32.0],
                [29.0, 36.0],
                [24.0, 35.0],
            ],
            ink,
        ),
        "mouth" => {
            polyline(
                &mut canvas,
                &[
                    [8.0, 25.0],
                    [17.0, 18.0],
                    [24.0, 21.0],
                    [31.0, 18.0],
                    [40.0, 25.0],
                ],
                ink,
            );
            canvas.line([8.0, 25.0], [40.0, 25.0], WIDTH, ink);
            arc(&mut canvas, [24.0, 11.0], 21.0, (50.0, 130.0), ink);
        }
        "cheeks" => {
            oval(&mut canvas, [24.0, 24.0], [14.0, 18.0], faint);
            canvas.disc([16.5, 29.0], 4.5, ink);
            canvas.disc([31.5, 29.0], 4.5, ink);
        }
        "ears" => {
            arc(&mut canvas, [22.0, 20.0], 12.0, (-170.0, 80.0), ink);
            arc(&mut canvas, [22.0, 21.0], 6.0, (-150.0, 30.0), ink);
            canvas.line([24.0, 32.0], [20.0, 40.0], WIDTH, ink);
        }
        "chin" => {
            arc(&mut canvas, [24.0, 20.0], 15.0, (15.0, 165.0), ink);
            canvas.line([9.5, 24.0], [9.5, 8.0], WIDTH, ink);
            canvas.line([38.5, 24.0], [38.5, 8.0], WIDTH, ink);
            arc(&mut canvas, [24.0, 38.0], 4.0, (200.0, 340.0), faint);
        }
        "neck" => {
            oval(&mut canvas, [24.0, 14.0], [8.5, 10.5], ink);
            polyline(&mut canvas, &[[19.5, 24.0], [19.0, 34.0], [7.0, 42.0]], ink);
            polyline(
                &mut canvas,
                &[[28.5, 24.0], [29.0, 34.0], [41.0, 42.0]],
                ink,
            );
        }
        "colouring" => {
            let drop = |p: [f32; 2]| {
                let disc = length(p[0] - 24.0, p[1] - 29.0) - 11.0;
                // The tip: a wedge between two lines meeting at the top.
                let side = (p[0] - 24.0).abs() * 0.87 + (p[1] - 6.0) * -0.5;
                let wedge = side.max(p[1] - 29.0).max(6.0 - p[1]);
                disc.min(wedge)
            };
            canvas.fill(faint, drop);
            canvas.fill(ink, move |p| drop(p).abs() - WIDTH / 2.0);
        }
        "portrait" => {
            // A picture's frame, and a head and shoulders in it.
            let corners = [[8.0, 6.0], [40.0, 6.0], [40.0, 42.0], [8.0, 42.0], [8.0, 6.0]];
            polyline(&mut canvas, &corners, ink);
            oval(&mut canvas, [24.0, 20.0], [6.0, 7.5], ink);
            arc(&mut canvas, [24.0, 42.0], 12.0, (180.0, 360.0), ink);
        }
        "search" => {
            canvas.fill(ink, |p| {
                (length(p[0] - 20.0, p[1] - 20.0) - 10.0).abs() - WIDTH / 2.0
            });
            canvas.line([28.0, 28.0], [39.0, 39.0], 5.0, ink);
        }
        _ => return None,
    }
    Some((SIDE, SIDE, canvas.bytes()))
}

/// An ellipse's signed distance, close enough near its outline.
fn to_oval(p: [f32; 2], middle: [f32; 2], half: [f32; 2]) -> f32 {
    let scaled = length((p[0] - middle[0]) / half[0], (p[1] - middle[1]) / half[1]);
    (scaled - 1.0) * half[0].min(half[1])
}

fn oval(canvas: &mut Canvas, middle: [f32; 2], half: [f32; 2], color: Rgba) {
    canvas.fill(color, |p| to_oval(p, middle, half).abs() - WIDTH / 2.0);
}

/// Part of a circle's outline, from one angle to the other (degrees,
/// clockwise from the right, as y grows down).
fn arc(canvas: &mut Canvas, middle: [f32; 2], radius: f32, (from, to): (f32, f32), color: Rgba) {
    let end = |angle: f32| {
        let angle = angle.to_radians();
        [
            middle[0] + radius * angle.cos(),
            middle[1] + radius * angle.sin(),
        ]
    };
    let (a, b) = (end(from), end(to));
    canvas.fill(color, |p| {
        let angle = (p[1] - middle[1]).atan2(p[0] - middle[0]).to_degrees();
        let within = [angle, angle + 360.0, angle - 360.0]
            .iter()
            .any(|turn| (from..=to).contains(turn));
        let distance = if within {
            (length(p[0] - middle[0], p[1] - middle[1]) - radius).abs()
        } else {
            length(p[0] - a[0], p[1] - a[1]).min(length(p[0] - b[0], p[1] - b[1]))
        };
        distance - WIDTH / 2.0
    });
}

fn polyline(canvas: &mut Canvas, points: &[[f32; 2]], color: Rgba) {
    canvas.fill(color, |p| {
        points
            .windows(2)
            .map(|pair| to_segment(p, pair[0], pair[1]))
            .fold(f32::MAX, f32::min)
            - WIDTH / 2.0
    });
}

pub(crate) fn probe() -> Result<String, String> {
    let mut made = 0;
    for part in FACE_PARTS {
        for lit in [false, true] {
            for recoloured in [false, true] {
                let name = face_texture(part, lit);
                let (width, height, rgba) =
                    face_icon(&name, recoloured).ok_or_else(|| format!("{name}: not made"))?;
                let drawn = rgba.chunks(4).filter(|pixel| pixel[3] > 0).count();
                if rgba.len() != (width * height * 4) as usize || drawn < 60 {
                    return Err(format!("{name}: {width}x{height}, {drawn} pixels drawn"));
                }
                made += 1;
            }
        }
    }
    if face_icon("kjkface_nonsense_base", false).is_some() {
        return Err("a part not made here made one".into());
    }
    Ok(format!(
        "{made} face icons made, each drawn; others refused"
    ))
}
