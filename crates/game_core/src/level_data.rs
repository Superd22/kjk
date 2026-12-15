//! Per-install level data loaded from a profile's mods (`areas/`, `maps/`,
//! `lighting/`, `bakes/` and `ja/cuts/`), keyed by lowercase module or cut
//! name (plan sections 5.6, 5.8, 5.9 and 5.10).
//!
//! Nothing here lives in a global. `installs::open_with_profile_in_store`
//! builds one [`LevelData`] value per opened install from the profile's
//! layers through [`record::ModSource`], and stores it on the `Install` behind
//! an `Arc`. Every runtime reader takes its data from there.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use level_data::area::{AreaFile, Prop};
use level_data::cut::CutFile;
use level_data::kinds::{KindsFile, LightKind};
use level_data::map::MapFile;
use level_data::{Change, LevelPath};
use record::{ModSource, ModSources, SolvedMod};
use vfs::kjkm::{KjkmArchive, MAX_ENTRY_UNCOMPRESSED};
use vfs::{DirIndex, Game};
/// Where a level's baked lightmaps and bake metadata live: either a folder on
/// disk (a mod folder's `bakes/<module>/`, a `--bake <folder>` override, or
/// the official lighting download) or a path prefix inside an opened `.kjkmod`
/// archive. A packed bake is never unpacked to disk.
#[derive(Clone, Debug)]
pub enum BakeSource {
    Dir(PathBuf),
    Archive {
        archive: Arc<KjkmArchive>,
        /// Lowercase prefix without trailing slash, such as `bakes/danm13`.
        prefix: String,
    },
}
impl BakeSource {
    /// Constructs a [`BakeSource`] for `module` inside `source` (`bakes/<module>`).
    /// On a directory source, matches the module subdirectory case-insensitively
    /// so mixed-case folders like `bakes/DanM13/` open on case-sensitive filesystems.
    pub fn from_mod_source(source: &ModSource, module: &str) -> Self {
        todo!()
    }
    /// A readable description of this source for log lines.
    pub fn label(&self) -> String {
        todo!()
    }
    /// The folder on disk when this source is backed by a directory, or `None`
    /// for an archive.
    pub fn dir_path(&self) -> Option<&Path> {
        todo!()
    }
    /// Lists every file directly inside this bake source (no subdirectories),
    /// returning lowercase file names in deterministic sorted order.
    pub fn list_files(&self) -> Vec<String> {
        todo!()
    }
    /// Reads the bytes of `file` (a file name directly inside this bake,
    /// matched without case), or `None` when absent or unreadable.
    pub fn read(&self, file: &str) -> Option<Vec<u8>> {
        todo!()
    }
    /// Reads `file` as UTF-8 text, or `None` when absent or not valid UTF-8.
    pub fn read_text(&self, file: &str) -> Option<String> {
        todo!()
    }
    /// Whether `file` exists directly inside this bake source.
    pub fn has(&self, file: &str) -> bool {
        todo!()
    }
    /// Whether this bake source contains at least one lightmap picture
    /// (`.klm` or `.png` other than `.dir.png`).
    pub fn has_lightmaps(&self) -> bool {
        todo!()
    }
}
/// A file inside one of the profile's mods: its mod and its path there.
#[derive(Clone, Debug)]
pub struct ModFileRef {
    pub source: ModSource,
    pub path: String,
}
impl ModFileRef {
    /// The file's bytes, read with a packed mod's limit for one entry.
    pub fn read(&self) -> Result<Vec<u8>, String> {
        todo!()
    }
    /// When the file last changed, for a file on disk.
    pub fn modified(&self) -> Option<std::time::SystemTime> {
        todo!()
    }
    /// Where the file is, for the log.
    pub fn label(&self) -> String {
        todo!()
    }
}
/// Merged Studio level data for one opened install.
#[derive(Clone, Default)]
pub struct LevelData {
    /// Merged `areas/<module>.toml` files, keyed by lowercase module name.
    pub areas: BTreeMap<String, AreaFile>,
    /// Merged `maps/<module>.toml` recipes, keyed by lowercase module name.
    pub maps: BTreeMap<String, MapFile>,
    /// Merged `ja/cuts/<stem>.toml` cut files, keyed by lowercase cut stem.
    pub cuts: BTreeMap<String, CutFile>,
    /// Merged `lighting/kinds.toml` entries in load order.
    pub kinds: Vec<LightKind>,
    /// Latest mod's kept bake for each module (`bakes/<module>/`), keyed by
    /// lowercase module name.
    pub bakes: BTreeMap<String, BakeSource>,
    /// Entries, maps, cuts or bakes replaced or removed across mods during
    /// merging.
    pub changes: Vec<Change>,
    /// World-space collision triangles of solid Jedi Academy props per module
    /// (lowercase), built once from the explicit Jedi Academy install.
    pub ja_prop_triangles: BTreeMap<String, Vec<[[f32; 3]; 3]>>,
    /// Per-module digest of solid Jedi Academy prop collision meshes, hashed
    /// into `areas_sim`.
    ja_prop_mesh_digests: BTreeMap<String, [u8; 32]>,
    /// Verified installed BLAKE3 digests of Jedi Academy `.bsp` levels
    /// referenced by `maps` (keyed by normalized level path).
    ja_level_digests: BTreeMap<String, String>,
    /// Lazy resource provider serving `maps` and `cuts` for this install,
    /// attached by `game::installs` when `maps` is non-empty.
    map_provider: Option<Arc<map_build::MapProvider>>,
    /// Diagnostics noted while reading solid Jedi Academy prop meshes.
    pub notes: Vec<String>,
    /// The profile's mods, in load order, which the remaster systems read
    /// their files from (`area_data`).
    pub mods: Vec<ModSource>,
    /// Explicit Jedi Academy install supplied when opening this install.
    ja_install: Option<vfs::Install>,
    /// Lazily opened `JaStack` for `ja_install`, cached for the install's
    /// lifetime so area loads never re-index Jedi Academy (finding 61).
    ja_stack: Arc<OnceLock<Result<Arc<vfs::ja::JaStack>, String>>>,
}
impl LevelData {
    /// Builds merged [`LevelData`] from the profile's solved mods in load
    /// order, reading every file through [`ModSource`]. `ja` is the explicit
    /// Jedi Academy install, never read from a global.
    ///
    /// Refuses the profile with a message naming the mod if any active mod
    /// declares `ja_assets` (or uses a Jedi Academy prop or effect) when `ja`
    /// is `None` (decision D25).
    pub fn from_profile(
        solved_mods: &[SolvedMod],
        sources: &ModSources,
        ja: Option<&vfs::Install>,
    ) -> Result<Self, String> {
        todo!()
    }
    /// Reads solid Jedi Academy prop collision triangles once, deduplicating
    /// MD3 parses by lowercase path and recording each module's prop mesh
    /// digest for `areas_sim`.
    fn build_solid_ja_prop_collision(&mut self) -> Result<(), String> {
        todo!()
    }
    /// Lazily opens and caches the Jedi Academy [`vfs::ja::JaStack`] from the
    /// explicit Jedi Academy install supplied to this [`LevelData`].
    pub fn ja_stack(&self) -> Result<Arc<vfs::ja::JaStack>, String> {
        todo!()
    }
    /// Returns the cached Jedi Academy [`vfs::ja::JaStack`] if it was already
    /// opened, without triggering a new scan of the Jedi Academy install.
    pub fn ja_stack_if_loaded(&self) -> Option<Arc<vfs::ja::JaStack>> {
        todo!()
    }
    /// Attaches the lazy [`map_build::MapProvider`] created for this install's
    /// map recipes and cuts.
    pub fn set_map_provider(&mut self, provider: Arc<map_build::MapProvider>) {
        todo!()
    }
    /// The lazy [`map_build::MapProvider`] serving this install's recipe maps,
    /// if the profile defines any `maps/<module>.toml`.
    pub fn map_provider(&self) -> Option<&Arc<map_build::MapProvider>> {
        todo!()
    }
    /// Merged area additions for `module` (looked up by lowercase module name).
    pub fn area(&self, module: &str) -> Option<&AreaFile> {
        todo!()
    }
    /// Merged map recipe for `module` (looked up by lowercase module name).
    pub fn map(&self, module: &str) -> Option<&MapFile> {
        todo!()
    }
    /// Merged Jedi Academy cut file for `stem` (looked up by lowercase file stem).
    pub fn cut(&self, stem: &str) -> Option<&CutFile> {
        todo!()
    }
    /// Latest mod's kept bake for `module` (looked up by lowercase module name).
    pub fn bake(&self, module: &str) -> Option<&BakeSource> {
        todo!()
    }
    /// World-space collision triangles of solid Jedi Academy props for `module`.
    pub fn ja_prop_triangles(&self, module: &str) -> &[[[f32; 3]; 3]] {
        todo!()
    }
    /// Digest of the simulation part of all merged maps (`maps_sim`, domain
    /// tag `kjk-maps-sim-v1`), covering every map recipe without its sky,
    /// every referenced Jedi Academy cut, and every installed Jedi Academy
    /// `.bsp` digest. Returns `None` when the profile defines no maps.
    pub fn maps_sim_digest(&self) -> Option<[u8; 32]> {
        todo!()
    }
    /// Digest of visual map data (`ja_sky` and cut files) for
    /// `full_profile_digest`, so changing a map's sky invalidates local visual
    /// caches without affecting `sim_profile_digest`. Returns `None` when the
    /// profile has neither maps nor cuts.
    pub fn maps_visual_digest(&self) -> Option<[u8; 32]> {
        todo!()
    }
    /// Digest of the simulation part of all merged area files (`areas_sim`),
    /// including the collision meshes of solid Jedi Academy props as read from
    /// the player's Jedi Academy install. Returns `None` when no area has any
    /// simulation-affecting entries, so profiles without Studio sim data keep
    /// their existing `sim_profile_digest`.
    pub fn areas_sim_digest(&self) -> Option<[u8; 32]> {
        todo!()
    }
    /// Digest of merged light kinds for the fitted-light cache key
    /// (`fitted-lights-v3`), or `None` when no mod changed any kind.
    pub fn kinds_digest(&self) -> Option<[u8; 32]> {
        todo!()
    }
    /// Digest of only the lighting fields of `module`'s merged area file, for
    /// `fitted-lights-v3`.
    pub fn area_lighting_digest(&self, module: &str) -> Option<[u8; 32]> {
        todo!()
    }
    /// Whether `module` has any mod-placed lights or lamps, or `own_lights = true`
    /// (decision D23).
    pub fn has_mod_lights(&self, module: &str) -> bool {
        todo!()
    }
}
/// Transforms a solid Jedi Academy prop's MD3 surface triangles into world
/// space using portable trigonometry (`collision::trig::sin_cos_deg`) and
/// `collision::UNIT`. Surfaces named `tag_*` carry no geometry and are skipped.
/// Winding is flipped from Quake 3 clockwise to counter-clockwise so normals
/// face outward.
pub fn prop_md3_triangles(prop: &Prop, md3: &fmt_ja::md3::Md3) -> Vec<[[f32; 3]; 3]> {
    todo!()
}
