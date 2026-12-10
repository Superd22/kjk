// Shoots three-quarter close-ups of the test page, KOTOR's head beside ours, in viewer 2's own light, for each head and shape choice.
// CLAY=1 shows both heads without paint.
// Usage: SHOOT_GPU=1 node shoot.mjs <page URL without a query> <out dir> <yaw degrees> <distance m> <head,head,...> <choice> ...
// Writes <out dir>/<head>_<choice>.png. A choice is a fit set, or "sliders" for today's heads. A page that shows the error panel stops the run.
import { open, load, sleep, FRAME } from "../../compare_catalog/cdp.mjs";
import { writeFileSync, mkdirSync } from "node:fs";
const [base, out, yaw, dist, heads, ...choices] = process.argv.slice(2);
mkdirSync(out, { recursive: true });
const page = await open(9200 + Math.floor(Math.random() * 90), 1400, 800);
for (const h of heads.split(",")) for (const c of choices) {
  await load(page, `${base}?head=${h}&hair=none&compare=side${c === "sliders" ? "" : "&fit=" + c}`);
  const fatal = await page.ev(`(()=>{const f=document.getElementById("fatal");return f?f.textContent:null})()`);
  if (fatal) { console.error(`STOP: ${h} ${c}: ${fatal}`); process.exit(1); }
  if (process.env.CLAY === "1") await page.ev(`(()=>{const b=[...document.querySelectorAll("#skin-options button")].find((x)=>x.textContent.trim()==="No paint");if(b)b.click()})()`);
  await page.ev(`headViewer2.setCompare("side")`);
  await sleep(300);
  await page.ev(`headViewer2.closeUp(${+dist}, ${+yaw})`);
  await sleep(400);
  await page.ev(FRAME);
  const shot = await page.send("Page.captureScreenshot", { format: "png" });
  writeFileSync(`${out}/${h}_${c}.png`, Buffer.from(shot.result.data, "base64"));
  console.log("shot", h, c);
}
page.close(); process.exit(0);
