// Reads a viewer 2 page's own builds for the scorecard, with no pictures: for each head, the build on our 4,750 vertices (<out>/builds/<head>.bin,
// as mhbuild.mjs writes it), the viewer's full mesh (<out>/builds/<head>.full.bin, full_tris.bin and full_parents.bin, as mhbuild.mjs FULL=1
// writes them) and our eyeballs (<out>/eyes/<head>.json, as eyes_read.mjs writes them). Read-only, so David's viewer 2 can be read.
// A head already read is skipped, so a run can be resumed.
// Usage: node read57.mjs <out dir> <page URL> [head ...]   (no heads: all 57)
import { open, load } from "./cdp.mjs";
import { writeFileSync, mkdirSync, existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
const [out, pageUrl, ...want] = process.argv.slice(2);
mkdirSync(join(out, "builds"), { recursive: true });
mkdirSync(join(out, "eyes"), { recursive: true });
const heads = want.length ? want : JSON.parse(readFileSync(new URL("./heads57.json", import.meta.url), "utf8"));
const READ = `(()=>{const v=headViewer2,o=v.ours,k=v.slider.kit;o.group.updateMatrixWorld(true);const V=new THREE.Vector3();
const build=Array.from(k.build(o.name,Float64Array.from(v.slider.values)));const extra=Array.from(k.extra()||[]);
let balls=null,eye=null;if(o.sliderBalls&&o.sliderEyes){const R=o.sliderEyes.matrixWorld;balls=o.sliderBalls.map((b)=>{V.set(b.c[0],b.c[1],b.c[2]).applyMatrix4(R);return {c:[V.x,V.y,V.z],r:b.r}});
const em=o.sliderEyes.children.find((m)=>m.isMesh),ea=em.geometry.attributes.position;eye=[];em.updateMatrixWorld(true);for(let i=0;i<ea.count;i++){V.fromBufferAttribute(ea,i).applyMatrix4(em.matrixWorld);eye.push(V.x,V.y,V.z)}}
return {build,extra,balls,eye}})()`;
const TRIS = `(()=>{const k=headViewer2.slider.kit,R=k.refine,done=new Set(R?Array.from(R.split):[]),out=[];for(let i=0;i<k.tris.length/3;i++){if(done.has(i))continue;out.push(k.tris[3*i],k.tris[3*i+1],k.tris[3*i+2])}if(R)out.push(...Array.from(R.tris));return out})()`;
// READ_JOBS pages (6 by default) read the heads at the same time, each in its own Chrome, each head on a fresh load as before
const jobs = Math.max(1, +(process.env.READ_JOBS || 6));
const port0 = 9300 + Math.floor(Math.random() * 150) * 4;
let n = 0;
await Promise.all(Array.from({ length: jobs }, (_, k) => readPart(heads.filter((_, i) => i % jobs === k), port0 + k)));
console.log(`read ${n} heads into ${out}`);
process.exit(0);
async function readPart(heads, port) {
if (!heads.length) return;
const page = await open(port, 1000, 1000);
for (const h of heads) {
  if (existsSync(join(out, "builds", `${h}.full.bin`)) && existsSync(join(out, "builds", "full_parents.bin"))) continue;
  const u = new URL(pageUrl);
  u.searchParams.set("head", h);
  u.searchParams.set("hair", "none");
  if (!(await load(page, u.toString()))) { console.error("STOP: the page did not build", h); continue; }
  const r = await page.ev(READ);
  if (!existsSync(join(out, "builds", "full_tris.bin"))) {
    writeFileSync(join(out, "builds", "full_tris.bin"), Buffer.from(Uint32Array.from(await page.ev(TRIS)).buffer));
    writeFileSync(join(out, "builds", "full_parents.bin"), Buffer.from(Uint32Array.from(await page.ev(`Array.from(headViewer2.slider.kit.refine?headViewer2.slider.kit.refine.parents:[])`)).buffer));
  }
  writeFileSync(join(out, "builds", `${h}.bin`), Buffer.from(Float32Array.from(r.build).buffer));
  if (r.balls) writeFileSync(join(out, "eyes", `${h}.json`), JSON.stringify({ balls: r.balls, eye: r.eye }));
  writeFileSync(join(out, "builds", `${h}.full.bin`), Buffer.from(Float32Array.from([...r.build, ...r.extra]).buffer));
  n++;
}
page.close();
}
