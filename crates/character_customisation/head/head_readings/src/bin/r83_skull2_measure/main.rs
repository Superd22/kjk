//! Reading 83, first step: the skull's silhouette seen from the front, from the side, from behind and from above, its proportions, and the
//! curvature of each silhouette, on KOTOR's heads or on a build.
//!
//! The Rust port of makehuman_test/skull2_measure.py (mh-skull-2), with the loaders of skull_lib.py. The files it writes are the Python
//! script's files, so that skull2_report.py and r83_skull2_report read either.
//!
//! Usage: r83_skull2_measure kotor <out.json>
//!        r83_skull2_measure <build dir> <out.json>

#[path = "../skull_outline_common/data.rs"]
mod data;
#[path = "../skull_outline_common/geom.rs"]
mod geom;
#[path = "../skull_outline_common/json.rs"]
mod json;
#[path = "../skull_outline_common/m83.rs"]
mod m83;
#[path = "../skull_outline_common/npy.rs"]
mod npy;

use data::{Frame, Merged};
use json::J;
use std::path::PathBuf;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.len() < 2 {
        eprintln!("usage: r83_skull2_measure kotor|<build dir> <out.json>");
        std::process::exit(2);
    }
    let (src, out_f) = (a[0].as_str(), PathBuf::from(&a[1]));
    let names = data::heads();
    let merged = Merged::load();
    let res: Vec<J> = if src == "kotor" {
        let dirs = data::bald_dirs();
        npy::par_map(&names, |h| {
            let (v, t, fl) = data::kotor_surface(&merged, &dirs, h);
            m83::read(&v, &t, fl.as_deref())
        })
    } else {
        let frame = Frame::load();
        let dir = PathBuf::from(src);
        let t = merged.visible_tris(&merged.hidden_with_flaps());
        npy::par_map(&names, |h| m83::read(&merged.build(&frame, &dir, h), &t, None))
    };
    J::Obj(names.iter().cloned().zip(res).collect()).save(&out_f);
}
