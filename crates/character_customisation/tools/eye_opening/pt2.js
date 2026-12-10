// Power test of the existing eye sliders against KOTOR's visible eye (paint mask, lids on), in the head frame: both heads are drawn by
// an orthographic camera centred on our eyeball's centre, so place in the face counts. Cost = area where exactly one of the two shows
// eye (mm2), both eyes. Coarse search over the named sliders.
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const W = 440, HALF = 0.022, MM2 = (2 * HALF * 1000 / W) ** 2;
const r = window.__pt || (window.__pt = (() => { const r = new THREE.WebGLRenderer({ antialias: false, preserveDrawingBuffer: true }); r.setPixelRatio(1); r.setSize(W, W); r.setClearColor(0, 1); return r; })());
const gl = r.getContext(), buf = new Uint8Array(W * W * 4);
const BLACK = new THREE.MeshBasicMaterial({ color: 0, side: THREE.DoubleSide }), WHITE = new THREE.MeshBasicMaterial({ color: 0xffffff, side: THREE.DoubleSide });
const texOf = (m) => m.material && (m.material.map || (m.material.userData && m.material.userData.map));
function island(tex, tris, uv) {
  const img = tex.image, S = 4 * img.width, T = 4 * img.height, c = document.createElement("canvas"); c.width = S; c.height = T;
  const g = c.getContext("2d"); g.fillStyle = "#000"; g.fillRect(0, 0, S, T); g.fillStyle = g.strokeStyle = "#fff"; g.lineWidth = 2;
  for (const t of tris) { g.beginPath(); for (let k = 0; k < 3; k++) { const i = 3 * t + k; g[k ? "lineTo" : "moveTo"](uv[2 * i] * S, (1 - uv[2 * i + 1]) * T); } g.closePath(); g.fill(); g.stroke(); }
  const ct = new THREE.CanvasTexture(c); ct.magFilter = ct.minFilter = THREE.NearestFilter; ct.generateMipmaps = false; ct.wrapS = tex.wrapS; ct.wrapT = tex.wrapT; ct.flipY = tex.flipY;
  return new THREE.MeshBasicMaterial({ map: ct, side: THREE.DoubleSide });
}
function mask(scene, pick, c) {
  const saved = []; scene.traverse((o) => { if (o.isMesh) { saved.push([o, o.material]); o.material = pick(o); } });
  const cam = new THREE.OrthographicCamera(-HALF, HALF, HALF, -HALF, 0.001, 1); cam.position.set(c[0], c[1], c[2] + 0.3); cam.lookAt(c[0], c[1], c[2]);
  try { r.render(scene, cam); } finally { for (const [o, m] of saved) o.material = m; }
  gl.readPixels(0, 0, W, W, gl.RGBA, gl.UNSIGNED_BYTE, buf);
  const m = new Uint8Array(W * W); for (let i = 0; i < W * W; i++) m[i] = buf[4 * i] > 127 ? 1 : 0; return m;
}
// keeps only the connected part nearest the middle
function main_part(m) {
  const lab = new Int32Array(W * W).fill(-1); let best = -1, bd = 1e18, id = 0; const parts = [];
  for (let s = 0; s < W * W; s++) { if (!m[s] || lab[s] >= 0) continue; const st = [s]; lab[s] = id; let n = 0, d = 1e18;
    while (st.length) { const p = st.pop(); n++; const x = p % W, y = (p / W) | 0; d = Math.min(d, (x - W / 2) ** 2 + (y - W / 2) ** 2);
      for (const q of [p - 1, p + 1, p - W, p + W]) if (q >= 0 && q < W * W && m[q] && lab[q] < 0 && Math.abs((q % W) - x) <= 1) { lab[q] = id; st.push(q); } }
    if (n > 30 && d < bd) { bd = d; best = id; } id++; }
  const o = new Uint8Array(W * W); for (let i = 0; i < W * W; i++) o[i] = lab[i] === best ? 1 : 0; return o;
}
function ourCentres(ball) { ball.updateMatrixWorld(true); const p = ball.geometry.attributes.position.array, out = {};
  for (const side of ["pos", "neg"]) { const lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9];
    for (let i = 0; i < p.length / 3; i++) { const v = new THREE.Vector3(p[3 * i], p[3 * i + 1], p[3 * i + 2]).applyMatrix4(ball.matrixWorld); if ((v.x > 0) !== (side === "pos")) continue; ["x", "y", "z"].forEach((a, k) => { lo[k] = Math.min(lo[k], v[a]); hi[k] = Math.max(hi[k], v[a]); }); }
    out[side] = lo.map((l, k) => (l + hi[k]) / 2); } return out; }
window.ptLoad = async (head) => {
  const v = window.headViewer2; if (v.state.current !== head) v.selectHead(head);
  for (let i = 0; i < 160; i++) { await sleep(250); if (v.state.current === head && v.ours && v.ours.name === head && v.ours.sliderEyes && v.kotorGroup) break; }
  await sleep(1500);
  if (v.state.shape !== "sliders" || !v.ours.slider) throw new Error(head + ": not the slider-built head");
  v.eyeParts.lids = false; v.eyeParts.caruncle = false; v.eyeParts.paint = true; v.applyEyeParts();
  const isl = new Map(); for (const m of v.kotorGroup.children) { const et = m.userData.eyeTris; if (et && et.ball.size) isl.set(texOf(m), island(texOf(m), et.ball, m.geometry.attributes.uv.array)); }
  const oc = ourCentres(v.ours.sliderEyes.children[0]);
  window.__ptK = { head, oc, k: {} };
  for (const s of ["pos", "neg"]) window.__ptK.k[s] = main_part(mask(v.sceneK, (o) => (o.userData.plainEye ? BLACK : isl.get(texOf(o)) || BLACK), oc[s]));
  return { head, start: v.slider.values.slice() };
};
// shape mismatch: each mask moved to its centroid and scaled to unit area, then compared on a common grid; the share of the area where
// exactly one shows eye, in percent. Also returns the area and centroid, used only as guards.
function stats(m) { let n = 0, sx = 0, sy = 0; for (let i = 0; i < W * W; i++) if (m[i]) { n++; sx += i % W; sy += (i / W) | 0; } return { n, cx: sx / n, cy: sy / n }; }
function shapeMiss(k, o) { const a = stats(k), b = stats(o), G = 300, span = 2.4; let miss = 0, tot = 0;
  const sa = Math.sqrt(a.n), sb = Math.sqrt(b.n);
  for (let gy = 0; gy < G; gy++) for (let gx = 0; gx < G; gx++) { const u = (gx / G - 0.5) * 2 * span, w = (gy / G - 0.5) * 2 * span;
    const kx = Math.round(a.cx + u * sa), ky = Math.round(a.cy + w * sa), ox = Math.round(b.cx + u * sb), oy = Math.round(b.cy + w * sb);
    const kk = kx >= 0 && ky >= 0 && kx < W && ky < W && k[ky * W + kx], oo = ox >= 0 && oy >= 0 && ox < W && oy < W && o[oy * W + ox];
    if (kk) tot++; if (!!kk !== !!oo) miss++; }
  return { miss: 100 * miss / tot, area: b.n * MM2, cx: b.cx, cy: b.cy }; }
window.ptCostOld = async () => {
  const v = window.headViewer2, K = window.__ptK; const before = v.ours.sliderEyes;
  for (let i = 0; i < 40 && v.ours.sliderEyes === before; i++) await new Promise((r) => requestAnimationFrame(r));
  v.applyEyeParts();
  const ball = v.ours.sliderEyes.children[0]; let x = 0, extra = 0, miss = 0;
  for (const s of ["pos", "neg"]) { const o = main_part(mask(v.scene, (q) => (q === ball ? WHITE : BLACK), K.oc[s])), k = K.k[s];
    for (let i = 0; i < W * W; i++) { if (o[i] && !k[i]) extra++; else if (k[i] && !o[i]) miss++; } }
  return { cost: (extra + miss) * MM2 / 2, extra: extra * MM2 / 2, miss: miss * MM2 / 2 };
};
window.ptCost = async () => {
  const v = window.headViewer2, K = window.__ptK; const before = v.ours.sliderEyes;
  for (let i = 0; i < 40 && v.ours.sliderEyes === before; i++) await new Promise((r) => requestAnimationFrame(r));
  v.applyEyeParts();
  const ball = v.ours.sliderEyes.children[0]; const parts = {}; let cost = 0;
  for (const s of ["pos", "neg"]) { const o = main_part(mask(v.scene, (q) => (q === ball ? WHITE : BLACK), K.oc[s])); const m = shapeMiss(K.k[s], o); parts[s] = m; cost += m.miss / 2; }
  // guards: area within 20% of live, middle within 1 mm of live (each side); a breach costs a lot
  let guard = 0; if (K.ref) for (const s of ["pos", "neg"]) { const p = parts[s], q = K.ref[s]; const da = Math.abs(p.area / q.area - 1), dc = Math.hypot(p.cx - q.cx, p.cy - q.cy) * Math.sqrt(MM2);
    guard += Math.max(0, da - 0.2) * 200 + Math.max(0, dc - 1) * 20; }
  return { cost: cost + guard, shape: cost, guard, parts };
};
window.ptMasks = (tag) => { const v = window.headViewer2, K = window.__ptK, ball = v.ours.sliderEyes.children[0], f = {};
  for (const s of ["pos", "neg"]) { const o = main_part(mask(v.scene, (q) => (q === ball ? WHITE : BLACK), K.oc[s])), k = K.k[s];
    const c = document.createElement("canvas"); c.width = c.height = W; const g = c.getContext("2d"), im = g.createImageData(W, W);
    for (let i = 0; i < W * W; i++) { const y = (i / W) | 0, x = i % W, j = ((W - 1 - y) * W + x) * 4; im.data[j] = k[i] ? 255 : 0; im.data[j + 1] = o[i] ? 255 : 0; im.data[j + 2] = 0; im.data[j + 3] = 255; }
    g.putImageData(im, 0, 0); f[`${K.head}_${tag}_${s}.png`] = c.toDataURL("image/png"); } return f; };
window.ptSet = async (vals) => { const v = window.headViewer2; const before = v.ours.sliderEyes; for (const [i, x] of vals) v.slider.values[i] = x; v.setSlider(v.slider.kit.meta[vals[0][0]].name, vals[0][1]); return await window.ptCost(); };
window.ptSearch = async (head, idx, passes = 3) => {
  const v = window.headViewer2, meta = v.slider.kit.meta; const st = await window.ptLoad(head);
  v.setSlider(meta[idx[0]].name, v.slider.values[idx[0]]);
  window.__ptK.ref = null; let cur = await window.ptCost(); window.__ptK.ref = cur.parts; cur = await window.ptCost(); const start = cur, log = [];
  const files = window.ptMasks("live");
  for (const frac of [0.25, 0.1, 0.04].slice(0, passes)) {
    for (const i of idx) { const span = meta[i].high - meta[i].low;
      for (const dir of [1, -1]) { let moved = true;
        while (moved) { moved = false; const x0 = v.slider.values[i], x1 = Math.min(meta[i].high, Math.max(meta[i].low, x0 + dir * frac * span)); if (x1 === x0) break;
          const c = await window.ptSet([[i, x1]]); if (c.cost < cur.cost - 0.1) { cur = c; moved = true; } else { await window.ptSet([[i, x0]]); } } } } log.push(cur.cost); }
  Object.assign(files, window.ptMasks("fit"));
  return { head, files, start: { cost: start.cost, shape: start.shape }, end: { cost: cur.cost, shape: cur.shape, guard: cur.guard }, log, values: Object.fromEntries(idx.map((i) => [meta[i].name, v.slider.values[i]])), startValues: Object.fromEntries(idx.map((i) => [meta[i].name, st.start[i]])) };
};
