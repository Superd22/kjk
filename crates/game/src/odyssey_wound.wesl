// The wound cap of a cut limb.
// Split out of the main surface shader, `odyssey.wesl`, which imports it.

import bevy_pbr::render::mesh_view_bindings::{view, globals};

@if(!PARTICLE_SURFACE) {

// The last steps of a surface's colour and alpha, after its light: the
// vertex colour, fog, the cut-outs, a clip's fade, the soft particles and
// an effect's glow. `lit` is the lit colour and `coverage` the alpha so
// far.
@if(WOUND_CAP) {
fn wound_hash2(p: vec2<f32>) -> vec2<f32> {
    let q = vec2<f32>(
        dot(p, vec2<f32>(127.1, 311.7)),
        dot(p, vec2<f32>(269.5, 183.3)),
    );
    return fract(sin(q) * 43758.5453);
}

fn wound_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = wound_hash2(i).x;
    let b = wound_hash2(i + vec2<f32>(1.0, 0.0)).x;
    let c = wound_hash2(i + vec2<f32>(0.0, 1.0)).x;
    let d = wound_hash2(i + vec2<f32>(1.0, 1.0)).x;
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn wound_fbm(p: vec2<f32>) -> f32 {
    return wound_noise(p) * 0.65 + wound_noise(p * 2.13 + vec2<f32>(11.7, 5.3)) * 0.35;
}

// Distance to nearest Voronoi cell border (0 right on a magma fissure, ~0.5 inside a crust island).
fn wound_voronoi_edge(p: vec2<f32>) -> f32 {
    let n = floor(p);
    let f = fract(p);
    var md1 = 8.0;
    var md2 = 8.0;
    for (var y = -1; y <= 1; y = y + 1) {
        for (var x = -1; x <= 1; x = x + 1) {
            let g = vec2<f32>(f32(x), f32(y));
            let o = wound_hash2(n + g);
            let r = g + o - f;
            let d = dot(r, r);
            if d < md1 {
                md2 = md1;
                md1 = d;
            } else if d < md2 {
                md2 = d;
            }
        }
    }
    return sqrt(md2) - sqrt(md1);
}

// Physically styled incandescent plasma-lava blackbody ramp in linear light:
// matte black -> dark ember red -> cherry red -> fiery lava orange -> molten solar gold -> blazing white-gold.
fn wound_blackbody(t_in: f32) -> vec3<f32> {
    let t = clamp(t_in, 0.0, 1.0);
    let dark_red    = vec3<f32>(0.42, 0.012, 0.001);
    let cherry_red  = vec3<f32>(0.92, 0.055, 0.003);
    let lava_orange = vec3<f32>(1.00, 0.34,  0.018);
    let solar_gold  = vec3<f32>(1.00, 0.76,  0.16);
    let white_gold  = vec3<f32>(1.00, 0.98,  0.86);
    if t < 0.28 {
        return mix(vec3<f32>(0.0), dark_red, t / 0.28);
    } else if t < 0.54 {
        return mix(dark_red, cherry_red, (t - 0.28) / 0.26);
    } else if t < 0.74 {
        return mix(cherry_red, lava_orange, (t - 0.54) / 0.20);
    } else if t < 0.89 {
        return mix(lava_orange, solar_gold, (t - 0.74) / 0.15);
    }
    return mix(solar_gold, white_gold, (t - 0.89) / 0.11);
}

struct WoundSample {
    albedo: vec3<f32>,
    emissive: vec3<f32>,
}

fn eval_wound_cap(raw_uv: vec2<f32>, rim_dist: f32, cut_seed: f32, heat: f32, kind: f32) -> WoundSample {
    let seed_off = vec2<f32>(cut_seed * 17.3, cut_seed * 29.1);
    let h = clamp(heat, 0.0, 1.0);
    // Fast cooled / raw path: skip Voronoi loops, fBM warp, sparkle, and blackbody
    // once a wound has finished cooling (~12x fewer fragment ALU ops on resting corpses!).
    if h <= 0.001 || kind >= 1.5 {
        let grain = wound_noise(raw_uv * 52.0 + seed_off);
        if kind < 0.5 {
            let crust = vec3<f32>(0.036, 0.030, 0.028) + vec3<f32>(0.044, 0.034, 0.030) * grain;
            return WoundSample(crust, vec3<f32>(0.0));
        } else if kind < 1.5 {
            let metal = vec3<f32>(0.14, 0.15, 0.17) + vec3<f32>(0.10, 0.11, 0.13) * grain;
            return WoundSample(metal, vec3<f32>(0.0));
        } else if kind < 2.5 {
            let flesh = vec3<f32>(0.36, 0.09, 0.085) + vec3<f32>(0.18, 0.055, 0.05) * grain;
            return WoundSample(mix(flesh * 1.25, flesh, rim_dist), vec3<f32>(0.0));
        }
        let steel = vec3<f32>(0.46, 0.48, 0.52) + vec3<f32>(0.18, 0.19, 0.20) * grain;
        return WoundSample(steel, vec3<f32>(0.0));
    }
    let grain = wound_fbm(raw_uv * 52.0 + seed_off);
    let warp = vec2<f32>(
        wound_fbm(raw_uv * 16.0 + seed_off),
        wound_fbm(raw_uv * 16.0 + seed_off + vec2<f32>(7.3, 13.1)),
    ) - vec2<f32>(0.5);
    let flicker = 0.93 + 0.07 * sin(globals.time * 18.0 + grain * 12.0 + cut_seed * 6.283185);
    let hot_mask = smoothstep(0.0, 0.04, h);
    // 0 = SaberFlesh, 1 = SaberMetal
    if kind < 0.5 {
        // Next-gen cauterized volcanic molten lava: blazing white-gold/orange on impact,
        // cooling rapidly through deep cherry-red embers into solid matte charred black.
        let vor1 = wound_voronoi_edge(raw_uv * 22.0 + warp * 0.45 + seed_off);
        let vor2 = wound_voronoi_edge(raw_uv * 48.0 - warp * 0.30 + seed_off * 1.7);
        let crack_d = min(vor1, vor2 * 1.35 + 0.05);
        let lava_open = pow(h, 1.25);
        let fissure_w = mix(0.04, 0.32, lava_open);
        let fissure = 1.0 - smoothstep(0.015, fissure_w, crack_d);
        let rim = 1.0 - smoothstep(0.0, 0.42 + 0.16 * grain, rim_dist);
        let crust_island = smoothstep(0.10, 0.34, crack_d) * smoothstep(0.08, 0.36, rim_dist);
        let core_lava = (1.0 - crust_island * 0.88) * (0.28 + 0.62 * grain) * pow(h, 1.75);
        let spark_n = wound_noise(raw_uv * 115.0 + vec2<f32>(globals.time * 2.4, -globals.time * 1.9) + seed_off);
        let sparkle = smoothstep(0.80, 0.97, spark_n) * pow(h, 1.8) * max(fissure, rim);
        let rim_t = rim * pow(h, 1.28);
        let vein_t = fissure * pow(h, 1.48);
        let temp = clamp(max(max(rim_t, vein_t), core_lava * 0.72) + sparkle * 0.32, 0.0, 1.0);
        let hot = temp * flicker * hot_mask;
        let char_shade = 0.55 + 0.45 * smoothstep(0.0, 0.22, crack_d);
        let crust = (vec3<f32>(0.036, 0.030, 0.028) + vec3<f32>(0.046, 0.036, 0.032) * grain) * char_shade;
        let albedo = mix(crust, vec3<f32>(0.15, 0.055, 0.025), rim * 0.35 * hot);
        let emissive = wound_blackbody(hot) * (pow(hot, 1.25) * (0.85 + 0.95 * rim + 0.95 * sparkle));
        return WoundSample(albedo, emissive);
    }
    // Droid / metal cut: blazing white-gold molten edge + hot slag veins over
    // dark sheared durasteel core, cooling rapidly through red coals to charred steel.
    let vor_m = wound_voronoi_edge(raw_uv * 24.0 + warp * 0.32 + seed_off);
    let lava_open = pow(h, 1.25);
    let molten_rim = 1.0 - smoothstep(0.0, 0.44 + 0.14 * grain, rim_dist);
    let slag_veins = (1.0 - smoothstep(0.015, mix(0.04, 0.28, lava_open), vor_m)) * pow(h, 1.50);
    let spark_n = wound_noise(raw_uv * 105.0 - vec2<f32>(globals.time * 2.1, globals.time * 1.7) + seed_off);
    let sparkle = smoothstep(0.82, 0.98, spark_n) * pow(h, 1.8) * max(molten_rim, slag_veins);
    let core_glow = (0.22 + 0.48 * grain) * pow(h, 1.75) * (1.0 - 0.55 * rim_dist);
    let temp = clamp(max(max(molten_rim * pow(h, 1.25), slag_veins * 0.92), core_glow) + sparkle * 0.30, 0.0, 1.0);
    let hot = temp * flicker * hot_mask;
    let metal = vec3<f32>(0.14, 0.15, 0.17) + vec3<f32>(0.10, 0.11, 0.13) * grain;
    let emissive = wound_blackbody(hot) * (pow(hot, 1.20) * (0.90 + 1.05 * molten_rim + 0.85 * sparkle));
    return WoundSample(metal, emissive);
}
}
}
