//! The save sections this build knows, and where a shared section goes when
//! it arrives (`sim::sections`).
//!
//! A feature declares its section's kind (`sim::sections::Kind`) where it
//! defines the section, and lists the kind in `KINDS`. The kind says how far
//! the section travels. The network shares every shared section in play, and
//! the co-op lobby sends every lobby-level section of its chosen save
//! (`lobby`), with no code of their own for a feature.
//!
//! A section that arrives, from the host in play or from the lobby, goes to
//! its owner through `deliver`. The lobby's sections are delivered on the
//! host and on each guest (`Delivered`), so a guest holds them before the
//! game starts. When the game starts, the host shares the same sections
//! again in play, and their owners keep what they already hold.

use std::collections::BTreeMap;

use bevy::prelude::*;
use sim::Seat;
use sim::sections::{Kind, Section};

use crate::head_record::Heads;

/// Every section kind this build declares.
pub const KINDS: &[Kind] = &[crate::head_record::KIND];

/// `section` with the sharing its kind declares, when this build knows its
/// kind. A save keeps the sharing its sections had when it was made.
pub fn declared(mut section: Section) -> Section {
    for kind in KINDS {
        kind.declare(&mut section);
    }
    section
}

/// The lobby-level sections of the game a co-op lobby plays: those of the
/// save's `sections`, or for a new game (no save) the head record of
/// `character`, the main character the player made, which the session will
/// write into its world (`persona::start`).
pub fn lobby(
    sections: Option<&sim::sections::Sections>,
    character: Option<&ui::intent::CharacterDesc>,
) -> Vec<Section> {
    let sections: Vec<Section> = match sections {
        Some(sections) => sections.iter().cloned().map(declared).collect(),
        None => (character.and_then(|made| made.head.as_ref()))
            .map(|record| crate::head_record::section(Seat(0), record))
            .into_iter()
            .collect(),
    };
    sections
        .into_iter()
        .filter(|section| section.net == sim::sections::Net::Lobby)
        .collect()
}

/// Gives `section`, which the host shared, to the feature that owns it.
pub fn deliver(section: &Section, heads: Option<&mut Heads>) {
    if let (Some((seat, record)), Some(heads)) = (crate::head_record::of(section), heads) {
        heads.set(seat, record);
    }
}

/// The section `id` of `seat`, which `deliver` gave, is gone.
fn withdraw(id: &str, seat: Option<Seat>, heads: Option<&mut Heads>) {
    if id == crate::head_record::KIND.id
        && let (Some(seat), Some(heads)) = (seat, heads)
    {
        heads.remove(seat);
    }
}

/// The lobby's sections delivered on this machine, by id and seat, with the
/// digest of what was delivered.
#[derive(Resource, Default)]
pub struct Delivered(BTreeMap<(String, Option<Seat>), u64>);

impl Delivered {
    /// Delivers each section of `wanted` that is new or changed, and
    /// withdraws each section delivered before that `wanted` no longer
    /// holds.
    fn sync(&mut self, wanted: &[Section], mut heads: Option<&mut Heads>) {
        let gone: Vec<(String, Option<Seat>)> = (self.0.keys())
            .filter(|(id, seat)| !wanted.iter().any(|s| s.id == *id && s.seat == *seat))
            .cloned()
            .collect();
        for key in gone {
            self.0.remove(&key);
            info!(target: "lobby", id = key.0, seat = ?key.1, "a lobby section withdrawn");
            withdraw(&key.0, key.1, heads.as_deref_mut());
        }
        for section in wanted {
            let digest = section.digest();
            let key = (section.id.clone(), section.seat);
            if self.0.get(&key) == Some(&digest) {
                continue;
            }
            info!(target: "lobby", id = section.id, seat = ?section.seat, bytes = section.data.len(), "a lobby section delivered");
            self.0.insert(key, digest);
            deliver(section, heads.as_deref_mut());
        }
    }
}

/// The co-op lobby's sections on this machine are `wanted` from now on: a
/// new or changed one is delivered, and one no longer wanted is withdrawn.
/// A lobby that ends without a game wants none. The head cache's answers
/// are taken too (`Heads::poll`), so a head built in the lobby is known
/// there (`Heads::baked`).
pub fn sync(world: &mut World, wanted: &[Section]) {
    world.init_resource::<Delivered>();
    world.resource_scope(|world, mut delivered: Mut<Delivered>| {
        let mut heads = world.get_resource_mut::<Heads>().map(Mut::into_inner);
        delivered.sync(wanted, heads.as_deref_mut());
        if let Some(heads) = heads {
            heads.poll();
        }
    });
}

/// The game started from the lobby: what the lobby delivered stays with its
/// owners, and the host's share in play takes over.
pub fn keep(world: &mut World) {
    if let Some(mut delivered) = world.get_resource_mut::<Delivered>() {
        delivered.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::sections::Net;

    #[test]
    fn only_lobby_level_sections_go_to_the_lobby() {
        let record = head_live::record::Record {
            format: head_live::record::FORMAT,
            data: 1,
            female: false,
            start: "po_pmhc04".into(),
            settings: BTreeMap::new(),
            hair: serde_json::Value::Null,
        };
        let mut sections = sim::sections::Sections::default();
        let mut old_head = crate::head_record::section(Seat(0), &record);
        old_head.net = Net::AllPeers;
        sections.set(old_head.clone());
        sections.set(Section {
            id: "mod:peers".into(),
            seat: None,
            net: Net::AllPeers,
            data: vec![1],
        });
        sections.set(Section {
            id: "mod:local".into(),
            seat: None,
            net: Net::AuthorityOnly,
            data: vec![2],
        });
        let sent = lobby(Some(&sections), None);
        assert_eq!(sent.len(), 1, "{sent:?}");
        assert_eq!((sent[0].id.as_str(), sent[0].net), ("kjk:head", Net::Lobby));
        assert_eq!(sent[0].data, old_head.data);
    }

    #[test]
    fn the_lobby_delivers_new_bytes_once_and_withdraws_what_it_drops() {
        let section = |data: &[u8]| Section {
            id: "mod:lobby".into(),
            seat: Some(Seat(0)),
            net: Net::Lobby,
            data: data.to_vec(),
        };
        let mut delivered = Delivered::default();
        delivered.sync(&[section(b"a")], None);
        let held = |delivered: &Delivered| delivered.0.values().copied().collect::<Vec<_>>();
        assert_eq!(held(&delivered), [section(b"a").digest()]);
        delivered.sync(&[section(b"b")], None);
        assert_eq!(held(&delivered), [section(b"b").digest()]);
        delivered.sync(&[], None);
        assert!(delivered.0.is_empty());
    }
}
