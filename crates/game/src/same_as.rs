//! Modules that show the same rooms and use the files of one of them
//! (`same_as.toml` in a mod's folder).
//!
//! The games show one place in several modules. The inside of the Ebon Hawk
//! is in eleven modules of KOTOR, with the same room models in the same
//! places. One line for each module names the module that has the files:
//!
//! ```toml
//! ebo_m40aa = "ebo_m12aa"
//! ebo_m41aa = "ebo_m12aa"
//! ```
//!
//! `ebo_m40aa` then takes these files of `ebo_m12aa`, from whichever mod has
//! them:
//!
//! - its baked light, `bakes/<module>/`,
//! - its light file, `lights/<module>.toml`,
//! - its look file, `looks/<module>.toml`,
//! - its surroundings, `env/<module>.png` and `env/<module>.toml`,
//! - its list of materials, `surface/<module>.materials.toml`.
//!
//! A file that any mod has for `ebo_m40aa` itself is taken before the shared
//! one. The shared light is compared with the module's own rooms and
//! placeables, one by one, as every bake is (`bake_fingerprint::fit`).
//!
//! When two mods name the same module, the later mod's line counts. The
//! module that a line names has to have files of its own, so a line never
//! leads to another line.

use std::collections::{BTreeMap, BTreeSet};

use record::ModSource;

/// The file, directly in a mod's folder.
pub const FILE: &str = "same_as.toml";

/// The most bytes that `FILE` may have.
const MOST_BYTES: u64 = 1024 * 1024;

/// The folders whose files a module may take from another.
const FOLDERS: [&str; 5] = ["bakes", "lights", "looks", "env", "surface"];

/// For each module that uses another module's files, that other module. The
/// names are in lower case.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SameAs(BTreeMap<String, String>);

impl SameAs {
    /// Reads `FILE` of each of `mods`, which are in load order. Beside it,
    /// what is wrong with the lines that are left out.
    pub fn read(mods: &[ModSource]) -> (SameAs, Vec<String>) {
        let (mut lines, mut wrong) = (BTreeMap::new(), Vec::new());
        for source in mods {
            match read_one(source) {
                Ok(read) => lines.extend(read),
                Err(why) => wrong.push(why),
            }
        }
        let held = match lines.is_empty() {
            true => BTreeSet::new(),
            false => modules_with_files(mods),
        };
        let mut kept = BTreeMap::new();
        for (module, other) in &lines {
            let problem = if module == other {
                "a module cannot use its own files".to_string()
            } else if let Some(next) = lines.get(other) {
                format!(
                    "{other} itself uses the files of {next}. Name the module that has the files"
                )
            } else if !held.contains(other) {
                format!(
                    "no mod has a file for {other} in {}",
                    FOLDERS.join("/, ") + "/"
                )
            } else {
                kept.insert(module.clone(), other.clone());
                continue;
            };
            wrong.push(format!(
                "{FILE}: the line {module} = \"{other}\" is left out, because {problem}"
            ));
        }
        (SameAs(kept), wrong)
    }

    /// The module whose files `module` uses, when a mod names one.
    pub fn of(&self, module: &str) -> Option<&str> {
        self.0
            .get(&module.trim().to_ascii_lowercase())
            .map(String::as_str)
    }

    /// Each module that uses another's files, with that other module.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0
            .iter()
            .map(|(module, other)| (module.as_str(), other.as_str()))
    }
}

/// The lines of one mod's `FILE`. None when it has no such file.
fn read_one(source: &ModSource) -> Result<BTreeMap<String, String>, String> {
    let (there, place) = match source {
        ModSource::Dir(root) => (
            root.join(FILE).is_file(),
            root.join(FILE).display().to_string(),
        ),
        ModSource::Archive(archive) => (archive.contains(FILE), format!("{FILE} in a packed mod")),
    };
    if !there {
        return Ok(BTreeMap::new());
    }
    let lines: BTreeMap<String, String> = source
        .read_to_string(FILE, MOST_BYTES)
        .and_then(|text| toml::from_str(&text).map_err(|why| why.to_string()))
        .map_err(|why| format!("{place} does not read, so it shares no files: {why}"))?;
    Ok((lines.into_iter())
        .map(|(module, other)| {
            (
                module.trim().to_ascii_lowercase(),
                other.trim().to_ascii_lowercase(),
            )
        })
        .collect())
}

/// Every module that a file in `FOLDERS` of `mods` is named after.
fn modules_with_files(mods: &[ModSource]) -> BTreeSet<String> {
    let files = (mods.iter()).flat_map(|source| {
        FOLDERS.map(|folder| source.list_subdir(folder, "").unwrap_or(Vec::new()))
    });
    files
        .flatten()
        .filter_map(|path| {
            let name = path.split('/').nth(1)?;
            Some(name.split('.').next()?.to_ascii_lowercase())
        })
        .collect()
}
