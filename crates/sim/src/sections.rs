//! Save sections: data that a feature or a mod owns and keeps in the save's
//! world file, beside the world itself. The sim stores a section's bytes and
//! never reads them, so a build that does not know a section keeps it as it
//! is and writes it back into the next save. The feature that owns a section
//! reads it.
//!
//! A section is named by an id, such as `kjk:head`, and may belong to a
//! seat. Its sharing (`Net`) says how far it travels. A section kept by the
//! host only stays in the host's saves. A shared section reaches every
//! player: the network code sends it to a player who joins, and sends it
//! again when it changes. A lobby-level section is shared too, and the co-op
//! lobby also sends it to its guests with the chosen save, before the game
//! starts. A section is never sent with the snapshot of every tick, because
//! one network packet holds at most 1,120 bytes. This follows the modding
//! plan (`docs/modding-architecture.html`), where a mod's saved data carries
//! `net = "AllPeers"` to reach every player, or `net = "AuthorityOnly"` to
//! stay with the host.
//!
//! A feature declares its section's kind once (`Kind`): the id and the
//! sharing. It makes its sections from the kind, and the network and the
//! lobby follow the sharing with no code of their own for that feature.
//!
//! The first section is the head record (`kjk:head`), one per seat, which
//! the character designer writes. It is lobby-level, so a guest builds the
//! main character's head while the lobby gathers.

use crate::input::Seat;
use crate::wire::{DecodeError, Reader, Writer};

/// Who receives a section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Net {
    /// Only the host has it. It stays in the host's saves.
    AuthorityOnly,
    /// Every player receives it, when they join and when it changes.
    AllPeers,
    /// Every player receives it as with `AllPeers`, and the co-op lobby
    /// also sends it to its guests with the chosen save, before the game
    /// starts.
    Lobby,
}

impl Net {
    /// The sharing's byte in a save and on the wire. A build before the
    /// lobby level reads any byte but 0 as `AllPeers`.
    fn code(self) -> u8 {
        match self {
            Net::AuthorityOnly => 0,
            Net::AllPeers => 1,
            Net::Lobby => 2,
        }
    }

    /// The sharing of `code`. A byte a later build added reads as
    /// `AllPeers`, the sharing every later level implies.
    fn of_code(code: u8) -> Net {
        match code {
            0 => Net::AuthorityOnly,
            2 => Net::Lobby,
            _ => Net::AllPeers,
        }
    }
}

/// A kind of section, as the feature that owns it declares it: its id and
/// how far its sections travel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kind {
    pub id: &'static str,
    pub net: Net,
}

impl Kind {
    /// A section of this kind for `seat` (none for the whole game) that
    /// holds `data`.
    pub fn section(&self, seat: Option<Seat>, data: Vec<u8>) -> Section {
        Section {
            id: self.id.to_string(),
            seat,
            net: self.net,
            data,
        }
    }

    /// Gives `section` this kind's sharing, when it is of this kind. A save
    /// made before the kind's sharing changed keeps the old sharing in its
    /// sections, and this brings it up to date.
    pub fn declare(&self, section: &mut Section) {
        if section.id == self.id {
            section.net = self.net;
        }
    }
}

/// What the co-op lobby lists of a lobby-level section with the chosen
/// save: its id, its seat and the digest of its bytes. A guest keeps the
/// section's bytes once, and the lobby's state, which the host sends on
/// every change, carries only this.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tag {
    pub id: String,
    pub seat: Option<Seat>,
    pub digest: u64,
}

/// One section of a save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// The section's id, the owner's name and the data's name, such as
    /// `kjk:head`.
    pub id: String,
    /// The seat the section belongs to, or none for a section of the whole
    /// game.
    pub seat: Option<Seat>,
    pub net: Net,
    /// The owner's bytes, which the sim does not read.
    pub data: Vec<u8>,
}

impl Section {
    pub fn shared(&self) -> bool {
        self.net != Net::AuthorityOnly
    }

    /// The section's digest: the first 8 bytes of the BLAKE3 hash of its
    /// encoded bytes.
    pub fn digest(&self) -> u64 {
        let hash = blake3::hash(&self.encode());
        let mut first = [0; 8];
        first.copy_from_slice(&hash.as_bytes()[..8]);
        u64::from_le_bytes(first)
    }

    /// What the co-op lobby lists of the section.
    pub fn tag(&self) -> Tag {
        Tag {
            id: self.id.clone(),
            seat: self.seat,
            digest: self.digest(),
        }
    }

    /// The section's place among the others: by id, then by seat.
    fn key(&self) -> (&str, Option<Seat>) {
        (&self.id, self.seat)
    }

    /// The section's bytes as the network and the save write them: its id,
    /// its seat (255 for none), its sharing (0 the host only, 1 every
    /// player, 2 every player and the lobby) and its data.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Writer::default();
        self.write(&mut out);
        out.0
    }

    pub fn decode(bytes: &[u8]) -> Result<Section, DecodeError> {
        let mut input = Reader::new("save section", bytes);
        let section = Section::read(&mut input)?;
        input.finish()?;
        Ok(section)
    }

    fn write(&self, out: &mut Writer) {
        out.string(&self.id);
        out.u8(self.seat.map_or(NO_SEAT, |seat| seat.0));
        out.u8(self.net.code());
        out.section(&self.data);
    }

    fn read(input: &mut Reader) -> Result<Section, DecodeError> {
        let id = input.string()?;
        let at = input.at();
        let seat = match input.u8()? {
            NO_SEAT => None,
            seat if seat < crate::MAX_SEATS => Some(Seat(seat)),
            _ => return Err(input.invalid("save section seat", at)),
        };
        let net = Net::of_code(input.u8()?);
        let data = input.section()?.to_vec();
        Ok(Section { id, seat, net, data })
    }
}

/// The seat byte of a section of the whole game.
const NO_SEAT: u8 = u8::MAX;

/// A save's sections, one per id and seat, in order of id and then seat.
#[derive(Debug, Clone, Default, PartialEq, Eq, bevy_ecs::prelude::Resource)]
pub struct Sections {
    list: Vec<Section>,
    /// The shared sections set since the last `take_changed`, by id and
    /// seat.
    changed: Vec<(String, Option<Seat>)>,
}

impl Sections {
    pub fn iter(&self) -> impl Iterator<Item = &Section> {
        self.list.iter()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// The section `id` of `seat`, if there is one.
    pub fn get(&self, id: &str, seat: Option<Seat>) -> Option<&Section> {
        self.list
            .binary_search_by(|held| held.key().cmp(&(id, seat)))
            .ok()
            .map(|at| &self.list[at])
    }

    /// Puts `section` in its place, replacing the section of the same id and
    /// seat. A shared section that differs from the one it replaces counts as
    /// changed.
    pub fn set(&mut self, section: Section) {
        let key = (section.id.clone(), section.seat);
        let differs = match self
            .list
            .binary_search_by(|held| held.key().cmp(&(&key.0, key.1)))
        {
            Ok(at) if self.list[at] == section => false,
            Ok(at) => {
                self.list[at] = section;
                true
            }
            Err(at) => {
                self.list.insert(at, section);
                true
            }
        };
        if differs
            && self.get(&key.0, key.1).is_some_and(Section::shared)
            && !self.changed.contains(&key)
        {
            self.changed.push(key);
        }
    }

    /// The shared sections set since the last call, for the network to send.
    pub fn take_changed(&mut self) -> Vec<Section> {
        std::mem::take(&mut self.changed)
            .into_iter()
            .filter_map(|(id, seat)| self.get(&id, seat).cloned())
            .collect()
    }

    /// Every shared section, for a player who joins.
    pub fn shared(&self) -> impl Iterator<Item = &Section> {
        self.list.iter().filter(|section| section.shared())
    }

    /// Every lobby-level section, for the co-op lobby's guests. Each
    /// section first takes the sharing its kind in `kinds` declares
    /// (`Kind::declare`), so a save made before a kind became lobby-level
    /// sends it too.
    pub fn lobby(&self, kinds: &[Kind]) -> Vec<Section> {
        (self.list.iter().cloned())
            .map(|mut section| {
                for kind in kinds {
                    kind.declare(&mut section);
                }
                section
            })
            .filter(|section| section.net == Net::Lobby)
            .collect()
    }

    /// Every section counted as changed, so that the next `take_changed`
    /// gives every shared one: for a world that starts from a save.
    pub fn all_changed(mut self) -> Sections {
        self.changed = self
            .list
            .iter()
            .filter(|section| section.shared())
            .map(|section| (section.id.clone(), section.seat))
            .collect();
        self
    }

    pub(crate) fn write(&self, out: &mut Writer) {
        out.u32(u32::try_from(self.list.len()).expect("fewer sections than 4 billion"));
        for section in &self.list {
            let mut one = Writer::default();
            section.write(&mut one);
            out.section(&one.0);
        }
    }

    /// Sections as `write` wrote them. Each section is framed by its length,
    /// so a later build may add fields after a section's data that this
    /// build skips.
    pub(crate) fn read(input: &mut Reader) -> Result<Sections, DecodeError> {
        let mut sections = Sections::default();
        for _ in 0..input.u32()? {
            let mut one = Reader::new("save section", input.section()?);
            sections.set(Section::read(&mut one)?);
        }
        sections.changed.clear();
        Ok(sections)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head(seat: u8, data: &[u8]) -> Section {
        Section {
            id: "kjk:head".into(),
            seat: Some(Seat(seat)),
            net: Net::AllPeers,
            data: data.to_vec(),
        }
    }

    #[test]
    fn sections_read_back_as_written() {
        let mut sections = Sections::default();
        sections.set(head(1, b"second"));
        sections.set(head(0, b"first"));
        sections.set(Section {
            id: "mod:notes".into(),
            seat: None,
            net: Net::AuthorityOnly,
            data: vec![1, 2, 3],
        });
        let mut out = Writer::default();
        sections.write(&mut out);
        let read = Sections::read(&mut Reader::new("test", &out.0)).expect("sections");
        assert_eq!(read.list, sections.list);
        assert_eq!(read.get("kjk:head", Some(Seat(0))).map(|s| &s.data[..]), Some(&b"first"[..]));
    }

    #[test]
    fn only_shared_changes_are_taken() {
        let mut sections = Sections::default();
        sections.set(head(0, b"a"));
        sections.set(Section {
            id: "mod:host".into(),
            seat: None,
            net: Net::AuthorityOnly,
            data: vec![],
        });
        assert_eq!(sections.take_changed(), vec![head(0, b"a")]);
        sections.set(head(0, b"a"));
        assert!(sections.take_changed().is_empty(), "the same section again is no change");
        sections.set(head(0, b"b"));
        assert_eq!(sections.take_changed(), vec![head(0, b"b")]);
    }

    #[test]
    fn a_lobby_level_section_is_shared_and_reads_back() {
        let kind = Kind {
            id: "kjk:head",
            net: Net::Lobby,
        };
        let lobby = kind.section(Some(Seat(0)), b"record".to_vec());
        assert!(lobby.shared());
        assert_eq!(Section::decode(&lobby.encode()), Ok(lobby.clone()));
        let mut sections = Sections::default();
        sections.set(lobby.clone());
        sections.set(head(1, b"peers"));
        sections.set(Section {
            id: "mod:host".into(),
            seat: None,
            net: Net::AuthorityOnly,
            data: vec![],
        });
        assert_eq!(sections.lobby(&[]), std::slice::from_ref(&lobby));
        assert_eq!(sections.shared().count(), 2);
    }

    #[test]
    fn the_lobby_declares_an_old_section_before_it_filters() {
        let kind = Kind {
            id: "mod:peers",
            net: Net::Lobby,
        };
        let mut sections = Sections::default();
        let old = Section {
            id: "mod:peers".into(),
            seat: None,
            net: Net::AllPeers,
            data: vec![1],
        };
        sections.set(old.clone());
        sections.set(head(0, b"record"));
        sections.set(Section {
            id: "mod:host".into(),
            seat: None,
            net: Net::AuthorityOnly,
            data: vec![2],
        });
        assert_eq!(sections.lobby(&[kind]), [Section { net: Net::Lobby, ..old }]);
    }

    #[test]
    fn a_kind_brings_an_old_section_to_its_sharing() {
        let kind = Kind {
            id: "kjk:head",
            net: Net::Lobby,
        };
        let mut old = head(0, b"record");
        kind.declare(&mut old);
        assert_eq!(old.net, Net::Lobby);
        let mut other = Section { id: "mod:other".into(), ..head(0, b"x") };
        kind.declare(&mut other);
        assert_eq!(other.net, Net::AllPeers);
    }

    #[test]
    fn a_digest_follows_the_bytes() {
        assert_eq!(head(0, b"a").digest(), head(0, b"a").digest());
        assert_ne!(head(0, b"a").digest(), head(0, b"b").digest());
        assert_ne!(head(0, b"a").digest(), head(1, b"a").digest());
    }
}
