//! Writes each KOTOR head's skin, without its hair and subdivided twice by the butterfly scheme, as an .obj file in the head frame
//! (mm). KOTOR's facets are smooth-shaded in the game, so the zone between the eyes' inner corners is read on this smooth surface.
//!
//! Usage: `zone_kotor <data> <out folder>`. With `ZONE_ALL=1` it writes every triangle of the hairless mesh, skin or not.
//! `ZONE_SUB=<n>` sets the number of subdivision rounds (2 by default; 0 writes KOTOR's own triangles).

use head_sliders::checks::butterfly;
use head_sliders::mesh::input::Input;
use head_sliders::under_jaw::tools::{kotor_bare, names};
use std::io::Write;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let input = Input::open(&PathBuf::from(&args[1]).join("input"));
    let out = PathBuf::from(&args[2]);
    std::fs::create_dir_all(&out).unwrap();
    let all = std::env::var("ZONE_ALL").is_ok_and(|v| v == "1");
    let rounds: usize = std::env::var("ZONE_SUB").ok().and_then(|v| v.parse().ok()).unwrap_or(2);
    for name in names(&input) {
        let (v, f, _) = kotor_bare(&input, &name);
        let key = format!("extra/heads/{name}/kotor_skin");
        let mut skin: Vec<bool> =
            if input.has(&key) { input.u8s(&key).iter().map(|&s| s != 0).collect() } else { vec![true; v.len()] };
        let (mut v, mut f) = (v, f);
        for _ in 0..rounds {
            let (sv, sf, ends) = butterfly(&v, &f);
            let added: Vec<bool> = ends.iter().map(|e| skin[e[0] as usize] && skin[e[1] as usize]).collect();
            skin.extend(added);
            (v, f) = (sv, sf);
        }
        let mut o = std::io::BufWriter::new(std::fs::File::create(out.join(format!("{name}_kotor.obj"))).unwrap());
        for p in &v {
            writeln!(o, "v {:.4} {:.4} {:.4}", p[0], p[1], p[2]).unwrap();
        }
        for t in f.iter().filter(|t| all || t.iter().all(|&i| skin[i as usize])) {
            writeln!(o, "f {} {} {}", t[0] + 1, t[1] + 1, t[2] + 1).unwrap();
        }
    }
}
