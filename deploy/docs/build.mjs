// Builds the public documentation site (docs.hoi4factory.app) from an explicit allowlist of docs/ pages.
import { readFileSync, writeFileSync, mkdirSync, rmSync, existsSync, readdirSync, statSync } from "node:fs";
import { dirname, join, posix, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { Marked } from "marked";

const here = dirname(fileURLToPath(import.meta.url));
const repo = resolve(here, "..", "..");
const dist = join(here, "dist");
const GH = "https://github.com/klimPaskov/hoi4-factory";
const SITE = "https://hoi4factory.app";

const pages = JSON.parse(readFileSync(join(here, "pages.json"), "utf8")).sort((a, b) => a.order - b.order);
for (const p of pages) p.slug = posix.basename(p.source, ".md").toLowerCase();
const slugs = new Set();
for (const p of pages) { if (slugs.has(p.slug)) fail(`duplicate slug ${p.slug}`); slugs.add(p.slug); }
const bySource = new Map(pages.map((p) => [p.source, p]));

function fail(msg) { console.error("BUILD FAILED: " + msg); process.exit(1); }

// Privacy gate. The two neutralised strings are the project's own public GitHub URL and file names
// ending in "-state.md", which would otherwise match the klimp and STATE.md patterns.
const GATE = /C:\\Users|\/Users\/|klimp|\.work\/|coordinator-notes|OWNER-PREFERENCES|STATE\.md|ZIN\b|Chaos ?Redux|Zinterra|@gmail/i;
function gate(p, text) {
  const lines = text.split(/\r?\n/);
  let bad = 0;
  lines.forEach((line, i) => {
    const l = line.replace(/github\.com\/klimPaskov\//g, "github.com/OWNER/").replace(/-state\.md/g, "-doc.md");
    const m = GATE.exec(l);
    if (m) { console.error(`PRIVACY GATE: ${p.source}:${i + 1}: "${m[0]}"`); bad++; }
  });
  return bad;
}

const esc = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const slugify = (s) => s.toLowerCase().replace(/<[^>]*>/g, "").replace(/[^\p{L}\p{N}\s-]/gu, "").trim().replace(/\s/g, "-");

function stripComments(md) {
  const parts = md.split(/(^```[\s\S]*?^```)/m);
  return parts.map((s, i) => (i % 2 ? s : s.replace(/<!--[\s\S]*?-->/g, ""))).join("");
}

function render(p, md) {
  const dir = posix.dirname(p.source);
  const seen = new Map();
  const m = new Marked({
    gfm: true,
    walkTokens(tok) {
      if (tok.type !== "link") return;
      const h = tok.href || "";
      if (/^[a-z][a-z0-9+.-]*:/i.test(h) || h.startsWith("#") || h.startsWith("//")) return;
      const [path, anchor] = h.split("#");
      if (!path) return;
      const target = posix.normalize(posix.join(dir, path));
      const hit = bySource.get(target);
      if (hit) tok.href = `/${hit.slug}/` + (anchor ? "#" + anchor : "");
      else if (!target.startsWith("..")) tok.href = `${GH}/blob/main/${target}`;
      else tok.href = GH;
    },
    renderer: {
      heading({ tokens, depth }) {
        const text = this.parser.parseInline(tokens);
        let id = slugify(text);
        const n = seen.get(id) || 0; seen.set(id, n + 1);
        if (n) id += "-" + n;
        return `<h${depth} id="${id}">${text}</h${depth}>\n`;
      },
    },
  });
  let html = m.parse(md);
  html = html.replace(/<table>/g, '<div class="tw"><table>').replace(/<\/table>/g, "</table></div>");
  return html;
}

const CSS = `
:root{--bg:#fff;--fg:#1c1f24;--mut:#5b6470;--line:#d9dde3;--acc:#1f5fbf;--code:#f3f5f8;--side:#f7f8fa}
@media(prefers-color-scheme:dark){:root{--bg:#14171b;--fg:#e3e6ea;--mut:#9aa3ad;--line:#2d333b;--acc:#79a8f0;--code:#1d2127;--side:#181c21}}
*{box-sizing:border-box}html{scroll-padding-top:1rem}
body{margin:0;background:var(--bg);color:var(--fg);font:16px/1.6 system-ui,-apple-system,"Segoe UI",Roboto,"Helvetica Neue",Arial,sans-serif;display:flex;min-height:100vh}
nav{width:290px;flex:none;background:var(--side);border-right:1px solid var(--line);padding:1.2rem 1rem;position:sticky;top:0;height:100vh;overflow:auto;font-size:.9rem}
nav .brand{font-weight:700;font-size:1.05rem;display:block;margin-bottom:1rem;color:var(--fg);text-decoration:none}
nav h2{font-size:.72rem;text-transform:uppercase;letter-spacing:.06em;color:var(--mut);margin:1.1rem 0 .3rem}
nav ul{list-style:none;margin:0;padding:0}nav li a{display:block;padding:.2rem .5rem;border-radius:5px;color:var(--fg);text-decoration:none}
nav li a:hover{background:var(--code)}nav li a[aria-current]{background:var(--acc);color:var(--bg)}
main{flex:1;min-width:0;padding:2rem 2.5rem 4rem}
article{max-width:72ch;margin:0 auto}
a{color:var(--acc)}h1{line-height:1.2}h1,h2,h3,h4{margin-top:1.8em}h1:first-child{margin-top:0}
code,pre{font:.88em ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;background:var(--code);border-radius:4px}
code{padding:.1em .3em}pre{padding:.8rem 1rem;overflow:auto;border:1px solid var(--line)}pre code{padding:0;background:none}
.tw{overflow-x:auto;margin:1em 0}table{border-collapse:collapse;font-size:.9rem;min-width:100%}
th,td{border:1px solid var(--line);padding:.4rem .6rem;text-align:left;vertical-align:top}th{background:var(--code)}
blockquote{margin:1em 0;padding:.1em 1em;border-left:3px solid var(--line);color:var(--mut)}
.notice{border:1px solid var(--line);background:var(--code);border-radius:6px;padding:.8rem 1rem}
footer{max-width:72ch;margin:3rem auto 0;color:var(--mut);font-size:.85rem;border-top:1px solid var(--line);padding-top:1rem}
@media(max-width:800px){body{display:block}nav{width:auto;height:auto;position:static;border-right:0;border-bottom:1px solid var(--line)}main{padding:1.2rem}}
`;

function sections() {
  const order = [];
  for (const p of pages) { let s = order.find((x) => x.name === p.section); if (!s) order.push((s = { name: p.section, items: [] })); s.items.push(p); }
  return order;
}
function navHtml(current) {
  const parts = [`<a class="brand" href="/">HOI4 Factory docs</a>`];
  for (const s of sections()) {
    parts.push(`<h2>${esc(s.name)}</h2><ul>` + s.items.map((p) => `<li><a href="/${p.slug}/"${p.slug === current ? ' aria-current="page"' : ""}>${esc(p.title)}</a></li>`).join("") + "</ul>");
  }
  return parts.join("\n");
}
function layout({ title, current, body }) {
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="color-scheme" content="light dark"><title>${esc(title)}</title><style>${CSS}</style></head><body><nav aria-label="Documentation">${navHtml(current)}</nav><main><article>${body}</article><footer>HOI4 Factory is experimental and these are design documents, not a description of shipped behavior. <a href="${SITE}">hoi4factory.app</a> · <a href="${GH}">Source on GitHub</a></footer></main></body></html>`;
}

// ---- build
let bad = 0;
const sources = new Map();
for (const p of pages) {
  const file = join(repo, p.source);
  if (!existsSync(file)) fail(`allowlisted file missing: ${p.source}`);
  const text = readFileSync(file, "utf8");
  bad += gate(p, text);
  sources.set(p.source, text);
}
if (bad) fail(`${bad} privacy gate match(es). Remove the page from pages.json.`);

rmSync(dist, { recursive: true, force: true });
mkdirSync(dist, { recursive: true });
for (const p of pages) {
  const body = render(p, stripComments(sources.get(p.source)));
  mkdirSync(join(dist, p.slug), { recursive: true });
  writeFileSync(join(dist, p.slug, "index.html"), layout({ title: `${p.title} · HOI4 Factory docs`, current: p.slug, body }));
}

const landing = `<h1>HOI4 Factory documentation</h1>
<p class="notice">HOI4 Factory is an experimental, free and open-source hosted workspace for Hearts of Iron IV mods. It is in planning and preview, and the documents below are its design documents.</p>
<p>Visit <a href="${SITE}">hoi4factory.app</a> or read the source at <a href="${GH}">github.com/klimPaskov/hoi4-factory</a>.</p>
${sections().map((s) => `<h2>${esc(s.name)}</h2><ul>${s.items.map((p) => `<li><a href="/${p.slug}/">${esc(p.title)}</a></li>`).join("")}</ul>`).join("\n")}`;
writeFileSync(join(dist, "index.html"), layout({ title: "HOI4 Factory documentation", current: "", body: landing }));
writeFileSync(join(dist, "404.html"), layout({ title: "Page not found · HOI4 Factory docs", current: "", body: `<h1>Page not found</h1><p>This page does not exist. Try the <a href="/">documentation index</a>.</p>` }));

// ---- link check
function walk(d) { return readdirSync(d).flatMap((n) => { const f = join(d, n); return statSync(f).isDirectory() ? walk(f) : [f]; }); }
const files = walk(dist).filter((f) => f.endsWith(".html"));
const ids = new Map();
for (const f of files) ids.set(f, new Set([...readFileSync(f, "utf8").matchAll(/\sid="([^"]+)"/g)].map((m) => m[1])));
let broken = 0, checked = 0;
for (const f of files) {
  const html = readFileSync(f, "utf8");
  for (const m of html.matchAll(/<a\s[^>]*href="([^"]*)"/g)) {
    const h = m[1].replace(/&amp;/g, "&");
    if (/^[a-z][a-z0-9+.-]*:/i.test(h)) continue;
    checked++;
    const [path, anchor] = h.split("#");
    let target = f;
    if (path) {
      if (!path.startsWith("/")) { console.error(`relative link in ${f}: ${h}`); broken++; continue; }
      target = join(dist, path, path.endsWith("/") ? "index.html" : "");
      if (!existsSync(target) || statSync(target).isDirectory()) { console.error(`BROKEN ${f}: ${h}`); broken++; continue; }
    }
    if (anchor && !ids.get(target)?.has(anchor)) { console.error(`BROKEN anchor ${f}: ${h}`); broken++; }
  }
}
if (broken) fail(`${broken} broken internal link(s)`);
const size = files.reduce((n, f) => n + statSync(f).size, 0);
console.log(`OK: ${pages.length} pages + index + 404, ${checked} internal links checked, ${(size / 1024).toFixed(0)} KiB html`);
