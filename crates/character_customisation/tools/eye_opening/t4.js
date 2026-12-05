eval(await (await fetch("http://127.0.0.1:8776/em.js?" + Date.now())).text());
const out = { files: {} };
for (const h of HEADS) { const m = await window.emShoot(h, { otex: true }); await new Promise((r) => setTimeout(r, 2500)); const m2 = await window.emShoot(h, { otex: true }); for (const [k, v] of Object.entries(m2.files)) if (k.includes("_ot_")) out.files[k] = v; }
return out;
