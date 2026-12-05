//! Reading 78, first step: the outline from above at six heights, the bulges and the rough skull, on KOTOR's heads or on a build.
//!
//! The Rust port of makehuman_test/skull_measure.py (mh-skull-2), with the loaders of skull_lib.py. The files it writes are the Python script's
//! files, so that skull_report.py and r78_skull_report read either.
//!
//! Usage: r78_skull_measure kotor <out.json>
//!        r78_skull_measure pairs <out.json> <nearest.json>   (each KOTOR head read against its nearest other KOTOR head)
//!        r78_skull_measure <build dir> <out.json>

#[path = "../skull_outline_common/data.rs"]
mod data;
#[path = "../skull_outline_common/ckdtree.rs"]
mod ckdtree;
#[path = "../skull_outline_common/geom.rs"]
mod geom;
#[path = "../skull_outline_common/json.rs"]
mod json;
#[path = "../skull_outline_common/m78.rs"]
mod m78;
#[path = "../skull_outline_common/npy.rs"]
mod npy;

use data::{Frame, Merged};
use json::J;
use m78::{Ctx, Heights, KSurf};
use std::path::PathBuf;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.len() < 2 {
        eprintln!("usage: r78_skull_measure kotor|pairs|<build dir> <out.json> [nearest.json]");
        std::process::exit(2);
    }
    let (src, out_f) = (a[0].as_str(), PathBuf::from(&a[1]));
    let names = data::heads();
    let heights = Heights::load(&names);
    let merged = Merged::load();
    let dirs = data::bald_dirs();
    let res: Vec<J> = match src {
        "pairs" => {
            let near = json::load(&PathBuf::from(&a[2]));
            npy::par_map(&names, |h| {
                let o = near[h].as_str().unwrap();
                let (v, t, fl) = data::kotor_surface(&merged, &dirs, o);
                let ks = KSurf::new(&merged, &dirs, h);
                m78::read(&v, &t, &Ctx { h, heights: &heights, filled: fl.as_deref(), against: Some(&ks), skip: None, bulge_only: true })
            })
        }
        "kotor" => npy::par_map(&names, |h| {
            let (v, t, fl) = data::kotor_surface(&merged, &dirs, h);
            m78::read(&v, &t, &Ctx { h, heights: &heights, filled: fl.as_deref(), against: None, skip: None, bulge_only: false })
        }),
        _ => {
            let frame = Frame::load();
            let dir = PathBuf::from(src);
            let t = merged.visible_tris(&merged.hidden);
            let skip = merged.flap_inner();
            npy::par_map(&names, |h| {
                let v = merged.build(&frame, &dir, h);
                let ks = KSurf::new(&merged, &dirs, h);
                m78::read(&v, &t, &Ctx { h, heights: &heights, filled: None, against: Some(&ks), skip: Some(&skip), bulge_only: false })
            })
        }
    };
    J::Obj(names.iter().cloned().zip(res).collect()).save(&out_f);
}
