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

// Text-node fixes for fetched README output. Code, pre, kbd, script and style are left alone, and so are tags and entities.
const PROTECT = /<(pre|code|kbd|script|style)\b[\s\S]*?<\/\1>|<!--[\s\S]*?-->|<[^>]+>/gi;
function fixText(html) {
  let out = "", last = 0;
  const fix = (t) => t
    .replace(/(&(?:#\d+|#x[0-9a-f]+|[a-z][a-z0-9]*);)|;(\s*)(\p{L})?/giu, (m, ent, sp, ch) => (ent ? ent : `.${sp}${ch ? ch.toUpperCase() : ""}`))
    .replace(/\s*\u2014\s*/g, ", ")
    .replace(/(?<![\w\/.-])hoi4-imagegen(?![-\w\/])/g, "HOI4 Imagegen")
    .replace(/\bsubagents\b/g, "specialist agents").replace(/\bSubagents\b/g, "Specialist agents")
    .replace(/Agentic HOI4 Modding workflow/g, "Agentic HOI4 Modding kit")
    .replace(/(?<![\w\/.-])(?<!Agentic )(?<!Mod )Setup(?![-\w\/])/g, "HOI4 Agentic Setup")
    .replace(/Windows and macOS\. Slower/g, "Windows and Apple silicon Macs. Slower");
  for (const m of html.matchAll(PROTECT)) { out += fix(html.slice(last, m.index)) + m[0]; last = m.index + m[0].length; }
  return out + fix(html.slice(last));
}
// Build check: no visible text outside code may hold a semicolon or an em dash.
function visibleText(html) {
  return html.replace(/<(pre|code|kbd|script|style)\b[\s\S]*?<\/\1>/gi, " ").replace(/<!--[\s\S]*?-->/g, " ").replace(/<[^>]+>/g, " ").replace(/&(?:#\d+|#x[0-9a-f]+|[a-z][a-z0-9]*);/gi, (e) => (e === "&mdash;" ? "\u2014" : " "));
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
    // Live Tools runs on Apple silicon Macs only.
    s = s.replace(/(\| HOI4 Live Tools \(experimental\) \| Yes \| )Yes( \| No \|)/g, "$1Apple silicon$2");
    // The web edition lives at the site: point its temporary address there.
    s = s.replace(/\[((?:[^\]\\]|\\.)*)\]\(https?:\/\/klimpaskov\.github\.io\/[^)]*\)/gi, `[$1](${SITE}/setup/)`);
    s = s.replace(/<a [^>]*href="https?:\/\/klimpaskov\.github\.io\/[^"]*"[^>]*>([\s\S]*?)<\/a>/gi, "$1");
    // Centered header blocks: badge rows, the link row, the logo. The page has its own title and header box.
    s = s.replace(/<p align="center">[\s\S]*?<\/p>/g, (b) => (/shields\.io|app-icon|logo\.(png|webp|svg)/.test(b) || /^<p align="center">\s*(<a [^>]*>[^<]*<\/a>\s*[·|]?\s*)+<\/p>$/.test(b) ? blank(b) : b));
    s = s.replace(/<h1 align="center">[\s\S]*?<\/h1>/g, blank);
    // Any other centered paragraph that holds text is dropped, a centered picture is kept but not centered text.
    s = s.replace(/<p align="center">[\s\S]*?<\/p>/g, (b) => (/<img\b/.test(b) ? b.replace(' align="center"', "") : blank(b)));
    s = s.replace(/^> \[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*$/gim, (_, k) => `> **${k[0] + k.slice(1).toLowerCase()}**\n>`);
    s = s.replace(/ \(not verified, to be removed in [^)]*\)/g, "");
    s = s.replace(/\b(src)="([^"]*)"/g, (m, a, u) => (isRel(u) ? `src="${abs(u, "img")}"` : m));
    s = s.replace(/\b(href)="([^"]*)"/g, (m, a, u) => (isRel(u) ? `href="${abs(u, "link")}"` : m));
    // The Setup page's picture shows the app itself, not the old video poster.
    if (repo === "HOI4-Mod-Setup") s = s.replace(/<a [^>]*>\s*<img [^>]*setup-app-demo-thumbnail[^>]*>\s*<\/a>/g, '<img src="/img/setup-home.webp" alt="HOI4 Agentic Setup on its Start a mod project screen">');
    return s;
  });
}

async function latestTag(repo) {
  const headers = { Accept: "application/vnd.github+json", "User-Agent": "hoi4-factory-docs-build" };
  if (process.env.GITHUB_TOKEN) headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
  const r = await fetch(`https://api.github.com/repos/klimPaskov/${repo}/releases/latest`, { headers });
  return r.ok ? (await r.json()).tag_name || "" : "";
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
        const raw = this.parser.parseInline(tokens);
        const text = fixText(raw).replace(/\bLicence\b/g, "License");
        let id = slugify(raw);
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
  html = fixText(html);
  // A picture linked to its raw file is a zoom on GitHub. Link it to the folder that holds it instead.
  html = html.replace(/<a href="(https:\/\/github\.com\/klimPaskov\/[^\/"]+)\/blob\/HEAD\/([^"]+)\/[^\/"]+\.(?:png|webp|jpe?g|gif)"(>\s*<img )/gi, (mm, base, dir, rest) => `<a href="${base}/tree/HEAD/${dir}"${rest}`);
  html = html.replace(/<table>/g, '<div class="tw"><table>').replace(/<\/table>/g, "</table></div>");
  // A table whose cells hold only linked pictures becomes one picture per row, full width.
  html = html.replace(/<div class="tw"><table>[\s\S]*?<\/table><\/div>/g, (blk) => {
    const cells = [...blk.matchAll(/<td>([\s\S]*?)<\/td>/g)].map((c) => c[1].trim());
    if (!cells.length || !cells.every((c) => /^<a [^>]*>\s*<img [^>]*>\s*<\/a>$/.test(c))) return blk;
    return cells.map((c) => `<figure class="pic">${c}<figcaption>${(/alt="([^"]*)"/.exec(c) || [])[1] || ""}</figcaption></figure>`).join("\n");
  });
  // Referral links: plain Tripo and Meshy links get the maintainer's referral link, and any other one is reported.
  html = html.replace(/href="(https?:\/\/[^"]+)"/g, (mm, u) => {
    const raw = u.replace(/&amp;/g, "&");
    const host = linkHost(raw);
    if (/^studio\.tripo3d\.ai$/.test(host) && /^https:\/\/studio\.tripo3d\.ai\/?$/.test(raw)) return `href="${esc(TRIPO)}"`;
    if (/^(www\.)?meshy\.ai$/.test(host) && /^https:\/\/(www\.)?meshy\.ai\/?$/.test(raw)) return `href="${esc(MESHY)}"`;
    if (/(^|\.)(tripo3d\.ai|meshy\.ai)$/.test(host) && !/invite_code=|utm_content=PDYWQV|[?&]ref=/.test(raw)) referralReport.push(`${repo}: ${raw}`);
    return mm;
  });
  html = html.replace(/<a href="([^"]+)">([\s\S]*?)<\/a>(\s*\(referral link\))?/g, (mm, u, t, already) => {
    const host = linkHost(u.replace(/&amp;/g, "&"));
    const ref = /(^|\.)(tripo3d\.ai|meshy\.ai)$/.test(host) && /invite_code=|utm_content=PDYWQV|[?&]ref=/.test(u);
    return ref && !already && !/referral/i.test(t) ? `<a href="${u}">${t}</a> (referral link)` : mm;
  });
  return { html, toc, mermaid };
}

// One token block. The site's own :root block is read at build time, so one swap of deploy/site/src/style.css restyles both.
// Docs-only measurements are added to the same block under the same naming scheme.
const siteCss = readFileSync(join(here, "..", "site", "src", "style.css"), "utf8");
const siteRoot = /:root\s*\{([\s\S]*?)\n\}/.exec(siteCss);
if (!siteRoot) fail("deploy/site/src/style.css has no :root token block");
// The site later overrides tokens in more :root blocks, some inside media queries. Carry them over in order, so the shared header measures the same.
const siteRootAt = siteCss.indexOf(siteRoot[0]);
const siteOverrides = [...siteCss.matchAll(/(@media\s*\([^)]*\)\s*\{\s*)?:root\s*\{([^}]*)\}/g)].filter((m) => m.index !== siteRootAt).map((m) => (m[1] ? `${m[1].replace(/\s+/g, " ")}:root{${m[2]}}}` : `:root{${m[2]}}`)).join("\n");
const siteIcons = readFileSync(join(here, "..", "site", "src", "_icons.html"), "utf8");
const symbol = (id) => { const m = new RegExp(`<symbol id="${id}"[\\s\\S]*?</symbol>`).exec(siteIcons); if (!m) fail(`site icon ${id} missing`); return m[0]; };
const SEARCH_ICON = `<symbol id="i-search" viewBox="0 0 24 24"><circle cx="11" cy="11" r="6.5"/><path d="m16 16 4.5 4.5"/></symbol>`;
const ROCKET_ICON = `<symbol id="i-rocket" viewBox="0 0 24 24"><path d="M12 2.5c3.5 2.2 5 5.8 4.5 10.5l-2 2.5h-5l-2-2.500C7 8.300 8.500 4.700 12 2.5z"/><circle cx="12" cy="9.500" r="1.700"/><path d="M7.500 12.500 4.500 15.500l.7 3.300 3.300-1.800M16.500 12.500l3 3-.7 3.300-3.300-1.800M12 17.500V21"/></symbol>`;
const BOOK_ICON = `<symbol id="i-openbook" viewBox="0 0 24 24"><path d="M12 6.5C10 4.800 7 4.200 3.500 4.500v14c3.500-.3 6.500.3 8.500 2 2-1.700 5-2.300 8.500-2v-14C17 4.200 14 4.800 12 6.500zM12 6.500V20.500"/></symbol>`;
const LAYERS_ICON = `<symbol id="i-layers" viewBox="0 0 24 24"><path d="M12 3 3 7.500l9 4.500 9-4.500z"/><path d="m3 12 9 4.500 9-4.500M3 16.500 12 21l9-4.500"/></symbol>`;
const ICONS = `<svg width="0" height="0" style="position:absolute" aria-hidden="true">${["i-download", "i-menu", "i-chevron", "i-discord", "i-book", "i-desktop", "i-sparkles", "i-wrench", "i-image", "i-gauge", "i-cube", "i-play", "i-portrait"].map(symbol).join("")}${SEARCH_ICON}${ROCKET_ICON}${LAYERS_ICON}${BOOK_ICON}</svg>`;
const DOCS_TOKENS = `
  /* docs layout. Every measurement points at a site token or is a docs-only measure. */
  --docs-header-h: calc(var(--btn-h-small) + var(--space-3) * 2 + var(--border-w));
  --docs-phone-pad: calc(var(--wrap-gutter) / 2);
  --docs-sidebar-w: 15rem;
  --docs-measure: 70ch;
  --docs-toc-w: 12rem;
  --docs-gutter: var(--space-5);
  --docs-gap: var(--space-6);
  --docs-main-pad: var(--space-7);
  --docs-section-gap: var(--space-8);
  --docs-sub-gap: var(--space-6);
  --docs-block-gap: var(--space-5);
  --docs-card-pad: var(--space-5);
  --docs-card-gap: var(--space-5);
  --docs-card-min: 16rem;
  --docs-accent-w: 3px;
  --docs-nav-inset: calc(var(--docs-accent-w) + var(--space-3));
  --docs-fs-h1: 40px;
  --docs-fs-h1-phone: 32px;
  --docs-fs-body: var(--fs-md);
  --docs-fs-small: var(--fs-sm);
  --docs-fs-label: var(--fs-xs);`;
const CSS_BODY = `
article p code,article li code{overflow-wrap:anywhere}
*{box-sizing:border-box}img,svg{max-width:100%}html{scroll-padding-top:calc(var(--docs-header-h) + var(--space-5));-webkit-text-size-adjust:100%;scrollbar-color:var(--color-scrollbar) transparent}
body{margin:0;background-color:var(--color-canvas);background-image:radial-gradient(var(--glow-w) var(--glow-h) at 50% 0,var(--color-glow-1),transparent),radial-gradient(calc(var(--glow-w) * .7) calc(var(--glow-h) * .8) at 88% 6%,var(--color-glow-2),transparent);background-repeat:no-repeat;color:var(--color-text);font:var(--fw-regular) var(--docs-fs-body)/var(--lh-body) var(--font-body);min-height:100vh}
a{color:var(--color-link);text-underline-offset:3px}a:hover{color:var(--color-link-hover);text-decoration-thickness:2px}
a:focus-visible,summary:focus-visible,button:focus-visible,input:focus-visible{outline:2px solid var(--color-focus);outline-offset:3px;border-radius:var(--radius-sm)}
.icon{width:20px;height:20px;flex:none;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
.skip{position:absolute;left:var(--space-3);top:-60px;z-index:30;background:var(--color-surface-strong);color:var(--color-text-strong);padding:var(--space-2) var(--space-4);border-radius:var(--radius-md)}.skip:focus{top:var(--space-3)}
.wrap{width:min(var(--wrap-width),100% - var(--wrap-gutter));margin-inline:auto}
header.site{position:sticky;top:0;z-index:20;border-bottom:var(--border-w) solid var(--color-line);background:var(--color-header-glass);backdrop-filter:blur(var(--glass-blur));-webkit-backdrop-filter:blur(var(--glass-blur))}
header.site .wrap{display:flex;align-items:center;gap:var(--space-3) var(--space-5);padding:var(--space-3) 0}
.brand{display:flex;align-items:center;gap:var(--space-2);color:var(--color-text-strong);font-weight:var(--fw-bold);text-decoration:none;white-space:nowrap}
.brand:hover{color:var(--color-text-strong)}.brand img{width:32px;height:32px;border-radius:var(--radius-sm);display:block}
nav.main ul{display:flex;gap:var(--space-1) var(--space-5);list-style:none;margin:0;padding:0;font-size:var(--fs-sm)}
nav.main a{color:var(--color-text-soft);text-decoration:none;padding:var(--space-1) 0;white-space:nowrap}
nav.main a:hover,nav.main a[aria-current]{color:var(--color-text-strong)}nav.main a[aria-current]{box-shadow:0 2px 0 var(--color-accent-2)}
.hactions{display:flex;align-items:center;gap:var(--space-3);margin-left:auto}
.signin{color:var(--color-text-soft);text-decoration:none;font-size:var(--fs-sm);font-weight:var(--fw-semibold);padding:0 var(--space-1)}.signin:hover{color:var(--color-text-strong)}
.btn{display:inline-flex;align-items:center;justify-content:center;gap:var(--space-2);min-height:var(--btn-h);padding:var(--space-2) var(--space-4);border-radius:var(--radius-md);border:var(--border-w) solid var(--color-line-strong);background:transparent;color:var(--color-text-strong);font-size:var(--fs-btn);font-weight:var(--fw-semibold);text-decoration:none}
.btn:hover{border-color:var(--color-violet);background:var(--color-card-accent);color:var(--color-text-strong)}
.btn.primary{background:var(--gradient-accent);border-color:transparent;color:var(--color-accent-text)}.btn.primary:hover{filter:brightness(1.12);background:var(--gradient-accent);color:var(--color-accent-text)}
.btn.small{min-height:var(--btn-h-small);padding:var(--space-1) var(--space-3)}.btn.big{min-height:var(--btn-h-big);padding:var(--space-3) var(--space-5);font-size:var(--fs-btn-big)}
.cw{position:relative;margin:var(--docs-block-gap) 0;min-width:0;max-width:100%}.cw pre{margin:0;padding-right:5.5rem;min-width:0;max-width:100%}
.cw .copy{position:absolute;top:var(--space-3);right:var(--space-3);font:var(--fw-semibold) var(--docs-fs-label) var(--font-body);color:var(--color-muted-strong);background:var(--color-surface-strong);border:var(--border-w) solid var(--color-line);border-radius:var(--radius-sm);padding:var(--space-1) var(--space-3);cursor:pointer}
.cw .copy:hover{color:var(--color-text-strong);border-color:var(--color-line-strong);background:var(--color-surface-hover)}
.cw.ov::after,.mw::after{content:"";position:absolute;top:1px;bottom:1px;right:1px;width:2rem;background:linear-gradient(to right,transparent,var(--color-code));border-radius:0 var(--radius-md) var(--radius-md) 0;pointer-events:none}
.shell{display:grid;grid-template-columns:var(--docs-sidebar-w) minmax(0,1fr)}
.side{position:sticky;top:var(--docs-header-h);height:calc(100vh - var(--docs-header-h));overflow:auto;padding:var(--space-6) var(--space-4) var(--space-7) 0;align-self:start;border-right:var(--border-w) solid var(--color-line)}
.navhead{font-size:var(--docs-fs-label);text-transform:uppercase;letter-spacing:var(--ls-eyebrow);color:var(--color-violet);margin:var(--space-6) 0 var(--space-3) var(--docs-nav-inset);font-weight:var(--fw-bold);line-height:var(--lh-tight)}
.navlist .navhead:first-child{margin-top:0}
.navlist ul{list-style:none;margin:0;padding:0}.navlist li{margin:var(--space-1) 0}
.navlist li a{display:block;padding:var(--space-2) var(--space-3);margin-right:var(--space-2);border-radius:var(--radius-md);color:var(--color-text-soft);text-decoration:none;border-left:var(--docs-accent-w) solid transparent;font-size:var(--fs-md)}
.navlist li a:hover{background:var(--color-surface-hover);color:var(--color-text-strong)}
.navlist li a[aria-current]{background:var(--color-card-accent);border-left-color:var(--color-accent-2);color:var(--color-text-strong);font-weight:var(--fw-semibold);border-top-left-radius:2px;border-bottom-left-radius:2px}
.menu{display:none;position:relative}.menu summary{list-style:none;cursor:pointer;display:inline-flex;align-items:center;justify-content:center;width:var(--btn-h-small);height:var(--btn-h-small);border:var(--border-w) solid var(--color-line);border-radius:var(--radius-md);color:var(--color-text-soft)}
.menu summary:hover{color:var(--color-text-strong);border-color:var(--color-line-strong);background:var(--color-surface-hover)}
.menu summary::-webkit-details-marker{display:none}.menu[open] summary{color:var(--color-text-strong);border-color:var(--color-line-strong)}
.menu ul{position:absolute;right:0;top:52px;width:240px;margin:0;padding:var(--space-2);list-style:none;background:var(--color-surface-strong);border:var(--border-w) solid var(--color-line);border-radius:var(--radius-md);box-shadow:var(--shadow-pop)}
.menu li{margin:0}.menu li a{display:block;padding:var(--space-2) var(--space-3);color:var(--color-text-soft);text-decoration:none;font-size:var(--fs-md);border-radius:var(--radius-sm)}.menu li a:hover,.menu li a[aria-current]{background:var(--color-surface-hover);color:var(--color-text-strong)}
.mnav{display:none}
main{min-width:0;padding:var(--space-8) 0 var(--space-8) var(--docs-main-pad)}.cw .copy:focus-visible{border-radius:var(--radius-sm)}
.page{display:grid;grid-template-columns:minmax(0,var(--docs-measure)) var(--docs-toc-w);gap:var(--docs-gap);justify-content:start}
.page.wide{grid-template-columns:minmax(0,1fr)}
article{min-width:0}
.toc{position:sticky;top:calc(var(--docs-header-h) + var(--space-6));align-self:start;font-size:var(--docs-fs-small);max-height:calc(100vh - var(--docs-header-h) - var(--space-8));overflow:auto}
.toc .navhead{margin:0 0 var(--space-3) var(--space-4)}
.toc ul{list-style:none;margin:0;padding:0;border-left:var(--border-w) solid var(--color-line)}.toc li{margin:0}
.toc a{display:block;padding:var(--space-1) var(--space-4);color:var(--color-muted-strong);text-decoration:none;border-left:var(--docs-accent-w) solid transparent;margin-left:calc(var(--docs-accent-w) * -1)}.toc a:hover{color:var(--color-text-strong);border-left-color:var(--color-accent-2)}
h1,h2,h3,h4{color:var(--color-text-strong);font-weight:var(--fw-bold);letter-spacing:var(--ls-heading);line-height:var(--lh-tight);text-align:left}
h1{font-size:var(--docs-fs-h1);margin:0 0 var(--space-5);text-align:var(--title-align)}
h2{font-size:var(--fs-h2);margin:var(--docs-section-gap) 0 var(--space-4)}h3{font-size:var(--fs-h3);margin:var(--docs-sub-gap) 0 var(--space-3)}h4{font-size:var(--fs-md);margin:var(--space-5) 0 var(--space-2)}
.accent{background-clip:text;-webkit-background-clip:text;color:transparent;background-image:var(--gradient-text)}
.eyebrow{color:var(--color-violet);font-size:var(--fs-xs);font-weight:var(--fw-bold);letter-spacing:var(--ls-eyebrow);text-transform:uppercase;margin:0 0 var(--space-3)}
.prose>:first-child,.card>:first-child,.notice>:first-child{margin-top:0}.prose>:last-child,.card>:last-child,.notice>:last-child{margin-bottom:0}
p{margin:0 0 var(--space-4)}
code,pre{font-family:var(--font-mono);font-size:var(--fs-sm);background:var(--color-code);border-radius:var(--radius-sm)}
h1 code,h2 code,h3 code,h4 code{font-size:inherit}
code{padding:var(--space-1) var(--space-2);border:var(--border-w) solid var(--color-line)}pre{padding:var(--space-4) var(--space-5);overflow-x:auto;border:var(--border-w) solid var(--color-line);border-radius:var(--radius-md);line-height:1.6}pre code{padding:0;background:none;border:0}
pre{margin:var(--docs-block-gap) 0;max-width:100%;overflow-x:auto}
.mw{position:relative;margin:var(--docs-block-gap) 0}.mw pre{margin:0}.mw.noscroll::after{display:none}
.mw.done pre{background:var(--color-surface)}.mw.done pre svg{display:block;margin:0;width:100%;min-width:1000px;max-width:none!important;height:auto}
.mw pre.mermaid[data-processed]{padding:var(--space-5)}
.tw{overflow-x:auto;margin:var(--docs-block-gap) 0;border:var(--border-w) solid var(--color-line);border-radius:var(--radius-md);background:var(--card-bg)}table{border-collapse:collapse;font-size:var(--fs-sm);min-width:100%}
th,td{border-bottom:var(--border-w) solid var(--color-line);border-right:var(--border-w) solid var(--color-line);padding:var(--space-3) var(--space-4);text-align:left;vertical-align:top}th{background:var(--color-card-accent)}tr:last-child td{border-bottom:0}th:last-child,td:last-child{border-right:0}
blockquote{margin:var(--docs-block-gap) 0;padding:var(--space-2) var(--space-5);border-left:var(--docs-accent-w) solid var(--color-accent-2);color:var(--color-text)}
ul,ol{margin:0 0 var(--space-4);padding-left:var(--space-6)}li{margin:var(--space-2) 0}li>ul,li>ol{margin:var(--space-2) 0 0}
.card,.notice{display:block;color:var(--color-text);border:var(--border-w) solid var(--color-line);background:var(--card-bg);box-shadow:var(--shadow-card);border-radius:var(--radius-lg);padding:var(--docs-card-pad);text-decoration:none}
.card p,.notice p{margin:0 0 var(--space-3)}.card h3{margin:0 0 var(--space-2);font-size:var(--fs-h3)}
a.card:hover{border-color:var(--color-line-accent);background:var(--card-bg-hover);color:var(--color-text)}a.card:hover h3{color:var(--color-accent-text)}
a.card:focus-visible{border-radius:var(--radius-lg)}
.cards{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,var(--docs-card-min)),1fr));gap:var(--docs-card-gap);margin:var(--docs-block-gap) 0 0}
.dcards{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:var(--docs-card-gap);margin:var(--space-5) 0 0}
.dcard{display:grid;grid-template-columns:auto minmax(0,1fr);align-items:start;align-content:start;column-gap:var(--space-4);padding:var(--space-4) var(--space-5)}
.dcard .ico{width:36px;height:36px;display:block;margin:0;color:var(--color-text-strong)}
.dcard .ico .icon{display:block;width:36px;height:36px;stroke-width:1.5}
.dcard h3{margin:0 0 var(--space-1);font-size:var(--fs-md)}.dcard p{margin:0;color:var(--color-muted-strong);font-size:var(--fs-sm)}
.dcard span.txt{display:block}
.pagehead{display:grid;justify-items:var(--title-align);text-align:var(--title-align);margin:0 0 var(--docs-sub-gap)}
.pagehead>*{max-width:44rem}.pagehead .eyebrow{margin:0 0 var(--space-3)}.pagehead h1{margin:0}
.pagehead .lead{margin:var(--space-3) 0 0}
.solo{display:block;padding:var(--space-8) 0 var(--space-8)}
.solo main{padding:0}.solo .page{display:block}
.landing{width:min(100%,50rem);margin-inline:auto}
.landing .dsearch{max-width:none;margin:var(--space-6) 0 0}
.nb{white-space:nowrap}
.landing .more{text-wrap:balance;text-align:left;margin:var(--space-6) 0 0;color:var(--color-muted-strong)}.landing .more p{margin:0}
.dsearch{position:relative}
.dsearch .field{display:flex;align-items:center;gap:var(--space-3);min-height:var(--btn-h-big);padding:0 var(--space-4);border:var(--border-w) solid var(--color-line-strong);border-radius:var(--radius-lg);background:var(--card-bg);color:var(--color-muted-strong)}
.dsearch .field:focus-within{border-color:var(--color-violet);box-shadow:0 0 0 3px var(--color-card-accent)}
.dsearch input{flex:1;min-width:0;border:0;background:none;color:var(--color-text-strong);font:inherit;font-size:var(--fs-md);padding:var(--space-3) 0}
.dsearch input::placeholder{color:var(--color-muted)}.dsearch input:focus-visible{outline:none}
.dsearch ul{position:absolute;left:0;right:0;top:calc(100% + var(--space-2));z-index:10;list-style:none;margin:0;padding:var(--space-2);max-height:24rem;overflow:auto;background:var(--color-surface-strong);border:var(--border-w) solid var(--color-line-strong);border-radius:var(--radius-lg);box-shadow:var(--shadow-pop)}
.dsearch ul[hidden]{display:none}
.dsearch li{margin:0}
.dsearch li a{display:flex;flex-wrap:wrap;align-items:baseline;justify-content:space-between;gap:0 var(--space-3);padding:var(--space-2) var(--space-3);border-radius:var(--radius-sm);color:var(--color-text-strong);text-decoration:none}
.dsearch li a small{color:var(--color-muted);font-size:var(--fs-xs)}
.dsearch li a .ex{flex:0 0 100%;color:var(--color-muted-strong);font-size:var(--fs-sm);line-height:1.4;margin-top:2px;display:-webkit-box;-webkit-line-clamp:1;-webkit-box-orient:vertical;overflow:hidden}
.dsearch li a:hover,.dsearch li a[aria-selected="true"]{background:var(--color-card-accent);color:var(--color-text-strong)}
.dsearch .none{padding:var(--space-3);color:var(--color-muted-strong);font-size:var(--fs-sm);margin:0}
.notice.warn{margin:var(--docs-block-gap) 0;border-color:var(--color-warn-line)}
.notice+.prose,.notice+.notice,.notice+.cards{margin-top:var(--docs-block-gap)}.toolbox+.prose{margin-top:var(--docs-sub-gap)}
h1+.notice{margin-bottom:var(--docs-sub-gap)}
.lead{font-size:var(--fs-lead);color:var(--color-muted-strong);max-width:var(--docs-measure);margin:0 0 var(--docs-sub-gap)}
.prose img,.card img{max-width:100%;height:auto;border-radius:var(--radius-md)}.prose img{margin:var(--space-2) 0}
.prose figure.pic{margin:var(--docs-block-gap) 0}.prose figure.pic a{display:block}.prose figure.pic img{display:block;width:100%;margin:0;border:var(--border-w) solid var(--color-line)}.prose figure.pic figcaption{margin-top:var(--space-2);color:var(--color-muted-strong);font-size:var(--docs-fs-small)}
.prose p>a:only-child>img{display:block;width:100%}
@media(max-width:1000px){.page{grid-template-columns:minmax(0,var(--docs-measure))}.toc{display:none}}
@media(max-width:900px){.shell{display:block}.side{display:none}.menu{display:block}nav.main{display:none}}
@media(max-width:600px){
 .signin{display:none}
 .dcards{grid-template-columns:1fr}
 h1{font-size:var(--docs-fs-h1-phone)}
 .solo{padding:var(--space-6) 0 var(--space-7)}
 .dcard{padding:var(--space-4);column-gap:var(--space-4)}
 .cw{display:flex;flex-direction:column-reverse}.cw .copy{position:static;display:block;margin:0 0 var(--space-2) auto}.cw pre{padding-right:var(--space-5)}
 .cw.ov::after{display:none}
 .card,.notice{padding:var(--space-5) var(--space-4)}
}
@media(max-width:420px){.hactions .btn .lbl,.hactions .btn .btxt{display:none}.hactions .btn{padding:0;width:var(--btn-h-small);gap:0}}
@media(max-width:900px){
 .mnav{display:block;width:min(var(--wrap-width),100% - var(--wrap-gutter));margin:var(--space-5) auto 0;border:var(--border-w) solid var(--color-line);border-radius:var(--radius-md);background:var(--card-bg)}
 .mnav summary{cursor:pointer;padding:var(--space-4) var(--space-5);font-weight:var(--fw-semibold);list-style:none}.mnav summary:hover{color:var(--color-text-strong);background:var(--color-surface-hover);border-radius:var(--radius-md)}.mnav summary::-webkit-details-marker{display:none}
 .mnav summary::after{content:"+";float:right;color:var(--color-muted)}.mnav[open] summary::after{content:"\\2212"}
 .mnav .navlist{padding:0 var(--space-4) var(--space-5) var(--space-2);max-height:60vh;overflow:auto}
 main{padding:var(--space-6) 0 var(--space-7)}
}`;
// The signed-in header menu: the same rules as the site, from its marked block.
const ACCOUNT_CSS = (readFileSync(join(here, "..", "site", "src", "style.css"), "utf8").match(/\/\* account-menu start[\s\S]*?account-menu end \*\//) || fail("site style.css has no account-menu block"))[0];
// The footer styles are the site's own marked block, so the two footers stay the same.
const FOOTER_CSS = (readFileSync(join(here, "..", "site", "src", "style.css"), "utf8").match(/\/\* site-footer start[\s\S]*?site-footer end \*\//) || fail("site style.css has no site-footer block"))[0];
const CSS = `:root{${siteRoot[1].trimEnd()}${DOCS_TOKENS}\n}\n${siteOverrides}${CSS_BODY}\n${ACCOUNT_CSS}\n${FOOTER_CSS}`;

function sections() {
  const order = [];
  for (const p of pages) { let s = order.find((x) => x.name === p.section); if (!s) order.push((s = { name: p.section, items: [] })); s.items.push(p); }
  return order;
}
function navList(current) {
  return `<div class="navlist">` + sections().map((s) => `<p class="navhead">${esc(s.name)}</p><ul>` + s.items.map((p) => `<li><a href="/${p.slug}/"${p.slug === current ? ' aria-current="page"' : ""}>${esc(p.title)}</a></li>`).join("") + "</ul>").join("") + `</div>`;
}
const MERMAID_JS = `<script src="/mermaid.min.js"></script><script>
(function(){if(!window.mermaid)return;var dark=true;
mermaid.initialize({startOnLoad:false,theme:dark?"dark":"default",securityLevel:"strict",flowchart:{htmlLabels:true,curve:"basis"},
themeVariables:dark?{background:"#0f1429",primaryColor:"#151b38",primaryTextColor:"#e6e9f7",primaryBorderColor:"#6b86ff",lineColor:"#a9b2d2",secondaryColor:"#1d2548",tertiaryColor:"#0a0e1f",clusterBkg:"#0a0e1f",clusterBorder:"#242c52",edgeLabelBackground:"#070a16",fontFamily:"Inter,system-ui,sans-serif"}:{fontFamily:"Inter,system-ui,sans-serif"}});
mermaid.run({querySelector:"pre.mermaid"}).then(function(){document.querySelectorAll(".mw").forEach(function(e){e.classList.add("done");var p=e.firstChild;if(p.scrollWidth<=p.clientWidth+1)e.classList.add("noscroll")})}).catch(function(){});})();
</script>`;
const CODE_JS = `<script>(function(){document.querySelectorAll("article pre:not(.mermaid)").forEach(function(pre){var w=document.createElement("div");w.className="cw";pre.parentNode.insertBefore(w,pre);w.appendChild(pre);if(pre.scrollWidth>pre.clientWidth+1)w.classList.add("ov");if(navigator.clipboard){var b=document.createElement("button");b.type="button";b.className="copy";b.textContent="Copy";b.onclick=function(){navigator.clipboard.writeText(pre.innerText).then(function(){b.textContent="Copied";setTimeout(function(){b.textContent="Copy"},1500)})};w.appendChild(b)}})})();</script>`;
// The header is the site's own header partial, read at build so the two stay the same. Site-relative links point at hoi4factory.app and Docs is this site.
const HEADER = readFileSync(join(here, "..", "site", "src", "_header.html"), "utf8")
  .replace(/\{\{cur:[a-z-]+\}\}/g, "")
  .replace(/<a href="https:\/\/docs\.hoi4factory\.app\/">Docs<\/a>/g, '<a href="/" aria-current="page">Docs</a>')
  .replace(/<a class="brand" href="\/">/, `<a class="brand" href="${SITE}/">`)
  .replace(/(<a class="btn primary small"[^>]*)>(<svg[^>]*>[\s\S]*?<\/svg>)Download<\/a>/, '$1 aria-label="Download">$2<span class="lbl">Download</span></a>')
  .replace(/href="\/(?!\/)([^"]+)"/g, `href="${SITE}/$1"`);
if (/\{\{|href="\/[^/]/.test(HEADER.replace(/href="\/"/g, ""))) fail("site header has markup the docs build does not handle");
// The footer is the site's own footer markup, read at build so the two stay the same. Site-relative links point at hoi4factory.app.
const FOOTER = readFileSync(join(here, "..", "site", "src", "_footer.html"), "utf8")
  .replace(/\{\{root\}\}/g, "/")
  .replace(/\{\{builtnote\}\}/g, "Documentation text comes from each tool's public README.")
  .replace(/href="\/(?!\/)/g, `href="${SITE}/`)
  .replace(/<a class="brand" href="https:\/\/hoi4factory\.app\/">/, `<a class="brand" href="${SITE}/">`);
const MENU_JS = `<script>(function(){var m=document.querySelector("details.menu");if(!m)return;m.addEventListener("click",function(e){if(e.target.closest&&e.target.closest("a"))m.removeAttribute("open")});document.addEventListener("keydown",function(e){if(e.key==="Escape")m.removeAttribute("open")});document.addEventListener("click",function(e){if(!m.contains(e.target))m.removeAttribute("open")})})();</script>`;
function layout({ title, current, body, toc = [], mermaid = false, desc = "", path = "/", wide = false, solo = false, extra = "" }) {
  const tocHtml = toc.length > 1 ? `<aside class="toc" aria-label="On this page"><p class="navhead">On this page</p><ul>${toc.map((t) => `<li><a href="#${t.id}">${t.text}</a></li>`).join("")}</ul></aside>` : "";
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="color-scheme" content="dark light"><title>${esc(title)}</title><link rel="icon" href="/brand-mark.png"><meta name="description" content="${esc(desc)}"><meta property="og:type" content="website"><meta property="og:site_name" content="HOI4 Factory docs"><meta property="og:title" content="${esc(title)}"><meta property="og:description" content="${esc(desc)}"><meta property="og:url" content="https://docs.hoi4factory.app${path}"><meta property="og:image" content="https://docs.hoi4factory.app/brand-mark.png"><meta name="twitter:card" content="summary"><meta name="twitter:title" content="${esc(title)}"><meta name="twitter:description" content="${esc(desc)}"><meta name="twitter:image" content="https://docs.hoi4factory.app/brand-mark.png"><style>${CSS}</style></head><body>${ICONS}
${HEADER}
${solo ? "" : `<details class="mnav"><summary>Contents</summary>${navList(current)}</details>`}
<div class="wrap shell${solo ? " solo" : ""}">${solo ? "" : `<aside class="side" aria-label="Documentation">${navList(current)}</aside>`}<main id="main"><div class="page${wide ? " wide" : ""}"><article>${body}</article>${tocHtml}</div></main></div>
${FOOTER}${CODE_JS}${MENU_JS}${extra}${mermaid ? MERMAID_JS : ""}</body></html>`;
}


// ---- pages
const staticPages = {
  "chaosx-bot": {
    lead: "The Chaos Redux community bot. Ask it about Chaos Redux or any HOI4 Factory tool in our Discord, or in the chat at the bottom of the website, the docs and HOI4 Agentic Setup.",
    body: `<p>ChaosX Bot answers questions about Chaos Redux and the HOI4 Factory tools. It lives in our <a href="https://discord.gg/rAXesGcT2t">Discord server</a>, and it also answers in the chat at the bottom right of this site, the website and HOI4 Agentic Setup. Its code is open: <a href="https://github.com/klimPaskov/chaosx-discord-bot">klimPaskov/chaosx-discord-bot</a>.</p>
<h2 id="reach-it">Where to ask</h2>
<ul>
<li><strong>In Discord, the full experience.</strong> <a href="https://discord.gg/rAXesGcT2t">Join the Discord</a>, then type <code>/ask</code> or write <code>@ChaosX</code> and your question. Questions are not limited there, every command below works, and the community reads along. <code>/help</code> lists every command.</li>
<li><strong>In the chat at the bottom.</strong> Press the chat bubble at the bottom right of the website, these docs or HOI4 Agentic Setup and sign in with your HOI4 Factory account. It is a quick way to ask without leaving the page, and it is rate limited: 8 questions a day per account, up to 2,000 characters each. When you run out, ask in Discord.</li>
</ul>
<p>If you <a href="https://hoi4factory.app/account">link your Discord account</a> and allow it, ChaosX Bot can see your setup state, so you do not have to explain your setup from scratch.</p>
<h2 id="what-it-can-do">What it can do in Discord</h2>
<ul>
<li><strong>Answer questions.</strong> Ask about Chaos Redux or any HOI4 Factory tool: HOI4 Agentic Setup, the kit, HOI4 Agent Tools, HOI4 Imagegen, HOI4 Live Tools and 3D models. Long pastes, such as an error log, are fine.</li>
<li><strong>Show previews.</strong> <code>/preview</code> draws a focus tree, an event chain, a technology tree or an interface window with HOI4 Agent Tools.</li>
<li><strong>Search the game documentation.</strong> <code>/docs</code> searches the game's own documentation and the Paradox wiki.</li>
<li><strong>Report a bug.</strong> <code>/issue</code> opens a short form, looks for the same problem among the open and closed issues, and publishes the report when it is new and complete.</li>
<li><strong>Collect ideas.</strong> <code>/suggestion</code> and <code>/event-idea</code> turn a rough idea into a tidy draft.</li>
</ul>
<p>The chat at the bottom answers questions only.</p>
<h2 id="limits">Limits</h2>
<ul>
<li>In Discord it works in our server, not in direct messages. Questions are not limited.</li>
<li>The chat at the bottom needs a HOI4 Factory account and allows 8 questions a day, up to 2,000 characters each.</li>
<li>It answers questions about Chaos Redux, the HOI4 Factory tools and the server, and turns down questions that are off topic or unsafe.</li>
<li>It does not act on the server for you. Admin commands only work for the server owner.</li>
</ul>`,
  },
  "hoi4-factory": {
    lead: "The upcoming all-in-one app that brings every tool together in one place, where people and AI agents build Hearts of Iron IV mods.",
    body: `<p>HOI4 Factory is the free and open-source app this site is named after, and the product all of today's tools lead to: one app that brings them together, where people and AI agents build mods side by side. It is in development and has no release date yet. The tools below work today on their own, and a preview of the app is already online.</p>
<h2 id="what-it-is-for">What it is for</h2>
<p>HOI4 Factory will be one place, in your browser, where you and an AI agent build a real Hearts of Iron IV mod together. This is what it is being built to do. None of it can be used today.</p>
<ul>
<li><strong>Every tool in one app.</strong> It will build on HOI4 Agentic Setup to create, upload or import a mod, and on the HOI4 tools for focus trees, events, decisions and previews.</li>
<li><strong>No coding client needed.</strong> The agent will run in the app itself. You will be able to use your own model API key or any OpenAI-compatible service.</li>
<li><strong>Your mod stays yours.</strong> The source will be ordinary mod files with their Git history. You will be able to download it, push it to GitHub and carry on outside the app at any time.</li>
<li><strong>Words, visuals or both.</strong> You will be able to describe a task in plain language or make a change in a visual preview. Both will lead to the same mod files.</li>
<li><strong>Every change can be reviewed.</strong> The app will check what the agent changed, show it as a diff, say what was checked and what was not, and let you undo it.</li>
<li><strong>Work together.</strong> You will be able to invite other people into a project, and each will work on their own branch.</li>
</ul>
<p>Map editing and more editors are planned for later.</p>
<h2 id="use-today">What you can use today</h2>
<ul>
<li><a href="/hoi4-agentic-setup/">HOI4 Agentic Setup</a> prepares your mod and installs the tools, on Windows, macOS and Linux. <a href="/getting-started/">Getting started</a> walks you through it.</li>
<li>Its <a href="${SITE}/setup/">browser edition</a> prepares a mod in your browser and gives it to you as a ZIP file. The desktop app does the full setup.</li>
<li>The <a href="/">HOI4 tools</a> work with the coding client you already use, such as Claude Code or Codex. Each tool's page says what it needs and whether it has a release yet.</li>
<li>An <a href="${SITE}/signin">HOI4 Factory account</a> signs you in to HOI4 Agentic Setup and the browser edition.</li>
</ul>
<h2 id="preview">The preview</h2>
<p>A preview of the HOI4 Factory interface runs at <a href="https://panel.hoi4factory.app/">panel.hoi4factory.app</a>. It is not a release. It has its own sign-in, and the parts that need a server say so on the page. Do not use it for work you want to keep.</p>
<h2 id="follow-along">Follow along</h2>
<p>Join the <a href="https://discord.gg/rAXesGcT2t">Discord</a> to hear when there is news.</p>`,
  },
  "getting-started": {
    lead: "Install HOI4 Agentic Setup, open it on your mod, and start working with your AI agent.",
    body: `<p>HOI4 Agentic Setup is a free app that prepares a new or existing Hearts of Iron IV mod for AI-assisted development. It gives your coding client project instructions, skills (written how-to guides the agent follows), specialist agents (helpers for one kind of task, such as focus trees or events), the HOI4 tools and an offline wiki.</p>
<h2 id="before-you-start">Before you start</h2>
<p>You need these on your computer first, because HOI4 Agentic Setup cannot install them for you:</p>
<ul>
<li><strong>Hearts of Iron IV</strong>, installed and started once, so the game creates its user folder.</li>
<li><strong>Git.</strong> On Windows use <a href="https://git-scm.com/download/win">Git for Windows</a>, which also gives the project hooks their <code>sh</code>.</li>
<li><strong>Python.</strong> On Windows from <a href="https://www.python.org/downloads/windows/">python.org</a>. On macOS from python.org or with <code>xcode-select --install</code>. On Linux the system <code>python3</code>. The 3D models workflow needs Python 3.11, 3.12 or 3.13 on every system.</li>
<li><strong>A coding client</strong>, such as Claude Code or Codex, signed in to its own account. HOI4 Agentic Setup and the tools are free, but most coding clients need a paid plan or API credit from their maker.</li>
<li><strong>Linux only:</strong> Node.js 22 (22.19 or later) or 24 from your package manager, at <code>/usr/bin/node</code>. On Ubuntu 22.04 the built-in one is too old, and the <a href="${OWNER}/HOI4-Mod-Setup/blob/main/docs/LINUX.md">Linux guide</a> shows how to add Node.js 22.</li>
</ul>
<h2 id="download">Download</h2>
<p>Download HOI4 Agentic Setup from <a href="${GET}">hoi4factory.app</a>, or take a build from the <a href="${OWNER}/HOI4-Mod-Setup/releases/latest">latest release</a>.</p>
<ul>
<li><strong>Windows:</strong> the <code>.exe</code> installer.</li>
<li><strong>Mac:</strong> the Apple silicon <code>.dmg</code> or the Intel <code>.dmg</code>. HOI4 Agent Tools and the 3D workflow need Apple silicon.</li>
<li><strong>Linux:</strong> the AppImage or the Debian package. The AppImage is a single file that runs on most Linux systems. The <code>.deb</code> is the installer for Debian and Ubuntu.</li>
</ul>
<h2 id="first-run-windows">First run on Windows</h2>
<p>The builds are free and not signed with a paid certificate, so Windows shows a warning the first time. This is expected and does not mean the file is damaged.</p>
<ol>
<li>Double-click <code>HOI4-Mod-Setup-windows-x64-setup.exe</code> in your Downloads folder.</li>
<li>In the blue <strong>Windows protected your PC</strong> window, click <strong>More info</strong>. Do not click <strong>Don't run</strong>. SmartScreen may say <strong>Unknown publisher</strong>, which is expected for a free app that is not signed with a paid certificate. Check that the file name is the installer you downloaded.</li>
<li>Click <strong>Run anyway</strong>.</li>
<li>Answer the user account control question with <strong>Yes</strong> and finish the installer.</li>
</ol>
<p>If your browser stops the download first, open its downloads list and choose <strong>Keep</strong> (or <strong>Keep anyway</strong>) for the installer, then continue with step 1. Windows remembers your choice for that file.</p>
<h2 id="first-run-macos">First run on macOS</h2>
<p>macOS also warns the first time, because the app is not notarized by Apple.</p>
<ol>
<li>Open the downloaded <code>.dmg</code> and drag the app onto the <strong>Applications</strong> shortcut beside it. Then eject the disk image.</li>
<li>Open <strong>HOI4 Mod Setup</strong> from <strong>Applications</strong>. That is the app file's old name, and it is the same app.</li>
<li>When macOS says it cannot verify the app, click <strong>Done</strong>. Do not click <strong>Move to Trash</strong>.</li>
<li>Open <strong>System Settings</strong>, then <strong>Privacy &amp; Security</strong>, scroll down to <strong>Security</strong> and click <strong>Open Anyway</strong>.</li>
<li>Enter your Mac password or use Touch ID, then click <strong>Open Anyway</strong> once more in the dialog that follows.</li>
</ol>
<p>The <strong>Open Anyway</strong> button stays for about an hour. If it is gone, open the app again and come back to <strong>Privacy &amp; Security</strong>.</p>
<p>When the app first prepares a project, macOS asks whether it may access files in your <strong>Documents</strong> folder. Click <strong>Allow</strong>, because Hearts of Iron IV keeps its mod folder there.</p>
<h2 id="first-run-linux">First run on Linux</h2>
<p>Linux shows no warning. You need a graphical desktop and Node.js 22 (22.19 or later) or 24 at <code>/usr/bin/node</code>. For the AppImage, mark the downloaded file executable and open it:</p>
<pre><code>chmod +x ~/Downloads/HOI4-Mod-Setup-linux-x64.AppImage
~/Downloads/HOI4-Mod-Setup-linux-x64.AppImage</code></pre>
<p>For the Debian package, install it with your package manager so the runtime dependencies come along, then open <strong>HOI4 Agentic Setup</strong> from the application menu:</p>
<pre><code>sudo apt install ~/Downloads/HOI4-Mod-Setup-linux-x64.deb</code></pre>
<p>The <a href="${OWNER}/HOI4-Mod-Setup/blob/HEAD/docs/LINUX.md">Linux guide</a> covers missing FUSE, Steam and mod locations, and API keys.</p>
<h2 id="set-up-your-mod">Set up your mod</h2>
<ol>
<li>Open HOI4 Agentic Setup. On <strong>Start a mod project</strong>, choose <strong>Create new mod</strong>, which starts from a short description, or <strong>Import existing mod</strong>, which scans your folder without changing it. Then click <strong>Continue</strong>.</li>
<li>Pick your mod folder when the app asks for it.</li>
<li>Under <strong>Setup assistant</strong>, keep <strong>Free model</strong> or choose <strong>Use my own AI</strong> and pick a provider, a local model or another one. The assistant reads your description and fills in your mod's details. It does not choose the AI you use later for development.</li>
<li>Follow the steps in the list on the left: <strong>Project</strong>, <strong>Components</strong>, <strong>Workflows</strong> and <strong>Git</strong>. On <strong>Components</strong>, tick the coding clients you use and pick your <strong>Main client</strong>. Each client gets its files in the place and format it reads. Every step can be checked and changed before anything is written.</li>
<li>On <strong>Install</strong>, review the list of changes and let HOI4 Agentic Setup apply them. It downloads only what you select and checks every file first.</li>
</ol>
<p>The free setup assistant may keep what you send, so choose <strong>Use my own AI</strong> and a local model if you want everything to stay on your computer.</p>
<h2 id="work-with-the-agent">Work with the agent</h2>
<p>The last screen, <strong>Project ready</strong>, has a button named after your main client, such as <strong>Open in Codex</strong> or <strong>Open in Claude Code</strong>. It opens your mod in that client and starts the agent. The screen warns that the agent runs commands on your computer without asking each time, and <strong>Agent settings</strong> changes that. It also shows your mod folder with a <strong>Copy</strong> button, so you can open the folder in a client yourself.</p>
<p>Then ask the agent for what you want, such as a new focus tree, an event chain or a localisation pass. The screen offers a first message to try. The kit's <a href="${OWNER}/Agentic-HOI4-Modding/blob/main/docs/first-run.md">first-run guide</a> shows how to check that your agent works.</p>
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
    body = `<div class="pagehead"><h1>${esc(p.title)}</h1><p class="lead">${esc(s.lead)}</p></div><div class="prose">${r.html}</div>`;
    toc = [...s.body.matchAll(/<h2 id="([^"]+)">([^<]*)<\/h2>/g)].map((x) => ({ id: x[1], text: x[2] }));
  } else {
    const prepared = prepare(p.repo, await fetchReadme(p.repo));
    const hits = gate(`${p.repo} README`, prepared);
    if (hits.length) { console.error(`PRIVACY GATE: page "${p.title}" left out, ${hits.join(", ")}`); skipped.push({ p, hits }); continue; }
    const r = render(p.repo, prepared);
    toc = r.toc; mermaid = r.mermaid;
    const stable = await latestTag(p.repo);
    const named = [...new Set(prepared.match(/\bv\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?/g) || [])].filter((t) => t !== stable);
    const note = stable && named.length ? `<p class="notice warn">The install commands on this page name the newest test release (${esc(named[0])}). The stable release is ${esc(stable)}, on the <a href="${OWNER}/${p.repo}/releases/latest">latest release</a> page.</p>` : "";
    body = `<div class="pagehead"><h1>${esc(p.title)}</h1></div><div class="notice toolbox"><p>${esc(p.blurb)}${p.note ? " " + esc(p.note) : ""}</p><p>${p.noRelease ? `No release yet · <a href="${OWNER}/${p.repo}">GitHub</a>` : `<a href="${OWNER}/${p.repo}/releases/latest">Latest release</a> · <a href="${OWNER}/${p.repo}">GitHub</a>`}</p></div>${note}<div class="prose">${r.html}</div>`;
  }
  p.desc = p.kind === "static" ? staticPages[p.slug].lead : p.blurb;
  p.body = body; p.toc = toc; p.mermaid = mermaid;
  built.push(p);
}
if (gateFailed) fail("a hand-written page tripped the privacy gate");
if (!built.length) fail("no pages were built");
pages.length = 0; pages.push(...built);

rmSync(dist, { recursive: true, force: true });
mkdirSync(dist, { recursive: true });
copyFileSync(join(here, "brand-mark.png"), join(dist, "brand-mark.png"));
copyFileSync(join(here, "..", "site", "src", "account-state.js"), join(dist, "account-state.js"));
for (const f of ["chaosx-chat.js", "chaosx-chat.css"]) copyFileSync(join(here, "..", "site", "src", f), join(dist, f));
mkdirSync(join(dist, "img"), { recursive: true });
copyFileSync(join(here, "assets", "setup-home.webp"), join(dist, "img", "setup-home.webp"));
copyFileSync(join(here, "node_modules", "mermaid", "dist", "mermaid.min.js"), join(dist, "mermaid.min.js"));
for (const p of pages) {
  mkdirSync(join(dist, p.slug), { recursive: true });
  writeFileSync(join(dist, p.slug, "index.html"), layout({ title: `${p.title} · HOI4 Factory docs`, current: p.slug, body: p.body, toc: p.toc, mermaid: p.mermaid, desc: p.desc, path: `/${p.slug}/` }));
}

// Search index: page titles, their h2 and h3 headings, and the first paragraph of each section. The landing page searches it in the browser.
const plain = (h) => h.replace(/<[^>]+>/g, "").replace(/&amp;/g, "&").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/\s+/g, " ").trim();
const firstPara = (html) => { let t = ""; for (const m of html.matchAll(/<p(?:\s[^>]*)?>([\s\S]*?)<\/p>|<li(?:\s[^>]*)?>([\s\S]*?)<\/li>/g)) { t = plain(m[1] || m[2] || ""); if (t) break; } return t.length > 260 ? t.slice(0, 260).replace(/\s+\S*$/, "") : t; };
const searchIndex = [];
for (const p of pages) {
  const lead = firstPara(p.desc ? `<p>${esc(p.desc)}</p>` : "");
  searchIndex.push({ t: p.title, p: p.section, u: `/${p.slug}/`, d: lead });
  const parts = p.body.split(/(?=<h[1-6][\s>])/);
  parts.forEach((part, i) => {
    const m = /^<h([23]) id="([^"]+)">([\s\S]*?)<\/h\1>/.exec(part);
    if (!m) return;
    const t = plain(m[3]);
    // A section that opens with a sub-heading or a picture takes the first text of the sections below it.
    let d = firstPara(part.slice(m[0].length));
    for (let k = i + 1; !d && k < parts.length && !/^<h[12][\s>]/.test(parts[k]); k++) d = firstPara(parts[k].replace(/^<h[1-6][^>]*>[\s\S]*?<\/h[1-6]>/, ""));
    if (t) searchIndex.push({ t, p: p.title, u: `/${p.slug}/#${m[2]}`, l: +m[1], d });
  });
}
writeFileSync(join(dist, "search-index.json"), JSON.stringify(searchIndex));

const CARDS = [
  ["getting-started", "i-rocket", "Install the app and start your first mod."],
  ["hoi4-agentic-setup", "i-openbook", "Prepares your mod for your AI coding client."],
  ["agentic-hoi4-modding-kit", "i-layers", "Instructions, skills and an offline wiki."],
  ["hoi4-agent-tools", "i-cube", "Focus trees, events, decisions and maps."],
  ["hoi4-imagegen", "i-image", "Game-ready images, icons and portraits."],
  ["comfyui-hoi4-portraits", "i-portrait", "Portrait workflows for ComfyUI."],
  ["hoi4-live-tools", "i-play", "Experimental. Test your mod in the game."],
  ["hoi4-engine-accelerator", "i-gauge", "Faster test simulation. No release yet."],
  ["chaosx-bot", "i-discord", "The community bot, in Discord and in the chat at the bottom."],
  ["hoi4-factory", "i-sparkles", "Upcoming. Every tool together in one app."],
];
const cardHtml = CARDS.filter(([slug]) => pages.some((p) => p.slug === slug)).map(([slug, icon, line]) => `<a class="card dcard" href="/${slug}/"><span class="ico"><svg class="icon" aria-hidden="true"><use href="#${icon}"/></svg></span><span class="txt"><h3>${esc(pages.find((p) => p.slug === slug).title)}</h3><p>${esc(line)}</p></span></a>`).join("");
const SEARCH_JS = `<script>(function(){var inp=document.getElementById("dsearch-input"),list=document.getElementById("dsearch-list");if(!inp||!list)return;var idx=null,loading=false,act=-1,items=[];
function load(cb){if(idx)return cb();if(loading)return;loading=true;fetch("/search-index.json").then(function(r){return r.json()}).then(function(j){idx=j;cb()}).catch(function(){loading=false})}
function close(){list.hidden=true;inp.setAttribute("aria-expanded","false");inp.removeAttribute("aria-activedescendant");act=-1}
function mark(n){act=n;items.forEach(function(a,i){a.setAttribute("aria-selected",i===n?"true":"false")});if(items[n]){inp.setAttribute("aria-activedescendant",items[n].id);items[n].scrollIntoView({block:"nearest"})}else inp.removeAttribute("aria-activedescendant")}
function run(){var q=inp.value.toLowerCase().trim();if(!q){close();return}load(function(){var w=q.split(/\\s+/),out=[];idx.forEach(function(e){var tl=(e.t+" "+e.p).toLowerCase(),h=tl+" "+(e.d||"").toLowerCase();for(var i=0;i<w.length;i++)if(h.indexOf(w[i])<0)return;var inT=true;for(var j=0;j<w.length;j++)if(tl.indexOf(w[j])<0)inT=false;var sc=inT?(e.l?(e.t.toLowerCase().indexOf(q)>=0?2:3):(e.t.toLowerCase().indexOf(q)>=0?0:1)):4;out.push([sc,e])});out.sort(function(a,b){return a[0]-b[0]});out=out.slice(0,8);list.textContent="";items=[];
if(!out.length){var li=document.createElement("li");li.className="none";li.setAttribute("role","presentation");li.textContent="Nothing matches that.";list.appendChild(li)}
out.forEach(function(o,i){var e=o[1],li=document.createElement("li"),a=document.createElement("a"),t=document.createElement("span"),s=document.createElement("small");li.setAttribute("role","presentation");a.href=e.u;a.id="dsr-"+i;a.setAttribute("role","option");a.setAttribute("aria-selected","false");t.textContent=e.t;s.textContent=e.p;a.appendChild(t);a.appendChild(s);if(e.d){var x=document.createElement("span");x.className="ex";x.textContent=e.d;a.appendChild(x)}li.appendChild(a);list.appendChild(li);items.push(a)});
list.hidden=false;inp.setAttribute("aria-expanded","true");act=-1})}
inp.addEventListener("input",run);inp.addEventListener("focus",function(){if(inp.value.trim())run()});
inp.addEventListener("keydown",function(e){if(e.key==="ArrowDown"&&items.length&&!list.hidden){e.preventDefault();mark((act+1)%items.length)}else if(e.key==="ArrowUp"&&items.length&&!list.hidden){e.preventDefault();mark(act<=0?items.length-1:act-1)}else if(e.key==="Enter"){var t=items[act>=0?act:0];if(t&&!list.hidden){e.preventDefault();location.href=t.href}}else if(e.key==="Escape"){if(!list.hidden)close();else inp.value=""}});
document.addEventListener("click",function(e){if(!e.target.closest(".dsearch"))close()});})();</script>`;
const startLink = pages.find((p) => p.slug === "getting-started") ? `<a href="/getting-started/">Getting started</a>` : "Getting started";
const landing = `<div class="landing"><div class="pagehead"><p class="eyebrow">Documentation</p>
<h1>HOI4 Factory Docs</h1>
<p class="lead">Everything you need to install the tools, work with your AI agent and build your own Hearts of Iron IV mods.</p></div>
<div class="dsearch"><label class="field"><svg class="icon" aria-hidden="true"><use href="#i-search"/></svg><span class="visually-hidden" style="position:absolute;width:1px;height:1px;overflow:hidden;clip:rect(0 0 0 0)">Search the documentation</span><input id="dsearch-input" type="search" placeholder="Search the documentation" autocomplete="off" role="combobox" aria-expanded="false" aria-controls="dsearch-list" aria-autocomplete="list"></label><ul id="dsearch-list" role="listbox" aria-label="Search results" hidden></ul></div>
<div class="dcards">${cardHtml}</div>
<div class="more"><p>New here? ${startLink} covers the install and the <span class="nb">first-run</span> warning. Then <a href="${SITE}/downloads">download HOI4 Agentic Setup</a>.</p></div></div>`;
writeFileSync(join(dist, "index.html"), layout({ title: "HOI4 Factory documentation", current: "", desc: "User documentation for HOI4 Agentic Setup and the tools that let an AI agent help you make Hearts of Iron IV mods.", path: "/", body: landing, wide: true, solo: true, extra: SEARCH_JS }));
writeFileSync(join(dist, "404.html"), layout({ title: "Page not found · HOI4 Factory docs", current: "", body: `<div class="pagehead"><h1>Page not found</h1></div><div class="prose"><p>This page does not exist. Try the <a href="/">documentation index</a>.</p></div>` }));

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
let punct = 0;
for (const f of files) {
  const vt = visibleText(readFileSync(f, "utf8"));
  for (const m of vt.matchAll(/[;\u2014]/g)) { console.error(`PUNCTUATION in ${f}: "${vt.slice(Math.max(0, m.index - 40), m.index + 20).replace(/\s+/g, " ")}"`); punct++; }
}
if (punct) fail(`${punct} semicolon or em dash character(s) in visible text`);
writeFileSync(join(here, "external-links.txt"), [...external].sort().join("\n") + "\n");
if (broken) fail(`${broken} broken internal link(s)`);
for (const r of referralReport) console.error(`REFERRAL: link without the referral parameters: ${r}`);
for (const s of skipped) console.error(`SKIPPED PAGE: ${s.p.title} (${s.hits.join(", ")})`);
const size = files.reduce((n, f) => n + statSync(f).size, 0);
console.log(`OK: ${pages.length} pages + index + 404, ${checked} internal links checked, ${external.size} external links listed, ${(size / 1024).toFixed(0)} KiB html, ${skipped.length} page(s) left out`);
