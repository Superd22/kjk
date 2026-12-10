//! Each seat's head record (`head_live::record`) in a session, and the
//! cache of built heads.
//!
//! The record of a character made in the designer goes into its seat's save
//! section (`sim::sections`, id `kjk:head`) when the session starts
//! (`persona::start`), so a save keeps it and a load brings it back. The
//! section is lobby-level (`KIND`): the host sends it to each player who
//! joins and again when it changes, the co-op lobby sends it to its guests
//! with the chosen save before the game starts, and a player keeps what it
//! receives (`Heads`), as the owner of the section's kind
//! (`save_sections::OwnSection`). A guest's head is therefore looked for or
//! built while the lobby gathers.
//!
//! The cache of built heads is the folder `heads` in kjk's own folder, not
//! the system's temporary folder, so that clean-up tools do not empty it.
//! It holds one bake per record key (`Record::key`, `head_live::bake`).
//! When a seat's record arrives, the game uses the cached head when there is
//! one, and otherwise builds the head from the record with the current head
//! data, paints it and caches it, on a thread of its own. A head rebuilt
//! with newer head data than its record names takes that data's version, so
//! the next save names it and the next load finds it. When the game starts,
//! it deletes the cached heads that no save on this machine uses. A head
//! deleted by mistake is built again from its record.
//!
//! A seat whose head is cached wears it in play: its body is dressed with
//! the cached head in place of its KOTOR head (`play::Wear::our_head`,
//! `our_head::put_on_baked`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};

use bevy::prelude::*;
use head_live::bake::Bake;

use crate::save_sections::OwnSection;
use head_live::record::{Record, SECTION};
use sim::Seat;
use sim::sections::{Kind, Net, Section};

/// The cache's folder in kjk's folder.
const CACHE: &str = "heads";

/// The head record's section: shared with every player, and sent with the
/// co-op lobby so that guests build the head before the game starts.
pub const KIND: Kind = Kind {
    id: SECTION,
    net: Net::Lobby,
};

/// The save section that holds `record` for `seat`.
pub fn section(seat: Seat, record: &Record) -> Section {
    KIND.section(Some(seat), record.encode())
}

/// The head record a section holds, when it is a head section that reads.
pub fn of(section: &Section) -> Option<(Seat, Record)> {
    (section.id == SECTION).then_some(())?;
    let seat = section.seat?;
    Record::decode(&section.data)
        .inspect_err(|why| warn!(target: "heads", seat = seat.0, %why, "a head record does not read"))
        .ok()
        .map(|record| (seat, record))
}

/// The cache's folder: `KJK_HEADS`, else `heads` in kjk's folder.
pub fn cache_folder() -> Option<PathBuf> {
    let var = |name: &str| std::env::var(name).ok();
    var("KJK_HEADS")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| store::kjk_folder(var).map(|folder| folder.join(CACHE)))
}

/// Where the head built from `record` is cached.
pub fn cached_at(cache: &Path, record: &Record) -> PathBuf {
    cache.join(record.key())
}

/// The folder of seat `seat`'s cached head, when `sections` hold a record
/// for the seat and the cache holds its head. A head not cached yet is
/// built by `Heads`, and the wardrobe dresses the seat in it once it is
/// (`Heads::baked`).
pub fn baked(sections: &sim::sections::Sections, seat: Seat) -> Option<PathBuf> {
    let (_, record) = of(sections.get(SECTION, Some(seat))?)?;
    let folder = cached_at(&cache_folder()?, &record);
    Bake::record_in(&folder).is_ok().then_some(folder)
}

/// What the cache did for a seat's record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The cached head was found.
    Found,
    /// No cached head was found, and the head was built and cached. Its
    /// record names the head data it was built with.
    Built(Record),
    /// The head could not be built: the record stays, and the character
    /// shows the KOTOR head its appearance names.
    Failed(String),
}

/// The head in the cache for `record`, built and cached by `build` when it
/// is missing or does not read. The bake goes into the folder of the record
/// it was built from with the current head data.
pub fn cached_or_built(
    cache: &Path,
    record: &Record,
    build: impl FnOnce(&Record) -> Result<Bake, String>,
) -> Outcome {
    let folder = cached_at(cache, record);
    match Bake::record_in(&folder) {
        Ok(_) => Outcome::Found,
        Err(missing) => {
            info!(target: "heads", key = %record.key(), %missing, "no cached head: building it");
            let built = match build(record) {
                Ok(bake) => bake,
                Err(why) => return Outcome::Failed(why),
            };
            let folder = cached_at(cache, &built.record);
            match built.write(&folder) {
                Ok(()) => Outcome::Built(built.record),
                Err(why) => Outcome::Failed(why),
            }
        }
    }
}

/// The keys of the heads that the saves in `saves` use, from their head
/// sections. A save whose sections do not read is skipped.
pub fn used_keys(saves: &Path) -> BTreeSet<String> {
    let listing = saves::list(saves);
    let mut keys = BTreeSet::new();
    for (id, _) in &listing.saves {
        let Ok((bytes, _)) = saves::read_bytes(saves, id) else {
            continue;
        };
        let Ok(sections) = sim::Save::sections_of(&bytes) else {
            continue;
        };
        keys.extend(sections.iter().filter_map(of).map(|(_, record)| record.key()));
    }
    keys
}

/// Deletes the cached heads in `cache` whose keys are not in `used`, and
/// those modified after `since` are kept, as a session may have cached them
/// while the clean ran. The keys deleted.
pub fn clean(cache: &Path, used: &BTreeSet<String>, since: std::time::SystemTime) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(cache) else {
        return Vec::new();
    };
    let mut gone = Vec::new();
    for entry in entries.flatten() {
        let Some(key) = entry.file_name().to_str().map(str::to_string) else {
            continue;
        };
        let fresh = (entry.metadata().and_then(|m| m.modified())).is_ok_and(|at| at > since);
        if !entry.path().is_dir() || used.contains(&key) || fresh {
            continue;
        }
        if std::fs::remove_dir_all(entry.path()).is_ok() {
            gone.push(key);
        }
    }
    gone
}

/// The head records of the session, by seat: on the host its world's, on a
/// joined player's machine those the host shared. Each seat's cached head
/// is looked for, or built, as its record arrives.
#[derive(Resource)]
pub struct Heads {
    pub records: BTreeMap<Seat, Record>,
    /// What the cache did for each seat's record, once it is done.
    pub outcomes: BTreeMap<Seat, Outcome>,
    asks: Sender<Ask>,
    /// The cache's answers: the seat, the record it was asked for, and
    /// what it did.
    answers: Mutex<Receiver<(Seat, Record, Outcome)>>,
    /// The records answers renamed since `answers` last gave them.
    renamed: Vec<(Seat, Record)>,
}

/// What the cache's thread is asked: a seat's record, which it answers with an `Outcome`, or the head the designer accepted, which it
/// bakes and does not answer.
enum Ask {
    Seat(Seat, Record),
    Accepted(Record, Option<head_live::paint::Painted>),
}

impl Default for Heads {
    fn default() -> Heads {
        let (asks, asked) = channel::<Ask>();
        let (answer, answers) = channel();
        std::thread::Builder::new()
            .name("head cache".into())
            .spawn(move || cache_thread(&asked, &answer))
            .expect("the head cache's thread starts");
        Heads {
            records: BTreeMap::new(),
            outcomes: BTreeMap::new(),
            asks,
            answers: Mutex::new(answers),
            renamed: Vec::new(),
        }
    }
}

impl Heads {
    /// Seat `seat`'s record is `record` from now on. A new record is looked
    /// for in the cache, or built.
    pub fn set(&mut self, seat: Seat, record: Record) {
        if self.records.get(&seat) == Some(&record) {
            return;
        }
        info!(
            target: "heads",
            seat = seat.0,
            key = %record.key(),
            settings = record.settings.len(),
            start = %record.start,
            data = record.data,
            "head record"
        );
        self.outcomes.remove(&seat);
        self.records.insert(seat, record.clone());
        let _ = self.asks.send(Ask::Seat(seat, record));
    }

    /// Bakes the head the designer accepted, `record`, into the cache, with the designer's paint when it was painted for the record
    /// (`our_head::designer_paint`), so that the first play finds it. The cache's thread takes asks in turn, so a seat's ask for
    /// the same record sent later finds the bake whole.
    pub fn bake_accepted(&self, record: Record) {
        let painted = crate::our_head::designer_paint(&record);
        info!(target: "heads", key = %record.key(), designer_paint = painted.is_some(), "the designer's head is baked");
        let _ = self.asks.send(Ask::Accepted(record, painted));
    }

    /// Seat `seat` has no record any more: the co-op lobby's save changed to
    /// one without it, the lobby ended before the game started, the session
    /// did not start, or a save without it was loaded in place. An answer
    /// the cache still owes for the old record is dropped when it comes, as
    /// the seat holds no record to match it.
    pub fn remove(&mut self, seat: Seat) {
        if self.records.remove(&seat).is_some() {
            info!(target: "heads", seat = seat.0, "head record removed");
        }
        self.outcomes.remove(&seat);
    }

    /// The folder of seat `seat`'s head in the cache, once the cache found
    /// it or built it.
    pub fn baked(&self, seat: Seat) -> Option<PathBuf> {
        match self.outcomes.get(&seat)? {
            Outcome::Found | Outcome::Built(_) => {
                Some(cached_at(&cache_folder()?, self.records.get(&seat)?))
            }
            Outcome::Failed(_) => None,
        }
    }

    /// The folder of the cached head seat `seat` wears, when it wears
    /// `now`: the cache's head once the cache has answered for the seat's
    /// record, and `now` until it has, so a seat dressed at the load with
    /// the head it found is not undressed while the cache looks.
    pub fn worn(&self, seat: Seat, now: Option<&Path>) -> Option<PathBuf> {
        if self.outcomes.contains_key(&seat) {
            self.baked(seat)
        } else {
            now.map(Path::to_path_buf)
        }
    }

    /// Takes the cache's answers into `outcomes`. An answer for a record
    /// the seat no longer holds is dropped. A record renamed by an answer
    /// waits for `answers`.
    fn poll(&mut self) {
        let answers: Vec<(Seat, Record, Outcome)> = self
            .answers
            .lock()
            .map_or_else(|_| Vec::new(), |answers| answers.try_iter().collect());
        self.take(answers);
    }

    fn take(&mut self, answers: Vec<(Seat, Record, Outcome)>) {
        for (seat, asked, outcome) in answers {
            if self.records.get(&seat) != Some(&asked) {
                continue;
            }
            match &outcome {
                Outcome::Found => info!(target: "heads", seat = seat.0, "cached head found"),
                Outcome::Built(record) => {
                    info!(target: "heads", seat = seat.0, key = %record.key(), "head built and cached");
                    if self.records.get(&seat).is_some_and(|held| held != record) {
                        self.records.insert(seat, record.clone());
                        self.renamed.push((seat, record.clone()));
                    }
                }
                Outcome::Failed(why) => {
                    warn!(target: "heads", seat = seat.0, %why, "the head is not built: the character keeps its KOTOR head")
                }
            }
            self.outcomes.insert(seat, outcome);
        }
    }

    /// Takes the cache's answers (`poll`). A head built with newer head data
    /// than its record named gives the record to keep in its place: the
    /// seat and the new record.
    fn answers(&mut self) -> Vec<(Seat, Record)> {
        self.poll();
        let records = &self.records;
        std::mem::take(&mut self.renamed)
            .into_iter()
            .filter(|(seat, record)| records.get(seat) == Some(record))
            .collect()
    }
}

/// Looks for or builds each record asked for, one at a time, until kjk
/// ends. Each record is built from the kit of its starting head
/// (`our_head::kit_of`). The painter is made at the first head that needs
/// building, and made again for each other kit.
fn cache_thread(asks: &Receiver<Ask>, answer: &Sender<(Seat, Record, Outcome)>) {
    let mut painter: Option<(&'static head_live::Kit, head_live::paint::Painter)> = None;
    while let Ok(ask) = asks.recv() {
        let (seat, record, mut designer) = match ask {
            Ask::Seat(seat, record) => (Some(seat), record, None),
            Ask::Accepted(record, painted) => (None, record, painted),
        };
        let Some(cache) = cache_folder() else {
            if let Some(seat) = seat {
                let _ = answer.send((seat, record, Outcome::Failed("no folder for the head cache here".into())));
            }
            continue;
        };
        let started = std::time::Instant::now();
        let outcome = cached_or_built(&cache, &record, |record| {
            let kit = crate::our_head::kit_of(&record.head).ok_or("the head data is not read")?;
            if painter.as_ref().is_none_or(|(painting, _)| !std::ptr::eq(*painting, kit)) {
                painter = Some((kit, head_live::paint::Painter::new(kit, &crate::our_head::folder())?));
            }
            let (_, painter) = painter.as_mut().ok_or("no painter")?;
            if let Some(painted) = designer.take() {
                let values = record.values(&kit.meta);
                let built = crate::our_head::built(kit, &values);
                Bake::dress(record, kit, painter);
                let dark = Bake::dark_skins(kit, &built, painter);
                let record = Record { data: kit.meta.version, ..record.clone() };
                return Ok(Bake { record, built, painted, dark });
            }
            Ok(Bake::build(record, kit, crate::our_head::face_rig_of(&record.head), painter))
        });
        let Some(seat) = seat else {
            match outcome {
                Outcome::Failed(why) => warn!(target: "heads", %why, "the designer's head is not baked"),
                _ => info!(target: "heads", ms = started.elapsed().as_secs_f64() * 1000.0, "the designer's head is in the cache"),
            }
            continue;
        };
        if answer.send((seat, record, outcome)).is_err() {
            return;
        }
    }
}

/// Cleans the cache when the game starts, on a thread of its own: the heads
/// no save on this machine uses are deleted.
fn clean_at_start() {
    let since = std::time::SystemTime::now();
    let (Some(cache), Some(saves)) = (cache_folder(), crate::save_view::folder()) else {
        return;
    };
    let _ = std::thread::Builder::new().name("head cache clean".into()).spawn(move || {
        let used = used_keys(&saves);
        let gone = clean(&cache, &used, since);
        info!(target: "heads", used = used.len(), deleted = gone.len(), "head cache cleaned");
    });
}

/// A head section the host shared: its seat's record from now on.
fn deliver(world: &mut World, section: &Section) {
    if let (Some((seat, record)), Some(mut heads)) = (of(section), world.get_resource_mut::<Heads>()) {
        heads.set(seat, record);
    }
}

fn withdraw(world: &mut World, seat: Option<Seat>) {
    if let (Some(seat), Some(mut heads)) = (seat, world.get_resource_mut::<Heads>()) {
        heads.remove(seat);
    }
}

/// Takes the cache's answers every frame, in the lobby and in play, so
/// that a head built is worn and pictured at once. A record renamed by an
/// answer goes back to the host's world as its seat's section
/// (`save_sections::Revised`), so the next save names the head data.
fn take_answers(mut heads: ResMut<Heads>, mut revised: ResMut<crate::save_sections::Revised>) {
    for (seat, record) in heads.answers() {
        revised.revise(section(seat, &record));
    }
}

pub struct HeadRecordPlugin;

impl Plugin for HeadRecordPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Heads>()
            .init_resource::<crate::save_sections::Revised>()
            .own_section(KIND, deliver, withdraw)
            .add_systems(Startup, clean_at_start)
            .add_systems(PreUpdate, take_answers);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(width: f64) -> Record {
        let mut settings = BTreeMap::new();
        settings.insert("chin.width".to_string(), width);
        Record {
            format: head_live::record::FORMAT,
            data: 1,
            female: false,
            start: "po_pmhc04".into(),
            head: String::new(),
            settings,
            hair: serde_json::Value::Null,
        }
    }

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("kjk-heads-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn a_head_section_reads_back() {
        let made = section(Seat(1), &record(0.5));
        assert!(made.shared());
        assert_eq!(of(&made), Some((Seat(1), record(0.5))));
        let other = Section { id: "mod:other".into(), ..made };
        assert_eq!(of(&other), None);
    }

    #[test]
    fn the_cache_cleans_what_no_save_uses() {
        let cache = folder("clean");
        for key in ["kept", "old", "fresh"] {
            std::fs::create_dir_all(cache.join(key)).expect("a cached head");
        }
        let since = std::time::SystemTime::now() + std::time::Duration::from_secs(3600);
        let used: BTreeSet<String> = ["kept".to_string()].into();
        let mut gone = clean(&cache, &used, since);
        gone.sort();
        assert_eq!(gone, ["fresh", "old"]);
        assert!(cache.join("kept").exists());
        let _ = std::fs::remove_dir_all(&cache);
    }

    #[test]
    fn a_seat_keeps_its_head_while_the_cache_looks() {
        let mut heads = Heads::default();
        let worn = PathBuf::from("heads/worn");
        assert_eq!(heads.worn(Seat(0), Some(&worn)), Some(worn.clone()));
        heads.records.insert(Seat(0), record(0.5));
        heads.outcomes.insert(Seat(0), Outcome::Failed("no painter".into()));
        assert_eq!(heads.worn(Seat(0), Some(&worn)), None);
    }

    #[test]
    fn a_removed_record_leaves_no_head() {
        let mut heads = Heads::default();
        heads.records.insert(Seat(0), record(0.5));
        heads.outcomes.insert(Seat(0), Outcome::Found);
        heads.remove(Seat(0));
        assert!(heads.records.is_empty() && heads.outcomes.is_empty());
        assert_eq!(heads.baked(Seat(0)), None);
    }

    #[test]
    fn an_answer_for_an_old_record_is_dropped() {
        let mut heads = Heads::default();
        heads.records.insert(Seat(0), record(0.75));
        heads.take(vec![(Seat(0), record(0.5), Outcome::Found)]);
        assert_eq!(heads.baked(Seat(0)), None);
        heads.take(vec![(Seat(0), record(0.75), Outcome::Found)]);
        assert_eq!(heads.outcomes.get(&Seat(0)), Some(&Outcome::Found));
    }

    #[test]
    fn a_missing_head_is_built_once_and_then_found() {
        let cache = folder("build");
        let wanted = record(0.25);
        let mut builds = 0;
        let built = cached_or_built(&cache, &wanted, |_| {
            builds += 1;
            Err("no painter in a test".into())
        });
        assert_eq!((builds, matches!(built, Outcome::Failed(_))), (1, true));
        // A bake written under the record's key, as `Bake::write` leaves it, is found and not built again.
        let at = cached_at(&cache, &wanted);
        std::fs::create_dir_all(&at).expect("the bake's folder");
        let about = serde_json::json!({ "format": head_live::bake::FORMAT, "record": wanted, "eye_size": 4 });
        std::fs::write(at.join("bake.json"), about.to_string()).expect("the bake's about file");
        let found = cached_or_built(&cache, &wanted, |_| panic!("a cached head is not built again"));
        assert_eq!(found, Outcome::Found);
        let _ = std::fs::remove_dir_all(&cache);
    }
}
