// Reads viewer 2's built head meshes (ours and KOTOR's, hair hidden) in world coordinates and writes one JSON per head.
// Usage: node dumpmesh.mjs <out dir> <head> ...
import { spawn } from "node:child_process";
import { writeFileSync, mkdtempSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
const [out, ...heads] = process.argv.slice(2);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const WORKERS = Math.max(1, +(process.env.WORKERS || 4));
const basePort = +(process.env.CDP_PORT || 9460);
const CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const chromes = new Set();
process.on("exit", () => { for (const c of chromes) c.kill("SIGKILL"); });
const queue = [...heads];
const READ = `(()=>{const v=headViewer2;const hair=new Set();for(const h of [v.ours&&v.ours.hair,v.ours&&v.ours.ourHair])if(h)h.traverse(o=>hair.add(o));
const res={};for(const [k,s] of [["ours",v.scene],["kotor",v.sceneK]]){s.updateMatrixWorld(true);const ms=[];s.traverse(o=>{if(!o.isMesh||hair.has(o))return;const g=o.geometry,p=g.attributes.position;if(!p)return;
 const e=o.matrixWorld.elements,a=p.array,w=new Array(p.count*3);for(let i=0;i<p.count;i++){const x=a[3*i],y=a[3*i+1],z=a[3*i+2];w[3*i]=e[0]*x+e[4]*y+e[8]*z+e[12];w[3*i+1]=e[1]*x+e[5]*y+e[9]*z+e[13];w[3*i+2]=e[2]*x+e[6]*y+e[10]*z+e[14];}
 ms.push({name:o.name||"",visible:o.visible,count:p.count,pos:w,index:g.index?Array.from(g.index.array):null})});res[k]=ms}return res})()`;
async function worker(n) {
  const port = basePort + n;
  const chrome = spawn(CHROME, ["--headless=new", `--remote-debugging-port=${port}`, `--user-data-dir=${mkdtempSync(tmpdir() + "/v2dump")}`, "--no-first-run", "--mute-audio", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--window-size=900,700", "about:blank"], { stdio: "ignore" });
  chromes.add(chrome);
  let ws;
  for (let i = 0; i < 150 && !ws; i++) { try { const l = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json(); const p = l.find((x) => x.type === "page" && x.url === "about:blank"); if (p) ws = new WebSocket(p.webSocketDebuggerUrl); } catch {} await sleep(100); }
  if (ws.readyState !== 1) await new Promise((r) => ws.addEventListener("open", r));
  let id = 0; const waits = {};
  ws.addEventListener("message", (e) => { const m = JSON.parse(e.data); if (m.id && waits[m.id]) { waits[m.id](m); delete waits[m.id]; } });
  const send = (method, params = {}) => new Promise((r) => { const i = ++id; waits[i] = r; ws.send(JSON.stringify({ id: i, method, params })); });
  const ev = async (expr) => { const r = (await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true })).result; if (r?.exceptionDetails) console.error("page error:", r.exceptionDetails.exception?.description || r.exceptionDetails.text); return r?.result?.value; };
  await send("Page.enable");
  for (let h; (h = queue.shift()); ) {
    if (existsSync(`${out}/${h}.json`)) continue;
    await send("Page.navigate", { url: `http://127.0.0.1:8765/viewer2/index.html?head=${h}&hair=none${process.env.QS ? "&" + process.env.QS : ""}` });
    let ok = false;
    for (let t = 0; t < 300 && !ok; t++) { await sleep(100); ok = await ev(`(()=>{const v=window.headViewer2;return !!(v&&v.slider.kit&&v.state.shape==="sliders"&&v.ours&&v.ours.slider&&v.kotor)})()`); }
    if (!ok) { console.error("STOP: viewer 2 did not build the slider head for", h); continue; }
    await sleep(500);
    const r = await ev(READ);
    writeFileSync(`${out}/${h}.json`, JSON.stringify(r));
    console.log(h, r.ours.map((m) => m.count + (m.visible ? "" : "h")).join(","), "|", r.kotor.map((m) => m.count + (m.visible ? "" : "h")).join(","));
  }
  ws.close(); chrome.kill("SIGKILL");
}
await Promise.all([...Array(Math.min(WORKERS, heads.length))].map((_, i) => worker(i)));
process.exit(0);
