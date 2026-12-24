//! What every Odyssey surface of an area reads alike, bound once for a
//! pass: the lights, the shadows, the light probes, the animated slots, the
//! water, the rain map and the structures of the traced rays.
//!
//! These were bindings of each material. A pass sets a material for nearly
//! every draw, and wgpu goes through all of a group's resources each time.
//! They are now a group of their own (`SHARED_GROUP`), which Bevy's meshes
//! use for the light probes and decals that the main shader never reads. The
//! material keeps its own numbers and pictures, in the last group.
//!
//! There are a few such groups at a time (`SharedKey`). A light list stands
//! for a loaded area or for a 3D view of the screens
//! (`gui_scene_view`), so an area that is drawn beside another one gets a
//! group of its own with its own light list. `prepare` compares what each
//! group binds with what is on the card now, every frame, and makes the
//! group again when a part of it was replaced.

use bevy::core_pipeline::core_3d::{AlphaMask3d, Opaque3d, Transparent3d};
use bevy::core_pipeline::prepass::{AlphaMask3dPrepass, Opaque3dPrepass};
use bevy::ecs::query::ROQueryItem;
use bevy::ecs::system::SystemParamItem;
use bevy::ecs::system::lifetimeless::SRes;
use bevy::material::labels::DrawFunctionLabel;
use bevy::pbr::{
    DrawMesh, MATERIAL_BIND_GROUP_INDEX, MainPassAlphaMaskDrawFunction, MainPassOpaqueDrawFunction,
    MainPassTransparentDrawFunction, PreparedMaterial, PrepassAlphaMaskDrawFunction,
    PrepassOpaqueDrawFunction, RenderMaterialInstances, SetMaterialBindGroup, SetMeshBindGroup,
    SetMeshViewBindGroup, SetPrepassViewBindGroup,
};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::erased_render_asset::{
    ErasedRenderAssets, ExtractedAssets, prepare_erased_assets,
};
use bevy::render::material_bind_groups::FallbackBuffer;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_phase::{
    AddRenderCommand, DrawFunctions, PhaseItem, RenderCommand, RenderCommandResult,
    SetItemPipeline, TrackedRenderPass,
};
use bevy::render::render_resource::{
    AsBindGroup, BindGroup, BindGroupBuilder, BindGroupEntry, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingType, BufferBindingType, BufferId, PipelineCache, Sampler,
    SamplerBindingType, SamplerDescriptor, SamplerId, ShaderStages, TextureViewId,
    UnpreparedBindingResource,
};
use bevy::render::renderer::RenderDevice;
use bevy::render::storage::{GpuShaderBuffer, ShaderBuffer};
use bevy::render::{GpuResourceAppExt, Render, RenderApp, RenderStartup, RenderSystems};
use std::sync::{Arc, OnceLock};

use crate::material::OdysseyMaterial;
use crate::surface_facts::SurfaceFacts;

/// The bind group of the shared things (`odyssey_bindings.wesl` writes the
/// number itself).
pub(crate) const SHARED_GROUP: usize = 1;

/// The bindings that `SharedBound` leaves out (`odyssey_bindings.wesl`): the
/// light list of the group's key (`lights`), the scene's acceleration structure
/// (`scene_rays`), the numbers of the merged placeables' and doors'
/// geometries (`ray_numbers`), the live probes of the traced light (`ddgi`),
/// the traced direct light (`rt_direct`), the traced shadows
/// (`shadow_rays_out`) and the rain map's sampler (`rain_map_sampler`).
const LIGHTS_BINDING: u32 = 7;
const RAYS_BINDING: u32 = 17;
const NUMBERS_BINDING: u32 = 18;
const DDGI_BINDING: u32 = 30;
const RT_DIRECT_BINDING: u32 = 31;
const SHADOW_RAYS_OUT_BINDING: u32 = 43;
const RAIN_MAP_SAMPLER_BINDING: u32 = 39;

/// The shared things that are images and buffers.
///
/// Only the lists a vertex stage reads are bound to the vertex stage. Metal
/// gives a stage a fixed number of buffer slots, and the vertex stage
/// shares them with the mesh's vertex buffers.
#[derive(AsBindGroup)]
struct SharedBound {
    /// The characters casting shadows now, and their capsules.
    #[storage(8, read_only, visibility(fragment))]
    shadows: Handle<ShaderBuffer>,
    /// The placeables' boxes.
    #[storage(13, read_only, visibility(fragment))]
    boxes: Handle<ShaderBuffer>,
    /// The animated materials' slots.
    #[storage(9, read_only, visibility(fragment))]
    animated: Handle<ShaderBuffer>,
    /// The shadow tiles' atlas, a layer for the characters' tiles and one
    /// for the placeables'.
    #[texture(14, sample_type = "depth", dimension = "2d_array")]
    #[sampler(15, sampler_type = "comparison")]
    shadow_tiles: Handle<Image>,
    /// The light probes' light of each placed model.
    #[storage(16, read_only, visibility(fragment))]
    probes: Handle<ShaderBuffer>,
    #[storage(19, read_only, visibility(vertex))]
    sway: Handle<ShaderBuffer>,
    /// The fitted lights' grid (`fitted_lights::grid_handle`). Only the fragment
    /// stage reads it. Metal gives a vertex stage 31 buffer slots, and one
    /// more buffer seen by the vertex stage left the prepass's vertex
    /// buffers no slot, so no pipeline built on a Mac.
    #[storage(20, read_only, visibility(fragment))]
    fitted: Handle<ShaderBuffer>,
    #[texture(24, visibility(fragment))]
    #[sampler(25, visibility(fragment))]
    water_spectrum: Handle<Image>,
    #[texture(26, visibility(fragment))]
    water_foam: Handle<Image>,
    #[texture(27, visibility(fragment))]
    #[sampler(28, visibility(fragment))]
    water_sdf: Handle<Image>,
    #[storage(29, read_only, visibility(fragment))]
    water_sdf_params: Handle<ShaderBuffer>,
    #[texture(37, filterable = false, visibility(fragment))]
    rain_map: Handle<Image>,
    #[storage(38, read_only, visibility(fragment))]
    rain_map_params: Handle<ShaderBuffer>,
    #[texture(40, visibility(fragment))]
    #[sampler(41, visibility(fragment))]
    puddle_map: Handle<Image>,
    /// In a look-dev build, the look-dev values: the spare values, then the
    /// numbers of the armed functions (`lookdev::VALUES`).
    #[cfg(feature = "disk-shaders")]
    #[storage(47, read_only, visibility(fragment))]
    lookdev_values: Handle<ShaderBuffer>,
    /// In a look-dev build, the spare textures, which
    /// `water_spectrum_sampler` samples (`lookdev::SPARE_TEXTURES`).
    #[cfg(feature = "disk-shaders")]
    #[texture(48, visibility(fragment))]
    lookdev_texture_0: Handle<Image>,
    #[cfg(feature = "disk-shaders")]
    #[texture(49, visibility(fragment))]
    lookdev_texture_1: Handle<Image>,
    #[cfg(feature = "disk-shaders")]
    #[texture(50, visibility(fragment))]
    lookdev_texture_2: Handle<Image>,
    #[cfg(feature = "disk-shaders")]
    #[texture(51, visibility(fragment))]
    lookdev_texture_3: Handle<Image>,
}

impl SharedBound {
    fn new() -> SharedBound {
        SharedBound {
            shadows: kjk_game::shadows::AREA_SHADOWS,
            boxes: kjk_game::shadows::AREA_BOXES,
            animated: kjk_game::lights::ANIMATED,
            shadow_tiles: crate::shadow_tiles::ATLAS,
            probes: kjk_game::light_probes::AREA_PROBES,
            sway: kjk_game::dangly::SWAY,
            fitted: crate::fitted_lights::grid_handle(),
            water_spectrum: kjk_game::water_spectrum::WATER_SPECTRUM,
            water_foam: kjk_game::water_sdf::WATER_FOAM,
            water_sdf: kjk_game::water_sdf::WATER_SDF,
            water_sdf_params: kjk_game::water_sdf::WATER_SDF_PARAMS,
            rain_map: crate::rain::RAIN_MAP,
            rain_map_params: crate::rain::RAIN_MAP_PARAMS,
            puddle_map: crate::rain::PUDDLE_MAP,
            #[cfg(feature = "disk-shaders")]
            lookdev_values: crate::lookdev::VALUES,
            #[cfg(feature = "disk-shaders")]
            lookdev_texture_0: crate::lookdev::SPARE_TEXTURES[0].clone(),
            #[cfg(feature = "disk-shaders")]
            lookdev_texture_1: crate::lookdev::SPARE_TEXTURES[1].clone(),
            #[cfg(feature = "disk-shaders")]
            lookdev_texture_2: crate::lookdev::SPARE_TEXTURES[2].clone(),
            #[cfg(feature = "disk-shaders")]
            lookdev_texture_3: crate::lookdev::SPARE_TEXTURES[3].clone(),
        }
    }
}

/// Which shared group a material reads.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) struct SharedKey {
    /// The lights it is lit by: the loaded area's, or a 3D view's own.
    pub lights: AssetId<ShaderBuffer>,
    /// Whether it may trace the scene. Any other material binds an empty
    /// structure.
    pub rays: bool,
}

/// What a group binds, to tell when a part of it was replaced.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Buffer(BufferId),
    View(TextureViewId),
    Sampler(SamplerId),
}

struct SharedGroup {
    parts: Vec<Part>,
    group: BindGroup,
}

/// The shared groups that are drawn with now, and which one each material
/// reads.
#[derive(Resource, Default)]
pub(crate) struct SharedGroups {
    materials: HashMap<AssetId<OdysseyMaterial>, SharedKey>,
    /// How many materials read each group.
    readers: HashMap<SharedKey, usize>,
    groups: HashMap<SharedKey, SharedGroup>,
    /// The materials whose draw functions `take_draws` has yet to set.
    prepared: Vec<AssetId<OdysseyMaterial>>,
}

impl SharedGroups {
    fn insert(&mut self, id: AssetId<OdysseyMaterial>, key: SharedKey) {
        let was = self.materials.insert(id, key);
        if was != Some(key) {
            *self.readers.entry(key).or_default() += 1;
            self.release(was);
        }
    }

    fn remove(&mut self, id: AssetId<OdysseyMaterial>) {
        let was = self.materials.remove(&id);
        self.release(was);
    }

    /// Takes a reader from `key`, and drops the group with its last one.
    fn release(&mut self, key: Option<SharedKey>) {
        if let Some(key) = key
            && let Some(readers) = self.readers.get_mut(&key)
        {
            *readers -= 1;
            if *readers == 0 {
                self.readers.remove(&key);
                self.groups.remove(&key);
            }
        }
    }

    /// The group that the material `id` reads.
    fn of(&self, id: AssetId<OdysseyMaterial>) -> Option<&BindGroup> {
        let shared = self.groups.get(self.materials.get(&id)?)?;
        Some(&shared.group)
    }
}

static LAYOUT: OnceLock<BindGroupLayoutDescriptor> = OnceLock::new();

/// The layout of every shared group. `OdysseyMaterial::specialize` puts it
/// in each pipeline.
pub(crate) fn layout() -> BindGroupLayoutDescriptor {
    LAYOUT
        .get()
        .expect("the layout is made as the renderer starts")
        .clone()
}

fn make_layout(device: Res<RenderDevice>) {
    LAYOUT.get_or_init(|| {
        let mut entries = SharedBound::bind_group_layout_entries(&device, true);
        let mut add = |binding, ty| {
            entries.push(BindGroupLayoutEntry {
                binding,
                visibility: ShaderStages::FRAGMENT,
                ty,
                count: None,
            });
        };
        let list = BindingType::Buffer {
            ty: BufferBindingType::Storage { read_only: true },
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        add(LIGHTS_BINDING, list);
        add(
            RAIN_MAP_SAMPLER_BINDING,
            BindingType::Sampler(SamplerBindingType::NonFiltering),
        );
        if kjk_game::render_options::available() {
            add(
                RAYS_BINDING,
                BindingType::AccelerationStructure {
                    vertex_return: false,
                },
            );
            for binding in [
                NUMBERS_BINDING,
                DDGI_BINDING,
                RT_DIRECT_BINDING,
                SHADOW_RAYS_OUT_BINDING,
            ] {
                add(binding, list);
            }
        }
        BindGroupLayoutDescriptor {
            label: "Odyssey shared".into(),
            entries,
        }
    });
}

/// The rain map's sampler: nearest, so it does not filter. Bevy's
/// `#[sampler]` would refuse one for a 32-bit float map on a card that can
/// filter it.
#[derive(Resource)]
struct RainMapSampler(Sampler);

impl FromWorld for RainMapSampler {
    fn from_world(world: &mut World) -> Self {
        RainMapSampler(
            world
                .resource::<RenderDevice>()
                .create_sampler(&SamplerDescriptor {
                    label: Some("rain_map_sampler"),
                    ..Default::default()
                }),
        )
    }
}

pub struct SharedGroupPlugin;

impl Plugin for SharedGroupPlugin {
    fn build(&self, app: &mut App) {
        let Some(render) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        let prepared = prepare_erased_assets::<MeshMaterial3d<OdysseyMaterial>>;
        render
            .init_resource::<SharedGroups>()
            .add_render_command::<Opaque3d, DrawOdyssey>()
            .add_render_command::<AlphaMask3d, DrawOdyssey>()
            .add_render_command::<Transparent3d, DrawOdyssey>()
            .add_render_command::<Opaque3dPrepass, DrawOdysseyPrepass>()
            .add_render_command::<AlphaMask3dPrepass, DrawOdysseyPrepass>()
            .add_systems(RenderStartup, make_layout)
            .add_systems(
                Render,
                (
                    follow_materials
                        .in_set(RenderSystems::PrepareAssets)
                        .before(prepared),
                    take_draws
                        .in_set(RenderSystems::PrepareAssets)
                        .after(prepared),
                    prepare.in_set(RenderSystems::PrepareBindGroups),
                ),
            );
    }

    fn finish(&self, app: &mut App) {
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.init_gpu_resource::<RainMapSampler>();
        }
    }
}

/// Notes which group each new or changed material reads, and its facts for
/// the traced shadows.
fn follow_materials(
    extracted: Res<ExtractedAssets<MeshMaterial3d<OdysseyMaterial>>>,
    mut shared: ResMut<SharedGroups>,
    mut facts: ResMut<SurfaceFacts>,
) {
    if extracted.removed.is_empty() && extracted.extracted.is_empty() {
        return;
    }
    for &id in &extracted.removed {
        shared.remove(id);
        facts.remove(id);
    }
    for (id, material) in &extracted.extracted {
        facts.insert(*id, material.surface_facts());
        shared.insert(*id, material.shared_key());
        shared.prepared.push(*id);
    }
}

/// Gives each material that was just prepared the draw functions that set
/// its shared group. Bevy gives every material its own `DrawMaterial` and
/// `DrawPrepass`.
fn take_draws(
    mut shared: ResMut<SharedGroups>,
    mut materials: ResMut<ErasedRenderAssets<PreparedMaterial>>,
    opaque: Res<DrawFunctions<Opaque3d>>,
    mask: Res<DrawFunctions<AlphaMask3d>>,
    transparent: Res<DrawFunctions<Transparent3d>>,
    opaque_prepass: Res<DrawFunctions<Opaque3dPrepass>>,
    mask_prepass: Res<DrawFunctions<AlphaMask3dPrepass>>,
) {
    if shared.prepared.is_empty() {
        return;
    }
    let draws = [
        (
            MainPassOpaqueDrawFunction.intern(),
            opaque.read().id::<DrawOdyssey>(),
        ),
        (
            MainPassAlphaMaskDrawFunction.intern(),
            mask.read().id::<DrawOdyssey>(),
        ),
        (
            MainPassTransparentDrawFunction.intern(),
            transparent.read().id::<DrawOdyssey>(),
        ),
        (
            PrepassOpaqueDrawFunction.intern(),
            opaque_prepass.read().id::<DrawOdysseyPrepass>(),
        ),
        (
            PrepassAlphaMaskDrawFunction.intern(),
            mask_prepass.read().id::<DrawOdysseyPrepass>(),
        ),
    ];
    let shared = &mut *shared;
    let known = &shared.materials;
    // A material that waits for a picture is not there yet, and stays in
    // the list until it is.
    shared.prepared.retain(|&id| {
        let Some(material) = materials.get_mut(id) else {
            return known.contains_key(&id);
        };
        // Nothing else holds the properties of a material made this frame.
        // One that is listed twice has its draw functions already.
        if let Some(properties) = Arc::get_mut(&mut material.properties) {
            for (label, draw) in &mut properties.draw_functions {
                if let Some((_, ours)) = draws.iter().find(|(of, _)| of == label) {
                    *draw = *ours;
                }
            }
        }
        false
    });
}

/// Makes each group that is new, or that binds something that has been
/// replaced on the card since. A group keeps what it has while a part of it
/// is not on the card yet.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn prepare(
    mut shared: ResMut<SharedGroups>,
    device: Res<RenderDevice>,
    cache: Res<PipelineCache>,
    fallback: Res<FallbackBuffer>,
    buffers: Res<RenderAssets<GpuShaderBuffer>>,
    rain_map_sampler: Res<RainMapSampler>,
    mut bound: bevy::ecs::system::StaticSystemParam<<SharedBound as AsBindGroup>::Param>,
    (structures, rt_gi, rt_direct, shadow_rays): (
        Option<Res<crate::ray_structures::RayStructures>>,
        Option<Res<crate::rt_gi::RtGiResources>>,
        Option<Res<crate::rt_direct::RtDirectResources>>,
        Option<Res<crate::shadow_rays::ShadowRaysResources>>,
    ),
) {
    let shared = &mut *shared;
    if shared.readers.is_empty() {
        return;
    }
    let layout = cache.get_bind_group_layout(&layout());
    let mut builder = BindGroupBuilder::default();
    if SharedBound::new()
        .build_bind_group(&layout, &device, &mut bound, true, &mut builder)
        .is_err()
    {
        return;
    }
    let bindings = &mut builder.binding_resources.0;
    bindings.push((
        RAIN_MAP_SAMPLER_BINDING,
        UnpreparedBindingResource::Sampler(
            SamplerBindingType::NonFiltering,
            rain_map_sampler.0.clone(),
        ),
    ));
    let traced = kjk_game::render_options::available();
    if traced {
        let (Some(structures), Some(rt_gi), Some(rt_direct), Some(shadow_rays)) =
            (&structures, &rt_gi, &rt_direct, &shadow_rays)
        else {
            return;
        };
        for (binding, buffer) in [
            (NUMBERS_BINDING, structures.numbers()),
            (DDGI_BINDING, rt_gi.volume()),
            (RT_DIRECT_BINDING, rt_direct.output()),
            (SHADOW_RAYS_OUT_BINDING, shadow_rays.output()),
        ] {
            bindings.push((binding, UnpreparedBindingResource::Buffer(buffer.clone())));
        }
    }
    let part = |binding: &UnpreparedBindingResource| match binding {
        UnpreparedBindingResource::Buffer(buffer) => Some(Part::Buffer(buffer.id())),
        UnpreparedBindingResource::ShaderBuffer(handle) => {
            Some(Part::Buffer(buffers.get(handle)?.buffer.id()))
        }
        UnpreparedBindingResource::TextureView(_, view) => Some(Part::View(view.id())),
        UnpreparedBindingResource::Sampler(_, sampler) => Some(Part::Sampler(sampler.id())),
        UnpreparedBindingResource::Data(_) => None,
    };
    let Some(mut parts) = bindings
        .iter()
        .map(|(_, binding)| part(binding))
        .collect::<Option<Vec<Part>>>()
    else {
        return;
    };
    for &key in shared.readers.keys() {
        let Some(lights) = buffers.get(key.lights) else {
            continue;
        };
        parts.push(Part::Buffer(lights.buffer.id()));
        if shared
            .groups
            .get(&key)
            .is_none_or(|group| group.parts != parts)
        {
            let mut entries: Vec<BindGroupEntry> = builder
                .binding_resources
                .iter()
                .map(|(binding, resource)| BindGroupEntry {
                    binding: *binding,
                    resource: resource.get_binding(&fallback, &buffers),
                })
                .collect();
            entries.push(BindGroupEntry {
                binding: LIGHTS_BINDING,
                resource: lights.buffer.as_entire_binding(),
            });
            // Both structures stay the same ones for the whole run, so they
            // are no part of `parts`.
            if let Some(structures) = structures.as_ref().filter(|_| traced) {
                let tlas = if key.rays {
                    structures.tlas()
                } else {
                    structures.empty_tlas()
                };
                entries.push(BindGroupEntry {
                    binding: RAYS_BINDING,
                    resource: tlas.as_binding(),
                });
            }
            let group = device.create_bind_group("Odyssey shared", &layout, &entries);
            shared.groups.insert(
                key,
                SharedGroup {
                    parts: parts.clone(),
                    group,
                },
            );
        }
        parts.pop();
    }
}

/// Sets the shared group that a mesh's material reads.
pub(crate) struct SetSharedGroup;

impl<P: PhaseItem> RenderCommand<P> for SetSharedGroup {
    type Param = (SRes<RenderMaterialInstances>, SRes<SharedGroups>);
    type ViewQuery = ();
    type ItemQuery = ();

    #[inline]
    fn render<'w>(
        item: &P,
        _view: ROQueryItem<'w, '_, Self::ViewQuery>,
        _entity_data: Option<()>,
        (instances, shared): SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        let group = instances
            .into_inner()
            .instances
            .get(&item.main_entity())
            .and_then(|instance| instance.asset_id.try_typed::<OdysseyMaterial>().ok())
            .and_then(|id| shared.into_inner().of(id));
        let Some(group) = group else {
            return RenderCommandResult::Skip;
        };
        pass.set_bind_group(SHARED_GROUP, group, &[]);
        RenderCommandResult::Success
    }
}

/// Bevy's `DrawMaterial` with the shared group.
pub(crate) type DrawOdyssey = (
    SetItemPipeline,
    SetMeshViewBindGroup<0>,
    SetSharedGroup,
    SetMeshBindGroup<2>,
    SetMaterialBindGroup<MATERIAL_BIND_GROUP_INDEX>,
    DrawMesh,
);

/// Bevy's `DrawPrepass` with the shared group.
pub(crate) type DrawOdysseyPrepass = (
    SetItemPipeline,
    SetPrepassViewBindGroup<0>,
    SetSharedGroup,
    SetMeshBindGroup<2>,
    SetMaterialBindGroup<MATERIAL_BIND_GROUP_INDEX>,
    DrawMesh,
);
