// Loads the test page, switches the shape in place three times, and reports per switch how far our head moved and whether the error
// panel shows. Usage: node switch.mjs <url> <set>
import { open, load, sleep } from "/Users/david/perso/kjk/.claude/worktrees/free-fit-v2/crates/character_customisation/tools/python/compare_catalog/cdp.mjs";
const [url, set] = process.argv.slice(2);
const page = await open(9400 + Math.floor(Math.random() * 90), 1200, 800);
console.log("built", await load(page, url));
const snap = `Array.from(headViewer2.ours.pos.slice(0, 30000))`;
let prev = await page.ev(snap); const first = prev;
for (const s of [set, "old", null]) {
  const t0 = Date.now();
  await page.ev(`headViewer2.setFit(${JSON.stringify(s)})`);
  await sleep(1500);
  const now = await page.ev(snap);
  let m = 0; for (let i = 0; i < now.length; i += 3) m = Math.max(m, Math.hypot(now[i] - prev[i], now[i + 1] - prev[i + 1], now[i + 2] - prev[i + 2]));
  const r = await page.ev(`({fatal: document.getElementById("fatal") && document.getElementById("fatal").textContent, url: location.search})`);
  console.log(String(s), `${Date.now() - t0} ms`, `moved up to ${(m * 1000).toFixed(1)} mm`, JSON.stringify(r));
  if (s === null) { let z = 0; for (let i = 0; i < now.length; i++) z = Math.max(z, Math.abs(now[i] - first[i])); console.log("back to the start: differs by up to", (z * 1000).toFixed(2), "mm"); }
  prev = now;
}
page.close(); process.exit(0);
