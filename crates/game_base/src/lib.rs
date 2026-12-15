//! The modules of the game that name nothing else in it: clocks, timers,
//! profiles, mod hooks, the network thread, small transforms and the like.
//! The game re-exports each one at its old path (`kjk_game::profile`), so
//! no caller names this crate. An edit to the rest of the game does not
//! compile these again.

pub mod block_verdict;
pub mod dotenv;
pub mod draw_anim;
pub mod gpu_load;
pub mod ground_lean;
pub mod ja_footsteps;
pub mod launch_times;
pub mod map_view;
#[cfg(feature = "probes")]
pub mod minigame_bot;
pub mod mod_hooks;
pub mod mod_sync;
pub mod net_feel;
pub mod net_thread;
pub mod odyssey_anim;
pub mod perf;
pub mod pipeline_disk_cache;
pub mod profile;
pub mod rig_ground;
pub mod saber_flight;
pub mod shader_data;
pub mod story_watch;
pub mod swallow;
pub mod transforms;
pub mod view_clock;
pub mod view_rng;
pub mod water_spectrum;
