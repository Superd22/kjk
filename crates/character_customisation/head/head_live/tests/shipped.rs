//! The head data the game ships (`head_live::FOLDER`) builds the head's meshes with no other file: a fresh checkout shows the custom
//! head without viewer 2's folder.

use std::path::{Path, PathBuf};

fn shipped() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(4).expect("the checkout").join(head_live::FOLDER)
}

#[test]
fn shipped_head_data_builds_the_head() {
    let folder = shipped();
    let kit = head_live::Kit::read(&folder).unwrap_or_else(|e| panic!("{e}"));
    assert!(kit.meta.version >= 1, "the shipped head data has no version");
    let meshes = kit.meshes().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(meshes.iter().map(|m| m.name).collect::<Vec<_>>(), ["skin", "eyeballs", "lash", "lash_skirt"]);
    for mesh in &meshes {
        let n = mesh.positions.len();
        assert!(n > 0, "{} has no vertices", mesh.name);
        assert_eq!((mesh.normals.len(), mesh.uv.len(), mesh.joints.len(), mesh.weights.len()), (n, n, n, n), "{}", mesh.name);
        assert!(mesh.triangles.len() % 3 == 0 && mesh.triangles.iter().all(|&i| (i as usize) < n), "{} has a triangle off its vertices", mesh.name);
        assert!(mesh.positions.iter().flatten().chain(mesh.uv.iter().flatten()).all(|x| x.is_finite()), "{} has a place that is not a number", mesh.name);
        assert!(mesh.joints.iter().flatten().all(|&b| usize::from(b) < kit.meta.bones.len()), "{} hangs from a bone the kit lacks", mesh.name);
        assert!(mesh.weights.iter().all(|w| (w.iter().sum::<f32>() - 1.0).abs() < 1e-3), "{} has weights that do not sum to 1", mesh.name);
        assert!(folder.join(mesh.picture).exists(), "{} has no picture {}", mesh.name, mesh.picture);
    }
}

#[test]
fn shipped_head_data_holds_the_paint_and_rig_inputs() {
    let folder = shipped();
    for file in ["paint_skin_lips.png", "rig_weights_model.json", "rig_regressor.json", "rig_lips.json"] {
        assert!(folder.join(file).exists(), "the shipped head data has no {file}");
    }
}

/// Every shipped slider has an id written in the kit, no two share one, and none takes a retired id (`SLIDERS.md` in
/// `crates/character_customisation`).
#[test]
fn shipped_sliders_have_one_id_each() {
    let folder = shipped();
    let raw: serde_json::Value = serde_json::from_slice(&std::fs::read(folder.join("kit.json")).expect("kit.json")).expect("kit.json reads");
    let retired = head_live::retired_ids(&folder);
    let mut ids = std::collections::BTreeSet::new();
    for slider in raw["sliders"].as_array().expect("the kit's sliders") {
        let (name, id) = (slider["name"].as_str().unwrap_or(""), slider["id"].as_str().unwrap_or(""));
        assert!(!id.is_empty(), "the slider {name:?} has no id in kit.json");
        assert!(ids.insert(id), "two sliders have the id {id}");
        assert!(!retired.contains(id), "the slider {name:?} takes the retired id {id}");
    }
    #[cfg(feature = "paint")]
    for id in head_live::paint_ids() {
        assert!(!ids.contains(id.as_str()), "a paint control and a slider share the id {id}");
    }
}

#[test]
fn a_record_of_the_shipped_head_gives_back_its_values() {
    let meta = head_live::Meta::read(&shipped()).unwrap_or_else(|e| panic!("{e}"));
    let mut values = meta.values();
    values[0] += 0.25;
    let record = head_live::record::Record::of_kit(&meta, &values, &[], false, "po_pmhc04", serde_json::Value::Null);
    assert_eq!(record.data, meta.version);
    let read = head_live::record::Record::decode(&record.encode()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(read.values(&meta), values);
}

/// Reading the kit adds the lip sliders after its own, with ids no slider of `kit.json` has, and every starting head's lips give a
/// value to each of them.
#[test]
fn the_lip_sliders_and_each_starting_heads_lips() {
    let folder = shipped();
    let meta = head_live::Meta::read(&folder).unwrap_or_else(|e| panic!("{e}"));
    let first = meta.lips.expect("the kit has lip sliders");
    assert_eq!(meta.sliders.len(), first + head_live::lips::SLIDERS.len());
    let ids: std::collections::BTreeSet<&str> = meta.sliders.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids.len(), meta.sliders.len(), "two sliders share an id");
    for id in head_live::lips::REPLACED {
        assert!(ids.contains(id), "the replaced slider {id} is not in the kit");
    }
    let presets: serde_json::Value = serde_json::from_slice(&std::fs::read(folder.join(head_live::lips::PRESETS)).expect("the starting heads' lips")).expect("they read");
    for head in presets.as_object().expect("lips by head").keys() {
        assert!(head_live::lips::preset(&folder, head).is_some(), "{head}'s lips do not give a value to each lip slider");
    }
    assert_eq!(head_live::lips::head_of_portrait("po_pmhc1"), "pmhc01");
    assert_eq!(head_live::lips::head_of_portrait("po_pfha02"), "pfha02");
}

/// Every fitted starting head is in the table of starting heads with its sex, its portrait finds it, and its kit is made from the
/// shipped kit with the same mesh. A man and a woman build their meshes.
#[test]
fn every_starting_head_is_made_from_the_table() {
    let folder = shipped();
    let kit = head_live::Kit::read(&folder).unwrap_or_else(|e| panic!("{e}"));
    let table = head_live::starting::Table::read(&folder).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(table.heads.len(), head_live::skin_look::PAINTED_FACES.len());
    let ids: std::collections::BTreeSet<&str> = kit.meta.sliders.iter().map(|s| s.id.as_str()).collect();
    for (head, _, _) in head_live::skin_look::PAINTED_FACES {
        let start = table.head(head).unwrap_or_else(|| panic!("{head} is not in the table of starting heads"));
        assert_eq!(start.female, head.starts_with("pf"), "{head} has the wrong sex");
        assert!(start.sliders.keys().all(|id| ids.contains(id.as_str())), "{head} gives a value to a slider the kit lacks");
        let portrait = format!("po_{}{}", head.trim_end_matches(|c: char| c.is_ascii_digit()), head.trim_start_matches(|c: char| !c.is_ascii_digit()).trim_start_matches('0'));
        assert_eq!(table.of_portrait(&portrait).map(|s| s.head.as_str()), Some(head), "the portrait {portrait} does not find {head}");
        let made = kit.starting(&table, start).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(made.meta.head, head);
        assert_eq!((made.start.len(), made.eyes.len(), made.eye_uv.len()), (kit.start.len(), kit.eyes.len(), kit.eye_uv.len()), "{head}'s mesh");
        assert!(made.start.iter().chain(made.eyes.iter().flatten()).all(|x| x.is_finite()), "{head} has a place that is not a number");
    }
    for head in ["pfhc02", "pmha02"] {
        let made = kit.starting(&table, table.head(head).expect("the head")).unwrap_or_else(|e| panic!("{e}"));
        let meshes = made.meshes().unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(meshes.iter().map(|m| m.name).collect::<Vec<_>>(), ["skin", "eyeballs", "lash", "lash_skirt"], "{head}");
    }
    assert!(table.of_portrait("po_pmhb01").is_none(), "a head with no fit has no starting head");
}
