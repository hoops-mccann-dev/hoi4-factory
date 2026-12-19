// Builds the static site: copies src to dist and fills release data from GitHub.
// Plain Node 22, no dependencies. Set GITHUB_TOKEN to raise the API rate limit.
import { readFile, writeFile, readdir, mkdir, rm } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const srcDir = path.join(here, 'src');
const distDir = path.join(here, 'dist');
const OWNER = 'klimPaskov';

// key -> repository name
const REPOS = {
  setup: 'HOI4-Mod-Setup',
  tools: 'hoi4-agent-tools',
  kit: 'agentic-hoi4-modding',
  live: 'hoi4-live-tools',
  imagegen: 'hoi4-imagegen-mcp',
  accel: 'hoi4-engine-accelerator',
};

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const latestUrl = (key) => `https://github.com/${OWNER}/${REPOS[key]}/releases/latest`;

async function fetchLatest(repo) {
  const headers = {
    Accept: 'application/vnd.github+json',
    'User-Agent': 'hoi4factory-site-build',
    'X-GitHub-Api-Version': '2022-11-28',
  };
  if (process.env.GITHUB_TOKEN) headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
  try {
    const res = await fetch(`https://api.github.com/repos/${OWNER}/${repo}/releases/latest`, {
      headers,
      signal: AbortSignal.timeout(15000),
    });
    if (res.status === 404) return { none: true };
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const j = await res.json();
    return {
      tag: String(j.tag_name || ''),
      date: String(j.published_at || '').slice(0, 10),
      url: typeof j.html_url === 'string' && j.html_url.startsWith('https://github.com/') ? j.html_url : null,
      assets: (j.assets || []).map((a) => ({
        name: String(a.name),
        size: Number(a.size) || 0,
        url: String(a.browser_download_url || ''),
      })).filter((a) => a.url.startsWith('https://github.com/')),
    };
  } catch (err) {
    console.warn(`warn: ${repo}: ${err.message}, using the plain latest-release link`);
    return null; // null = failed, fall back to the link
  }
}

const releases = {};
for (const key of Object.keys(REPOS)) {
  releases[key] = await fetchLatest(REPOS[key]);
  const r = releases[key];
  console.log(`${key.padEnd(9)} ${r === null ? 'fallback link' : r.none ? 'no release' : `${r.tag} ${r.date} ${r.assets.length} assets`}`);
}

const size = (n) => (n >= 1048576 ? `${(n / 1048576).toFixed(1)} MB` : `${Math.max(1, Math.round(n / 1024))} KB`);
const hidden = (name) => /^latest\.json$/i.test(name) || /\.sig$/i.test(name) || /\.app\.tar\.gz$/i.test(name);
const visibleAssets = (r) => (r && !r.none ? r.assets.filter((a) => !hidden(a.name)) : []);

const PLATFORMS = [
  { label: 'Windows', note: 'installer', test: (n) => /windows|win64|\.exe$|\.msi$/i.test(n) },
  { label: 'macOS, Apple silicon', note: 'disk image', test: (n) => /\.dmg$/i.test(n) && /arm64|aarch64|apple/i.test(n) },
  { label: 'macOS, Intel', note: 'disk image', test: (n) => /\.dmg$/i.test(n) && /x64|x86_64|intel|amd64/i.test(n) },
  { label: 'Linux, AppImage', note: 'portable', test: (n) => /appimage$/i.test(n) },
  { label: 'Linux, .deb', note: 'Debian and Ubuntu', test: (n) => /\.deb$/i.test(n) },
];

function labelFor(name) {
  for (const p of PLATFORMS) if (p.test(name)) return `${p.label} (${p.note})`;
  if (/sha256|checksum/i.test(name)) return 'Checksums';
  return name;
}

function verHtml(key) {
  const r = releases[key];
  if (!r || r.none || !r.tag) return '';
  const date = r.date ? `<span class="date">Released ${esc(r.date)}</span>` : '';
  return `<span class="ver">${esc(r.tag)}</span>${date}`;
}

function latestHref(key) {
  const r = releases[key];
  return r && !r.none && r.url ? r.url : latestUrl(key);
}

function platformsHtml(key) {
  const r = releases[key];
  const assets = visibleAssets(r);
  const items = PLATFORMS.map((p) => {
    const a = assets.find((x) => p.test(x.name));
    const href = a ? a.url : latestHref(key);
    const small = a ? `${p.note}, ${size(a.size)}` : p.note;
    return `<a class="btn" href="${esc(href)}"><svg class="icon" aria-hidden="true"><use href="#i-download"/></svg><span>${esc(p.label)}<br><small>${esc(small)}</small></span></a>`;
  });
  return `<div class="platforms" role="group" aria-label="Downloads by platform">${items.join('')}</div>`;
}

function filesHtml(key) {
  const r = releases[key];
  if (r && r.none) return '';
  const assets = visibleAssets(r);
  if (!assets.length) {
    return `<p><a href="${esc(latestHref(key))}">Open the latest release on GitHub</a></p>`;
  }
  const rows = assets.map((a) => `<tr><td>${esc(labelFor(a.name))}</td><td>${size(a.size)}</td><td><a href="${esc(a.url)}" aria-label="Download ${esc(labelFor(a.name))}">Download</a></td></tr>`).join('');
  return `<div class="tablewrap"><table class="files" aria-label="Files of the latest ${esc(key)} release"><thead><tr><th scope="col">File</th><th scope="col">Size</th><th scope="col"><span>Link</span></th></tr></thead><tbody>${rows}</tbody></table></div>`;
}

const anyOk = Object.values(releases).some((r) => r && !r.none);
const builtNote = anyOk
  ? `Release versions were read from GitHub on ${new Date().toISOString().slice(0, 10)}.`
  : 'Release buttons open each project\'s latest release page on GitHub.';

async function partial(name) {
  return (await readFile(path.join(srcDir, `_${name}.html`), 'utf8')).trimEnd();
}

function render(html, root, partials) {
  let out = html.replace(/\{\{>(\w+)\}\}/g, (_, n) => partials[n] ?? (() => { throw new Error(`missing partial ${n}`); })());
  out = out
    .replace(/\{\{root\}\}/g, root)
    .replace(/\{\{builtnote\}\}/g, esc(builtNote))
    .replace(/\{\{(ver|latest|platforms|files):(\w+)\}\}/g, (_, kind, key) => {
      if (!(key in REPOS)) throw new Error(`unknown release key ${key}`);
      return { ver: verHtml, latest: (k) => esc(latestHref(k)), platforms: platformsHtml, files: filesHtml }[kind](key);
    });
  out = out.replace(/<p>\s*<\/p>\n?/g, '');
  const left = out.match(/\{\{[^}]*\}\}/);
  if (left) throw new Error(`unfilled placeholder ${left[0]}`);
  return out;
}

// dist lies inside this folder: refuse to delete anything else
if (path.dirname(distDir) !== here || path.basename(distDir) !== 'dist') throw new Error('unsafe dist path');
await rm(distDir, { recursive: true, force: true });
await mkdir(distDir, { recursive: true });

const partials = {};
for (const n of ['icons', 'header', 'footer']) partials[n] = await partial(n);

for (const file of await readdir(srcDir)) {
  if (file.startsWith('_')) continue;
  const bytes = await readFile(path.join(srcDir, file));
  if (file.endsWith('.html')) {
    // 404.html is served at any path, so its links are absolute
    const root = file === '404.html' ? '/' : '';
    await writeFile(path.join(distDir, file), render(bytes.toString('utf8'), root, partials));
  } else {
    await writeFile(path.join(distDir, file), bytes);
  }
  console.log(`wrote dist/${file}`);
}
