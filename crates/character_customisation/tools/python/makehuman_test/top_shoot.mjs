// A copy of jaw_v4/shootn.mjs for the top of the face's test stack (port 8786).
// Shoots viewer 2 twice per job: our head and KOTOR's, same camera, once in the game's light and once with normals written as colour.
// A job's `pre`, when given, is page code run once the head is built, before the shots, such as a fitted mesh put in place of the
// slider build (`jaw_v4/fitjob.py`). Also writes the landmarks (eye centres, inner corners, nose tip) projected into the picture. SHOOT_GPU=1 runs Chrome on the real GPU, so viewer 2 has WebGPU and shows the live paint as it does for David. Usage: node shootn.mjs <jobs.json> <out dir>
import { spawn } from "node:child_process";
import { readFileSync, writeFileSync, mkdtempSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
const [jobsFile, out] = process.argv.slice(2);
const jobs = JSON.parse(readFileSync(jobsFile, "utf8"));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const WORKERS = Math.max(1, +(process.env.WORKERS || 4));
const basePort = +(process.env.CDP_PORT || 9400);
const CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const chromes = new Set();
const killAll = () => { for (const c of chromes) c.kill("SIGKILL"); };
process.on("exit", killAll);
for (const sig of ["SIGINT", "SIGTERM", "SIGHUP"]) process.on(sig, () => { killAll(); process.exit(130); });
// Resolves after the viewer has run a render and the browser has presented two frames, so a screenshot shows the change.
const FRAME = `(()=>{window.dispatchEvent(new Event("resize"));return new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>requestAnimationFrame(()=>requestAnimationFrame(r)))))})()`;
const queue = [...jobs];
async function worker(n) {
const port = basePort + n;
const chrome = spawn(CHROME, ["--headless=new", `--remote-debugging-port=${port}`, `--user-data-dir=${mkdtempSync(tmpdir() + "/v2shade")}`, "--no-first-run", "--mute-audio", ...(process.env.SHOOT_GPU ? ["--enable-unsafe-webgpu"] : ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"]), "--window-size=1100,900", "about:blank"], { stdio: "ignore" });
chromes.add(chrome);
let ws;
for (let i = 0; i < 150; i++) {
  try { const l = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json(); const p = l.find((x) => x.type === "page"); if (p) { ws = new WebSocket(p.webSocketDebuggerUrl); break; } } catch {}
  await sleep(100);
}
await new Promise((r) => ws.addEventListener("open", r));
let id = 0; const waits = {};
ws.addEventListener("message", (e) => { const m = JSON.parse(e.data); if (m.id && waits[m.id]) { waits[m.id](m); delete waits[m.id]; } });
const send = (method, params = {}) => new Promise((r) => { const i = ++id; waits[i] = r; ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (expr) => { const r = (await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true })).result; if (r?.exceptionDetails) console.error("page error:", r.exceptionDetails.exception?.description || r.exceptionDetails.text); return r?.result?.value; };
await send("Page.enable");
await send("Emulation.setDeviceMetricsOverride", { width: 1100, height: 900, deviceScaleFactor: 1, mobile: false });
const SETUP = `(()=>{const v=headViewer2;window.__keep=window.__keep||new Map();
const counts=(s)=>{const c=new Set();s.traverse(o=>{if(o.isMesh)c.add(o.geometry.attributes.position.count)});return c};const cO=counts(v.scene),cK=counts(v.sceneK);
const hair=new Set();for(const h of [v.ours&&v.ours.hair,v.ours&&v.ours.ourHair])if(h)h.traverse(o=>hair.add(o));
for(const s of [v.scene,v.sceneK]){const other=s===v.scene?cK:cO;let big=null;s.traverse(o=>{if(!o.isMesh||!o.visible||hair.has(o))return;o.geometry.computeBoundingBox();const b=o.geometry.boundingBox,n=o.geometry.attributes.position.count;if(b.max.y-b.min.y>0.5||other.has(n))return;if(!big||n>big.geometry.attributes.position.count)big=o});
 window.__keep.set(s,{big,mat:big.material,bg:s.background,hidden:[]});s.traverse(o=>{if(o.isMesh&&o!==big&&o.visible){o.visible=false;window.__keep.get(s).hidden.push(o)}})}
window.__pm=(C,R)=>new THREE.ShaderMaterial({uniforms:{C:{value:new THREE.Vector3(...C)},R:{value:R}},vertexShader:"varying vec3 w;void main(){vec4 p=modelMatrix*vec4(position,1.0);w=p.xyz;gl_Position=projectionMatrix*viewMatrix*p;}",fragmentShader:"uniform vec3 C;uniform float R;varying vec3 w;void main(){gl_FragColor=vec4(clamp((w-C)/R+0.5,0.0,1.0),1.0);}"});
window.__normals=(on)=>{for(const [s,k] of window.__keep){k.big.material=on==="clay"?(k.cm||(k.cm=new THREE.MeshStandardMaterial({color:0xd9b8a0,roughness:0.7,metalness:0}))):on==="pos"?(k.pm||(k.pm=window.__pm(window.__C,window.__R||0.08))):on==="albedo"?(k.am||(k.am=new THREE.MeshBasicMaterial({map:(Array.isArray(k.mat)?k.mat[0]:k.mat).map||null}))):on?(k.nm||(k.nm=new THREE.MeshNormalMaterial())):k.mat;s.background=on&&on!=="clay"?new THREE.Color(0,0,0):k.bg;for(const o of k.hidden)o.visible=(!on||on==="clay")&&k.showParts}};
return true})()`;
const MARKS = `(()=>{const v=headViewer2,o=v.ours;const p=o.eyes.geometry.attributes.position.array,h=p.length/6;const c=[[0,0,0],[0,0,0]];let inner=[null,null];
for(let s=0;s<2;s++){for(let i=s*h;i<(s+1)*h;i++)for(let k=0;k<3;k++)c[s][k]+=p[3*i+k]/h}
const mid=(c[0][0]+c[1][0])/2;
for(let s=0;s<2;s++){let best=1e9;for(let i=s*h;i<(s+1)*h;i++){const d=Math.abs(p[3*i]-mid);if(d<best&&p[3*i+2]>c[s][2]){best=d;inner[s]=[p[3*i],p[3*i+1],p[3*i+2]]}}}
let big=window.__keep.get(v.scene).big,q=big.geometry.attributes.position.array,tip=null;
for(let i=0;i<q.length/3;i++){if(Math.abs(q[3*i]-mid)<0.004&&q[3*i+1]<c[0][1]&&q[3*i+1]>c[0][1]-0.06&&(!tip||q[3*i+2]>tip[2]))tip=[q[3*i],q[3*i+1],q[3*i+2]]}
return {eyeL:c[0],eyeR:c[1],innerL:inner[0],innerR:inner[1],tip,mid}})()`;
const proj = (pts) => `(()=>{const c=headViewer2.camera;c.updateMatrixWorld();const cv=document.querySelector("canvas").getBoundingClientRect();const V=c.position.constructor;return ${JSON.stringify(pts)}.map(p=>{const v=new V(p[0],p[1],p[2]).project(c);return [(v.x+1)/2*cv.width,(1-v.y)/2*cv.height]})})()`;
for (let job; (job = queue.shift()); ) {
  if (job.skipIfExists && existsSync(`${out}/${job.skipIfExists}`)) continue;
  await send("Page.navigate", { url: job.url });
  let ok = false;
  for (let t = 0; t < 200 && !ok; t++) { await sleep(100); ok = await ev(`(()=>{const v=window.headViewer2;return !!(v&&v.slider.kit&&v.state.shape==="sliders"&&v.ours&&v.ours.slider&&v.kotor)})()`); }
  await ev(FRAME);
  if (!ok) { console.error("STOP: viewer 2 not ready for", job.url); continue; }
  if (job.pre) { await ev(job.pre); for (let t = 0; t < 10; t++) await ev(FRAME); }
  await ev(`(()=>{const st=document.createElement("style");st.textContent="*{visibility:hidden!important} canvas{visibility:visible!important}";document.head.appendChild(st)})()`);
  await ev(SETUP);
  if (process.env.DBG) console.error(JSON.stringify(await ev(`(()=>[...window.__keep].map(([s,k])=>[k.big&&k.big.geometry.attributes.position.count])) ()`)));
  const marks = await ev(MARKS);
  // POS_R widens the position shot's range (m, default 0.08) and POS_UP moves its centre up from 2 cm under the eyes, for the forehead
  marks.C = [marks.mid, (marks.eyeL[1] + marks.eyeR[1]) / 2 - 0.02 + +(process.env.POS_UP || 0), (marks.eyeL[2] + marks.eyeR[2]) / 2 + 0.01]; marks.R = +(process.env.POS_R || 0.08);
  await ev(`window.__C=${JSON.stringify(marks.C)};window.__R=${marks.R}`);
  // KVERTS=1 keeps KOTOR's face mesh in world space, to line the shots up with KOTOR's own vertices
  if (process.env.KVERTS) marks.kverts = await ev(`(()=>{const b=window.__keep.get(headViewer2.sceneK).big;b.updateMatrixWorld();const a=b.geometry.attributes.position,V=new THREE.Vector3(),o=[];for(let i=0;i<a.count;i++){V.fromBufferAttribute(a,i).applyMatrix4(b.matrixWorld);o.push([V.x,V.y,V.z])}return o})()`);
  const r = await ev(`(()=>{const c=document.querySelector("canvas").getBoundingClientRect();return [c.x,c.y,c.width,c.height]})()`);
  const clip = { x: r[0], y: r[1], width: r[2], height: r[3], scale: 1 };
  const meta = { marks, views: {} };
  for (const view of job.views) {
    await ev(view.js); await ev(FRAME);
    const names = ["eyeL", "eyeR", "innerL", "innerR", "tip"];
    meta.views[view.name] = Object.fromEntries((await ev(proj(names.map((n) => marks[n])))).map((p, i) => [names[i], p]));
    for (const [who, mode] of [["ours", "ours"], ["kotor", "original"]]) {
      if (who === "kotor" && !job.kotor) continue;
      await ev(`headViewer2.setCompare(${JSON.stringify(mode)})`);
      for (const [kind, on] of (job.kinds || [["light", false], ["normal", true], ["pos", '"pos"']])) {
        await ev(`(window.__keep.forEach(k=>k.showParts=${job.parts ? "true" : "false"}),window.__normals(${on}),${view.js})`); await ev(FRAME);
        const s = await send("Page.captureScreenshot", { format: "png", clip });
        writeFileSync(`${out}/${job.tag}_${who}_${view.name}_${kind}.png`, Buffer.from(s.result.data, "base64"));
      }
    }
    await ev(`window.__normals(false)`);
  }
  writeFileSync(`${out}/${job.tag}.json`, JSON.stringify(meta));
  console.log("done", job.tag);
}
ws.close(); chrome.kill(); chromes.delete(chrome);
}
await Promise.all(Array.from({ length: Math.min(WORKERS, jobs.length) }, (_, n) => worker(n)));
killAll();
