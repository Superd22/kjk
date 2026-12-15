//! The throwaway upper crate of the render cut spike.
#[macro_use]
extern crate kjk_game_core;
pub use kjk_game_core::*;

#[macro_export]
macro_rules! outln {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        if let Err(error) = writeln!(std::io::stdout().lock(), $($arg)*) {
            if error.kind() == std::io::ErrorKind::BrokenPipe {
                std::process::exit(0);
            }
            panic!("writing to stdout: {error}");
        }
    }};
}

pub mod air_light;
pub mod ambient_fx;
pub mod area_data;
pub mod atmosphere;
pub mod display;
mod entity_cull;
mod executors;
pub mod fitted_lights;
pub mod flora;
pub mod flora_rules;
pub mod flora_shadow;
pub mod fog_beams;
pub mod fog_grid;
mod force_fx;
pub mod grass;
pub mod grass_blades;
pub mod ground;
pub mod holo_view;
pub mod lamps;
pub mod level_data;
pub mod surface_walls;
pub mod wall_bake;
pub mod wall_shape;
#[cfg(feature = "probes")]
pub use entity_cull::probes as entity_cull_probes;
pub mod look_file;
mod loose_sim;
pub mod material;
pub mod material_maps;
mod motion_proxy;
pub mod own_fx;
pub mod project_props;
mod quad_list;
pub mod rain;
pub mod rain_fall;
pub mod rain_runoff;
pub mod rain_splashes;
pub mod replacement;
mod room_flat_light;
pub mod rt_direct;
pub mod rt_gi;
pub mod sky_haze;
pub mod ssr;
pub mod sun;
pub mod surroundings;
pub mod volumetrics;
pub mod catalogue_view;
mod pass_times;
mod perf_server;
pub mod ray_structures;
mod remote_view;
pub mod runtime;
pub mod scene;
pub mod setup;
pub use warmup::LATE_PIPELINE;
pub mod shader_checks;
mod sim_view;
mod sky_box;
pub mod story_stage;
pub mod terminal;
pub mod viewer;
pub mod visual_settings;
mod warmup;
pub mod weather;
pub mod weather_air;
