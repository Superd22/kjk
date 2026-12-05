// The eyeball's light in viewer 2's shader (docs/research/2026-12-01-eye-shader-research.md on main). Iris depth, the catchlights and
// the light crescent are always on, with their sliders in the live paint's Eye paint tab (paintControls). The lid's shadow and the iris's
// relief are still tests, each behind its own switch in the Look tab, off at first. The live paint already draws the limbal ring, the eye white's
// tint and redness, the ring round the pupil and a painted catchlight, so they are not repeated here.
// - The upper lid's shadow on the eyeball, from the lid's edge on the current shape, darkening both the light and the highlights.
// - Iris depth: the iris is read as if it lay a few millimetres behind the eyeball's surface, so it shifts against the white as the view
//   turns.
// - Catchlights: a sharp highlight on the cornea, from a light fixed to the camera, from the scene's lights, or both.
// - Iris relief: the iris's fibres are raised as small bumps from the painted iris's light and dark, so the light catches them.
// - A light crescent in the lower part of the iris, where light from above comes out through the cornea (from the Arcane Vi rebuild on
//   80.lv), painted over the live paint's iris.
// The eyeball's points are in the head's frame in metres, with x across, y up and z forward, and its texture holds each eye seen from
// the front, left eye in the left half: a point (x, y) from the eye's centre, in units of the eye's radius, reads (x / 4 + 0.25 + half,
// y / 2 + 0.5) (sliders.js, eyeballMesh).
window.EyeShade = (function () {
  const LID_SAMPLES = 24;
  const S = {
    lid: false, lidDark: 0.55, lidSoft: 2.5,
    depthMm: 1.7,
    catchView: 1.2, catchLights: 1.2, catchSharp: 600,
    relief: false, reliefMm: 0.2,
    crescentStrength: 0.7, crescentSize: 1,
  };
  const U = {
    esLid0: { value: new Float32Array(LID_SAMPLES) }, esLid1: { value: new Float32Array(LID_SAMPLES) },
    esLow0: { value: new Float32Array(LID_SAMPLES) }, esLow1: { value: new Float32Array(LID_SAMPLES) },
    // per eye: the centre in metres and the half width over which the lid's samples spread
    esC0: { value: new THREE.Vector4() }, esC1: { value: new THREE.Vector4() },
    // per eye: the iris's centre and radius in the texture's front units, and the metres per front unit
    esIris0: { value: new THREE.Vector4(0, 0, 0.45, 0.012) }, esIris1: { value: new THREE.Vector4(0, 0, 0.45, 0.012) },
    esLidOn: { value: 0 }, esLidDark: { value: S.lidDark }, esLidSoft: { value: S.lidSoft / 1000 },
    esDepth: { value: 0 },
    esCatchView: { value: 0 }, esCatchLights: { value: 0 },  esCatchSharp: { value: S.catchSharp },
    esRelief: { value: 0 }, esCrescent: { value: 0 }, esCrescentSize: { value: 0.5 }, esPupilBase: { value: new THREE.Vector2(0.33, 0.33) },
  };
  let render = () => {};
  let current = null;
  function sync() {
    U.esLidOn.value = S.lid ? 1 : 0;
    U.esLidDark.value = S.lidDark;
    U.esLidSoft.value = S.lidSoft / 1000;
    U.esDepth.value = S.depthMm / 1000;
    U.esCatchView.value = S.catchView;
    U.esCatchLights.value = S.catchLights;
    U.esCatchSharp.value = S.catchSharp;
    U.esRelief.value = S.relief ? S.reliefMm / 1000 : 0;
    U.esCrescent.value = S.crescentStrength;
    U.esCrescentSize.value = S.crescentSize;
    render();
  }

  // ---------- the lid's edge ----------
  // The upper (or lower) lid's edge of one eye as LID_SAMPLES heights, in metres from the eye's centre, at evenly spaced places across
  // the eye from -half to +half. Each height is read off the edge's polyline where it crosses that place; places beyond the corners take
  // the corner's height.
  function lidHeights(pts, c, half) {
    const p = pts.map((q) => [q[0] - c[0], q[1] - c[1]]).sort((a, b) => a[0] - b[0]);
    const out = new Float32Array(LID_SAMPLES);
    for (let i = 0; i < LID_SAMPLES; i++) {
      const x = -half + (2 * half * i) / (LID_SAMPLES - 1);
      if (x <= p[0][0]) { out[i] = p[0][1]; continue; }
      if (x >= p[p.length - 1][0]) { out[i] = p[p.length - 1][1]; continue; }
      let k = 0;
      while (k < p.length - 2 && p[k + 1][0] < x) k++;
      const t = (x - p[k][0]) / Math.max(1e-9, p[k + 1][0] - p[k][0]);
      out[i] = p[k][1] + t * (p[k + 1][1] - p[k][1]);
    }
    return out;
  }
  // The lid's edge as seen from the front. The ring of edge vertices lies on the lid's rim, which rolls down in front of the eyeball, so
  // the lid covers the eyeball lower than the ring, and the lash band hangs lower still. At each sample, the upper lid's seen edge is the
  // lowest point of the skin or of the lash band above the eye's
  // centre that lies in front of the eyeball's surface, within 1.5 samples' spacing across (the lower lid's is the highest below the
  // centre). A sample with no such vertex keeps the ring's height.
  function seen(clouds, ell, half, upper, ring) {
    const { c, radii } = ell, out = Float32Array.from(ring), step = (2 * half) / (LID_SAMPLES - 1);
    const best = new Float32Array(LID_SAMPLES).fill(NaN);
    for (const [P, stride] of clouds) for (let o = 0; o + 2 < P.length; o += stride) {
      const dx = P[o] - c[0], dy = P[o + 1] - c[1], dz = P[o + 2] - c[2];
      if (Math.abs(dx) > half || Math.abs(dy) > 1.3 * radii[1] || (upper ? dy < 0 : dy > 0)) continue;
      const q = 1 - (dx / radii[0]) ** 2 - (dy / radii[1]) ** 2;
      if (q <= 0 || dz < radii[2] * Math.sqrt(q) - 0.0003) continue;
      const t = (dx + half) / step;
      for (let i = Math.max(0, Math.floor(t - 1.5)); i <= Math.min(LID_SAMPLES - 1, Math.ceil(t + 1.5)); i++) {
        if (Math.abs(i - t) > 1.5) continue;
        if (Number.isNaN(best[i]) || (upper ? dy < best[i] : dy > best[i])) best[i] = dy;
      }
    }
    for (let i = 0; i < LID_SAMPLES; i++) if (!Number.isNaN(best[i])) out[i] = upper ? Math.min(best[i], ring[i]) : Math.max(best[i], ring[i]);
    return out;
  }
  function lids(edges, world, ells, extra) {
    const clouds = [[world, 3], ...extra];
    ["L", "R"].forEach((key, e) => {
      const ed = edges.eyes[key], c = ells[e].c, half = 1.15 * ells[e].radii[0];
      const at = (v) => [world[3 * v], world[3 * v + 1], world[3 * v + 2]];
      const up = [], low = [];
      ed.edge.forEach((v, i) => (ed.lid[i] === "upper" ? up : low).push(at(v)));
      // the corners belong to both lids
      for (const v of [ed.inner_corner, ed.outer_corner]) if (v != null) { up.push(at(v)); low.push(at(v)); }
      U["esLid" + e].value = seen(clouds, ells[e], half, true, lidHeights(up, c, half));
      U["esLow" + e].value = seen(clouds, ells[e], half, false, lidHeights(low, c, half));
      U["esC" + e].value.set(c[0], c[1], c[2], half);
    });
  }

  // ---------- where the iris is in the eye's texture ----------
  // With the live paint, the painter says where it put each iris. With another paint, the iris is found as the disc of dark texels
  // round each eye's middle: texels darker than 75% of the eye white's lightness,
  // within 0.8 of the eye's radius from its centre. The disc's centre is their mean and its radius the one of a disc of their area.
  const found = new WeakMap();
  function irisOf(map) {
    if (!map || !map.image) return null;
    const key = map.image;
    if (found.has(key) && found.get(key).version === map.version) return found.get(key).iris;
    const W = 256, H = 128, cv = document.createElement("canvas");
    cv.width = W; cv.height = H;
    const g = cv.getContext("2d", { willReadFrequently: true });
    try { g.drawImage(map.image, 0, 0, W, H); } catch (e) { return null; }
    const px = g.getImageData(0, 0, W, H).data, iris = [];
    for (const e of [0, 1]) {
      const pts = [];
      for (let y = 0; y < H; y++) for (let x = e * W / 2; x < (e + 1) * W / 2; x++) {
        const u = (x + 0.5) / W, v = 1 - (y + 0.5) / H, qx = (u - 0.25 - 0.5 * e) * 4, qy = (v - 0.5) * 2;
        if (qx * qx + qy * qy > 0.64) continue;
        const o = 4 * (y * W + x);
        pts.push([qx, qy, 0.2126 * px[o] + 0.7152 * px[o + 1] + 0.0722 * px[o + 2]]);
      }
      const ls = pts.map((p) => p[2]).sort((a, b) => a - b), white = ls[Math.floor(0.9 * (ls.length - 1))];
      const dark = pts.filter((p) => p[2] < 0.75 * white);
      if (dark.length < 20) { iris.push(null); continue; }
      const cx = dark.reduce((s, p) => s + p[0], 0) / dark.length, cy = dark.reduce((s, p) => s + p[1], 0) / dark.length;
      // one texel covers (4 / W) by (2 / H) front units
      const r = Math.sqrt((dark.length * (4 / W) * (2 / H)) / Math.PI);
      iris.push([cx, cy, r]);
    }
    found.set(key, { version: map.version, iris });
    return iris;
  }

  // ---------- the shader ----------
  const VARY = `
varying vec3 esPos;
varying vec3 esAx;
varying vec3 esAy;
varying vec3 esAz;`;
  const VERT = `
esPos = position;
esAx = normalMatrix * vec3(1.0, 0.0, 0.0);
esAy = normalMatrix * vec3(0.0, 1.0, 0.0);
esAz = normalMatrix * vec3(0.0, 0.0, 1.0);`;
  const PARS = `
uniform float esLid0[${LID_SAMPLES}];
uniform float esLid1[${LID_SAMPLES}];
uniform float esLow0[${LID_SAMPLES}];
uniform float esLow1[${LID_SAMPLES}];
uniform vec4 esC0;
uniform vec4 esC1;
uniform vec4 esIris0;
uniform vec4 esIris1;
uniform float esLidOn;
uniform float esLidDark;
uniform float esLidSoft;
uniform float esDepth;
uniform float esCatchView;
uniform float esCatchLights;
uniform float esCatchSharp;
uniform float esRelief;
uniform float esCrescent;
uniform float esCrescentSize;
uniform vec2 esPupilBase;
float esEye() { return distance(esPos, esC1.xyz) < distance(esPos, esC0.xyz) ? 1.0 : 0.0; }
float esHeight(float x, float e, bool upper) {
  vec4 c = mix(esC0, esC1, e);
  float t = clamp((x / c.w + 1.0) * 0.5, 0.0, 1.0) * float(${LID_SAMPLES - 1});
  float h = 0.0;
  for (int i = 0; i < ${LID_SAMPLES}; i++) {
    float w = max(0.0, 1.0 - abs(t - float(i)));
    float a = upper ? (e > 0.5 ? esLid1[i] : esLid0[i]) : (e > 0.5 ? esLow1[i] : esLow0[i]);
    h += w * a;
  }
  return h;
}`;
  // The texture is read at a place moved for the iris's depth, the crescent is painted over the iris, and the iris's relief is read from
  // it. texelColor keeps its name, because the live paint's light inside the iris reads it.
  const MAP = `
float esH = 0.0;
#ifdef USE_MAP
  float esE = esEye();
  vec4 esIr = mix(esIris0, esIris1, esE);
  vec2 esUv = vUv;
  {
    vec2 q = vec2((vUv.x - 0.25 - 0.5 * esE) * 4.0, (vUv.y - 0.5) * 2.0);
    float rr = length(q - esIr.xy) / max(esIr.z, 1e-3);
    if (esDepth > 0.0) {
      vec3 V = normalize(vViewPosition);
      vec3 Vl = vec3(dot(V, normalize(esAx)), dot(V, normalize(esAy)), dot(V, normalize(esAz)));
      // a point of the iris at this depth behind the surface shows where the view ray through it meets the surface; in units of the iris's
      // radius, at most 0.6
      vec2 D = -Vl.xy / max(Vl.z, 0.3) * esDepth / max(esIr.w, 1e-4) / max(esIr.z, 1e-3);
      D *= min(1.0, 0.6 / max(length(D), 1e-6));
      // Only the iris's own pattern moves: fully at its middle and not at all at its rim, so it bunches up on one side as an iris seen
      // through the cornea does. The eye white is never moved, so it keeps its own shading.
      vec2 P = (q - esIr.xy) / max(esIr.z, 1e-3);
      if (rr < 1.0) {
        vec2 S = P + D * (1.0 - dot(P, P));
        S *= min(1.0, 0.985 / max(length(S), 1e-6));
        vec2 q2 = esIr.xy + S * esIr.z;
        esUv = vec2(q2.x / 4.0 + 0.25 + 0.5 * esE, q2.y / 2.0 + 0.5);
      }
    }
  }
  vec4 texelColor = texture2D(map, esUv);
  texelColor = mapTexelToLinear(texelColor);
  {
    vec2 q = vec2((vUv.x - 0.25 - 0.5 * esE) * 4.0, (vUv.y - 0.5) * 2.0);
    vec2 rel = (q - esIr.xy) / max(esIr.z, 1e-3);
    float r = length(rel);
    float pupil = mix(esPupilBase.x, esPupilBase.y, esE);
    float t = clamp((r - pupil) / max(1.0 - pupil, 1e-3), 0.0, 1.0);
    float inIris = (1.0 - smoothstep(0.95, 1.0, r)) * smoothstep(pupil, pupil + 0.05, r);
    if (esCrescent > 0.0) {
      // the crescent: lighter iris in its lower part, from a little out of the pupil to just inside the rim; its size moves its inner edge
      float lower = smoothstep(0.1, 0.8, -rel.y / max(r, 1e-3));
      float band = smoothstep(0.6 - 0.5 * esCrescentSize, 0.9 - 0.5 * esCrescentSize, t) * (1.0 - smoothstep(0.8, 0.95, t));
      vec3 lit = min(texelColor.rgb * 2.2 + vec3(0.015), vec3(1.0));
      texelColor.rgb = mix(texelColor.rgb, lit, esCrescent * lower * band * inIris);
    }
    if (esRelief > 0.0) {
      // the fibres' height: the iris's lightness against its blurred lightness, so light fibres stand up and dark gaps sink
      vec3 w = vec3(0.2126, 0.7152, 0.0722);
      float blur = dot(mapTexelToLinear(texture2D(map, esUv, 3.0)).rgb, w);
      esH = esRelief * inIris * clamp(dot(texelColor.rgb, w) / max(blur, 1e-4) - 1.0, -1.0, 1.0);
    }
  }
  diffuseColor *= texelColor;
#endif`;
  // The catchlights and the lid's shadow, after every other light, so the shadow also darkens the live paint's highlights.
  const LIGHT = `
{
  float e = esEye();
  vec4 c = mix(esC0, esC1, e);
  vec4 ir = mix(esIris0, esIris1, e);
  vec3 d = esPos - c.xyz;
  vec3 ax = normalize(esAx), ay = normalize(esAy), az = normalize(esAz);
  vec3 V = normalize(vViewPosition);
  if (esCatchView > 0.0 || esCatchLights > 0.0) {
    // the cornea: a sphere of 0.68 of the eye's radius whose front meets the eyeball's, over the iris and a little beyond
    float R = c.w / 1.15;
    float rc = 0.68 * R;
    float ri = 1.1 * ir.z * ir.w;
    vec3 n = normal;
    float r2 = dot(d.xy, d.xy);
    if (r2 < ri * ri) {
      vec3 nl = vec3(d.x, d.y, sqrt(max(rc * rc - r2, 0.0)));
      n = normalize(nl.x * ax + nl.y * ay + nl.z * az);
    }
    float hi = 0.0;
    {
      vec3 L = normalize(vec3(-0.35, 0.45, 1.0));
      hi += esCatchView * pow(max(dot(n, normalize(L + V)), 0.0), esCatchSharp);
    }
    vec3 hc = vec3(hi);
#if NUM_DIR_LIGHTS > 0
    for (int i = 0; i < NUM_DIR_LIGHTS; i++) {
      vec3 L = directionalLights[i].direction;
      hc += esCatchLights * pow(max(dot(n, normalize(L + V)), 0.0), esCatchSharp) * directionalLights[i].color;
    }
#endif
    reflectedLight.directSpecular += hc;
  }
#if NUM_DIR_LIGHTS > 0
  if (esRelief > 0.0) {
    // the iris's light from the scene's lights on the relief, against its light on the smooth surface
    vec3 esBumped = vec3(0.0), esSmooth = vec3(0.0);
    for (int i = 0; i < NUM_DIR_LIGHTS; i++) {
      vec3 L = directionalLights[i].direction;
      esBumped += max(dot(esNb, L), 0.0) * directionalLights[i].color;
      esSmooth += max(dot(normal, L), 0.0) * directionalLights[i].color;
    }
    reflectedLight.directDiffuse *= clamp(esBumped / max(esSmooth, vec3(1e-3)), vec3(0.4), vec3(1.8));
  }
#endif
  if (esLidOn > 0.5) {
    // the upper lid shades the eyeball below its edge, most at the edge and fading over the softness; the lower lid shades a thin band
    float up = esHeight(d.x, e, true) - d.y;
    float low = d.y - esHeight(d.x, e, false);
    float s = esLidDark * (1.0 - smoothstep(0.0, esLidSoft, up));
    s = max(s, 0.5 * esLidDark * (1.0 - smoothstep(0.0, 0.4 * esLidSoft, low)));
    float k = 1.0 - clamp(s, 0.0, 1.0);
    reflectedLight.directDiffuse *= k;
    reflectedLight.indirectDiffuse *= k;
    reflectedLight.directSpecular *= k * k;
    reflectedLight.indirectSpecular *= k * k;
  }
}`;
  // The iris's relief: a normal tilted by the height's slope across the screen (as three.js's bump map does). It is kept apart from the
  // shading normal, because the highlights come from the smooth cornea in front of the iris, and only the iris's own light uses it.
  const RELIEF = `
vec3 esNb = normal;
if (esRelief > 0.0) {
  vec3 sx = dFdx(-vViewPosition), sy = dFdy(-vViewPosition);
  float hx = dFdx(esH), hy = dFdy(esH);
  vec3 r1 = cross(sy, normal), r2 = cross(normal, sx);
  float det = dot(sx, r1);
  esNb = normalize(abs(det) * normal - sign(det) * (hx * r1 + hy * r2));
}`;
  function patchShader(shader) {
    Object.assign(shader.uniforms, U);
    shader.vertexShader = shader.vertexShader
      .replace("#include <common>", "#include <common>\n" + VARY)
      .replace("#include <fog_vertex>", "#include <fog_vertex>\n" + VERT);
    shader.fragmentShader = shader.fragmentShader
      .replace("#include <common>", "#include <common>\n" + VARY + PARS)
      .replace("#include <map_fragment>", MAP)
      .replace("#include <normal_fragment_maps>", "#include <normal_fragment_maps>\n" + RELIEF)
      .replace("#include <aomap_fragment>", LIGHT + "\n#include <aomap_fragment>");
  }
  // Puts the eye shading into a material, keeping any other patch (the live paint's) that is set before or after, and in its program's key.
  function hook(mat) {
    if (!mat || mat.userData.esHooked) return;
    mat.userData.esHooked = true;
    const none = THREE.Material.prototype.onBeforeCompile;
    let other = mat.onBeforeCompile;
    const composed = function (shader, r) {
      if (other && other !== none) other.call(mat, shader, r);
      patchShader(shader);
    };
    Object.defineProperty(mat, "onBeforeCompile", { configurable: true, get: () => composed, set: (f) => { other = f; } });
    mat.customProgramCacheKey = () => "eyeShade1|" + (other && other !== none ? other.toString() : "");
    mat.needsUpdate = true;
  }

  // The metres per unit of each eye's texture, read off the eyeball's own points: each point keeps its place on the texture before the
  // gaze's slide (userData.front), and the point farthest across in each eye gives the ratio of its distance across from the eye's
  // centre to that place.
  function unitsOf(ball, ells) {
    const P = ball.geometry.attributes.position.array, F = ball.geometry.userData.front, half = F.length / 4;
    return [0, 1].map((e) => {
      let best = -1, bx = 0;
      for (let i = e * half; i < (e + 1) * half; i++) if (Math.abs(F[2 * i]) > bx && Math.abs(F[2 * i]) < 0.9) { bx = Math.abs(F[2 * i]); best = i; }
      return best < 0 ? 0.0123 : Math.abs((P[3 * best] - ells[e].c[0]) / F[2 * best]);
    });
  }
  // Called by viewer2.js each time our head's eyeballs are made: the eyeball mesh, the eyes' edges, the shape (our 4,750 vertices in
  // metres) and the two ellipsoids.
  function attach(ball, edges, world, ells, requestRender) {
    if (requestRender) render = requestRender;
    if (!ball || !ball.material) return;
    // the lash band's points, in the same head frame (viewer2.js adds it to the eyes' group before calling here)
    const extra = [];
    if (ball.parent) for (const m of ball.parent.children) {
      const a = m.name === "lash" && m.geometry.attributes.position;
      if (a && a.isInterleavedBufferAttribute) extra.push([a.data.array.subarray(a.offset), a.data.stride]);
    }
    lids(edges, world, ells, extra);
    current = { ball, ells };
    hook(ball.material);
    const r = unitsOf(ball, ells);
    ball.onBeforeRender = () => {
      const m = ball.material;
      hook(m);
      const live = window.HeadPaint && window.HeadPaint.test && window.headViewer2 && window.headViewer2.state.skin === "live" && window.HeadPaint.test.irisGeo;
      const iris = live ? live.map((g) => [g.x, g.y, g.z, g.w]) : irisOf(m.map);
      for (const e of [0, 1]) {
        const it = iris && iris[e];
        U["esIris" + e].value.set(it ? it[0] : 0, it ? it[1] : 0, it ? it[2] : 0.45, r[e]);
        // the painter's share is where its iris light starts, a little outside the drawn pupil, whose edge sits at 78% of it
        U.esPupilBase.value.setComponent(e, it && it[3] ? 0.78 * it[3] : 0.33);
      }
    };
  }

  // ---------- the panel ----------
  function panel() {
    const after = document.getElementById("eye-parts-group");
    if (!after || document.getElementById("eye-shade-group")) return;
    const sec = document.createElement("section");
    sec.className = "group";
    sec.id = "eye-shade-group";
    sec.innerHTML = `<div class="group-head"><h2 class="section-title">Eye shading tests</h2></div><div class="rows" role="group" aria-label="Eye shading"></div>
<p class="hint">Each switch adds one way of shading our head's eyeballs, and both start off. Iris depth, the catchlights and the light crescent are on for good, with their sliders at the end of the live paint's Eye paint tab.</p>`;
    after.after(sec);
    const rows = sec.querySelector(".rows");
    const sw = (key, label, note, extra) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "row";
      b.title = note;
      b.innerHTML = `<span class="opt-label"></span><span class="sw-track"></span>`;
      b.querySelector(".opt-label").textContent = label;
      const box = document.createElement("div");
      box.hidden = !S[key];
      box.style.cssText = "padding:0 10px 6px 18px";
      const sync1 = () => { b.setAttribute("aria-pressed", S[key] ? "true" : "false"); box.hidden = !S[key]; };
      b.addEventListener("click", () => { S[key] = !S[key]; sync1(); sync(); });
      sync1();
      rows.append(b, box);
      if (extra) extra(box);
    };
    const range = (box, key, label, min, max, step, unit) => {
      const l = document.createElement("label");
      l.style.cssText = "display:grid;grid-template-columns:1fr auto;gap:2px 8px;font:12px var(--body, sans-serif);color:var(--ink-soft);margin-top:4px";
      const name = document.createElement("span"), val = document.createElement("span"), inp = document.createElement("input");
      name.textContent = label;
      inp.type = "range"; inp.min = min; inp.max = max; inp.step = step; inp.value = S[key];
      inp.style.gridColumn = "1 / 3";
      const show = () => { val.textContent = (+S[key]).toFixed(step < 1 ? 2 : 0) + (unit ? " " + unit : ""); };
      inp.addEventListener("input", () => { S[key] = +inp.value; show(); sync(); });
      show();
      l.append(name, val, inp);
      box.append(l);
    };
    sw("lid", "Lid shadow on the eyeball", "The upper lid darkens the eyeball just under its edge, and the lower lid a thin band above it. It follows the eye opening's sliders.", (box) => {
      range(box, "lidDark", "Darkness at the lid's edge", 0, 1, 0.01, "");
      range(box, "lidSoft", "How far down it fades", 0.5, 6, 0.1, "mm");
    });
    sw("relief", "Iris relief", "The iris's light fibres stand up and its dark gaps sink, so the light catches them.", (box) => {
      range(box, "reliefMm", "Height of the fibres", 0, 0.6, 0.01, "mm");
    });
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", panel); else panel();

  // The sliders of the eyeball's light, made as the live paint makes its own, for the end of its Eye paint tab. Double-clicking a slider
  // puts it back to its start value.
  const PAINT = [
    { key: "depthMm", label: "Iris depth", part: "Eyeball light", min: 0, max: 4, step: 0.05, unit: "mm", help: "How far behind the eyeball's surface the iris is drawn. When the view turns, the iris's pattern bunches up on one side, as an iris seen through the cornea does. The eye white does not move. At 0 the iris lies on the surface." },
    { key: "catchView", label: "Catchlight from the camera", part: "Eyeball light", min: 0, max: 4, step: 0.05, unit: "", help: "The strength of a sharp highlight on the cornea from a light above and to the left of the camera. It stays in the same place in the eye when the head or the camera turns. It replaces the painted catchlight." },
    { key: "catchLights", label: "Catchlights from the lights", part: "Eyeball light", min: 0, max: 4, step: 0.05, unit: "", help: "The strength of a sharp highlight on the cornea from each light of the chosen lighting. It moves when the light or the head turns." },
    { key: "catchSharp", label: "Catchlight sharpness", part: "Eyeball light", min: 50, max: 3000, step: 10, unit: "", help: "The exponent of both catchlights. A higher number makes a smaller, sharper highlight." },
    { key: "crescentStrength", label: "Light crescent strength", part: "Eyeball light", min: 0, max: 1, step: 0.01, unit: "", help: "How much lighter the lower part of the iris is, where light from above comes out through the cornea. At 1 the crescent's colour is the iris's own colour 2.2 times as bright. At 0 there is no crescent." },
    { key: "crescentSize", label: "Light crescent size", part: "Eyeball light", min: 0, max: 1, step: 0.01, unit: "", help: "How far in from the iris's rim the crescent reaches. At 1 it starts just outside the pupil, and at 0 it is a thin band near the rim." },
  ];
  const START = Object.fromEntries(PAINT.map((c) => [c.key, S[c.key]]));
  function paintControls() {
    const box = document.createElement("div");
    const grp = document.createElement("section");
    grp.className = "sl-group";
    const title = document.createElement("h3");
    title.className = "sl-group-title";
    title.textContent = "Eyeball light";
    grp.append(title);
    for (const c of PAINT) {
      const row = document.createElement("div");
      row.className = "sl";
      const top = document.createElement("div");
      top.className = "sl-top";
      const name = document.createElement("label"), val = document.createElement("output"), input = document.createElement("input");
      name.className = "sl-name";
      name.textContent = c.label;
      val.className = "sl-val";
      input.type = "range"; input.min = c.min; input.max = c.max; input.step = c.step; input.value = S[c.key];
      input.title = "Double-click to go back to the start value.";
      const show = () => { val.textContent = (+S[c.key]).toFixed(c.step < 1 ? 2 : 0) + (c.unit ? " " + c.unit : ""); };
      input.addEventListener("input", () => { S[c.key] = +input.value; show(); sync(); });
      input.addEventListener("dblclick", () => { S[c.key] = START[c.key]; input.value = S[c.key]; show(); sync(); });
      show();
      top.append(name, val);
      const hint = document.createElement("p");
      hint.className = "sl-hint";
      hint.textContent = c.help;
      row.append(top, hint, input);
      grp.append(row);
    }
    box.append(grp);
    return box;
  }

  sync();
  return { U, attach, paintControls, state: S, set: (o) => { Object.assign(S, o); sync(); }, irisOf: () => current && irisOf(current.ball.material.map) };
})();
