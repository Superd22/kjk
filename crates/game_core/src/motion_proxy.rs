//! Motion proxies: depth and motion in a camera's prepass for the blended
//! opaque surfaces (`Surface::OpaqueAlpha`: characters' skins, hair,
//! foliage), which Bevy's prepass leaves out with everything blended.
//!
//! While the scene camera draws the motion prepass (`prepasses`), each mesh
//! drawn so has a proxy: its own entity, not a child (whatever walks a
//! model's meshes to fade, tint or copy them never meets one), on the same
//! mesh, skin, place and visibility, every frame, with a copy of its
//! material that draws only into the prepass (`OdysseyMaterial::
//! motion_only`): depth and motion where the surface is solid
//! (`material::PROXY_SOLID`), and nothing in the main pass. The mesh itself
//! draws as before; its pixels the proxy covers now say how they moved, as
//! the opaque ones' do.
//!
//! A proxy goes with its mesh (despawned, or drawn otherwise), and every
//! proxy goes when the camera no longer draws the motion prepass. The
//! proxies follow that prepass and never cause it.
use bevy::asset::AssetEventSystems;
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{
    NoAutoAabb, NoFrustumCulling, RenderLayers, VisibilitySystems,
};
use bevy::ecs::lifecycle::HookContext;
use bevy::ecs::world::DeferredWorld;
use bevy::mesh::MeshTag;
use bevy::mesh::skinning::SkinnedMesh;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use console::{DumpDue, DumpFacts};
use crate::material::{MotionFacts, OdysseyMaterial};
use crate::prepasses::Prepasses;
/// System set covering `motion_proxy`'s spawn and sync systems (`stand_in`, `follow`).
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ProxiesSynced;
pub struct MotionProxyPlugin;
impl Plugin for MotionProxyPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
/// A proxy, standing for the mesh entity `of`.
#[derive(Component)]
pub struct MotionProxy {
    of: Entity,
}
impl MotionProxy {
    /// The mesh entity this proxy stands for.
    pub(crate) fn of(&self) -> Entity {
        todo!()
    }
}
/// A mesh entity's proxy, which goes when this does.
#[derive(Component)]
#[component(on_remove = drop_proxy)]
struct Proxied(Entity);
fn drop_proxy(mut world: DeferredWorld, context: HookContext) {
    todo!()
}
/// The proxies' materials, one for each material a proxied mesh draws with,
/// and what of it each copied (made anew when that changes).
#[derive(Resource, Default)]
struct ProxyMaterials(
    HashMap<AssetId<OdysseyMaterial>, (Handle<OdysseyMaterial>, MotionFacts)>,
);
impl ProxyMaterials {
    /// `source`'s proxy material, made now if it has none.
    fn of(
        &mut self,
        source: &Handle<OdysseyMaterial>,
        materials: &mut Assets<OdysseyMaterial>,
    ) -> Option<Handle<OdysseyMaterial>> {
        todo!()
    }
    /// Each proxy material copied again where its source changed, and
    /// dropped where its source is gone.
    fn refresh(&mut self, materials: &mut Assets<OdysseyMaterial>) {
        todo!()
    }
}
/// A mesh entity a proxy may stand for, and what the proxy copies of it.
type Source = (
    Entity,
    &'static Mesh3d,
    &'static MeshMaterial3d<OdysseyMaterial>,
    Option<&'static SkinnedMesh>,
    &'static GlobalTransform,
    &'static InheritedVisibility,
    Option<&'static RenderLayers>,
    Option<&'static Aabb>,
    Option<&'static MeshTag>,
    Has<NoFrustumCulling>,
    Has<NoAutoAabb>,
    Has<Proxied>,
);
/// Gives each mesh that wants one a proxy, and takes it from one that no
/// longer does (or from every mesh, when there is no motion prepass).
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn stand_in(
    prepasses: Option<Res<Prepasses>>,
    lighting: Option<Res<crate::rolloff::LightingMode>>,
    visual: Option<Res<crate::visual_settings::VisualSettings>>,
    mut proxies: ResMut<ProxyMaterials>,
    mut materials: ResMut<Assets<OdysseyMaterial>>,
    sources: Query<Source, Without<MotionProxy>>,
    proxied: Query<Entity, With<Proxied>>,
    mut commands: Commands,
) {
    todo!()
}
/// Puts each proxy where its mesh is this frame, with the mesh's material,
/// skin, place and visibility. The dump also counts the proxies.
#[allow(clippy::type_complexity)]
fn follow(
    mut proxies: Query<
        (
            Entity,
            &MotionProxy,
            &mut Mesh3d,
            &mut MeshMaterial3d<OdysseyMaterial>,
            Option<&mut SkinnedMesh>,
            &mut GlobalTransform,
            &mut InheritedVisibility,
            Option<&MeshTag>,
            Has<NoFrustumCulling>,
        ),
    >,
    sources: Query<Source, Without<MotionProxy>>,
    materials: Res<ProxyMaterials>,
    (mut facts, dump_due): (ResMut<DumpFacts>, Res<DumpDue>),
    mut commands: Commands,
) {
    todo!()
}
fn copy_bounds(
    mut proxies: Query<(Entity, &MotionProxy, Option<&mut Aabb>)>,
    sources: Query<&Aabb, Without<MotionProxy>>,
    mut commands: Commands,
) {
    todo!()
}
