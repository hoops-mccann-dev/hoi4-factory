// node export.mjs <drawings folder> [name ...]: exports .excalidraw files to .svg with Excalidraw's own code in an installed
// headless Chromium (Playwright's). Nothing is uploaded. A name also takes its -phone version.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const lib = path.join(here, 'node_modules/@excalidraw/utils/dist/prod');
const [folder, ...names] = process.argv.slice(2);
const home = os.homedir();
const store = [process.env.PLAYWRIGHT_BROWSERS_PATH, path.join(home, 'AppData/Local/ms-playwright'), path.join(home, 'Library/Caches/ms-playwright'), path.join(home, '.cache/ms-playwright')].find((d) => d && fs.existsSync(d));
const shell = (dir) => {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) { const r = shell(p); if (r) return r; } else if (/^(chrome-)?headless.shell(\.exe)?$/.test(e.name)) return p;
  }
  return null;
};
const exe = shell(path.join(store, fs.readdirSync(store).filter((d) => d.startsWith('chromium_headless_shell')).sort().pop()));
const server = http.createServer((q, r) => {
  const u = decodeURIComponent(q.url);
  if (u === '/') { r.writeHead(200, { 'content-type': 'text/html' }); return r.end('<!doctype html><meta charset="utf-8"><script>window.process={env:{NODE_ENV:"production"}};window.EXCALIDRAW_ASSET_PATH="/"</script><script type="module">import*as x from "/index.js";window.x=x</script>'); }
  const f = path.join(lib, u);
  if (!fs.existsSync(f)) { r.writeHead(404); return r.end(); }
  r.writeHead(200, { 'content-type': f.endsWith('.js') ? 'text/javascript' : 'font/ttf' });
  return r.end(fs.readFileSync(f));
}).listen(0);
const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'blog-draw-'));
const chrome = spawn(exe, ['--remote-debugging-port=0', `--user-data-dir=${profile}`, 'about:blank'], { windowsHide: true });
const url = await new Promise((ok) => { let b = ''; chrome.stderr.on('data', (d) => { b += d; const m = b.match(/ws:\/\/\S+/); if (m) ok(m[0]); }); });
const socket = new WebSocket(url);
await new Promise((ok) => { socket.onopen = ok; });
let id = 0;
const waiting = new Map();
socket.onmessage = (e) => { const m = JSON.parse(e.data); if (waiting.has(m.id)) { waiting.get(m.id)(m.result || m); waiting.delete(m.id); } };
const call = (method, params = {}, sessionId) => new Promise((ok) => { waiting.set(++id, ok); socket.send(JSON.stringify({ id, method, params, sessionId })); });
const { targetId } = await call('Target.createTarget', { url: 'about:blank' });
const { sessionId } = await call('Target.attachToTarget', { targetId, flatten: true });
const run = async (expression) => {
  const r = await call('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }, sessionId);
  if (r.exceptionDetails) throw new Error(JSON.stringify(r.exceptionDetails).slice(0, 600));
  return r.result.value;
};
await call('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/` }, sessionId);
for (let i = 0; i < 100 && !(await run('!!window.x?.exportScene')); i++) await new Promise((ok) => setTimeout(ok, 100));
for (const f of fs.readdirSync(folder).filter((n) => n.endsWith('.excalidraw') && (!names.length || names.some((k) => n === `${k}.excalidraw` || n === `${k}-phone.excalidraw`)))) {
  const doc = fs.readFileSync(path.join(folder, f), 'utf8');
  const svg = await run(`(async()=>{const d=${doc};const v=await x.exportScene({type:'svg',data:{elements:d.elements,appState:{},files:d.files||{}},config:{padding:14,canvasBackgroundColor:d.appState.viewBackgroundColor}});return v.outerHTML})()`);
  fs.writeFileSync(path.join(folder, f.replace('.excalidraw', '.svg')), svg);
  console.log(`${f.replace('.excalidraw', '.svg')} ${Math.round(svg.length / 1024)} KB${/@font-face/.test(svg) ? '' : ' WITHOUT ITS FONT'}`);
}
const gone = new Promise((ok) => chrome.once('exit', ok));
await call('Browser.close');
await gone;
server.close();
for (let i = 0; i < 40; i++) { // Windows keeps the files for a moment
  try { fs.rmSync(profile, { recursive: true, force: true }); break; } catch { await new Promise((ok) => setTimeout(ok, 250)); }
}
process.exit(0);
