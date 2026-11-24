// Writes viewer 2's build of one head, before the rig: the 4,750 positions of our base mesh in the fit's frame (metres), as float32,
// from the slider kit with the head's solved values. Usage: node v2build.mjs <head> <out.bin>
import { spawn } from "node:child_process";
import { writeFileSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
const [head, out] = process.argv.slice(2);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const port = +(process.env.CDP_PORT || 9470);
const chrome = spawn("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", ["--headless=new", `--remote-debugging-port=${port}`, `--user-data-dir=${mkdtempSync(tmpdir() + "/v2build")}`, "--no-first-run", "--mute-audio", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "about:blank"], { stdio: "ignore" });
process.on("exit", () => chrome.kill("SIGKILL"));
let ws;
for (let i = 0; i < 150 && !ws; i++) { try { const l = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json(); const p = l.find((x) => x.type === "page" && x.url === "about:blank"); if (p) ws = new WebSocket(p.webSocketDebuggerUrl); } catch {} await sleep(100); }
if (ws.readyState !== 1) await new Promise((r) => ws.addEventListener("open", r));
let id = 0; const waits = {};
ws.addEventListener("message", (e) => { const m = JSON.parse(e.data); if (m.id && waits[m.id]) { waits[m.id](m); delete waits[m.id]; } });
const send = (method, params = {}) => new Promise((r) => { const i = ++id; waits[i] = r; ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (expr) => { const r = (await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true })).result; if (r?.exceptionDetails) console.error("page error:", r.exceptionDetails.exception?.description || r.exceptionDetails.text); return r?.result?.value; };
await send("Page.enable");
await send("Page.navigate", { url: `http://127.0.0.1:8765/viewer2/index.html?head=${head}&hair=none` });
let ok = false;
for (let t = 0; t < 300 && !ok; t++) { await sleep(100); ok = await ev(`(()=>{const v=window.headViewer2;return !!(v&&v.slider.kit&&v.state.shape==="sliders"&&v.ours&&v.ours.slider&&v.kotor)})()`); }
if (!ok) { console.error("STOP: viewer 2 did not build", head); process.exit(1); }
const w = await ev(`Array.from(headViewer2.slider.kit.build(${JSON.stringify(head)}, headViewer2.slider.values))`);
writeFileSync(out, Buffer.from(Float32Array.from(w).buffer));
console.log(head, w.length / 3, "vertices");
process.exit(0);
