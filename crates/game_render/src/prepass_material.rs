//! Solid surfaces are drawn into the depth prepass without their material
//! when no shader stage of their prepass pipeline reads it.
//!
//! Bevy leaves a material out only of a prepass that writes depth alone, and
//! never for a material with a prepass shader of its own, as
//! `OdysseyMaterial` has. So every wall set its whole material for each
//! draw, and `odyssey_prepass.wesl` read nothing of it.
//!
//! `OdysseyMaterial::specialize` knows what the shaders of a prepass
//! pipeline read. It gives a pipeline that reads no material Bevy's empty
//! layout in the material's place and in the shared group's (`leave_out`).
//! The meshes of such a pipeline then take Bevy's draw function for a
//! depth-only prepass, which sets no material (`draw_without`). While the
//! shadows of Ultra are traced, a solid surface also writes a few facts for
//! them. Its pipeline takes the small group of `surface_facts` in the
//! material's place (`facts_alone`). wgpu refuses a pipeline whose shader
//! reads a binding that its layout lacks, so a shader that starts to read
//! the material shows up as an error and not as a wrong picture.

use bevy::core_pipeline::prepass::Opaque3dPrepass;
use bevy::ecs::system::SystemChangeTick;
use bevy::pbr::{DrawDepthOnlyPrepass, SpecializedPrepassMaterialPipelineCache};
use bevy::prelude::*;
use bevy::render::render_phase::{AddRenderCommand, DrawFunctions};
use bevy::render::render_resource::{
    BindGroupLayoutDescriptor, PipelineCache, RenderPipelineDescriptor,
};
use bevy::render::{Render, RenderApp, RenderSystems};

use crate::shared_group::SHARED_GROUP;
use crate::surface_facts::{self, DrawFacts, SurfaceFacts};

const MATERIAL_GROUP: usize = bevy::pbr::MATERIAL_BIND_GROUP_INDEX;

pub struct PrepassMaterialPlugin;

impl Plugin for PrepassMaterialPlugin {
    fn build(&self, app: &mut App) {
        let Some(render) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render
            .init_resource::<SurfaceFacts>()
            .add_render_command::<Opaque3dPrepass, DrawFacts>()
            .add_systems(
                Render,
                (
                    draw_without
                        .in_set(RenderSystems::QueueMeshes)
                        .before(bevy::pbr::queue_prepass_material_meshes),
                    surface_facts::prepare.in_set(RenderSystems::PrepareBindGroups),
                ),
            );
    }
}

/// Takes the material and the shared group out of a prepass pipeline.
pub(crate) fn leave_out(descriptor: &mut RenderPipelineDescriptor) {
    let empty = BindGroupLayoutDescriptor::default();
    descriptor.layout[SHARED_GROUP] = empty.clone();
    descriptor.layout[MATERIAL_GROUP] = empty;
}

/// Puts the material's facts for the traced shadows in the material's place
/// (`surface_facts`). The shared group stays.
pub(crate) fn facts_alone(descriptor: &mut RenderPipelineDescriptor) {
    descriptor.layout[MATERIAL_GROUP] = surface_facts::layout();
}

/// What a prepass pipeline takes in the material's place.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Takes {
    Material,
    Facts,
    Nothing,
}

fn takes(descriptor: &RenderPipelineDescriptor) -> Takes {
    match descriptor.layout.get(MATERIAL_GROUP) {
        Some(layout) if layout.entries.is_empty() => Takes::Nothing,
        Some(layout) if layout.label == surface_facts::LABEL => Takes::Facts,
        _ => Takes::Material,
    }
}

/// Gives the meshes that Bevy specialized this frame a draw function without
/// their material, where their pipeline does not take it.
fn draw_without(
    mut specialized: ResMut<SpecializedPrepassMaterialPipelineCache>,
    pipelines: Res<PipelineCache>,
    draws: Res<DrawFunctions<Opaque3dPrepass>>,
    ticks: SystemChangeTick,
) {
    let nothing = draws.read().id::<DrawDepthOnlyPrepass>();
    let facts = draws.read().id::<DrawFacts>();
    for view in specialized.values_mut() {
        for (tick, pipeline, draw) in view.values_mut() {
            if !tick.is_newer_than(ticks.last_run(), ticks.this_run()) {
                continue;
            }
            match pipelines.read_render_pipeline_descriptor(*pipeline, takes) {
                Some(Takes::Nothing) => *draw = nothing,
                Some(Takes::Facts) => *draw = facts,
                Some(Takes::Material) | None => {}
            }
        }
    }
}
