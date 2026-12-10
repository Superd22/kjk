//! The eyes of a customized head.
//!
//! The upper lid (`lid`) is one rigid piece per eye, fitted to the head's own opening, with a procedural lash ridge on its edge. The
//! earlier upper lid (`piece`) is one rigid generated piece per eye. The skin round the eye stays as the default head has it, KOTOR's lid
//! bone turns the piece for the blink, and a lash strip runs along its edge. `piece_check` checks the piece over the whole blink.
//! `ball` is the eyeball and the lift that makes it meet the lids, and `ellipsoid` the eyeball computed from the opening. `caruncle` makes the pink wedge that fills the inner corner between the lids and the eyeball. `web` is the browser build.
//!
//! `border` puts the opening's border in order where the lid's lining sticks out past its edge, and `lid_close` closes the head's own
//! upper lid skin with KOTOR's lid bone, with no piece. `lash` is the stylized lash band that grows out of that lid's edge.
//!
//! The earlier eye shape versions (Eyes v3 to Eyes v6, with their corner, iris, socket, lid strip and area code) were removed on
//! 2026-11-20. They are in the backup `likeness-fit-code-before-cleanup-2026-11-20-1823.tgz`.

pub mod ball;
pub mod border;
pub mod caruncle;
pub mod lash;
pub mod ellipsoid;
pub mod lid;
pub mod lid_close;
pub mod piece;
pub mod piece_check;
pub mod upper_lid;
#[cfg(target_arch = "wasm32")]
pub mod web;
