// The page reads of readings 117, 127 and 118 in one pass. It writes what lipread.mjs (mh-mouth-11) and mouth_open_read.mjs (mh-mouth)
// write, with the same reads, but one page load serves both, and several Chromes share the heads.
// For each head it writes:
// - <lipsync dir>/<head>.json: the skin's 5,852 vertices in world metres, at rest and held in each lip-sync shape of SHAPES;
// - <lip cover dir>/<head>.bin: every mouth triangle sampled 8 per side, with the lip colour painted as a flat green marker, each
//   sample's world point and texel colour (float32).
// The lip cover is read first, at rest, and the head is then held in each shape. Each head gets a fresh page: a head switched to inside
// the page gets a few texels of its lip paint 1 or 2 levels apart (3 heads of zb23s). A head that already has both files is skipped.
// Usage: node page_reads.mjs <page URL> <lip cover dir> <lipsync dir> [head ...]   (no heads: all 57)
// env JOBS (Chromes, 6 by default), SHAPES (comma separated, "rest,shape:3,shape:11" by default), SHOOT_GPU (Chrome on the GPU)
import { spawn } from "node:child_process";
import { writeFileSync, mkdirSync, mkdtempSync, readFileSync, existsSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const [pageUrl, coverDir, syncDir, ...want] = process.argv.slice(2);
mkdirSync(coverDir, { recursive: true });
mkdirSync(syncDir, { recursive: true });
const all = want.length ? want : JSON.parse(readFileSync(new URL("./heads57.json", import.meta.url)));
const heads = all.filter((h) => !(existsSync(join(coverDir, h + ".bin")) && existsSync(join(syncDir, h + ".json"))));
const SHAPES = (process.env.SHAPES || "rest,shape:3,shape:11").split(",");
const JOBS = Math.max(1, Math.min(Number(process.env.JOBS || 6), heads.length));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const FRAME = `(()=>{window.dispatchEvent(new Event("resize"));return new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>requestAnimationFrame(()=>requestAnimationFrame(r)))))})()`;

// lipread.mjs's read of the painted mouth and its marker paint
const GRAB = `(()=>{const v=headViewer2,g=v.ours.group;g.updateMatrixWorld(true);const V=new THREE.Vector3();const M=v.ours.mouth.clone();g.localToWorld(M);
const out=[];const cache=new Map();
g.traverse(m=>{if(!(m.isMesh&&m.visible&&m.material&&m.material.map&&m.geometry.attributes.uv))return;
 const ge=m.geometry,p=ge.attributes.position,uv=ge.attributes.uv,idx=ge.index?ge.index.array:Array.from({length:p.count},(_,i)=>i);
 const tex=m.material.map;let px=cache.get(tex);if(!px){const im=tex.image,c=document.createElement("canvas");c.width=im.width;c.height=im.height;const cx=c.getContext("2d");cx.drawImage(im,0,0);px={d:cx.getImageData(0,0,im.width,im.height).data,w:im.width,h:im.height};cache.set(tex,px)}
 const W=[];for(let i=0;i<p.count;i++){V.fromBufferAttribute(p,i);if(m.isSkinnedMesh)m.applyBoneTransform(i,V);V.applyMatrix4(m.matrixWorld);W.push(V.x,V.y,V.z)}
 const n=8;for(let t=0;t<idx.length;t+=3){const a=idx[t],b=idx[t+1],c=idx[t+2];let ok=false;for(const i of [a,b,c]){if(Math.abs(W[3*i]-M.x)<0.03&&Math.abs(W[3*i+1]-M.y)<0.028&&W[3*i+2]-M.z>-0.015)ok=true}if(!ok)continue;
  for(let i=0;i<=n;i++)for(let j=0;j<=n-i;j++){const s=i/n,r=j/n,q=1-s-r;const x=q*W[3*a]+s*W[3*b]+r*W[3*c],y=q*W[3*a+1]+s*W[3*b+1]+r*W[3*c+1],z=q*W[3*a+2]+s*W[3*b+2]+r*W[3*c+2];
   const u=q*uv.getX(a)+s*uv.getX(b)+r*uv.getX(c),vv=q*uv.getY(a)+s*uv.getY(b)+r*uv.getY(c);const tx=Math.min(px.w-1,Math.max(0,Math.floor((u%1)*px.w))),ty=Math.min(px.h-1,Math.max(0,Math.floor((tex.flipY?1-vv:vv)*px.h)));const k=4*(ty*px.w+tx);
   out.push(x,y,z,px.d[k],px.d[k+1],px.d[k+2])}}});
const f=new Float32Array(out);let s="";const b=new Uint8Array(f.buffer);for(let i=0;i<b.length;i+=0x8000)s+=String.fromCharCode.apply(null,b.subarray(i,i+0x8000));return btoa(s)})()`;
const MARK = { lips_stick: 1, lips_stick_lightness: 60, lips_stick_chroma: 80, lips_stick_hue: 150, lips_mouth_line: 0, lips_liner: 0, lips_white_roll: 0, lips_highlight: 0, lips_upper_shade: 0, lips_gloss: 0, lips_lines: 0, lips_shadow: 0, lips_painted_light: 0, lips_creases: 0, lips_wet_band: 0, lips_mottle: 0 };
// mouth_open_read.mjs's read of the skin
const SKIN = (h) => `(()=>{const o=headViewer2.ours;if(!o||o.name!==${JSON.stringify(h)}||!o.sliderBalls)return null;o.group.updateMatrixWorld(true);
const V=new THREE.Vector3(),mesh=o.group.children.find((m)=>m.isMesh&&m.geometry===o.geo)||o.group,a=o.geo.attributes.position,skin=[];for(let i=0;i<5852;i++){V.fromBufferAttribute(a,i).applyMatrix4(mesh.matrixWorld);skin.push(V.x,V.y,V.z)}return skin})()`;
// both heads built from the sliders, the eyes made and the page done loading
const READY = (h) => `(()=>{const v=window.headViewer2;return !!(v&&v.ours&&v.ours.name===${JSON.stringify(h)}&&v.ours.sliderBalls&&v.kotor&&(v.state.shape!=="sliders"||(v.slider.kit&&v.ours.slider))&&!document.body.classList.contains("loading"))})()`;
const FATAL = `(()=>{const f=document.getElementById("fatal");return f?f.innerText.replace(/\\n+/g,": "):null})()`;

async function chrome(port) {
  const profile = mkdtempSync(tmpdir() + "/pagereads");
  const proc = spawn("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", ["--headless=new", `--remote-debugging-port=${port}`, `--user-data-dir=${profile}`, "--no-first-run", "--mute-audio", ...(process.env.SHOOT_GPU ? ["--enable-unsafe-webgpu"] : ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"]), "--window-size=900,900", "about:blank"], { stdio: "ignore" });
  const close = () => { proc.kill("SIGKILL"); try { rmSync(profile, { recursive: true, force: true }); } catch {} };
  process.on("exit", close);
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
  await send("Emulation.setDeviceMetricsOverride", { width: 900, height: 900, deviceScaleFactor: 1, mobile: false });
  return { send, ev, close };
}

async function waitHead(page, h, ms) {
  for (let t = 0; t < ms / 50; t++) {
    let ok = false;
    try { const f = await page.ev(FATAL); if (f) return f; ok = await page.ev(READY(h)); } catch {}
    if (ok) return null;
    await sleep(50);
  }
  return `timed out after ${ms / 1000} s`;
}

async function worker(k, list) {
  const page = await chrome(9500 + Math.floor(Math.random() * 400) + k);
  for (const h of list) {
    const u = new URL(pageUrl); u.searchParams.set("head", h); u.searchParams.set("hair", "none");
    let why = null;
    for (let tries = 0; tries < 2; tries++) {
      await page.send("Page.navigate", { url: u.toString() });
      why = await waitHead(page, h, 60000);
      if (!why) break;
      console.log(`${h} did not load (${why}); loading the page again`);
    }
    if (why) throw new Error(`STOP: ${h} did not load: ${why}`);
    for (let i = 0; i < 4; i++) await page.ev(FRAME);
    // after each load the page fetches the lips' separation and poses the head again with it (mouth_open_read.mjs waited 0.8 s for it)
    await page.ev(`(async()=>{const u=new URL("/nose/data/mouth/lips_apart.json",location.href).href;for(let i=0;i<400&&!performance.getEntriesByName(u).length;i++)await new Promise(r=>setTimeout(r,10))})()`);
    await page.ev(FRAME);
    await page.ev(`(async()=>{for(let i=0;i<400&&!(window.HeadPaint&&HeadPaint.test.state.base);i++)await new Promise(r=>setTimeout(r,50));await HeadPaint.test.settle()})()`);
    const ids = await page.ev(`HeadPaint.test.ids()`);
    for (const [key, v] of Object.entries(MARK)) if (ids.includes(key)) await page.ev(`HeadPaint.test.set(${JSON.stringify(key)},${v})`);
    await page.ev(`HeadPaint.test.settle()`); await page.ev(FRAME); await sleep(200);
    const cover = Buffer.from(await page.ev(GRAB), "base64");
    const out = {};
    for (const s of SHAPES) {
      await page.ev(`headViewer2.hold(${JSON.stringify(s)},0)`);
      out[s] = await page.ev(SKIN(h));
      if (!out[s]) throw new Error(`STOP: no skin for ${h} in ${s}`);
    }
    writeFileSync(join(syncDir, h + ".json"), JSON.stringify(out));
    writeFileSync(join(coverDir, h + ".bin"), cover);
    console.log("read", h);
  }
  page.close();
}

const t0 = Date.now();
const shares = [...Array(JOBS)].map((_, k) => heads.filter((_, i) => i % JOBS === k));
try {
  await Promise.all(shares.map((list, k) => worker(k, list)));
} catch (e) {
  console.error(e.message);
  process.exit(1);
}
console.log(`${heads.length} heads read in ${((Date.now() - t0) / 1000).toFixed(1)} s by ${JOBS} pages`);
process.exit(0);
