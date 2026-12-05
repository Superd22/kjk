// Builds every head as the nosetip stack's viewer 2 builds it, with the stack's browser module, and writes the 4,750 positions per
// head (float32, fit frame) of all 57 heads into one file, and the values into a .json beside it.
// node dump.mjs <out.bin> [features to keep, comma list; the others' values set to their zero]
// NOSE_SLIDERS and NOSE_PAGE replace the nose's files (paths relative to the stack's data/web/nose/ parent, or absolute).
import fs from "node:fs";
const ST = process.env.HOME + "/.claude/tools/likeness-fit/hq/parallel/" + (process.env.STACK || "nosefold");
const D = ST + "/data/web/";
const out = process.argv[2];
const keepOnly = process.argv[3] ? process.argv[3].split(",") : null;
const src = fs.readFileSync(ST + "/served/viewer2/sliders.js", "utf8");
const FEATURES = [...src.matchAll(/\{ key: "(\w+)", title: "[^"]+", sliders: "([^"]+)", page: "([^"]+)" \}/g)].map((m) => ({ key: m[1], sliders: m[2], page: m[3] })).filter((f, i, a) => a.findIndex((g) => g.key === f.key) === i);
// the first nose entry in the stack's sliders.js is viewer 2's live nose
if (FEATURES.length !== 7 || FEATURES[0].key !== "nose") throw new Error("unexpected FEATURES in sliders.js: " + FEATURES.map((f) => f.key));
for (const f of FEATURES) if (f.key === "nose") { if (process.env.NOSE_SLIDERS) f.sliders = process.env.NOSE_SLIDERS; if (process.env.NOSE_PAGE) f.page = process.env.NOSE_PAGE; }
console.log("features", FEATURES.map((f) => `${f.key}:${f.sliders}:${f.page}`).join(" "));
const MOD = ST + "/wasm/" + (process.env.MODULE || "curve") + "/head_sliders/";
const m = await import(MOD + "head_sliders.js");
m.initSync({ module: fs.readFileSync(MOD + "head_sliders_bg.wasm") });
console.log("module", MOD);
const typed = (f, T) => { const b = fs.readFileSync(f); return new T(b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength)); };
const base = typed(D + "base.bin", Float32Array), tris = typed(D + "triangles.bin", Uint32Array), keep = typed(D + "keep.bin", Uint8Array);
const heads = JSON.parse(fs.readFileSync(D + "heads.json")), starts = typed(D + "starts_all.bin", Float32Array);
const path = (p) => (p.startsWith("/") ? p : D + p);
const parts = FEATURES.map((f) => ({ ...f, text: fs.readFileSync(path(f.sliders), "utf8"), page: JSON.parse(fs.readFileSync(path(f.page))) }));
const merged = m.merge_sets(JSON.stringify(parts.map((p) => JSON.parse(p.text))));
const builder = new m.Builder(base, tris, keep, merged);
const CD = ST + "/wasm/head_eye_curve/data/";
const group = typed(CD + "group.bin", Uint32Array), first = typed(CD + "first.bin", Uint32Array), hiddenM = typed(CD + "hidden.bin", Uint8Array);
builder.init_curve(group, first, hiddenM);
const TD = D + "throat/";
builder.init_throat(base, group, first, hiddenM, typed(TD + "near.bin", Uint32Array), typed(TD + "near_w.bin", Float64Array), typed(TD + "free.bin", Uint8Array));
let n = 0;
for (const p of parts) {
  const sl = JSON.parse(p.text).sliders;
  p.first = n; p.count = sl.length; n += sl.length;
  p.zero = sl.map((s) => (s.kind === "curve" || s.kind === "throat" ? s.mid : 0));
  const names = sl.map((s) => s.name);
  p.place = p.page.sliders ? p.page.sliders.map((s) => names.indexOf(s.name)) : null;
  p.byName = Object.fromEntries(p.page.heads.map((h) => [h.name, h]));
  const counts = p.page.counts ? p.page.counts.map(String) : [];
  p.last = counts[counts.length - 1];
}
const VC = base.length / 3;
const all = new Float32Array(heads.length * VC * 3);
const values = {};
let missing = 0;
heads.forEach((h, i) => {
  const v = new Float64Array(n);
  for (const p of parts) {
    for (let j = 0; j < p.count; j++) v[p.first + j] = p.zero[j];
    if (keepOnly && !keepOnly.includes(p.key)) continue;
    const r = p.byName[h.name], s = r && r.solved && (r.solved.full || r.solved.held_out);
    const x = s && s.counts && s.counts[p.last] && s.counts[p.last].values;
    if (!x) { missing++; continue; }
    x.forEach((y, k) => { const j = p.place ? p.place[k] : k; if (j >= 0 && j < p.count) v[p.first + j] = y; });
  }
  values[h.name] = Array.from(v);
  all.set(builder.build(starts.subarray(i * VC * 3, (i + 1) * VC * 3), v), i * VC * 3);
});
fs.writeFileSync(out, Buffer.from(all.buffer));
fs.writeFileSync(out.replace(/\.bin$/, ".json"), JSON.stringify({ heads: heads.map((h) => h.name), sliders: parts.map((p) => ({ key: p.key, first: p.first, count: p.count })), values }));
console.log("wrote", out, heads.length, "heads", n, "sliders,", missing, "feature presets missing");
