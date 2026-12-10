// Eye-opening masks. Injected into viewer 2 on port 8776 by cdp.mjs. Each eye is drawn from straight in front by an orthographic
// camera centred on that head's own eyeball centre. Outputs per side: KOTOR's island mask, KOTOR's texture unlit, our eyeball mask.
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const W = 880, HALF = 0.022;
if (!window.__em) {
  const r = new THREE.WebGLRenderer({ antialias: false, preserveDrawingBuffer: true });
  r.setPixelRatio(1); r.setSize(W, W); r.setClearColor(0x000000, 1);
  window.__em = { r, cache: new Map() };
}
const { r } = window.__em;
const BLACK = new THREE.MeshBasicMaterial({ color: 0x000000, side: THREE.DoubleSide });
const WHITE = new THREE.MeshBasicMaterial({ color: 0xffffff, side: THREE.DoubleSide });
const texOf = (m) => m.material && (m.material.map || (m.material.userData && m.material.userData.map));
function island(tex, tris, uv) {
  const img = tex && tex.image;
  if (!img || !img.width) throw new Error("a KOTOR material with eyeball triangles has no loaded texture");
  const S = 4 * img.width, T = 4 * img.height, c = document.createElement("canvas");
  c.width = S; c.height = T;
  const g = c.getContext("2d");
  g.fillStyle = "#000"; g.fillRect(0, 0, S, T);
  g.fillStyle = g.strokeStyle = "#fff"; g.lineWidth = 2; g.lineJoin = "round";
  for (const t of tris) { g.beginPath(); for (let k = 0; k < 3; k++) { const i = 3 * t + k; g[k ? "lineTo" : "moveTo"](uv[2 * i] * S, (1 - uv[2 * i + 1]) * T); } g.closePath(); g.fill(); g.stroke(); }
  const ct = new THREE.CanvasTexture(c);
  ct.magFilter = ct.minFilter = THREE.NearestFilter; ct.generateMipmaps = false; ct.wrapS = tex.wrapS; ct.wrapT = tex.wrapT; ct.flipY = tex.flipY;
  return new THREE.MeshBasicMaterial({ map: ct, side: THREE.DoubleSide });
}
function unlit(tex) { return new THREE.MeshBasicMaterial({ map: tex, side: THREE.DoubleSide }); }
function centres(points) {
  const out = {};
  for (const side of ["pos", "neg"]) {
    const lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9]; let n = 0;
    for (const p of points) if ((p.x > 0) === (side === "pos")) { n++; ["x", "y", "z"].forEach((a, k) => { lo[k] = Math.min(lo[k], p[a]); hi[k] = Math.max(hi[k], p[a]); }); }
    if (n < 4) throw new Error("no eyeball points on the " + side + " side");
    out[side] = { c: lo.map((l, k) => (l + hi[k]) / 2), r: Math.max(...hi.map((h, k) => (h - lo[k]) / 2)) };
  }
  return out;
}
function worldPoints(mesh, tris) {
  mesh.updateMatrixWorld(true);
  const p = mesh.geometry.attributes.position.array, out = [];
  const take = (i) => out.push(new THREE.Vector3(p[3 * i], p[3 * i + 1], p[3 * i + 2]).applyMatrix4(mesh.matrixWorld));
  const idx = mesh.geometry.index;
  if (tris) for (const t of tris) for (let k = 0; k < 3; k++) take(3 * t + k);
  else for (let i = 0; i < p.length / 3; i++) take(i);
  return out;
}
function render(scene, pick, centre) {
  const saved = [];
  if (pick) scene.traverse((o) => { if (o.isMesh) { saved.push([o, o.material]); o.material = pick(o); } });
  const cam = new THREE.OrthographicCamera(-HALF, HALF, HALF, -HALF, 0.001, 1);
  cam.position.set(centre[0], centre[1], centre[2] + 0.3); cam.lookAt(centre[0], centre[1], centre[2]);
  try { r.render(scene, cam); } finally { for (const [o, m] of saved) o.material = m; }
  return r.domElement.toDataURL("image/png");
}
async function loadHead(h) {
  for (let i = 0; i < 120 && !window.headViewer2; i++) await sleep(500);
  const v = window.headViewer2;
  if (v.state.current !== h) v.selectHead(h);
  for (let i = 0; i < 160; i++) { await sleep(250); if (v.state.current === h && v.ours && v.ours.name === h && v.ours.sliderEyes && v.kotorGroup) break; }
  await sleep(1500);
  if (v.state.shape !== "sliders" || !v.ours || !v.ours.slider || !v.ours.sliderEyes) throw new Error(h + ": viewer 2 is not showing the slider-built head");
}
window.emShoot = async (head, opts = {}) => {
  await loadHead(head);
  const v = window.headViewer2;
  v.eyeParts.lids = !!opts.lids; v.eyeParts.caruncle = false; v.eyeParts.paint = true; v.applyEyeParts();
  await sleep(300);
  const kg = v.kotorGroup, h = v.ours, files = {}, isl = new Map(), kpts = [];
  for (const m of kg.children) {
    const et = m.userData.eyeTris;
    if (!et || !et.ball.size) continue;
    const tex = texOf(m);
    isl.set(m, island(tex, et.ball, m.geometry.attributes.uv.array));
    kpts.push(...worldPoints(m, et.ball));
  }
  if (!isl.size) throw new Error(head + ": KOTOR's head has no eyeball triangles in kotor_eye_tris.json");
  const kc = centres(kpts);
  const ball = h.sliderEyes.children[0];
  const oc = centres(worldPoints(ball));
  const tag = opts.lids ? "lids" : "bare";
  const islByTex = new Map(); for (const [m, mat] of isl) islByTex.set(texOf(m), mat);
  for (const side of ["pos", "neg"]) {
    files[`${head}_k_${side}_${tag}.png`] = render(v.sceneK, (o) => { if (o.userData.plainEye) return BLACK; return islByTex.get(texOf(o)) || BLACK; }, kc[side].c);
    if (opts.tex) files[`${head}_kt_${side}_${tag}.png`] = render(v.sceneK, (o) => { const t = texOf(o); return t ? unlit(t) : BLACK; }, kc[side].c);
    files[`${head}_o_${side}_${tag}.png`] = render(v.scene, (o) => (o === ball ? WHITE : BLACK), oc[side].c);
    if (opts.otex) files[`${head}_ot_${side}_${tag}.png`] = render(v.scene, null, oc[side].c);
  }
  return { head, tag, half: HALF, px: W, kotor: kc, ours: oc, files };
};
