//! A creature the scene cannot draw is named with the reason. A player's
//! report from Javyar's Cantina on Taris (`tar_m03ae`) showed Bib Surool,
//! the Twi'lek talent scout, missing. That player's game data was not the
//! stock install's. The log said only "not drawn", so the report could not
//! say which `appearance.2da` row or which model was at fault.
use super::{CreatureLoad, Kept, resolver};
use crate::probe_kit::{Checks, check, not_installed};
const MODULE: &str = "tar_m03ae";
const BIB: &str = "n_twilekm001";
/// With a K1 install: Bib Surool is drawn from his own template in the
/// cantina. A look of an `appearance.2da` row past the table's end is not
/// drawn, and the reason names that row.
pub fn probes() -> Checks {
    todo!()
}
fn bib_drawn(
    resolver: &vfs::resolver::Resolver,
    game: vfs::Game,
) -> Result<String, String> {
    todo!()
}
fn unknown_row_named(
    resolver: &vfs::resolver::Resolver,
    game: vfs::Game,
) -> Result<String, String> {
    todo!()
}
