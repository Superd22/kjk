// Drives the headless Chrome on port ${PORT}: node cdp.mjs <url|-> <expression file> <out dir>
// Navigates the first page to <url> (or keeps the page with "-"), evaluates the file's text as an async expression, and writes the
// result: every key of result.files (data URLs) to <out dir>/<key>, and the rest as <out dir>/result.json.
import fs from "node:fs";
const [url, exprFile, out] = process.argv.slice(2);
const list = await (await fetch(`http://127.0.0.1:${process.env.CDP_PORT||9276}/json/list`)).json();
const page = list.find((t) => t.type === "page");
if (!page) throw new Error("no page in the headless Chrome");
const ws = new WebSocket(page.webSocketDebuggerUrl);
let id = 0; const wait = new Map(); const logs = [];
ws.onmessage = (m) => { const d = JSON.parse(m.data); if (d.id && wait.has(d.id)) { wait.get(d.id)(d); wait.delete(d.id); } else if (d.method === "Runtime.bindingCalled" && d.params.name === "cdpShot") { onShot(d.params.payload); } else if (d.method === "Runtime.consoleAPICalled") logs.push(d.params.args.map((a) => a.value ?? a.description).join(" ")); else if (d.method === "Runtime.exceptionThrown") logs.push("EXC " + JSON.stringify(d.params.exceptionDetails).slice(0, 400)); };
await new Promise((r) => (ws.onopen = r));
const send = (method, params = {}) => new Promise((r) => { const i = ++id; wait.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
let shotDir = out;
async function onShot(name) { const r = await send("Page.captureScreenshot", { format: "png" }); fs.mkdirSync(shotDir, { recursive: true }); fs.writeFileSync(`${shotDir}/${name}`, Buffer.from(r.result.data, "base64")); await send("Runtime.evaluate", { expression: `window.__shotDone && window.__shotDone(${JSON.stringify(name)})` }); }
await send("Runtime.enable");
await send("Page.enable");
await send("Runtime.addBinding", { name: "cdpShot" });
await send("Runtime.evaluate", { expression: `window.shot = (n) => new Promise((r) => { window.__shotDone = () => r(n); window.cdpShot(n); });` });
if (url !== "-") { await send("Page.navigate", { url }); await new Promise((r) => setTimeout(r, 4000)); await send("Runtime.addBinding", { name: "cdpShot" }); await send("Runtime.evaluate", { expression: `window.shot = (n) => new Promise((r) => { window.__shotDone = () => r(n); window.cdpShot(n); });` }); }
const expr = fs.readFileSync(exprFile, "utf8");
const res = await send("Runtime.evaluate", { expression: `(async () => { ${expr} })()`, awaitPromise: true, returnByValue: true, timeout: 3600000 });
fs.mkdirSync(out, { recursive: true });
if (res.result.exceptionDetails) { console.error("ERROR", JSON.stringify(res.result.exceptionDetails).slice(0, 2000)); console.error(logs.slice(-20).join("\n")); process.exit(1); }
const v = res.result.result.value || {};
for (const [k, d] of Object.entries(v.files || {})) fs.writeFileSync(`${out}/${k}`, Buffer.from(d.split(",", 1 + 0)[0] && d.slice(d.indexOf(",") + 1), "base64"));
delete v.files;
fs.writeFileSync(`${out}/result.json`, JSON.stringify(v));
console.log(JSON.stringify(v).slice(0, 1500));
if (logs.length) console.error(logs.slice(-15).join("\n"));
ws.close();
