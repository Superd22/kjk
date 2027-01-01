//! Modules that use the files of another module (`game::same_as`). A mod's
//! `same_as.toml` names the module that has the baked light, the light file,
//! the look, the surroundings and the list of materials. The module's own
//! files win over the shared ones. A line that leads nowhere, to itself or to
//! another line is left out with a message.
//!
//! Proposed 2027-01-01, awaiting approval. Built only with `--features
//! rig`, as it reads the game's library.

use std::path::{Path, PathBuf};

use kjk_game::area_data::AreaData;
use kjk_game::level_data::LevelData;
use kjk_game::profile::LoadedProfile;
use kjk_game::same_as::SameAs;
use record::ModSource;
use vfs::kjkm::{Compression, KjkmArchive};
use vfs::profile::Profile;

/// A scratch folder that holds mods, removed when dropped.
struct Mods(PathBuf);

impl Mods {
    fn new(name: &str) -> Mods {
        let dir = std::env::temp_dir().join(format!("kjk-same-as-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Mods(dir)
    }

    /// Writes `text` to `rel`, whose first part is the mod's folder.
    fn put(&self, rel: &str, text: &str) {
        let path = self.0.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// Gives the mod `name` a `mod.toml`, and a file of every kind for the
    /// module `ship`.
    fn ship(&self, name: &str) {
        self.put(
            &format!("{name}/mod.toml"),
            &format!(
                "[mod]\nid = \"{name}\"\nname = \"{name}\"\nversion = \"0.1.0\"\ngame = \"k1\"\n\
                 engine_api = \"0.4\"\nredistributable = false\n\n[capabilities]\nlighting = true\n"
            ),
        );
        self.put(&format!("{name}/bakes/ship/room_lm0.klm"), "light");
        self.put(&format!("{name}/lights/ship.toml"), "# the ship's lamps\n");
        self.put(&format!("{name}/looks/ship.toml"), "env_strength = 0.5\n");
        self.put(&format!("{name}/env/ship.png"), "picture");
        self.put(&format!("{name}/env/ship.toml"), "lit_hits = 1.0\n");
    }

    fn pack(&self, name: &str) -> PathBuf {
        let packed = self.0.join(format!("{name}.kjkmod"));
        let bytes = KjkmArchive::pack_dir(&self.0.join(name), Compression::Store).unwrap();
        std::fs::write(&packed, bytes).unwrap();
        packed
    }

    fn sources(&self, names: &[&str]) -> Vec<ModSource> {
        names
            .iter()
            .map(|name| ModSource::Dir(self.0.join(name)))
            .collect()
    }
}

impl Drop for Mods {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The level data of a profile with the mods at `paths`, in load order.
fn level_data(paths: &[&Path]) -> LevelData {
    let mut text = String::from(
        "schema_version = 1\nname = \"test\"\ngame = \"k1\"\n\n[[layers]]\nname = \"base\"\nkind = \"install\"\nenabled = true\n",
    );
    for (number, path) in paths.iter().enumerate() {
        let kind = if path.is_dir() {
            "mod_folder"
        } else {
            "kjkmod"
        };
        text += &format!(
            "\n[[layers]]\nname = \"mod{number}\"\nkind = \"{kind}\"\npath = '{}'\nenabled = true\n",
            path.display()
        );
    }
    let profile = Profile::from_toml(&text).unwrap();
    let loaded = LoadedProfile::from_profile(profile, None).unwrap();
    LevelData::from_profile(&loaded.solved_mods, &loaded.sources, None).unwrap()
}

/// A module named in `same_as.toml` takes the bake, the light file, the look
/// and the surroundings of the other module, from a mod folder and from a
/// packed mod. A module that no line names takes none.
#[test]
fn a_module_uses_the_files_of_another() {
    let mods = Mods::new("uses");
    mods.ship("hawk");
    mods.put("hawk/same_as.toml", "Escape = \"SHIP\"\n");
    for path in [mods.0.join("hawk"), mods.pack("hawk")] {
        let level_data = level_data(&[&path]);
        assert_eq!(level_data.notes, Vec::<String>::new());
        assert!(level_data.shares_bake("ESCAPE"), "{}", path.display());
        assert!(!level_data.shares_bake("ship"));
        let bake = level_data.bake("escape").expect("the ship's bake");
        assert_eq!(bake.label(), level_data.bake("ship").unwrap().label());
        let area = AreaData::load(&level_data, "escape");
        assert_eq!(area.light_file(), Some("# the ship's lamps\n"));
        assert!(area.look().is_some());
        assert_eq!(area.surroundings_file().unwrap().path, "env/ship.png");
        assert_eq!(area.probes_file().unwrap().path, "env/ship.toml");

        assert!(level_data.bake("other").is_none());
        let other = AreaData::load(&level_data, "other");
        assert!(other.light_file().is_none() && other.look().is_none());
    }
}

/// A file of the module's own is taken before the shared one, also when a mod
/// earlier in the load order has it. The other files are still shared.
#[test]
fn a_module_s_own_files_win() {
    let mods = Mods::new("own");
    mods.ship("first");
    mods.put("first/bakes/escape/room_lm0.klm", "own light");
    mods.put("first/lights/escape.toml", "# its own lamps\n");
    mods.ship("hawk");
    mods.put("hawk/same_as.toml", "escape = \"ship\"\n");
    let level_data = level_data(&[&mods.0.join("first"), &mods.0.join("hawk")]);
    assert!(!level_data.shares_bake("escape"));
    assert_eq!(
        level_data
            .bake("escape")
            .unwrap()
            .read_text("room_lm0.klm")
            .as_deref(),
        Some("own light")
    );
    let area = AreaData::load(&level_data, "escape");
    assert_eq!(area.light_file(), Some("# its own lamps\n"));
    assert_eq!(area.surroundings_file().unwrap().path, "env/ship.png");
}

/// The list of materials of the other module is taken from whichever mod has
/// it, and the module's own list wins over it.
#[test]
fn the_list_of_materials_is_shared() {
    let list = |name: &str| {
        format!(
            "[[built]]\nname = \"{name}\"\ntextures = [\"{name}\"]\n\n[built.paint]\npicture = \"paint.png\"\npbr = \"paint_pbr.png\"\ntile_m = 1.0\n"
        )
    };
    let mods = Mods::new("materials");
    mods.ship("hawk");
    mods.put("hawk/same_as.toml", "escape = \"ship\"\n");
    mods.put("materials/surface/ship.materials.toml", &list("steel"));
    // LevelData has private fields, so it cannot be built with `..Default::default()`.
    #[allow(clippy::field_reassign_with_default)]
    let level_data = {
        let mut level_data = LevelData::default();
        level_data.mods = mods.sources(&["hawk", "materials"]);
        level_data.same_as = SameAs::read(&level_data.mods).0;
        level_data
    };
    let names = |module: &str| -> Vec<String> {
        let built = AreaData::load(&level_data, module).built().unwrap();
        built.into_iter().map(|built| built.name).collect()
    };
    assert_eq!(names("escape"), ["steel"]);
    assert_eq!(names("other"), Vec::<String>::new());
    mods.put("hawk/surface/escape.materials.toml", &list("rust"));
    assert_eq!(names("escape"), ["rust"]);
    assert_eq!(names("ship"), ["steel"]);
}

/// A line that names a module without files, the module itself or a module
/// that uses another's files is left out, and a message says why. The other
/// lines stay. A file that does not read shares nothing, and a later mod's
/// line replaces an earlier one's.
#[test]
fn a_line_that_leads_nowhere_is_left_out() {
    let mods = Mods::new("wrong");
    mods.ship("hawk");
    mods.put(
        "hawk/same_as.toml",
        "good = \"ship\"\nlost = \"shpi\"\nitself = \"itself\"\na = \"b\"\nb = \"a\"\nfar = \"good\"\nlater = \"shpi\"\n",
    );
    mods.put("fix/same_as.toml", "later = \"ship\"\n");
    mods.put("broken/same_as.toml", "good = [\n");
    let (same_as, wrong) = SameAs::read(&mods.sources(&["hawk", "fix", "broken"]));
    assert_eq!(
        same_as.iter().collect::<Vec<_>>(),
        [("good", "ship"), ("later", "ship")]
    );
    let said = |words: &[&str]| {
        wrong
            .iter()
            .any(|line| words.iter().all(|word| line.contains(word)))
    };
    assert!(said(&["broken", "does not read"]), "{wrong:#?}");
    assert!(
        said(&["lost = \"shpi\"", "no mod has a file for shpi"]),
        "{wrong:#?}"
    );
    assert!(
        said(&["itself = \"itself\"", "its own files"]),
        "{wrong:#?}"
    );
    assert!(
        said(&["a = \"b\"", "b itself uses the files of a"]),
        "{wrong:#?}"
    );
    assert!(
        said(&["b = \"a\"", "a itself uses the files of b"]),
        "{wrong:#?}"
    );
    assert!(
        said(&["far = \"good\"", "good itself uses the files of ship"]),
        "{wrong:#?}"
    );
    assert_eq!(wrong.len(), 6, "{wrong:#?}");
}

/// The game takes another area's baked light only where a room's triangles
/// are the same, and only for an object that stands in the same place
/// (`kjk_game::viewer::bake_probes`, `shared_probes`).
#[test]
fn shared_light_fits_the_rooms_and_objects() {
    approved_tests::init_stage_plugins();
    for (name, result) in kjk_game::viewer::bake_probes::shared_probes() {
        assert!(result.is_ok(), "{name}: {result:?}");
    }
}
