//! An area's sun (`level_data::area::Sun`): the light of a room's model that
//! reaches `shadows::SUN_RADIUS` or more, far over the level, whose shadows
//! the sun's own tiles cast (`shadows`). A mod may set `[sun]` in
//! `areas/<module>.toml`, in place of the game's. The scene's lights take it
//! in place of the game's sun, or as a sun of its own in an area that has
//! none (`scene`).
use bevy::math::Vec3;
use level_data::area::Sun;
use crate::level_data::LevelData;
use crate::scene::{placement, to_mat4};
use crate::viewer::Placed;
