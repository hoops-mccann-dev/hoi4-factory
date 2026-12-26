// node preview.mjs <drafts folder> <out folder>: builds the site with the drafts and writes one self-contained HTML file for
// each article and one for the list (blog.html), so that they open on a phone without a server. Nothing is published.
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const site = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');
const [drafts, out] = process.argv.slice(2).map((p) => path.resolve(p));
const temp = mkdtempSync(path.join(tmpdir(), 'blog-preview-'));
const dist = path.join(temp, 'dist');
execFileSync(process.execPath, [path.join(site, 'build.mjs')], { stdio: 'inherit', env: { ...process.env, BLOG_DRAFTS: drafts, SITE_DIST: dist, SITE_OFFLINE: '1' } });
mkdirSync(out, { recursive: true });
const TYPES = { webp: 'image/webp', png: 'image/png', jpg: 'image/jpeg', gif: 'image/gif', svg: 'image/svg+xml', mp4: 'video/mp4', webm: 'video/webm', excalidraw: 'application/json' };
const data = (url) => {
  const f = path.join(dist, decodeURIComponent(url));
  const type = TYPES[f.split('.').pop()];
  return type && existsSync(f) ? `data:${type};base64,${readFileSync(f).toString('base64')}` : null;
};
const slugs = readdirSync(path.join(dist, 'blog')).filter((f) => f.endsWith('.html')).map((f) => f.slice(0, -5));
const single = (file) => readFileSync(path.join(dist, file), 'utf8')
  .replace(/<link rel="stylesheet" href="\/([\w.-]+)">/g, (_, f) => `<style>${readFileSync(path.join(dist, f), 'utf8')}</style>`)
  .replace(/<script src="\/(chaosx-chat|account-state)\.js"[^>]*><\/script>/g, '')
  .replace(/<script src="\/([\w.-]+)"><\/script>/g, (_, f) => `<script>${readFileSync(path.join(dist, f), 'utf8').replace(/<\/script/g, '<\\/script')}</script>`)
  .replace(/<a class="zoom" href="[^"]+"/g, '<a class="zoom" href="#"')
  .replace(/ (src|data-poster|poster|srcset|href)="(\/[^"#?]+\.(?:webp|png|jpe?g|gif|svg|mp4|webm|excalidraw))"/g, (m, k, u) => { const d = data(u); return d ? ` ${k}="${d}"` : m; })
  .replace(/href="\/blog(?:\/([\w-]+))?"/g, (m, s) => (!s ? 'href="blog.html"' : slugs.includes(s) ? `href="${s}.html"` : m))
  .replace(/href="\//g, 'href="https://hoi4factory.app/');
for (const [from, to] of [['blog.html', 'blog.html'], ...slugs.map((s) => [`blog/${s}.html`, `${s}.html`])]) {
  const html = single(from);
  writeFileSync(path.join(out, to), html);
  console.log(`${to} ${(html.length / 1048576).toFixed(1)} MB`);
}
rmSync(temp, { recursive: true, force: true });
