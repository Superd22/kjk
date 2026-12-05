//! Save sections: data that a feature or a mod owns and keeps in the save's
//! world file, beside the world itself. The sim stores a section's bytes and
//! never reads them, so a build that does not know a section keeps it as it
//! is and writes it back into the next save. The feature that owns a section
//! reads it.
//!
//! A section is named by an id, such as `kjk:head`, and may belong to a
//! seat. Its sharing says whether the other players receive it. The network
//! code sends every shared section to a player who joins, and sends it again
//! when it changes. It is never sent with the snapshot of every tick,
//! because one network packet holds at most 1,120 bytes. This follows the
//! modding plan (`docs/modding-architecture.html`), where a mod's saved data
//! carries `net = "AllPeers"` to reach every player, or
//! `net = "AuthorityOnly"` to stay with the host.
//!
//! The first section is the head record (`kjk:head`), one per seat, which
//! the character designer writes.

use crate::input::Seat;
use crate::wire::{DecodeError, Reader, Writer};

/// Who receives a section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Net {
    /// Only the host has it. It stays in the host's saves.
    AuthorityOnly,
    /// Every player receives it, when they join and when it changes.
    AllPeers,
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
        self.net == Net::AllPeers
    }

    /// The section's place among the others: by id, then by seat.
    fn key(&self) -> (&str, Option<Seat>) {
        (&self.id, self.seat)
    }

    /// The section's bytes as the network and the save write them: its id,
    /// its seat (255 for none), its sharing (1 for every player) and its
    /// data.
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
        out.u8(u8::from(self.shared()));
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
        let net = if input.u8()? == 0 {
            Net::AuthorityOnly
        } else {
            Net::AllPeers
        };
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
}
