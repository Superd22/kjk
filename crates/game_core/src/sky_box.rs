//! A Jedi Academy level's sky box (`asset_ja::sky`) kept round the camera.
//!
//! A model whose name ends in `asset_ja::sky::SUFFIX` is marked `SkyBox`
//! when it is spawned (`scene`). A marked model is moved to the camera
//! every frame, so its sides stay as far away whatever the camera does.
//! Its meshes are never left out for being past the camera's far plane,
//! which only culls: the box is larger than the level, and may be larger
//! than that plane's distance.
//!
//! A level without a sky box has no marked model, so the frame's step
//! looks at nothing there.
use bevy::camera::visibility::NoFrustumCulling;
use bevy::prelude::*;
use crate::scene::{SceneRoot, game_to_bevy};
pub struct SkyBoxPlugin;
/// Marks the root of a sky box's model. `scene` adds it to a model whose
/// name ends in `asset_ja::sky::SUFFIX`.
#[derive(Component)]
pub struct SkyBox;
impl Plugin for SkyBoxPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
/// The cameras that may draw the world.
type Cameras<'w, 's> = Query<
    'w,
    's,
    (&'static Camera, &'static Transform),
    (With<Camera3d>, Without<SceneRoot>),
>;
/// The roots of the sky boxes' models.
type Skies<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static mut Transform),
    (With<SkyBox>, Without<Camera3d>),
>;
