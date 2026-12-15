//! Live runtime visual and post-processing settings (`VisualSettings`).
//!
//! Replaces startup-only `OnceLock` environment checks across Phases 1–6 with
//! a single reactive resource driven from `Settings` (`settings.rs`) and
//! optional startup `KJK_*` environment overrides (`EnvOverrides`). Changing a
//! setting updates the extracted render-world `VisualSettings` resource on the
//! next frame without rebuilding pipelines.
use std::sync::OnceLock;
use bevy::prelude::*;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
pub use crate::ambient_occlusion::AmbientOcclusion;
pub use crate::material::RtDirectMode;
/// Baseline Bevy bloom intensity (`1.00` in `display.bloom`).
pub const BLOOM_BASE: f32 = 0.16;
/// The range of each tunable visual value, shared by the options
/// (`settings.rs`), the `KJK_*` overrides (`EnvOverrides`) and the look
/// files (`AreaVisual`).
pub const EXPOSURE_RANGE: (f32, f32) = (-1.0, 1.0);
/// Raw Bevy `Bloom::intensity`, not the options' multiplier.
pub const BLOOM_RANGE: (f32, f32) = (0.0, 0.30);
/// The reflections', ambient occlusion's and specular's strengths.
pub const STRENGTH_RANGE: (f32, f32) = (0.25, 1.50);
pub const VOLUMETRICS_RANGE: (f32, f32) = (0.0, 2.0);
pub const RT_GI_RANGE: (f32, f32) = (0.0, 3.0);
/// Filmic tonemapping operator (`display.tonemap`, `rolloff.wesl`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TonemapMode {
    #[default]
    AgX,
    AgXPunchy,
    Aces,
    RollOff,
    Off,
}
impl TonemapMode {
    pub fn named(value: &str) -> Self {
        todo!()
    }
    pub fn name(self) -> &'static str {
        todo!()
    }
    pub const fn as_u32(self) -> u32 {
        match self {
            Self::AgX => 0,
            Self::AgXPunchy => 1,
            Self::Aces => 2,
            Self::RollOff => 3,
            Self::Off => 4,
        }
    }
}
/// Screen-space reflection resolution tier (`display.ssr`, `ssr.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SsrQuality {
    Off,
    Half,
    #[default]
    Full,
}
impl SsrQuality {
    pub fn named(value: &str) -> Self {
        todo!()
    }
    pub fn name(self) -> &'static str {
        todo!()
    }
    pub const fn as_u32(self) -> u32 {
        match self {
            Self::Off => 0,
            Self::Half => 1,
            Self::Full => 2,
        }
    }
}
/// Volumetric light shaft quality tier (`display.volumetrics`, `volumetrics.rs`).
/// The fog grid (`fog_grid.rs`) is coarser at Low and has no beams. At High
/// the chosen lights' beams are cut by shadow maps, and at Ultra every
/// lamp's light in the air is cut by rays (`fog_beams.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VolumetricsQuality {
    Off,
    Low,
    #[default]
    High,
    Ultra,
}
impl VolumetricsQuality {
    pub fn named(value: &str) -> Self {
        todo!()
    }
    pub fn name(self) -> &'static str {
        todo!()
    }
    pub const fn as_u32(self) -> u32 {
        match self {
            Self::Off => 0,
            Self::Low => 1,
            Self::High | Self::Ultra => 2,
        }
    }
}
/// Manual cursor-release key for external overlays such as OptiScaler (`display.overlay_key`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OverlayKey {
    #[default]
    Off,
    Insert,
    Home,
    F11,
}
impl OverlayKey {
    pub fn named(value: &str) -> Self {
        todo!()
    }
    pub fn name(self) -> &'static str {
        todo!()
    }
}
/// Live reactive visual settings shared between main world and render world.
#[derive(Resource, ExtractResource, Clone, Copy, Debug, PartialEq)]
#[extract_app(bevy::render::RenderApp)]
pub struct VisualSettings {
    pub tonemap: TonemapMode,
    pub bloom_strength: f32,
    pub exposure_bias: f32,
    pub dark_room_light: f32,
    pub pbr: bool,
    pub pbr_specular: f32,
    pub ao_quality: AmbientOcclusion,
    pub ao_strength: f32,
    pub contact_shadows: bool,
    pub modern_water: bool,
    pub ssr_quality: SsrQuality,
    pub ssr_strength: f32,
    pub volumetrics_quality: VolumetricsQuality,
    pub volumetrics_strength: f32,
    pub soft_particles: bool,
    pub rt_direct: RtDirectMode,
    pub rt_gi: bool,
    pub rt_gi_strength: f32,
    pub rt_reflections: bool,
    pub overlay_key: OverlayKey,
}
impl VisualSettings {
    /// Clean code-level defaults without environment overrides.
    pub const fn defaults() -> Self {
        Self {
            tonemap: TonemapMode::AgX,
            bloom_strength: BLOOM_BASE,
            exposure_bias: 0.0,
            dark_room_light: 0.0,
            pbr: true,
            pbr_specular: 1.0,
            ao_quality: AmbientOcclusion::Off,
            ao_strength: 1.0,
            contact_shadows: true,
            modern_water: true,
            ssr_quality: SsrQuality::Off,
            ssr_strength: 1.0,
            volumetrics_quality: VolumetricsQuality::Low,
            volumetrics_strength: 1.0,
            soft_particles: true,
            rt_direct: RtDirectMode::Off,
            rt_gi: false,
            rt_gi_strength: 1.0,
            rt_reflections: false,
            overlay_key: OverlayKey::Off,
        }
    }
    /// Applies any startup `KJK_*` environment overrides over these settings.
    pub fn with_env(mut self, env: &EnvOverrides) -> Self {
        todo!()
    }
}
/// What an area's look file sets of the visual settings: the values the
/// area is tuned for, at the player's default settings
/// (`docs/WEATHER-AND-FOG.md`). They hold only while the area is drawn
/// (`resolve`). A look file does not choose the tone mapping, which stays
/// the player's.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct AreaVisual {
    pub exposure_bias: Option<f32>,
    pub bloom_strength: Option<f32>,
    pub volumetrics_strength: Option<f32>,
    pub ssr_strength: Option<f32>,
    pub ao_strength: Option<f32>,
    pub pbr_specular: Option<f32>,
    pub rt_gi_strength: Option<f32>,
}
impl AreaVisual {
    /// The values a look file's `table` sets at its top level. A value that
    /// is not a finite number is left out. A strength must be above 0, so an
    /// area can lower an effect the player turned on but not switch it off.
    /// A value outside its option's range is brought into it. Each case is
    /// reported.
    pub fn of_table(table: &toml_edit::Table) -> AreaVisual {
        todo!()
    }
}
/// The visual settings to draw with: the player's own (`player`, without
/// the `KJK_*` overrides), tuned by the area's look file (`area`), and then
/// the `KJK_*` overrides, which always win. Every caller goes through here,
/// so the order is the same everywhere.
pub fn resolve(player: VisualSettings, area: &AreaVisual) -> VisualSettings {
    todo!()
}
impl VisualSettings {
    /// These settings in an area whose look file sets `area`. The look file
    /// gives the value the area wants where the player keeps the default. A
    /// player who moved the exposure keeps their offset from the default,
    /// and a player who moved a strength keeps their share of it. Each value
    /// stays in its option's range.
    fn in_area(mut self, area: &AreaVisual) -> Self {
        todo!()
    }
}
impl Default for VisualSettings {
    fn default() -> Self {
        todo!()
    }
}
/// Returns `*visual` when present, else `VisualSettings::default()` (avoids `Option::unwrap_or_default`).
pub(crate) fn active(visual: Option<&VisualSettings>) -> VisualSettings {
    todo!()
}
/// Whether Initiative 5 screen-space & ray-tracing budget optimizations are enabled.
/// Default `on`; set `KJK_SS_OPT=off` to restore baseline behavior for A/B testing.
pub fn ss_opt_enabled() -> bool {
    todo!()
}
/// Optional startup `KJK_*` environment overrides so CI/capture scripts keep
/// precedence over saved settings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EnvOverrides {
    pub tonemap: Option<TonemapMode>,
    pub bloom_strength: Option<f32>,
    pub exposure_bias: Option<f32>,
    pub dark_room_light: Option<f32>,
    pub pbr: Option<bool>,
    pub pbr_specular: Option<f32>,
    pub ao_quality: Option<AmbientOcclusion>,
    pub ao_strength: Option<f32>,
    pub phase5: Option<bool>,
    pub contact_shadows: Option<bool>,
    pub modern_water: Option<bool>,
    pub ssr_quality: Option<SsrQuality>,
    pub ssr_strength: Option<f32>,
    pub volumetrics_quality: Option<VolumetricsQuality>,
    pub volumetrics_strength: Option<f32>,
    pub soft_particles: Option<bool>,
    pub phase6: Option<bool>,
    pub rt_direct: Option<RtDirectMode>,
    pub rt_gi: Option<bool>,
    pub rt_gi_strength: Option<f32>,
    pub rt_reflections: Option<bool>,
    pub overlay_key: Option<OverlayKey>,
}
fn parse_bool(value: &str) -> bool {
    todo!()
}
fn parse_f32_clamped(value: &str, min: f32, max: f32) -> Option<f32> {
    todo!()
}
impl EnvOverrides {
    /// Cached process-wide overrides read once at startup.
    /// The perf server can change them while kjk runs (`live_env`); each
    /// change leaks one small copy.
    pub fn global() -> &'static Self {
        todo!()
    }
    /// Parses overrides from a lookup function (pure, testable in probes).
    pub fn parse_from(get: impl Fn(&str) -> Option<String>) -> Self {
        todo!()
    }
}
/// Packs `(pbr_specular, ao_strength)` into `LightList::visual_scales`.
///
/// Each half-word stores `(scale * 1000).round() + 1` so `0` decodes to `1.0`
/// in WGSL when `LightList` is default-initialized.
pub fn pack_visual_scales(pbr_specular: f32, ao_strength: f32) -> u32 {
    todo!()
}
/// Registers and extracts `VisualSettings` cleanly between main and render worlds.
pub struct VisualSettingsPlugin;
impl Plugin for VisualSettingsPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}
/// In a run without the game's settings (a viewer run), the area's look
/// file still tunes the default visual settings. With the settings,
/// `settings::follow_area` does this.
fn follow_area_without_settings(
    scene: Res<crate::scene::SceneContent>,
    mut visual: ResMut<VisualSettings>,
    mut area_visual: ResMut<AreaVisual>,
) {
    todo!()
}
#[cfg(feature = "probes")]
pub fn probes() -> sim::probe::Checks {
    todo!()
}
