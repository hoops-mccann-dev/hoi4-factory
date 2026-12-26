// Builds the static site: copies src to dist and fills release data from GitHub.
// Plain Node 22, no dependencies. Set GITHUB_TOKEN to raise the API rate limit.

import { readFile, writeFile, readdir, mkdir, rm, cp } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import { loadArticles, buildBlog, homeCard } from './blog/blog.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const srcDir = path.join(here, 'src');
// A preview builds somewhere else and does not ask GitHub (blog/preview.mjs).
const distDir = process.env.SITE_DIST ? path.resolve(process.env.SITE_DIST) : path.join(here, 'dist');
const OFFLINE = process.env.SITE_OFFLINE === '1';
const OWNER = 'hoopsmc';

// Config. The web edition of HOI4 Agentic Setup will move to https://app.hoi4factory.app later.
// The web edition is built from Setup's own repository and copied into dist/setup/ by the deploy.
// Web links are rendered only when the deploy sets SETUP_WEB_ENABLED=1.
const SETUP_WEB_URL = '/setup/';
const SETUP_WEB_ENABLED = process.env.SETUP_WEB_ENABLED === '1';
// A YouTube link (watch, youtu.be or embed). Empty shows the "coming soon" card.
const TUTORIAL_VIDEO_URL = (process.env.TUTORIAL_VIDEO_URL || '').trim() || '';
const CHANNEL_URL = 'https://www.youtube.com/@ChaosRedux';

// key -> repository name
const REPOS = {
  setup: 'HOI4-Mod-Setup',
  tools: 'hoi4-agent-tools',
  kit: 'agentic-hoi4-modding',
  live: 'hoi4-live-tools',
  imagegen: 'hoi4-imagegen-mcp',
  portraits: 'comfyui-hoi4-portraits',
  accel: 'hoi4-engine-accelerator',
  blender: 'hoi4-blender-tools',
  hse: 'hoi4-script-extender',
};

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const latestUrl = (key) => `https://github.com/${OWNER}/${REPOS[key]}/releases/latest`;

async function fetchLatest(repo) {
  if (OFFLINE) return null;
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
const hidden = (name) =>
  /^latest\.json$/i.test(name) || /\.sig$/i.test(name) || /\.app\.tar\.gz$/i.test(name) ||
  /^(container-image|npm-pack|release-identity)\.json$/i.test(name) || /^sha256sums/i.test(name) || /\.sha256$/i.test(name) || /checksums?/i.test(name);
const visibleAssets = (r) => (r && !r.none ? r.assets.filter((a) => !hidden(a.name)) : []);

// Same order everywhere: Windows, macOS Apple silicon, macOS Intel, Linux AppImage, Linux .deb
const PLATFORMS = [
  { label: 'Windows', note: 'installer', test: (n) => /windows|win64|\.exe$|\.msi$/i.test(n) },
  { label: 'macOS Apple silicon', note: 'disk image', test: (n) => /\.dmg$/i.test(n) && /arm64|aarch64|apple/i.test(n) },
  { label: 'macOS Intel', note: 'disk image', test: (n) => /\.dmg$/i.test(n) && /x64|x86_64|intel|amd64/i.test(n) },
  { label: 'Linux AppImage', note: 'portable', test: (n) => /appimage$/i.test(n) },
  { label: 'Linux .deb', note: 'Debian and Ubuntu', test: (n) => /\.deb$/i.test(n) },
];

// Friendly platform names for Rust target names and the other file names
function platformName(n) {
  if (/aarch64-apple-darwin|macos-arm64/i.test(n)) return 'macOS Apple silicon';
  if (/x86_64-apple-darwin|macos-x64/i.test(n)) return 'macOS Intel';
  if (/aarch64-unknown-linux/i.test(n)) return 'Linux ARM64';
  if (/x86_64-unknown-linux|linux-x64|linux-x86_64/i.test(n)) return 'Linux x64';
  if (/x86_64-pc-windows|windows-x64|win64/i.test(n)) return 'Windows x64';
  return '';
}
function formatName(n) {
  if (/\.tar\.gz$/i.test(n)) return 'tar.gz';
  if (/\.tgz$/i.test(n)) return 'tgz';
  if (/\.zip$/i.test(n)) return 'zip';
  if (/\.dmg$/i.test(n)) return 'disk image';
  if (/\.exe$/i.test(n)) return 'installer';
  if (/\.deb$/i.test(n)) return '.deb';
  if (/appimage$/i.test(n)) return 'AppImage';
  return '';
}

function labelFor(name, key) {
  if (key === 'setup') for (const p of PLATFORMS) if (p.test(name)) return `${p.label} (${p.note})`;
  if (key === 'portraits') {
    if (/\.exe$/i.test(name)) return 'Windows installer wizard (exe)';
    if (/runpod/i.test(name)) return 'RunPod runtime archive (tar.gz)';
    if (/\.zip$/i.test(name)) return 'Model-free ZIP for manual installs (zip)';
  }
  if (key === 'blender' && /\.zip$/i.test(name)) return 'Blender extension (zip)';
  if (key === 'hse' && /\.exe$/i.test(name)) return 'Windows installer (exe)';
  if (key === 'hse' && /\.zip$/i.test(name)) return 'Windows x64, manual install (zip)';
  const plat = platformName(name);
  const fmt = formatName(name);
  if (key === 'live' && plat) return `${plat}, native runtime${/Linux/.test(plat) ? ' for developers' : ''} (${fmt})`;
  if (key === 'live' && /\.zip$/i.test(name)) return 'Windows and Apple silicon Macs, installer package (zip)';
  if (key === 'tools' && /\.tgz$/i.test(name)) return 'npm package (tgz)';
  if (key === 'kit' && /\.zip$/i.test(name)) return 'Kit with skills, specialist agents and wiki (zip)';
  if (plat) return fmt ? `${plat} (${fmt})` : plat;
  return name;
}

function tagText(key) {
  const r = releases[key];
  if (!(r && !r.none && r.tag)) return '';
  // a tag such as package-2026-12-05.1 shows as its date
  const m = r.tag.match(/^package-(\d{4}-\d{2}-\d{2})(?:\.\d+)?$/);
  return m ? m[1] : r.tag;
}
function dateText(key) {
  const r = releases[key];
  return r && !r.none && r.date ? `Released ${r.date}` : '';
}
function verHtml(key) {
  if (releases[key] && releases[key].none) return '<span class="ver">No release yet</span>';
  const t = tagText(key);
  if (!t) return '';
  if (key === 'kit') return `<span class="ver">Released ${esc(t)}</span>`; // the kit's tag already is its date
  const live = key === 'setup';
  const d = dateText(key);
  return `<span class="ver${live ? ' js-ver' : ''}">${esc(t)}</span>${d ? `<span class="date${live ? ' js-date' : ''}">${esc(d)}</span>` : ''}`;
}

function latestHref(key) {
  const r = releases[key];
  return r && !r.none && r.url ? r.url : latestUrl(key);
}

function platformsHtml(key) {
  const r = releases[key];
  const assets = visibleAssets(r);
  const keys = ['win', 'mac-arm', 'mac-x64', 'linux', 'linux-deb'];
  const items = PLATFORMS.map((p, i) => {
    const a = assets.find((x) => p.test(x.name));
    const href = a ? a.url : latestHref(key);
    const small = a ? `${p.note}, ${size(a.size)}` : p.note;
    return `<a class="btn" data-p="${keys[i]}" data-note="${esc(p.note)}" href="${esc(href)}"><svg class="icon" aria-hidden="true"><use href="#i-download"/></svg><span>${esc(p.label)}<br><small>${esc(small)}</small></span></a>`;
  });
  return `<div class="platforms" role="group" aria-label="Downloads by platform">${items.join('')}</div>`;
}

function filesHtml(key) {
  const r = releases[key];
  if (r && r.none) return `<p class="note allfiles"><a href="https://github.com/${OWNER}/${REPOS[key]}">View the repository on GitHub</a>.</p>`;
  const assets = visibleAssets(r).filter((a) => !(key === 'live' && /native/i.test(a.name)));
  const all = `<p class="note allfiles"><a href="${esc(latestHref(key))}">All release files on GitHub</a>.</p>`;
  if (!assets.length) {
    return all;
  }
  const rank = (n) => { const i = ['Windows', 'macOS Apple', 'macOS Intel', 'Linux x64', 'Linux ARM'].findIndex((p) => platformName(n).startsWith(p)); return i < 0 ? 9 : i; };
  const rows = [...assets].sort((a, b) => rank(a.name) - rank(b.name)).map((a) => {
    const label = labelFor(a.name, key);
    return `<tr><td class="f-name">${esc(label)}</td><td class="f-size">${size(a.size)}</td><td class="f-link"><a href="${esc(a.url)}" aria-label="Download ${esc(label)}">Download</a></td></tr>`;
  }).join('');
  return `<div class="tablewrap"><table class="files" aria-label="Files of the latest ${esc(key)} release"><thead><tr><th scope="col">File</th><th scope="col">Size</th><th scope="col"><span>Link</span></th></tr></thead><tbody>${rows}</tbody></table></div>${all}`;
}

// data attributes for the hero download button: the script picks one by platform
function dlAttrs(key) {
  const assets = visibleAssets(releases[key]);
  const get = (i) => { const a = assets.find((x) => PLATFORMS[i].test(x.name)); return a ? a.url : ''; };
  const out = { win: get(0), 'mac-arm': get(1), 'mac-x64': get(2), linux: get(3), 'linux-deb': get(4) };
  return Object.entries(out).filter(([, v]) => v).map(([k, v]) => `data-${k}="${esc(v)}"`).join(' ');
}

// The three platform cards of the downloads page. The detected platform's card becomes the large one in site.js.
function dlCardsHtml() {
  const assets = visibleAssets(releases.setup);
  const find = (i) => assets.find((x) => PLATFORMS[i].test(x.name));
  const href = (i) => (find(i) ? find(i).url : latestHref('setup'));
  const btn = (i, key, short, long) => `<a class="btn" data-p="${key}" href="${esc(href(i))}"><svg class="icon" aria-hidden="true"><use href="#i-download"/></svg>${long ? `<span class="long">${long}</span><span class="short">${short}</span>` : short}</a>`;
  // parts: [platform index, data-p key, label]
  const sys = (pre, parts) => {
    const bits = parts.filter(([i]) => find(i)).map(([i, , label]) => `${label}${label ? ' ' : ''}${size(find(i).size)}`);
    if (!bits.length) return '';
    return `<p class="sys" data-pre="${esc(pre)}" data-parts="${parts.map(([, k, l]) => `${k}:${l}`).join(',')}">${esc(pre + bits.join(', '))}</p>`;
  };
  const card = (os, icon, name, text, buttons, sysLine, rec) => `<article class="dlcard${rec ? ' rec' : ''}" data-os="${os}"><span class="badge">Recommended</span><svg class="icon dlicon solid" aria-hidden="true"><use href="#${icon}"/></svg><h3>${name}</h3><p>${text}</p><div class="dlbtns">${buttons}</div>${sysLine}</article>`;
  return card('win', 'i-windows', 'Windows', 'The desktop app. It installs the other tools for you.', btn(0, 'win', 'Download', 'Download for Windows'), sys('Installer, ', [[0, 'win', '']]), true)
    + card('mac', 'i-apple', 'macOS', 'Desktop app for macOS.', btn(1, 'mac-arm', 'Apple silicon') + btn(2, 'mac-x64', 'Intel'), sys('Disk image, ', [[1, 'mac-arm', 'Apple silicon'], [2, 'mac-x64', 'Intel']]))
    + card('linux', 'i-linux', 'Linux', 'Desktop app for Linux.', btn(3, 'linux', 'AppImage') + btn(4, 'linux-deb', '.deb'), sys('', [[3, 'linux', 'AppImage'], [4, 'linux-deb', '.deb']]));
}

const VIDEOS = [
  { id: 'qdFbLO92dQI', title: 'One App, All HOI4 Tools', sub: 'HOI4 Agentic Setup', img: 'img/video-setup.webp', alt: 'Video thumbnail: One App, All HOI4 Tools, about HOI4 Agentic Setup' },
  { id: 'Dd36E_NK4rQ', title: 'HOI4 Agent Tools demo', sub: 'HOI4 Agent Tools', img: 'img/video-agent-tools.webp', alt: 'Video thumbnail: HOI4 Agent Tools demo' },
  { id: '4ko6f-icwDc', title: 'HOI4 Imagegen trailer', sub: 'HOI4 Imagegen', img: 'img/video-imagegen.webp', alt: 'Video thumbnail: HOI4 Imagegen trailer' },
  { id: 't4cwY4u5UUU', title: 'Real photos into HOI4 portraits', sub: 'HOI4 Portraits for ComfyUI', img: 'img/video-comfy-portraits.webp', alt: 'Video thumbnail: turning real photos into HOI4 portraits with ComfyUI' },
  { id: '9iUFX7QhcKs', title: 'Custom 3D units from one picture', sub: 'Agentic HOI4 Modding kit', img: 'img/video-3d-units.webp', alt: 'Video thumbnail: custom 3D units for a HOI4 mod from one picture' },
];
const TUTORIAL = 'Zero-to-Hero tutorial';
const PLAY = '<svg class="icon vplay" aria-hidden="true"><use href="#i-play-solid"/></svg>';
const watch = (id) => `https://www.youtube.com/watch?v=${id}`;

function smallCard(v) {
  return `<a class="vcard" href="${watch(v.id)}"><span class="vthumb"><img src="${v.img}" width="1280" height="720" alt="${esc(v.alt)}">${PLAY}</span><span class="vtitle">${esc(v.title)}<em>${esc(v.sub)}</em></span></a>`;
}

// One big card and a list of three. The big card is the Zero-to-Hero tutorial once its URL is set,
// otherwise the published setup video, and the tutorial is a small "coming soon" item.
function videoHtml() {
  const m = TUTORIAL_VIDEO_URL.match(/(?:youtu\.be\/|[?&]v=|\/embed\/)([\w-]{11})/);
  let big;
  let list;
  if (m) {
    big = `<div class="vbig"><div class="vstage"><iframe src="https://www.youtube-nocookie.com/embed/${m[1]}" title="${TUTORIAL}" allow="accelerometer; encrypted-media; gyroscope; picture-in-picture; fullscreen" referrerpolicy="strict-origin-when-cross-origin" allowfullscreen></iframe></div><div class="vtext"><h3>${TUTORIAL}</h3><p>HOI4 Agentic Setup</p></div></div>`;
    list = VIDEOS.map(smallCard).join('');
  } else {
    const v = VIDEOS[0];
    big = `<div class="vbig"><a class="vstage" href="${watch(v.id)}" data-yt="${v.id}" aria-label="Play ${esc(v.title)}"><img src="${v.img}" width="1280" height="720" alt="${esc(v.alt)}">${PLAY}</a><div class="vtext"><h3>${esc(v.title)}</h3><p>${esc(v.sub)}</p></div></div>`;
    list = VIDEOS.slice(1).map(smallCard).join('') + `<div class="vcard soon"><span class="vtitle">${TUTORIAL}<em>Coming soon</em></span></div>`;
  }
  return `<div class="videos">${big}<div class="vlist">${list}</div></div>`;
}

// Tutorials page: the large card, then the published videos as rows.
function tutorialHtml() {
  const m = TUTORIAL_VIDEO_URL.match(/(?:youtu\.be\/|[?&]v=|\/embed\/)([\w-]{11})/);
  if (m) {
    return `<div class="vbig tutbig"><div class="vstage"><iframe src="https://www.youtube-nocookie.com/embed/${m[1]}" title="${TUTORIAL}" allow="accelerometer; encrypted-media; gyroscope; picture-in-picture; fullscreen" referrerpolicy="strict-origin-when-cross-origin" allowfullscreen></iframe></div><div class="vtext"><h2>${TUTORIAL}</h2><p>HOI4 Agentic Setup</p></div></div>`;
  }
  return `<a class="soonbig" href="${esc(CHANNEL_URL)}"><span class="badge">Coming soon</span><h2>${TUTORIAL}</h2><p>The full tutorial will appear here as soon as it is published. Follow the YouTube channel to see it first.</p></a>`;
}
const winHref = () => { const a = visibleAssets(releases.setup).find((x) => PLATFORMS[0].test(x.name)); return a ? a.url : '/downloads'; };
function homeVideosHtml() {
  return VIDEOS.map((v, i) => `<a class="hvid" href="${watch(v.id)}"><span class="vthumb"><img src="${v.img}" width="1280" height="720"${i >= 3 ? ' loading="lazy"' : ''} alt="${esc(v.alt)}">${PLAY}</span><strong>${esc(v.title)}</strong><span class="hdesc">${esc(v.sub)}</span></a>`).join('');
}
const ARROW = '<svg class="icon rarrow" aria-hidden="true"><use href="#i-arrow"/></svg>';
function videoRowsHtml() {
  return VIDEOS.map((v) => `<a class="row vid" href="${watch(v.id)}"><span class="vthumb"><img src="${v.img}" width="1280" height="720" alt="${esc(v.alt)}">${PLAY}</span><div class="rtext"><strong>${esc(v.title)}</strong><span>${esc(v.sub)}</span></div>${ARROW}</a>`).join('');
}

// Releases page: the last 6 stable HOI4 Agentic Setup releases, read from GitHub at build time.
function stripMd(s) {
  return s
    .replace(/!?\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/<[^>]+>/g, '')
    .replace(/(\*\*|__|\*|_|`)/g, '')
    .replace(/\s+[\u2014\u2013]\s+/g, ', ')
    .replace(/[\u2014\u2013]/g, '-')
    .replace(/;/g, ',')
    .replace(/\s+/g, ' ')
    .trim();
}
function mainPoints(body) {
  const out = [];
  for (const line of String(body || '').split(/\r?\n/)) {
    if (!/^[-*+]\s+/.test(line)) continue; // top-level bullets only
    let t = stripMd(line.replace(/^[-*+]\s+(\[[ xX]\]\s+)?/, ''));
    if (!t || /^full changelog/i.test(t) || /\.(exe|dmg|deb|appimage|msi|zip|tgz|gz|sig|json)\b/i.test(t)) continue; // skip file lists
    // Long points keep only their first full sentence, never a cut mid-sentence.
    if (t.length > 170) { const m = t.match(/^.+?[.!?](?=\s|$)/); if (m) t = m[0]; }
    out.push(t);
    if (out.length === 5) break;
  }
  return out;
}
async function fetchReleaseList(repo) {
  if (OFFLINE) return [];
  const headers = { Accept: 'application/vnd.github+json', 'User-Agent': 'hoi4factory-site-build', 'X-GitHub-Api-Version': '2022-11-28' };
  if (process.env.GITHUB_TOKEN) headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
  try {
    const res = await fetch(`https://api.github.com/repos/${OWNER}/${repo}/releases?per_page=30`, { headers, signal: AbortSignal.timeout(15000) });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const j = await res.json();
    return j
      .filter((r) => !r.prerelease && !r.draft && !/web-edition/i.test(String(r.tag_name)) && typeof r.html_url === 'string' && r.html_url.startsWith('https://github.com/'))
      .slice(0, 6)
      .map((r) => ({ tag: String(r.tag_name), date: String(r.published_at || '').slice(0, 10), url: r.html_url, points: mainPoints(r.body) }));
  } catch (err) {
    console.warn(`warn: release list: ${err.message}, the releases page shows only the latest-release link`);
    return [];
  }
}
const releaseList = await fetchReleaseList(REPOS.setup);
console.log(`release list ${releaseList.length}: ${releaseList.map((r) => r.tag).join(', ')}`);

const niceDate = (d) => { const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(d); return m ? `${["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"][+m[2] - 1]} ${+m[3]}, ${m[1]}` : d; };
function releasesHtml() {
  const first = releaseList[0];
  const url = first ? first.url : latestUrl('setup');
  const tag = first ? first.tag : tagText('setup');
  const date = first ? first.date : (releases.setup && releases.setup.date) || '';
  const points = first && first.points.length ? `<ul class="points">${first.points.map((p) => `<li><svg class="icon" aria-hidden="true"><use href="#i-check"/></svg><span>${esc(p)}</span></li>`).join('')}</ul>` : '';
  const head = `<div class="relhead">${tag ? `<h2>${esc(tag)}</h2>` : '<h2>HOI4 Agentic Setup</h2>'}<span class="pill okpill">Latest</span>${date ? `<span class="reldate">${esc(niceDate(date))}</span>` : ''}</div><p class="relline">The latest release of HOI4 Agentic Setup.</p>`;
  const latest = `<article class="relcard">${head}${points}<div class="actions relbtns"><a class="btn primary big" id="dl-primary" href="/downloads" ${dlAttrs('setup')}><svg class="icon" aria-hidden="true"><use href="#i-download"/></svg><span id="dl-label">Download${tag ? ' ' + esc(tag) : ''}</span></a><a class="btn big" href="${esc(url)}"><svg class="icon" aria-hidden="true"><use href="#i-book"/></svg>View changelog</a></div></article>`;
  const prev = releaseList.slice(1);
  const rows = prev.length
    ? `<h2 class="subhead">Previous releases</h2><div class="rows">${prev.map((r) => `<a class="row slim" href="${esc(r.url)}"><strong>${esc(r.tag)}</strong><span class="rdate">${esc(niceDate(r.date))}</span>${ARROW}</a>`).join('')}</div>`
    : '';
  return latest + rows;
}

const articles = await loadArticles();

const builtNote = `Updated ${new Date().toISOString().slice(0, 10)}`;

async function partial(name) {
  return (await readFile(path.join(srcDir, `_${name}.html`), 'utf8')).trimEnd();
}

function render(html, root, partials, page) {
  let out = html.replace(/\{\{>(\w+)\}\}/g, (_, n) => partials[n] ?? (() => { throw new Error(`missing partial ${n}`); })());
  out = out
    .replace(/\{\{web\}\}([\s\S]*?)\{\{\/web\}\}/g, (_, inner) => (SETUP_WEB_ENABLED ? inner : ''))
    .replace(/\{\{noweb\}\}([\s\S]*?)\{\{\/noweb\}\}/g, (_, inner) => (SETUP_WEB_ENABLED ? '' : inner))
    .replace(/\{\{blog\}\}([\s\S]*?)\{\{\/blog\}\}/g, (_, inner) => (articles.length ? inner : ''))
    .replace(/\{\{blogcard\}\}/g, () => homeCard(articles))
    .replace(/\{\{cur:([\w-]+)\}\}/g, (_, p) => (p === page ? ' aria-current="page"' : ''))
    .replace(/\{\{dlcards\}\}/g, () => dlCardsHtml())
    .replace(/\{\{root\}\}/g, root)
    .replace(/\{\{builtnote\}\}/g, esc(builtNote))
    .replace(/\{\{weburl\}\}/g, esc(SETUP_WEB_URL))
    .replace(/\{\{video\}\}/g, () => videoHtml())
    .replace(/\{\{homevideos\}\}/g, () => homeVideosHtml())
    .replace(/\{\{winurl\}\}/g, () => esc(winHref()))
    .replace(/\{\{tutorial\}\}/g, () => tutorialHtml())
    .replace(/\{\{videorows\}\}/g, () => videoRowsHtml())
    .replace(/\{\{releasepage\}\}/g, () => releasesHtml())
    .replace(/\{\{channel\}\}/g, esc(CHANNEL_URL))
    .replace(/\{\{(tag|date):(\w+)\}\}/g, (_, kind, key) => {
      if (!(key in REPOS)) throw new Error(`unknown release key ${key}`);
      return esc(kind === 'tag' ? tagText(key) : dateText(key));
    })
    .replace(/\{\{(ver|latest|platforms|files|dl):(\w+)\}\}/g, (_, kind, key) => {
      if (!(key in REPOS)) throw new Error(`unknown release key ${key}`);
      return { ver: verHtml, latest: (k) => esc(latestHref(k)), platforms: platformsHtml, files: filesHtml, dl: dlAttrs }[kind](key);
    });
  out = out.replace(/<p>\s*<\/p>\n?/g, '');
  const left = out.match(/\{\{[^}]*\}\}/);
  if (left) throw new Error(`unfilled placeholder ${left[0]}`);
  return out;
}

// refuse to delete anything but a folder named dist
if (path.basename(distDir) !== 'dist' || (!process.env.SITE_DIST && path.dirname(distDir) !== here)) throw new Error('unsafe dist path');
// keep dist/setup/ (the web edition, copied in by the deploy), clear everything else
await mkdir(distDir, { recursive: true });
for (const e of await readdir(distDir)) if (e !== 'setup') await rm(path.join(distDir, e), { recursive: true, force: true });
console.log(`web edition links: ${SETUP_WEB_ENABLED ? 'on' : 'off'}`);

const partials = {};
for (const n of ['icons', 'header', 'footer']) partials[n] = await partial(n);

// pictures: copy every file of src/img
let imgNames = [];
try { imgNames = await readdir(path.join(srcDir, 'img')); } catch { /* none */ }
if (imgNames.length) {
  await cp(path.join(srcDir, 'img'), path.join(distDir, 'img'), { recursive: true });
}

// The Steam Workshop pages show these pictures from their own site, which asks for them with CORS.
await writeFile(path.join(distDir, '_headers'), '/img/workshop/*\n  Access-Control-Allow-Origin: *\n  Cache-Control: public, max-age=86400\n');

for (const file of await readdir(srcDir)) {
  if (file.startsWith('_') || file === 'img') continue;
  const bytes = await readFile(path.join(srcDir, file));
  if (file.endsWith('.html')) {
    // 404.html is served at any path, so its links are absolute
    const root = file === '404.html' ? '/' : '';
    await writeFile(path.join(distDir, file), render(bytes.toString('utf8'), root, partials, file.replace(/\.html$/, '')));
  } else {
    await writeFile(path.join(distDir, file), bytes);
  }
  console.log(`wrote dist/${file}`);
}

await buildBlog(articles, distDir, (html) => render(html, '/', partials, 'blog'));
