// The skin's colour under light and its colour zones (`skin.rs`). `skin_base` gives the colour under every layer, with the zones' melanin
// and blood. `skin_shift` changes a colour's lightness as `shift_lightness` does, and moves its colour along the skin's own colours: the
// shade dims the light, turns toward the skin's reddest hue, the light gets more colourful, and only strong light goes toward white. With
// every slider at zero both give exactly the colours of before.

const SKIN_TABLE_U: u32 = 9u;
const SKIN_TABLE_B: u32 = 13u;
const SKIN_BLOOD_LOW: f32 = -0.04;
const SKIN_BLOOD_HIGH: f32 = 0.08;
const SKIN_ZONE_BLOOD: f32 = 0.03;
const SKIN_ZONE_MELANIN_LOG2: f32 = 0.3;

struct SkinParams {
    on: vec4<u32>,
    light: vec4<f32>,
    zones_a: vec4<f32>,
    zones_b: vec4<f32>,
    zones_c: vec4<f32>,
    // The standard deviations of the lightness grain in L*, the red grain in a* and the yellow grain in b*, and the grain's size in mm.
    grain: vec4<f32>,
    // Whether the skin texture acts, its detail's strength, the detail's share that changes colour, and one unused number.
    texture: vec4<f32>,
    // The colours under the skin: red cheeks, red nose, red ears, red chin and upper lip, then yellow over bone, blue under the eyes,
    // blue-grey jaw and the zones' size.
    under_a: vec4<f32>,
    under_b: vec4<f32>,
    // Whether the colours under the skin act, and three unused numbers.
    under_on: vec4<u32>,
    // The painted light and shade's strength, the strength of its colour and its ridge highlights, and one unused number.
    light_shade: vec4<f32>,
    points: array<vec4<f32>, 18>,
    table: array<vec4<f32>, 117>,
    // Clean-room OKLab base-map compositor parameters:
    // oklab_a: (enabled, melanin, undertone, age)
    // oklab_b: (dark_side, alien_mix, alien_socket_dl, flush)
    // oklab_c: (alien_target.xyz, 0)
    // oklab_d: (alien_lip_delta.xyz, face_ages)
    // oklab_e: (face_med_lab.xyz, eye_shadow)
    oklab_a: vec4<f32>,
    oklab_b: vec4<f32>,
    oklab_c: vec4<f32>,
    oklab_d: vec4<f32>,
    oklab_e: vec4<f32>,
}

@group(0) @binding(20) var<uniform> skin_params: SkinParams;
// The skin texture's detail in the layout, rows from the top, as 128 + 64 log2 of the ratio of each linear channel to the texture's local
// mean, without the light painted into the texture (`mh_skin_bake`). Before a texture is given it is a single texel.
@group(0) @binding(30) var skin_texture_detail: texture_2d<f32>;
@group(0) @binding(32) var skin_base_light: texture_2d<f32>;
@group(0) @binding(33) var skin_base_dark: texture_2d<f32>;
@group(0) @binding(34) var skin_weather_delta: texture_2d<f32>;
// The face's change from young to 45 years, read with `skin_weather_delta` as its change to 70 when the face has its own ages.
@group(0) @binding(38) var skin_age_45: texture_2d<f32>;
@group(0) @binding(39) var skin_marks: texture_2d<f32>;
@group(0) @binding(35) var skin_masks_tex: texture_2d<f32>;
@group(0) @binding(36) var skin_base_medium: texture_2d<f32>;
@group(0) @binding(37) var skin_base_plain: texture_2d<f32>;

// ---- Clean-room OKLab base-map compositor (no sampler binding required) ----

fn skin_oklab_on() -> bool {
    return skin_params.oklab_a.x > 0.5;
}

fn oklab_cbrt(x: f32) -> f32 {
    return pow(max(x, 0.0), 1.0 / 3.0);
}

fn linear_to_oklab(rgb: vec3<f32>) -> vec3<f32> {
    let l = 0.4122214708 * rgb.r + 0.5363325363 * rgb.g + 0.0514459929 * rgb.b;
    let m = 0.2119034982 * rgb.r + 0.6806995451 * rgb.g + 0.1073969566 * rgb.b;
    let s = 0.0883024619 * rgb.r + 0.2817188376 * rgb.g + 0.6299787005 * rgb.b;
    let l_ = oklab_cbrt(l);
    let m_ = oklab_cbrt(m);
    let s_ = oklab_cbrt(s);
    return vec3<f32>(
        0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_,
        1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_,
        0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_,
    );
}

fn oklab_to_linear(lab: vec3<f32>) -> vec3<f32> {
    let l_ = lab.x + 0.3963377774 * lab.y + 0.2158037573 * lab.z;
    let m_ = lab.x - 0.1055613458 * lab.y - 0.0638541728 * lab.z;
    let s_ = lab.x - 0.0894841775 * lab.y - 1.2914855480 * lab.z;
    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;
    return clamp(
        vec3<f32>(
            4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
            -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
            -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
        ),
        vec3<f32>(0.0),
        vec3<f32>(1.0),
    );
}

fn bilinear_load(tex: texture_2d<f32>, pixel: vec2<f32>) -> vec4<f32> {
    let dims = vec2<f32>(textureDimensions(tex));
    let pos = clamp(pixel * dims / f32(frame.resolution) - vec2<f32>(0.5), vec2<f32>(0.0), dims - vec2<f32>(1.001));
    let p0 = vec2<i32>(floor(pos));
    let p1 = min(p0 + vec2<i32>(1), vec2<i32>(dims) - vec2<i32>(1));
    let f = fract(pos);
    let c00 = textureLoad(tex, p0, 0);
    let c10 = textureLoad(tex, vec2<i32>(p1.x, p0.y), 0);
    let c01 = textureLoad(tex, vec2<i32>(p0.x, p1.y), 0);
    let c11 = textureLoad(tex, p1, 0);
    return mix(mix(c00, c10, f.x), mix(c01, c11, f.x), f.y);
}

// How far the eye shadow's share reaches past the masks' sockets: their mask is soft at its edge, and at this many times its value
// the eye shadow takes the whole share.
const EYE_REACH: f32 = 3.0;

fn skin_oklab_compose(pixel: vec2<f32>) -> vec3<f32> {
    let melanin = skin_params.oklab_a.y;
    let undertone = skin_params.oklab_a.z;
    let age = skin_params.oklab_a.w;
    let ds = skin_params.oklab_b.x;
    let alien_mix = skin_params.oklab_b.y;
    let socket_dl = skin_params.oklab_b.z;
    let flush = skin_params.oklab_b.w;

    // The three tones are one person, painted from the light picture, so each carries its blush and eye shadow. The plain picture is the
    // light one without them, and their share that the flush leaves out is taken away from whichever tone is shown. Round the eyes, where
    // the masks' sockets lie, the eye shadow's share is taken away instead.
    let lab_l = linear_to_oklab(decode3(bilinear_load(skin_base_light, pixel).rgb));
    let lab_p = linear_to_oklab(decode3(bilinear_load(skin_base_plain, pixel).rgb));
    let lab_md = linear_to_oklab(decode3(bilinear_load(skin_base_medium, pixel).rgb));
    let lab_d = linear_to_oklab(decode3(bilinear_load(skin_base_dark, pixel).rgb));
    let m = bilinear_load(skin_masks_tex, pixel);

    var lab = select(mix(lab_md, lab_d, 2.0 * melanin - 1.0), mix(lab_l, lab_md, 2.0 * melanin), melanin < 0.5);
    let round_eyes = clamp(EYE_REACH * m.g, 0.0, 1.0);
    lab -= mix(1.0 - flush, 1.0 - skin_params.oklab_e.w, round_eyes) * (lab_l - lab_p);
    let skin_w = 1.0 - 0.7 * m.r;
    lab.y += -0.008 * undertone * skin_w;
    lab.z += 0.020 * undertone * skin_w;

    if (age > 0.001 && skin_params.oklab_d.w > 0.5) {
        // Each change is the log2 of the ratio of the old picture's colour to the young one's, in sRGB, so its gain in linear light is
        // about that ratio to the power 2.2. The age passes from young to 45 years and on to 70.
        let to_45 = 2.0 * (bilinear_load(skin_age_45, pixel).rgb - vec3<f32>(0.5));
        let to_70 = 2.0 * (bilinear_load(skin_weather_delta, pixel).rgb - vec3<f32>(0.5));
        let change = select(mix(to_45, to_70, 2.0 * age - 1.0), to_45 * (2.0 * age), age < 0.5);
        lab = linear_to_oklab(oklab_to_linear(lab) * exp2(2.2 * change));
    } else if (age > 0.001) {
        let wd = (bilinear_load(skin_weather_delta, pixel).rgb - vec3<f32>(0.5)) * vec3<f32>(0.60, 0.25, 0.25);
        lab.x += age * (1.0 - 0.25 * melanin) * wd.x * 1.15;
        lab.y += age * 0.45 * wd.y;
        lab.z += age * 0.45 * wd.z;
    }

    // The marks change the colour as the age does, by a ratio in linear light, so a freckle darkens dark skin in the same proportion.
    let marks = 2.0 * (bilinear_load(skin_marks, pixel).rgb - vec3<f32>(0.5));
    lab = linear_to_oklab(oklab_to_linear(lab) * exp2(2.2 * marks));

    if (alien_mix > 0.001) {
        let med = skin_params.oklab_e.xyz;
        let dL = lab.x - med.x;
        let orig_ab = lab.yz - med.yz;
        let env = clamp(1.0 - 1.4 * abs(dL), 0.45, 1.05);
        let alien_tgt = skin_params.oklab_c.xyz;
        let lip_d = skin_params.oklab_d.xyz;
        let alien_lab = vec3<f32>(
            alien_tgt.x + dL * 0.95 + socket_dl * m.g + lip_d.x * m.r,
            alien_tgt.y * env + orig_ab.x * 0.22 + lip_d.y * m.r,
            alien_tgt.z * env + orig_ab.y * 0.22 + lip_d.z * m.r,
        );
        lab = mix(lab, alien_lab, alien_mix);
    }

    if (ds > 0.001 && skin_params.oklab_c.w > 0.5) {
        // The Dark Side stages' pictures sink the sockets and paint the veins but leave the lips out. The colour drains from the whole
        // face here, lips included.
        // The stages grey the skin fully by half way, so the colour drains by then too.
        let drain = min(2.0 * ds, 1.0);
        lab.y *= (1.0 - 0.92 * drain);
        lab.z *= (1.0 - 0.88 * drain);
        lab.x -= 0.050 * drain * m.r;
    } else if (ds > 0.001) {
        lab.y *= (1.0 - 0.72 * ds);
        lab.z *= (1.0 - 0.62 * ds);
        lab.x += 0.09 * ds * (1.0 - m.g) * (1.0 - 0.7 * m.r);
        lab.z -= 0.010 * ds;
        lab += ds * m.g * vec3<f32>(-0.17, 0.012, -0.016);
        lab.x -= 0.055 * ds * m.b;
        lab.x -= 0.050 * ds * m.r;
        lab += ds * m.a * vec3<f32>(-0.16, 0.018, -0.014);
    }

    return oklab_to_linear(lab);
}

// The colour under the shading at the pixel being painted, which `skin_shift` takes its tint from. The paint pass sets it.
var<private> skin_tint: vec3<f32>;

fn skin_point(k: u32) -> vec3<f32> {
    return skin_params.points[k].xyz;
}

fn skin_table(i: u32, j: u32) -> vec3<f32> {
    return skin_params.table[j * SKIN_TABLE_U + i].xyz;
}

// How much a point lies in a ring round a segment: nothing within `inner` mm, all of it at `inner + 4` mm, fading outward over `sigma`.
fn skin_ring(d: f32, inner: f32, sigma: f32) -> f32 {
    return smooth_step(inner, inner + 4.0, d) * gauss(max(d - inner - 4.0, 0.0), sigma);
}

// The colour under every layer at a point: the base tone, with the zones' melanin and blood while they act.
fn skin_base(pt: Point) -> vec3<f32> {
    if (skin_params.on.y == 0u) {
        return frame.base.xyz;
    }
    let p = pt.position_mm;
    let s = skin_params.zones_c.y;
    let cheeks = max(gauss(length(p - skin_point(0u)), 13.0 * s), gauss(length(p - skin_point(1u)), 13.0 * s));
    let ears = max(gauss(length(p - skin_point(2u)), 14.0 * s), gauss(length(p - skin_point(3u)), 14.0 * s));
    let chin = gauss(length(p - skin_point(4u)), 10.0 * s);
    let forehead = gauss(length(p - (skin_point(5u) + 15.0 * skin_point(16u))), 22.0 * s);
    let nose = max(gauss(distance_to_segment(p, skin_point(6u), skin_point(7u)), 6.0 * s), gauss(length(p - skin_point(7u)), 9.0 * s));
    // The mouth's ring lies outside an ellipse through the two corners, 9 mm high above and below the mouth line, so that it stays off
    // the lips, whose natural colour the lip layer takes from the skin under them.
    let corners = skin_point(9u) - skin_point(8u);
    let half = max(0.5 * length(corners), 1.0);
    let rm = p - 0.5 * (skin_point(8u) + skin_point(9u));
    let ellipse = 9.0 * (length(vec2<f32>(dot(rm, corners / (2.0 * half)) / half, dot(rm, skin_point(16u)) / 9.0)) - 1.0);
    let mouth = skin_ring(ellipse, 0.0, 6.0 * s);
    let eye = min(distance_to_segment(p, skin_point(10u), skin_point(11u)), distance_to_segment(p, skin_point(12u), skin_point(13u)));
    let eyes = skin_ring(eye, 0.0, 8.0 * s);
    let r = p - skin_point(14u);
    let x = dot(r, skin_point(15u));
    let y = dot(r, skin_point(16u));
    let middle = gauss(x, 16.0 * s) * smooth_step(-135.0, -110.0, y) * (1.0 - smooth_step(45.0, 70.0, y));
    let a = skin_params.zones_a;
    let b = skin_params.zones_b;
    let m = skin_params.zones_c.x;
    let blood = SKIN_ZONE_BLOOD * (a.x * cheeks + a.y * nose + a.z * ears + a.w * mouth + b.x * chin - b.y * forehead + m * middle / 3.0);
    let u = SKIN_ZONE_MELANIN_LOG2 * (b.z * eyes + b.w * mouth + 0.5 * b.y * forehead - m * middle);
    let fu = clamp((u + 1.0) * 0.5, 0.0, 1.0) * f32(SKIN_TABLE_U - 1u);
    let fb = clamp((blood - SKIN_BLOOD_LOW) / (SKIN_BLOOD_HIGH - SKIN_BLOOD_LOW), 0.0, 1.0) * f32(SKIN_TABLE_B - 1u);
    let i0 = min(u32(floor(fu)), SKIN_TABLE_U - 2u);
    let j0 = min(u32(floor(fb)), SKIN_TABLE_B - 2u);
    let tu = fu - f32(i0);
    let tb = fb - f32(j0);
    let low = mix(skin_table(i0, j0), skin_table(i0 + 1u, j0), tu);
    let high = mix(skin_table(i0, j0 + 1u), skin_table(i0 + 1u, j0 + 1u), tu);
    return skin_grain(mix(low, high, tb), p);
}

// How far the skin texture's detail may lighten, darken and change the colour of a texel, as log2 ratios, after "Texture detail" scales
// it. A spot well inside the limits keeps its strength, and a stronger one bends toward the limit, so no strength turns a spot grey, raw or
// green. The light and dark limits are three times those `mh_skin_bake` holds the texture's own detail within, so at the default of 3 they
// hardly act. The colour limit is closer, because doubling a spot's colour shows sooner than doubling its lightness.
const SKIN_TEXTURE_LIGHTER: f32 = 0.3;
const SKIN_TEXTURE_DARKER: f32 = 0.54;
const SKIN_TEXTURE_COLOUR: f32 = 0.09;

fn soft_limit(x: f32, limit: f32) -> f32 {
    return limit * tanh(x / limit);
}

// The skin texture's detail at the texel being painted, under every other layer: the base colour multiplied by the detail. `pixel` is the
// fragment's position in the paint target, whose size is `frame.resolution`.
fn skin_texture_apply(c: vec3<f32>, pixel: vec2<f32>) -> vec3<f32> {
    let t = skin_params.texture;
    if (t.x == 0.0) {
        return c;
    }
    let dims = textureDimensions(skin_texture_detail);
    let at = vec2<i32>(min(vec2<u32>(pixel * vec2<f32>(dims) / f32(frame.resolution)), dims - vec2<u32>(1u)));
    let d = (textureLoad(skin_texture_detail, at, 0).rgb * 255.0 - 128.0) / 64.0;
    let grey = dot(d, vec3<f32>(0.2126, 0.7152, 0.0722));
    let light = select(soft_limit(t.y * grey, SKIN_TEXTURE_DARKER), soft_limit(t.y * grey, SKIN_TEXTURE_LIGHTER), grey >= 0.0);
    let colour = vec3<f32>(soft_limit(t.y * t.z * (d.r - grey), SKIN_TEXTURE_COLOUR), soft_limit(t.y * t.z * (d.g - grey), SKIN_TEXTURE_COLOUR), soft_limit(t.y * t.z * (d.b - grey), SKIN_TEXTURE_COLOUR));
    return c * exp2(vec3<f32>(light) + colour);
}

// The skin grain: three independent band-limited noises, one each for L*, a* and b*, with specks of the grain size and of half and a
// quarter of it. Gradient noise summed over three octaves at a gain of 0.5 has a standard deviation of about 0.18, which `SKIN_GRAIN_SD`
// divides out, so each slider is the standard deviation it paints.
const SKIN_GRAIN_SD: f32 = 0.18;
const SKIN_GRAIN_SEEDS: array<vec2<u32>, 3> = array<vec2<u32>, 3>(vec2<u32>(0x6A09E667u, 0x3C6EF372u), vec2<u32>(0xA54FF53Au, 0x510E527Fu), vec2<u32>(0x9B05688Cu, 0x1F83D9ABu));

fn skin_grain(c: vec3<f32>, p: vec3<f32>) -> vec3<f32> {
    let g = skin_params.grain;
    if (g.x == 0.0 && g.y == 0.0 && g.z == 0.0) {
        return c;
    }
    let n = vec3<f32>(
        fractal_noise(p, g.w, 3u, 0.5, SKIN_GRAIN_SEEDS[0]),
        fractal_noise(p, g.w, 3u, 0.5, SKIN_GRAIN_SEEDS[1]),
        fractal_noise(p, g.w, 3u, 0.5, SKIN_GRAIN_SEEDS[2]),
    );
    return decode3(lab_to_srgb(srgb_to_lab(encode3(c)) + g.xyz * n / SKIN_GRAIN_SD));
}

// The painted light from in front of the face, in L*: the head is taken as a cylinder about the face's up direction, whose radius is 0.78
// times the distance between the eyes' outer corners. Where the skin faces the front it is up to 12 L* lighter at 1, where it is turned
// halfway it is unchanged, and the far sides and the back of the head are up to 24 L* darker.
fn skin_front(pt: Point) -> f32 {
    let k = skin_params.zones_c.z;
    if (k == 0.0) {
        return 0.0;
    }
    let r = pt.position_mm - skin_point(14u);
    let x = dot(r, skin_point(15u));
    let z = dot(r, skin_point(17u));
    let radius = max(0.78 * length(skin_point(11u) - skin_point(13u)), 1.0);
    let facing = sqrt(max(1.0 - (x / radius) * (x / radius), 0.0));
    let front = clamp((facing - 0.75) / 0.25, -2.0, 1.0);
    return k * 12.0 * mix(-2.0, front, smooth_step(-90.0, -40.0, z));
}

// The skin's own colour direction from its tint: 1 on its strongest channel, 0 on its weakest, and 0 everywhere on a grey skin.
fn skin_direction() -> vec3<f32> {
    let top = max(max(skin_tint.x, skin_tint.y), skin_tint.z);
    if (top <= 1e-6) {
        return vec3<f32>(0.0);
    }
    let t = skin_tint / top;
    let low = min(min(t.x, t.y), t.z);
    if (low >= 0.9999) {
        return vec3<f32>(0.0);
    }
    return (t - vec3<f32>(low)) / (1.0 - low);
}

// Scales a colour so that its luminance is `y`.
fn skin_keep_luminance(c: vec3<f32>, y: f32) -> vec3<f32> {
    let now = luminance(c);
    if (now <= 1e-9) {
        return c;
    }
    return c * (y / now);
}

// `shift_lightness`, moved along the skin's own colours by the light sliders. The lightness of the result is the same.
fn skin_shift(c: vec3<f32>, delta_l: f32, whiteness: f32) -> vec3<f32> {
    if (skin_params.on.x == 0u || delta_l == 0.0) {
        return shift_lightness(c, delta_l, whiteness);
    }
    let k = skin_params.light;
    let y = luminance(c);
    if (y <= 1e-9) {
        return shift_lightness(c, delta_l, whiteness);
    }
    let l = srgb_to_lab(encode3(c)).x;
    let target_y = lightness_to_luminance(clamp(l + delta_l, 0.0, 100.0));
    let m = target_y / y;
    let dir = skin_direction();
    if (delta_l < 0.0) {
        let lab_way = shift_lightness(c, delta_l, whiteness);
        var out = mix(lab_way, c * m, k.x);
        if (k.y > 0.0) {
            let y_out = luminance(out);
            out = skin_keep_luminance(out * pow(vec3<f32>(m), -0.7 * k.y * dir), y_out);
        }
        return clamp(out, vec3<f32>(0.0), vec3<f32>(1.0));
    }
    let w = whiteness * mix(1.0, clamp((delta_l - 4.0) / 20.0, 0.0, 1.0), k.w);
    var out = shift_lightness(c, delta_l, w);
    if (k.z > 0.0) {
        // More colour at the same luminance: the colour moves away from the grey of its own luminance, by more where the light adds more.
        let y_out = luminance(out);
        out = vec3<f32>(y_out) + (out - vec3<f32>(y_out)) * pow(m, 0.6 * k.z);
    }
    return clamp(out, vec3<f32>(0.0), vec3<f32>(1.0));
}

// The colours under the skin (`head_paint::zones`), over the colour `c` at a point: each zone multiplies the linear colour by its tint, as
// a power of two per channel, times its slider and how far the point lies inside it.
const UNDER_RED: vec3<f32> = vec3<f32>(0.06, -0.10, -0.10);
const UNDER_YELLOW: vec3<f32> = vec3<f32>(0.03, 0.0, -0.17);
const UNDER_BLUE: vec3<f32> = vec3<f32>(-0.10, -0.15, -0.02);
const UNDER_BLUE_GREY: vec3<f32> = vec3<f32>(-0.10, -0.06, 0.0);

fn under_apply(c: vec3<f32>, pt: Point) -> vec3<f32> {
    if (skin_params.under_on.x == 0u) {
        return c;
    }
    let p = pt.position_mm;
    let a = skin_params.under_a;
    let b = skin_params.under_b;
    let s = b.w;
    let across = skin_point(15u);
    let up = skin_point(16u);
    let forward = skin_point(17u);
    let tip = skin_point(7u);
    let root = skin_point(6u);
    let chin = skin_point(4u);
    let mouth = 0.5 * (skin_point(8u) + skin_point(9u));
    // The cheeks, with the wings of the nose 13 mm to each side of its tip and 3 mm above it.
    let wings = max(gauss(length(p - (tip + 13.0 * across + 3.0 * up)), 6.0 * s), gauss(length(p - (tip - 13.0 * across + 3.0 * up)), 6.0 * s));
    let cheeks = max(max(gauss(length(p - skin_point(0u)), 15.0 * s), gauss(length(p - skin_point(1u)), 15.0 * s)), 0.8 * wings);
    let nose = max(0.6 * gauss(distance_to_segment(p, root, tip), 4.0 * s), gauss(length(p - tip), 8.0 * s));
    let ears = max(gauss(length(p - skin_point(2u)), 14.0 * s), gauss(length(p - skin_point(3u)), 14.0 * s));
    let lip_top = mix(tip, mouth, 0.55);
    let mouth_chin = max(gauss(length(p - chin), 12.0 * s), gauss(length(p - lip_top), 6.0 * s));
    let bone = max(max(gauss(length(p - (skin_point(5u) + 12.0 * up)), 25.0 * s), 0.8 * gauss(length(p - root), 8.0 * s)), 0.5 * gauss(length(p - chin), 10.0 * s));
    // Under each eye: a ring round the line from its inner to its outer corner, mostly below it, and a spot at its inner corner.
    var eyes = 0.0;
    for (var e = 0u; e < 2u; e++) {
        let inner = skin_point(10u + 2u * e);
        let outer = skin_point(11u + 2u * e);
        let below = 1.0 - 0.7 * smooth_step(-2.0, 4.0, dot(p - 0.5 * (inner + outer), up));
        eyes = max(eyes, max(below * skin_ring(distance_to_segment(p, inner, outer), 1.0, 6.0 * s), 0.7 * gauss(length(p - inner), 5.0 * s)));
    }
    // The beard's skin: from 4 mm below the nose's tip down to 15 mm below the chin, and from the ears forward.
    let r = p - skin_point(14u);
    let y = dot(r, up);
    let z = dot(r, forward);
    let tip_y = dot(tip - skin_point(14u), up);
    let chin_y = dot(chin - skin_point(14u), up);
    let jaw = (1.0 - smooth_step(tip_y - 14.0, tip_y - 4.0, y)) * smooth_step(chin_y - 30.0, chin_y - 15.0, y) * smooth_step(-80.0, -60.0, z);
    let red = a.x * cheeks + a.y * nose + a.z * ears + a.w * mouth_chin;
    let k = red * UNDER_RED + b.x * bone * UNDER_YELLOW + b.y * eyes * UNDER_BLUE + b.z * jaw * UNDER_BLUE_GREY;
    return light_shade_apply(c * exp2(k), pt);
}

// How a* and b* change for each L* of painted shade, then of painted light, on light skin, measured on KOTOR's 12 light player heads on
// 2026-12-05 (`light_fit`), over the face's skin and from the face's mean colour. The median shade loses 0.16 a* and 0.285 b* per L*
// darker, and the median light loses 0.042 a* and gains 0.10 b* per L* lighter.
const SHADE_RAMP_LIGHT: vec2<f32> = vec2<f32>(-0.16, -0.285);
const LIGHT_RAMP_LIGHT: vec2<f32> = vec2<f32>(0.042, -0.10);
// The face's mean L* on KOTOR's dark player heads, pmba01 and pfhb04, whose shade the dark skin's pattern was fitted to.
const DARK_FACE_MEAN: f32 = 30.0;
const DARK_LIGHT_COLOUR: f32 = 0.6;
// The ridge highlights' L* per millimetre that a ridge stands out at the 3 mm scale.
const RIDGE_GAIN: f32 = 6.0;

// The painted light and shade (`head_paint::light_shade`) over the coloured skin `c`: its L* change at the point, with the pattern and
// the colour change chosen by how light the skin is before the shade. KOTOR's light heads have cheeks of L* 61 to 84 in their textures
// and its dark heads 40 to 45, and our cheeks keep the skin's colour, so the choice turns from dark to light between L* 46 and 60.
//
// On KOTOR's dark heads, a* and b* grow and shrink in proportion to L*: pmba01's chroma is 0.45 times its L* over the face, 0.50 on the
// cheek, 0.48 on the lit tip of the nose and 0.39 under the jaw. That is how lit matte skin looks. Skin that turns paler as it gets
// lighter reads as a shine. Our dark base tones hold more colour for their lightness than KOTOR's, 0.69 times their L* on the head
// fitted to pmba01, so the light grows a* and b* by the change of L* to the power `DARK_LIGHT_COLOUR`, which brings that head's lit
// cheek and nose to KOTOR's chroma. The shade takes them down in proportion. On a dark skin darker than KOTOR's, its shade is scaled by the skin's L* over `DARK_FACE_MEAN`, so the jaw
// keeps the same share of its lightness that KOTOR's keeps.
fn light_shade_apply(c: vec3<f32>, pt: Point) -> vec3<f32> {
    let ls = skin_params.light_shade;
    let lab = srgb_to_lab(encode3(c));
    let light_skin = smooth_step(46.0, 60.0, lab.x);
    var dark = pt.light_shade_dark;
    if (dark < 0.0) {
        dark = dark * clamp(lab.x / DARK_FACE_MEAN, 0.0, 1.0);
    }
    var d = ls.x * mix(dark, pt.light_shade, light_skin);
    // Ridge highlights: lighter where the skin stands out of the skin round it at the 3 mm scale.
    d = d + ls.z * RIDGE_GAIN * max(pt.form_mm.x, 0.0);
    if (d == 0.0) {
        return c;
    }
    var ramp = SHADE_RAMP_LIGHT;
    if (d > 0.0) {
        ramp = LIGHT_RAMP_LIGHT;
    }
    let l = max(lab.x + d, 0.0);
    var on_dark = lab.yz * (l / max(lab.x, 1.0));
    if (d > 0.0) {
        on_dark = lab.yz * pow(l / max(lab.x, 1.0), DARK_LIGHT_COLOUR);
    }
    let on_light = lab.yz - d * ramp;
    let out = vec3<f32>(l, lab.yz + ls.y * (mix(on_dark, on_light, light_skin) - lab.yz));
    return clamp(decode3(lab_to_srgb(out)), vec3<f32>(0.0), vec3<f32>(1.0));
}
