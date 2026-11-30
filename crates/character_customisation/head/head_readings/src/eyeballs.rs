//! The eyeballs as viewer 2 draws them, for the readings that take a set's eyeballs after its build dir (`label=dir:eyeballs`).
//!
//! A folder of pushes holds one `<head>.bin` of `head_eyes::ball` pushes per head: the sphere round the 8 eyeball-centre vertices, each
//! point pushed. A path whose last part is `ellipsoid` means the ellipsoid that viewer 2 fits to each opening (`head_eyes::ellipsoid`),
//! computed here from the head's own positions, with the mesh files viewer 2 reads.

use head_eyes::ellipsoid::{Ellipsoid, Fit};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

type V3 = [f64; 3];

fn data() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME")).join(".claude/tools/likeness-fit-data")
}

/// Whether a set's eyeballs spec names the fitted ellipsoid.
pub fn is_ellipsoid(spec: &Path) -> bool {
    spec.file_name().and_then(|n| n.to_str()) == Some("ellipsoid")
}

struct Mesh {
    tris: Vec<[u32; 3]>,
    seen: Vec<bool>,
    eyes: [(Vec<u32>, u32, u32, Vec<u32>); 2],
}

fn mesh() -> &'static Mesh {
    static M: OnceLock<Mesh> = OnceLock::new();
    M.get_or_init(|| {
        let d = data();
        let tris: Vec<[u32; 3]> = crate::io::u32s(&d.join("sliders/web/triangles.bin")).chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
        let group = crate::io::u32s(&d.join("sliders/input/group.bin"));
        let hidden = crate::io::u8s(&d.join("sliders/input/hidden.bin"));
        let by_vertex: Vec<u8> = group.iter().map(|&g| hidden[g as usize]).collect();
        let lids = crate::io::json(&d.join("lids/lid_edges.json"));
        let eye = |k: &str| {
            let e = &lids["eyes"][k];
            let ids = |f: &str| -> Vec<u32> { e[f].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect() };
            (ids("edge"), e["inner_corner"].as_u64().unwrap() as u32, e["outer_corner"].as_u64().unwrap() as u32, ids("eyeball_centre_vertices"))
        };
        Mesh { seen: head_eyes::ellipsoid::seen(&tris, &by_vertex), tris, eyes: [eye("L"), eye("R")] }
    })
}

/// The fit's settings: `Fit::default()`, with env `ELLIPSOID_CAP_MM` to try another cap.
fn fit_settings() -> Fit {
    let d = Fit::default();
    Fit { cap_mm: std::env::var("ELLIPSOID_CAP_MM").ok().and_then(|v| v.parse().ok()).unwrap_or(d.cap_mm), ..d }
}

/// Both eyes' ellipsoids ("L" then "R") on a head in metres, as viewer 2 fits them. An eye with no hole keeps the plain sphere.
pub fn ellipsoids(raw: &[V3]) -> [Ellipsoid; 2] {
    let m = mesh();
    [0, 1].map(|e| {
        let (edge, _, _, ring) = &m.eyes[e];
        head_eyes::ellipsoid::fit(raw, &m.tris, &m.seen, edge, ring, &fit_settings()).map_or_else(
            || {
                let c = ring.iter().fold([0.0; 3], |s, &v| [0, 1, 2].map(|k| s[k] + raw[v as usize][k] / ring.len() as f64));
                let r = head_eyes::piece::eyeball_radius(raw, ring) / 1000.0;
                Ellipsoid { centre: c, axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], radii: [r; 3], cap: [1.0; head_eyes::ellipsoid::SECTORS] }
            },
            |(el, _)| el,
        )
    })
}

/// What each eye's fit found ("L" then "R"), or None for an eye with no hole.
pub fn infos(raw: &[V3]) -> [Option<head_eyes::ellipsoid::Info>; 2] {
    let m = mesh();
    [0, 1].map(|e| {
        let (edge, _, _, ring) = &m.eyes[e];
        head_eyes::ellipsoid::fit(raw, &m.tris, &m.seen, edge, ring, &fit_settings()).map(|(_, i)| i)
    })
}

/// Both eyeballs' points on `head_eyes::ball`'s grid ("L" then "R"), in metres in the kit's frame, for head `h` with positions `raw`:
/// the fitted ellipsoid when `spec` names it, else the sphere round the eyeball-centre vertices pushed by `<spec>/<h>.bin`, or the plain
/// sphere without a spec.
pub fn points(raw: &[V3], h: &str, spec: Option<&Path>) -> [Vec<V3>; 2] {
    if let Some(s) = spec.filter(|s| is_ellipsoid(s)) {
        let _ = s;
        return ellipsoids(raw).map(|e| e.points());
    }
    let push = spec.map(|s| head_eyes::ball::read(&std::fs::read(s.join(format!("{h}.bin"))).unwrap_or_else(|e| panic!("{}: {e}", s.display()))));
    let m = mesh();
    [0, 1].map(|e| {
        let ring = &m.eyes[e].3;
        let c = ring.iter().fold([0.0; 3], |s, &v| [0, 1, 2].map(|k| s[k] + raw[v as usize][k] / ring.len() as f64));
        head_eyes::ball::points(c, head_eyes::piece::eyeball_radius(raw, ring) / 1000.0, push.as_ref().map_or(&[][..], |p| &p[e][..]))
    })
}

/// `points` for a reading that names the head's push file (`<spec>/<head>.bin`) instead of the folder and the head.
pub fn points_for_file(raw: &[V3], file: Option<&Path>) -> [Vec<V3>; 2] {
    match file {
        Some(f) => {
            let h = f.file_stem().and_then(|s| s.to_str()).expect("a push file's name");
            points(raw, h, f.parent())
        }
        None => points(raw, "", None),
    }
}
