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

#[test]
fn shipped_sliders_have_one_id_each() {
    let meta = head_live::Meta::read(&shipped()).unwrap_or_else(|e| panic!("{e}"));
    let mut ids = std::collections::BTreeSet::new();
    for slider in &meta.sliders {
        assert!(!slider.id.is_empty(), "{} has no id", slider.name);
        assert!(ids.insert(slider.id.as_str()), "two sliders have the id {}", slider.id);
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
