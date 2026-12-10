// Loads the test page once per shape choice, steps through every head, and reports any head whose build failed or that shows the red
// error panel. Usage: node check.mjs <page URL without a query> <choice> ...   (a choice is a fit set, or "sliders" for today's heads)
import { open, load, sleep } from "../../compare_catalog/cdp.mjs";
const [base, ...choices] = process.argv.slice(2);
const page = await open(9300 + Math.floor(Math.random() * 90), 1200, 800);
const state = `(()=>{const f=document.getElementById("fatal");const v=window.headViewer2;let n=null;try{n=v.ours.geo.index.count/3}catch(e){}return {fatal:f?f.textContent:null,tris:n,loading:document.body.classList.contains("loading"),current:v&&v.state&&v.state.current}})()`;
for (const c of choices) {
  const url = `${base}?head=pmhc04${c === "sliders" ? "" : "&fit=" + c}`;
  const built = await load(page, url);
  const names = await page.ev(`headViewer2.slider.kit.names`);
  const bad = [];
  for (const h of names) {
    await page.ev(`headViewer2.selectHead(${JSON.stringify(h)})`);
    let s;
    for (let t = 0; t < 200; t++) { await sleep(100); s = await page.ev(state); if (s.fatal || (!s.loading && s.current === h && s.tris)) break; }
    if (s.fatal || s.current !== h || !s.tris) bad.push(`${h}: ${s.fatal || JSON.stringify(s)}`);
  }
  console.log(c, built ? "built" : "NOT BUILT", `${names.length} heads, ${bad.length} failed`, bad.join("; "));
}
page.close(); process.exit(0);
