//! A companion drawn from what the party table keeps of it (issue 309).
//! Dark side Bastila's template (`p_bastilla004`) ships only in the Temple
//! Summit (`unk_m44ac`). A session that loads a save on the Star Forge
//! (`sta_m45aa`) has never opened that module, so it must draw her from
//! the party table's facts.
use fmt_odyssey::gff::Gff;
use sim::inventory::Held;
use sim::module::{Body, ObjectData};
use vfs::resolver::Resolver;
use super::{CreatureLoad, Kept, Placed, resolver};
use crate::probe_kit::{Checks, check, not_installed};
const TEMPLATE: &str = "p_bastilla004";
const OWN_MODULE: &str = "unk_m44ac";
const ELSEWHERE: &str = "sta_m45aa";
/// A lightsaber whose template only the Star Forge's own archives ship.
const STAR_FORGE_SABER: &str = "sta_temp_saber2";
/// A creature with no `appearance.2da` row keeps nothing. With a K1
/// install, dark side Bastila placed on the Star Forge from her kept facts
/// is drawn with the same models her own module draws her with, and keeps
/// her portrait on the Star Forge. A lightsaber that only the Star Forge
/// ships, kept in her hand, is drawn on the Temple Summit only when its
/// template is read from the Star Forge.
pub fn probes() -> Checks {
    todo!()
}
fn no_appearance() -> Result<String, String> {
    todo!()
}
/// The facts the session reads off a creature's UTC that `Kept` uses: its
/// appearance and its worn items, each in the slot its struct id's bit
/// names.
fn facts(utc: &Gff) -> Result<ObjectData, String> {
    todo!()
}
fn names(models: &[Placed]) -> Vec<String> {
    todo!()
}
/// What the party table keeps of dark side Bastila, read from her template
/// in her own module.
fn kept_bastila(own: &Resolver) -> Result<Kept, String> {
    todo!()
}
fn drawn_elsewhere() -> Result<String, String> {
    todo!()
}
/// Dark side Bastila on the Temple Summit, kept with the Star Forge's own
/// lightsaber in her right hand. The Temple Summit's archives lack that
/// lightsaber's template, so it is drawn only when the Star Forge's
/// archives are passed as the hand's owner.
fn module_weapon_drawn() -> Result<String, String> {
    todo!()
}
fn portrait_elsewhere() -> Result<String, String> {
    todo!()
}
