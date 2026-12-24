//! What the depth prepass writes of a surface for the traced shadows of
//! Ultra (`shadow_rays.wesl`): whether it is a room's, whether it takes
//! shadows, whether it is unlit, and two more yes-or-no facts.
//!
//! They follow from the material's flags and its glow, and they are worked
//! out here once, when the material is prepared. A cut-out surface reads
//! them from its material. A solid surface reads nothing else of its
//! material in that pass, so it binds a small group with the facts in the
//! material's place (`SurfaceFacts`). Surfaces with the same facts share
//! that group, and only a few combinations exist.

use bevy::ecs::query::ROQueryItem;
use bevy::ecs::system::SystemParamItem;
use bevy::ecs::system::lifetimeless::SRes;
use bevy::math::UVec4;
use bevy::pbr::{DrawMesh, RenderMaterialInstances, SetMeshBindGroup, SetPrepassViewBindGroup};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_phase::{
    PhaseItem, RenderCommand, RenderCommandResult, SetItemPipeline, TrackedRenderPass,
};
use bevy::render::render_resource::{
    BindGroup, BindGroupEntry, BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingType,
    BufferBindingType, BufferInitDescriptor, BufferUsages, PipelineCache, ShaderStages, ShaderType,
};
use bevy::render::renderer::RenderDevice;

use crate::material::OdysseyMaterial;
use crate::shared_group::SetSharedGroup;

/// The bits of the first number, as `odyssey_prepass.wesl` and
/// `shadow_rays.wesl` have them.
pub(crate) const SURF_ROOM: u32 = 0x4000_0000;
pub(crate) const SURF_SHADOWED: u32 = 0x2000_0000;
pub(crate) const SURF_UNLIT: u32 = 0x1000_0000;
pub(crate) const SURF_FLAG27: u32 = 0x0800_0000;
pub(crate) const SURF_OPAQUE_WATER: u32 = 0x0100_0000;

pub(crate) const LABEL: &str = "Odyssey surface facts";

/// The layout of a facts group.
pub(crate) fn layout() -> BindGroupLayoutDescriptor {
    BindGroupLayoutDescriptor {
        label: LABEL.into(),
        entries: vec![BindGroupLayoutEntry {
            binding: 0,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Buffer {
                ty: BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: Some(UVec4::min_size()),
            },
            count: None,
        }],
    }
}

/// The facts of each material, and a group for each combination of facts
/// that a material has had.
#[derive(Resource, Default)]
pub(crate) struct SurfaceFacts {
    materials: HashMap<AssetId<OdysseyMaterial>, UVec4>,
    groups: HashMap<UVec4, BindGroup>,
}

impl SurfaceFacts {
    pub(crate) fn insert(&mut self, id: AssetId<OdysseyMaterial>, facts: UVec4) {
        self.materials.insert(id, facts);
    }

    pub(crate) fn remove(&mut self, id: AssetId<OdysseyMaterial>) {
        self.materials.remove(&id);
    }
}

/// Makes the group of each new combination of facts.
pub(crate) fn prepare(
    mut facts: ResMut<SurfaceFacts>,
    device: Res<RenderDevice>,
    cache: Res<PipelineCache>,
) {
    if !facts.is_changed() {
        return;
    }
    let SurfaceFacts { materials, groups } = &mut *facts.bypass_change_detection();
    for &facts in materials.values() {
        groups.entry(facts).or_insert_with(|| {
            let mut contents = Vec::with_capacity(16);
            for number in facts.to_array() {
                contents.extend_from_slice(&number.to_le_bytes());
            }
            let buffer = device.create_buffer_with_data(&BufferInitDescriptor {
                label: Some(LABEL),
                contents: &contents,
                usage: BufferUsages::UNIFORM,
            });
            device.create_bind_group(
                LABEL,
                &cache.get_bind_group_layout(&layout()),
                &[BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            )
        });
    }
}

/// Sets the facts group of a mesh's material in the material's place.
pub(crate) struct SetSurfaceFacts;

impl<P: PhaseItem> RenderCommand<P> for SetSurfaceFacts {
    type Param = (SRes<RenderMaterialInstances>, SRes<SurfaceFacts>);
    type ViewQuery = ();
    type ItemQuery = ();

    #[inline]
    fn render<'w>(
        item: &P,
        _view: ROQueryItem<'w, '_, Self::ViewQuery>,
        _entity_data: Option<()>,
        (instances, facts): SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        let facts = facts.into_inner();
        let group = instances
            .into_inner()
            .instances
            .get(&item.main_entity())
            .and_then(|instance| instance.asset_id.try_typed::<OdysseyMaterial>().ok())
            .and_then(|id| facts.groups.get(facts.materials.get(&id)?));
        let Some(group) = group else {
            return RenderCommandResult::Skip;
        };
        pass.set_bind_group(bevy::pbr::MATERIAL_BIND_GROUP_INDEX, group, &[]);
        RenderCommandResult::Success
    }
}

/// The prepass's draw of a surface that reads the shared group and its
/// facts, and nothing else of its material.
pub(crate) type DrawFacts = (
    SetItemPipeline,
    SetPrepassViewBindGroup<0>,
    SetSharedGroup,
    SetMeshBindGroup<2>,
    SetSurfaceFacts,
    DrawMesh,
);
