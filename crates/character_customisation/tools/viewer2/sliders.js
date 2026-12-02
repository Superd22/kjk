// The head sliders of viewer 2. Every head is made from scratch: its sex's base plus MakeHuman's own slider movements and the sliders
// that head_sliders' base_build adds, at the values solved for that head (makehuman_test/mhonly/scratch.py). Nothing else is applied, no
// smoothing, no construction and no fixed base, so a head is exactly its base plus the sum of each value times its slider's movement.
// Everything is in metres, in the frame of viewer 2's own head. viewer_map.bin gives, for each of viewer 2's 5,852 vertices, the one of
// our 4,750 it is a copy of (prep_nose.py writes it).
//
// SET names the solved set in ~/.claude/tools/likeness-fit-data/mhonly/sets, served at /sets/. Its values.json names the set of bases it
// was solved on ("start"). Loading a newer set is changing SET and committing (../README.md, "The heads in viewer 2"). Going back is checking out an
// older commit of this file.
window.HeadSliders = (function () {
  const SET = "x9s";
  const SETS = "/sets/";
  // the shared slider files, which a set of bases overrides with its own copy in <bases>/sliders/ when base_build changed them
  const D = "/nose/data/";
  // keep these equal to EYES_MODULE_VER and the lash sizes in nose.js
  const EYES_MODULE_VER = "22";
  const EYE_CURVE_VER = "5";
  const MOD_ROOT = "/wasm/curve";
  const EYE_LASH_LENGTH = 1.2, EYE_LASH_THICKNESS = 0.25;
  // The tabs of the panel, one per slider file, in the order scratch.py reads the files. A file with "tab" shows inside that tab. The
  // nose's file also holds the old local sliders (kind "after") and a fixed base, which the from-scratch heads do not use, and "Jaw drop"
  // is left out of the solve.
  const FEATURES = [
    { key: "mh_brow", title: "Brow and forehead", file: "mh/sliders_mh_brow.json" },
    { key: "mh_cheeks", title: "Cheeks", file: "mh/sliders_mh_cheeks.json", tab: "mh_head" },
    { key: "mh_chin", title: "Jaw and chin", file: "mh/sliders_mh_chin.json", hide: ["Jaw drop"] },
    { key: "mh_neck", title: "Neck", file: "mh/sliders_mh_neck.json", tab: "mh_chin" },
    { key: "mh_asym", title: "Jaw asymmetry", file: "mh/sliders_mh_asym.json", tab: "mh_chin" },
    { key: "mh_eyes", title: "Eyes", file: "mh/sliders_mh_eyes.json", hide: ["Corner1 (down / up) (left)", "Corner1 (down / up) (right)", "Height1 (left)", "Height1 (right)", "Push1 (in / out) (left)", "Push1 (in / out) (right)", "Eye fold (down / up) (left)", "Eye fold (down / up) (right)", "Height3 (left)", "Height3 (right)", "Height2 (left)", "Height2 (right)", "Bags (left)", "Bags (right)", "Push2 (in / out) (left)", "Push2 (in / out) (right)", "Bags height (left)", "Bags height (right)", "Epicanthus (in / out) (left)", "Epicanthus (in / out) (right)", "Eye fold angle (down / up) (left)", "Eye fold angle (down / up) (right)", "Bags (in / out) (left)", "Bags (in / out) (right)", "Corner2 (down / up) (left)", "Corner2 (down / up) (right)", "Eye fold (concave / convex) (left)", "Eye fold (concave / convex) (right)"] },
    { key: "mh_head", title: "Skull and cheeks", file: "mh/sliders_mh_head.json" },
    { key: "mh_mouth", title: "Mouth", file: "mouth/sliders_mhnfi.json" },
    { key: "nose", title: "Nose", file: "nose/sliders_nb2.json", groups: ["makehuman", "base"] },
    { key: "eye_open", title: "Eye opening", file: "eyes/sliders_eye_opening.json", tab: "mh_eyes" },
    { key: "mh_ears", title: "Ears", file: "mh/sliders_mh_ears.json" },
  ];
  // Each head's eye texture is KOTOR's eye seen from the front round KOTOR's eye centre, at the scale of the head's eyeball radius before
  // link 8 (eye_texture.py). The eyeballs read their texture at that radius (eyes/oldballs_top23h.json: the old centre and radius in
  // metres), so the painted iris keeps KOTOR's size. Each head may also move its texture's iris sideways ("shift_in_mm", toward the nose
  // in mm, solved with makehuman_test/iris_read.mjs). The live paint paints its own iris, so it is left as it is.
  const oldBalls = fetch(D + "eyes/oldballs_top23h.json", { cache: "no-cache" }).then((r) => (r.ok ? r.json() : null)).catch(() => null);
  let OLD_BALLS = null, OLD_SHIFT = null;
  oldBalls.then((j) => { OLD_BALLS = j && j.heads; OLD_SHIFT = j && j.shift_in_mm; });
  // Each eyeball is an ellipsoid computed from the eye's opening every time the head's shape changes (head_eyes' ellipsoid.rs, through
  // EyeballFitter): its centre is the socket's (the eye's 8 eyeball-centre vertices) and its axes are the head's, and only its radii
  // are fitted, so it spans the opening from corner to corner just behind the lids while the eye never moves or turns with the opening. It has no slider and no per-point push. Its points
  // lie on ball.rs's grid, and BALL must match it: rings round the forward axis from the front pole, ringDeg apart, then the back rings
  // at the given angles, each with cols points.
  const BALL = { ringDeg: 0.75, front: 147, back: [120, 130, 140, 150, 160, 170, 180], cols: 240 };
  const ELLIPSOID_MODULE = { root: "/wasm/ell", ver: "2" };
  // the lash band and the closing lid (head_eyes' lash and lid_close, LashMaker)
  const LASH_MODULE = { root: "/wasm/lash", ver: "13" };
  const LASH_LOOK = [
    { name: "Fringe", hint: "How wide a part of the band's outline breaks up into separate strands, where the band is seen edge-on.", unit: "", low: 0, high: 0.5, zero: 0.12 },
    { name: "Strand density", hint: "How many strands the band shows per millimetre along the lid.", unit: "", low: 2, high: 10, zero: 5 },
  ];
  // the directions round the forward axis in which the fitter gives the cap's reach (ellipsoid.rs's SECTORS)
  const CAP_SECTORS = 24;
  const GROUPS = { makehuman: "MakeHuman", base: "Our own" };
  const fetchOk = async (u) => { const r = await fetch(u, { cache: "no-cache" }); if (!r.ok) throw new Error(`${u}: ${r.status}`); return r; };
  const getJSON = async (u) => (await fetchOk(u)).json();
  const typed = async (u, Type) => new Type(await (await fetchOk(u)).arrayBuffer());
  const loader = () => import("/wasm/load.js?v=22");
  // the merged vertex of each vertex and the first vertex of each merged vertex
  const CD = "/wasm/head_eye_curve/data/";

  // ---------- the kit: the bases, every slider's movement and each head's solved values ----------
  // A slider's movement at +1 or -1, on the 4,750 vertices in metres, as scratch.py's movement() reads it: a slider without keys moves
  // its own vertices by value times its moves, and a slider with keys mixes the file's fields with the weights of its key at that value.
  function movement(d, s, value) {
    const VC = d.vertex_count, out = new Float64Array(3 * VC);
    if (!s.keys || !s.keys.length) {
      s.vertices.forEach((v, i) => { for (let c = 0; c < 3; c++) out[3 * v + c] = value * s.moves[3 * i + c]; });
      return out;
    }
    const key = s.keys.find((k) => k.value === value);
    if (!key) return null;
    key.fields.forEach((f, j) => {
      const fd = d.fields[f], w = key.weights[j];
      fd.vertices.forEach((v, i) => { for (let c = 0; c < 3; c++) out[3 * v + c] += w * fd.moves[3 * i + c]; });
    });
    return out;
  }
  // the entries of a movement that are not 0
  function sparse(m) {
    const at = [];
    for (let i = 0; i < m.length; i++) if (m[i]) at.push(i);
    return { at: Uint32Array.from(at), by: Float64Array.from(at, (i) => m[i]) };
  }
  let kitP = null;
  function kit() {
    return kitP || (kitP = (async () => {
      const t0 = performance.now();
      const set = await getJSON(SETS + SET + "/values.json");
      const bases = set.start;
      // a set of bases may hold its own copy of a slider file; the others are the shared ones
      const sliderFile = async (f) => {
        const r = await fetch(SETS + bases + "/sliders/" + f, { cache: "no-cache" });
        if (r.ok) return r.json();
        if (r.status !== 404) throw new Error(`${SETS}${bases}/sliders/${f}: ${r.status}`);
        return getJSON(D + f);
      };
      const [tris, vmap, base64, startM, startF, group, first, files] = await Promise.all([
        typed(D + "triangles.bin", Uint32Array), typed("viewer_map.bin", Uint32Array), typed(SETS + bases + "/base.bin", Float64Array),
        typed(SETS + bases + "/start_m.bin", Float32Array), typed(SETS + bases + "/start_f.bin", Float32Array),
        typed(CD + "group.bin?v=" + EYE_CURVE_VER, Uint32Array), typed(CD + "first.bin?v=" + EYE_CURVE_VER, Uint32Array),
        Promise.all(FEATURES.map((f) => sliderFile(f.file))),
      ]);
      const [lashSliders, lashFit] = await Promise.all([
        loader().then((L) => L.loadCrate("head_eyes", LASH_MODULE.root, LASH_MODULE.ver)).then((m) => JSON.parse(m.lash_sliders_json())),
        getJSON("/lids/data/lash_fit.json"),
      ]);
      const VC = startM.length / 3, base = Float32Array.from(base64), starts = { m: startM, f: startF };
      if (startF.length !== startM.length || base.length !== startM.length) throw new Error(`the bases of ${bases} do not have the same number of vertices`);
      // the sliders scratch.py solves with: every slider of kind "shape" that is not fixed, of the nose only MakeHuman's and our own
      // A slider whose two sides are not mirror images moves by its -1 movement below 0. One whose two sides agree within 2% moves by its
      // +1 movement on both sides, as the solve treats it.
      const meta = [], moves = [], parts = [];
      FEATURES.forEach((f, i) => {
        const d = files[i];
        if (d.vertex_count !== VC) throw new Error(`${f.file} is for ${d.vertex_count} vertices, the bases have ${VC}`);
        const part = { ...f, first: meta.length };
        for (const s of d.sliders) {
          if (f.groups && !f.groups.includes(s.group)) continue;
          if (s.fixed || s.kind !== "shape" || (f.hide || []).includes(s.name)) continue;
          const up = movement(d, s, 1);
          let dn = movement(d, s, -1);
          if (!up) throw new Error(`${f.file}: the slider ${s.name} has no movement at +1`);
          if (dn) {
            let far = 0, size = 1e-12;
            for (let k = 0; k < up.length; k++) { far = Math.max(far, Math.abs(up[k] + dn[k])); size = Math.max(size, Math.abs(up[k])); }
            if (far <= 0.02 * size) dn = null;
          }
          meta.push({ feature: f.key, name: s.name, hint: s.hint, group: s.group, unit: s.unit, kind: s.kind, low: s.low, high: s.high, zero: 0 });
          moves.push({ up: sparse(up), dn: dn && sparse(dn) });
        }
        part.count = meta.length - part.first;
        parts.push(part);
      });
      // The lash (head_eyes' lash) is a group of the Eyes tab. Its sliders move no vertex: they shape the band the page builds on the lid's
      // edge (viewer2.js), and a head's preset holds the values fitted against KOTOR's lid (reading 152, lids/data/lash_fit.json).
      // The last two (LASH_LOOK) change only how the band is drawn: its strands and the fringe at its free edge.
      const lashPart = { key: "lash", title: "Lash", tab: "mh_eyes", first: meta.length, shape: lashSliders.length, count: lashSliders.length + LASH_LOOK.length };
      const still = { up: sparse(new Float64Array(0)), dn: null };
      for (const l of lashSliders) {
        const unit = /^(Tilt|Curl|Wing lift)$/.test(l.name) ? "1 degrees" : /^(Ends|Inner taper|Outer taper|Inner start)$/.test(l.name) ? "" : "1 mm";
        meta.push({ feature: "lash", name: l.name, hint: l.words, group: "base", unit, kind: "shape", low: l.min, high: l.max, zero: l.value });
        moves.push(still);
      }
      for (const l of LASH_LOOK) {
        meta.push({ feature: "lash", name: l.name, hint: l.hint, group: "base", unit: l.unit, kind: "shape", low: l.low, high: l.high, zero: l.zero });
        moves.push(still);
      }
      parts.push(lashPart);
      const at = Object.fromEntries(meta.map((m, k) => [m.feature + ":" + m.name, k]));
      for (const [h, vals] of Object.entries(set.values)) for (const key of Object.keys(vals)) if (!(key in at)) throw new Error(`${SET}/values.json gives ${h} a value of ${key}, which no slider file has`);
      const solved = (name) => {
        const vals = set.values[name];
        if (!vals) return null;
        const out = new Float64Array(meta.length);
        for (const [key, v] of Object.entries(vals)) out[at[key]] = v;
        const lash = lashFit[name];
        for (let k = 0; k < lashPart.count; k++) out[lashPart.first + k] = k < lashPart.shape && lash && Number.isFinite(lash[k]) ? lash[k] : meta[lashPart.first + k].zero;
        return out;
      };
      // The solve does not fit the ears, so each ear's outer flap (ears/kit.json lists its vertices) keeps MakeHuman's ear from the sex's
      // base, as the Ears tab's sliders shape it, and follows the skin round it: the other sliders' move of the flap is filled in from
      // their moves round it, round after round of averaging, and their own movements of the flap are left out.
      const earList = await getJSON(SETS + "ears/kit.json");
      const ear = new Set(earList.ears.map((v) => group[v]));
      const earNb = new Map([...ear].map((g) => [g, new Set()]));
      for (let k = 0; k < tris.length; k += 3) for (let a = 0; a < 3; a++) {
        const u = group[tris[k + a]], v = group[tris[k + (a + 1) % 3]];
        if (u === v) continue;
        if (earNb.has(u)) earNb.get(u).add(v);
        if (earNb.has(v)) earNb.get(v).add(u);
      }
      const earMembers = new Map();
      for (let i = 0; i < group.length; i++) if (ear.has(group[i])) { if (!earMembers.has(group[i])) earMembers.set(group[i], []); earMembers.get(group[i]).push(i); }
      const earFill = (out, start) => {
        const P = new Map();
        const pos = (g) => { if (!P.has(g)) { const i = 3 * first[g]; P.set(g, [0, 1, 2].map((c) => out[i + c] - start[i + c])); } return P.get(g); };
        for (let r = 0; r < 400; r++) for (const g of ear) {
          const m = [0, 0, 0], ns = earNb.get(g);
          for (const n of ns) { const q = pos(n); m[0] += q[0]; m[1] += q[1]; m[2] += q[2]; }
          P.set(g, m.map((x) => x / ns.size));
        }
        for (const g of ear) { const q = P.get(g); for (const i of earMembers.get(g)) for (let c = 0; c < 3; c++) out[3 * i + c] = start[3 * i + c] + q[c]; }
      };
      // Depth, the two Positions, Rotation and Size move the ear as a piece over the skin. MakeHuman's targets for them also drag the
      // skull's and the face's skin round the ear, which is dropped. The ear is where MakeHuman's "Position (down / up)" target moves the
      // skin at its full length: the flap and the bowl. They keep MakeHuman's movement there. The skin round the ear takes the move of its
      // nearest root vertex (an ear vertex next to the skin), fading to none at EAR_FADE times the root's farthest move, at least
      // EAR_FADE_LEAST metres: skin narrower than the move would fold over itself in front of a moving ear. That skin keeps its height over
      // the skull's surface, a quadratic fitted to rings 2 to 6 of skin round the ear on the two sexes' mean, so it slides along the skull.
      // Under the Positions, Rotation and Size each vertex of the ear also keeps its height over that surface, so that the ear slides along
      // the skull instead of lifting off it where the skull curves away. Depth moves the ear out of the skull on purpose. head_readings' viewer2.rs, `ear_piece`, does the same.
      const EAR_PIECE = ["Depth (", "Position (", "Rotation (", "Size ("], EAR_FADE = 2, EAR_FADE_LEAST = 0.015, EAR_SKULL_RINGS = [2, 6];
      const mean = Float64Array.from(startM, (x, i) => (x + startF[i]) / 2);
      const piece = new Set();
      meta.forEach((m, k) => {
        if (m.feature !== "mh_ears" || !m.name.startsWith("Position (down / up)")) return;
        const at = new Map(), u = moves[k].up;
        for (let j = 0; j < u.at.length; j++) { const v = Math.floor(u.at[j] / 3); at.set(v, (at.get(v) || 0) + u.by[j] * u.by[j]); }
        const most = Math.max(...at.values());
        for (const [v, d] of at) if (d >= 0.98 * most) piece.add(group[v]);
      });
      const ring = new Map([...piece].map((g) => [g, 0]));
      for (let r = 1; r <= EAR_SKULL_RINGS[1]; r++) {
        const grown = [];
        for (let k = 0; k < tris.length; k += 3) {
          const t = [0, 1, 2].map((a) => group[tris[k + a]]);
          if (t.some((g) => ring.has(g) && ring.get(g) < r)) for (const g of t) if (!ring.has(g)) grown.push(g);
        }
        for (const g of grown) ring.set(g, r);
      }
      const rootGroups = new Set();
      for (let k = 0; k < tris.length; k += 3) {
        const t = [0, 1, 2].map((a) => group[tris[k + a]]);
        if (t.some((u) => ring.get(u) === 1)) for (const u of t) if (ring.get(u) === 0) rootGroups.add(u);
      }
      const pos = (v) => [mean[3 * v], mean[3 * v + 1], mean[3 * v + 2]];
      const side = (v) => (mean[3 * v] > 0 ? 1 : 0);
      const far = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
      const skull = [[], []], root = [[], []], seen = new Set();
      for (let v = 0; v < group.length; v++) {
        const g = group[v];
        if (seen.has(g)) continue;
        seen.add(g);
        const r = ring.get(g);
        if (r >= EAR_SKULL_RINGS[0] && r <= EAR_SKULL_RINGS[1]) skull[side(v)].push(pos(v));
        else if (r === 0 && rootGroups.has(g)) root[side(v)].push(v);
      }
      // the skull's x at (y, z): a quadratic about the points' middle, fitted by least squares
      const skullFit = (pts) => {
        const mid = [1, 2].map((k) => pts.reduce((s, p) => s + p[k], 0) / Math.max(1, pts.length));
        const terms = (y, z) => { y -= mid[0]; z -= mid[1]; return [1, y, z, y * y, y * z, z * z]; };
        const a = Array.from({ length: 6 }, () => new Array(7).fill(0));
        for (const p of pts) { const t = terms(p[1], p[2]); for (let r = 0; r < 6; r++) { for (let c = 0; c < 6; c++) a[r][c] += t[r] * t[c]; a[r][6] += t[r] * p[0]; } }
        for (let c = 0; c < 6; c++) {
          let pivot = c;
          for (let r = c + 1; r < 6; r++) if (Math.abs(a[r][c]) > Math.abs(a[pivot][c])) pivot = r;
          [a[c], a[pivot]] = [a[pivot], a[c]];
          for (let r = 0; r < 6; r++) if (r !== c && a[c][c] !== 0) { const f = a[r][c] / a[c][c]; for (let k = c; k < 7; k++) a[r][k] -= f * a[c][k]; }
        }
        const q = a.map((row, r) => (row[r] === 0 ? 0 : row[6] / row[r]));
        return (y, z) => terms(y, z).reduce((s, x, i) => s + x * q[i], 0);
      };
      const fits = [skullFit(skull[0]), skullFit(skull[1])];
      // each vertex off the ear: its nearest root vertex on its side and how far it is
      const nearest = Array.from({ length: group.length }, (_, v) => {
        if (piece.has(group[v])) return null;
        let best = null;
        for (const r of root[side(v)]) { const d = far(pos(v), pos(r)); if (!best || d < best[1]) best = [r, d]; }
        return best;
      });
      meta.forEach((m, k) => {
        if (m.feature !== "mh_ears" || !EAR_PIECE.some((p) => m.name.startsWith(p))) return;
        if (!moves[k].dn) moves[k].dn = { at: moves[k].up.at, by: moves[k].up.by.map((b) => -b) };
        const depth = m.name.startsWith("Depth");
        for (const key of ["up", "dn"]) {
          const mv = moves[k][key], own = new Map();
          for (let j = 0; j < mv.at.length; j++) { const v = Math.floor(mv.at[j] / 3); if (!own.has(v)) own.set(v, [0, 0, 0]); own.get(v)[mv.at[j] % 3] += mv.by[j]; }
          const of = (v) => own.get(v) || [0, 0, 0];
          const moved = new Map();
          for (let s = 0; s < 2; s++) {
            const ear = [];
            for (let v = 0; v < group.length; v++) if (side(v) === s && piece.has(group[v])) ear.push(v);
            if (!ear.some((v) => of(v).some((x) => x !== 0))) continue;
            const reach = Math.max(EAR_FADE_LEAST, EAR_FADE * Math.max(...root[s].map((r) => Math.hypot(...of(r)))));
            const slide = (p, d) => fits[s](p[1] + d[1], p[2] + d[2]) - fits[s](p[1], p[2]) - d[0];
            for (const v of ear) { const d = of(v); moved.set(v, [d[0] + (depth ? 0 : slide(pos(v), d)), d[1], d[2]]); }
            for (let v = 0; v < group.length; v++) {
              if (side(v) !== s || !nearest[v] || nearest[v][1] >= reach) continue;
              const t = nearest[v][1] / reach, w = 1 - t * t * (3 - 2 * t), d = of(nearest[v][0]).map((x) => w * x);
              moved.set(v, [d[0] + slide(pos(v), d), d[1], d[2]]);
            }
          }
          const at = [], by = [];
          for (const v of [...moved.keys()].sort((a, b) => a - b)) for (let c = 0; c < 3; c++) if (moved.get(v)[c] !== 0) { at.push(3 * v + c); by.push(moved.get(v)[c]); }
          moves[k][key] = { at: Uint32Array.from(at), by: Float64Array.from(by) };
        }
      });
      const sexOf = (name) => {
        const s = starts[set.sex[name]];
        if (!s) throw new Error(`${SET}/values.json gives ${name} no sex`);
        return s;
      };
      // the head before its ears are filled in: its base plus each value times its slider's movement
      const raw = (name, values) => {
        const out = Float64Array.from(sexOf(name));
        values.forEach((v, k) => {
          if (!v) return;
          const m = v < 0 && moves[k].dn ? moves[k].dn : moves[k].up, a = v < 0 && moves[k].dn ? -v : v;
          for (let j = 0; j < m.at.length; j++) out[m.at[j]] += a * m.by[j];
        });
        return out;
      };
      // the sex's base with only the Ears tab's sliders moved, which the flaps are filled in from
      const earPart = parts.find((p) => p.key === "mh_ears");
      const earBase = (name, values) => raw(name, values.map((v, k) => (k >= earPart.first && k < earPart.first + earPart.count ? v : 0)));
      let lastValues = null, lastName = null;
      const build = (name, values) => {
        lastValues = values; lastName = name;
        const out = Float32Array.from(raw(name, values));
        earFill(out, earBase(name, values));
        return out;
      };
      // The head built here at its solved values must be the head the solve wrote (<set>/<head>.bin). A shared slider file changed since
      // the solve, or a values file that does not match its bases, makes them differ, and the page stops instead of showing another head.
      const checked = {};
      const check = (name) => checked[name] || (checked[name] = (async () => {
        const want = await typed(SETS + SET + "/" + name + ".bin", Float32Array);
        const got = raw(name, solved(name));
        if (want.length !== got.length) throw new Error(`${SET}/${name}.bin holds ${want.length / 3} vertices, the bases ${got.length / 3}`);
        let far = 0;
        for (let i = 0; i < got.length; i++) far = Math.max(far, Math.abs(got[i] - want[i]));
        if (far > 1e-5) throw new Error(`${name} built from the sliders lies up to ${(far * 1000).toFixed(3)} mm from the head the solve wrote (${SET}/${name}.bin). A slider file changed since the set was solved.`);
      })());
      return { set: SET, bases, meta, parts, lash: lashPart, solved, build, check, names: Object.keys(set.values), current: () => ({ name: lastName, values: lastValues }), has: (name) => name in set.values, base, tris, VC, vmap, loadMs: performance.now() - t0 };
    })());
  }

  function toViewer(world, vmap, out) {
    out = out || new Float32Array(3 * vmap.length);
    for (let i = 0; i < vmap.length; i++) { const v = 3 * vmap[i]; out[3 * i] = world[v]; out[3 * i + 1] = world[v + 1]; out[3 * i + 2] = world[v + 2]; }
    return out;
  }

  // ---------- the eyeballs and the generated upper lid piece, made by head_eyes as on the slider page ----------
  // The heads have no eye curve, so each lid piece is built on the head's own opening, the ring of edge vertices round each eye.
  let eyeP = null;
  function eyeKit(uv4750) {
    return eyeP || (eyeP = (async () => {
      const k = await kit();
      const L = await loader();
      const [m, em, edges, hidden, group] = await Promise.all([
        L.loadCrate("head_eyes", MOD_ROOT, EYES_MODULE_VER + "c" + EYE_CURVE_VER), L.loadCrate("head_eyes", ELLIPSOID_MODULE.root, ELLIPSOID_MODULE.ver), getJSON("/lids/data/lid_edges.json"),
        typed(CD + "hidden.bin?v=" + EYE_CURVE_VER, Uint8Array), typed(CD + "group.bin?v=" + EYE_CURVE_VER, Uint32Array),
      ]);
      const maker = new m.LidMaker(k.tris, k.base.subarray(0, 3 * edges.vertices));
      const fitter = new em.EyeballFitter(k.tris, Uint8Array.from(group, (g) => hidden[g]));
      for (const key of ["L", "R"]) {
        const e = edges.eyes[key];
        maker.add_eye(new Uint32Array(e.edge), new Uint8Array(e.lid.map((l) => (l === "upper" ? 1 : 0))), e.inner_corner, e.outer_corner, new Uint32Array(e.eyeball_centre_vertices), e.temple_is_plus_x);
        fitter.add_eye(new Uint32Array(e.edge), new Uint32Array(e.eyeball_centre_vertices));
      }
      return { maker, fitter, edges, uv: uv4750, tris: k.tris, VC: k.VC, kit: k };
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
  // Both eyes' ellipsoids on a head (positions of our 4,750 vertices in metres), from the fitter: per eye its centre, its across, up and
  // forward axes, its three radii, in metres, and its cap's reach in each sector. An eye whose opening shows no hole falls back to the plain sphere round its 8
  // eyeball-centre vertices.
  function ellipsoids(fitter, edges, world) {
    const f = fitter.fit(world);
    return ["L", "R"].map((key, e) => {
      const o = (15 + CAP_SECTORS) * e;
      if (Number.isNaN(f[o])) {
        const r = eyeRadiusOf(edges, world, key);
        return { c: eyeCentreOf(edges, world, key), axes: [[1, 0, 0], [0, 1, 0], [0, 0, 1]], radii: [r, r, r], cap: new Array(CAP_SECTORS).fill(1) };
      }
      return { c: [f[o], f[o + 1], f[o + 2]], axes: [0, 1, 2].map((a) => [f[o + 3 + 3 * a], f[o + 4 + 3 * a], f[o + 5 + 3 * a]]), radii: [f[o + 12], f[o + 13], f[o + 14]], cap: Array.from(f.subarray(o + 15, o + 15 + CAP_SECTORS)) };
    });
  }
  // The two eyeballs as one mesh, on ball.rs's grid: each grid direction (x across, y up, z forward) stretched by its eye's three radii.
  // Only the front cap is drawn as the ellipsoid: in each direction round the forward axis, out to the cap's reach there of the way to
  // its outline seen from the front, read straight between the middles of the sectors. Directions past the cap's rim lie on a cone from
  // the rim back to the back pole (ellipsoid.rs's `capped` and `reach`).
  // The paint does not follow the ellipsoid. Each point reads the eye's texture by its place seen from the front round the eye's 8
  // eyeball-centre vertices, as the paint lays the eye out: a point at (x, y) from their mean, at the radius r those vertices give, reads
  // (x / r / 4 + 0.25 + half, y / r / 2 + 0.5), or, for a head's baked eye texture, its place at the old radius and shift
  // (eyes/oldballs_top23h.json). Points beyond the texture's outline take its rim. userData.front keeps each point's place on the
  // texture before that limit, so the eye bones' turn can slide the paint (viewer2.js).
  function eyeballMesh(edges, world, map, clay, head, ells) {
    const old = OLD_BALLS && head && OLD_BALLS[head];
    const cs = ["L", "R"].map((key) => eyeCentreOf(edges, world, key)), shift = old && OLD_SHIFT && OLD_SHIFT[head] ? OLD_SHIFT[head] / 1000 : 0;
    const rings = BALL.front + BALL.back.length, C = BALL.cols, per = rings * C, ringDeg = (i) => (i < BALL.front ? i * BALL.ringDeg : BALL.back[i - BALL.front]);
    const P = new Float32Array(3 * 2 * per), N = new Float32Array(3 * 2 * per), UV = new Float32Array(2 * 2 * per), F = new Float32Array(2 * 2 * per), idx = [];
    ["L", "R"].forEach((key, e) => {
      const { c, axes, radii, cap } = ells[e], r = eyeRadiusOf(edges, world, key), o = old && old[key];
      const reachAt = (a) => {
        const x = (((a / (2 * Math.PI)) % 1) + 1) % 1 * CAP_SECTORS - 0.5, k = Math.floor(x), f = x - k, i = ((k % CAP_SECTORS) + CAP_SECTORS) % CAP_SECTORS;
        return cap[i] * (1 - f) + cap[(i + 1) % CAP_SECTORS] * f;
      };
      const inward = cs[e][0] > cs[1 - e][0] ? -1 : 1;
      for (let j = 0; j < per; j++) {
        const ring = Math.floor(j / C), a = ringDeg(ring) * Math.PI / 180, b = (j % C) * 2 * Math.PI / C;
        let u = [Math.sin(a) * Math.cos(b), Math.sin(a) * Math.sin(b), Math.cos(a)];
        const q = Math.hypot(u[0], u[1]), cx = q > 1e-12 ? u[0] / q : 1, cy = q > 1e-12 ? u[1] / q : 0, reach = reachAt(Math.atan2(cy, cx)), rim = Math.asin(reach);
        if (a > rim) {
          const s = (a - rim) / (Math.PI - rim);
          u = [reach * (1 - s) * cx, reach * (1 - s) * cy, Math.cos(rim) * (1 - s) - s];
        }
        const i = e * per + j, g = [u[0] / radii[0], u[1] / radii[1], u[2] / radii[2]];
        let gl = 0;
        for (let k = 0; k < 3; k++) {
          P[3 * i + k] = c[k] + radii[0] * u[0] * axes[0][k] + radii[1] * u[1] * axes[1][k] + radii[2] * u[2] * axes[2][k];
          N[3 * i + k] = g[0] * axes[0][k] + g[1] * axes[1][k] + g[2] * axes[2][k];
          gl += N[3 * i + k] ** 2;
        }
        gl = Math.sqrt(gl) || 1;
        for (let k = 0; k < 3; k++) N[3 * i + k] /= gl;
        const dx = P[3 * i] - cs[e][0], dy = P[3 * i + 1] - cs[e][1];
        const t = o ? [(dx - inward * shift) / o[3], dy / o[3]] : [dx / r, dy / r];
        F[2 * i] = t[0]; F[2 * i + 1] = t[1];
      }
      for (let ra = 0; ra < rings - 1; ra++) for (let b = 0; b < C; b++) {
        const i0 = e * per + ra * C + b, i1 = e * per + ra * C + ((b + 1) % C);
        idx.push(i0, i0 + C, i1 + C, i0, i1 + C, i1);
      }
    });
    eyeballUV(F, UV, [[0, 0], [0, 0]]);
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(P, 3));
    g.setAttribute("uv", new THREE.BufferAttribute(UV, 2));
    g.setAttribute("normal", new THREE.BufferAttribute(N, 3));
    g.setIndex(idx);
    g.userData.front = F;
    g.userData.ellipsoids = ells;
    const mat = clay ? new THREE.MeshStandardMaterial({ color: new THREE.Color(0.72, 0.64, 0.58), roughness: 0.75, metalness: 0 })
      : new THREE.MeshStandardMaterial({ color: 0xffffff, map: map || drawnEyeMap(), roughness: 0.4, metalness: 0 });
    const mesh = new THREE.Mesh(g, mat);
    mesh.frustumCulled = false;
    return mesh;
  }
  // The eyeballs' texture coordinates from each point's place on the texture (`front`), with each eye's paint slid by `slide` (in the
  // texture's units, left eye then right eye). A place beyond the texture's outline takes its rim.
  function eyeballUV(front, uv, slide) {
    const half = front.length / 4;
    for (let i = 0; i < front.length / 2; i++) {
      const e = i < half ? 0 : 1;
      let x = front[2 * i] - slide[e][0], y = front[2 * i + 1] - slide[e][1];
      const q = Math.hypot(x, y);
      if (q > 0.999) { x *= 0.999 / q; y *= 0.999 / q; }
      uv[2 * i] = x / 4 + 0.25 + 0.5 * e; uv[2 * i + 1] = y / 2 + 0.5;
    }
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
    // the piece turns about the blink axis through the eyeball's centre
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
    kit.maker.build(world, 0, EYE_LASH_LENGTH, EYE_LASH_THICKNESS, 35, false, 0);
    const hidden = [...kit.maker.hidden_faces(0), ...kit.maker.hidden_faces(1)];
    const root = new THREE.Group();
    root.matrixAutoUpdate = false;
    const ells = ellipsoids(kit.fitter, kit.edges, world);
    root.add(eyeballMesh(kit.edges, world, o.eyeMap, o.clay, o.head, ells));
    for (const e of [0, 1]) root.add(pieceGroup(kit, e, o.clay ? null : o.map, o.closed));
    // each eyeball as a sphere for the rig's keep-out of the skin: its centre and its smallest radius
    const balls = ells.map((l) => ({ c: l.c, r: Math.min(...l.radii) }));
    return { root, hidden, balls, ells };
  }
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
  const unitOf = (s) => { const m = /^1 (mm|degrees)\b/.exec(s.unit || ""); return m ? m[1] : ""; };
  function fmtVal(v, s, signed) {
    const u = unitOf(s), d = u === "degrees" ? 1 : 2, x = Math.abs(v) < 0.5 * Math.pow(10, -d) ? 0 : v;
    const t = (signed && x > 0 ? "+" : "") + x.toFixed(d).replace("-", "−");
    return u === "degrees" ? t + "°" : u ? t + " " + u : t;
  }
  function el(tag, cls, text) { const e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; }
  // o: { tabs, look, page, kit, onInput(k, v), onPreset(features or null), onZero(features or null), onLid(state), lid }
  function panel(o) {
    const { kit: K } = o;
    const rows = [];
    const sections = {};
    const notes = [];
    let tab = "look";
    // The eye sliders (MakeHuman's and the opening's) come in a left and a right copy ("<name> (left)", "<name> (right)").
    // With "Both eyes the same" on, only the left one shows, without its side, and it moves both. A head whose two sides differ loads
    // with it off.
    const mirrorOf = {};
    K.meta.forEach((s, k) => {
      if (!["mh_eyes", "eyeball", "eye_open"].includes(s.feature) || !/ \(left\)$/.test(s.name)) return;
      const j = K.meta.findIndex((t) => t.feature === s.feature && t.name === s.name.replace(/ \(left\)$/, " (right)"));
      if (j >= 0) mirrorOf[k] = j;
    });
    let linked = true, cur = null, lastPreset;
    const relabel = () => {
      for (const [j, k] of Object.entries(mirrorOf)) {
        if (rows[j]) rows[j].name.textContent = linked ? K.meta[j].name.replace(/ \(left\)$/, "") : K.meta[j].name;
        if (rows[k]) rows[k].row.hidden = linked;
      }
      for (const b of document.querySelectorAll("[data-eyes-linked]")) b.setAttribute("aria-pressed", linked ? "true" : "false");
    };
    const syncRow = (k) => { const r = rows[k]; if (r && cur) { r.input.value = cur[k]; r.val.textContent = fmtVal(cur[k], r.s, true); } };
    const shown = (q) => K.meta.map((s, k) => [s, k]).filter(([s]) => s.feature === q.key);
    const mirrored = new Set(Object.values(mirrorOf).map(Number));
    for (const p of K.parts) {
      if (p.tab) continue;
      const guests = K.parts.filter((q) => q.tab === p.key);
      const keys = [p.key, ...guests.map((q) => q.key)];
      const sec = el("div", "sl-feature");
      sec.dataset.feature = p.key;
      sec.hidden = true;
      const head = el("section", "group sl-tools");
      const gh = el("div", "group-head");
      const h2 = el("h2", "section-title", p.title);
      h2.append(el("span", null, `${[p, ...guests].reduce((n, q) => n + shown(q).filter(([, k]) => !mirrored.has(k)).length, 0)} sliders`));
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
        z.dataset.note = feature ? `Sets the ${p.title.toLowerCase()} sliders to 0. The ${p.title.toLowerCase()} then has the shape of the base for the head's sex.` : "Sets every slider of every feature to 0. The head is then the base for its sex.";
        a.onclick = () => o.onPreset(feature);
        z.onclick = () => o.onZero(feature);
        seg.append(a, z);
        r.append(seg);
        return r;
      };
      head.append(gh, note, toolRow(p.title, keys), toolRow("Every feature", null));
      if (p.key === "mh_eyes") {
        const lidRow = el("div", "sl-row");
        lidRow.append(el("span", "caption", "Upper lid"));
        const seg = el("div", "seg sl-buttons");
        seg.setAttribute("role", "group");
        seg.setAttribute("aria-label", "Upper lid");
        for (const [k, label] of [["open", "Open"], ["closed", "Closed"]]) {
          const b = el("button", null, label);
          b.type = "button";
          b.dataset.lid = k;
          b.dataset.note = k === "open" ? "The upper lid is open." : "The upper lid's own skin closes over the eyeball by the lid bone's turn, as in a blink, and the lash closes with it.";
          b.setAttribute("aria-pressed", k === o.lid ? "true" : "false");
          b.onclick = () => { for (const x of seg.children) x.setAttribute("aria-pressed", x === b ? "true" : "false"); o.onLid(k); };
          seg.append(b);
        }
        lidRow.append(seg);
        head.append(lidRow);
        const link = el("button", "toggle sl-proposed");
        link.type = "button";
        link.dataset.eyesLinked = "";
        link.append(el("span", "opt-label", "Both eyes the same"));
        link.dataset.note = "When on, each eye slider moves both eyes. When off, each one shows twice, once for the left eye and once for the right eye, so the two eyes can differ. Turning it on gives the right eye the left eye's values.";
        link.onclick = () => {
          linked = !linked;
          if (linked && cur) for (const [j, k] of Object.entries(mirrorOf)) if (cur[k] !== cur[j]) { cur[k] = cur[j]; o.onInput(k, cur[k]); syncRow(k); }
          relabel();
        };
        head.append(link);
      }
      const hint = el("p", "hint");
      head.append(hint);
      head.addEventListener("pointerover", (e) => { const t = e.target.closest && e.target.closest("[data-note]"); if (t) hint.textContent = t.dataset.note; });
      head.addEventListener("pointerleave", () => { hint.textContent = ""; });
      sec.append(head);
      // the tab's own sliders under "MakeHuman" or "Our own" (the sliders base_build adds), then each guest file under its title
      const lists = [];
      for (const item of shown(p)) {
        const title = GROUPS[item[0].group] || GROUPS.makehuman;
        let list = lists.find((l) => l[0] === title);
        if (!list) lists.push((list = [title, []]));
        list[1].push(item);
      }
      for (const q of guests) lists.push([q.title, shown(q)]);
      for (const [title, list] of lists) {
        if (!list.length) continue;
        const grp = el("section", "sl-group");
        grp.append(el("h3", "sl-group-title", title));
        for (const [s, k] of list) {
          const lo = Math.min(0, s.low), hi = Math.max(0, s.high);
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
            if (cur) cur[k] = +input.value;
            o.onInput(k, +input.value);
            if (k in mirrorOf && linked) { const r = mirrorOf[k]; if (cur) cur[r] = +input.value; o.onInput(r, +input.value); syncRow(r); }
          });
          row.append(top);
          if (s.hint) row.append(el("p", "sl-hint", s.hint));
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
        const apart = Object.entries(mirrorOf).some(([j, k]) => Math.abs(values[j] - values[k]) > 1e-9);
        if (preset !== lastPreset) { linked = !apart; lastPreset = preset; } else if (apart) linked = false;
        rows.forEach((r, k) => {
          if (!r) return;
          r.input.value = values[k];
          r.val.textContent = fmtVal(values[k], r.s, true);
          r.pre.textContent = preset ? "Preset " + fmtVal(preset[k], r.s, true) : "No preset";
        });
        relabel();
      },
      note(text) { for (const n of notes) n.textContent = text; },
    };
  }

  return { kit, eyeKit, toViewer, eyes, ellipsoids, eyeballUV, dispose, skinCutter, panel, set: SET };
})();
