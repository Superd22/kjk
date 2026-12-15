//! The game's checks of first-person poses, foot planting, head looks,
//! gaits, transitions, getting up and held states. `kjk sim probes` runs
//! them, and so do the approved tests with `--features rig`. An edit to one
//! of them rebuilds this crate and `launcher`, not the game.

// The probes were written inside the game and name its modules as `crate::…`.
use kjk_game::*;

pub mod foot_plant_probes;
pub mod fp_pose_probes;
pub mod gait_probes;
pub mod head_look_probes;
pub mod held_probes;
pub mod rise_probes;
pub mod transition_probes;
