// The warm shot server of viewer 2. One headless Chrome keeps viewer 2 loaded and switches heads inside the page (headViewer2.selectHead),
// so a shot does not wait for the page to load again. It never opens a window. README.md next to this file gives the usage.
//
//   node shots.mjs serve [--port 8871] [--url <viewer 2 page>] [--size 1200x900] [--swiftshader]
//   node shots.mjs shoot <request.json> | --out <dir> [--heads a,b|all] [--angles front,three,side] [--crops head,eyes,mouth,nose]
//                        [--hair none|ours|kotor] [--layers on|off] [--paint live|baked|none|kotor] [--compare side|ours|original] [--sheet]
//   node shots.mjs smoke [--heads a,b]     loads every head in the page and lists the heads that show the red error panel
//   node shots.mjs eval --head <head> --expr <js> [--settle]   evaluates an expression in the warm page on that head and prints its value
//   node shots.mjs status | quit
//
// The server owns one Chrome profile folder, $TMPDIR/kjk-shots-<port>, and deletes that folder, and only that folder, when it exits.
import { spawn } from "node:child_process";
import { createServer } from "node:http";
import { mkdirSync, readFileSync, rmSync, writeFileSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const PAGE = "http://127.0.0.1:8765/viewer2/index.html";
const HEADS = JSON.parse(readFileSync(new URL("../../python/compare_catalog/heads57.json", import.meta.url), "utf8"));
const YAW = { front: 0, three: 35, side: 90 };
// the camera's distance in metres for each crop; the whole head uses the page's own presets
const DIST = { head: 0.6, eyes: 0.17, mouth: 0.2, nose: 0.2 };
// The canvas fills the window and the page's buttons over it are hidden, by a style added to the running page (the page's files are not touched).
const STAGE_ONLY = `#stage{position:fixed!important;inset:0!important;width:100vw!important;height:100vh!important;z-index:99990!important}
#stage>:not(canvas){display:none!important}#stage-canvas{width:100%!important;height:100%!important}`;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function flags(argv) {
  const o = { _: [] };
  for (let i = 0; i < argv.length; i++) {
    if (!argv[i].startsWith("--")) { o._.push(argv[i]); continue; }
    const k = argv[i].slice(2), v = argv[i + 1];
    if (v === undefined || v.startsWith("--")) o[k] = true;
    else { o[k] = v; i++; }
  }
  return o;
}

const [cmd, ...rest] = process.argv.slice(2);
const opt = flags(rest);
const PORT = +(opt.port || process.env.SHOTS_PORT || 8871);

if (cmd === "serve") await serve();
else if (["shoot", "smoke", "eval", "status", "quit"].includes(cmd)) await client(cmd);
else {
  console.error("usage: node shots.mjs serve | shoot | smoke | status | quit   (README.md next to this file)");
  process.exit(2);
}

// ---------- the client: posts one request to the running server and prints its answer ----------
async function client(cmd) {
  let body = {};
  if (cmd === "shoot") {
    body = opt._[0] ? JSON.parse(readFileSync(opt._[0], "utf8")) : {};
    for (const k of ["heads", "angles", "crops"]) if (typeof opt[k] === "string") body[k] = opt[k] === "all" ? "all" : opt[k].split(",");
    for (const k of ["out", "hair", "layers", "paint", "compare", "url", "lid"]) if (typeof opt[k] === "string") body[k] = opt[k];
    if (opt.sheet) body.sheet = true;
    if (!body.out) { console.error("shoot needs --out <dir> or an out in the request"); process.exit(2); }
    body.out = resolve(body.out);
  }
  if (cmd === "smoke" && typeof opt.heads === "string") body.heads = opt.heads.split(",");
  if (cmd === "eval") body = { head: opt.head, expr: opt.expr, settle: !!opt.settle };
  let r;
  try {
    r = await fetch(`http://127.0.0.1:${PORT}/${cmd}`, { method: "POST", body: JSON.stringify(body) });
  } catch {
    console.error(`no shot server on port ${PORT}; start it with: node shots.mjs serve --port ${PORT}`);
    process.exit(3);
  }
  const j = await r.json();
  console.log(JSON.stringify(j, null, 1));
  process.exit(j.ok ? 0 : 1);
}

// ---------- the server ----------
async function serve() {
  const profile = join(tmpdir(), `kjk-shots-${PORT}`);
  const gpu = !opt.swiftshader;
  const [W, H] = (opt.size || "1200x900").split("x").map(Number);
  let pageUrl = opt.url || PAGE;
  // a folder of this name is this server's own, left by a run that was killed; another server on the port would answer here
  const alive = await fetch(`http://127.0.0.1:${PORT}/status`, { method: "POST", body: "{}" }).then(() => true, () => false);
  if (alive) { console.error(`a shot server already runs on port ${PORT}`); process.exit(1); }
  if (existsSync(profile)) rmSync(profile, { recursive: true, force: true });
  mkdirSync(profile, { recursive: true });
  const chrome = spawn(CHROME, ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--no-first-run", "--no-default-browser-check", "--mute-audio",
    ...(gpu ? ["--enable-unsafe-webgpu"] : ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"]), `--window-size=${W},${H}`, "about:blank"], { stdio: "ignore" });
  let cleaned = false;
  const cleanup = () => {
    if (cleaned) return;
    cleaned = true;
    try { chrome.kill("SIGKILL"); } catch {}
    // Chrome may still hold files for a moment after the kill
    for (let i = 0; i < 20 && existsSync(profile); i++) { try { rmSync(profile, { recursive: true, force: true }); } catch {} if (existsSync(profile)) Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 100); }
  };
  process.on("exit", cleanup);
  for (const s of ["SIGINT", "SIGTERM", "SIGHUP"]) process.on(s, () => { cleanup(); process.exit(0); });
  process.on("uncaughtException", (e) => { console.error(e); cleanup(); process.exit(1); });
  chrome.on("exit", () => { if (!cleaned) { console.error("Chrome exited"); cleanup(); process.exit(1); } });

  let dev = null;
  for (let i = 0; i < 200 && !dev; i++) {
    try { dev = readFileSync(join(profile, "DevToolsActivePort"), "utf8").split("\n")[0]; } catch {}
    if (!dev) await sleep(50);
  }
  if (!dev) throw new Error("Chrome did not start");
  let list = null;
  for (let i = 0; i < 100 && !list?.find((x) => x.type === "page"); i++) { try { list = await (await fetch(`http://127.0.0.1:${dev}/json/list`)).json(); } catch {} await sleep(50); }
  const ws = new WebSocket(list.find((x) => x.type === "page").webSocketDebuggerUrl);
  await new Promise((r) => ws.addEventListener("open", r));
  let id = 0;
  const waits = {};
  ws.addEventListener("message", (e) => { const m = JSON.parse(e.data); if (m.id && waits[m.id]) { waits[m.id](m); delete waits[m.id]; } });
  const send = (method, params = {}) => new Promise((r) => { const i = ++id; waits[i] = r; ws.send(JSON.stringify({ id: i, method, params })); });
  const ev = async (expr) => {
    const r = (await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true })).result;
    if (r?.exceptionDetails) throw new Error("page error: " + (r.exceptionDetails.exception?.description || r.exceptionDetails.text));
    return r?.result?.value;
  };
  await send("Page.enable");
  await send("Emulation.setDeviceMetricsOverride", { width: W, height: H, deviceScaleFactor: 1, mobile: false });
  const FRAME = `new Promise(r=>{window.dispatchEvent(new Event("resize"));requestAnimationFrame(()=>requestAnimationFrame(()=>requestAnimationFrame(r)))})`;
  const fatal = () => ev(`(()=>{const f=document.getElementById("fatal");return f?f.innerText.replace(/\\n+/g,": "):null})()`);
  // ready when the head asked for is built, its eyes are made and the page has stopped loading
  const ready = (h) => ev(`(()=>{const v=window.headViewer2;return !!(v&&v.ours&&v.ours.name===${JSON.stringify(h)}&&v.ours.sliderBalls&&v.kotor!==undefined&&!document.body.classList.contains("loading"))})()`);
  async function waitHead(h, ms = 60000) {
    for (let t = 0; t < ms / 50; t++) {
      const f = await fatal();
      if (f) return f;
      if (await ready(h)) return null;
      await sleep(50);
    }
    return `timed out after ${ms / 1000} s`;
  }
  const settle = () => ev(`(async()=>{const p=window.HeadPaint&&window.HeadPaint.test;if(p&&headViewer2.state.skin==="live")await p.settle();})()`);
  let loaded = null;
  async function openPage(url) {
    const u = new URL(url);
    for (const [k, v] of [["hair", "none"], ["mute", "1"]]) if (!u.searchParams.has(k)) u.searchParams.set(k, v);
    if (!u.searchParams.has("head")) u.searchParams.set("head", "p_bastilah");
    const t0 = Date.now();
    await send("Page.navigate", { url: u.toString() });
    const why = await waitHead(u.searchParams.get("head"), 120000);
    if (why) throw new Error(`the page did not load: ${why}`);
    await ev(`(()=>{const s=document.createElement("style");s.id="shots-stage";s.textContent=${JSON.stringify(STAGE_ONLY)};document.head.append(s)})()`);
    await ev(FRAME);
    loaded = url;
    console.log(`page loaded in ${((Date.now() - t0) / 1000).toFixed(1)} s: ${u}`);
  }
  async function switchTo(h) {
    const cur = await ev(`headViewer2.state.current`);
    if (cur !== h) await ev(`headViewer2.selectHead(${JSON.stringify(h)})`);
    const why = await waitHead(h);
    if (why) {
      // the page keeps its red panel once shown, so it is taken away before the next head
      await ev(`(()=>{const f=document.getElementById("fatal");if(f)f.remove()})()`);
      return why;
    }
    return null;
  }
  const click = (sel) => ev(`(()=>{const b=document.querySelector(${JSON.stringify(sel)});if(!b||b.disabled)return false;b.click();return true})()`);
  async function setLook(q) {
    if (q.compare) await ev(`headViewer2.setCompare(${JSON.stringify(q.compare)})`);
    if (q.hair) await click(`[data-hair="${q.hair}"]`);
    if (q.layers) await click(`[data-eye-preset="${q.layers === "off" ? "shape" : "all"}"]`);
    if (q.lid) await click(`[data-lid="${q.lid}"]`);
    if (q.paint) {
      const want = { live: "live", baked: "ours", none: "none", kotor: "kotor" }[q.paint];
      const skin = await ev(`headViewer2.state.skin`);
      const now = skin === "live" ? "live" : skin === "none" ? "none" : skin === "kotor" ? "kotor" : "ours";
      if (now !== want && !(await click(`[data-skin-main="${want}"]`))) throw new Error(`the page has no ${q.paint} paint (the live paint needs the GPU)`);
    }
  }
  async function aim(h, angle, crop, dist, eye) {
    const yaw = YAW[angle];
    if (yaw === undefined) throw new Error(`unknown angle ${angle}`);
    if (crop === "head") {
      // the page's preset, then closer, on the line from the head's centre a little above it (the live paint's aim)
      await ev(`headViewer2.setPreset(${JSON.stringify(angle)})`);
      const a = (yaw * Math.PI) / 180;
      await ev(`(()=>{const c=headViewer2.ours.headCentre,t=window.HeadPaint&&HeadPaint.test;return t?t.aim([c.x,c.y,c.z],[${Math.sin(a)},0.06,${Math.cos(a)}],${dist}):false})()`);
    }
    else if (crop === "eyes") {
      // seen from the side, the eye nearer the camera, or the one further from it with eye "far"
      const far = eye === "far";
      const side = yaw === 0 ? "" : await ev(`(()=>{const b=headViewer2.ours.sliderBalls;return ((b[0].c[0]>b[1].c[0])===(${Math.sin((yaw * Math.PI) / 180)}>0))!==${far}?"L":"R"})()`);
      await ev(`headViewer2.eyeCloseUp(${dist}, ${yaw}, 0${side ? `, "${side}"` : ""})`);
    } else if (crop === "free") {
      // the camera stays where an eval put it
    } else if (crop === "mouth") await ev(`headViewer2.closeUp(${dist}, ${yaw})`);
    else if (crop === "nose") await ev(`headViewer2.noseCloseUp(${dist}, ${yaw}, 0)`);
    else throw new Error(`unknown crop ${crop}`);
  }
  async function grab() {
    await ev(FRAME);
    const r = await ev(`(()=>{const c=document.getElementById("stage-canvas").getBoundingClientRect();return [c.x,c.y,c.width,c.height]})()`);
    const s = await send("Page.captureScreenshot", { format: "png", clip: { x: r[0], y: r[1], width: r[2], height: r[3], scale: 1 } });
    return s.result.data;
  }
  // a contact sheet drawn in the page's own canvas code: one row per head, one column per angle and crop, each picture labelled
  async function sheet(rows, cols, cells, file) {
    const png = await ev(`(async()=>{const rows=${JSON.stringify(rows)},cols=${JSON.stringify(cols)},cells=${JSON.stringify(cells)};
      const ims=await Promise.all(cells.map(async(c)=>c?createImageBitmap(await (await fetch("data:image/png;base64,"+c)).blob()):null));
      const one=ims.find(Boolean),cw=Math.round(one.width/2),ch=Math.round(one.height*cw/one.width),L=150,T=28;
      const cv=new OffscreenCanvas(L+cols.length*cw,T+rows.length*ch),g=cv.getContext("2d");g.fillStyle="#111";g.fillRect(0,0,cv.width,cv.height);
      g.fillStyle="#ddd";g.font="15px system-ui";cols.forEach((c,j)=>g.fillText(c,L+j*cw+6,19));
      rows.forEach((r,i)=>{g.fillText(r,6,T+i*ch+20);cols.forEach((_,j)=>{const im=ims[i*cols.length+j];if(im)g.drawImage(im,L+j*cw,T+i*ch,cw,ch)})});
      const b=await cv.convertToBlob({type:"image/png"}),u=new Uint8Array(await b.arrayBuffer());let s="";for(let i=0;i<u.length;i+=0x8000)s+=String.fromCharCode.apply(null,u.subarray(i,i+0x8000));return btoa(s)})()`);
    writeFileSync(file, Buffer.from(png, "base64"));
  }

  async function shoot(q) {
    if (q.url && q.url !== loaded) await openPage(q.url);
    const heads = q.heads === "all" || !q.heads ? HEADS : q.heads;
    const angles = q.angles || ["front"], crops = q.crops || ["head"];
    mkdirSync(q.out, { recursive: true });
    const t0 = Date.now();
    const files = [], failed = {}, cells = [];
    await setLook({ compare: "side", hair: "none", paint: gpu ? "live" : "baked", layers: "on", ...q });
    for (const h of heads) {
      const why = await switchTo(h);
      if (why) { failed[h] = why; cells.push(...angles.flatMap(() => crops.map(() => null))); continue; }
      await settle();
      for (const c of crops) for (const a of angles) {
        await aim(h, a, c, (q.dist && q.dist[c]) || DIST[c], q.eye);
        const data = await grab();
        const f = join(q.out, `${h}_${c}_${a}.png`);
        writeFileSync(f, Buffer.from(data, "base64"));
        files.push(f);
        if (q.sheet) cells.push(data);
      }
    }
    const out = { ok: !Object.keys(failed).length, shots: files.length, seconds: (Date.now() - t0) / 1000, out: q.out, failed };
    if (q.sheet && files.length) {
      const f = join(q.out, "sheet.png");
      await sheet(heads, crops.flatMap((c) => angles.map((a) => `${c} ${a}`)), cells, f);
      out.sheet = f;
    }
    out.perShot = files.length ? +(out.seconds / files.length).toFixed(2) : null;
    return out;
  }
  async function smoke(q) {
    const heads = q.heads || HEADS;
    const t0 = Date.now(), failed = {};
    for (const h of heads) {
      const why = await switchTo(h);
      if (why) failed[h] = why;
    }
    return { ok: !Object.keys(failed).length, heads: heads.length, seconds: (Date.now() - t0) / 1000, failed };
  }

  await openPage(pageUrl);
  // one request at a time, in the order they came
  let queue = Promise.resolve();
  const server = createServer((req, res) => {
    let body = "";
    req.on("data", (d) => (body += d));
    req.on("end", () => {
      const cmd = req.url.slice(1);
      queue = queue.then(async () => {
        let out;
        try {
          const q = body ? JSON.parse(body) : {};
          if (cmd === "status") out = { ok: true, page: loaded, gpu, profile, head: await ev(`headViewer2.state.current`) };
          else if (cmd === "shoot") out = await shoot(q);
          else if (cmd === "smoke") out = await smoke(q);
          else if (cmd === "eval") {
            const why = q.head ? await switchTo(q.head) : null;
            if (why) out = { ok: false, error: why };
            else {
              if (q.settle) await settle();
              out = { ok: true, value: await ev(q.expr) };
            }
          }
          else if (cmd === "quit") out = { ok: true, quit: true };
          else out = { ok: false, error: `unknown request ${cmd}` };
        } catch (e) {
          out = { ok: false, error: String(e.message || e) };
        }
        res.writeHead(200, { "content-type": "application/json" });
        res.end(JSON.stringify(out));
        if (cmd === "quit") setTimeout(() => { cleanup(); process.exit(0); }, 50);
      });
    });
  });
  server.listen(PORT, "127.0.0.1", () => console.log(`shot server ready on port ${PORT} (${gpu ? "GPU" : "SwiftShader"}), profile ${profile}`));
}
