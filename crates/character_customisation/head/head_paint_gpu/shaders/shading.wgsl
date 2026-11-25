// The shading layer (`shading.rs`): darker in creases and lighter on bumps, from the sky light and the bump at a point.
// The lightness shift is the layer's strength times (SKY_GAIN * (sky - SKY_REFERENCE) + BUMP_GAIN * max(bump, 0)), and it is applied with
// `shift_lightness`.

struct ShadingParams {
    // The strength, the highlight whiteness, the sky gain in L* and the sky light at which the layer changes nothing.
    a: vec4<f32>,
    // The bump gain in L* per millimetre, the form's lightening and darkening in L* per millimetre, and the form's size from 0 to 1.
    b: vec4<f32>,
    // The strength of KOTOR's painted structure in lightness and in colour, the highlight limit in L* (0 is no limit), and the share of
    // the shade kept at the inner corners of the eyes.
    c: vec4<f32>,
}

@group(0) @binding(1) var<uniform> shading_params: ShadingParams;
@group(0) @binding(2) var<storage, read> shading_data: array<u32>;

fn shading_apply(c: vec3<f32>, pt: Point) -> vec3<f32> {
    var pattern = shading_params.a.z * (pt.sky - shading_params.a.w) + shading_params.b.x * max(pt.bump_mm, 0.0);
    if (pattern < 0.0) {
        pattern = pattern * shading_inner_keep(pt);
    }
    return skin_shift(c, shading_params.a.x * pattern + skin_front(pt), shading_params.a.y);
}

// How far the inner corners' change of shade reaches, as a Gaussian's standard deviation in mm.
const SOCKET_REACH_MM: f32 = 9.0;

// The share of every darkening the shading paints that the skin keeps at a point, by the inner corners of the eyes. Our eye sockets are
// deeper beside the nose than KOTOR's, so the sky term, the small creases and KOTOR's shared structure all paint the inner corner of each
// eye dark, where KOTOR keeps it light: on Male A4 they add up to 31 L* below the cheek, against 7 L* on KOTOR's head.
fn shading_inner_keep(pt: Point) -> f32 {
    if (marks.present.x == 0u || shading_params.c.w >= 1.0) {
        return 1.0;
    }
    let p = pt.position_mm;
    let inner = max(gauss(length(p - marks.eyes[1].xyz), SOCKET_REACH_MM), gauss(length(p - marks.eyes[3].xyz), SOCKET_REACH_MM));
    return mix(1.0, shading_params.c.w, inner);
}

// The share of a form term's lightening that goes toward white. The small ridges keep the skin's colour, as KOTOR paints them.
const FORM_WHITENESS: f32 = 0.1;

// The most a form term moves the lightness, in L*. The tight bends of the ear and the nostrils would otherwise turn white or black.
const FORM_LIMIT: f32 = 14.0;

// The small-scale form: lighter on small ridges and darker in small creases, on the skin the lips leave (`open_skin`). The 3 mm term is
// always on, and the 7 mm term is added by the share the size slider gives. A bump grows with the square of its scale for the same bend
// of the surface, so the 7 mm term is divided by (7 / 3)² to paint the same bend as strongly.
fn shading_form_apply(c: vec3<f32>, pt: Point, open_skin: f32) -> vec3<f32> {
    let form = pt.form_mm.x + shading_params.b.w * pt.form_mm.y * (9.0 / 49.0);
    let raw = shading_params.b.y * max(form, 0.0) + shading_params.b.z * min(form, 0.0) * shading_inner_keep(pt);
    var detail = open_skin * FORM_LIMIT * tanh(raw / FORM_LIMIT);
    // A ridge on skin that the layers before have already lit rolls off toward the highlight limit here, before the lightening is
    // applied. Lightening past it first would clip the red channel and turn the bridge of the nose yellow-green, which no later
    // darkening brings back.
    let k = shading_params.c.z;
    if (k > 0.0 && detail > 0.0) {
        let d = srgb_to_lab(encode3(c)).x - srgb_to_lab(encode3(skin_tint)).x;
        detail = max(k * tanh((d + detail) / k) - d, 0.0);
    }
    var out = skin_shift(c, detail, FORM_WHITENESS);
    var s = pt.structure * vec3<f32>(shading_params.c.x, shading_params.c.y, shading_params.c.y) * open_skin;
    if (s.x < 0.0) {
        s.x = s.x * shading_inner_keep(pt);
    }
    if (any(s != vec3<f32>(0.0))) {
        let lab = srgb_to_lab(encode3(out));
        out = decode3(lab_to_srgb(lab + s));
    }
    return out;
}

// The highlight limit: every layer's lightening of the skin, added up, rolls off toward the limit above the skin's own colour
// (`skin_tint`), as k tanh(d / k). KOTOR keeps its painted light within about 5 L* of the skin's middle tone for most of the face and leaves
// the rest to the game's light, so a painted highlight that reaches much higher turns white under the light. The colour keeps its a* and b*.
fn shading_limit(c: vec3<f32>) -> vec3<f32> {
    let k = shading_params.c.z;
    if (k <= 0.0) {
        return c;
    }
    let d = srgb_to_lab(encode3(c)).x - srgb_to_lab(encode3(skin_tint)).x;
    if (d <= 0.0) {
        return c;
    }
    return shift_lightness(c, k * tanh(d / k) - d, 0.0);
}
