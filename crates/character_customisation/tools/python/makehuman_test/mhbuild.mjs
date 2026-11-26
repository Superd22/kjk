// Builds heads through viewer 2's own kit, as jaw_v4/v2build.mjs does, but on the MakeHuman test's own stack and with the page loaded once.
// Usage: node mhbuild.mjs <out dir> [head ...]   (no heads: all 57)
// PORT     the stack's port (required; never David's 8765).
// QUERY    added to the page's address, such as "&starts=base".
// VALUES   a JSON file { head: { slider name or "feature:name": value } } whose values replace the head's solved ones. A head missing from it keeps its own.
//          The key "*" applies to every head. A name the kit does not have stops the run.
// ZERO     "1" starts every head from every slider at rest instead of its solved values (the fixed base movements still apply).
// Writes <out>/<head>.bin (4,750 float32 positions, metres) and <out>/meta.json (the kit's sliders and each head's values used).
import { spawn } from "node:child_process";
import { writeFileSync, readFileSync, mkdtempSync, mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
const [out, ...want] = process.argv.slice(2);
if (!out) { console.error("usage: node mhbuild.mjs <out dir> [head ...]"); process.exit(1); }
const port = process.env.PORT;
if (!port || port === "8765") { console.error("STOP: set PORT to the test's own stack"); process.exit(1); }
mkdirSync(out, { recursive: true });
const values = process.env.VALUES ? JSON.parse(readFileSync(process.env.VALUES, "utf8")) : {};
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const cdp = +(process.env.CDP_PORT || 9480 + Math.floor(Math.random() * 400));
const chrome = spawn("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", ["--headless=new", `--remote-debugging-port=${cdp}`, `--user-data-dir=${mkdtempSync(tmpdir() + "/mhbuild")}`, "--no-first-run", "--mute-audio", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "about:blank"], { stdio: "ignore" });
process.on("exit", () => chrome.kill("SIGKILL"));
let ws;
for (let i = 0; i < 150 && !ws; i++) { try { const l = await (await fetch(`http://127.0.0.1:${cdp}/json/list`)).json(); const p = l.find((x) => x.type === "page" && x.url === "about:blank"); if (p) ws = new WebSocket(p.webSocketDebuggerUrl); } catch {} await sleep(100); }
if (!ws) { console.error("STOP: no headless Chrome"); process.exit(1); }
if (ws.readyState !== 1) await new Promise((r) => ws.addEventListener("open", r));
let id = 0; const waits = {};
ws.addEventListener("message", (e) => { const m = JSON.parse(e.data); if (m.id && waits[m.id]) { waits[m.id](m); delete waits[m.id]; } });
const send = (method, params = {}) => new Promise((r) => { const i = ++id; waits[i] = r; ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (expr) => { const r = (await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true })).result; if (r?.exceptionDetails) { console.error("STOP: page error:", r.exceptionDetails.exception?.description || r.exceptionDetails.text); process.exit(1); } return r?.result?.value; };
await send("Page.enable");
await send("Page.navigate", { url: `http://127.0.0.1:${port}/viewer2/index.html?head=pmhc04&hair=none${process.env.QUERY || ""}` });
let ok = false;
for (let t = 0; t < 600 && !ok; t++) { await sleep(100); ok = await ev(`(()=>{const v=window.headViewer2;return !!(v&&v.slider.kit&&v.slider.kit.meta)})()`); }
if (!ok) { console.error("STOP: the kit did not load"); process.exit(1); }
const meta = await ev(`headViewer2.slider.kit.meta.map((m)=>({feature:m.feature,name:m.name,zero:m.zero||0,low:m.low,high:m.high,fixed:m.fixed,kind:m.kind}))`);
const names = await ev(`headViewer2.slider.kit.names`);
// a value is named by the slider's name, or by "feature:name" when two features share a name
const known = new Set([...meta.map((m) => m.name), ...meta.map((m) => m.feature + ":" + m.name)]);
for (const [h, o] of Object.entries(values)) for (const n of Object.keys(o)) if (!known.has(n)) { console.error(`STOP: VALUES names slider "${n}" for ${h}, which the kit does not have`); process.exit(1); }
// JOBS: a JSON file [{ name, head, values }]. Each job builds its head from every slider at rest (the fixed base movements still apply)
// with its own values, and writes <out>/<name>.bin. The heads' own values and VALUES are not used then.
// JOBS_SOLVED=1 starts each job from its head's solved values instead, so the features a job does not name keep the head's own values.
if (process.env.FULL === "1") {
  const t = await ev(`(()=>{const k=headViewer2.slider.kit,R=k.refine,done=new Set(R?Array.from(R.split):[]),out=[];for(let i=0;i<k.tris.length/3;i++){if(done.has(i))continue;out.push(k.tris[3*i],k.tris[3*i+1],k.tris[3*i+2])}if(R)out.push(...Array.from(R.tris));return out})()`);
  writeFileSync(`${out}/full_tris.bin`, Buffer.from(Uint32Array.from(t).buffer));
  const pa = await ev(`Array.from(headViewer2.slider.kit.refine?headViewer2.slider.kit.refine.parents:[])`);
  writeFileSync(`${out}/full_parents.bin`, Buffer.from(Uint32Array.from(pa).buffer));
}
if (process.env.JOBS) {
  const jobs = JSON.parse(readFileSync(process.env.JOBS, "utf8"));
  for (const j of jobs) for (const n of Object.keys(j.values)) if (!known.has(n)) { console.error(`STOP: job ${j.name} names slider "${n}", which the kit does not have`); process.exit(1); }
  const B = 50;
  for (let a = 0; a < jobs.length; a += B) {
    const part = jobs.slice(a, a + B);
    const r = await ev(`(()=>{const k=headViewer2.slider.kit;return ${JSON.stringify(part)}.map((j)=>{const s=${process.env.JOBS_SOLVED === "1"}?k.solved(j.head):null;const x=s?Float64Array.from(s):Float64Array.from(k.meta,(m)=>m.zero||0);k.meta.forEach((m,i)=>{const f=m.feature+":"+m.name;if(f in j.values)x[i]=j.values[f];else if(m.name in j.values)x[i]=j.values[m.name]});const p=Array.from(k.build(j.head,x));return ${process.env.FULL === "1"}?[p,Array.from(k.extra()||[])]:p})})()`);
    part.forEach((j, i) => {
      if (process.env.FULL === "1") {
        writeFileSync(`${out}/${j.name}.bin`, Buffer.from(Float32Array.from(r[i][0]).buffer));
        writeFileSync(`${out}/${j.name}.full.bin`, Buffer.from(Float32Array.from([...r[i][0], ...r[i][1]]).buffer));
      } else writeFileSync(`${out}/${j.name}.bin`, Buffer.from(Float32Array.from(r[i]).buffer));
    });
  }
  writeFileSync(`${out}/meta.json`, JSON.stringify({ query: process.env.QUERY || "", jobs: jobs.length, meta }));
  console.log(`built ${jobs.length} jobs into ${out}`);
  process.exit(0);
}
const heads = want.length ? want : names;
const used = {};
// FULL=1 also writes the viewer's own mesh: <out>/<head>.full.bin holds the 4,750 positions and then every new vertex of the finer triangles
// (the eyes' refinement below the lower lids, the jaw's split and the brow's split), and <out>/full_tris.bin (uint32) the triangles the
// viewer draws over them: the head's triangles that no refinement replaced, then the refinements' own
const FULL = process.env.FULL === "1";
for (const head of heads) {
  if (!names.includes(head)) { console.error("STOP: no head", head); process.exit(1); }
  const over = { ...(values["*"] || {}), ...(values[head] || {}) };
  const r = await ev(`(()=>{const k=headViewer2.slider.kit;const s=${process.env.ZERO === "1" ? "null" : `k.solved(${JSON.stringify(head)})`};const x=s?Float64Array.from(s):Float64Array.from(k.meta,(m)=>m.zero||0);const o=${JSON.stringify(over)};k.meta.forEach((m,i)=>{const f=m.feature+":"+m.name;if(f in o)x[i]=o[f];else if(m.name in o)x[i]=o[m.name]});return {v:Array.from(x),p:Array.from(k.build(${JSON.stringify(head)},x))}})()`);
  writeFileSync(`${out}/${head}.bin`, Buffer.from(Float32Array.from(r.p).buffer));
  if (FULL) {
    const x = await ev(`Array.from(headViewer2.slider.kit.extra()||[])`);
    writeFileSync(`${out}/${head}.full.bin`, Buffer.from(Float32Array.from([...r.p, ...x]).buffer));
  }
  used[head] = r.v;
}
writeFileSync(`${out}/meta.json`, JSON.stringify({ query: process.env.QUERY || "", zero: process.env.ZERO === "1", meta, values: used }));
console.log(`built ${heads.length} heads into ${out}`);
process.exit(0);
