//! Pictures of KOTOR's upper lid pieces for reading 146: each head's eye on the character's left (the picture's right), drawn with
//! KOTOR's textures, open and closed, from the front, from above (looking down 50 degrees), from the temple's side (cut 12 mm toward the temple from the eye, so hair and the temple do not hide it) and at three quarters
//! (35 degrees toward the temple). The last column is a slice seen from the temple, through the eyeball's centre (top) and 5 mm toward
//! the temple (bottom): the skin grey, the eyeball blue, the open lid red and the closed lid green, on a 5 mm grid. Closed is the lid piece turned as reading 146 turns it.
//!
//! Usage: `r147_kotor_lid_pictures <out dir> <head> ...`. It writes `<head>.png`: the top row open, the bottom row closed.

#[path = "lids_common/mod.rs"]
mod common;

use common::*;
use std::path::PathBuf;

const PX: u32 = 360;

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("usage: r147_kotor_lid_pictures <out dir> <head> ..."));
    std::fs::create_dir_all(&out).unwrap();
    let kotor = Kotor::load();
    for h in args {
        let eyes = kotor.eyes(&h);
        let e = &eyes[0];
        let paint = kotor.paint(&h);
        let views = [(0.0, 0.0, 60.0), (0.0, 50.0, 60.0), (90.0, 0.0, 12.0), (35.0, 10.0, 60.0)];
        let mut sheet = image::RgbImage::new(PX * (views.len() as u32 + 1), 2 * PX);
        for (row, closed) in [false, true].into_iter().enumerate() {
            let tris: Vec<Paint> = paint
                .tris
                .iter()
                .zip(&paint.lid)
                .enumerate()
                .filter(|(k, _)| paint.face[*k] || paint.lid[*k] || paint.ball[*k])
                .map(|(_, (p, &lid))| {
                    let mut q = p.clone();
                    let mid = scale(add(add(p.t[0], p.t[1]), p.t[2]), 1.0 / 3.0);
                    if closed && lid && (mid[0] - e.frame.c[0]) * e.frame.mx > -15.0 && mid[0] * e.frame.mx > 0.0 {
                        let (c, a, deg) = e.turn_head;
                        q.t = p.t.map(|v| turn(v, c, a, deg));
                    }
                    q.t = q.t.map(|v| e.frame.to(v));
                    q
                })
                .collect();
            for (k, &(yaw, pitch, near)) in views.iter().enumerate() {
                let cam = Camera { yaw, pitch, centre: [0.0, 2.0, 6.0], half: 17.0, near };
                let img = render(&tris, &paint.textures, cam, PX);
                image::imageops::overlay(&mut sheet, &img, (k as u32 * PX) as i64, (row as u32 * PX) as i64);
            }
        }
        // the slices at the eye's middle and 5 mm toward the temple: skin grey, eyeball blue, the open lid red and the closed lid green
        for (row, x) in [0.0, 5.0].into_iter().enumerate() {
            let parts = [
                (section(&e.skin, x), [120, 120, 120]),
                (section(&e.ball, x), [60, 110, 230]),
                (section(&e.lid, x), [220, 40, 40]),
                (section(&e.lid_closed, x), [30, 160, 60]),
            ];
            let img = section_picture(&parts, [6.0, 2.0], 14.0, PX);
            image::imageops::overlay(&mut sheet, &img, (views.len() as u32 * PX) as i64, (row as u32 * PX) as i64);
        }
        sheet.save(out.join(format!("{h}.png"))).unwrap();
        println!("{h}");
    }
}
