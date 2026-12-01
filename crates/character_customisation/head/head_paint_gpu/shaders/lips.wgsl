// The lips (`head_paint::lips`), painted after the shading and the sheen and before the fine detail. The processor lays out the lip curves in the
// mouth's frame, every 0.25 mm along `u`, and a map of the head's frontmost surface over the mouth (see `layers/lips.rs`). Each pixel is
// placed in that frame, and its colour and lightness are computed from its distances to the borders and to the opening.

struct LipsParams {
    origin: vec4<f32>,
    across: vec4<f32>,
    up: vec4<f32>,
    forward: vec4<f32>,
    front: vec4<f32>,
    misc: vec4<f32>,
    natural: vec4<f32>,
    stick: vec4<f32>,
    shades: vec4<f32>,
    corners: vec4<f32>,
    halves: vec4<f32>,
    extra: vec4<f32>,
    // "Texture lips", "Upper lip lightness", "Lower lip lightness" and "Upper lip border shade".
    texture: vec4<f32>,
    // "Painted border", then three unused numbers.
    border: vec4<f32>,
}

@group(0) @binding(14) var<uniform> lips_params: LipsParams;
@group(0) @binding(15) var<storage, read> lips_data: array<f32>;
// The skin texture's painted lips in the layout, rows from the top, as 128 + 64 log2 of the ratio of each linear channel to the skin round
// the lips (`mh_skin_bake`). Alpha 0 means no texture was given.
@group(0) @binding(31) var lips_texture: texture_2d<f32>;

// How much the lips cover the skin at the pixel, from 0 to 1: the lip colour's share, which is 1 inside the mouth. `lips_apply` sets it,
// and the paint pass sets it to 0 first and then keeps the pores off the lips by it.
var<private> lips_cover: f32;

// How many samples on each side of a pixel's `u` the border distance looks at: 4 mm.
const LIPS_WINDOW: i32 = 16;
const LIPS_SEED: vec2<u32> = vec2<u32>(0x2F6B1D43u, 0x51ED2701u);

fn lips_count() -> i32 {
    return i32(lips_params.forward.w);
}

// A curve's `v` at sample i, clamped to the curve's ends: 0 is the upper border, 1 the lower border, 2 the opening.
fn lips_sample(curve: i32, i: i32) -> f32 {
    let n = lips_count();
    return lips_data[curve * n + clamp(i, 0, n - 1)];
}

fn lips_curve(curve: i32, u: f32) -> f32 {
    let t = (u - lips_params.across.w) / lips_params.up.w;
    let i = i32(floor(t));
    return mix(lips_sample(curve, i), lips_sample(curve, i + 1), t - f32(i));
}

// The distance from (u, v) to a curve, over the samples within 4 mm along `u`, positive on the side where `below` says the lip is.
fn lips_distance(curve: i32, u: f32, v: f32, below: bool) -> f32 {
    let t = (u - lips_params.across.w) / lips_params.up.w;
    let i0 = i32(floor(t));
    let step = lips_params.up.w;
    var best = 1e9;
    for (var i = i0 - LIPS_WINDOW; i <= i0 + LIPS_WINDOW; i = i + 1) {
        let a = vec2<f32>(lips_params.across.w + f32(i) * step, lips_sample(curve, i));
        let b = vec2<f32>(a.x + step, lips_sample(curve, i + 1));
        let ab = b - a;
        let ap = vec2<f32>(u, v) - a;
        let s = clamp(dot(ap, ab) / dot(ab, ab), 0.0, 1.0);
        best = min(best, length(ap - s * ab));
    }
    let side = v - lips_curve(curve, u);
    if ((side < 0.0) == below) {
        return best;
    }
    return -best;
}

// The frontmost surface's `w` at (u, v), or NaN where the map has none.
fn lips_front(u: f32, v: f32) -> f32 {
    let x = (u - lips_params.front.x) / lips_params.front.z;
    let y = (v - lips_params.front.y) / lips_params.front.z;
    let nu = i32(lips_params.front.w);
    let nv = i32(lips_params.misc.x);
    let ix = i32(floor(x));
    let iy = i32(floor(y));
    if (ix < 0 || iy < 0 || ix >= nu - 1 || iy >= nv - 1) {
        return 0.0;
    }
    let base = 3 * lips_count();
    let fx = x - f32(ix);
    let fy = y - f32(iy);
    var sum = 0.0;
    var weight = 0.0;
    for (var k = 0; k < 4; k = k + 1) {
        let dx = k & 1;
        let dy = k >> 1u;
        let w = lips_data[base + (iy + dy) * nu + ix + dx];
        let g = select(1.0 - fx, fx, dx == 1) * select(1.0 - fy, fy, dy == 1);
        if (w == w) {
            sum = sum + g * w;
            weight = weight + g;
        }
    }
    if (weight <= 0.0) {
        return 0.0;
    }
    return sum / weight;
}

// The fine vertical lines across a lip: dark strokes about 1 mm apart, each with its own place, strength and length from a hash.
fn lips_lines(u: f32, f: f32, lower: bool) -> f32 {
    let spacing = 1.05;
    let t = (u / (1.0 - 0.4 * f)) / spacing;
    let k = i32(floor(t));
    let lip = select(1, 0, lower);
    var sum = 0.0;
    for (var j = -1; j <= 1; j = j + 1) {
        let h = hash3(k + j, lip, 7, LIPS_SEED);
        if (hash_unit(h, 0u) < 0.2) {
            continue;
        }
        let centre = f32(k + j) + 0.5 + 0.7 * (hash_unit(h, 16u) - 0.5);
        let strength = 0.4 + 0.6 * hash_unit(h, 32u);
        let start = 0.05 + 0.35 * hash_unit(h, 48u);
        let end = 0.55 + 0.4 * hash_unit(hash3(k + j, lip, 11, LIPS_SEED), 0u);
        let across = gauss((t - centre) * spacing, 0.16);
        let along = smooth_step(start, start + 0.12, f) * (1.0 - smooth_step(end - 0.12, end, f));
        sum = sum + strength * across * along;
    }
    return min(sum, 1.0);
}

// Smooth value noise at (u, v) on a grid `cell` mm across, from -1 to 1, with its own seed `k`.
fn lips_noise(p: vec2<f32>, cell: f32, k: i32) -> f32 {
    let q = p / cell;
    let i = vec2<i32>(floor(q));
    let fr = q - floor(q);
    let s = fr * fr * (3.0 - 2.0 * fr);
    let a = hash_unit(hash3(i.x, i.y, k, LIPS_SEED), 0u);
    let b = hash_unit(hash3(i.x + 1, i.y, k, LIPS_SEED), 0u);
    let c = hash_unit(hash3(i.x, i.y + 1, k, LIPS_SEED), 0u);
    let d = hash_unit(hash3(i.x + 1, i.y + 1, k, LIPS_SEED), 0u);
    return 2.0 * mix(mix(a, b, s.x), mix(c, d, s.x), s.y) - 1.0;
}

// The lips' surface at (u, d): narrow ridges about 0.95 mm wide that run up the lip and lean in toward the middle of the mouth as they go, with a groove between each
// ridge and the next. u is across the mouth and d the distance from the line between the lips, both in mm. The ridges bend smoothly by a soft
// noise and vary in width, and each groove is broken into lengths of 2 to 4 mm of their own depth, with short gaps. Each lip has its own. x is
// the groove's darkness and y the light along the ridge's crest, both from 0 to 1.
fn lips_pads(u: f32, d: f32, lower: bool) -> vec2<f32> {
    let lip = select(5, 4, lower);
    let bend = 0.6 * lips_noise(vec2<f32>(0.6 * u, 0.3 * d), 2.5, 67 + lip) + 0.15 * lips_noise(vec2<f32>(u, 0.4 * d), 1.2, 71 + lip);
    // Each groove is aimed at a point on the middle line 36 mm from the opening, so that it stands about square to the lip's border: on the
    // lower lip its lower end leans in toward the chin, on the upper lip its upper end toward the nose, more and more toward the corners.
    let t = (u / (1.0 - min(d, 18.0) / 36.0) + bend) / 0.95 + 0.35 * lips_noise(vec2<f32>(u, 0.0), 2.0, 79 + lip);
    let k = i32(floor(t + 0.5));
    let x = t - f32(k);
    // the groove at the column's edge k, broken along d into lengths with their own depth
    let h0 = hash3(k, lip, 83, LIPS_SEED);
    let len = 2.0 + 2.0 * hash_unit(h0, 0u);
    let s = d / len + hash_unit(h0, 16u);
    let si = i32(floor(s));
    let sf = s - f32(si);
    let h1 = hash3(k, si, 89 + lip, LIPS_SEED);
    let depth = select(0.25 + 0.75 * hash_unit(h1, 0u), 0.0, hash_unit(h1, 16u) < 0.25);
    let ends = smooth_step(0.0, 0.2, sf) * (1.0 - smooth_step(0.8, 1.0, sf));
    let groove = depth * ends * gauss(x * 0.8, 0.06 + 0.04 * hash_unit(h1, 32u));
    // The pad between two grooves is lit in cells about 0.9 to 1.3 mm long, each with its own brightness and fading softly into the next, so
    // the light on the lip breaks into small patches. Each cell is lit across most of the pad's width and lightest in its middle.
    let pad = k + select(0, -1, x < 0.0);
    let hp = hash3(pad, lip, 107, LIPS_SEED);
    let pitch = 0.9 + 0.4 * hash_unit(hp, 0u);
    let r = d / pitch + hash_unit(hp, 16u);
    let ri = i32(floor(r));
    let rf = r - f32(ri);
    let edge = min(rf, 1.0 - rf) * pitch;
    let h2 = hash3(pad, ri, 97 + lip, LIPS_SEED);
    let crest = (0.15 + 0.85 * hash_unit(h2, 0u)) * smooth_step(0.06, 0.4, abs(x)) * (0.4 + 0.6 * smooth_step(0.0, 0.4, edge));
    return vec2<f32>(min(groove, 1.0), crest);
}

// Shifts the lightness by `delta` L*. A darker colour keeps its hue but loses colour in step with the lightness, as a shadow does, so a
// deep shadow such as the inside of the mouth never turns a pure, clipped red.
fn lips_darken(c: vec3<f32>, delta: f32) -> vec3<f32> {
    if (delta >= 0.0) {
        return shift_lightness(c, delta, 0.0);
    }
    let lab = srgb_to_lab(encode3(c));
    let l = max(lab.x + delta, 0.0);
    return decode3(lab_to_srgb(vec3<f32>(l, lab.yz * min((l + 10.0) / (lab.x + 10.0), 1.0))));
}

// How much a pixel is the texture's lip, from its ratio to the skin round it: skin within 0.02 of the skin's colour in log2 is no lip, and
// a change of 0.12 or more is all lip.
var<private> lips_texture_cover: f32;
// How strongly the pixel is the texture's lip, from 0 where the texture's lip colour starts to fade in to 1 at its full strength.
var<private> lips_texture_strength: f32;

// The share of the texture's lips at the pixel, and the texture's lip colour on the colour `c`: `c` times the texture's ratio.
fn lips_texture_at(c: vec3<f32>, pixel: vec2<f32>) -> vec4<f32> {
    let dims = textureDimensions(lips_texture);
    let at = vec2<i32>(min(vec2<u32>(pixel * vec2<f32>(dims) / f32(frame.resolution)), dims - vec2<u32>(1u)));
    let t = textureLoad(lips_texture, at, 0);
    let ratio = (t.rgb * 255.0 - 128.0) / 64.0;
    lips_texture_strength = smooth_step(0.1, 0.8, max(max(abs(ratio.r), abs(ratio.g)), abs(ratio.b)));
    lips_texture_cover = smooth_step(0.02, 0.12, max(max(abs(ratio.r), abs(ratio.g)), abs(ratio.b)));
    return vec4<f32>(c * exp2(ratio), lips_params.texture.x * t.a);
}

fn lips_apply(c: vec3<f32>, pt: Point, pixel: vec2<f32>) -> vec3<f32> {
    if (lips_params.misc.y == 0.0) {
        return c;
    }
    let r = pt.position_mm - lips_params.origin.xyz;
    let x = dot(r, lips_params.across.xyz);
    let z = dot(r, lips_params.forward.xyz) + lips_params.origin.w;
    if (z <= 0.0) {
        return c;
    }
    let u = lips_params.origin.w * atan2(x, z);
    let v = dot(r, lips_params.up.xyz);
    let w = sqrt(x * x + z * z) - lips_params.origin.w;
    let first = lips_params.across.w;
    let last = first + f32(lips_count() - 1) * lips_params.up.w;
    if (u < first || u > last) {
        return c;
    }
    let v_up = lips_curve(0, u);
    let v_lo = lips_curve(1, u);
    let v_op = lips_curve(2, u);
    let soft = lips_params.misc.z;
    let margin = 6.0 + soft;
    if (v > v_up + margin || v < v_lo - margin) {
        return c;
    }
    // The border wobbles by up to about a quarter of a millimetre either way, so it is not a perfect curve.
    let wobble = 0.25 * lips_noise(vec2<f32>(u, v), 2.0, 101);
    let d_up = lips_distance(0, u, v, true) + wobble;
    let d_lo = lips_distance(1, u, v, false) + wobble;
    let d = min(d_up, d_lo);
    let c0 = lips_params.corners.xy;
    let c1 = lips_params.corners.zw;
    let past = max(c0.x - u, u - c1.x);

    // Inside the mouth: points behind the frontmost surface, between the borders, take the lip colour wherever they are.
    let depth = lips_front(u, v) - w;
    let between = smooth_step(0.5, 1.5, min(v_up - v, v - v_lo)) * (1.0 - smooth_step(-1.0, 1.0, past));
    let inside = smooth_step(1.0, 3.0, depth) * between;
    // The border keeps its width out to the corners, and a thin band of lip colour runs along the opening right to each corner's point,
    // where the two borders meet and the band between them is thinner than the border's blend. KOTOR paints its lips to that point.
    let half_w = select(lips_params.halves.y, lips_params.halves.x, u < 0.0);
    let out_share = abs(u) / max(half_w, 1.0);
    let point_band = (1.0 - smooth_step(0.3, 0.7, abs(v - v_op))) * (1.0 - smooth_step(-0.3, 0.3, past)) * smooth_step(0.7, 0.9, out_share);
    let alpha = max(max(smooth_step(-0.5 * soft, 0.5 * soft, d), inside), point_band);
    lips_cover = alpha;
    if (alpha <= 0.0 && d < -(soft + 3.0) && past > 4.0) {
        return c;
    }

    // Which lip, and how far across it: 0 at the opening and 1 at the border.
    let m = v - v_op;
    let is_up = smooth_step(-0.4, 0.4, m);
    let f_up = clamp(m / max(v_up - v_op, 0.5), 0.0, 1.0);
    let f_lo = clamp(-m / max(v_op - v_lo, 0.5), 0.0, 1.0);
    let f = mix(f_lo, f_up, is_up);
    let half = select(lips_params.halves.y, lips_params.halves.x, u < 0.0);
    let share = clamp(abs(u) / max(half, 1.0), 0.0, 1.0);
    let front_only = 1.0 - inside;
    // How far toward a corner, where both lips turn away from the light.
    let to_corner = smooth_step(0.4, 0.97, share);

    // The colour: the shaded skin colour turned by the natural lip shift, then the lipstick over it. The natural shift fades over the outer
    // 40% of each lip to 85% at its border, so the upper lip keeps its full height of colour, as KOTOR paints it. A fade to 50% at the
    // upper border made the top 1.5 mm of Bastila's upper lip read as skin. The lipstick keeps half of the shading's change of lightness,
    // so it still shows the lips' form.
    let lab = srgb_to_lab(encode3(c));
    let fade = 1.0 - 0.15 * smooth_step(0.6, 1.0, f) * front_only;
    let natural = decode3(lab_to_srgb(lab + fade * lips_params.natural.xyz));
    let shade = lab.x - srgb_to_lab(encode3(frame.base.xyz)).x;
    let stick = decode3(lab_to_srgb(lips_params.stick.xyz + vec3<f32>(0.5 * shade, 0.0, 0.0)));
    let lip = mix(natural, stick, lips_params.misc.w);
    var out = mix(c, lip, alpha);
    // The texture's lips replace the natural colour by the share "Texture lips" gives, over their own border, and the lipstick still lies
    // over them. The painted lines, liner, rim and mottling below fade by the same share, because the texture paints its own.
    let tex = lips_texture_at(c, pixel);
    // "Painted border": the texture's lips stop at the painted border. Inside it, past the texture's lip mask (its alpha), the natural
    // colour fills the lips, so the lips take the painted border's shape.
    let tex_share = tex.w * mix(1.0, alpha, lips_params.border.x);
    let own = 1.0 - tex_share;
    if (tex_share > 0.0) {
        out = mix(out, mix(tex.rgb, stick, alpha * lips_params.misc.w), tex_share);
        // The pores and the skin's layers stop at the texture's lips and not at the painted border, which can lie 2 mm further out.
        lips_cover = mix(alpha, max(lips_texture_cover, inside), tex_share);
    }

    let lip_shade = lips_params.natural.w;
    var dark = -max(lip_shade, 0.0) * alpha * is_up - max(-lip_shade, 0.0) * alpha * (1.0 - is_up);
    // Each of the texture's lips made lighter or darker, in step with the texture's own lip colour, so the change fades out with it.
    dark = dark + mix(lips_params.texture.z, lips_params.texture.y, is_up) * tex_share * max(lips_texture_strength, inside);
    // The top half of the upper lip darkened toward its border, over whatever lip colour lies there.
    dark = dark - lips_params.texture.w * smooth_step(0.4, 0.9, f_up) * is_up * lips_cover * front_only;
    // The share of `dark` that is a crease or a ridge of the lips and not a broad shade: the mouth line, the liner, the light rim of the
    // border, the shadow under the lower lip and the fine lines. With the lips' roll it is the lips' relief in the maps.
    var relief = 0.0;
    // The mouth line along the opening, fading out 4 mm past each corner, and a shadow round each corner.
    let taper = 1.0 - smooth_step(-0.5, 1.0, past);
    // The line widens a little toward the corners and stops at them, with a small soft shadow in each corner.
    let corner = min(length(vec2<f32>(u, v) - c0), length(vec2<f32>(u, v) - c1));
    // It is a soft shadow band about 1.5 mm tall with a darker core, not a drawn line.
    let line_w = 0.35 + 0.25 * share * share;
    let band = 0.55 * exp(-(m * m) / (line_w * line_w)) + 0.45 * exp(-(m * m) / (4.0 * line_w * line_w));
    let mouth_line = lips_params.shades.x * (1.0 + 0.15 * share) * max(band * taper, 0.35 * gauss(corner, 1.3));
    dark = dark - mouth_line;
    relief = relief - mouth_line;
    // Deeper inside the mouth the lip darkens, to 35 L* darker 10 mm in, with the mouth line's darkness on top.
    dark = dark - (35.0 + 0.4 * lips_params.shades.x) * smooth_step(2.0, 10.0, depth) * between;
    // The liner: a thin dark band just inside the border.
    let liner_w = max(0.3, 0.4 * soft);
    // The liner and the light rim outline the lips over the texture's lips too: they are the painted style, not the texture's detail.
    let liner = lips_params.shades.y * gauss(d - liner_w, liner_w) * front_only;
    dark = dark - liner;
    relief = relief - liner;
    // The light rim just outside the border, along the upper lip, and a fifth as strong along the lower lip, where KOTOR paints almost
    // none.
    // It fades out over the outer 20% of each side, where the lips thin to a point and a rim would lie over the lip itself.
    let rim = gauss(d + 0.5 * soft + 0.5, 0.45) * select(0.2, 1.0, d_up < d_lo) * taper * (1.0 - smooth_step(0.8, 1.0, out_share));
    let rim_light = lips_params.shades.z * rim * front_only;
    dark = dark + rim_light;
    relief = relief + rim_light;
    // The soft shadow under the lower lip.
    let under = lips_params.extra.y * gauss(d_lo + 1.5 + 0.5 * soft, 1.2) * select(0.0, 1.0, d_lo < 0.5) * (1.0 - smooth_step(0.5, 1.0, share)) * front_only;
    // It is a shadow cast by the lower lip with a hard edge where the lip ends, so it stays out of the relief.
    dark = dark - under;
    // The fine lines, stronger on the lower lip, and deeper on a wet lip.
    let gloss = lips_params.extra.x;
    let lines = select(0.6 * lips_lines(u, f_up, false), lips_lines(u, f_lo, true), m < 0.0);
    let fine = own * lips_params.shades.w * (1.0 + 0.6 * gloss) * lines * alpha * front_only * (1.0 - smooth_step(0.75, 1.0, share));
    dark = dark - fine;
    relief = relief - fine;
    // The creases: each a groove with a lighter ridge beside it, on both lips (40% as deep on the upper lip), fading over the outer 20% of each side. `broken` is how much
    // of the lips' light survives at the pixel: the creases and soft patches cut the painted light and the gloss into separate streaks.
    // The texture is too coarse for creases, so they keep 40% of their depth under it.
    let crease_depth = (1.0 - 0.6 * tex_share) * lips_params.halves.z;
    var broken = 1.0;
    var pad_top = 0.0;
    var crest_band = 0.0;
    if (crease_depth > 0.0) {
        let cr = select(0.33 * lips_pads(u, m, false), lips_pads(u, -m, true), m < 0.0);
        pad_top = cr.y;
        let on_lip = alpha * front_only * (1.0 - smooth_step(0.8, 1.0, share)) * smooth_step(0.3, 1.0, abs(m));
        let groove = crease_depth * cr.x * on_lip;
        // The crests catch the light in a band across the middle of the lower lip, and in a thinner one along the upper lip under its border.
        crest_band = select(0.6 * gauss(f_up - 0.72, 0.14), gauss(f_lo - 0.45, 0.2), m < 0.0) * (1.0 - smooth_step(0.45, 0.9, share));
        let ridge = crease_depth * cr.y * on_lip * (0.2 + 0.8 * crest_band);
        dark = dark - groove + ridge;
        relief = relief - groove + ridge;
        let patches = smooth_step(-0.2, 0.6, lips_noise(vec2<f32>(u, v), 1.3, 43));
        broken = 1.0 - min(crease_depth / 10.0, 1.0) * clamp(0.75 * cr.x + 0.45 * patches, 0.0, 0.85);
    }

    // The form. Each lip is a roll lit from the front and above. The lower lip is lightest a little below its middle and darker toward
    // the opening, its border and the corners. The upper lip faces down, so the darker upper lip slider darkens it as a whole, and a soft
    // lighter roll runs along its upper half, with a darker band just above the opening. `hl` is the lower lip's light, from its darkest
    // edge to its lightest middle.
    let hl = lips_params.stick.w;
    let lower_form = hl * (1.3 * gauss(f_lo - 0.48, 0.22) * (1.0 - 0.6 * to_corner) - 0.3 - 0.5 * (1.0 - smooth_step(0.0, 0.3, f_lo)) - 0.3 * smooth_step(0.75, 1.0, f_lo));
    let upper_form = hl * (0.45 * gauss(f_up - 0.62, 0.18) * (1.0 - to_corner) - 0.15 - 0.45 * (1.0 - smooth_step(0.0, 0.4, f_up)));
    var form = (mix(lower_form, upper_form, is_up) - (0.3 * hl + 2.0) * to_corner) * alpha * front_only;
    // While the light comes from the maps, the creases and the roll become the lips' relief, and the colour keeps only a share of their
    // painted light and shade. The lips take their own gloss in the mask, more on a wet lip and less toward the corners.
    let maps = maps_on();
    if (maps) {
        maps_height = maps_height + maps_params.relief.x * maps_params.relief.z * (relief + form);
        dark = dark - relief + maps_keep(relief);
        form = maps_keep(form);
        maps_gloss = mix(maps_gloss, clamp(maps_params.gloss.w * (0.5 + gloss), 0.0, 1.0), clamp(alpha * front_only * (1.0 - 0.6 * to_corner), 0.0, 1.0));
    }
    dark = dark + min(form, 0.0);
    out = lips_darken(out, dark);
    // Each mouth corner sits in a soft shadow about 5 mm wide along the line between the lips and 3 mm tall, half as dark as the mouth line
    // at its middle, which also covers the skin just
    // past the corner, where the shape's lips often reach further than the painted ones. It is a shadow, so it takes the colour out with
    // the light, by a third at its middle, and at least in step with the lightness, so that a deep shadow never turns a pure, clipped red.
    let flat = vec2<f32>(1.0, 1.7);
    let corner_flat = min(length((vec2<f32>(u, v) - c0) * flat), length((vec2<f32>(u, v) - c1) * flat));
    let corner_shade = 0.5 * lips_params.shades.x * gauss(corner_flat, 2.5) * (1.0 - 0.5 * alpha);
    if (corner_shade > 0.0) {
        let cl = srgb_to_lab(encode3(out));
        let l = max(cl.x - corner_shade, 0.0);
        out = decode3(lab_to_srgb(vec3<f32>(l, cl.yz * min(l / max(cl.x, 1.0), 1.0 - min(corner_shade / 50.0, 0.35)))));
    }
    // The mouth line is a shadow, so it takes some colour out as it darkens, down to 64% of the colour at 18 L*. Darkening alone would keep
    // the lip's redness and paint the corners a deep red.
    if (mouth_line > 0.0) {
        let ml = srgb_to_lab(encode3(out));
        out = decode3(lab_to_srgb(vec3<f32>(ml.x, ml.yz * clamp(1.0 - mouth_line / 50.0, 0.6, 1.0))));
    }
    if (form > 0.0) {
        out = shift_lightness(out, form * broken, 0.15);
    }

    // KOTOR's baked lower lip, from the line down: a wet band about 2 mm tall starting 1 mm under the line that shows the lip's redder, darker inner side, then a
    // nearly white painted light about 4 mm under the line, palest in the middle. Both fade toward the corners. At 0 neither paints.
    let below = -m;
    let lower_only = (1.0 - is_up) * alpha * front_only;
    let wet = lips_params.extra.z * gauss(below - 1.8, 1.1) * lower_only * (1.0 - smooth_step(0.6, 0.95, share));
    if (wet > 0.0) {
        let wl = srgb_to_lab(encode3(out));
        out = decode3(lab_to_srgb(vec3<f32>(max(wl.x - 0.8 * wet, 0.0), wl.y + 0.6 * wet, wl.z + 0.5 * wet)));
    }
    // The light is a broad soft glow, brightest in the middle. A third as much lies along the upper lip just inside its border, most
    // under the Cupid's bow.
    let lower_light = gauss(below - 4.0, 1.6) * lower_only * (0.25 + 0.75 * gauss(share, 0.3)) * (1.0 - smooth_step(0.5, 0.9, share));
    let upper_light = 0.35 * gauss(f_up - 0.8, 0.12) * is_up * alpha * front_only * (0.4 + 0.6 * gauss(share, 0.25)) * (1.0 - smooth_step(0.5, 0.9, share));
    let painted_light = lips_params.extra.w * (lower_light + upper_light) * broken;
    if (painted_light > 0.0) {
        out = shift_lightness(out, painted_light, 0.8);
    }

    // The mottling: soft patches about 1.5 mm and 0.6 mm across, each a little lighter or darker, and redder or paler by as much.
    let mottle = own * lips_params.halves.w;
    if (mottle > 0.0) {
        let p = vec2<f32>(u, v);
        let n_l = 0.65 * lips_noise(p, 1.5, 47) + 0.35 * lips_noise(p, 0.6, 53);
        let n_a = 0.65 * lips_noise(p, 1.5, 59) + 0.35 * lips_noise(p, 0.6, 61);
        let k = mottle * alpha * front_only * (1.0 - smooth_step(0.8, 1.0, share));
        let ml = srgb_to_lab(encode3(out));
        // The patches' change of colour fades out in the dark of the mouth line, where it would push a near-black colour out of range.
        let ka = k * smooth_step(10.0, 35.0, ml.x);
        out = decode3(lab_to_srgb(vec3<f32>(max(ml.x + k * n_l, 0.0), ml.y + ka * n_a, ml.z + 0.5 * ka * n_a)));
    }

    // The pads' sheen: a whitish light on each pad inside the band, up to 56 L* on a fully wet lip at its brightest pad, which turns the band silver on a dark lip.
    // The creases only switch it on, so deep grooves do not make it brighter.
    if (crease_depth > 0.0) {
        let sheen = 45.0 * min(crease_depth / 4.0, 1.0) * pow(pad_top, 1.5) * crest_band * (0.25 + gloss) * alpha * front_only * select(1.0, maps_params.kept.y, maps);
        if (sheen > 0.0) {
            out = shift_lightness(out, sheen, 0.55);
        }
    }

    // The gloss: whitish light where the lower lip's fullest part faces the viewer, mostly on either side of the middle, broken up by the
    // lip lines into thin vertical streaks and small bright specks, and a weaker light on the upper lip's roll. At 0 the lips are matte.
    if (gloss > 0.0) {
        // With creases on, the light breaks into a glint on the top of each pad instead of the thin streaks.
        let pads_on = min(crease_depth / 4.0, 1.0);
        let glint = pad_top * pad_top * pad_top;
        let streak_lo = mix(lips_lines(u + 0.52, f_lo, true), 1.6 * glint, pads_on);
        let streak_up = mix(lips_lines(u + 0.52, f_up, false), 1.2 * glint, pads_on);
        let cell = vec2<f32>(u, v) / 0.6;
        let ci = vec2<i32>(floor(cell));
        var speck = 0.0;
        for (var k = 0; k < 4; k = k + 1) {
            let cc = ci + vec2<i32>(k & 1, k >> 1u);
            let h = hash3(cc.x, cc.y, 23, LIPS_SEED);
            if (hash_unit(h, 0u) < 0.35) {
                let at = vec2<f32>(cc) + vec2<f32>(hash_unit(h, 16u), hash_unit(h, 32u)) - 0.5;
                speck = max(speck, (0.5 + 0.5 * hash_unit(h, 48u)) * gauss(length(cell - at) * 0.6, 0.17));
            }
        }
        let sides = gauss(share - 0.33, 0.2) + 0.45 * gauss(share, 0.12);
        let zone_lo = gauss(f_lo - 0.45, 0.2) * sides * (1.0 - is_up);
        let zone_up = 0.45 * gauss(f_up - 0.62, 0.1) * gauss(share - 0.28, 0.2) * is_up;
        // The streaks and specks grow faster than the broad light, so a little gloss is a soft sheen and only a wet lip sparkles.
        let sharp = gloss * gloss;
        let wet = 40.0 * gloss * (zone_lo * (0.45 + 0.9 * sharp * streak_lo + 0.45 * sharp * speck) + zone_up * (0.45 + 0.6 * sharp * streak_up + 0.3 * sharp * speck));
        let spec = wet * broken * alpha * front_only * (1.0 - to_corner) * select(1.0, maps_params.kept.y, maps);
        if (spec > 0.0) {
            out = shift_lightness(out, spec, 0.4 + 0.3 * gloss);
        }
    }
    return out;
}
