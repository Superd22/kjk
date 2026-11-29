// The head sliders of viewer 2. The slider page's live view (../nose/nose.js, tab "3. Live sliders") is the working example. This file
// loads the same browser modules and the same files, and builds the head with the same calls. A head is the shared base plus the values
// of every slider (decision 82). ?starts=own builds each head on its old start shape instead (starts_all.bin, the head's earlier fit with
// its nose, jaw, brow, cheeks and eyes taken out), which the presets of the jaw, the brow, the cheeks, the eyes and the lips were solved on. Everything here is in
// the fit's frame, in metres, which is the frame of viewer 2's own head. viewer_map.bin gives, for each of viewer 2's 5,852 vertices,
// the one of our 4,750 it is a copy of (prep_nose.py writes it).
window.HeadSliders = (function () {
  const D = "/nose/data/";
  // keep these equal to VER, EYES_MODULE_VER, the lash sizes and PROPOSED_EYES in nose.js
  const VER = "?b=53";
  const EYES_MODULE_VER = "22";
  // the head_sliders module's own version: 39 adds the fold check (fold_setup, fold_marks, fold_blame); 40 the lid smoother (eyes round 6)
  const SLIDERS_MODULE_VER = "53";
  const EYE_LASH_LENGTH = 1.2, EYE_LASH_THICKNESS = 0.25;
  const PROPOSED_EYES = { "Eyeball size": 1.0 };
  // the eyeball's radius when its slider is at 0, in mm; the slider shows the radius itself
  const BALL_MM = 12.3;
  // ---------- the eye construction: the curve of 2026-11-21 ----------
  // Every head's eye opening is a curve on the eyeball set by ten handles, and the lid piece and the lash strip are built on the curve.
  // The modules come from /wasm/curve/ and the presets from the *_curve.json files. The old opening (the lid and corner sliders without
  // the curve) is kept in ~/.claude/tools/likeness-fit-data/backups/eyes-legacy-2026-11-22/. Raise EYE_CURVE_VER after a rebuild of a
  // module in /wasm/curve/ or a change of a *_curve.json file or of the curve's data, so that browsers load them again.
  const EYE_CURVE_VER = "5";
  const MOD_ROOT = "/wasm/curve";
  const FEATURES = [
    // the nose of decision 85: MakeHuman's 21 nose sliders, a fixed base and six local sliders made from what MakeHuman misses, solved
    // from the shared base (head-notes/kjk-makehuman-slider-test-2026-11-25.md). Each head's values are in nose/values_mhlocal.json.
    { key: "nose", title: "Nose", sliders: "nose/sliders_nb2.json", page: "nose/page_mhlocal.json", values: "nose/values_mhlocal.json" },
    { key: "jaw", title: "Jaw and chin", sliders: "jaw/sliders.json", page: "jaw/page_throat.json" },
    { key: "brow", title: "Brow and forehead", sliders: "brow/sliders.json", page: "brow/page_nbf.json" },
    { key: "eyes", title: "Eyes", sliders: "eyes/sliders_curve.json", page: "eyes/page_curve.json" },
    { key: "lips", title: "Lip shape", sliders: "lips/sliders_r2.json", page: "lips/page_r2.json", only: ["Mouth opening"] },
    // Since 2026-11-26 the skull and the cheeks are sk15, on the shared base (head-notes/kjk-makehuman-slider-test-2026-11-25.md, "The
    // skull, the cheeks and the back of the head"): a fixed base and four local sliders (skull/<kind>_sk15.json), with MakeHuman's head shape
    // and cheek sliders (mh/) inside the same tab, and each head's preset values of all of them from skull/values_sk15.json. They replace the
    // tabs "Cheekbones and cheeks" and "Throat and skull".
    // Since 2026-11-27 the skull is wr8 (same note, "The wrap reached and the dome brought down"): sk15's sliders with the ears half
    // turned, a second fixed base and four "Skull wrap" sliders, and each head's preset values from skull/values_wr8.json. wr8 is wr7 with
    // the wrap sliders' movement faired over the dome, so the top of the head no longer comes to a point (wrap_dome_fair.py)
    { key: "skull", title: "Skull and cheeks", sliders: "skull/sliders_wr8.json", page: "skull/page_sk15.json", values: "skull/values_wr8.json" },
  ];
  // Since 2026-11-26 the jaw is jc9, the jaw on the shared base (head-notes/kjk-makehuman-slider-test-2026-11-25.md, "The jaw, second
  // session"): version 4's sliders, local sliders and fixed bases, its finer triangles under the chin (split) and the steps after the build
  // (round) are jaw/<kind>_jc9.json. MakeHuman's chin, neck and three jaw asymmetry sliders (mh/) show inside the jaw's tab, and each head's
  // preset values of all of them come from jaw/values_jc9.json. jaw/neck_pin_jc9.json holds the neck's lower edge where KOTOR's body meets it.
  // MakeHuman's "Jaw drop" is hidden: our "Jaw line height" does its job, and jc9 keeps it at 0 on every head
  // Since 2026-11-27 the jaw is jc9r20: jc9 with each slider's movement filled again over the ears and the skin round their roots, so the
  // ears ride on the skin and no crease forms under them (same note, "The mouth from the side, the face's height and the crease under the ear")
  const JAW_SET = "jnp4";
  // Since 2026-11-27 the jaw is jnp4: jc9r20 without its 44 unnamed "pattern" sliders, a new fixed base that fades out near the mouth, and the 36 named sliders solved per head (jaw/values_jnp4g.json, branch jaw-no-patterns, round 2). Before it, jaw_solve.py had left every jaw slider at 0.
  Object.assign(FEATURES.find((f) => f.key === "jaw"), { sliders: `jaw/sliders_${JAW_SET}.json`, page: `jaw/page_${JAW_SET}.json`, values: `jaw/values_${JAW_SET}.json` });
  FEATURES.push({ key: "mh_chin", title: "MakeHuman chin and jaw", sliders: "mh/sliders_mh_chin.json", page: "mh/page_mh_chin.json", tab: "jaw", hide: ["Jaw drop"] });
  FEATURES.push({ key: "mh_neck", title: "MakeHuman neck", sliders: "mh/sliders_mh_neck.json", page: "mh/page_mh_neck.json", tab: "jaw" });
  FEATURES.push({ key: "mh_asym", title: "MakeHuman jaw asymmetry", sliders: "mh/sliders_mh_asym.json", page: "mh/page_mh_asym.json", tab: "jaw" });
  // The top of the face rebuilt with version 4 (head-notes/kjk-top-face-v4-2026-11-24.md): the eyes take link 8's openings
  // (eyes/<kind>_<set>.json) and the brow takes link 9's sliders, base and split (brow/<kind>_<set>.json)
  // ?top=<set>, temporary until David judges it: another set of the top of the face, such as link 9's local sliders (top26l)
  const TOP_SET = new URLSearchParams(location.search).get("top") || "top23h";
  // Since 2026-11-26 the brow is tl5, the top of the face on the shared base (head-notes/kjk-makehuman-slider-test-2026-11-25.md, "Round 5"):
  // MakeHuman's forehead and eye tabs (mh/), named local sliders and a fixed base (brow/<kind>_tl5.json), and each head's preset values of
  // the brow, the eyes and both MakeHuman tabs from brow/values_tl5.json
  const BROW_SET = "tl5";
  Object.assign(FEATURES.find((f) => f.key === "brow"), { sliders: `brow/sliders_${BROW_SET}.json`, page: `brow/page_${BROW_SET}.json`, values: `brow/values_${BROW_SET}.json` });
  Object.assign(FEATURES.find((f) => f.key === "eyes"), { sliders: `eyes/sliders_${TOP_SET}.json`, page: `eyes/page_${TOP_SET}.json` });
  // The MakeHuman tabs show inside the tab of their feature ("tab"). The MakeHuman eye sliders that move the opening are hidden ("hide"):
  // the eye curve owns the opening, and tl5 keeps them at 0 on every head
  const MH_EYES_UNUSED = ["Corner1 (down / up)", "Corner2 (down / up)", "Height1", "Height2", "Height3", "Size", "Push1 (in / out)", "Push2 (in / out)", "Position (down / up)", "Position (in / out)"];
  FEATURES.push({ key: "mh_brow", title: "MakeHuman forehead and brows", sliders: "mh/sliders_mh_brow.json", page: "mh/page_mh_brow.json", tab: "brow" });
  FEATURES.push({ key: "mh_eyes", title: "MakeHuman eyes", sliders: "mh/sliders_mh_eyes.json", page: "mh/page_mh_eyes.json", tab: "eyes", hide: MH_EYES_UNUSED.flatMap((n) => [`${n} (left)`, `${n} (right)`]) });
  FEATURES.push({ key: "mh_head", title: "MakeHuman head shape", sliders: "mh/sliders_mh_head.json", page: "mh/page_mh_head.json", tab: "skull" });
  FEATURES.push({ key: "mh_cheeks", title: "MakeHuman cheeks", sliders: "mh/sliders_mh_cheeks.json", page: "mh/page_mh_cheeks.json", tab: "skull" });
  // MakeHuman's ear sliders inside the skull tab, which place and turn the ears on the head (skull2_ears.py)
  FEATURES.push({ key: "mh_ears", title: "MakeHuman ears", sliders: "mh/sliders_mh_ears.json", page: "mh/page_mh_ears.json", tab: "skull" });
  const SPLITS = [["jaw", JAW_SET], ["brow", BROW_SET]];
  // Since 2026-11-27 the mouth is ma35, ma33 plus "Lower lip tuck" and head_rig holding the lower lip bones behind the slit (mh-mouth-13). Before that ma33: ma32's sliders (ma31i plus "Lower lip fullness", mh-mouth-12) with mh-mouth-13's values (pfhc02 and pfha05 at KOTOR's mouth width, the lower lip's reach capped). Before that it was ma31i (same note, "The lips in "B M P" and the set ma31i"): MakeHuman's mouth tab (mouth/sliders_mhnfi.json)
  // and the mouth's fixed base and local sliders (mouth/sliders_ma31i.json). Of the old "Lip shape" tab only "Mouth opening" shows, and
  // its other sliders rest. Each head's preset values come from mouth/values_*.json, read in this order after the features' own files:
  // the nose and the jaw (np3j7), the mouth (ma31m_guard), the face's height on the neck with the ears (wr7face) and the lips at rest
  FEATURES.push({ key: "mh_mouth", title: "MakeHuman mouth", sliders: "mouth/sliders_mhnfi.json", page: "mouth/page_mh_mouth.json" });
  FEATURES.push({ key: "mouth_add", title: "Mouth and lips", sliders: "mouth/sliders_ma35.json", page: "mouth/page_ma35.json" });
  const EXTRA_VALUES = ["values_np3j7.json", "../nose/values_nose_nb2s.json", "values_ma35_guard.json", "values_wr7face.json", "values_lips_rest.json", "../jaw/values_jnp4g.json"].map((f) => "mouth/" + f);
  // Since 2026-11-27 the nose takes nose/sliders_nb2.json, with the edges of "Greek" and "Tip shape" faired, and every head's nose values solved again (nose/values_nose_nb2s.json, branch nose-bumps).
  // ?ears=<name>, temporary until David judges it: a step after the build replaces the crumpled ears with a simple ear, an oval plate
  // attached at its front edge with a rim, a bowl and a lobe, raised from the skull under the old ear (ears/ears_<name>.json, written
  // by the ear session's package.py). Its four sliders (ears/sliders_<name>.json) have no moves of their own: the step reads them.
  const EARS_SET = new URLSearchParams(location.search).get("ears");
  if (EARS_SET) FEATURES.push({ key: "ears", title: "Ears", sliders: `ears/sliders_${EARS_SET}.json`, page: `ears/page_${EARS_SET}.json` });
  // the ear's height over the skull in mm at (x back, y up) in mm from the old ear canal; the oval is turned by the tilt round the
  // canal and its centre lies (dx, dy) from the canal in the turned frame
  function earShape(x, y, p) {
    const a = p.width / 2, bh = p.height / 2, th = (p.tilt * Math.PI) / 180;
    const xr = x * Math.cos(th) - y * Math.sin(th) - p.dx, yr = x * Math.sin(th) + y * Math.cos(th) - p.dy;
    const e = Math.hypot(xr / a, yr / bh);
    const clamp = (v) => Math.min(1, Math.max(0, v));
    let edge = clamp((1.1 - e) / 0.16); edge = edge * edge * (3 - 2 * edge);
    const back = clamp((xr + a) / (2 * a)), lobe = clamp((-yr / bh - 0.45) / 0.45);
    const plate = p.out * (0.18 + 0.82 * Math.pow(back, 0.9)) * (1 - 0.45 * lobe);
    const rim = 1.8 * Math.exp(-(((e - 0.86) / 0.08) ** 2)) * clamp((xr / a + 0.6) / 0.6) * (1 - lobe);
    const bowl = -3.2 * Math.exp(-(((xr + 0.3 * a) / (0.38 * a)) ** 2) - ((yr / (0.3 * bh)) ** 2));
    return edge * Math.max(plate + rim + bowl, 0.4 * plate);
  }
  // the ear step on a finished build (VC by 3, metres): each side's inner vertices are placed from its ring by mean value weights,
  // lifted to the head's skull, then raised by earShape along the ring's normal. s: [size %, height mm, tilt degrees, protrusion mm]
  // the frame of an ear's ring of points: its centroid, its normal by Newell's method (turned to the side's outside), up and back
  function ringFrame(R, sign) {
    const c = [0, 0, 0], n = [0, 0, 0];
    R.forEach((a, i) => { const b = R[(i + 1) % R.length]; for (let k = 0; k < 3; k++) c[k] += a[k] / R.length; n[0] += (a[1] - b[1]) * (a[2] + b[2]); n[1] += (a[2] - b[2]) * (a[0] + b[0]); n[2] += (a[0] - b[0]) * (a[1] + b[1]); });
    let l = Math.hypot(...n); const f = n[0] * sign < 0 ? -1 / l : 1 / l;
    for (let k = 0; k < 3; k++) n[k] *= f;
    const u = [-n[1] * n[0], 1 - n[1] * n[1], -n[1] * n[2]];
    l = Math.hypot(...u); for (let k = 0; k < 3; k++) u[k] /= l;
    const b = [u[1] * n[2] - u[2] * n[1], u[2] * n[0] - u[0] * n[2], u[0] * n[1] - u[1] * n[0]];
    if (b[2] > 0) for (let k = 0; k < 3; k++) b[k] = -b[k];
    return { c, n, u, b };
  }
  // the pasted ear: the base head's ear moved onto the built head by the frames of the two rings, the rings' gap spread inward by the
  // harmonic weights h, then sized, moved and tilted round the ear's centre by the sliders, faded to nothing at the ring by f.
  // s: [size %, height mm, back mm, tilt degrees, protrusion mm]
  function earPaste(ek, out, s) {
    for (const side of ek.sides) {
      const R = side.ring.map((v) => [out[3 * v], out[3 * v + 1], out[3 * v + 2]]);
      const fh = ringFrame(R, side.sign), fb = ringFrame(side.base_ring, side.sign);
      const move = (x) => { const d = [x[0] - fb.c[0], x[1] - fb.c[1], x[2] - fb.c[2]]; const a = [0, 1, 2].map((k) => fb.b[k] * d[0] + 0) ; const pb = fb.b[0] * d[0] + fb.b[1] * d[1] + fb.b[2] * d[2], pu = fb.u[0] * d[0] + fb.u[1] * d[1] + fb.u[2] * d[2], pn = fb.n[0] * d[0] + fb.n[1] * d[1] + fb.n[2] * d[2]; return [0, 1, 2].map((k) => fh.c[k] + pb * fh.b[k] + pu * fh.u[k] + pn * fh.n[k]); };
      const gap = side.base_ring.map((x, j) => { const m = move(x); return [R[j][0] - m[0], R[j][1] - m[1], R[j][2] - m[2]]; });
      const C = move(side.centre), sc = 1 + s[0] / 100, th = (s[3] * Math.PI) / 180, ct = Math.cos(th), st = Math.sin(th);
      side.inner.forEach((v, i) => {
        const P = move(side.base_inner[i]);
        side.h[i].forEach((w, j) => { for (let k = 0; k < 3; k++) P[k] += w * gap[j][k]; });
        const d = [P[0] - C[0], P[1] - C[1], P[2] - C[2]];
        let pb = d[0] * fh.b[0] + d[1] * fh.b[1] + d[2] * fh.b[2], pu = d[0] * fh.u[0] + d[1] * fh.u[1] + d[2] * fh.u[2], pn = d[0] * fh.n[0] + d[1] * fh.n[1] + d[2] * fh.n[2];
        [pb, pu] = [pb * ct + pu * st, -pb * st + pu * ct];
        pb = pb * sc + s[2] / 1000; pu = pu * sc + s[1] / 1000; pn = pn * sc + s[4] / 1000;
        const f = side.f[i];
        for (let k = 0; k < 3; k++) out[3 * v + k] = P[k] + f * (C[k] + pb * fh.b[k] + pu * fh.u[k] + pn * fh.n[k] - P[k]);
      });
    }
  }
  // the stitched ear (ears/ears_<set>.json of kind "stitch", the ear session's stitch.py): our skin round the ear (the band) and FLAME's
  // ear, new vertices, are kept as places on a smooth skull (a quadratic fitted to the band over the plane of the outer ring) plus
  // heights above it. The sliders move those places round the ear's centre, fully on the ear and fading to nothing at the outer ring,
  // so the ear slides over the skull and the skin round it follows. Returns the ear's new vertices.
  // s: [size %, height mm, back mm, tilt degrees, protrusion mm]
  function earStitch(ek, out, s) {
    const xs = [];
    for (const side of ek.sides) {
      const R = side.ring.map((v) => [out[3 * v], out[3 * v + 1], out[3 * v + 2]]);
      const { n, u, b } = ringFrame(R, side.sign), c = [0, 1, 2].map((k) => R.reduce((a, p) => a + p[k], 0) / R.length);
      const proj = (P) => { const d = [P[0] - c[0], P[1] - c[1], P[2] - c[2]]; return [d[0] * b[0] + d[1] * b[1] + d[2] * b[2], d[0] * u[0] + d[1] * u[1] + d[2] * u[2], d[0] * n[0] + d[1] * n[1] + d[2] * n[2]]; };
      const row = (x, y) => [1, x, y, x * x, y * y, x * y];
      const band = side.band.map((v) => proj([out[3 * v], out[3 * v + 1], out[3 * v + 2]]));
      // the skull: the band's heights fitted by a quadratic, by least squares through the normal equations
      const M = Array.from({ length: 6 }, () => new Array(7).fill(0));
      for (const [x, y, z] of band) { const r = row(x, y); for (let i = 0; i < 6; i++) { for (let j = 0; j < 6; j++) M[i][j] += r[i] * r[j]; M[i][6] += r[i] * z; } }
      for (let i = 0; i < 6; i++) {
        let p = i; for (let k = i + 1; k < 6; k++) if (Math.abs(M[k][i]) > Math.abs(M[p][i])) p = k;
        [M[i], M[p]] = [M[p], M[i]];
        for (let k = 0; k < 6; k++) if (k !== i) { const f = M[k][i] / M[i][i]; for (let j = i; j < 7; j++) M[k][j] -= f * M[i][j]; }
      }
      const coef = M.map((m, i) => m[6] / m[i]);
      const skull = (x, y) => row(x, y).reduce((a, r, i) => a + r * coef[i], 0);
      const C = [side.centre[0] / 1000, side.centre[1] / 1000];
      const sc = 1 + s[0] / 100, th = (s[3] * Math.PI) / 180, ct = Math.cos(th), st = Math.sin(th);
      // w is how much a place follows the ear: 1 on the ear and its stitch loop, falling to 0 at the outer ring (side.bandw, harmonic
      // over the mesh, so it stays smooth where the outer ring runs close to the ear)
      const slide = (x, y, w) => {
        const dx = x - C[0], dy = y - C[1];
        const tx = C[0] + sc * (dx * ct + dy * st) + s[2] / 1000, ty = C[1] + sc * (-dx * st + dy * ct) + s[1] / 1000;
        return [x + w * (tx - x), y + w * (ty - y)];
      };
      const place = (x, y, h) => [0, 1, 2].map((k) => c[k] + x * b[k] + y * u[k] + (skull(x, y) + h) * n[k]);
      // the skin stays where it is and only its vertices slide: a band vertex takes the skin's height over the skull at the place it
      // moves to, read from the band before the move by inverse squared distance, so the ear moves over the skin without dragging it
      const rest = band.map(([x, y, z]) => [x, y, z - skull(x, y)]);
      const skinAt = (x, y) => {
        let sw = 0, sh = 0;
        for (const [qx, qy, h] of rest) { const d2 = (x - qx) ** 2 + (y - qy) ** 2; if (d2 < 1e-14) return h; const w = 1 / d2; sw += w; sh += w * h; }
        return sh / sw;
      };
      side.band.forEach((v, i) => {
        const [x, y] = band[i], [x2, y2] = slide(x, y, side.bandw[i]), P = place(x2, y2, x2 === x && y2 === y ? rest[i][2] : skinAt(x2, y2));
        for (let k = 0; k < 3; k++) out[3 * v + k] = P[k];
      });
      side.q.forEach(([qx, qy], i) => {
        const h = side.h[i] / 1000, [x2, y2] = slide(qx / 1000, qy / 1000, 1);
        xs.push(...place(x2, y2, h * sc + (s[4] / 1000) * Math.min(1, Math.max(0, h / 0.008))));
      });
    }
    return Float32Array.from(xs);
  }
  // the floating ear (ears/ears_<set>.json of kind "float", the ear session's float_ear.py): our old ear becomes smooth skin, each of
  // its inner vertices a harmonic mix of the cut loop lifted to a quadratic skull fitted to the skin round it. FLAME's ear is its own
  // piece on that skin, its edge sunk under it, and the sliders move only the ear over the skull, so the skin never moves.
  // s: [size %, height mm, back mm, tilt degrees, protrusion mm]. Returns the ear's vertices.
  function earFloat(ek, out, s) {
    const xs = [];
    for (const side of ek.sides) {
      const R = side.cut.map((v) => [out[3 * v], out[3 * v + 1], out[3 * v + 2]]);
      const { n, u, b } = ringFrame(R, side.sign), c = [0, 1, 2].map((k) => R.reduce((a, p) => a + p[k], 0) / R.length);
      const proj = (P) => { const d = [P[0] - c[0], P[1] - c[1], P[2] - c[2]]; return [d[0] * b[0] + d[1] * b[1] + d[2] * b[2], d[0] * u[0] + d[1] * u[1] + d[2] * u[2], d[0] * n[0] + d[1] * n[1] + d[2] * n[2]]; };
      const row = (x, y) => [1, x, y, x * x, y * y, x * y];
      const M = Array.from({ length: 6 }, () => new Array(7).fill(0));
      for (const v of side.skin) { const [x, y, z] = proj([out[3 * v], out[3 * v + 1], out[3 * v + 2]]), r = row(x, y); for (let i = 0; i < 6; i++) { for (let j = 0; j < 6; j++) M[i][j] += r[i] * r[j]; M[i][6] += r[i] * z; } }
      for (let i = 0; i < 6; i++) {
        let p = i; for (let k = i + 1; k < 6; k++) if (Math.abs(M[k][i]) > Math.abs(M[p][i])) p = k;
        [M[i], M[p]] = [M[p], M[i]];
        for (let k = 0; k < 6; k++) if (k !== i) { const f = M[k][i] / M[i][i]; for (let j = i; j < 7; j++) M[k][j] -= f * M[i][j]; }
      }
      const coef = M.map((m, i) => m[6] / m[i]), skull = (x, y) => row(x, y).reduce((a, r, i) => a + r * coef[i], 0);
      const place = (x, y, h) => [0, 1, 2].map((k) => c[k] + x * b[k] + y * u[k] + (skull(x, y) + h) * n[k]);
      // the old ear, smooth: the loop's harmonic mix, put on the skull, with the loop's own height above the skull mixed the same way
      const loopH = R.map((P) => { const [x, y, z] = proj(P); return z - skull(x, y); });
      side.inner.forEach((v, i) => {
        const m = [0, 0, 0]; let hh = 0;
        side.hw[i].forEach((w, j) => { for (let k = 0; k < 3; k++) m[k] += w * R[j][k]; hh += w * loopH[j]; });
        const [x, y] = proj(m), P = place(x, y, hh);
        for (let k = 0; k < 3; k++) out[3 * v + k] = P[k];
      });
      // the real skin under the ear wherever it moves: the height above the skull of the skin round the ear and of the smoothed old ear,
      // read at a place by inverse cubed distance, so the ear sits on the head's own curve and never floats off it
      const surf = [...side.skin, ...side.cut, ...side.inner].map((v) => { const [x, y, z] = proj([out[3 * v], out[3 * v + 1], out[3 * v + 2]]); return [x, y, z - skull(x, y)]; });
      const skinAt = (x, y) => {
        let sw = 0, sh = 0;
        for (const [qx, qy, h] of surf) { const d2 = (x - qx) ** 2 + (y - qy) ** 2 + 1e-12, w = 1 / (d2 * Math.sqrt(d2)); sw += w; sh += w * h; }
        return sh / sw;
      };
      const C = [side.centre[0] / 1000, side.centre[1] / 1000];
      const sc = 1 + s[0] / 100, th = (s[3] * Math.PI) / 180, ct = Math.cos(th), st = Math.sin(th);
      // the flare swings the ear round the line where its front meets the head: the front-most place of the ear's raised part
      const fl = Math.tan(((s[5] || 0) * Math.PI) / 180);
      let front = Infinity;
      side.q.forEach(([qx], i) => { if (side.h[i] > 2) front = Math.min(front, qx / 1000 - C[0]); });
      side.q.forEach(([qx, qy], i) => {
        const dx = qx / 1000 - C[0], dy = qy / 1000 - C[1], h = side.h[i] / 1000, e = side.e ? side.e[i] : 1;
        const x = C[0] + sc * (dx * ct + dy * st) + s[2] / 1000, y = C[1] + sc * (-dx * st + dy * ct) + s[1] / 1000;
        const lift = h > 0 ? h * sc : h, push = e * (s[4] / 1000 + Math.max(0, dx - front) * sc * fl);
        xs.push(...place(x, y, skinAt(x, y) + lift + push));
      });
    }
    return Float32Array.from(xs);
  }
  function earStep(ek, out, name, s) {
    if (ek.kind === "stitch" || ek.kind === "float") return;
    if (ek.kind === "paste") return earPaste(ek, out, s);
    const d = ek.default;
    const p = { width: d.width * (1 + s[0] / 100), height: d.height * (1 + s[0] / 100), out: d.out * (1 + s[0] / 200) + s[3], tilt: d.tilt + s[2], dx: d.dx, dy: d.dy + s[1] };
    for (const side of ek.sides) {
      const beta = side.beta[name];
      if (!beta) continue;
      const R = side.ring.map((v) => [out[3 * v], out[3 * v + 1], out[3 * v + 2]]);
      const n = [0, 0, 0];
      R.forEach((a, i) => { const b = R[(i + 1) % R.length]; n[0] += (a[1] - b[1]) * (a[2] + b[2]); n[1] += (a[2] - b[2]) * (a[0] + b[0]); n[2] += (a[0] - b[0]) * (a[1] + b[1]); });
      let l = Math.hypot(...n), f = n[0] * side.sign < 0 ? -1 / l : 1 / l;
      for (let k = 0; k < 3; k++) n[k] *= f;
      const u = [-n[1] * n[0], 1 - n[1] * n[1], -n[1] * n[2]];
      l = Math.hypot(...u); for (let k = 0; k < 3; k++) u[k] /= l;
      const b = [u[1] * n[2] - u[2] * n[1], u[2] * n[0] - u[0] * n[2], u[0] * n[1] - u[1] * n[0]];
      if (b[2] > 0) for (let k = 0; k < 3; k++) b[k] = -b[k];
      const at = (w, lift) => { const q = [0, 0, 0]; w.forEach((x, j) => { for (let k = 0; k < 3; k++) q[k] += x * R[j][k]; }); for (let k = 0; k < 3; k++) q[k] += (lift / 1000) * n[k]; return q; };
      const c = at(side.wc, beta[0]);
      side.inner.forEach((v, i) => {
        const P = at(side.w[i], beta[i + 1]), X = [P[0] - c[0], P[1] - c[1], P[2] - c[2]];
        const h = earShape(1000 * (X[0] * b[0] + X[1] * b[1] + X[2] * b[2]), 1000 * (X[0] * u[0] + X[1] * u[1] + X[2] * u[2]), p) / 1000;
        for (let k = 0; k < 3; k++) out[3 * v + k] = P[k] + h * n[k];
      });
    }
  }
  // Each head's eye texture is KOTOR's eye seen from the front round KOTOR's eye centre, at the scale of the head's eyeball radius before
  // link 8 (eye_texture.py). Link 8 put each eyeball at KOTOR's eye centre with a new radius, so the eyeballs read their texture
  // at the old radius (eyes/oldballs_<name>.json: the old centre and radius in metres). The painted iris then lies where KOTOR's does, at
  // KOTOR's size, and does not look up or down. The live paint paints its iris for the new eyeballs, so it is left as it is.
  // Each head may also move its texture's iris sideways ("shift_in_mm", toward the nose in mm, solved with makehuman_test/iris_read.mjs), so that
  // the iris sits in our opening as KOTOR's sits in its own.
  const oldBalls = fetch(D + `eyes/oldballs_${TOP_SET}.json`, { cache: "no-cache" }).then((r) => (r.ok ? r.json() : null)).catch(() => null);
  let OLD_BALLS = null, OLD_SHIFT = null;
  oldBalls.then((j) => { OLD_BALLS = j && j.heads; OLD_SHIFT = j && j.shift_in_mm; });
  const fileVer = (f) => (/_curve\.json$/.test(f) ? VER + "c" + EYE_CURVE_VER : VER);
  const GROUPS = [["makehuman", "MakeHuman"], ["local", "Local"], ["root", "Root"], ["bridge", "Bridge"], ["tip", "Tip"], ["wings", "Wings"], ["base", "Base"], ["jaw", "Jaw"], ["chin", "Chin"], ["brow", "Brow"], ["forehead", "Forehead"], ["temples", "Temples"], ["cheekbones", "Cheekbones"], ["cheeks", "Cheeks"], ["whole", "Whole eye"], ["size", "Size"], ["lids", "Lids"], ["corners", "Corners"], ["caruncle", "Caruncle"], ["throat", "Throat"], ["skull", "Skull"], ["lips", "Lips"]];
  if (EARS_SET) GROUPS.push(["ear", "Ear"]);
  GROUPS.push(["skin", "Skin"]);
  // skin-smooth-2: the "Skin" tab with "Skin smoothness" (skin/sliders_skin2.json), a step after the build that smooths the head's total
  // movement away from the shared base (skin/smooth2.bin, makehuman_test/skin2_smooth.py), each head's value from skin/values_skin2.json;
  // ?smooth=<0..500> sets it on every head and ?skinvalues=0 leaves the values file out
  const SQ = new URLSearchParams(location.search);
  FEATURES.push({ key: "skin", title: "Skin", sliders: "skin/sliders_skin2.json", page: "skin/page_skin2.json", ...(SQ.get("skinvalues") !== "0" ? { values: "skin/values_skin2.json" } : {}) });
  const fetchOk = async (u) => { const r = await fetch(u, { cache: "no-cache" }); if (!r.ok) throw new Error(`${u}: ${r.status}`); return r; };
  const getJSON = async (u) => (await fetchOk(u)).json();
  const getText = async (u) => (await fetchOk(u)).text();
  const typed = async (u, Type) => new Type(await (await fetchOk(u)).arrayBuffer());
  const loader = () => import("/wasm/load.js?v=22");

  // the merged groups, the first vertex of each group and the hidden flags of the head mesh, which the curve's build reads (init_curve)
  const CD = "/wasm/head_eye_curve/data/";

  // ---------- the kit: the merged set of every feature's sliders, the start shapes and each head's solved values ----------
  let kitP = null;
  function kit() {
    return kitP || (kitP = (async () => {
      const t0 = performance.now();
      const L = await loader();
      const [wasm, base, tris, keep, heads, starts, vmap, parts, hiddenV, pageAll, eyeStarts] = await Promise.all([
        L.loadCrate("head_sliders", MOD_ROOT, SLIDERS_MODULE_VER + "c" + EYE_CURVE_VER),
        typed(D + "base.bin" + VER, Float32Array), typed(D + "triangles.bin" + VER, Uint32Array), typed(D + "keep.bin" + VER, Uint8Array),
        getJSON(D + "heads.json" + VER), typed(D + "starts_all.bin" + VER, Float32Array), typed("viewer_map.bin", Uint32Array),
        Promise.all(FEATURES.map(async (f) => ({ ...f, text: await getText(D + f.sliders + fileVer(f.sliders)), page: await getJSON(D + f.page + fileVer(f.page)) }))),
        typed(D + "fold_hidden.bin" + VER, Uint8Array), getJSON(D + "page.json" + VER), typed(D + "eyes/starts.bin" + VER, Float32Array),
      ]);
      // every head is built on the shared base (decision 82), unless ?starts=own asks for the old start shapes
      if (new URLSearchParams(location.search).get("starts") !== "own") {
        for (let i = 0; i < starts.length / base.length; i++) starts.set(base, i * base.length);
        for (let i = 0; i < eyeStarts.length / base.length; i++) eyeStarts.set(base, i * base.length);
      }
      const VC = base.length / 3;
      const merged = wasm.merge_sets(JSON.stringify(parts.map((p) => JSON.parse(p.text))));
      const builder = new wasm.Builder(base, tris, keep, merged);
      const q = "?v=" + EYE_CURVE_VER;
      const [group, first, hiddenM] = await Promise.all([typed(CD + "group.bin" + q, Uint32Array), typed(CD + "first.bin" + q, Uint32Array), typed(CD + "hidden.bin" + q, Uint8Array)]);
      builder.init_curve(group, first, hiddenM);
      // the throat construction (head_sliders chin_neck::ThroatShape): the hidden vertices' six skin neighbours and their weights, and
      // the merged vertices it may move
      const TD = D + "throat/";
      const [near, nearW, free] = await Promise.all([typed(TD + "near.bin" + VER, Uint32Array), typed(TD + "near_w.bin" + VER, Float64Array), typed(TD + "free.bin" + VER, Uint8Array)]);
      if (builder.init_throat) builder.init_throat(base, group, first, hiddenM, near, nearW, free);
      else console.error("this head_sliders module has no throat construction (init_throat); rebuild it from the worktree's head_sliders");
      // the finer triangles below the lower lids (head_eye_curve refine.rs): the same for every head, with new vertices after the 4,750
      let refine = builder.refine_parents ? { parents: builder.refine_parents(), weights: builder.refine_weights(), tris: builder.refine_triangles(), parent: builder.refine_parent(), split: builder.refine_split() } : null;
      if (refine && !refine.parents.length) refine = null;
      // ?jaw=<name> may come with jaw/split_<name>.json: the new vertices of the jaw's finer triangles (jaw_v4/jaw_package.py). They join the
      // eyes' refinement, after its new vertices. Each lies at its two parents' midpoint of the finished build, and the jaw's sliders move it
      // further by their "extra" of that vertex.
      // The brow's split of ?top= joins the same way, after the jaw's. A head triangle that an earlier split already replaced is not split again.
      const featureSplits = [];
      for (const [fkey, fset] of refine ? SPLITS : []) {
        const r = await fetch(D + `${fkey}/split_${fset}.json` + VER, { cache: "no-cache" });
        if (r.ok) {
          const sp = await r.json(), E = refine.parents.length / 3, done = new Set(refine.split);
          let clash = 0;
          const key3 = (a, b, c) => [a, b, c].sort((x, y) => x - y).join(",");
          const headTri = new Map();
          for (let t = 0; t < tris.length / 3; t++) { const k = key3(group[tris[3 * t]], group[tris[3 * t + 1]], group[tris[3 * t + 2]]); if (!headTri.has(k)) headTri.set(k, t); }
          const parents = [], weights = [], nt = [], np = [], split = new Set(), made = new Map(), sources = [];
          sp.faces.forEach((face, f) => {
            const t = headTri.get(key3(...sp.old[f]));
            if (t === undefined) return;
            if (done.has(t)) { clash++; return; }
            const cs = [tris[3 * t], tris[3 * t + 1], tris[3 * t + 2]];
            const idOf = (m) => cs.find((c) => group[c] === m);
            const vid = (m) => {
              if (m < sp.n0) return idOf(m);
              const [a, b] = sp.parents[m - sp.n0], ia = idOf(a), ib = idOf(b), key = Math.min(ia, ib) + "," + Math.max(ia, ib);
              if (!made.has(key)) { made.set(key, VC + E + sources.length); parents.push(ia, ib, ia); weights.push(0.5, 0.5, 0); sources.push([ia, ib, m - sp.n0]); }
              return made.get(key);
            };
            nt.push(...face.map(vid)); np.push(t); split.add(t);
          });
          const cat = (A, B, T) => { const o = new T(A.length + B.length); o.set(A); o.set(B, A.length); return o; };
          refine = { parents: cat(refine.parents, parents, Uint32Array), weights: cat(refine.weights, weights, Float32Array), tris: cat(refine.tris, nt, Uint32Array),
                     parent: cat(refine.parent, np, Uint32Array), split: cat(refine.split, [...split], Uint32Array) };
          featureSplits.push({ key: fkey, sp, sources, start: E });
          if (clash) console.warn(`${fkey}/split_${fset}.json: ${clash} faces fall on head triangles an earlier split replaced, and are left out`);
        } else console.warn(`${fkey}/split_${fset}.json is missing, so the ${fkey} has no finer triangles`);
      }
      // ?jaw=<name> may come with jaw/round_<name>.json (jaw_v4/peak_round.py): the chin's region, where a vertex whose triangles fall short of a flat
      // 360 degrees by more than the cap (a cone's tip, such as Chin height at its top with Chin depth at its bottom) is moved toward its ring's mean,
      // round after round, on the finished build. No KOTOR chin's free fit is over the cap, so the heads' own chins mostly stay as they are.
      let jawRound = null;
      {
        const r = await fetch(D + `jaw/round_${JAW_SET}.json` + VER, { cache: "no-cache" });
        if (r.ok) {
          const jr = await r.json(), inRegion = new Set(jr.region), ring = new Map(), members = new Map();
          for (const g of jr.region) ring.set(g, new Set());
          for (const [a, b, c] of jr.tris) for (const [u, v] of [[a, b], [b, c], [c, a]]) { if (ring.has(u)) ring.get(u).add(v); if (ring.has(v)) ring.get(v).add(u); }
          const used = new Set(jr.tris.flat());
          for (let i = 0; i < group.length; i++) if (inRegion.has(group[i])) { if (!members.has(group[i])) members.set(group[i], []); members.get(group[i]).push(i); }
          jawRound = { ...jr, used: [...used], ring: new Map([...ring].map(([g, s]) => [g, [...s]])), members };
          // the seam's smoothing (jaw_v4/seam_smooth.py): the merged vertices near the seam between the underside and the neck, each with its weight,
          // smoothed by Taubin's method for a few rounds on every build
          if (jr.seam) {
            const sm = jr.seam, nb = new Map(), mem = new Map(), w = new Map(sm.vertices.map((g, i) => [g, sm.weights[i]]));
            for (const [a, b, c] of sm.tris) for (const [u, v] of [[a, b], [b, c], [c, a]]) { if (!nb.has(u)) nb.set(u, new Set()); if (!nb.has(v)) nb.set(v, new Set()); nb.get(u).add(v); nb.get(v).add(u); }
            for (let i = 0; i < group.length; i++) if (w.has(group[i])) { if (!mem.has(group[i])) mem.set(group[i], []); mem.get(group[i]).push(i); }
            jawRound.seamSmooth = { rounds: sm.rounds, w, nb: new Map([...nb].map(([g, s]) => [g, [...s]])), members: mem };
          }
        }
      }
      const roundPeaks = (out) => {
        const { cap, rounds, step, region, tris: rt, used, ring, members } = jawRound;
        const P = new Map(used.map((g) => { const i = 3 * first[g]; return [g, [out[i], out[i + 1], out[i + 2]]]; }));
        for (let r = 0; r < rounds; r++) {
          const sum = new Map(region.map((g) => [g, 0]));
          for (const t of rt) for (let k = 0; k < 3; k++) {
            const a = t[k]; if (!sum.has(a)) continue;
            const pa = P.get(a), pb = P.get(t[(k + 1) % 3]), pc = P.get(t[(k + 2) % 3]);
            const u = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]], w = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
            const cos = (u[0] * w[0] + u[1] * w[1] + u[2] * w[2]) / Math.hypot(...u) / Math.hypot(...w);
            sum.set(a, sum.get(a) + Math.acos(Math.max(-1, Math.min(1, cos))));
          }
          const moves = [];
          for (const g of region) {
            const wgt = Math.max(0, Math.min(1, ((2 * Math.PI - sum.get(g)) * 180 / Math.PI - cap) / cap));
            if (!wgt) continue;
            const nb = ring.get(g), m = [0, 0, 0];
            for (const n of nb) { const q = P.get(n); m[0] += q[0]; m[1] += q[1]; m[2] += q[2]; }
            const p = P.get(g);
            moves.push([g, [0, 1, 2].map((c) => p[c] + step * wgt * (m[c] / nb.length - p[c]))]);
          }
          if (!moves.length) break;
          for (const [g, q] of moves) P.set(g, q);
        }
        for (const g of region) { const q = P.get(g); for (const i of members.get(g) || []) { out[3 * i] = q[0]; out[3 * i + 1] = q[1]; out[3 * i + 2] = q[2]; } }
        const ss = jawRound.seamSmooth;
        if (!ss) return;
        const Q = new Map([...ss.nb.keys()].map((g) => { const i = 3 * first[g]; return [g, [out[i], out[i + 1], out[i + 2]]]; }));
        const pass = (f) => {
          const next = [];
          for (const [g, wg] of ss.w) {
            const nb = ss.nb.get(g); if (!nb || !nb.length) continue;
            const p = Q.get(g), m = [0, 0, 0];
            for (const n of nb) { const q = Q.get(n); m[0] += q[0]; m[1] += q[1]; m[2] += q[2]; }
            next.push([g, [0, 1, 2].map((c) => p[c] + f * wg * (m[c] / nb.length - p[c]))]);
          }
          for (const [g, q] of next) Q.set(g, q);
        };
        for (let r = 0; r < ss.rounds; r++) { pass(0.5); pass(-0.53); }
        for (const g of ss.w.keys()) { const q = Q.get(g); for (const i of ss.members.get(g) || []) { out[3 * i] = q[0]; out[3 * i + 1] = q[1]; out[3 * i + 2] = q[2]; } }
      };
      let lastExtra = null;
      const meta = [];
      let eyesText = null;
      for (const p of parts) {
        const sl = JSON.parse(p.text).sliders;
        p.first = meta.length;
        p.count = sl.length;
        // a curve handle's or a throat slider's rest value is its middle, the base head's, not 0, which would be no eye or no throat
        sl.forEach((s) => meta.push({ feature: p.key, name: s.name, hint: s.hint, group: s.group, unit: s.unit, kind: s.kind, measure: s.measure, low: s.low, high: s.high, zero: s.kind === "curve" || s.kind === "throat" ? s.mid : 0, fixed: !!s.fixed }));
        // the results list their sliders in their own order, so values are matched to the set's sliders by name, as nose.js does
        const names = sl.map((s) => s.name);
        p.place = p.page.sliders ? p.page.sliders.map((s) => names.indexOf(s.name)) : null;
        p.byName = Object.fromEntries(p.page.heads.map((h) => [h.name, h]));
        const counts = p.page.counts ? p.page.counts.map(String) : [];
        p.last = counts[counts.length - 1];
        if (p.key === "eyes") eyesText = p.text;
        delete p.text;
      }
      if (JSON.parse(merged).sliders.length !== meta.length) console.warn(`the merged set has ${JSON.parse(merged).sliders.length} sliders, the feature sets have ${meta.length}`);
      const index = Object.fromEntries(heads.map((h, i) => [h.name, i]));
      // the values solved for a head with the most sliders, ranges set from all heads ("full"), as the slider page's "Load this head's solved values"
      let solved = function (name) {
        // a slider no page solved for this head rests at its rest value (a curve handle's middle), not at 0
        const out = Float64Array.from(meta, (m) => m.zero || 0);
        let any = false;
        for (const p of parts) {
          const h = p.byName[name], s = h && h.solved && (h.solved.full || h.solved.held_out);
          const v = s && s.counts && s.counts[p.last] && s.counts[p.last].values;
          if (!v) continue;
          any = true;
          v.forEach((x, i) => { const j = p.place ? p.place[i] : i; if (j >= 0 && j < p.count) out[p.first + j] = x; });
        }
        return any ? out : null;
      }
      // a feature with a values file ({ head: { "feature:slider": value } }) takes each head's preset values from it, and the feature's
      // other sliders rest
      const overrides = await Promise.all(parts.filter((p) => p.values).map((p) => p.values).concat(EXTRA_VALUES).map((f) => getJSON(D + f + VER)));
      if (overrides.length) {
        const at = Object.fromEntries(meta.map((m, k) => [m.feature + ":" + m.name, k]));
        const solved0 = solved;
        solved = (name) => {
          const out = solved0(name) || Float64Array.from(meta, (m) => m.zero || 0);
          for (const o of overrides) {
            if (!o[name]) continue;
            const feats = new Set(Object.keys(o[name]).map((k) => k.split(":")[0]));
            meta.forEach((m, k) => { if (feats.has(m.feature)) out[k] = m.zero || 0; });
            for (const [key, v] of Object.entries(o[name])) { if (!(key in at)) throw new Error(`values file names ${key}, which the kit does not have`); out[at[key]] = v; }
          }
          return out;
        };
      }
      const skinPart = parts.find((p) => p.key === "skin");
      if (skinPart && SQ.get("smooth") !== null) {
        const solved1 = solved;
        solved = (name) => { const out = solved1(name) || Float64Array.from(meta, (m) => m.zero || 0); out[skinPart.first] = +SQ.get("smooth"); return out; };
      }
      // the smoothing of the total movement: the merged vertices' movement from the start D is replaced by D + t (S D - D), and every copy of a
      // merged vertex and every new vertex of the finer triangles (by its parents' weights) moves with it
      const skinOp = skinPart ? await fetch(D + "skin/smooth2.bin" + VER, { cache: "no-cache" }).then((r) => r.arrayBuffer()).then((buf) => {
        const [n, nnz] = new Uint32Array(buf, 0, 2);
        return { n, ptr: new Uint32Array(buf, 8, n + 1), col: new Uint32Array(buf, 8 + 4 * (n + 1), nnz), w: new Float32Array(buf, 8 + 4 * (n + 1) + 4 * nnz, nnz) };
      }) : null;
      // a value over 100% runs the smoothing again on its own result: 150% is one full pass and half of a second
      const skinStep = (out, start, t) => {
        const { n, ptr, col, w } = skinOp, d = new Float64Array(3 * n), move = new Float64Array(3 * n);
        for (let g = 0; g < n; g++) { const i = 3 * first[g]; for (let c = 0; c < 3; c++) d[3 * g + c] = out[i + c] - start[i + c]; }
        const d0 = Float64Array.from(d);
        for (let left = t; left > 1e-6; left -= 1) {
          const f = Math.min(1, left), next = new Float64Array(3 * n);
          for (let g = 0; g < n; g++) {
            let x = 0, y = 0, z = 0;
            for (let k = ptr[g]; k < ptr[g + 1]; k++) { const j = 3 * col[k], q = w[k]; x += q * d[j]; y += q * d[j + 1]; z += q * d[j + 2]; }
            next[3 * g] = d[3 * g] + f * (x - d[3 * g]); next[3 * g + 1] = d[3 * g + 1] + f * (y - d[3 * g + 1]); next[3 * g + 2] = d[3 * g + 2] + f * (z - d[3 * g + 2]);
          }
          d.set(next);
        }
        for (let k = 0; k < 3 * n; k++) move[k] = d[k] - d0[k];
        for (let i = 0; i < group.length; i++) { const g = 3 * group[i]; for (let c = 0; c < 3; c++) out[3 * i + c] += move[g + c]; }
        if (refine && lastExtra) {
          const m = Math.min(refine.parents.length / 3, lastExtra.length / 3);
          for (let j = 0; j < m; j++) for (let k = 0; k < 3; k++) {
            const p = refine.parents[3 * j + k], wt = refine.weights[3 * j + k];
            if (!wt) continue;
            const g = 3 * group[p];
            for (let c = 0; c < 3; c++) lastExtra[3 * j + c] += wt * move[g + c];
          }
        }
      };
      let lastValues = null;
      let lastName = null;
      // a fixed movement (the jaw's base) is part of the head, not a slider: it is always applied at 1 and the panel does not list it
      // skin-smooth-2 stack only: ?fixedoff=<feature,...> (or "all") leaves those features' fixed movements out, to measure each source of
      // the skin's roughness on its own
      const FIXED_OFF = new Set((new URLSearchParams(location.search).get("fixedoff") || "").split(",").filter(Boolean));
      const isOff = (s) => FIXED_OFF.has(s.feature) || FIXED_OFF.has("all");
      const fixedAt = meta.map((s, k) => (s.fixed && !isOff(s) ? k : -1)).filter((k) => k >= 0);
      const fixedOffAt = meta.map((s, k) => (s.fixed && isOff(s) ? k : -1)).filter((k) => k >= 0);
      const earKit = EARS_SET ? await getJSON(D + `ears/ears_${EARS_SET}.json` + VER) : null;
      const earsPart = parts.find((p) => p.key === "ears");
      // The neck's lower edge stays where KOTOR's body meets it, on every head (jaw/neck_pin_<set>.json): every slider's movement of a vertex
      // there is scaled by its weight (0 on and below the edge, 1 from 40 mm above it), and a fixed movement, the same for every head, puts
      // the edge on the median of KOTOR's necks
      const neckPin = await getJSON(D + `jaw/neck_pin_${JAW_SET}.json` + VER);
      // the build's last step fairs the line between the lips (mouth/fair_kernel2.json, makehuman_test/mouth_fair_kernel.py): the movement of
      // the opening's two edges from the head's start is moved up or down by dy = K y so that it runs smoothly, whatever the sliders did,
      // and the shared base's own curve of the lips (the tubercle, the bow) is kept
      const fair = await getJSON(D + "mouth/fair_kernel2.json" + VER);
      const fairStep = (out, start) => {
        const vs = fair.vertices, n = vs.length, y = vs.map((v) => out[3 * v + 1] - start[3 * v + 1]), dy = new Float64Array(n);
        for (let i = 0; i < n; i++) { let s = 0; for (let j = 0; j < n; j++) s += fair.K[i * n + j] * y[j]; dy[i] = s; }
        for (const [v, js] of fair.neighbours) { let s = 0; for (const j of js) s += dy[j]; out[3 * v + 1] += 0.5 * s / js.length; }
        vs.forEach((v, i) => { out[3 * v + 1] += dy[i]; });
      };
      const build = (name, values) => {
        if (fixedAt.length || fixedOffAt.length) { values = Float64Array.from(values); for (const k of fixedAt) values[k] = 1; for (const k of fixedOffAt) values[k] = 0; }
        const i = index[name]; lastValues = values; lastName = name;
        const start = starts.subarray(i * VC * 3, (i + 1) * VC * 3);
        const out = builder.build(start, values);
        neckPin.vertices.forEach((v, j) => { for (let c = 0; c < 3; c++) out[3 * v + c] = start[3 * v + c] + neckPin.weights[j] * (out[3 * v + c] - start[3 * v + c]) + neckPin.moves[3 * j + c]; });
        fairStep(out, start);
        if (jawRound) roundPeaks(out);
        if (earKit) earStep(earKit, out, name, Array.from(values).slice(earsPart.first, earsPart.first + earsPart.count));
        lastExtra = refine ? builder.refine_extra() : null;
        for (const { key, sp, sources } of featureSplits) {
          const part = parts.find((p) => p.key === key), x = new Float32Array(3 * sources.length);
          sources.forEach(([ia, ib], j) => { for (let c = 0; c < 3; c++) x[3 * j + c] = 0.5 * (out[3 * ia + c] + out[3 * ib + c]); });
          const at = new Map(); sources.forEach((s, j) => { if (!at.has(s[2])) at.set(s[2], []); at.get(s[2]).push(j); });
          sp.extra.forEach((e, k) => {
            const v = values[part.first + k];
            if (!v) return;
            e.j.forEach((m, i) => { for (const j of at.get(m) || []) for (let c = 0; c < 3; c++) x[3 * j + c] += v * e.d[3 * i + c]; });
          });
          const w = new Float32Array(lastExtra.length + x.length); w.set(lastExtra); w.set(x, lastExtra.length); lastExtra = w;
        }
        if (refine && refine.ear) {
          const s = Array.from(values).slice(earsPart.first, earsPart.first + earsPart.count);
          const x = earKit.kind === "float" ? earFloat(earKit, out, s) : earStitch(earKit, out, s);
          const w = new Float32Array(lastExtra.length + x.length); w.set(lastExtra); w.set(x, lastExtra.length); lastExtra = w;
        }
        if (skinOp && values[skinPart.first]) skinStep(out, start, values[skinPart.first] / 100);
        return out;
      };
      // the stitched ear's new vertices follow every other new vertex; its triangles replace our ear's in viewer 2's mesh (refinedTopo)
      if (earKit && earKit.kind === "stitch" && refine) {
        const start = refine.parents.length / 3, ear = { tris: [], removed: new Set(), parents: [] };
        for (const side of earKit.sides) {
          const first = VC + start + ear.parents.length;
          for (const t of side.tris) ear.tris.push(...t.map((v) => (v >= 0 ? v : first - 1 - v)));
          for (const t of side.removed) ear.removed.add(t);
          ear.old = ear.old || new Set();
          for (const v of side.old) ear.old.add(v);
          ear.uvFits = ear.uvFits || [];
          const fit = { ids: side.uvfrom, q: side.uvq, anchor: side.uvanchor, centre: side.centre };
          ear.uvFits.push(fit);
          side.parent.forEach((ps, i) => ear.parents.push({ ps, ws: side.pw[i], q: side.q[i], fit }));
        }
        refine.ear = ear;
      }
      // the floating ear's vertices follow every other new vertex, and its triangles are added; none of ours is removed. Its texture
      // place and skin weights are those of the plain cheek skin in front of the ear (side.uvanchor).
      if (earKit && earKit.kind === "float" && refine) {
        const start = refine.parents.length / 3, ear = { tris: [], removed: new Set(), old: new Set(), uvFits: [], parents: [] };
        for (const side of earKit.sides) {
          const first = VC + start + ear.parents.length, ps = side.uvanchor;
          for (const t of side.tris) ear.tris.push(...t.map((v) => first + v));
          side.q.forEach(() => ear.parents.push({ ps, ws: ps.map(() => 1 / ps.length) }));
        }
        refine.ear = ear;
      }
      // the fold check of the kit (head_sliders check::Checker): the faults are counted against the head's smoothed start, among the
      // vertices of the eyes' window, with the head's own frame from its eye centres
      const eyesOf = {};
      for (const h of pageAll.heads) eyesOf[h.name] = new Float64Array([...h.eyes[0], ...h.eyes[1]]);
      // two ways to run the check. "kit" is the eye audit's: the head built with the eye sliders only, from the eyes' own start shapes
      // (eyes/starts.bin), so the counts equal the kit's. "shown" is the head as the page shows it, with every feature.
      const eyesPart = parts.find((p) => p.key === "eyes");
      const eyeBuilder = new wasm.Builder(base, tris, keep, eyesText);
      const modes = {
        kit: { builder: eyeBuilder, starts: eyeStarts, pick: (v) => Float64Array.from(v).slice(eyesPart.first, eyesPart.first + eyesPart.count), at: null },
        shown: { builder, starts, pick: (v) => Float64Array.from(v), at: null },
      };
      const startOf = (m, name) => { const i = index[name]; return modes[m].starts.subarray(i * VC * 3, (i + 1) * VC * 3); };
      const foldSetup = (m, name) => { const o = modes[m]; if (o.at !== name) { o.builder.fold_setup(startOf(m, name), eyesOf[name], hiddenV); o.at = name; } return o; };
      const foldMarks = (m, name, values) => { const o = foldSetup(m, name); return JSON.parse(o.builder.fold_marks(startOf(m, name), o.pick(values))); };
      // the blame comes back with slider numbers of the mode's own set; in "kit" mode they are shifted to the merged set's numbers
      const foldBlame = (m, name, values, top) => {
        const o = foldSetup(m, name), r = JSON.parse(o.builder.fold_blame(startOf(m, name), o.pick(values), top)), d = m === "kit" ? eyesPart.first : 0;
        for (const x of r.singles) x.k += d;
        for (const x of r.pairs) { x.a += d; x.b += d; }
        return r;
      };
      // the curve of the last build of each eye (head_sliders Builder.curve_info), read right after it so no other build comes between
      const curveInfo = (e) => { const t = builder.curve_info(e); return t ? JSON.parse(t) : null; };
      return { meta, metaOf: meta, parts, solved, build, curveInfo, foldMarks, foldBlame, names: Object.keys(index), current: () => ({ name: lastName, values: lastValues }), has: (name) => name in index, base, tris, VC, vmap, refine, extra: () => lastExtra, loadMs: performance.now() - t0 };
    })());
  }
  // Viewer 2's mesh with the finer triangles below the lower lids, made once from its own mesh (common.json) and the kit's refinement.
  // Its vertices are viewer 2's 5,852 first, then one per new vertex and side of a seam, then the midpoints of its edges. `vmap` takes
  // each to the build's vertices, where the new ones follow the 4,750. Each new vertex takes the texture place and the skin weights of
  // its corners by its weights, and `fixSkin` does so again after the rig gives the old vertices new weights. `cutter` leaves out the
  // triangles that lie in hidden head triangles, as skinCutter.
  function refinedTopo(common, kit) {
    const R = kit.refine, VC = kit.VC, n = common.n, E = common.edges, full = common.trisFull, shown = common.tris, vmap = kit.vmap;
    const key3 = (a, b, c) => { const k = [a, b, c].sort((x, y) => x - y); return (k[0] * VC + k[1]) * VC + k[2]; };
    const headTri = new Map();
    for (let t = 0; t < kit.tris.length / 3; t++) headTri.set(key3(kit.tris[3 * t], kit.tris[3 * t + 1], kit.tris[3 * t + 2]), t);
    // viewer 2's triangles before its split in four, from the corner quarters [a, mid(a, b), mid(a, c)] of the split ones
    const other = (m, a) => (E[2 * (m - n)] === a ? E[2 * (m - n) + 1] : E[2 * (m - n)]);
    const shownSet = new Set();
    for (let t = 0; t < shown.length / 3; t++) shownSet.add(shown[3 * t] + "," + shown[3 * t + 1] + "," + shown[3 * t + 2]);
    const base = new Map();
    for (let t = 0; t < full.length / 3; t++) {
      const a = full[3 * t], b = full[3 * t + 1], c = full[3 * t + 2];
      if (!(a < n && b >= n && c >= n)) continue;
      const tri = [a, other(b, a), other(c, a)], lo = tri.indexOf(Math.min(...tri)), k = [tri[lo], tri[(lo + 1) % 3], tri[(lo + 2) % 3]].join(",");
      const vis = shownSet.has(a + "," + b + "," + c);
      const was = base.get(k);
      base.set(k, { tri, vis: (was ? was.vis : false) || vis });
    }
    const split = new Set(R.split), byParent = new Map();
    for (let i = 0; i < R.parent.length; i++) { const t = R.parent[i]; if (!byParent.has(t)) byParent.set(t, []); byParent.get(t).push(i); }
    const vm = Array.from(vmap), newOf = new Map(), from = [];
    const tris0 = [], vis0 = [], par0 = [];
    for (const { tri, vis } of base.values()) {
      const t = headTri.get(key3(vmap[tri[0]], vmap[tri[1]], vmap[tri[2]]));
      // near the mouth viewer 2's triangles are not the head's; none of them is split
      if (R.ear && (R.ear.removed.has(t) || tri.some((v) => R.ear.old.has(vmap[v])))) continue;
      if (t === undefined || !split.has(t)) { tris0.push(tri); vis0.push(vis); par0.push(t === undefined ? -1 : t); continue; }
      const corner = (x) => tri[[0, 1, 2].find((k) => vmap[tri[k]] === x)];
      const at = (x) => {
        if (x < VC) return corner(x);
        const j = x - VC, ps = [], ws = [];
        for (let k = 0; k < 3; k++) { const w = R.weights[3 * j + k]; if (w > 1e-6) { ps.push(corner(R.parents[3 * j + k])); ws.push(w); } }
        const key = j + ":" + ps.join(",");
        if (!newOf.has(key)) { newOf.set(key, n + from.length); from.push({ ps, ws, jaw: false }); vm.push(VC + j); }
        return newOf.get(key);
      };
      for (const i of byParent.get(t)) { tris0.push([at(R.tris[3 * i]), at(R.tris[3 * i + 1]), at(R.tris[3 * i + 2])]); vis0.push(vis); par0.push(t); }
    }
    // the stitched ear: its new vertices take the texture place and skin weights of the nearest vertex of our old ear, and keep the
    // normals of their own triangles (jaw: true)
    if (R.ear) {
      const viewerOf = new Map();
      vmap.forEach((v, i) => { if (!viewerOf.has(v)) viewerOf.set(v, i); });
      const at = new Map();
      const vOf = (x) => {
        if (x < VC) return viewerOf.get(x);
        if (!at.has(x)) { at.set(x, n + from.length); const p = R.ear.parents[x - VC - R.parents.length / 3]; from.push({ ps: p.ps.map((v) => viewerOf.get(v)), ws: p.ws, jaw: true, ear: p }); vm.push(x); }
        return at.get(x);
      };
      for (let i = 0; i < R.ear.parents.length; i++) vOf(VC + R.parents.length / 3 + i);
      for (let i = 0; i < R.ear.tris.length; i += 3) { tris0.push([vOf(R.ear.tris[i]), vOf(R.ear.tris[i + 1]), vOf(R.ear.tris[i + 2])]); vis0.push(true); par0.push(-1); }
    }
    const n2 = n + from.length;
    // split in four at the edges' midpoints, as viewer 2's own mesh
    const edgeAt = new Map(), edges = [];
    const mid = (a, b) => { const k = a < b ? a * n2 + b : b * n2 + a; if (!edgeAt.has(k)) { edgeAt.set(k, n2 + edges.length / 2); edges.push(a, b); } return edgeAt.get(k); };
    const tris = [], parent = [];
    tris0.forEach(([a, b, c], i) => {
      if (!vis0[i]) return;
      const ab = mid(a, b), bc = mid(b, c), ca = mid(c, a);
      tris.push(a, ab, ca, ab, b, bc, ca, bc, c, ab, bc, ca);
      for (let k = 0; k < 4; k++) parent.push(par0[i]);
    });
    const total = n2 + edges.length / 2, uv = new Float32Array(2 * total), cu = common.uv;
    uv.set(cu.subarray(0, 2 * n));
    from.forEach(({ ps, ws }, i) => { for (let c = 0; c < 2; c++) uv[2 * (n + i) + c] = ps.reduce((s, p, k) => s + ws[k] * cu[2 * p + c], 0); });
    // the stitched ear's texture places: a flat projection of its rest places onto the old ear's patch of the texture, fitted by least
    // squares to the old ear's vertices (texture place against place on the skull), so the ear's texture is smooth and unbroken
    if (R.ear) {
      const coefOf = new Map(), viewerOf = new Map();
      vmap.forEach((v, i) => { if (!viewerOf.has(v)) viewerOf.set(v, i); });
      for (const fit of R.ear.uvFits) {
        const M = [[0, 0, 0], [0, 0, 0], [0, 0, 0]], rhs = [[0, 0, 0], [0, 0, 0]];
        fit.ids.forEach((v, i) => {
          const vi = viewerOf.get(v); if (vi === undefined) return;
          const r = [1, fit.q[i][0], fit.q[i][1]];
          for (let a = 0; a < 3; a++) { for (let b = 0; b < 3; b++) M[a][b] += r[a] * r[b]; for (let c = 0; c < 2; c++) rhs[c][a] += r[a] * cu[2 * vi + c]; }
        });
        const solve = (Mx, y) => { const A = Mx.map((row, i) => [...row, y[i]]); for (let i = 0; i < 3; i++) { let p = i; for (let k = i + 1; k < 3; k++) if (Math.abs(A[k][i]) > Math.abs(A[p][i])) p = k; [A[i], A[p]] = [A[p], A[i]]; for (let k = 0; k < 3; k++) if (k !== i) { const f = A[k][i] / A[i][i]; for (let j = i; j < 4; j++) A[k][j] -= f * A[i][j]; } } return A.map((row, i) => row[3] / row[i]); };
        coefOf.set(fit, [solve(M, rhs[0]), solve(M, rhs[1])]);
      }
      from.forEach((f, i) => {
        if (!f.ear || !f.ear.fit) return;
        // the old ear's patch carries the old ear's painted shading, so the projection is shrunk to a twelfth and moved onto the plain
        // cheek skin in front of the ear (the mean texture place of the band's vertices there)
        const fit = f.ear.fit, co = coefOf.get(fit), dx = f.ear.q[0] - fit.centre[0], dy = f.ear.q[1] - fit.centre[1];
        const at = fit.anchor.map((v) => viewerOf.get(v)).filter((v) => v !== undefined);
        for (let c = 0; c < 2; c++) uv[2 * (n + i) + c] = at.reduce((a, v) => a + cu[2 * v + c], 0) / at.length + 0.08 * (co[c][1] * dx + co[c][2] * dy);
      });
    }
    for (let k = 0; k < edges.length / 2; k++) for (let c = 0; c < 2; c++) uv[2 * (n2 + k) + c] = (uv[2 * edges[2 * k] + c] + uv[2 * edges[2 * k + 1] + c]) / 2;
    const fixSkin = (idx, w) => {
      from.forEach(({ ps, ws }, i) => {
        const acc = new Map();
        ps.forEach((p, k) => { for (let s = 0; s < 4; s++) { const b = idx[4 * p + s], x = w[4 * p + s] * ws[k]; if (x > 0) acc.set(b, (acc.get(b) || 0) + x); } });
        const top = [...acc.entries()].sort((a, b) => b[1] - a[1]).slice(0, 4), sum = top.reduce((s, x) => s + x[1], 0) || 1, v = n + i;
        for (let s = 0; s < 4; s++) { idx[4 * v + s] = top[s] ? top[s][0] : 0; w[4 * v + s] = top[s] ? top[s][1] / sum : 0; }
      });
    };
    // the normals of the new vertices and of the midpoints next to them: their corners' normals by their weights, so the fine skin
    // shades as smoothly as the head's own triangles did and no flat face of a split triangle shows
    const midNew = [];
    // the jaw's new vertices carry real geometry, so they and the midpoints next to them keep the normals of their own triangles
    const isEye = (v) => v >= n && v < n + from.length && !from[v - n].jaw;
    for (let k = 0; k < edges.length / 2; k++) if (isEye(edges[2 * k]) || isEye(edges[2 * k + 1])) midNew.push(k);
    const fixNormals = (N) => {
      from.forEach(({ ps, ws, jaw }, i) => {
        if (jaw) return;
        let x = 0, y = 0, z = 0;
        ps.forEach((p, k) => { x += ws[k] * N[3 * p]; y += ws[k] * N[3 * p + 1]; z += ws[k] * N[3 * p + 2]; });
        const l = Math.hypot(x, y, z) || 1, v = 3 * (n + i);
        N[v] = x / l; N[v + 1] = y / l; N[v + 2] = z / l;
      });
      for (const k of midNew) {
        const a = 3 * edges[2 * k], b = 3 * edges[2 * k + 1], v = 3 * (n2 + k);
        const x = N[a] + N[b], y = N[a + 1] + N[b + 1], z = N[a + 2] + N[b + 2], l = Math.hypot(x, y, z) || 1;
        N[v] = x / l; N[v + 1] = y / l; N[v + 2] = z / l;
      }
    };
    const skinIndex = new common.skinIndex.constructor(4 * n2), skinWeight = new Float32Array(4 * n2);
    skinIndex.set(common.skinIndex); skinWeight.set(common.skinWeight);
    fixSkin(skinIndex, skinWeight);
    const T = new Uint32Array(tris), m = T.length / 3;
    let last = null, lastIndex = null;
    const cutter = (hidden) => {
      const sig = hidden.join(",");
      if (sig === last) return lastIndex;
      const hide = new Set(hidden), keep = [];
      for (let t = 0; t < m; t++) if (!hide.has(parent[t])) keep.push(T[3 * t], T[3 * t + 1], T[3 * t + 2]);
      last = sig;
      lastIndex = new THREE.BufferAttribute(new Uint32Array(keep), 1);
      return lastIndex;
    };
    return { n: n2, tris: T, edges: new Uint32Array(edges), uv, skinIndex, skinWeight, vmap: Uint32Array.from(vm), parent, fixSkin, fixNormals, cutter, refined: true };
  }
  // our 4,750 positions as viewer 2's 5,852
  function toViewer(world, vmap, out) {
    out = out || new Float32Array(3 * vmap.length);
    for (let i = 0; i < vmap.length; i++) { const v = 3 * vmap[i]; out[3 * i] = world[v]; out[3 * i + 1] = world[v + 1]; out[3 * i + 2] = world[v + 2]; }
    return out;
  }

  // ---------- the eyeballs and the generated upper lid piece, made by head_eyes as on the slider page ----------
  let eyeP = null;
  function eyeKit(uv4750) {
    return eyeP || (eyeP = (async () => {
      const k = await kit();
      const L = await loader();
      const [m, edges] = await Promise.all([L.loadCrate("head_eyes", MOD_ROOT, EYES_MODULE_VER + "c" + EYE_CURVE_VER), getJSON("/lids/data/lid_edges.json")]);
      const maker = new m.LidMaker(k.tris, k.base.subarray(0, 3 * edges.vertices));
      for (const key of ["L", "R"]) {
        const e = edges.eyes[key];
        maker.add_eye(new Uint32Array(e.edge), new Uint8Array(e.lid.map((l) => (l === "upper" ? 1 : 0))), e.inner_corner, e.outer_corner, new Uint32Array(e.eyeball_centre_vertices), e.temple_is_plus_x);
      }
      return { maker, edges, uv: uv4750, tris: k.tris, VC: k.VC, kit: k };
    })());
  }
  // the eye's picture used when the head has no eye texture of its own: a white eye, a brown iris and a black pupil, one eye in each half
  let drawnEye = null;
  function drawnEyeMap() {
    if (drawnEye) return drawnEye;
    const c = document.createElement("canvas");
    c.width = 1024; c.height = 512;
    const g = c.getContext("2d");
    g.fillStyle = "#f1eee8";
    g.fillRect(0, 0, 1024, 512);
    for (const cx of [256, 768]) {
      const grad = g.createRadialGradient(cx, 256, 20, cx, 256, 123);
      grad.addColorStop(0, "#8a6035"); grad.addColorStop(0.75, "#6b4727"); grad.addColorStop(1, "#2e1f12");
      g.fillStyle = grad;
      g.beginPath(); g.arc(cx, 256, 123, 0, 7); g.fill();
      g.fillStyle = "#050403";
      g.beginPath(); g.arc(cx, 256, 50, 0, 7); g.fill();
    }
    return (drawnEye = new THREE.CanvasTexture(c));
  }
  function eyeCentreOf(edges, world, key) {
    const ids = edges.eyes[key].eyeball_centre_vertices, c = [0, 0, 0];
    for (const v of ids) for (let k = 0; k < 3; k++) c[k] += world[3 * v + k] / ids.length;
    return c;
  }
  // an eye's radius in metres, read from its 8 eyeball-centre vertices: the Eyeball size slider scales their ring (6.907 mm from its
  // mean at the radius of 12.3 mm) with the radius, as head_eyes and the paint read it
  function eyeRadiusOf(edges, world, key) {
    const ids = edges.eyes[key].eyeball_centre_vertices, c = eyeCentreOf(edges, world, key);
    let s = 0;
    for (const v of ids) for (let k = 0; k < 3; k++) s += (world[3 * v + k] - c[k]) ** 2;
    return 0.0123 * Math.sqrt(s / ids.length) / 0.006907;
  }
  // the two eyeballs, spheres round the eyeball-centre vertices at each eye's own radius, as one mesh. Their texture coordinates are laid out as viewer 2's
  // eye textures expect: a point made from the unit point (x, y, z) reads (x / 4 + 0.25 + half, y / 2 + 0.5).
  function eyeballMesh(edges, world, map, clay, head) {
    const old = OLD_BALLS && head && OLD_BALLS[head];
    const cs = ["L", "R"].map((key) => eyeCentreOf(edges, world, key)), shift = old && OLD_SHIFT && OLD_SHIFT[head] ? OLD_SHIFT[head] / 1000 : 0;
    const R = 20, per = (R + 1) * 2 * R;
    const P = new Float32Array(3 * 2 * per), UV = new Float32Array(2 * 2 * per), idx = [];
    ["L", "R"].forEach((key, e) => {
      const c = eyeCentreOf(edges, world, key), r = eyeRadiusOf(edges, world, key);
      for (let j = 0; j < per; j++) {
        const a = Math.floor(j / (2 * R)) * Math.PI / R, b = (j % (2 * R)) * Math.PI / R;
        const u = [Math.sin(a) * Math.cos(b), Math.sin(a) * Math.sin(b), Math.cos(a)];
        const i = e * per + j;
        for (let k = 0; k < 3; k++) P[3 * i + k] = c[k] + r * u[k];
        let t = u;
        if (old && old[key]) {
          // the point seen from the front at the old radius; points beyond the texture's outline take its rim
          const o = old[key], inward = cs[e][0] > cs[1 - e][0] ? -1 : 1, x = (u[0] * r - inward * shift) / o[3], y = u[1] * r / o[3], q = Math.hypot(x, y);
          t = q > 0.999 ? [0.999 * x / q, 0.999 * y / q] : [x, y];
        }
        UV[2 * i] = t[0] / 4 + 0.25 + 0.5 * e; UV[2 * i + 1] = t[1] / 2 + 0.5;
      }
      for (let ra = 0; ra < R; ra++) for (let b = 0; b < 2 * R; b++) {
        const i0 = e * per + ra * 2 * R + b, i1 = e * per + ra * 2 * R + ((b + 1) % (2 * R));
        idx.push(i0, i1 + 2 * R, i1, i0, i0 + 2 * R, i1 + 2 * R);
      }
    });
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(P, 3));
    g.setAttribute("uv", new THREE.BufferAttribute(UV, 2));
    g.setIndex(idx);
    g.computeVertexNormals();
    const mat = clay ? new THREE.MeshStandardMaterial({ color: new THREE.Color(0.72, 0.64, 0.58), roughness: 0.75, metalness: 0 })
      : new THREE.MeshStandardMaterial({ color: 0xffffff, map: map || drawnEyeMap(), roughness: 0.4, metalness: 0 });
    const mesh = new THREE.Mesh(g, mat);
    mesh.frustumCulled = false;
    return mesh;
  }
  const pixelCache = new WeakMap();
  function pixelsOf(t) {
    if (!t || !t.image) return null;
    if (!pixelCache.has(t)) {
      const im = t.image, c = document.createElement("canvas");
      c.width = im.width; c.height = im.height;
      const g = c.getContext("2d");
      g.drawImage(im, 0, 0);
      pixelCache.set(t, { w: c.width, h: c.height, data: g.getImageData(0, 0, c.width, c.height).data });
    }
    return pixelCache.get(t);
  }
  function sampleColour(px, u, v, r) {
    const cx = Math.round(u * (px.w - 1)), cy = Math.round((1 - v) * (px.h - 1)), acc = [0, 0, 0];
    let n = 0;
    for (let dy = -r; dy <= r; dy++) for (let dx = -r; dx <= r; dx++) {
      const x = Math.min(px.w - 1, Math.max(0, cx + dx)), y = Math.min(px.h - 1, Math.max(0, cy + dy)), o = 4 * (y * px.w + x);
      for (let k = 0; k < 3; k++) acc[k] += px.data[o + k] / 255;
      n++;
    }
    return acc.map((a) => a / n);
  }
  // one eye's piece and lash strip, in a group that turns about the pivot. The piece takes its colour from the paint above it, as on the
  // slider page, and is clay when the head has no paint.
  function pieceGroup(kit, e, map, closed) {
    const { maker, uv: uv4750 } = kit;
    const info = JSON.parse(maker.info(e));
    const pos = maker.positions(e), t = maker.triangles(e), from = maker.colour_from(e), w = maker.colour_weights(e), shade = maker.shade(e), column = maker.column(e);
    const pv = info.pivot, n = pos.length / 3;
    const local = new Float32Array(pos.length), uv = new Float32Array(2 * n), col = new Float32Array(3 * n), raw = new Float32Array(3 * n);
    for (let i = 0; i < n; i++) {
      for (let k = 0; k < 3; k++) local[3 * i + k] = pos[3 * i + k] - pv[k];
      for (let k = 0; k < 4; k++) { const v = from[4 * i + k]; uv[2 * i] += w[4 * i + k] * uv4750[2 * v]; uv[2 * i + 1] += w[4 * i + k] * uv4750[2 * v + 1]; }
    }
    const px = pixelsOf(map);
    for (let i = 0; i < n; i++) raw.set(px ? sampleColour(px, uv[2 * i], uv[2 * i + 1], 6) : [0.72, 0.64, 0.58], 3 * i);
    const stride = column.filter((c) => c === 0).length, cols = Math.max(...column) + 1;
    for (let i = 0; i < n; i++) {
      const j = column[i], acc = [0, 0, 0];
      let ws = 0;
      for (let d = -4; d <= 4; d++) {
        const jj = j + d;
        if (jj < 0 || jj >= cols || i + d * stride >= stride * cols || i + d * stride < 0) continue;
        const wt = Math.exp(-(d * d) / 8), o = 3 * (i + d * stride);
        for (let k = 0; k < 3; k++) acc[k] += wt * raw[o + k];
        ws += wt;
      }
      for (let k = 0; k < 3; k++) col[3 * i + k] = (acc[k] / ws) * shade[i];
    }
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(local, 3));
    g.setAttribute("color", new THREE.BufferAttribute(col, 3));
    g.setIndex(new THREE.BufferAttribute(t, 1));
    g.computeVertexNormals();
    const group = new THREE.Group();
    group.position.set(pv[0], pv[1], pv[2]);
    // the piece on the curve turns about the line through the eyeball's centre parallel to the line through the tips
    const axis = new THREE.Vector3(...info.axis);
    group.quaternion.setFromAxisAngle(axis, closed ? (info.closed_angle * Math.PI) / 180 : 0);
    group.userData = { closedAngle: info.closed_angle, closed, axis };
    const mesh = new THREE.Mesh(g, new THREE.MeshStandardMaterial({ color: 0xffffff, vertexColors: true, roughness: 0.82, metalness: 0, side: THREE.DoubleSide }));
    mesh.frustumCulled = false;
    group.add(mesh);
    const lp = maker.lash_positions(e), lt = maker.lash_triangles(e);
    for (let i = 0; i < lp.length / 3; i++) for (let k = 0; k < 3; k++) lp[3 * i + k] -= pv[k];
    const lg = new THREE.BufferGeometry();
    lg.setAttribute("position", new THREE.BufferAttribute(lp, 3));
    lg.setIndex(new THREE.BufferAttribute(lt, 1));
    lg.computeVertexNormals();
    const lash = new THREE.Mesh(lg, new THREE.MeshStandardMaterial({ color: 0x1c1612, roughness: 0.9, metalness: 0, side: THREE.DoubleSide }));
    lash.frustumCulled = false;
    group.add(lash);
    return group;
  }
  // the eyeballs and both pieces of a head (positions of our 4,750 vertices in metres), and the skin faces of our 4,750 that they replace
  function eyes(kit, world, o) {
    for (const e of [0, 1]) { const c = kit.kit.curveInfo(e); kit.maker.set_curve(e, new Float32Array(c ? c.upper : []), new Float32Array(c ? c.lower : [])); }
    kit.maker.build(world, 0, EYE_LASH_LENGTH, EYE_LASH_THICKNESS, 35, false, 0);
    const hidden = [...kit.maker.hidden_faces(0), ...kit.maker.hidden_faces(1)];
    const root = new THREE.Group();
    root.matrixAutoUpdate = false;
    root.add(eyeballMesh(kit.edges, world, o.eyeMap, o.clay, o.head));
    for (const e of [0, 1]) root.add(pieceGroup(kit, e, o.clay ? null : o.map, o.closed));
    foldOnEyes(kit.kit, root, world);
    const balls = ["L", "R"].map((key) => ({ c: eyeCentreOf(kit.edges, world, key), r: eyeRadiusOf(kit.edges, world, key) }));
    return { root, hidden, balls };
  }
  // ---------- the fold view: the faulty triangles of the shown head, and the sliders that cause them ----------
  // The check is the kit's (head_sliders check::Checker, run by the browser module): a triangle is faulty when it is turned over
  // against the head it started from, or lies beside a neighbour it now meets at more than 90 degrees where it met at under 45.
  // `count` is the kit's number (a fold of two neighbours counts once), `tris` the triangles drawn.
  const fold = { mode: "kit", on: false, hi: null, hiLabel: "", tris: [], count: null, mesh: null, root: null, world: null, kit: null, blame: null, blameKey: "", blameMs: 0, busy: false, worst: null, timer: 0, boxes: [] };
  const foldBoxes = fold.boxes;
  const FOLD_RED = [1, 0.04, 0.04], FOLD_HI = [1, 0.92, 0.1];
  const FOLD_LIFT = 0.0005;
  // the orbit controls of the page's camera, taken when viewer2.js makes them (this file loads first), for the button that frames the folds
  let orbit = null;
  if (window.THREE && THREE.OrbitControls) {
    const OC = THREE.OrbitControls;
    const W = function (o, d) { const c = new OC(o, d); orbit = c; return c; };
    W.prototype = OC.prototype;
    THREE.OrbitControls = W;
  }
  const redraw = () => window.dispatchEvent(new Event("resize"));
  function foldColours() {
    const col = new Float32Array(9 * fold.tris.length);
    fold.tris.forEach((t, i) => { const c = fold.hi && fold.hi.has(t) ? FOLD_HI : FOLD_RED; for (let v = 0; v < 3; v++) col.set(c, 9 * i + 3 * v); });
    return col;
  }
  function foldMesh(k, world, r) {
    const T = k.tris, B = k.base, n = r.tris.length, P = new Float32Array(9 * n), N = new Float32Array(3 * n);
    r.tris.forEach((t, i) => {
      const id = [T[3 * t], T[3 * t + 1], T[3 * t + 2]];
      // the push out of the skin follows the base head's outward side, as a turned-over triangle's own normal points inward
      const a = id.map((v) => [B[3 * v], B[3 * v + 1], B[3 * v + 2]]);
      const u = [0, 1, 2].map((c) => a[1][c] - a[0][c]), w = [0, 1, 2].map((c) => a[2][c] - a[0][c]);
      const nn = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]], l = Math.hypot(...nn) || 1;
      id.forEach((v, j) => { for (let c = 0; c < 3; c++) P[9 * i + 3 * j + c] = world[3 * v + c] + (FOLD_LIFT * nn[c]) / l; });
      N.set(nn.map((x) => x / l), 3 * i);
    });
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(P, 3));
    g.setAttribute("color", new THREE.BufferAttribute(foldColours(), 3));
    const m = new THREE.Mesh(g, new THREE.MeshBasicMaterial({ vertexColors: true, side: THREE.DoubleSide, polygonOffset: true, polygonOffsetFactor: -4, polygonOffsetUnits: -4 }));
    m.frustumCulled = false;
    m.name = "folds";
    // the faulty triangles are often under a millimetre wide, so each one also gets a dot of 7 pixels at its centre
    const cen = new Float32Array(3 * n), cg = new THREE.BufferGeometry();
    for (let i = 0; i < n; i++) for (let c = 0; c < 3; c++) cen[3 * i + c] = (P[9 * i + c] + P[9 * i + 3 + c] + P[9 * i + 6 + c]) / 3;
    cg.setAttribute("position", new THREE.BufferAttribute(cen, 3));
    { const col = g.getAttribute("color").array, c3 = new Float32Array(3 * n); for (let i = 0; i < n; i++) for (let c = 0; c < 3; c++) c3[3 * i + c] = col[9 * i + c]; cg.setAttribute("color", new THREE.BufferAttribute(c3, 3)); }
    const dots = new THREE.Points(cg, new THREE.PointsMaterial({ size: 7, sizeAttenuation: false, vertexColors: true, depthTest: false, transparent: true }));
    dots.frustumCulled = false;
    dots.renderOrder = 10;
    m.add(dots);
    m.userData.normals = N;
    return m;
  }
  // called by eyes() after every build of the head, and by the toggle
  function foldAttach(k, root, world) {
    const cur = k.current();
    if (!cur.name || !cur.values) return;
    const r = k.foldMarks(fold.mode, cur.name, cur.values);
    fold.count = r.count;
    fold.tris = r.tris;
    fold.mesh = foldMesh(k, world, r);
    root.add(fold.mesh);
    foldBoxes.forEach((b) => b.update());
  }
  function foldOnEyes(k, root, world) {
    fold.root = root; fold.world = world; fold.kit = k;
    fold.mesh = null;
    if (!fold.on) return;
    const cur = k.current();
    if (fold.hi && fold.hiHead !== cur.name) fold.hi = null;
    foldAttach(k, root, world);
    if (fold.blame && fold.blameKey !== foldKey(k)) {
      foldBoxes.forEach((b) => b.update());
      clearTimeout(fold.timer);
      fold.timer = setTimeout(() => foldBlame(), 700);
    }
  }
  const foldKey = (k) => { const c = k.current(); return fold.mode + "|" + c.name + "|" + Array.from(c.values).join(","); };
  function foldSet(on) {
    fold.on = on;
    if (fold.mesh) { fold.mesh.parent && fold.mesh.parent.remove(fold.mesh); dispose(fold.mesh); fold.mesh = null; }
    if (on && fold.kit && fold.root) foldAttach(fold.kit, fold.root, fold.world);
    foldBoxes.forEach((b) => b.update());
    redraw();
  }
  function foldHighlight(tris, label) {
    fold.hi = tris && tris.length ? new Set(tris) : null;
    fold.hiLabel = fold.hi ? label : "";
    fold.hiHead = fold.kit ? fold.kit.current().name : null;
    if (fold.mesh) {
      fold.mesh.geometry.setAttribute("color", new THREE.BufferAttribute(foldColours(), 3));
      const dots = fold.mesh.children[0], col = foldColours(), c3 = new Float32Array(3 * fold.tris.length);
      for (let i = 0; i < fold.tris.length; i++) for (let c = 0; c < 3; c++) c3[3 * i + c] = col[9 * i + c];
      dots.geometry.setAttribute("color", new THREE.BufferAttribute(c3, 3));
    }
    foldBoxes.forEach((b) => b.update());
    redraw();
  }
  function foldBlame() {
    const k = fold.kit;
    if (!k || fold.busy) return;
    fold.busy = true;
    foldBoxes.forEach((b) => b.update());
    setTimeout(() => {
      const cur = k.current(), t0 = performance.now();
      fold.blame = k.foldBlame(fold.mode, cur.name, cur.values, 10);
      fold.blameMs = performance.now() - t0;
      fold.blameKey = foldKey(k);
      fold.busy = false;
      foldBoxes.forEach((b) => b.update());
    }, 20);
  }
  // the presets of all heads, counted with the same check
  function foldWorst() {
    const k = fold.kit;
    if (!k || fold.worstBusy) return;
    fold.worstBusy = true;
    const names = k.names.filter((n) => k.solved(n)), rows = [], t0 = performance.now();
    let i = 0;
    const step = () => {
      for (let n = 0; n < 4 && i < names.length; n++, i++) rows.push([names[i], k.foldMarks(fold.mode, names[i], k.solved(names[i])).count]);
      fold.worstProgress = `${i} of ${names.length}`;
      if (i < names.length) { foldBoxes.forEach((b) => b.update()); setTimeout(step, 0); return; }
      rows.sort((a, b) => b[1] - a[1]);
      fold.worst = { rows, ms: performance.now() - t0, heads: rows.length, bad: rows.filter((r) => r[1] > 0).length, total: rows.reduce((s, r) => s + r[1], 0) };
      fold.worstBusy = false;
      foldBoxes.forEach((b) => b.update());
    };
    step();
  }
  function foldFrame() {
    if (!fold.mesh || !orbit || !orbit.object) return false;
    const m = fold.mesh, pos = m.geometry.attributes.position, nrm = m.userData.normals;
    const pick = fold.hi && fold.hi.size ? fold.tris.map((t, i) => [t, i]).filter(([t]) => fold.hi.has(t)).map((x) => x[1]) : fold.tris.map((t, i) => i);
    if (!pick.length) return false;
    m.updateWorldMatrix(true, false);
    const pts = [], nsum = new THREE.Vector3();
    for (const i of pick) {
      for (let v = 0; v < 3; v++) pts.push(new THREE.Vector3().fromBufferAttribute(pos, 3 * i + v).applyMatrix4(m.matrixWorld));
      nsum.add(new THREE.Vector3(nrm[3 * i], nrm[3 * i + 1], nrm[3 * i + 2]).transformDirection(m.matrixWorld));
    }
    const c = pts.reduce((a, p) => a.add(p), new THREE.Vector3()).multiplyScalar(1 / pts.length);
    const radius = Math.max(0.012, ...pts.map((p) => p.distanceTo(c)));
    const cam = orbit.object, dir = cam.position.clone().sub(orbit.target).normalize();
    if (nsum.lengthSq() > 0) dir.copy(nsum.normalize());
    orbit.minDistance = Math.min(orbit.minDistance, 0.05);
    const d = Math.min(orbit.maxDistance, Math.max(orbit.minDistance, (radius / Math.tan((cam.fov * Math.PI) / 360)) * 1.5));
    orbit.target.copy(c);
    cam.position.copy(c).addScaledVector(dir, d);
    cam.lookAt(c);
    orbit.update();
    redraw();
    return true;
  }
  const foldStyle = document.createElement("style");
  foldStyle.textContent = `.fold-box .fold-list { margin: 6px 0 0; padding: 0; list-style: none; display: grid; gap: 3px; }
.fold-box .fold-list button { box-sizing: border-box; width: 100%; flex-wrap: wrap; display: flex; justify-content: space-between; gap: 10px; text-align: left; background: transparent; border: 1px solid var(--line-hi); color: var(--ink-soft); padding: 4px 8px; font: 500 12px var(--title); cursor: pointer; border-radius: 2px; }
.fold-box .fold-list button:hover { border-color: var(--accent); color: var(--ink); }
.fold-box .fold-list button[aria-pressed="true"] { background: var(--accent-dim); border-color: #ffe81a; color: var(--ink); }
.fold-box .fold-list .n { white-space: nowrap; color: var(--accent); }
.fold-box h3 { margin: 10px 0 0; font: 600 12px var(--title); letter-spacing: 0.04em; }
.fold-box .fold-key { display: inline-block; width: 10px; height: 10px; margin-right: 5px; vertical-align: -1px; }`;
  document.head.appendChild(foldStyle);
  function foldBox() {
    const root = el("section", "group sl-tools fold-box");
    const gh = el("div", "group-head");
    gh.append(el("h2", "section-title", "Skin folds"));
    const status = el("p", "sl-note");
    const row = el("div", "sl-row");
    const seg = el("div", "seg sl-buttons");
    const mk = (label, note, fn) => { const b = el("button", null, label); b.type = "button"; b.dataset.note = note; b.onclick = fn; seg.append(b); return b; };
    const tog = mk("Show folds", "Draws every faulty triangle of the shown head in red, a little in front of the skin, and keeps it up to date as a slider moves.", () => foldSet(!fold.on));
    const frame = mk("Frame the folds", "Moves the camera close to the faulty triangles, or to the highlighted ones.", () => { if (!foldFrame()) status.textContent = "There is no fold to frame."; });
    row.append(el("span", "caption", "Folds"), seg);
    const row2 = el("div", "sl-row");
    const seg2 = el("div", "seg sl-buttons");
    const mk2 = (label, note, fn) => { const b = el("button", null, label); b.type = "button"; b.dataset.note = note; b.onclick = fn; seg2.append(b); return b; };
    const why = mk2("Which sliders cause it", "Sets each slider back to 0 on its own, and each pair among the ten sliders that matter most, and counts the faulty triangles that go away.", () => foldBlame());
    const worst = mk2("Worst heads", "Counts the faulty triangles of every head's preset and lists the heads with the most.", () => foldWorst());
    row2.append(el("span", "caption", "Causes"), seg2);
    const row3 = el("div", "sl-row");
    const seg3 = el("div", "seg sl-buttons");
    const modeBtns = {};
    for (const [m, label, note] of [["kit", "Eye sliders only", "Counts the faults as the kit does: the head built from the eye sliders alone on the eyes' own start shape. These counts equal the kit's."], ["shown", "Head as shown", "Counts the faults of the head as it is shown, with the values of every feature."]]) {
      const b = el("button", null, label); b.type = "button"; b.dataset.note = note;
      b.onclick = () => { if (fold.mode === m) return; fold.mode = m; fold.blame = null; fold.worst = null; fold.hi = null; clearTimeout(fold.timer); foldSet(fold.on); };
      seg3.append(b); modeBtns[m] = b;
    }
    row3.append(el("span", "caption", "Check"), seg3);
    const out = el("div", "fold-out");
    const hint = el("p", "hint");
    root.addEventListener("pointerover", (e) => { const t = e.target.closest && e.target.closest("[data-note]"); if (t) hint.textContent = t.dataset.note; });
    root.addEventListener("pointerleave", () => { hint.textContent = ""; });
    root.append(gh, status, row, row2, row3, out, hint);
    const label = (k) => { const m = fold.kit.current && foldMeta()[k]; return m ? `${m.name} (${m.feature})` : "slider " + k; };
    const listRow = (text, n, tris, tag, extra) => {
      const b = el("button");
      b.type = "button";
      const key = tag;
      b.dataset.key = key;
      b.setAttribute("aria-pressed", fold.hi && fold.hiLabel === key ? "true" : "false");
      b.append(el("span", null, text), el("span", "n", extra ? `${n} go away (${extra})` : `${n} go away`));
      b.onclick = () => foldHighlight(fold.hiLabel === key ? null : tris, key);
      const li = el("li");
      li.append(b);
      return li;
    };
    const update = () => {
      for (const m in modeBtns) modeBtns[m].setAttribute("aria-pressed", fold.mode === m ? "true" : "false");
      tog.setAttribute("aria-pressed", fold.on ? "true" : "false");
      tog.textContent = fold.on ? "Hide folds" : "Show folds";
      frame.disabled = !fold.on || !fold.tris.length;
      why.disabled = !fold.on || fold.busy;
      worst.disabled = !fold.kit || !!fold.worstBusy;
      if (!fold.kit) status.textContent = "The fold view needs the head made by the sliders, shown under Shape in the tab Look.";
      else if (!fold.on) status.textContent = "The folds are off. Show folds draws each faulty triangle of the head in red.";
      else status.textContent = `${fold.count} faults, drawn as ${fold.tris.length} red triangles.${fold.hi ? ` The ${fold.hi.size} yellow ones are what "${fold.hiLabel.replace(/^[a-z]+:/, "")}" causes.` : ""} A fault is a triangle turned over against the head it started from, or one of two neighbours that now meet at more than 90 degrees.`;
      out.replaceChildren();
      if (fold.on && (fold.busy || fold.blame)) {
        const h = el("h3", null, "Sliders that cause the folds");
        out.append(h);
        if (fold.busy) out.append(el("p", "sl-note", "Counting, with 100 or so heads built…"));
        else if (fold.blame) {
          const stale = fold.blameKey !== (fold.kit ? foldKey(fold.kit) : "");
          out.append(el("p", "sl-note", `${stale ? "The values changed, so this is out of date and is counted again in a moment. " : ""}Each number is how many of the ${fold.blame.count} faults go away when those sliders are set to 0 and the others stay. Counted in ${Math.round(fold.blameMs)} ms.`));
          if (!fold.blame.singles.length) out.append(el("p", "sl-note", fold.blame.count ? "No single slider removes a fault." : "This head has no fault."));
          const ul = el("ul", "fold-list");
          for (const s of fold.blame.singles.slice(0, 10)) ul.append(listRow(label(s.k), s.saved, s.tris, "one:" + label(s.k)));
          out.append(ul);
          const pairs = fold.blame.pairs.filter((p) => p.extra > 0).sort((x, y) => y.saved - x.saved || y.extra - x.extra).slice(0, 10);
          if (!pairs.length && fold.blame.singles.length) out.append(el("p", "sl-note", "No pair of sliders removes more faults than the better one of the two alone."));
          if (pairs.length) {
            out.append(el("h3", null, "Pairs of sliders (only pairs that remove more than the better one alone)"));
            const pl = el("ul", "fold-list");
            for (const p of pairs) pl.append(listRow(`${label(p.a)} and ${label(p.b)}`, p.saved, p.tris, `pair:${label(p.a)} and ${label(p.b)}`, p.extra ? `${p.extra} more than the better one alone` : "no more than one alone"));
            out.append(pl);
          }
        }
      }
      if (fold.worstBusy) { out.append(el("h3", null, "Worst heads")); out.append(el("p", "sl-note", `Counting the presets, ${fold.worstProgress}…`)); }
      else if (fold.worst) {
        const w = fold.worst;
        out.append(el("h3", null, "Worst heads"));
        out.append(el("p", "sl-note", `${w.bad} of ${w.heads} presets have a fault, ${w.total} faults in all. Counted in ${Math.round(w.ms)} ms. Click a head to load its preset.`));
        const ul = el("ul", "fold-list");
        for (const [name, n] of w.rows.slice(0, 10)) {
          const b = el("button");
          b.type = "button";
          const info = window.HEAD_INFO && window.HEAD_INFO[name];
          b.append(el("span", null, `${info ? info.label + " " : ""}(${name})`), el("span", "n", `${n} faults`));
          b.onclick = () => { const p = document.querySelector(`.portrait[data-head="${name}"]`); if (p) p.click(); };
          const li = el("li");
          li.append(b);
          ul.append(li);
        }
        out.append(ul);
      }
    };
    update();
    return { root, update };
  }
  const foldMeta = () => fold.kit.metaOf;
  const dispose = (root) => root.traverse((x) => { if (x.geometry) x.geometry.dispose(); if (x.material) x.material.dispose(); });
  // Viewer 2 draws our head split once more, each triangle cut in four at its edges' midpoints. Each of its triangles is keyed by the
  // triangle of our 4,750 it lies in, so the faces the lid piece replaces can be left out of the drawn index.
  function skinCutter(topo, vmap, kit) {
    const { tris, VC } = kit, T = topo.tris, n = topo.n, E = topo.edges, m = T.length / 3, keys = new Float64Array(m);
    for (let t = 0; t < m; t++) {
      const s = new Set();
      for (let c = 0; c < 3; c++) {
        const v = T[3 * t + c];
        if (v < n) s.add(vmap[v]); else { s.add(vmap[E[2 * (v - n)]]); s.add(vmap[E[2 * (v - n) + 1]]); }
      }
      const k = [...s].sort((a, b) => a - b);
      keys[t] = k.length === 3 ? (k[0] * VC + k[1]) * VC + k[2] : -1;
    }
    let last = null, lastIndex = null;
    return (hidden) => {
      const sig = hidden.join(",");
      if (sig === last) return lastIndex;
      const hide = new Set();
      for (const f of hidden) { const k = [tris[3 * f], tris[3 * f + 1], tris[3 * f + 2]].sort((a, b) => a - b); hide.add((k[0] * VC + k[1]) * VC + k[2]); }
      const keep = [];
      for (let t = 0; t < m; t++) if (!hide.has(keys[t])) keep.push(T[3 * t], T[3 * t + 1], T[3 * t + 2]);
      last = sig;
      lastIndex = new THREE.BufferAttribute(new Uint32Array(keep), 1);
      return lastIndex;
    };
  }

  // ---------- the panel: one tab per feature, each slider with its name, hint, value, range and the head's preset ----------
  const unitOf = (s) => { const m = /^1 (mm|degrees)\b/.exec(s.unit || ""); return m ? m[1] : /^1 spread/.test(s.unit || "") ? "spreads" : s.kind === "proportion" ? "mm" : ""; };
  function fmtVal(v, s, signed) {
    if (s.measure === "ball") return `${(BALL_MM + v).toFixed(2)} mm`;
    const u = unitOf(s), d = u === "degrees" ? 1 : 2, x = Math.abs(v) < 0.5 * Math.pow(10, -d) ? 0 : v;
    const t = (signed && x > 0 ? "+" : "") + x.toFixed(d).replace("-", "−");
    return u === "degrees" ? t + "°" : u ? t + " " + u : t;
  }
  function el(tag, cls, text) { const e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; }
  // o: { tabs, look, page, kit, onInput(k, v), onPreset(feature or null), onZero(feature or null), onProposed(values), onLid(state), lid }
  function panel(o) {
    const { kit: K } = o;
    const rows = [];
    const sections = {};
    const notes = [];
    let tab = "look";
    // The eye curve's handles and the right eye's differences from them (measure "<handle> right", set.rs RIGHT): with "Both eyes the
    // same" on, a handle moves both eyes and the differences stay at 0; with it off, each handle shows twice, "Left ..." moving the
    // handle and "Right ..." moving the right eye alone through its difference. A head whose differences are not all 0 loads with it off.
    const rightOf = {}, sharedOf = {};
    K.meta.forEach((s, k) => {
      if (s.kind !== "curve" || !/ \(right eye\)$/.test(s.name)) return;
      const j = K.meta.findIndex((t) => t.kind === "curve" && t.feature === s.feature && t.name === s.name.replace(/ \(right eye\)$/, ""));
      if (j >= 0) { rightOf[j] = k; sharedOf[k] = j; }
    });
    // MakeHuman's sliders come in a left and a right copy ("<name> (left)", "<name> (right)"). With "Both eyes the same" on, only the
    // left one shows, without its side, and it moves both
    const mirrorOf = {};
    K.meta.forEach((s, k) => {
      if (!/ \(left\)$/.test(s.name) || (K.parts.find((q) => q.key === s.feature) || {}).tab !== "eyes") return;
      const j = K.meta.findIndex((t) => t.feature === s.feature && t.name === s.name.replace(/ \(left\)$/, " (right)"));
      if (j >= 0) mirrorOf[k] = j;
    });
    let linked = true, cur = null, lastPreset;
    const lower = (n) => n.charAt(0).toLowerCase() + n.slice(1);
    const relabel = () => {
      for (const [j, k] of Object.entries(rightOf)) {
        if (rows[j]) rows[j].name.textContent = linked ? K.meta[j].name : `Left ${lower(K.meta[j].name)}`;
        if (rows[k]) rows[k].row.hidden = linked;
      }
      for (const [j, k] of Object.entries(mirrorOf)) {
        if (rows[j]) rows[j].name.textContent = linked ? K.meta[j].name.replace(/ \(left\)$/, "") : K.meta[j].name;
        if (rows[k]) rows[k].row.hidden = linked;
      }
      for (const b of document.querySelectorAll("[data-eyes-linked]")) b.setAttribute("aria-pressed", linked ? "true" : "false");
    };
    const syncRow = (k) => { const r = rows[k]; if (r && cur) { r.input.value = cur[k]; r.val.textContent = fmtVal(cur[k], r.s, true); } };
    const showRight = (k) => { const r = rows[k], j = sharedOf[k]; if (!r || !cur) return; const v = cur[j] + cur[k]; r.input.value = v; r.val.textContent = fmtVal(v, r.s, true); };
    const shown = (q) => K.meta.map((s, k) => [s, k]).filter(([s]) => s.feature === q.key && !s.fixed && !(q.hide || []).includes(s.name) && (!q.only || q.only.includes(s.name)));
    for (const p of K.parts) {
      if (p.tab && K.parts.some((q) => q.key === p.tab)) continue;
      const guests = K.parts.filter((q) => q.tab === p.key);
      const keys = [p.key, ...guests.map((q) => q.key)];
      const sec = el("div", "sl-feature");
      sec.dataset.feature = p.key;
      sec.hidden = true;
      const head = el("section", "group sl-tools");
      const gh = el("div", "group-head");
      const h2 = el("h2", "section-title", p.title);
      h2.append(el("span", null, `${[p, ...guests].reduce((n, q) => n + shown(q).filter(([, k]) => !(k in sharedOf) && !Object.values(mirrorOf).includes(k)).length, 0)} sliders`));
      gh.append(h2);
      const note = el("p", "sl-note");
      notes.push(note);
      const toolRow = (label, feature) => {
        const r = el("div", "sl-row");
        r.append(el("span", "caption", label));
        const seg = el("div", "seg sl-buttons");
        const a = el("button", null, "Back to the preset"), z = el("button", null, "Set to zero");
        a.type = z.type = "button";
        a.dataset.note = feature ? `Sets the ${p.title.toLowerCase()} sliders back to the values solved for this head.` : "Sets every slider of every feature back to the values solved for this head.";
        z.dataset.note = feature ? `Sets the ${p.title.toLowerCase()} sliders to the base head's values. The ${p.title.toLowerCase()} then has the base head's shape.` : "Sets every slider of every feature to the base head's values.";
        a.onclick = () => o.onPreset(feature);
        z.onclick = () => o.onZero(feature);
        seg.append(a, z);
        r.append(seg);
        return r;
      };
      head.append(gh, note, toolRow(p.title, keys), toolRow("Every feature", null));
      foldBoxes.push(foldBox());
      if (p.key === "eyes") {
        const lidRow = el("div", "sl-row");
        lidRow.append(el("span", "caption", "Upper lid"));
        const seg = el("div", "seg sl-buttons");
        seg.setAttribute("role", "group");
        seg.setAttribute("aria-label", "Upper lid");
        for (const [k, label] of [["open", "Open"], ["closed", "Closed"]]) {
          const b = el("button", null, label);
          b.type = "button";
          b.dataset.lid = k;
          b.dataset.note = k === "open" ? "The generated upper lid piece is open." : "The generated upper lid piece turns down over the eyeball, as in a blink.";
          b.setAttribute("aria-pressed", k === o.lid ? "true" : "false");
          b.onclick = () => { for (const x of seg.children) x.setAttribute("aria-pressed", x === b ? "true" : "false"); o.onLid(k); };
          seg.append(b);
        }
        lidRow.append(seg);
        const prop = el("button", "toggle sl-proposed");
        prop.type = "button";
        prop.append(el("span", "opt-label", "Proposed default eyes"));
        const words = Object.entries(PROPOSED_EYES).map(([n, v]) => (n === "Eyeball size" ? `eyeball's radius to ${(BALL_MM + v).toFixed(1)} mm` : `${n.toLowerCase()} to ${v} mm`)).join(" and the ");
        prop.dataset.note = `Sets the ${words}, the values proposed as the default for every head. The other eye sliders keep their values.`;
        prop.onclick = () => o.onProposed(PROPOSED_EYES);
        head.append(lidRow, prop);
        if (Object.keys(rightOf).length || Object.keys(mirrorOf).length) {
          const link = el("button", "toggle sl-proposed");
          link.type = "button";
          link.dataset.eyesLinked = "";
          link.append(el("span", "opt-label", "Both eyes the same"));
          link.dataset.note = "When on, each eye opening slider moves both eyes. When off, each one shows twice, once for the left eye and once for the right eye, so the two eyes can differ. Turning it on gives the right eye the left eye's values.";
          link.onclick = () => {
            linked = !linked;
            if (linked && cur) for (const k of Object.values(rightOf)) if (cur[k]) { cur[k] = 0; o.onInput(+k, 0); showRight(+k); }
            if (linked && cur) for (const [j, k] of Object.entries(mirrorOf)) if (cur[k] !== cur[j]) { cur[k] = cur[j]; o.onInput(k, cur[k]); syncRow(k); }
            relabel();
          };
          head.append(link);
        }
      }
      const hint = el("p", "hint");
      head.append(hint);
      head.addEventListener("pointerover", (e) => { const t = e.target.closest && e.target.closest("[data-note]"); if (t) hint.textContent = t.dataset.note; });
      head.addEventListener("pointerleave", () => { hint.textContent = ""; });
      sec.append(head);
      sec.append(foldBoxes[foldBoxes.length - 1].root);
      const items = shown(p);
      const known = new Set(GROUPS.map((g) => g[0]));
      const lists = [...GROUPS, [null, "Other"]].map(([g, title]) => [title, items.filter(([s]) => (g ? s.group === g : !known.has(s.group)))]);
      for (const q of guests) lists.push([q.title, shown(q)]);
      for (const [title, list] of lists) {
        if (!list.length) continue;
        const grp = el("section", "sl-group");
        grp.append(el("h3", "sl-group-title", title));
        for (const [s, k] of list) {
          const own = s.kind === "curve" || s.kind === "throat";
          const lo = own ? s.low : Math.min(0, s.low), hi = own ? s.high : Math.max(0, s.high);
          const row = el("div", "sl");
          const top = el("div", "sl-top");
          const name = el("label", "sl-name", s.name);
          name.htmlFor = "sl" + k;
          const val = el("output", "sl-val");
          top.append(name, val);
          const input = el("input");
          input.type = "range";
          input.id = "sl" + k;
          input.min = lo; input.max = hi; input.step = (hi - lo) / 400; input.value = 0;
          const ends = el("div", "sl-ends");
          const pre = el("span", "sl-preset");
          ends.append(el("span", null, fmtVal(lo, s)), pre, el("span", null, fmtVal(hi, s)));
          input.addEventListener("input", () => {
            val.textContent = fmtVal(+input.value, s, true);
            if (k in sharedOf && cur) {
              const j = sharedOf[k], d = +input.value - cur[j];
              cur[k] = d; o.onInput(k, d);
              return;
            }
            if (k in rightOf && cur && !linked) {
              const r = rightOf[k], keep = cur[k] + cur[r];
              cur[k] = +input.value; cur[r] = keep - cur[k];
              o.onInput(k, cur[k]); o.onInput(r, cur[r]);
              return;
            }
            if (cur) cur[k] = +input.value;
            o.onInput(k, +input.value);
            if (k in mirrorOf && linked) { const r = mirrorOf[k]; if (cur) cur[r] = +input.value; o.onInput(r, +input.value); syncRow(r); }
          });
          row.append(top);
          if (k in sharedOf) { name.textContent = `Right ${lower(K.meta[sharedOf[k]].name)}`; input.min = K.meta[sharedOf[k]].low; input.max = K.meta[sharedOf[k]].high; input.step = (input.max - input.min) / 400; }
          if (s.hint && !(k in sharedOf)) row.append(el("p", "sl-hint", s.hint));
          row.append(input, ends);
          grp.append(row);
          rows[k] = { input, val, pre, s, name, row };
        }
        sec.append(grp);
      }
      o.page.append(sec);
      sections[p.key] = sec;
      const t = el("button", null, p.title);
      t.type = "button";
      t.setAttribute("role", "tab");
      t.dataset.panelTab = p.key;
      t.setAttribute("aria-selected", "false");
      o.tabs.append(t);
    }
    const scroller = o.page.parentElement;
    function show(key) {
      tab = sections[key] ? key : "look";
      for (const b of o.tabs.querySelectorAll("[data-panel-tab]")) b.setAttribute("aria-selected", b.dataset.panelTab === tab ? "true" : "false");
      o.look.hidden = tab !== "look";
      o.page.hidden = tab === "look";
      for (const [k, s] of Object.entries(sections)) s.hidden = k !== tab;
      scroller.scrollTop = 0;
      try { localStorage.setItem("viewer2.panelTab", tab); } catch (e) { /* storage may be blocked */ }
    }
    for (const b of o.tabs.querySelectorAll("[data-panel-tab]")) b.addEventListener("click", () => show(b.dataset.panelTab));
    let start = "look";
    try { start = localStorage.getItem("viewer2.panelTab") || "look"; } catch (e) { /* storage may be blocked */ }
    show(start);
    relabel();
    return {
      show,
      get tab() { return tab; },
      // puts the values on the sliders, and the head's preset under each one
      sync(values, preset) {
        cur = Float64Array.from(values);
        const apart = Object.values(rightOf).some((k) => Math.abs(values[k]) > 1e-9) || Object.entries(mirrorOf).some(([j, k]) => Math.abs(values[j] - values[k]) > 1e-9);
        if (preset !== lastPreset) { linked = !apart; lastPreset = preset; } else if (apart) linked = false;
        rows.forEach((r, k) => {
          if (!r) return;
          r.input.value = values[k];
          r.val.textContent = fmtVal(values[k], r.s, true);
          r.pre.textContent = preset ? "Preset " + fmtVal(k in sharedOf ? preset[k] + preset[sharedOf[k]] : preset[k], r.s, true) : "No preset";
          if (k in sharedOf) showRight(k);
        });
        relabel();
      },
      note(text) { for (const n of notes) n.textContent = text; },
    };
  }

  return { kit, eyeKit, toViewer, refinedTopo, eyes, dispose, skinCutter, panel, FEATURES, PROPOSED_EYES, fold, get orbit() { return orbit; } };
})();
