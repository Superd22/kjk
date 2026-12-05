// Shoots one set of the comparison catalog: for each head, KOTOR's head and ours from one viewer 2 page, with the same fixed camera.
// Read-only: it only loads the page in a headless Chrome, so David's viewer 2 on port 8765 can be shot as a reference.
// Usage: node shoot.mjs <set dir> <page URL> <head> ...
// Writes into <set dir>/<head>/:
//   views/<who>_<view>_<kind>.png   who is kotor or ours, view one of VIEWS, kind light (the game's light) or clay
//   sil/<who>_<view>.png            flat white silhouettes on black, front, left and top, with a near-orthographic camera
//   close/<who>_<part>_<kind>.png   close-ups per feature, framed on KOTOR's landmarks so every set shows the same frame
//   shot.json                       every camera's matrices, so later steps can draw world points on the pictures
// and <set dir>/builds/<head>.bin (the page's own build on our 4,750 vertices, as mhbuild.mjs writes it) and <set dir>/eyes/<head>.json
// (our eyeballs and eye mesh, as eyes_read.mjs writes them), for the standing readings.
// Every head has its hair off. Where KOTOR models hair or a cap (the heads with a bald reference, kotor_prep.py), the page cuts KOTOR's
// triangles that lie on the reference's filled skull and draws the filled skull in their place.
import { open, load, FRAME } from "./cdp.mjs";
import { writeFileSync, readFileSync, mkdirSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
const [setDir, pageUrl, ...heads] = process.argv.slice(2);
const KOTOR = join(dirname(setDir), "_kotor");
const TRIS = JSON.parse(readFileSync(join(KOTOR, "merged_tris.json"), "utf8"));
const SIZE = 800;
// One camera for every head and every set: 1 m from a fixed point of the world frame, 18 degrees of vertical field of view.
const TARGET = [0, 0.715, 0.03];
const VIEWS = { front: [0, 0], left: [90, 0], right: [-90, 0], three_left: [35, 0], three_right: [-35, 0], top: [0, 90], back: [180, 0] };
const SILS = ["front", "left", "top"];
mkdirSync(join(setDir, "builds"), { recursive: true });
mkdirSync(join(setDir, "eyes"), { recursive: true });

const SETUP = `(()=>{const v=headViewer2,o=v.ours;
const st=document.createElement("style");st.textContent="body *{visibility:hidden!important} canvas{visibility:visible!important;position:fixed!important;left:0!important;top:0!important;width:100vw!important;height:100vh!important;z-index:99999!important}";document.head.appendChild(st);
const cam=v.camera;window.__cam={fov:18,near:0.05,far:50};cam.updateProjectionMatrix=function(){this.fov=window.__cam.fov;this.near=window.__cam.near;this.far=window.__cam.far;THREE.PerspectiveCamera.prototype.updateProjectionMatrix.call(this)};
const hair=new Set();for(const h of [o.hair,o.ourHair,o.hairLayer])if(h&&h.isObject3D)h.traverse(x=>hair.add(x));
for(const x of hair)if(x.isMesh)x.visible=false;
window.__parts={kotor:[],ours:[]};
v.kotorGroup.traverse(x=>{if(x.isMesh&&x.visible)window.__parts.kotor.push({m:x,mat:x.material})});
o.group.traverse(x=>{if(x.isMesh&&x.visible&&!hair.has(x))window.__parts.ours.push({m:x,mat:x.material})});
window.__bg={K:v.sceneK.background,O:v.scene.background};
return {kotor:window.__parts.kotor.length,ours:window.__parts.ours.length,hair:hair.size}})()`;

// Cuts KOTOR's triangles that stand more than CUT_MM outside the bald reference's skin, or more than 10 mm from it on either side (its
// modelled hair or cap, and hair hanging past the reference's edge), and draws the reference's filled skull wherever a triangle was cut:
// every reference triangle above KOTOR's chin with a corner within 25 mm of a cut triangle, set 0.6 mm inside so
// KOTOR's own skin stays in front where the two meet. Nothing within 30 mm of KOTOR's ears is cut, since the ears stand out of the skull.
const CUT_MM = 1.5;
const BALD = (pos, real, tris, ear, chin) => `(()=>{const v=headViewer2,P=${JSON.stringify(pos)},R=${JSON.stringify(real)},T=${JSON.stringify(tris)},E=${JSON.stringify(ear)};
const nearEar=(x,y,z)=>Math.min(Math.hypot(x-E[0],y-E[1],z-E[2]),Math.hypot(x+E[0],y-E[1],z-E[2]))<0.03;
let ox=0,oy=0,oz=0;const n=P.length/3;for(let i=0;i<n;i++){ox+=P[3*i]/n;oy+=P[3*i+1]/n;oz+=P[3*i+2]/n}
const S=[],N=[];for(let t=0;t<T.length;t+=3){const a=T[t],b=T[t+1],c=T[t+2];const A=[P[3*a],P[3*a+1],P[3*a+2]],B=[P[3*b],P[3*b+1],P[3*b+2]],C=[P[3*c],P[3*c+1],P[3*c+2]];
 const u=[B[0]-A[0],B[1]-A[1],B[2]-A[2]],w=[C[0]-A[0],C[1]-A[1],C[2]-A[2]];let nx=u[1]*w[2]-u[2]*w[1],ny=u[2]*w[0]-u[0]*w[2],nz=u[0]*w[1]-u[1]*w[0];const l=Math.hypot(nx,ny,nz)||1;nx/=l;ny/=l;nz/=l;
 const cx=(A[0]+B[0]+C[0])/3,cy=(A[1]+B[1]+C[1])/3,cz=(A[2]+B[2]+C[2])/3;if((cx-ox)*nx+(cy-oy)*ny+(cz-oz)*nz<0){nx=-nx;ny=-ny;nz=-nz}
 const e=Math.max(Math.hypot(...u),Math.hypot(...w)),k=Math.max(1,Math.ceil(e/0.002));
 for(let i=0;i<=k;i++)for(let j=0;j<=k-i;j++){S.push(A[0]+u[0]*i/k+w[0]*j/k,A[1]+u[1]*i/k+w[1]*j/k,A[2]+u[2]*i/k+w[2]*j/k);N.push(nx,ny,nz)}}
const ns=S.length/3;const out=(x,y,z)=>{let b=1e9,j=0;for(let i=0;i<ns;i++){const dx=x-S[3*i],dy=y-S[3*i+1],dz=z-S[3*i+2],d=dx*dx+dy*dy+dz*dz;if(d<b){b=d;j=i}}return Math.sqrt(b)>0.01?1:(x-S[3*j])*N[3*j]+(y-S[3*j+1])*N[3*j+1]+(z-S[3*j+2])*N[3*j+2]};
const cut=[];let kept=0,gone=0;const V=new THREE.Vector3();
for(const {m} of window.__parts.kotor){m.updateMatrixWorld(true);const g=m.geometry,a=g.attributes.position,idx=g.index?g.index.array:Array.from({length:a.count},(_,i)=>i),keep=[];
 for(let t=0;t<idx.length;t+=3){let cx=0,cy=0,cz=0;for(let k=0;k<3;k++){V.fromBufferAttribute(a,idx[t+k]).applyMatrix4(m.matrixWorld);cx+=V.x/3;cy+=V.y/3;cz+=V.z/3}
  if(nearEar(cx,cy,cz)||out(cx,cy,cz)<${CUT_MM / 1000}){keep.push(idx[t],idx[t+1],idx[t+2]);kept++}else{cut.push(cx,cy,cz);gone++}}
 g.setIndex(keep)}
const fill=[];for(let t=0;t<T.length;t+=3){const a=T[t],b=T[t+1],c=T[t+2];if((P[3*a+1]+P[3*b+1]+P[3*c+1])/3<${chin})continue;
 let ok=false;for(const q of [a,b,c]){for(let i=0;i<cut.length&&!ok;i+=3){const dx=cut[i]-P[3*q],dy=cut[i+1]-P[3*q+1],dz=cut[i+2]-P[3*q+2];ok=dx*dx+dy*dy+dz*dz<0.025*0.025}}if(ok)fill.push(a,b,c)}
const g=new THREE.BufferGeometry();g.setAttribute("position",new THREE.Float32BufferAttribute(P,3));g.setIndex(fill);g.computeVertexNormals();
{const p=g.attributes.position,nm=g.attributes.normal;for(let i=0;i<p.count;i++){let nx=nm.getX(i),ny=nm.getY(i),nz=nm.getZ(i);if((p.getX(i)-ox)*nx+(p.getY(i)-oy)*ny+(p.getZ(i)-oz)*nz<0){nx=-nx;ny=-ny;nz=-nz}p.setXYZ(i,p.getX(i)-0.0006*nx,p.getY(i)-0.0006*ny,p.getZ(i)-0.0006*nz)}g.computeVertexNormals()}
const mesh=new THREE.Mesh(g,new THREE.MeshStandardMaterial({color:0xb9a597,roughness:0.85,metalness:0,side:THREE.DoubleSide}));mesh.frustumCulled=false;
v.sceneK.add(mesh);window.__parts.kotor.push({m:mesh,mat:mesh.material});return {kept,gone,fill:fill.length/3,samples:ns}})()`;

const MAT = `window.__mat=(kind)=>{const v=headViewer2;const clay=window.__clay||(window.__clay=new THREE.MeshStandardMaterial({color:0xd9b8a0,roughness:0.7,metalness:0,side:THREE.DoubleSide}));const flat=window.__flat||(window.__flat=new THREE.MeshBasicMaterial({color:0xffffff,side:THREE.DoubleSide}));
for(const who of ["kotor","ours"])for(const p of window.__parts[who])p.m.material=kind==="clay"?clay:kind==="flat"?flat:p.mat;
const bl=kind==="flat"?new THREE.Color(0):null;v.sceneK.background=bl||window.__bg.K;v.scene.background=bl||window.__bg.O;return 1}`;

// Puts the camera d metres from target c, turned yaw degrees round the head and raised pitch degrees, with a vertical field of view of fov
// degrees, and returns its matrices.
const CAM = (c, d, yaw, pitch, fov) => `(()=>{const cam=headViewer2.camera,a=${yaw}*Math.PI/180,b=${pitch}*Math.PI/180;window.__cam.fov=${fov};window.__cam.near=Math.max(0.01,${d}-1);window.__cam.far=${d}+1;
cam.up.set(0,1,0);if(Math.abs(${pitch})>=89)cam.up.set(0,0,1);
cam.position.set(${c[0]}+${d}*Math.sin(a)*Math.cos(b),${c[1]}+${d}*Math.sin(b),${c[2]}+${d}*Math.cos(a)*Math.cos(b));cam.lookAt(${c[0]},${c[1]},${c[2]});cam.updateProjectionMatrix();cam.updateMatrixWorld(true);
return {proj:cam.projectionMatrix.elements.slice(),view:cam.matrixWorldInverse.elements.slice()}})()`;

const READ = `(()=>{const v=headViewer2,o=v.ours,k=v.slider.kit;o.group.updateMatrixWorld(true);const V=new THREE.Vector3();
const build=Array.from(k.build(o.name,Float64Array.from(v.slider.values)));
let balls=null,eye=null;if(o.sliderBalls&&o.sliderEyes){const R=o.sliderEyes.matrixWorld;balls=o.sliderBalls.map((b)=>{V.set(b.c[0],b.c[1],b.c[2]).applyMatrix4(R);return {c:[V.x,V.y,V.z],r:b.r}});
const em=o.sliderEyes.children.find((m)=>m.isMesh),ea=em.geometry.attributes.position;eye=[];em.updateMatrixWorld(true);for(let i=0;i<ea.count;i++){V.fromBufferAttribute(ea,i).applyMatrix4(em.matrixWorld);eye.push(V.x,V.y,V.z)}}
return {build,balls,eye,gpu:!!navigator.gpu,state:v.state}})()`;

const page = await open(9600 + Math.floor(Math.random() * 300), SIZE, SIZE);
const notes = {};
for (const h of heads) {
  const u = new URL(pageUrl);
  u.searchParams.set("head", h);
  u.searchParams.set("hair", "none");
  const dir = join(setDir, h);
  for (const s of ["views", "sil", "close"]) mkdirSync(join(dir, s), { recursive: true });
  if (!(await load(page, u.toString()))) { console.error("STOP: the page did not build", h); notes[h] = "the page did not build this head"; continue; }
  const K = JSON.parse(readFileSync(join(KOTOR, `${h}.json`), "utf8"));
  const setup = await page.ev(SETUP);
  await page.ev(MAT);
  let bald = null;
  if (K.bald) bald = await page.ev(BALD(K.bald.pos, K.bald.real, TRIS, K.world.ear, (K.world["chin bottom"] || K.world["lip line"])[1]));
  const r = await page.ev(READ);
  writeFileSync(join(setDir, "builds", `${h}.bin`), Buffer.from(Float32Array.from(r.build).buffer));
  if (r.balls) writeFileSync(join(setDir, "eyes", `${h}.json`), JSON.stringify({ balls: r.balls, eye: r.eye }));
  const shot = { head: h, url: u.toString(), size: SIZE, setup, bald, gpu: r.gpu, state: r.state, cams: {} };
  const snap = async (file) => {
    await page.ev(FRAME);
    const s = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(join(dir, file), Buffer.from(s.result.data, "base64"));
  };
  const both = async (camJs, key, name) => {
    shot.cams[key] = await page.ev(camJs);
    for (const [who, mode] of [["kotor", "original"], ["ours", "ours"]]) {
      await page.ev(`headViewer2.setCompare(${JSON.stringify(mode)})`);
      for (const kind of name.kinds) { await page.ev(`window.__mat(${JSON.stringify(kind)})`); await snap(name.file(who, kind)); }
    }
  };
  for (const [view, [yaw, pitch]] of Object.entries(VIEWS))
    await both(CAM(TARGET, 1.0, yaw, pitch, 18), "view_" + view, { kinds: ["light", "clay"], file: (w, k) => `views/${w}_${view}_${k}.png` });
  // near-orthographic: 20 m away with the same 0.317 m of height at the target
  for (const view of SILS) {
    const [yaw, pitch] = VIEWS[view];
    await both(CAM(TARGET, 20.0, yaw, pitch, 2 * Math.atan(Math.tan(9 * Math.PI / 180) / 20) * 180 / Math.PI), "sil_" + view, { kinds: ["flat"], file: (w) => `sil/${w}_${view}.png` });
  }
  const W = K.world, eyes = W.eyes, mid = (a, b, t = 0.5) => a.map((x, i) => x + (b[i] - x) * t);
  const CLOSE = {
    eyes: [[0, eyes[1], eyes[2]], 0.36, 0, 0],
    eyes_three: [[0, eyes[1], eyes[2]], 0.36, 30, 0],
    nose: [mid(W["nose tip"], eyes, 0.35), 0.36, 0, 0],
    nose_profile: [mid(W["nose tip"], eyes, 0.35), 0.36, 90, 0],
    mouth: [W["lip line"], 0.3, 0, 0],
    mouth_profile: [W["lip line"], 0.3, 90, 0],
    jaw: [mid(W["lip line"], W["chin bottom"] || W["lip line"], 0.6).map((x, i) => (i === 2 ? x - 0.03 : x)), 0.5, 45, -10],
    ear: [W.ear, 0.32, 90, 0],
  };
  for (const [part, [c, d, yaw, pitch]] of Object.entries(CLOSE))
    await both(CAM(c, d, yaw, pitch, 18), "close_" + part, { kinds: ["light", "clay"], file: (w, k) => `close/${w}_${part}_${k}.png` });
  writeFileSync(join(dir, "shot.json"), JSON.stringify(shot));
  console.log("shot", h, JSON.stringify({ setup, bald, gpu: r.gpu }));
}
page.close();
process.exit(0);
