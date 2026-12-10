//! Writes the table of starting heads, with the man's base, into the game's head data (`head_live::starting`), and checks that each
//! head built from them comes out as `kjk_head` exports it.
//!
//! `starting_heads <exports dir> [--set <solved set>] [--root <served folder>] [--man <head>] [--out <head data>] [--reuse]
//! [--check <exported folder>]...`
//!
//! - Each fitted starting head of `head_live::skin_look::PAINTED_FACES` is exported by `kjk_head` into a folder of its own under the
//!   exports dir, from the solved set (x9x by default). The folder links to the head data's shared pictures, which the export paints
//!   with. With `--reuse`, a head already exported there is not exported again.
//! - The man's base is the base mesh of the export of `--man` (pmha01 by default) (`head_live::starting::Table::man`).
//! - Each head's row of the table is read from its export: its sex, its slider values, its paint's values, its place on its KOTOR
//!   head model, its bones' places before the face rig, and the vertices of its base mesh that differ from its sex's base. Its
//!   eyeballs' ellipsoids are fitted again to its head as viewer 2 builds it, as `kjk_head` fits them.
//! - Each head is then built from the head data's kit, the man's base and its row (`head_live::Kit::starting`), with the face rig,
//!   and compared with its export built the same way: the slider and paint values, the skin, the neck's edge, the eyeballs and the
//!   face bones. Each `--check` folder, an export made before, is compared too.
//!
//! Run it as `cargo run --release -p head_live --features export --bin starting_heads -- <exports dir>`, which builds `kjk_head` too.

use head_live::Kit;
use head_readings::viewer2;
use head_live::rig::FaceRig;
use head_live::starting::{Base, SHAPES, StartingHead, TABLE, Table};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The files `kjk_head` writes into an export's folder, which must not be links to the head data's.
const WRITTEN: [&str; 13] = [
    "kit.json",
    "kit.bin",
    "skin.png",
    "eyes.png",
    "lash.png",
    "lashskirt.png",
    "paint_skin_detail.png",
    "paint_skin_lips.png",
    "paint_hair_groups.json",
    "rig_weights_model.json",
    "rig_regressor.json",
    "rig_lips.json",
    "retired_slider_ids.txt",
];

/// The checkout this tool was built from.
fn checkout() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(4).expect("the checkout").to_path_buf()
}

/// Exports `head` from the set `set` into `out` with `kjk_head`, which sits next to this tool, after linking the head data's shared
/// files from `shipped` into it.
fn export(head: &str, set: &str, root: Option<&Path>, shipped: &Path, out: &Path) {
    std::fs::create_dir_all(out).unwrap_or_else(|e| panic!("{}: {e}", out.display()));
    for entry in std::fs::read_dir(shipped).unwrap_or_else(|e| panic!("{}: {e}", shipped.display())).flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let link = out.join(&*name);
        if WRITTEN.contains(&&*name) || *name == *TABLE || *name == *SHAPES || link.symlink_metadata().is_ok() {
            continue;
        }
        std::os::unix::fs::symlink(entry.path(), &link).unwrap_or_else(|e| panic!("{}: {e}", link.display()));
    }
    let tool = std::env::current_exe().expect("this tool's path").with_file_name("kjk_head");
    let mut command = std::process::Command::new(&tool);
    command.arg(out).arg(head).args(["--set", set]);
    if let Some(root) = root {
        command.arg("--root").arg(root);
    }
    let status = command.status().unwrap_or_else(|e| panic!("{}: {e}", tool.display()));
    assert!(status.success(), "kjk_head could not export {head}");
}

/// The row of the table of the head exported as `kit` into `folder`, whose sex's base mesh is `base` and whose eyeballs are
/// `eyeballs`. Its hair groups are the export's.
fn row(kit: &Kit, folder: &Path, female: bool, base: &[f32], eyeballs: [Vec<f64>; 2]) -> StartingHead {
    let lips = kit.meta.lips.unwrap_or(kit.meta.sliders.len());
    assert_eq!(kit.start.len(), base.len(), "{} has another mesh than its base", kit.meta.head);
    StartingHead {
        head: kit.meta.head.clone(),
        female,
        sliders: kit.meta.sliders[..lips].iter().map(|s| (s.id.clone(), s.value)).collect(),
        paint: kit.meta.paint.iter().cloned().collect(),
        hair: std::fs::read(folder.join(head_live::HAIR_GROUPS)).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or(serde_json::Value::Null),
        to_kotor: kit.to_kotor,
        normal_to_kotor: kit.normal_to_kotor,
        rig_base: kit.rig_base.clone(),
        eyeballs,
        neck: (0..kit.start.len() / 3)
            .filter(|&v| kit.start[3 * v..3 * v + 3] != base[3 * v..3 * v + 3])
            .map(|v| (v as u32, [kit.start[3 * v], kit.start[3 * v + 1], kit.start[3 * v + 2]]))
            .collect(),
    }
}

/// The mean and the largest distance between the points `a` and `b`, in mm.
fn apart(a: &[[f32; 3]], b: &[[f32; 3]]) -> (f64, f64) {
    assert_eq!(a.len(), b.len(), "the meshes have other vertex counts");
    let d: Vec<f64> = a.iter().zip(b).map(|(p, q)| (0..3).map(|k| f64::from(p[k] - q[k]).powi(2)).sum::<f64>().sqrt() * 1000.0).collect();
    (d.iter().sum::<f64>() / d.len().max(1) as f64, d.iter().copied().fold(0.0, f64::max))
}

/// Compares the head built from the table (`ours`) with its export (`theirs`), both built with the face rig, and prints how far
/// apart they are. It returns false when their values differ.
fn compare(label: &str, ours: &Kit, theirs: &Kit, rig: &FaceRig) -> bool {
    let values = |kit: &Kit| -> BTreeMap<String, f64> {
        (kit.meta.sliders.iter().map(|s| (s.id.clone(), f64::from(s.value)))).chain(kit.meta.paint.iter().map(|(id, v)| (format!("paint.{id}"), *v))).collect()
    };
    let (a, b) = (values(ours), values(theirs));
    let other: Vec<String> = a.iter().filter(|(id, v)| b.get(*id) != Some(v)).map(|(id, v)| format!("{id} {v} against {:?}", b.get(id))).collect();
    let same = other.is_empty() && a.len() == b.len() && ours.meta.head == theirs.meta.head;
    if !other.is_empty() {
        println!("{label:>10}: other values: {}", other.join(", "));
    }
    let (a, b) = (ours.build_rigged(&ours.meta.values(), &rig.for_kit(ours)), theirs.build_rigged(&theirs.meta.values(), &rig.for_kit(theirs)));
    let (skin_mean, skin_max) = apart(&a.skin, &b.skin);
    let seam: Vec<usize> = theirs.seam.iter().map(|&v| v as usize).collect();
    let (_, seam_max) = apart(&seam.iter().map(|&v| a.skin[v]).collect::<Vec<_>>(), &seam.iter().map(|&v| b.skin[v]).collect::<Vec<_>>());
    let (eye_mean, eye_max) = apart(&a.eyes, &b.eyes);
    let bones = match (&a.bones, &b.bones) {
        (Some(x), Some(y)) => format!("{:.3}", apart(x, y).1),
        _ => "none".into(),
    };
    println!(
        "{label:>10}: values {}, skin {skin_mean:.3} mm mean and {skin_max:.3} mm at most, neck edge {seam_max:.3} mm, eyeballs {eye_mean:.3} mm mean and {eye_max:.3} mm at most, face bones {bones} mm at most",
        if same { "the same" } else { "DIFFERENT" },
    );
    same
}

fn main() {
    let mut args = std::env::args().skip(1);
    let (mut exports, mut set, mut root, mut man, mut out, mut reuse, mut checks) =
        (None, "x9x".to_string(), None, "pmha01".to_string(), checkout().join(head_live::FOLDER), false, Vec::new());
    while let Some(a) = args.next() {
        match a.as_str() {
            "--set" => set = args.next().expect("--set takes a solved set"),
            "--root" => root = Some(PathBuf::from(args.next().expect("--root takes a folder"))),
            "--man" => man = args.next().expect("--man takes a head"),
            "--out" => out = PathBuf::from(args.next().expect("--out takes a folder")),
            "--reuse" => reuse = true,
            "--check" => checks.push(PathBuf::from(args.next().expect("--check takes an exported folder"))),
            _ => exports = Some(PathBuf::from(a)),
        }
    }
    let exports = exports.expect("starting_heads <exports dir>: a folder to export the heads into");
    let shipped = Kit::read(&out).unwrap_or_else(|e| panic!("{e}"));
    let heads: Vec<(&str, bool)> = head_live::skin_look::PAINTED_FACES.iter().map(|(head, _, _)| (*head, head.starts_with("pf"))).collect();
    assert!(heads.iter().any(|(head, _)| *head == man), "the man's base {man} is not a starting head");
    let mut kits = BTreeMap::new();
    for &(head, _) in &heads {
        let folder = exports.join(head);
        if !(reuse && folder.join("kit.json").exists()) {
            export(head, &set, root.as_deref(), &out, &folder);
        }
        let kit = Kit::read(&folder).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(kit.meta.set, set, "{} was exported from another set", folder.display());
        kits.insert(head, kit);
    }
    let base = Base { head: man.clone(), start: kits[man.as_str()].start.clone() };
    let solved = viewer2::Kit::load(root.as_deref().unwrap_or(Path::new(viewer2::ROOT)), Some(&set));
    let eyeballs = |head: &str| {
        let world: Vec<[f64; 3]> = solved.build(head).as_chunks::<3>().0.iter().map(|c| c.map(f64::from)).collect();
        head_readings::eyeballs::ellipsoids(&world).map(|e| head_live::eyeballs::numbers(&e))
    };
    let table = Table {
        about: format!(
            "The starting heads of the designer, fitted from the set {set} (head_live::starting, written by the tool starting_heads). The man's base is {man}'s."
        ),
        heads: heads.iter().map(|&(head, female)| row(&kits[head], &exports.join(head), female, if female { &shipped.start } else { &base.start }, eyeballs(head))).collect(),
        man: base,
    };
    table.write(&out).unwrap_or_else(|e| panic!("{e}"));
    let table = Table::read(&out).unwrap_or_else(|e| panic!("{e}"));
    let size = |name: &str| std::fs::metadata(out.join(name)).map_or(0, |m| m.len());
    println!(
        "wrote {} starting heads into {}: their values ({} bytes) and their shapes with the man's base ({} bytes)",
        table.heads.len(),
        out.display(),
        size(TABLE),
        size(SHAPES)
    );

    let rig = FaceRig::read(&out, &shipped).unwrap_or_else(|e| panic!("{e}"));
    let built = |start: &StartingHead| shipped.starting(&table, start).unwrap_or_else(|e| panic!("{e}"));
    let mut same = true;
    for start in &table.heads {
        same &= compare(&start.head, &built(start), &kits[start.head.as_str()], &rig);
    }
    for folder in &checks {
        let theirs = Kit::read(folder).unwrap_or_else(|e| panic!("{e}"));
        let Some(start) = table.head(&theirs.meta.head) else {
            println!("{}: {} is not a starting head", folder.display(), theirs.meta.head);
            continue;
        };
        compare(&format!("{} (check)", start.head), &built(start), &theirs, &rig);
    }
    assert!(same, "a head built from the table has other values than its export");
}
