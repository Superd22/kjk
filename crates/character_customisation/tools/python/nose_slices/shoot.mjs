// Drives a headless Chrome over the DevTools protocol: for each job, opens viewer 2 with a URL, sets the hair, the comparison and
// the camera, and saves screenshots of the canvas. Usage: node shoot.mjs <jobs.json> <out dir>
import { spawn } from "node:child_process";
import { readFileSync, writeFileSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
const [jobsFile, out] = process.argv.slice(2);
const jobs = JSON.parse(readFileSync(jobsFile, "utf8"));
const port = +(process.env.CDP_PORT || 9333);
const chrome = spawn("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", ["--headless=new", `--remote-debugging-port=${port}`, `--user-data-dir=${mkdtempSync(tmpdir() + "/v2shoot")}`, "--no-first-run", "--mute-audio", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--window-size=1100,900", "about:blank"], { stdio: "ignore" });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let ws;
for (let i = 0; i < 50; i++) {
  try { const l = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json(); const p = l.find((x) => x.type === "page"); if (p) { ws = new WebSocket(p.webSocketDebuggerUrl); break; } } catch {}
  await sleep(200);
}
await new Promise((r) => ws.addEventListener("open", r));
let id = 0; const waits = {};
ws.addEventListener("message", (e) => { const m = JSON.parse(e.data); if (m.id && waits[m.id]) { waits[m.id](m); delete waits[m.id]; } });
const send = (method, params = {}) => new Promise((r) => { const i = ++id; waits[i] = r; ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (expr) => (await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true })).result?.result?.value;
await send("Page.enable");
await send("Emulation.setDeviceMetricsOverride", { width: 1100, height: 900, deviceScaleFactor: 1, mobile: false });
for (const job of jobs) {
  await send("Page.navigate", { url: job.url });
  await sleep(job.wait || 9000);
  const ok = await ev(`(()=>{const v=window.headViewer2;return !!(v&&v.slider.kit&&v.state.shape==="sliders"&&v.ours&&v.ours.slider)})()`);
  if (!ok) { console.error("STOP: viewer 2 is not showing the slider-built head for", job.url, await ev(`document.getElementById("status").textContent`)); process.exit(3); }
  const click = async (sel) => { await ev(`(document.querySelector(${JSON.stringify(sel)})||{click(){}}).click()`); await sleep(700); };
  for (const sel of job.clicks || []) await click(sel);
  if (!job.panels) await ev(`(()=>{const st=document.createElement("style");st.textContent="*{visibility:hidden!important} canvas{visibility:visible!important}";document.head.appendChild(st)})()`);
  if (job.probe) { const r = await ev(job.probe); if (job.probeFile) writeFileSync(`${out}/${job.probeFile}`, JSON.stringify(r)); else console.log(JSON.stringify(r)); }
  for (const shot of job.shots) {
    if (shot.cam) await click(`[data-cam="${shot.cam}"]`);
    if (shot.js) { await ev(shot.js); await sleep(900); }
    if (shot.lipShape !== undefined) { await ev(`(()=>{const s=document.getElementById("shape-select");s.value=s.options[${shot.lipShape}]?.value||"";s.dispatchEvent(new Event("change"));return s.value})()`); await sleep(1500); }
    const r = await ev(`(()=>{const c=document.querySelector("canvas").getBoundingClientRect();return [c.x,c.y,c.width,c.height]})()`);
    if (shot.wheel) {
      const [x0, y0] = [r[0] + r[2] / 2, r[1] + r[3] / 2];
      for (let k = 0; k < Math.abs(shot.wheel); k++) { await send("Input.dispatchMouseEvent", { type: "mouseWheel", x: x0, y: y0, deltaX: 0, deltaY: Math.sign(shot.wheel) * 100 }); await sleep(60); }
      await sleep(400);
    }
    for (const [key, button, buttons] of [["pan", "right", 2], ["drag", "left", 1]]) {
      const d = shot[key];
      if (!d) continue;
      const [x0, y0] = [r[0] + r[2] / 2, r[1] + r[3] / 2];
      await send("Input.dispatchMouseEvent", { type: "mousePressed", x: x0, y: y0, button, buttons, clickCount: 1 });
      for (let k = 1; k <= 10; k++) await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: x0 + d[0] * k / 10, y: y0 + d[1] * k / 10, button, buttons });
      await send("Input.dispatchMouseEvent", { type: "mouseReleased", x: x0 + d[0], y: y0 + d[1], button, clickCount: 1 });
      await sleep(600);
    }
    const clip = shot.clip ? { x: r[0] + shot.clip[0] * r[2], y: r[1] + shot.clip[1] * r[3], width: shot.clip[2] * r[2], height: shot.clip[3] * r[3], scale: 1 } : { x: r[0], y: r[1], width: r[2], height: r[3], scale: 1 };
    if (shot.project) {
      const pts = await ev(`(()=>{const c=headViewer2.camera;c.updateMatrixWorld();const cv=document.querySelector("canvas").getBoundingClientRect();const V=headViewer2.camera.position.constructor;return ${JSON.stringify(shot.project)}.map(p=>{const v=new V(p[0],p[1],p[2]).project(c);return [(v.x+1)/2*cv.width-${shot.clip ? "cv.width*" + shot.clip[0] : 0},(1-v.y)/2*cv.height-${shot.clip ? "cv.height*" + shot.clip[1] : 0}]})})()`);
      writeFileSync(`${out}/${shot.file}.proj.json`, JSON.stringify(pts));
    }
    const s = await send("Page.captureScreenshot", { format: "png", clip });
    writeFileSync(`${out}/${shot.file}`, Buffer.from(s.result.data, "base64"));
    console.log("wrote", shot.file);
  }
}
ws.close(); chrome.kill();
