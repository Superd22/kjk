// Where each iris looks, KOTOR's against ours, in viewer 2's world (David, 2026-11-25: our eyes look up at the sky on pmhc04 and pmhc01).
// Usage: QUERY="&top=top14r" node gaze3d.mjs <out.json> <head> ...
// KOTOR's pupil is the darkest 2% of its eye texture inside the texture area of each eyeball's triangles, carried onto the eyeball mesh
// through the texture coordinates. Our iris is painted at the front of our eyeball, the texture point (0.25, 0.5) of the left eye and
// (0.75, 0.5) of the right one (viewer2.js, the eyeballs' texture layout). Each pupil is written with its eyeball's centre (the mean of the
// eyeball's vertices), so the iris's direction from the centre can be compared.
import { spawn } from "node:child_process";
import { writeFileSync, mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
const [out, ...heads] = process.argv.slice(2);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const port = +(process.env.CDP_PORT || 9490);
const chrome = spawn("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", ["--headless=new", `--remote-debugging-port=${port}`, `--user-data-dir=${mkdtempSync(tmpdir() + "/gaze3d")}`, "--no-first-run", "--mute-audio", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--window-size=800,800", "about:blank"], { stdio: "ignore" });
process.on("exit", () => chrome.kill("SIGKILL"));
let ws;
for (let i = 0; i < 150 && !ws; i++) { try { const l = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json(); const p = l.find((x) => x.type === "page" && x.url === "about:blank"); if (p) ws = new WebSocket(p.webSocketDebuggerUrl); } catch {} await sleep(100); }
if (ws.readyState !== 1) await new Promise((r) => ws.addEventListener("open", r));
let id = 0; const waits = {};
ws.addEventListener("message", (e) => { const m = JSON.parse(e.data); if (m.id && waits[m.id]) { waits[m.id](m); delete waits[m.id]; } });
const send = (method, params = {}) => new Promise((r) => { const i = ++id; waits[i] = r; ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (expr) => { const r = (await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true })).result; if (r?.exceptionDetails) console.error("page error:", r.exceptionDetails.exception?.description || r.exceptionDetails.text); return r?.result?.value; };
await send("Page.enable");
const PAGE = `(async()=>{
  const v=headViewer2, res={kotor:[],ours:[]};
  const world=(mesh,i)=>{const p=mesh.geometry.attributes.position;const q=new mesh.position.constructor(p.getX(i),p.getY(i),p.getZ(i));q.applyMatrix4(mesh.matrixWorld);return [q.x,q.y,q.z]};
  // the point of a mesh's triangles whose texture coordinates are uv, by barycentric interpolation
  const atUV=(mesh,tris,uv)=>{const g=mesh.geometry,U=g.attributes.uv,ix=g.index?g.index.array:null;
    for(const t of tris){const a=ix?ix[3*t]:3*t,b=ix?ix[3*t+1]:3*t+1,c=ix?ix[3*t+2]:3*t+2;
      const ax=U.getX(a),ay=U.getY(a),bx=U.getX(b),by=U.getY(b),cx=U.getX(c),cy=U.getY(c);
      const d=(bx-ax)*(cy-ay)-(cx-ax)*(by-ay); if(Math.abs(d)<1e-12)continue;
      const s=((uv[0]-ax)*(cy-ay)-(cx-ax)*(uv[1]-ay))/d, r=((bx-ax)*(uv[1]-ay)-(uv[0]-ax)*(by-ay))/d;
      if(s>=-1e-6&&r>=-1e-6&&s+r<=1+1e-6){const A=world(mesh,a),B=world(mesh,b),C=world(mesh,c);return A.map((x,k)=>x+s*(B[k]-x)+r*(C[k]-x))}}
    return null};
  const verts=(mesh,tris)=>{const ix=mesh.geometry.index?mesh.geometry.index.array:null,o=[];for(const t of tris)for(let k=0;k<3;k++)o.push(world(mesh,ix?ix[3*t+k]:3*t+k));return o};
  const mean=(P)=>P.reduce((s,p)=>s.map((x,k)=>x+p[k]),[0,0,0]).map((x)=>x/P.length);
  const pupilOf=(mesh,tris)=>{const tex=mesh.material.map,img=tex&&tex.image;if(!img)return null;
    let px,W,H; if(img.data){px=img.data;W=img.width;H=img.height}else{const cv=document.createElement('canvas');cv.width=img.width;cv.height=img.height;const cx=cv.getContext('2d');cx.drawImage(img,0,0);px=cx.getImageData(0,0,cv.width,cv.height).data;W=cv.width;H=cv.height}
    const U=mesh.geometry.attributes.uv, ix=mesh.geometry.index?mesh.geometry.index.array:null; let u0=1e9,u1=-1e9,v0=1e9,v1=-1e9;
    const tuv=tris.map((t)=>[0,1,2].map((k)=>{const i=ix?ix[3*t+k]:3*t+k;return [U.getX(i),U.getY(i)]}));
    for(const tr of tuv)for(const [a,b] of tr){u0=Math.min(u0,a);u1=Math.max(u1,a);v0=Math.min(v0,b);v1=Math.max(v1,b)}
    const inside=(u,w)=>tuv.some(([[ax,ay],[bx,by],[cx2,cy2]])=>{const d=(bx-ax)*(cy2-ay)-(cx2-ax)*(by-ay);if(Math.abs(d)<1e-12)return false;const s=((u-ax)*(cy2-ay)-(cx2-ax)*(w-ay))/d,r=((bx-ax)*(w-ay)-(u-ax)*(by-ay))/d;return s>=0&&r>=0&&s+r<=1});
    const S=[],flip=tex.flipY!==false&&!img.data;
    const step=Math.max(1,Math.floor(Math.sqrt((u1-u0)*W*(v1-v0)*H/40000)));
    for(let y=Math.floor(v0*H);y<=Math.ceil(v1*H);y+=step)for(let x=Math.floor(u0*W);x<=Math.ceil(u1*W);x+=step){const u=(x+0.5)/W,w=(y+0.5)/H;if(!inside(u,w))continue;
      const py=flip?Math.min(H-1,Math.max(0,H-1-y)):Math.min(H-1,Math.max(0,y)),q=4*(py*W+Math.min(W-1,Math.max(0,x)));S.push([px[q]+px[q+1]+px[q+2],u,w])}
    if(!S.length)return null; S.sort((a,b)=>a[0]-b[0]); const n=Math.max(3,Math.floor(S.length*0.02)); const uv=[0,0];for(let i=0;i<n;i++){uv[0]+=S[i][1]/n;uv[1]+=S[i][2]/n}
    const o={uv,pupil:atUV(mesh,tris,uv)};
    if(${JSON.stringify(!!process.env.GAZE_PICS)}){let c3=document.createElement('canvas');c3.width=W;c3.height=H;const g3=c3.getContext('2d');const id=g3.createImageData(W,H);id.data.set(px);g3.putImageData(id,0,0);
      const x0=Math.floor(u0*W),y0=flip?Math.floor(H-1-v1*H):Math.floor(v0*H),w_=Math.ceil((u1-u0)*W),h_=Math.ceil((v1-v0)*H);
      const c2=document.createElement('canvas');c2.width=w_;c2.height=h_;c2.getContext('2d').drawImage(c3,x0,y0,w_,h_,0,0,w_,h_);o.pic=c2.toDataURL();o.box=[x0,y0,w_,h_,W,H,flip]}
    return o};
  v.kotorGroup.updateMatrixWorld(true); v.scene.updateMatrixWorld(true);
  for(const mesh of v.kotorGroup.children){const et=mesh.userData.eyeTris;if(!et||!et.ball.size)continue;
    const img=mesh.material.map&&mesh.material.map.image; if(!img)continue;
    const cv=document.createElement('canvas');cv.width=img.width;cv.height=img.height;const cx=cv.getContext('2d');cx.drawImage(img,0,0);const px=cx.getImageData(0,0,cv.width,cv.height).data;
    const all=[...et.ball], cen=all.map((t)=>mean(verts(mesh,[t]))); const xs=cen.map((c)=>c[0]).sort((a,b)=>a-b), mid=(xs[0]+xs[xs.length-1])/2;
    for(const side of [1,-1]){const tris=all.filter((t,i)=>(cen[i][0]-mid)*side>0); if(!tris.length)continue;
      const U=mesh.geometry.attributes.uv, ix=mesh.geometry.index?mesh.geometry.index.array:null; let u0=1e9,u1=-1e9,v0=1e9,v1=-1e9;
      const tuv=tris.map((t)=>[0,1,2].map((k)=>{const i=ix?ix[3*t+k]:3*t+k;return [U.getX(i),U.getY(i)]}));
      for(const tr of tuv)for(const [a,b] of tr){u0=Math.min(u0,a);u1=Math.max(u1,a);v0=Math.min(v0,b);v1=Math.max(v1,b)}
      const inside=(u,w)=>tuv.some(([[ax,ay],[bx,by],[cx2,cy2]])=>{const d=(bx-ax)*(cy2-ay)-(cx2-ax)*(by-ay);if(Math.abs(d)<1e-12)return false;const s=((u-ax)*(cy2-ay)-(cx2-ax)*(w-ay))/d,r=((bx-ax)*(w-ay)-(u-ax)*(by-ay))/d;return s>=0&&r>=0&&s+r<=1});
      const S=[];const W=cv.width,H=cv.height,flip=mesh.material.map.flipY!==false;
      for(let y=Math.floor(v0*H);y<=Math.ceil(v1*H);y++)for(let x=Math.floor(u0*W);x<=Math.ceil(u1*W);x++){const u=(x+0.5)/W,w=(y+0.5)/H;if(!inside(u,w))continue;
        const py=flip?Math.min(H-1,Math.max(0,H-1-y)):Math.min(H-1,Math.max(0,y)),q=4*(py*W+Math.min(W-1,Math.max(0,x)));S.push([px[q]+px[q+1]+px[q+2],u,w])}
      if(!S.length)continue; S.sort((a,b)=>a[0]-b[0]); const n=Math.max(3,Math.floor(S.length*0.02)); const uv=[0,0];for(let i=0;i<n;i++){uv[0]+=S[i][1]/n;uv[1]+=S[i][2]/n}
      const ent={side,pupil:atUV(mesh,tris,uv),centre:mean(verts(mesh,tris)),uv,texels:S.length};
      if(${JSON.stringify(!!process.env.GAZE_PICS)}){const x0=Math.floor(u0*W),y0=flip?Math.floor(H-1-v1*H):Math.floor(v0*H),w_=Math.ceil((u1-u0)*W),h_=Math.ceil((v1-v0)*H);
        const c2=document.createElement('canvas');c2.width=w_;c2.height=h_;const g2=c2.getContext('2d');g2.drawImage(cv,x0,y0,w_,h_,0,0,w_,h_);
        const pxu=uv[0]*W-x0,pyv=(flip?H-1-uv[1]*H:uv[1]*H)-y0;g2.strokeStyle='red';g2.lineWidth=1;g2.beginPath();g2.arc(pxu,pyv,3,0,7);g2.stroke();ent.pic=c2.toDataURL();ent.box=[x0,y0,w_,h_,W,H,flip]}
      res.kotor.push(ent)}}
  v.scene.traverse((o)=>{if(!o.isMesh||!o.geometry.attributes.uv)return;const n=o.geometry.attributes.position.count,U=o.geometry.attributes.uv;
    if(!o.visible)return; const eye=o.material&&o.material.map&&String(o.material.map.image&&o.material.map.image.src||'').includes('eye');
    if(!eye)return; const T=o.geometry.index?o.geometry.index.count/3:n/3,tris=[...Array(T).keys()];
    const cen=tris.map((t)=>mean(verts(o,[t])));
    for(const side of [1,-1]){const tt=tris.filter((t,i)=>cen[i][0]*side>0); if(!tt.length)continue; const V=verts(o,tt), c=mean(V), r=V.reduce((s,p)=>s+Math.hypot(p[0]-c[0],p[1]-c[1],p[2]-c[2]),0)/V.length;
      const pp=pupilOf(o,tt); res.ours.push({side,centre:c,radius:r,...(pp||{}),front:atUV(o,tt,side>0?[0.25,0.5]:[0.75,0.5]),frontRight:atUV(o,tt,side>0?[0.75,0.5]:[0.25,0.5])})}});
  const GU=${process.env.GAZE_UV ? "__GU__" : "null"};
  if(GU){res.at={kotor:{},ours:{}};
    for(const mesh of v.kotorGroup.children){const et=mesh.userData.eyeTris;if(!et||!et.ball.size)continue;const all=[...et.ball],cen=all.map((t)=>mean(verts(mesh,[t])));const xs=cen.map((c)=>c[0]).sort((a,b)=>a-b),mid=(xs[0]+xs[xs.length-1])/2;
      for(const side of [1,-1]){const uv=GU.kotor&&GU.kotor[side];if(!uv)continue;res.at.kotor[side]=atUV(mesh,all.filter((t,i)=>(cen[i][0]-mid)*side>0),uv)}}
    v.scene.traverse((o)=>{if(!o.isMesh||!o.visible||!o.material||!o.material.map)return;const src=String(o.material.map.image&&o.material.map.image.src||'');if(!src.includes('eye'))return;
      const ix=o.geometry.index,T=ix?ix.count/3:o.geometry.attributes.position.count/3,tris=[...Array(T).keys()],cen=tris.map((t)=>mean(verts(o,[t])));
      for(const side of [1,-1]){const uv=GU.ours&&GU.ours[side];if(!uv)continue;res.at.ours[side]=atUV(o,tris.filter((t,i)=>cen[i][0]*side>0),uv)}})}
  return res})()`;
const res = {};
for (const head of heads) {
  await send("Page.navigate", { url: `http://127.0.0.1:8765/viewer2/index.html?head=${head}&hair=none${process.env.QUERY || ""}` });
  let ok = false;
  for (let t = 0; t < 300 && !ok; t++) { await sleep(100); ok = await ev(`(()=>{const v=window.headViewer2;return !!(v&&v.slider.kit&&v.state.shape==="sliders"&&v.ours&&v.kotor&&v.slider.head===${JSON.stringify(head)})})()`); }
  if (!ok) { console.error("STOP: viewer 2 did not build", head); continue; }
  await sleep(1500);
  const gu = process.env.GAZE_UV ? JSON.stringify(JSON.parse(readFileSync(process.env.GAZE_UV, "utf8"))[head] || {}) : "null";
  res[head] = await ev(PAGE.replace("__GU__", gu));
  console.log(head, JSON.stringify(res[head]).slice(0, 300));
}
writeFileSync(out, JSON.stringify(res));
process.exit(0);
