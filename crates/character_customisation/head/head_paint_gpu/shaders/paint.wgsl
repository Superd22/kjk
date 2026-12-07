// The paint pass: the layout's triangles drawn into the texture, each vertex at its layout point, so that each fragment has its own
// point of the head. It puts the layers together in this order: the base colour, the shading, the sheen, then one
// change of lightness that is the sum of the wrinkles, the forehead lines and the pores. The texel is written as packed sRGB bytes with an opaque alpha;
// texels no triangle covers keep a zero alpha, and the finish pass fills them. While the maps of `maps.wgsl` are on, the second target
// holds their gloss and tile mask, and the third the height in mm that the layers leave, with the skin's length in mm of one texel along
// u and along v. The finish pass turns the height's change between neighbouring texels into the normal.

struct VertexIn {
    @location(0) uv: vec2<f32>,
    // The sky light, the bump in millimetres, and the first two sheen weights.
    @location(1) a: vec4<f32>,
    // The third sheen weight, and the point of the head in millimetres.
    @location(2) b: vec4<f32>,
    // The form at its two scales in millimetres.
    @location(3) c: vec2<f32>,
    // KOTOR's painted structure: the change of L*, a* and b*, then the painted light and shade in L* for light skin.
    @location(4) d: vec4<f32>,
    // The painted light and shade in L* for dark skin.
    @location(5) e: f32,
    // The shift of where the painted face pictures are read, in layout units (`head::Follow`).
    @location(6) shift: vec2<f32>,
}

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) a: vec4<f32>,
    @location(1) b: vec4<f32>,
    @location(2) c: vec2<f32>,
    @location(3) d: vec4<f32>,
    @location(4) e: f32,
    @location(5) shift: vec2<f32>,
}

@vertex
fn vs_main(v: VertexIn) -> VertexOut {
    var out: VertexOut;
    out.clip = vec4<f32>(v.uv.x * 2.0 - 1.0, v.uv.y * 2.0 - 1.0, 0.0, 1.0);
    out.a = v.a;
    out.b = v.b;
    out.c = v.c;
    out.d = v.d;
    out.e = v.e;
    out.shift = v.shift;
    return out;
}

// The painted skin's fill: one triangle over the whole texture, drawn before the layout's triangles, so that texels between the layout's
// patches show the face picture instead of the background colour. The part of the lips that sits in a gap of our layout takes its paint
// there.
@vertex
fn vs_fill(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

struct PaintOut {
    @location(0) colour: u32,
    @location(1) maps: u32,
    // The height's bits, and the texel's length in mm along u and v as two 16-bit floats.
    @location(2) height: vec2<u32>,
}

// The share of the skin's grain, flecks and pore dots kept on the lips.
const LIP_GRAIN: f32 = 0.33;

@fragment
fn fs_fill(@builtin(position) clip: vec4<f32>) -> PaintOut {
    var out: PaintOut;
    out.colour = pack_srgb8(skin_oklab_compose(clip.xy));
    out.maps = MAPS_FLAT;
    out.height = vec2<u32>(0u);
    return out;
}

@fragment
fn fs_main(v: VertexOut) -> PaintOut {
    let pt = Point(v.a.x, v.a.y, vec3<f32>(v.a.z, v.a.w, v.b.x), v.b.yzw + frame.origin.xyz, v.c, v.d.xyz, v.d.w, v.e);
    let maps = maps_on();
    maps_height = 0.0;
    maps_gloss = 0.0;
    maps_tile = 0.0;
    crater_gleam = 0.0;
    crater_gleam_mean = 0.0;
    crater_shade = 0.0;
    crater_gleam_light = 0.0;
    if (maps) {
        maps_gloss = maps_skin_gloss(pt);
    }
    if (skin_oklab_on()) {
        // The layout's v runs up and the texture's rows run down.
        let follow = vec2<f32>(v.shift.x, -v.shift.y) * vec2<f32>(textureDimensions(skin_base_light));
        var c = skin_oklab_compose(v.clip.xy + follow);
        skin_tint = c;
        c = brows_apply(c, pt);
        c = facial_hair_apply(c, pt, v.clip.xy);
        var out: PaintOut;
        out.colour = pack_srgb8(c);
        out.maps = MAPS_FLAT;
        out.height = vec2<u32>(0u);
        return out;
    }
    // The colour under every layer. While the skin's colour zones act it changes from place to place, so the light the layers paint is
    // read against it and not against the frame's single base colour.
    var c = skin_texture_apply(under_apply(skin_base(pt), pt), v.clip.xy);
    skin_tint = c;
    if (frame.on.x != 0u) {
        c = shading_apply(c, pt);
    }
    if (frame.on.y != 0u) {
        c = sheen_apply(c, pt);
    }
    // The colour with the light that the shading and the sheen painted, which the pore layer's light grains follow.
    let lit_colour = c;
    lips_cover = 0.0;
    c = lips_apply(c, pt, v.clip.xy);
    // The lips lie over every pore, crater, grain and wrinkle, so those layers paint only the share of the pixel that the lips leave.
    let open_skin = 1.0 - lips_cover;
    if (frame.on.x != 0u) {
        c = shading_form_apply(c, pt, open_skin);
    }
    let height_before_pores = maps_height;
    let gloss_before_pores = maps_gloss;
    var shift = 0.0;
    if (frame.on.z != 0u) {
        if (maps) {
            // The fine lines are thin strokes 0.4 mm wide. At the creases' relief they stand out as scratches, so they take a smaller share.
            let parts = wrinkle_parts(pt);
            let w = parts.x + parts.y + lines_shift(pt);
            shift = shift + open_skin * maps_keep(w);
            maps_height = maps_height + open_skin * maps_params.relief.x * maps_params.relief.y * (w - (1.0 - MAPS_FINE_RELIEF) * parts.y);
        } else {
            shift = shift + open_skin * (wrinkle_shift(pt) + lines_shift(pt));
        }
    }
    if (frame.on.w != 0u) {
        shift = shift + open_skin * pore_shift(pt, skin_tint);
        crater_gleam = crater_gleam * open_skin;
        crater_gleam_mean = crater_gleam_mean * open_skin;
        crater_shade = crater_shade * open_skin;
        maps_tile = maps_tile * open_skin;
    }
    if (shift != 0.0) {
        c = skin_shift(c, shift, 0.0);
    }
    if (frame.on.w != 0u) {
        // A third of the skin's fine grain carries on over the lips, so the grain does not stop at their border. It fades out in the dark of the
        // mouth line and the corners, where a dot would push a near-black colour out of what a screen can show.
        let lab0 = srgb_to_lab(encode3(c));
        let dots = max(open_skin, LIP_GRAIN * smooth_step(15.0, 35.0, lab0.x)) * pore_dots(pt, v.clip.xy);
        if (dots.x != 0.0 || dots.y != 0.0 || dots.z != 0.0) {
            var lab = lab0 + vec3<f32>(dots.x + dots.z, dots.y, DOTS_YELLOW * dots.y);
            lab = vec3<f32>(lab.x, lab.yz * max(1.0 - FLECK_WHITE * dots.z, 0.0));
            c = decode3(lab_to_srgb(lab));
        }
    }
    if (frame.on.w != 0u && pore_glint_on()) {
        c = mix(c, pore_glint(c, pt, srgb_to_lab(encode3(lit_colour)).x - srgb_to_lab(encode3(skin_tint)).x), open_skin);
    }
    if (frame.on.w != 0u && pore_gleam_on()) {
        c = pore_gleam(c, srgb_to_lab(encode3(lit_colour)).x - srgb_to_lab(encode3(skin_tint)).x);
    }
    maps_height = mix(height_before_pores, maps_height, open_skin);
    maps_gloss = mix(gloss_before_pores, maps_gloss, open_skin);
    if (frame.on.x != 0u) {
        c = mix(c, shading_limit(c), open_skin);
    }
    c = eyes_apply(c, pt);
    c = brows_apply(c, pt);
    c = facial_hair_apply(c, pt, v.clip.xy);
    var out: PaintOut;
    out.colour = pack_srgb8(c);
    out.maps = MAPS_FLAT;
    out.height = vec2<u32>(0u);
    // The derivatives are taken while the control flow is the same for every pixel. They give the skin's length of one texel.
    let du = dpdx(pt.position_mm);
    let dv = dpdy(pt.position_mm);
    if (maps) {
        let lu = length(du);
        let lv = length(dv);
        var tile = 0.0;
        // A texel drawn as a single point has no derivatives: its length is left at zero, and it keeps a flat normal and no tile.
        if (lu > 1e-6 && lv > 1e-6) {
            tile = maps_tile;
        }
        out.maps = maps_pack(vec3<f32>(0.0, 0.0, 1.0), maps_gloss, tile);
        out.height = vec2<u32>(bitcast<u32>(maps_height), pack2x16float(vec2<f32>(lu, lv)));
    }
    return out;
}
