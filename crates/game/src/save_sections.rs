//! The save sections this build knows, and where a shared section goes when
//! it arrives (`sim::sections`).
//!
//! A feature declares its section's kind (`sim::sections::Kind`) where it
//! defines the section, and registers itself as the kind's owner when its
//! plugin is built (`OwnSection::own_section`). The kind says how far the
//! section travels. The network shares every shared section in play, and
//! the co-op lobby sends every lobby-level section of its chosen save
//! (`lobby`), with no code of their own for a feature.
//!
//! A section that arrives, from the host in play or from the lobby, goes to
//! its owner through `deliver`, and the owner is told when it is gone
//! (`replace`). The lobby's sections are delivered on the host and on each
//! guest (`lobby_phase`), so a guest holds them before the game starts.
//! When the game starts, the host shares the same sections again in play,
//! and their owners keep what they already hold. When the lobby ends
//! without a game, or the session does not start, every section delivered
//! is withdrawn. A save loaded in place on the host replaces them with its
//! own.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use bevy::prelude::*;
use sim::Seat;
use sim::sections::{Kind, Section, Sections};

/// Gives a section, which the host shared, to the feature that owns it.
pub type Deliver = fn(&mut World, &Section);

/// Tells the feature that owns a kind that its section of a seat (none for
/// the whole game) is gone.
pub type Withdraw = fn(&mut World, Option<Seat>);

/// A kind of section, and what its owner does with one.
#[derive(Clone, Copy)]
struct Owner {
    kind: Kind,
    deliver: Deliver,
    withdraw: Withdraw,
}

/// The owners of the section kinds this build knows. The co-op lobby reads
/// the kinds on the session's thread, before the game's world exists.
static OWNERS: Mutex<Vec<Owner>> = Mutex::new(Vec::new());

fn owner(id: &str) -> Option<Owner> {
    (OWNERS.lock().unwrap_or_else(PoisonError::into_inner).iter())
        .find(|owner| owner.kind.id == id)
        .copied()
}

/// Every section kind this build knows.
pub fn kinds() -> Vec<Kind> {
    (OWNERS.lock().unwrap_or_else(PoisonError::into_inner).iter())
        .map(|owner| owner.kind)
        .collect()
}

pub trait OwnSection {
    /// The caller owns the sections of `kind`: `deliver` gives it each
    /// one the host shares, and `withdraw` takes one back.
    fn own_section(&mut self, kind: Kind, deliver: Deliver, withdraw: Withdraw) -> &mut Self;
}

impl OwnSection for App {
    fn own_section(&mut self, kind: Kind, deliver: Deliver, withdraw: Withdraw) -> &mut App {
        let mut owners = OWNERS.lock().unwrap_or_else(PoisonError::into_inner);
        owners.retain(|owner| owner.kind.id != kind.id);
        owners.push(Owner { kind, deliver, withdraw });
        self
    }
}

/// The lobby-level sections of `sections`, those of the game a co-op lobby
/// plays, with the sharing this build declares for their kinds.
pub fn lobby(sections: &Sections) -> Vec<Section> {
    sections.lobby(&kinds())
}

/// The sections delivered on this machine, by id and seat, with the digest
/// of what was delivered.
#[derive(Resource, Default)]
struct Delivered(BTreeMap<(String, Option<Seat>), u64>);

/// Gives `section`, which the host shared, to the feature that owns it,
/// unless it was delivered before with the same bytes.
pub fn deliver(world: &mut World, section: &Section) {
    let digest = section.digest();
    let key = (section.id.clone(), section.seat);
    let mut delivered = world.get_resource_or_init::<Delivered>();
    if delivered.0.get(&key) == Some(&digest) {
        return;
    }
    delivered.0.insert(key, digest);
    info!(target: "sections", id = section.id, seat = ?section.seat, bytes = section.data.len(), "a section delivered");
    if let Some(owner) = owner(&section.id) {
        (owner.deliver)(world, section);
    }
}

/// The sections on this machine are `wanted` from now on: a new or changed
/// one is delivered, and one delivered before that `wanted` no longer holds
/// is withdrawn.
pub fn replace(world: &mut World, wanted: &[Section]) {
    let gone: Vec<(String, Option<Seat>)> = (world.get_resource_or_init::<Delivered>().0.keys())
        .filter(|(id, seat)| !wanted.iter().any(|s| s.id == *id && s.seat == *seat))
        .cloned()
        .collect();
    for (id, seat) in gone {
        world.resource_mut::<Delivered>().0.remove(&(id.clone(), seat));
        if let Some(mut revised) = world.get_resource_mut::<Revised>() {
            revised.0.remove(&(id.clone(), seat));
        }
        info!(target: "sections", id, ?seat, "a section withdrawn");
        if let Some(owner) = owner(&id) {
            (owner.withdraw)(world, seat);
        }
    }
    for section in wanted {
        deliver(world, section);
    }
}

/// The sections their owners revised, by id and seat, for the host's world
/// to keep (`sim_host::share_sections`), so that the next save holds them.
#[derive(Resource, Default)]
pub struct Revised(BTreeMap<(String, Option<Seat>), Section>);

impl Revised {
    pub fn revise(&mut self, section: Section) {
        self.0.insert((section.id.clone(), section.seat), section);
    }

    pub fn take(&mut self) -> Vec<Section> {
        std::mem::take(&mut self.0).into_values().collect()
    }
}

/// Where the co-op lobby is on this machine.
pub enum Phase<'a> {
    /// The lobby gathers, and plays the game whose lobby-level sections
    /// are these: none while the host reads another save.
    Gathering(&'a [Section]),
    /// The game started from the lobby: what the lobby delivered stays
    /// with its owners, and the host's share in play takes over.
    Began,
    /// The lobby ended without a game, or the session did not start.
    Ended,
}

/// The co-op lobby's sections on this machine, on the host and on each
/// guest alike.
pub fn lobby_phase(world: &mut World, phase: Phase) {
    match phase {
        Phase::Gathering(wanted) => replace(world, wanted),
        Phase::Began => {}
        Phase::Ended => replace(world, &[]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::sections::Net;

    const KIND: Kind = Kind {
        id: "test:lobby",
        net: Net::Lobby,
    };

    #[derive(Resource, Default)]
    struct Held(Vec<Option<Vec<u8>>>);

    fn deliver_held(world: &mut World, section: &Section) {
        world.resource_mut::<Held>().0.push(Some(section.data.clone()));
    }

    fn withdraw_held(world: &mut World, _: Option<Seat>) {
        world.resource_mut::<Held>().0.push(None);
    }

    #[test]
    fn the_lobby_delivers_new_bytes_once_and_withdraws_what_it_drops() {
        let mut app = App::new();
        app.own_section(KIND, deliver_held, withdraw_held).init_resource::<Held>();
        let world = app.world_mut();
        let section = |data: &[u8]| KIND.section(Some(Seat(0)), data.to_vec());
        for wanted in [&[section(b"a")][..], &[section(b"a")], &[section(b"b")], &[section(b"a")], &[]] {
            lobby_phase(world, Phase::Gathering(wanted));
        }
        lobby_phase(world, Phase::Gathering(&[section(b"a")]));
        lobby_phase(world, Phase::Began);
        deliver(world, &section(b"a"));
        lobby_phase(world, Phase::Ended);
        let held = |data: &[u8]| Some(data.to_vec());
        assert_eq!(
            world.resource::<Held>().0,
            [held(b"a"), held(b"b"), held(b"a"), None, held(b"a"), None]
        );
    }
}
