// The live paint's iris places and the eyeballs' radii for each head, in viewer 2 on the real GPU (David sees the live paint).
// Usage: QUERY="&top=top19" node livegaze.mjs <out.json> <head> ...
// For each head: `irises`, the live paint's iris centres on the eyeballs' texture (left half, the head's x > 0 eye, then the right half: x, y
// in eyeball radii, iris radius, pupil share), and `radii`, each eyeball's radius in metres from its 8 eyeball-centre vertices, as viewer 2
// and the paint read it (sliders.js eyeRadiusOf).
import { spawn } from "node:child_process";
import { writeFileSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
const [out, ...heads] = process.argv.slice(2);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const port = +(process.env.CDP_PORT || 9560);
const chrome = spawn("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", ["--headless=new", `--remote-debugging-port=${port}`, `--user-data-dir=${mkdtempSync(tmpdir() + "/livegaze")}`, "--no-first-run", "--mute-audio", "--enable-unsafe-webgpu", "--window-size=800,800", "about:blank"], { stdio: "ignore" });
process.on("exit", () => chrome.kill("SIGKILL"));
let ws;
for (let i = 0; i < 150 && !ws; i++) { try { const l = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json(); const p = l.find((x) => x.type === "page" && x.url === "about:blank"); if (p) ws = new WebSocket(p.webSocketDebuggerUrl); } catch {} await sleep(100); }
if (ws.readyState !== 1) await new Promise((r) => ws.addEventListener("open", r));
let id = 0; const waits = {};
ws.addEventListener("message", (e) => { const m = JSON.parse(e.data); if (m.id && waits[m.id]) { waits[m.id](m); delete waits[m.id]; } });
const send = (method, params = {}) => new Promise((r) => { const i = ++id; waits[i] = r; ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (expr) => { const r = (await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true })).result; if (r?.exceptionDetails) console.error("page error:", r.exceptionDetails.exception?.description || r.exceptionDetails.text); return r?.result?.value; };
await send("Page.enable");
const res = {};
for (const head of heads) {
  await send("Page.navigate", { url: `http://127.0.0.1:8765/viewer2/index.html?head=${head}&hair=none${process.env.QUERY || ""}` });
  let ok = false;
  for (let t = 0; t < 300 && !ok; t++) { await sleep(100); ok = await ev(`(()=>{const v=window.headViewer2;return !!(v&&v.slider.kit&&v.state.shape==="sliders"&&v.ours&&v.slider.head===${JSON.stringify(head)}&&v.state.skin==="live")})()`); }
  if (!ok) { console.error("STOP: viewer 2 did not build with the live paint", head); continue; }
  res[head] = await ev(`(async()=>{const t=window.HeadPaint.test;await t.settle();await new Promise(r=>setTimeout(r,500));await t.settle();
    const w=headViewer2.slider.world,rad=(ids)=>{const c=[0,0,0];for(const v of ids)for(let k=0;k<3;k++)c[k]+=w[3*v+k]/ids.length;let s=0;for(const v of ids)for(let k=0;k<3;k++)s+=(w[3*v+k]-c[k])**2;return 0.0123*Math.sqrt(s/ids.length)/0.006907};
    const L=[4734,4735,4736,4737,4738,4739,4740,4741],R=[4742,4743,4744,4745,4746,4747,4748,4749];
    const cen=(ids)=>{const c=[0,0,0];for(const v of ids)for(let k=0;k<3;k++)c[k]+=w[3*v+k]/ids.length;return c};
    return {irises:t.irises(),radii:{L:rad(L),R:rad(R)},centres:{L:cen(L),R:cen(R)}}})()`);
  console.log(head, JSON.stringify(res[head]));
}
writeFileSync(out, JSON.stringify(res));
process.exit(0);
