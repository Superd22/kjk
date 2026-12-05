// Loads test viewer pages headless and reports whether each built, whether the red error panel shows, and how many triangles of
// each head are drawn. Usage: node check.mjs <url> ...
import { open, load } from "/Users/david/perso/kjk/.claude/worktrees/free-fit-v2/crates/character_customisation/tools/python/compare_catalog/cdp.mjs";
const page = await open(9500 + Math.floor(Math.random() * 90), 1200, 800);
for (const url of process.argv.slice(2)) {
  const ok = await load(page, url);
  const r = await page.ev(`(()=>{const f=document.getElementById("fatal");const v=window.headViewer2;let ours=null,k=null;try{ours=v.ours.geo.index.count/3;k=v.kotorGroup.children.length}catch(e){}return {fatal:f?f.textContent:null,ours,k,state:v&&v.state&&{shape:v.state.shape,current:v.state.current}}})()`);
  console.log(ok ? "built" : "NOT BUILT", url, JSON.stringify(r));
}
page.close(); process.exit(0);
