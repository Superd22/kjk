//! An area's remaster data: the file of each remaster system that belongs
//! to one area, read from the profile's mods.
//!
//! The systems are the flora (`flora/<area>.toml` and its sheet of plant
//! pictures), the look (`looks/<area>.toml` and the picture of the area's
//! surroundings, `env/<area>.png`), the light file (`lights/<area>.toml`)
//! the replacements of rooms and models (`rooms/<room>.glb` and
//! `models/<model>.glb`), and the rock walls with their baked shapes
//! (`surface/materials.toml`, `surface/shapes/<area>.bin`). For each file the latest mod in the load order
//! that has one wins. An area without any of them is drawn as kjk main
//! draws it.
//!
//! Callers use two calls. `AreaData::load` reads every system's files for
//! the area when the area loads. `AreaData::reload` reads them again while
//! kjk runs, keeps what changed and says which systems changed
//! (`Changed`). Each caller then applies the change: kjk Studio's agent
//! link, the perf server and, later, a file watcher in the game.
//!
//! Each system is one part of the module (`Part`). A part reads its own
//! files and gives a print of them, and a reload compares the prints. A
//! new system, such as the rocks, is a new part, and the two calls stay as
//! they are.
use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use record::ModSource;
use crate::level_data::{LevelData, ModFileRef};
use crate::look_file::Look;
/// A remaster system whose files the area data holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum System {
    Flora,
    Look,
    Lights,
    Replacements,
    Ground,
    Walls,
}
impl System {
    /// Its name, as the reload commands answer it.
    pub fn name(self) -> &'static str {
        todo!()
    }
}
/// The systems whose files changed in a reload (`AreaData::reload`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changed(Vec<System>);
impl Changed {
    /// Whether no system changed.
    pub fn is_empty(&self) -> bool {
        todo!()
    }
    /// Whether `system` changed.
    pub fn has(&self, system: System) -> bool {
        todo!()
    }
    /// Whether the flora changed and no other system did.
    pub fn only_flora(&self) -> bool {
        todo!()
    }
    /// The systems that changed, in a fixed order.
    pub fn systems(&self) -> &[System] {
        todo!()
    }
    /// The names of the systems that changed, joined by commas, or
    /// "nothing".
    pub fn names(&self) -> String {
        todo!()
    }
}
/// An area's remaster data, read from the profile's mods.
#[derive(Clone, Default)]
pub struct AreaData {
    /// The area's name in lower case.
    area: String,
    /// The profile's mods, in load order.
    mods: Arc<[ModSource]>,
    flora: FloraPart,
    look: LookPart,
    lights: LightsPart,
    replacements: ReplacementsPart,
    ground: GroundPart,
    walls: WallsPart,
}
impl AreaData {
    /// Reads the files of every remaster system for area `area` from the
    /// mods of `level_data`'s profile.
    pub fn load(level_data: &LevelData, area: &str) -> AreaData {
        todo!()
    }
    /// Reads the files again, keeps the systems whose files changed, and
    /// says which they are.
    pub fn reload(&mut self) -> Changed {
        todo!()
    }
    /// The area's name in lower case.
    pub fn area(&self) -> &str {
        todo!()
    }
    /// The area's flora at the Grass Density setting `density` (1 Normal, 2
    /// Dense, 4 Very Dense), or none when it has no flora file. A file that
    /// does not read is logged, and the area draws KOTOR's own grass.
    pub fn flora(&self, density: f32) -> Option<crate::flora::Flora> {
        todo!()
    }
    /// The area's look file (`look_file`), when it has one that parses.
    pub fn look(&self) -> Option<Arc<Look>> {
        todo!()
    }
    /// The picture of the area's surroundings (`surroundings`), when a mod
    /// has one.
    pub fn surroundings_file(&self) -> Option<&ModFileRef> {
        todo!()
    }
    /// The text of the area's light file (`fitted_lights`), when a mod has
    /// one.
    pub fn light_file(&self) -> Option<&str> {
        todo!()
    }
    /// Whether a mod has a ground file for the area (`ground`).
    pub fn has_ground(&self) -> bool {
        todo!()
    }
    /// The area's ground file (`ground`), or none when no mod has one. A
    /// file that does not read is logged, and the area's floors draw as
    /// before.
    pub fn ground(&self) -> Option<crate::ground::Ground> {
        todo!()
    }
    /// The rock walls (`surface_walls`): the first rock of the latest mod's
    /// material file, with its pictures, or none when no mod has one. A file
    /// that does not read is logged, and the walls draw as before.
    pub fn walls(&self) -> Option<Arc<crate::surface_walls::AreaWalls>> {
        todo!()
    }
    /// The rock of the walls (`surface_walls`): the first rock of the latest
    /// mod's material file, without its pictures, or none when no mod has
    /// one.
    pub fn rock(&self) -> Result<Option<crate::surface_walls::Rock>, String> {
        todo!()
    }
    /// The area's bake of its rock walls' shapes (`wall_bake`), in the latest
    /// mod folder that has one.
    pub fn wall_bake_file(&self) -> Option<&Path> {
        todo!()
    }
    /// The file that replaces room (`is_room`) or model `name`
    /// (`replacement`), when a mod has one.
    pub fn replacement_file(&self, name: &str, is_room: bool) -> Option<&ModFileRef> {
        todo!()
    }
}
/// One system's files for an area: read from the mods, with a print of
/// what was read.
trait Part: Sized {
    const SYSTEM: System;
    fn read(mods: &[ModSource], area: &str) -> Self;
    fn print(&self) -> u64;
}
/// Reads `part` again into its place, and notes its system in `changed`
/// when its files changed.
fn renew<P: Part>(
    part: &mut P,
    mods: &[ModSource],
    area: &str,
    changed: &mut Vec<System>,
) {
    todo!()
}
/// The latest of `mods` that holds `folder/<area>.<ext>`, with that file.
fn latest_file(
    mods: &[ModSource],
    folder: &str,
    area: &str,
    ext: &str,
) -> Option<ModFileRef> {
    todo!()
}
/// The text of `file`, or why it does not read.
fn text_of(file: &ModFileRef) -> Result<String, String> {
    todo!()
}
/// A print of a file by its place, size and time: for pictures and models,
/// which are too big to read for a print.
fn stamp(file: &ModFileRef, hasher: &mut DefaultHasher) {
    todo!()
}
/// A print of a file on disk by its place, size and time.
fn stamp_path(path: &Path, hasher: &mut DefaultHasher) {
    todo!()
}
/// The flora file (`flora`): `flora/<area>.toml`, or its test variant
/// `flora/<area>.<variant>.toml` when `KJK_FLORA_VARIANT` names one, in the
/// latest mod folder that has one. A flora file names its sheet of plant
/// pictures by a path inside its mod, so only a mod folder on disk is
/// read. A packed mod's flora is not read yet.
#[derive(Clone, Default)]
struct FloraPart {
    /// The mod folder and the file.
    file: Option<(PathBuf, PathBuf)>,
    print: u64,
}
impl Part for FloraPart {
    const SYSTEM: System = System::Flora;
    fn read(mods: &[ModSource], area: &str) -> FloraPart {
        todo!()
    }
    fn print(&self) -> u64 {
        todo!()
    }
}
/// The ground file (`ground`): `ground/<area>.toml` in the latest mod
/// folder that has one. Its layers name pictures inside their mod, so only a
/// mod folder on disk is read.
#[derive(Clone, Default)]
struct GroundPart {
    file: Option<PathBuf>,
    print: u64,
}
impl Part for GroundPart {
    const SYSTEM: System = System::Ground;
    fn read(mods: &[ModSource], area: &str) -> GroundPart {
        todo!()
    }
    fn print(&self) -> u64 {
        todo!()
    }
}
/// The material file of the rock walls (`surface/materials.toml`,
/// `surface_walls`), game-wide, with the pictures it names, and the area's
/// bake of the walls' shapes (`surface/shapes/<area>.bin`, `wall_bake`).
#[derive(Clone, Default)]
struct WallsPart {
    file: Option<PathBuf>,
    bake: Option<PathBuf>,
    print: u64,
}
impl Part for WallsPart {
    const SYSTEM: System = System::Walls;
    fn read(mods: &[ModSource], area: &str) -> WallsPart {
        todo!()
    }
    fn print(&self) -> u64 {
        todo!()
    }
}
/// The look file (`looks/<area>.toml`, `look_file`) and the picture of the
/// area's surroundings (`env/<area>.png`, `surroundings`), which the look
/// file tunes.
#[derive(Clone, Default)]
struct LookPart {
    look: Option<Arc<Look>>,
    surroundings: Option<ModFileRef>,
    print: u64,
}
impl Part for LookPart {
    const SYSTEM: System = System::Look;
    fn read(mods: &[ModSource], area: &str) -> LookPart {
        todo!()
    }
    fn print(&self) -> u64 {
        todo!()
    }
}
/// The light file (`lights/<area>.toml`, `fitted_lights`).
#[derive(Clone, Default)]
struct LightsPart {
    text: Option<String>,
    print: u64,
}
impl Part for LightsPart {
    const SYSTEM: System = System::Lights;
    fn read(mods: &[ModSource], area: &str) -> LightsPart {
        todo!()
    }
    fn print(&self) -> u64 {
        todo!()
    }
}
/// The replacements of rooms and models (`rooms/<room>.glb` and
/// `models/<model>.glb`, `replacement`), keyed by that path in lower case.
/// A model may stand in any area, so every replacement of the mods is held.
#[derive(Clone, Default)]
struct ReplacementsPart {
    files: BTreeMap<String, ModFileRef>,
    print: u64,
}
impl Part for ReplacementsPart {
    const SYSTEM: System = System::Replacements;
    fn read(mods: &[ModSource], _area: &str) -> ReplacementsPart {
        todo!()
    }
    fn print(&self) -> u64 {
        todo!()
    }
}
