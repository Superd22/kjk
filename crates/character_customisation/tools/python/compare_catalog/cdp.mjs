// A headless Chrome driven over the DevTools protocol, for reading and shooting viewer 2 pages. It never opens a window.
// SHOOT_GPU=1 runs Chrome on the real GPU, so viewer 2 has WebGPU and draws our eyeballs; without it Chrome draws with SwiftShader.
import { spawn } from "node:child_process";
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
const CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
// Resolves after the viewer has run a render and the browser has presented two frames, so a screenshot shows the change.
export const FRAME = `(()=>{window.dispatchEvent(new Event("resize"));return new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>requestAnimationFrame(()=>requestAnimationFrame(r)))))})()`;
export async function open(port, w = 1000, h = 1000) {
  const chrome = spawn(CHROME, ["--headless=new", `--remote-debugging-port=${port}`, `--user-data-dir=${mkdtempSync(tmpdir() + "/catalog")}`, "--no-first-run", "--mute-audio", ...(process.env.SHOOT_GPU ? ["--enable-unsafe-webgpu"] : ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"]), `--window-size=${w},${h}`, "about:blank"], { stdio: "ignore" });
  process.on("exit", () => chrome.kill("SIGKILL"));
  let ws;
  for (let i = 0; i < 150 && !ws; i++) {
    try { const l = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json(); const p = l.find((x) => x.type === "page"); if (p) ws = new WebSocket(p.webSocketDebuggerUrl); } catch {}
    await sleep(100);
  }
  if (!ws) throw new Error("Chrome did not start");
  if (ws.readyState !== 1) await new Promise((r) => ws.addEventListener("open", r));
  let id = 0; const waits = {};
  ws.addEventListener("message", (e) => { const m = JSON.parse(e.data); if (m.id && waits[m.id]) { waits[m.id](m); delete waits[m.id]; } });
  const send = (method, params = {}) => new Promise((r) => { const i = ++id; waits[i] = r; ws.send(JSON.stringify({ id: i, method, params })); });
  const ev = async (expr) => { const r = (await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true })).result; if (r?.exceptionDetails) throw new Error("page error: " + (r.exceptionDetails.exception?.description || r.exceptionDetails.text)); return r?.result?.value; };
  await send("Page.enable");
  await send("Emulation.setDeviceMetricsOverride", { width: w, height: h, deviceScaleFactor: 1, mobile: false });
  const close = () => { try { ws.close(); } catch {} chrome.kill("SIGKILL"); };
  return { send, ev, close };
}
// Loads a viewer 2 page and waits until both heads are built from the sliders.
export async function load(page, url) {
  await page.send("Page.navigate", { url });
  for (let t = 0; t < 600; t++) {
    await sleep(100);
    let ok = false;
    try { ok = await page.ev(`(()=>{const v=window.headViewer2;return !!(v&&v.ours&&v.kotor&&(v.state.shape!=="sliders"||(v.slider.kit&&v.ours.slider))&&!document.body.classList.contains("loading"))})()`); } catch {}
    if (ok) { for (let i = 0; i < 4; i++) await page.ev(FRAME); return true; }
  }
  return false;
}
