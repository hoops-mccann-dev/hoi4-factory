// Builds the public user documentation site (docs.hoi4factory.app): hand-written pages plus the public README of each tool, fetched from GitHub at build time.
import { readFileSync, writeFileSync, mkdirSync, rmSync, readdirSync, statSync, copyFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { Marked } from "marked";

const here = dirname(fileURLToPath(import.meta.url));
const dist = join(here, "dist");
const OWNER = "https://github.com/klimPaskov";
const SITE = "https://hoi4factory.app";
const GET = `${SITE}/#get-started`;
const TOP_GH = `${OWNER}/HOI4-Mod-Setup`;
const TRIPO = "https://studio.tripo3d.ai/?utm_source=creator_invite&utm_medium=linkcopy&utm_campaign=referral_landing_page&invite_code=WZ7AIS&uid=2251799817726814";
const MESHY = "https://www.meshy.ai/?utm_source=meshy&utm_medium=referral-program&utm_content=PDYWQV&share_type=invite-friends";

const pages = JSON.parse(readFileSync(join(here, "pages.json"), "utf8")).sort((a, b) => a.order - b.order);
function fail(msg) { console.error("BUILD FAILED: " + msg); process.exit(1); }

// Privacy gate: guarded words, hashed. Only digests are stored, so this file never contains the words.
const GUARD = new Set(JSON.parse(readFileSync(join(here, "guard-hashes.json"), "utf8")).hashes);
const sha = (s) => createHash("sha256").update(s).digest("hex");
function gate(label, text) {
  const hits = [];
  text.split(/\r?\n/).forEach((line, i) => {
    const l = line.toLowerCase();
    const words = l.split(/[^\p{L}\p{N}]+/u).filter(Boolean);
    const segs = l.split(/[\s"'`()\[\]<>,;@\\\/]+/).map((t) => t.replace(/[.:!?]+$/, "")).filter(Boolean);
    const cand = new Set([...words, ...segs]);
    for (let k = 0; k + 1 < words.length; k++) cand.add(words[k] + " " + words[k + 1]);
    for (const c of cand) if (GUARD.has(sha(c))) { hits.push(`${label}:${i + 1}`); break; }
  });
  return hits;
}

const esc = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const slugify = (s) => s.toLowerCase().replace(/<[^>]*>/g, "").replace(/[^\p{L}\p{N}\s-]/gu, "").trim().replace(/\s/g, "-");

const blank = (s) => s.replace(/[^\n]/g, "");
// Applies fn to the text outside fenced code blocks.
function outsideFences(md, fn) {
  return md.split(/(^```[\s\S]*?^```)/m).map((s, i) => (i % 2 ? s : fn(s))).join("");
}

async function fetchReadme(repo) {
  const headers = { Accept: "application/vnd.github.raw", "User-Agent": "hoi4-factory-docs-build", "X-GitHub-Api-Version": "2022-11-28" };
  if (process.env.GITHUB_TOKEN) headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
  const r = await fetch(`https://api.github.com/repos/klimPaskov/${repo}/readme`, { headers });
  if (!r.ok) fail(`README fetch for ${repo} answered ${r.status}`);
  const t = await r.text();
  if (t.trim().length < 500) fail(`README for ${repo} is empty or too short`);
  return t;
}

// Turns a README into the text this site renders. Removed blocks are blanked so line numbers stay those of the README.
function prepare(repo, md) {
  const abs = (u, kind) => `${kind === "img" ? "https://raw.githubusercontent.com" : "https://github.com"}/klimPaskov/${repo}/${kind === "img" ? "HEAD" : "blob/HEAD"}/${u.replace(/^\.?\//, "")}`;
  const isRel = (u) => !/^[a-z][a-z0-9+.-]*:/i.test(u) && !u.startsWith("#") && !u.startsWith("//") && u !== "";
  return outsideFences(md, (s) => {
    s = s.replace(/<!--[\s\S]*?-->/g, blank);
    // Centered header blocks: badge rows, the link row, the logo. The page has its own title and header box.
    s = s.replace(/<p align="center">[\s\S]*?<\/p>/g, (b) => (/shields\.io|app-icon|logo\.(png|webp|svg)/.test(b) || /^<p align="center">\s*(<a [^>]*>[^<]*<\/a>\s*[·|]?\s*)+<\/p>$/.test(b) ? blank(b) : b));
    s = s.replace(/<h1 align="center">[\s\S]*?<\/h1>/g, blank);
    s = s.replace(/^> \[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*$/gim, (_, k) => `> **${k[0] + k.slice(1).toLowerCase()}**\n>`);
    s = s.replace(/\b(src)="([^"]*)"/g, (m, a, u) => (isRel(u) ? `src="${abs(u, "img")}"` : m));
    s = s.replace(/\b(href)="([^"]*)"/g, (m, a, u) => (isRel(u) ? `href="${abs(u, "link")}"` : m));
    return s;
  });
}

function linkHost(h) { try { return new URL(h).hostname; } catch { return ""; } }
const referralReport = [];

function render(repo, md) {
  const seen = new Map();
  const toc = [];
  let mermaid = false;
  const m = new Marked({
    gfm: true,
    walkTokens(tok) {
      if (tok.type === "link" || tok.type === "image") {
        let h = tok.href || "";
        if (/^[a-z][a-z0-9+.-]*:/i.test(h) || h.startsWith("#") || h.startsWith("//") || !h) { /* absolute or anchor */ }
        else tok.href = tok.type === "image" ? `https://raw.githubusercontent.com/klimPaskov/${repo}/HEAD/${h.replace(/^\.?\//, "")}` : `${OWNER}/${repo}/blob/HEAD/${h.replace(/^\.?\//, "")}`;
      }
    },
    renderer: {
      heading({ tokens, depth }) {
        const text = this.parser.parseInline(tokens);
        let id = slugify(text);
        const n = seen.get(id) || 0; seen.set(id, n + 1);
        if (n) id += "-" + n;
        if (depth === 2) toc.push({ id, text });
        return `<h${depth} id="${id}">${text}</h${depth}>\n`;
      },
      code({ text, lang }) {
        if ((lang || "").trim() === "mermaid") { mermaid = true; return `<div class="mw"><pre class="mermaid">${esc(text)}</pre></div>\n`; }
        return `<pre><code${lang ? ` class="language-${esc(lang.trim())}"` : ""}>${esc(text)}</code></pre>\n`;
      },
    },
  });
  let html = m.parse(md);
  html = html.replace(/<table>/g, '<div class="tw"><table>').replace(/<\/table>/g, "</table></div>");
  // Referral links: plain Tripo and Meshy links get the maintainer's referral link, and any other one is reported.
  html = html.replace(/href="(https?:\/\/[^"]+)"/g, (mm, u) => {
    const raw = u.replace(/&amp;/g, "&");
    const host = linkHost(raw);
    if (/^studio\.tripo3d\.ai$/.test(host) && /^https:\/\/studio\.tripo3d\.ai\/?$/.test(raw)) return `href="${esc(TRIPO)}"`;
    if (/^(www\.)?meshy\.ai$/.test(host) && /^https:\/\/(www\.)?meshy\.ai\/?$/.test(raw)) return `href="${esc(MESHY)}"`;
    if (/(^|\.)(tripo3d\.ai|meshy\.ai|runpod\.io)$/.test(host) && !/invite_code=|utm_content=PDYWQV|[?&]ref=/.test(raw)) referralReport.push(`${repo}: ${raw}`);
    return mm;
  });
  return { html, toc, mermaid };
}

const CSS = `
:root{color-scheme:dark;--bg:#080c14;--surf:#101725;--line:#26344a;--fg:#e8edf6;--mut:#8a98ad;--acc:#5d89ff;--vio:#8666ff;--code:#0c1220;--tint:rgba(93,137,255,.14);--hh:60px}
*{box-sizing:border-box}html{scroll-padding-top:calc(var(--hh) + 1rem);-webkit-text-size-adjust:100%}
body{margin:0;background:var(--bg);color:var(--fg);font:16.5px/1.65 Inter,ui-sans-serif,system-ui,-apple-system,"Segoe UI",Roboto,"Helvetica Neue",Arial,sans-serif;min-height:100vh}
a{color:var(--acc)}a:focus-visible,summary:focus-visible{outline:2px solid var(--acc);outline-offset:2px;border-radius:6px}
header.top{position:sticky;top:0;z-index:20;height:var(--hh);background:color-mix(in srgb,var(--bg) 88%,transparent);backdrop-filter:blur(10px);border-bottom:1px solid var(--line);display:flex;align-items:center;gap:1rem;padding:0 1.25rem}
header.top .brand{display:flex;align-items:center;gap:.65rem;color:var(--fg);text-decoration:none;font-weight:700;letter-spacing:-.01em}
header.top .brand img{width:32px;height:32px;border-radius:8px}
header.top .brand span{color:var(--mut);font-weight:500}
header.top nav{margin-left:auto;display:flex;gap:.25rem}
header.top nav a{color:var(--mut);text-decoration:none;padding:.4rem .75rem;border-radius:8px;font-size:.95rem}
header.top nav a:hover{color:var(--fg);background:var(--surf)}
.shell{display:grid;grid-template-columns:290px minmax(0,1fr);background:linear-gradient(to right,var(--surf) 289px,var(--line) 289px,var(--line) 290px,transparent 290px)}
.side{position:sticky;top:var(--hh);height:calc(100vh - var(--hh));overflow:auto;padding:1rem .8rem 2rem;font-size:.92rem;align-self:start}
.side h2,.mnav h2{font-size:.72rem;text-transform:uppercase;letter-spacing:.08em;color:var(--mut);margin:1.2rem .5rem .35rem;font-weight:600}
.side h2:first-child,.mnav h2:first-of-type{margin-top:.2rem}
.navlist ul{list-style:none;margin:0;padding:0}
.navlist li a{display:block;padding:.3rem .6rem;border-radius:8px;color:var(--fg);text-decoration:none;border-left:3px solid transparent}
.navlist li a:hover{background:var(--tint)}
.navlist li a[aria-current]{background:var(--tint);border-left-color:var(--acc);color:var(--fg);font-weight:600;border-top-left-radius:2px;border-bottom-left-radius:2px}
.mnav{display:none}
main{min-width:0;padding:2.5rem 2rem 4rem}
.cols{display:grid;grid-template-columns:minmax(0,76ch) 14rem;gap:3rem;justify-content:center}
article{min-width:0}
.toc{position:sticky;top:calc(var(--hh) + 1.5rem);align-self:start;font-size:.86rem;max-height:calc(100vh - var(--hh) - 3rem);overflow:auto}
.toc h2{font-size:.72rem;text-transform:uppercase;letter-spacing:.08em;color:var(--mut);margin:0 0 .5rem;font-weight:600}
.toc ul{list-style:none;margin:0;padding:0;border-left:1px solid var(--line)}
.toc a{display:block;padding:.2rem .8rem;color:var(--mut);text-decoration:none}.toc a:hover{color:var(--fg)}
h1{line-height:1.2;font-size:2.1rem;letter-spacing:-.02em;margin:0 0 1rem}
h2{font-size:1.45rem;margin-top:2.2em;letter-spacing:-.01em}h3{font-size:1.15rem;margin-top:1.8em}h2,h3,h4{line-height:1.3}
code,pre{font:.88em ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;background:var(--code);border-radius:6px}
code{padding:.12em .35em;border:1px solid var(--line)}pre{padding:.9rem 1rem;overflow-x:auto;border:1px solid var(--line);border-radius:10px;line-height:1.5}pre code{padding:0;background:none;border:0}
.mw{position:relative;margin:1.2em 0}.mw pre{margin:0}
.mw::after{content:"";position:absolute;top:1px;bottom:1px;right:1px;width:2.5rem;background:linear-gradient(to right,transparent,var(--code));border-radius:0 10px 10px 0;pointer-events:none}
.mw.noscroll::after{display:none}
.mw.done pre{background:var(--surf)}.mw.done pre svg{display:block;margin:0 auto;width:100%;min-width:1000px;max-width:none!important;height:auto}
.mw pre.mermaid[data-processed]{padding:1.2rem 1rem}
.tw{overflow-x:auto;margin:1.2em 0;border:1px solid var(--line);border-radius:10px}table{border-collapse:collapse;font-size:.9rem;min-width:100%}
th,td{border-bottom:1px solid var(--line);border-right:1px solid var(--line);padding:.5rem .7rem;text-align:left;vertical-align:top}th{background:var(--surf)}tr:last-child td{border-bottom:0}th:last-child,td:last-child{border-right:0}
blockquote{margin:1em 0;padding:.1em 1em;border-left:3px solid var(--vio);color:var(--mut)}
.notice{border:1px solid var(--line);background:var(--surf);border-radius:10px;padding:.9rem 1.1rem}
li{margin:.2em 0}.lead{font-size:1.1rem;color:var(--mut);margin-top:-.4rem}.toolbox p{margin:.3rem 0}img{max-width:100%;height:auto;border-radius:8px}article h1+.notice{margin-bottom:1.4rem}
footer{margin-top:3.5rem;color:var(--mut);font-size:.85rem;border-top:1px solid var(--line);padding-top:1rem}
@media(max-width:1180px){.cols{grid-template-columns:minmax(0,76ch)}.toc{display:none}}
@media(max-width:860px){
 body{font-size:16px}
 .shell{display:block;background:none}.side{display:none}
 header.top{padding:0 .9rem}header.top .brand span{display:none}
 .mnav{display:block;margin:.8rem .9rem 0;border:1px solid var(--line);border-radius:10px;background:var(--surf)}
 .mnav summary{cursor:pointer;padding:.7rem 1rem;font-weight:600;list-style:none}.mnav summary::-webkit-details-marker{display:none}
 .mnav summary::after{content:"+";float:right;color:var(--mut)}.mnav[open] summary::after{content:"\\2212"}
 .mnav .navlist{padding:0 .6rem 1rem;max-height:60vh;overflow:auto;font-size:.95rem}
 main{padding:1.2rem .9rem 3rem}h1{font-size:1.7rem}
}`;

function sections() {
  const order = [];
  for (const p of pages) { let s = order.find((x) => x.name === p.section); if (!s) order.push((s = { name: p.section, items: [] })); s.items.push(p); }
  return order;
}
function navList(current) {
  return `<div class="navlist">` + sections().map((s) => `<h2>${esc(s.name)}</h2><ul>` + s.items.map((p) => `<li><a href="/${p.slug}/"${p.slug === current ? ' aria-current="page"' : ""}>${esc(p.title)}</a></li>`).join("") + "</ul>").join("") + `</div>`;
}
const MERMAID_JS = `<script src="/mermaid.min.js"></script><script>
(function(){if(!window.mermaid)return;var dark=true;
mermaid.initialize({startOnLoad:false,theme:dark?"dark":"default",securityLevel:"strict",flowchart:{htmlLabels:true,curve:"basis"},
themeVariables:dark?{background:"#101725",primaryColor:"#101725",primaryTextColor:"#e8edf6",primaryBorderColor:"#5d89ff",lineColor:"#8a98ad",secondaryColor:"#1a2438",tertiaryColor:"#0c1220",clusterBkg:"#0c1220",clusterBorder:"#26344a",edgeLabelBackground:"#080c14",fontFamily:"Inter,system-ui,sans-serif"}:{fontFamily:"Inter,system-ui,sans-serif"}});
mermaid.run({querySelector:"pre.mermaid"}).then(function(){document.querySelectorAll(".mw").forEach(function(e){e.classList.add("done");var p=e.firstChild;if(p.scrollWidth<=p.clientWidth+1)e.classList.add("noscroll")})}).catch(function(){});})();
</script>`;
function layout({ title, current, body, toc = [], mermaid = false }) {
  const tocHtml = toc.length > 1 ? `<aside class="toc" aria-label="On this page"><h2>On this page</h2><ul>${toc.map((t) => `<li><a href="#${t.id}">${t.text}</a></li>`).join("")}</ul></aside>` : "";
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="color-scheme" content="dark light"><title>${esc(title)}</title><link rel="icon" href="/brand-mark.png"><style>${CSS}</style></head><body>
<header class="top"><a class="brand" href="/"><img src="/brand-mark.png" alt="" width="32" height="32">HOI4 Factory <span>docs</span></a><nav aria-label="Site"><a href="${SITE}">Home</a><a href="${TOP_GH}">GitHub</a></nav></header>
<details class="mnav"><summary>Contents</summary>${navList(current)}</details>
<div class="shell"><aside class="side" aria-label="Documentation">${navList(current)}</aside><main><div class="cols"><div><article>${body}</article><footer>HOI4 Factory is free and open source. Start at <a href="${SITE}">hoi4factory.app</a>.</footer></div>${tocHtml}</div></main></div>${mermaid ? MERMAID_JS : ""}</body></html>`;
}


// ---- pages
const staticPages = {
  "getting-started": {
    lead: "Install HOI4 Agentic Setup, open it on your mod, and start working with your AI agent.",
    body: `<p>HOI4 Agentic Setup prepares a new or existing Hearts of Iron IV mod for AI-assisted development. It gives your coding client project instructions, skills, subagents, the HOI4 tools and an offline wiki. The app is free.</p>
<h2 id="before-you-start">Before you start</h2>
<p>Install what Setup cannot install for you:</p>
<ul>
<li><strong>Git.</strong> On Windows use <a href="https://git-scm.com/download/win">Git for Windows</a>, which also gives the project hooks their <code>sh</code>.</li>
<li><strong>A coding client</strong>, such as Claude Code or Codex, signed in to its own account. Setup and the tools are free, but most clients need a paid plan or API credit with their vendor.</li>
<li><strong>Python.</strong> On Windows from <a href="https://www.python.org/downloads/windows/">python.org</a>. On macOS from python.org or with <code>xcode-select --install</code>. On Linux the system <code>python3</code>.</li>
<li><strong>Linux only:</strong> Node.js 22.19 or newer (or 24) from your package manager, at <code>/usr/bin/node</code>.</li>
<li><strong>For the 3D models workflow:</strong> Python 3.11, 3.12 or 3.13, on every system.</li>
</ul>
<h2 id="download">Download</h2>
<p>Download HOI4 Agentic Setup from <a href="${GET}">hoi4factory.app</a>, or take a build from the <a href="${OWNER}/HOI4-Mod-Setup/releases/latest">latest release</a>.</p>
<ul>
<li>Windows: the <code>.exe</code> installer.</li>
<li>Mac: the Apple silicon <code>.dmg</code> or the Intel <code>.dmg</code>. HOI4 Agent Tools and the 3D workflow need Apple silicon.</li>
<li>Linux: the AppImage or the Debian package.</li>
</ul>
<h2 id="first-run-windows">First run on Windows</h2>
<p>The builds are free and not signed with a paid certificate, so Windows shows a warning the first time. This is expected and does not mean the file is damaged.</p>
<ol>
<li>Double-click <code>HOI4-Mod-Setup-windows-x64-setup.exe</code> in your Downloads folder.</li>
<li>In the blue <strong>Windows protected your PC</strong> window, click <strong>More info</strong>. Do not click <strong>Don't run</strong>.</li>
<li>Check that the file name is the installer you downloaded.</li>
<li>Click <strong>Run anyway</strong>.</li>
<li>Answer the user account control question with <strong>Yes</strong> and finish the installer.</li>
</ol>
<p>If your browser stops the download first, open its downloads list and choose <strong>Keep</strong> (or <strong>Keep anyway</strong>) for the installer, then continue with step 1. Windows remembers your choice for that file.</p>
<h2 id="first-run-macos">First run on macOS</h2>
<p>macOS also warns the first time, for the same reason. Open the downloaded <code>.dmg</code> and drag the app onto the <strong>Applications</strong> shortcut beside it. Then open the app from <strong>Applications</strong>. When macOS says it cannot verify the app, click <strong>Done</strong> and do not click <strong>Move to Trash</strong>. Then:</p>
<ol>
<li>Open <strong>System Settings</strong>, then <strong>Privacy &amp; Security</strong>.</li>
<li>Scroll down to <strong>Security</strong>, where a line says the app was blocked, and click <strong>Open Anyway</strong>.</li>
<li>Enter your Mac password or use Touch ID, then click <strong>Open Anyway</strong> once more in the dialog that follows.</li>
</ol>
<p>When Setup first prepares a project, macOS asks whether the app may access files in your <strong>Documents</strong> folder. Click <strong>Allow</strong>, because Hearts of Iron IV keeps its mod folder there.</p>
<h2 id="first-run-linux">First run on Linux</h2>
<p>Linux shows no warning. You need a graphical desktop and Node.js 22.19 or newer (or 24) at <code>/usr/bin/node</code>. For the AppImage, mark the downloaded file executable and open it:</p>
<pre><code>chmod +x ~/Downloads/HOI4-Mod-Setup-linux-x64.AppImage
~/Downloads/HOI4-Mod-Setup-linux-x64.AppImage</code></pre>
<p>For the Debian package, install it with your package manager so the runtime dependencies come along, then open <strong>HOI4 Agentic Setup</strong> from the application menu:</p>
<pre><code>sudo apt install ~/Downloads/HOI4-Mod-Setup-linux-x64.deb</code></pre>
<p>The <a href="${OWNER}/HOI4-Mod-Setup/blob/HEAD/docs/LINUX.md">Linux guide</a> covers missing FUSE, Steam and mod locations, and API keys.</p>
<h2 id="set-up-your-mod">Set up your mod</h2>
<ol>
<li>Open HOI4 Agentic Setup and choose <strong>Create new mod</strong> or <strong>Import existing mod</strong>. Importing only reads the folder, and your mod's content is kept as it is.</li>
<li>Pick your mod folder when the app asks for it.</li>
<li>Pick the coding client you will use as the primary one, and any others. Each gets its own native package.</li>
<li>Follow the steps. A setup assistant fills in your mod's details and suggests components. The free model needs no account, and every step can be checked and changed before anything is written.</li>
<li>Review the list of changes and let Setup apply them. It downloads only what you select and checks every file first.</li>
</ol>
<h2 id="work-with-the-agent">Work with the agent</h2>
<p>When Setup is done, open your coding client in the prepared mod folder. For Claude Code and Codex, <strong>Open project terminal</strong> in Setup opens a terminal there, and you run <code>claude</code> or <code>codex</code> yourself. Other clients show the project path for you to open. Then ask the agent for what you want, such as a new focus tree, an event chain or a localisation pass. The kit's <a href="${OWNER}/Agentic-HOI4-Modding/blob/main/docs/first-run.md">first-run guide</a> shows how to check that your agent works.</p>
<p>The other pages describe each tool in detail.</p>`,
  },
};

// ---- build
const built = [];
const skipped = [];
let gateFailed = 0;
for (const p of pages) {
  let body, toc = [], mermaid = false;
  if (p.kind === "static") {
    const s = staticPages[p.slug];
    const hits = gate(p.slug, s.body);
    if (hits.length) { console.error(`PRIVACY GATE: ${hits.join(", ")}`); gateFailed++; continue; }
    const r = { html: s.body };
    body = `<h1>${esc(p.title)}</h1><p class="lead">${esc(s.lead)}</p>${r.html}`;
    toc = [...s.body.matchAll(/<h2 id="([^"]+)">([^<]*)<\/h2>/g)].map((x) => ({ id: x[1], text: x[2] }));
  } else {
    const prepared = prepare(p.repo, await fetchReadme(p.repo));
    const hits = gate(`${p.repo} README`, prepared);
    if (hits.length) { console.error(`PRIVACY GATE: page "${p.title}" left out, ${hits.join(", ")}`); skipped.push({ p, hits }); continue; }
    const r = render(p.repo, prepared);
    toc = r.toc; mermaid = r.mermaid;
    body = `<h1>${esc(p.title)}</h1><div class="notice toolbox"><p>${esc(p.blurb)}</p><p><a href="${OWNER}/${p.repo}/releases/latest">Latest release</a> · <a href="${OWNER}/${p.repo}">GitHub</a></p></div>${r.html}`;
  }
  p.body = body; p.toc = toc; p.mermaid = mermaid;
  built.push(p);
}
if (gateFailed) fail("a hand-written page tripped the privacy gate");
if (!built.length) fail("no pages were built");
pages.length = 0; pages.push(...built);

rmSync(dist, { recursive: true, force: true });
mkdirSync(dist, { recursive: true });
copyFileSync(join(here, "brand-mark.png"), join(dist, "brand-mark.png"));
copyFileSync(join(here, "node_modules", "mermaid", "dist", "mermaid.min.js"), join(dist, "mermaid.min.js"));
for (const p of pages) {
  mkdirSync(join(dist, p.slug), { recursive: true });
  writeFileSync(join(dist, p.slug, "index.html"), layout({ title: `${p.title} · HOI4 Factory docs`, current: p.slug, body: p.body, toc: p.toc, mermaid: p.mermaid }));
}

const toolPages = pages.filter((p) => p.kind === "readme");
const startLink = pages.find((p) => p.slug === "getting-started") ? `<a href="/getting-started/">Getting started</a>` : "Getting started";
const landing = `<h1>HOI4 Factory documentation</h1>
<p class="notice">HOI4 Factory is a free and open-source set of tools that lets you make Hearts of Iron IV mods together with an AI agent. This site is the user documentation for those tools.</p>
<h2 id="what-the-tools-are">What the tools are</h2>
<p>You pick a coding client such as Claude Code or Codex. HOI4 Agentic Setup prepares your mod for it, and the other tools give the agent the HOI4 knowledge and abilities it lacks on its own.</p>
<ul>${toolPages.map((p) => `<li><a href="/${p.slug}/"><strong>${esc(p.title)}</strong></a>. ${esc(p.blurb)}</li>`).join("")}</ul>
<h2 id="where-to-start">Where to start</h2>
<ol>
<li>Go to <a href="${SITE}">hoi4factory.app</a>, the official starting point, and download HOI4 Agentic Setup from its <a href="${GET}">get started</a> section.</li>
<li>Read ${startLink} to install it, get past the first-run warning on your system, and set up your mod.</li>
<li>Open your coding client in the prepared mod folder and ask the agent for what you want to build.</li>
</ol>
<p>HOI4 Agentic Setup installs the other tools for you, so you only need their pages when you want to know what one of them does.</p>`;
writeFileSync(join(dist, "index.html"), layout({ title: "HOI4 Factory documentation", current: "", body: landing, toc: [{ id: "what-the-tools-are", text: "What the tools are" }, { id: "where-to-start", text: "Where to start" }] }));
writeFileSync(join(dist, "404.html"), layout({ title: "Page not found · HOI4 Factory docs", current: "", body: `<h1>Page not found</h1><p>This page does not exist. Try the <a href="/">documentation index</a>.</p>` }));

// guard the landing page and the rendered output once more
let outBad = 0;
for (const [n, t] of [["landing", landing]]) { const h = gate(n, t); if (h.length) { console.error("PRIVACY GATE: " + h.join(", ")); outBad++; } }
if (outBad) fail("landing page tripped the privacy gate");

// ---- link check
function walk(d) { return readdirSync(d).flatMap((n) => { const f = join(d, n); return statSync(f).isDirectory() ? walk(f) : [f]; }); }
const files = walk(dist).filter((f) => f.endsWith(".html"));
const ids = new Map();
for (const f of files) ids.set(f, new Set([...readFileSync(f, "utf8").matchAll(/\sid="([^"]+)"/g)].map((m) => m[1])));
let broken = 0, checked = 0;
const external = new Set();
for (const f of files) {
  const html = readFileSync(f, "utf8");
  for (const m of html.matchAll(/<(?:a|img)\s[^>]*(?:href|src)="([^"]*)"/g)) {
    const h = m[1].replace(/&amp;/g, "&");
    if (/^https?:/i.test(h)) { external.add(h); continue; }
    if (/^[a-z][a-z0-9+.-]*:/i.test(h)) continue;
    checked++;
    const [path, anchor] = h.split("#");
    let target = f;
    if (path) {
      if (!path.startsWith("/")) { console.error(`relative link in ${f}: ${h}`); broken++; continue; }
      target = join(dist, path, path.endsWith("/") ? "index.html" : "");
      try { if (statSync(target).isDirectory()) throw 0; } catch { console.error(`BROKEN ${f}: ${h}`); broken++; continue; }
    }
    if (anchor && !ids.get(target)?.has(anchor)) { console.error(`BROKEN anchor ${f}: ${h}`); broken++; }
  }
  if (/github\.com\/klimPaskov\/hoi4-factory\b/i.test(html)) { console.error(`FORBIDDEN link to the design repository in ${f}`); broken++; }
}
writeFileSync(join(here, "external-links.txt"), [...external].sort().join("\n") + "\n");
if (broken) fail(`${broken} broken internal link(s)`);
for (const r of referralReport) console.error(`REFERRAL: link without the referral parameters: ${r}`);
for (const s of skipped) console.error(`SKIPPED PAGE: ${s.p.title} (${s.hits.join(", ")})`);
const size = files.reduce((n, f) => n + statSync(f).size, 0);
console.log(`OK: ${pages.length} pages + index + 404, ${checked} internal links checked, ${external.size} external links listed, ${(size / 1024).toFixed(0)} KiB html, ${skipped.length} page(s) left out`);
