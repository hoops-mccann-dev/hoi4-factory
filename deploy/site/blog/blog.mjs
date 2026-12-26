// The blog: every folder in articles/ is one article (index.md, pictures, drawings/). See README.md for the format.
// build.mjs calls loadArticles and buildBlog. Without an article the site has no blog page, link or card.
// BLOG_DRAFTS=<folder> adds the articles of that folder, for a preview of texts that are not public yet.
import { readFile, writeFile, readdir, mkdir, copyFile } from 'node:fs/promises';
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const ORIGIN = 'https://hoi4factory.app';
const AUTHOR = 'Hoops McCann';
const TITLE = 'HOI4 Factory blog';
const LEAD = 'How the tools work inside, what they made, and what is new.';
export const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const icon = (n) => `<svg class="icon" aria-hidden="true"><use href="#i-${n}"/></svg>`;
const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
const longDate = (d) => { const [y, m, day] = d.split('-').map(Number); return `${MONTHS[m - 1]} ${day}, ${y}`; };
const slugify = (s) => s.toLowerCase().replace(/<[^>]+>|&\w+;/g, '').replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');

// width and height of a picture, so that the page does not jump while it loads
function sizeOf(file) {
  const b = readFileSync(file);
  if (file.endsWith('.svg')) { const m = b.toString('utf8', 0, 2000).match(/viewBox="0 0 ([\d.]+) ([\d.]+)"/); return m ? [Math.round(m[1]), Math.round(m[2])] : [1000, 600]; }
  if (b.toString('latin1', 1, 4) === 'PNG') return [b.readUInt32BE(16), b.readUInt32BE(20)];
  if (b.toString('latin1', 0, 3) === 'GIF') return [b.readUInt16LE(6), b.readUInt16LE(8)];
  if (b.toString('latin1', 8, 12) === 'WEBP') {
    const kind = b.toString('latin1', 12, 16);
    if (kind === 'VP8X') return [1 + b.readUIntLE(24, 3), 1 + b.readUIntLE(27, 3)];
    if (kind === 'VP8L') { const n = b.readUInt32LE(21); return [(n & 0x3fff) + 1, ((n >> 14) & 0x3fff) + 1]; }
    return [b.readUInt16LE(26) & 0x3fff, b.readUInt16LE(28) & 0x3fff];
  }
  for (let i = 2; i < b.length;) { // JPEG
    const mark = b[i + 1];
    if (mark >= 0xc0 && mark <= 0xcf && ![0xc4, 0xc8, 0xcc].includes(mark)) return [b.readUInt16BE(i + 7), b.readUInt16BE(i + 5)];
    i += 2 + b.readUInt16BE(i + 2);
  }
  throw new Error(`no size found in ${file}`);
}

function frontMatter(text, file) {
  const m = text.replace(/\r/g, '').match(/^---\n([\s\S]*?)\n---\n([\s\S]*)$/);
  if (!m) throw new Error(`${file}: no front matter`);
  const data = {};
  for (const line of m[1].split('\n')) {
    const p = line.match(/^(\w+):\s*(.*)$/);
    if (p) data[p[1]] = p[2].trim().replace(/^"(.*)"$/, '$1').replace(/\\"/g, '"');
  }
  return { data, body: m[2] };
}

// Hearts of Iron IV script and JSON share enough shape for one small highlighter
function colour(code, lang) {
  if (!/^(hoi4|json|js)$/.test(lang)) return esc(code);
  return code.split('\n').map((line) => {
    let out = '';
    let rest = line;
    while (rest) {
      let m;
      if (lang === 'hoi4' && (m = rest.match(/^#.*/))) out += `<i class="c">${esc(m[0])}</i>`;
      else if ((m = rest.match(/^"(?:[^"\\]|\\.)*"(?=\s*:)/))) out += `<i class="k">${esc(m[0])}</i>`;
      else if ((m = rest.match(/^"(?:[^"\\]|\\.)*"?/))) out += `<i class="s">${esc(m[0])}</i>`;
      else if ((m = rest.match(/^[\w.@:-]+(?=\s*[=<>])/))) out += `<i class="k">${esc(m[0])}</i>`;
      else if ((m = rest.match(/^-?\d+(?:\.\d+)?\b|^(?:yes|no|true|false|null)\b/))) out += `<i class="n">${esc(m[0])}</i>`;
      else if ((m = rest.match(/^[\w.@-]+|^[^\w"#@-]+|^./))) out += esc(m[0]);
      rest = rest.slice(m[0].length);
    }
    return out;
  }).join('\n');
}

function inline(text, ctx) {
  const codes = [];
  let t = text.replace(/`([^`]+)`/g, (_, c) => { codes.push(`<code>${esc(c)}</code>`); return `@@${codes.length - 1}@@`; });
  t = esc(t)
    .replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (_, label, href) => {
      const own = href.match(/^\/blog\/([\w-]+)/);
      if (own && !ctx.slugs.has(own[1])) { ctx.later.add(own[1]); return label; } // an article that is not public yet stays plain text
      return `<a href="${href}"${/^https?:/.test(href) && !href.startsWith(ORIGIN) ? ' rel="noopener"' : ''}>${label}</a>`;
    })
    .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
    .replace(/(^|[\s(])\*([^*\s][^*]*)\*/g, '$1<em>$2</em>');
  return t.replace(/@@(\d+)@@/g, (_, n) => codes[n]);
}

const attrs = (s) => Object.fromEntries([...s.matchAll(/(\w+)="([^"]*)"/g)].map((m) => [m[1], m[2]]));

function media(ctx, src, alt) {
  const file = path.join(ctx.dir, src);
  if (!existsSync(file)) throw new Error(`${ctx.slug}: ${src} is missing`);
  if (!alt) throw new Error(`${ctx.slug}: ${src} has no alt text`);
  ctx.files.add(src);
  const url = `/blog/${ctx.slug}/${src}`;
  if (/\.(mp4|webm)$/.test(src)) {
    const poster = src.replace(/\.\w+$/, '.jpg');
    const [w, h] = sizeOf(path.join(ctx.dir, poster));
    ctx.files.add(poster);
    return `<video class="loop" src="${url}" data-poster="/blog/${ctx.slug}/${poster}" width="${w}" height="${h}" muted loop playsinline controls preload="none" aria-label="${esc(alt)}"></video>`;
  }
  const [w, h] = sizeOf(file);
  return `<a class="zoom" href="${url}" data-zoom><img src="${url}" width="${w}" height="${h}" loading="lazy" decoding="async" alt="${esc(alt)}"></a>`;
}
const caption = (t, ctx) => (t ? `<figcaption>${inline(t, ctx)}</figcaption>` : '');

function drawing(ctx, a) {
  const base = `drawings/${a.name}`;
  const file = (n) => path.join(ctx.dir, n);
  if (!existsSync(file(`${base}.svg`))) throw new Error(`${ctx.slug}: drawing ${a.name} is missing`);
  if (!a.alt) throw new Error(`${ctx.slug}: drawing ${a.name} has no alt text`);
  const phone = existsSync(file(`${base}-phone.svg`));
  if (!phone) console.warn(`warn: ${ctx.slug}: drawing ${a.name} has no phone version`);
  ctx.files.add(`${base}.svg`).add(`${base}.excalidraw`);
  const [w, h] = sizeOf(file(`${base}.svg`));
  const url = `/blog/${ctx.slug}/${base}`;
  let small = '';
  if (phone) {
    ctx.files.add(`${base}-phone.svg`).add(`${base}-phone.excalidraw`);
    const [pw, ph] = sizeOf(file(`${base}-phone.svg`));
    small = `<source media="(max-width: 700px)" srcset="${url}-phone.svg" width="${pw}" height="${ph}">`;
  }
  const img = `<picture>${small}<img src="${url}.svg" width="${w}" height="${h}" loading="lazy" decoding="async" alt="${esc(a.alt)}"></picture>`;
  const cap = `<figcaption>${inline(a.caption || '', ctx)} <a class="dsource" href="${url}.excalidraw" download>Excalidraw source</a></figcaption>`;
  if (!existsSync(file(`${base}.steps.json`))) return `<figure class="fig wide drawing"><a class="zoom" href="${url}.svg" data-zoom>${img}</a>${cap}</figure>`;
  // a drawing to click through: a light moves over the parts, the text below says what happens there
  const json = (n) => JSON.parse(readFileSync(file(n), 'utf8'));
  const steps = json(`${base}.steps.json`);
  const spots = json(`${base}.spots.json`);
  const spotsPhone = phone ? json(`${base}-phone.spots.json`) : spots;
  for (const s of steps) if (!spots[s.at] || !spotsPhone[s.at]) throw new Error(`${ctx.slug}: ${a.name}: no part ${s.at}`);
  const at = (set) => steps.map((s) => set[s.at].join(' ')).join('|');
  return `<figure class="fig wide drawing walk" data-spots="${at(spots)}" data-spots-phone="${at(spotsPhone)}"><div class="stage">${img}<span class="lamp" aria-hidden="true"></span></div>`
    + `<div class="walkbar"><div class="wbtns"><button type="button" class="wprev" aria-label="Previous step">${icon('arrow')}</button><button type="button" class="wplay" aria-label="Play all steps">${icon('play-solid')}</button><button type="button" class="wnext" aria-label="Next step">${icon('arrow')}</button></div>`
    + `<ol class="wsteps" aria-live="polite">${steps.map((s, i) => `<li${i ? '' : ' class="on"'}><strong><span>${i + 1}/${steps.length}</span> ${esc(s.title)}</strong><p>${inline(s.text, ctx)}</p></li>`).join('')}</ol></div>${cap}</figure>`;
}

function fence(info, code) {
  const [, lang = '', label = ''] = info.match(/^(\S*)\s*(.*)$/) || [];
  const name = label || { hoi4: 'HOI4 script', json: 'JSON' }[lang] || '';
  return `<div class="code${/^(hoi4|json|js)$/.test(lang) ? '' : ' plain'}"><div class="cbar"><span>${esc(name)}</span><button type="button" class="copy">Copy</button></div><pre tabindex="0"><code>${colour(code, lang)}</code></pre></div>`;
}

const NOTES = { NOTE: 'Note', TIP: 'Tip', LIMIT: 'Limit', FAULT: 'What went wrong' };

const BLOCKS = {
  figure: (a, ctx) => `<figure class="fig ${a.size || 'wide'}">${media(ctx, a.src, a.alt)}${caption(a.caption, ctx)}</figure>`,
  pair: (a, ctx) => `<figure class="fig wide pair"><div class="cols"><div>${media(ctx, a.left, a.leftAlt)}<span class="plabel">${esc(a.leftLabel)}</span></div><div>${media(ctx, a.right, a.rightAlt)}<span class="plabel">${esc(a.rightLabel)}</span></div></div>${caption(a.caption, ctx)}</figure>`,
  row: (a, ctx) => {
    const src = a.src.split(/\s*,\s*/);
    const alt = a.alt.split(/\s*\|\s*/);
    if (src.length !== alt.length) throw new Error(`${ctx.slug}: ::row needs one alt text for each picture`);
    return `<figure class="fig wide strip"><div class="cols" style="--n:${src.length}">${src.map((p, k) => media(ctx, p, alt[k])).join('')}</div>${caption(a.caption, ctx)}</figure>`;
  },
  drawing: (a, ctx) => drawing(ctx, a),
  youtube: (a, ctx) => `<figure class="fig wide"><div class="yt"><iframe src="https://www.youtube-nocookie.com/embed/${esc(a.id)}" title="${esc(a.title)}" loading="lazy" allow="encrypted-media; picture-in-picture; fullscreen" allowfullscreen></iframe></div>${caption(a.caption, ctx)}</figure>`,
};

const ITEM = /^(\s*)(?:[-*]|\d+\.)\s+(.*)$/;

function markdown(src, ctx) {
  const lines = src.split('\n');
  const out = [];
  const list = (start) => { // one list, with lists inside it
    const tag = /^\s*\d/.test(lines[start]) ? 'ol' : 'ul';
    const pad = lines[start].match(ITEM)[1].length;
    const items = [];
    let i = start;
    while (i < lines.length) {
      const m = lines[i].match(ITEM);
      if (m && m[1].length > pad) {
        const [html, next] = list(i);
        items[items.length - 1] += html;
        i = next;
      } else if (m && m[1].length === pad) {
        items.push(inline(m[2], ctx));
        i++;
      } else if (!m && /^\s{2,}\S/.test(lines[i])) {
        items[items.length - 1] += ` ${inline(lines[i].trim(), ctx)}`;
        i++;
      } else break;
    }
    return [`<${tag}>${items.map((t) => `<li>${t}</li>`).join('')}</${tag}>`, i];
  };
  for (let i = 0; i < lines.length;) {
    const line = lines[i];
    let m;
    if (!line.trim()) { i++; continue; }
    if ((m = line.match(/^```(.*)$/))) {
      const code = [];
      for (i++; i < lines.length && !lines[i].startsWith('```'); i++) code.push(lines[i]);
      i++;
      out.push(fence(m[1].trim(), code.join('\n')));
    } else if ((m = line.match(/^:::sides\s*(.*)$/))) { // two blocks beside each other: what was asked, what came back
      const inner = [];
      for (i++; i < lines.length && lines[i].trim() !== ':::'; i++) inner.push(lines[i]);
      i++;
      out.push(`<figure class="fig wide sides"><div class="cols">${markdown(inner.join('\n'), ctx)}</div>${caption(attrs(m[1]).caption, ctx)}</figure>`);
    } else if ((m = line.match(/^::(\w+)\s*(.*)$/))) {
      if (!BLOCKS[m[1]]) throw new Error(`${ctx.slug}: unknown block ::${m[1]}`);
      out.push(BLOCKS[m[1]](attrs(m[2]), ctx));
      i++;
    } else if ((m = line.match(/^(#{2,3})\s+(.*)$/))) {
      const text = inline(m[2], ctx);
      const id = slugify(text);
      const level = m[1].length;
      if (level === 2) ctx.toc.push({ id, text });
      out.push(`<h${level} id="${id}">${text}<a class="hlink" href="#${id}" aria-label="Link to this part">#</a></h${level}>`);
      i++;
    } else if (line.startsWith('>')) {
      const q = [];
      for (; i < lines.length && lines[i].startsWith('>'); i++) q.push(lines[i].replace(/^>\s?/, ''));
      const kind = (q[0].match(/^\[!(\w+)\]$/) || [])[1];
      if (kind && !NOTES[kind]) throw new Error(`${ctx.slug}: unknown note ${kind}`);
      out.push(kind ? `<aside class="call is-${kind.toLowerCase()}"><p class="ctitle">${NOTES[kind]}</p>${markdown(q.slice(1).join('\n'), ctx)}</aside>` : `<blockquote>${markdown(q.join('\n'), ctx)}</blockquote>`);
    } else if (line.startsWith('|')) {
      const rows = [];
      for (; i < lines.length && lines[i].startsWith('|'); i++) rows.push(lines[i].replace(/^\||\|\s*$/g, '').split('|').map((c) => inline(c.trim(), ctx)));
      const plainHead = rows[0].map((c) => c.replace(/<[^>]+>/g, '').replace(/"/g, '&quot;')); // names the value when a row is stacked on a phone
      const row = (r, tag) => `<tr>${r.map((c, k) => `<${tag}${tag === 'td' && k ? ` data-label="${plainHead[k]}"` : ''}>${c}</${tag}>`).join('')}</tr>`;
      out.push(`<div class="fig wide ptable${rows[0].length > 2 ? ' many' : ''}"><table><thead>${row(rows[0], 'th')}</thead><tbody>${rows.slice(2).map((r) => row(r, 'td')).join('')}</tbody></table></div>`);
    } else if (ITEM.test(line)) {
      const [html, next] = list(i);
      out.push(html);
      i = next;
    } else {
      const p = [];
      for (; i < lines.length && lines[i].trim() && !/^(```|::|#{2,3}\s|>|\|)/.test(lines[i]) && !ITEM.test(lines[i]); i++) p.push(lines[i].trim());
      if (!p.length) throw new Error(`${ctx.slug}: cannot read line: ${line}`);
      out.push(`<p>${inline(p.join(' '), ctx)}</p>`);
    }
  }
  return out.join('\n');
}

export async function loadArticles() {
  const found = [];
  for (const d of [path.join(here, 'articles'), process.env.BLOG_DRAFTS]) {
    if (!d || !existsSync(d)) continue;
    for (const e of await readdir(d, { withFileTypes: true })) {
      const file = path.join(d, e.name, 'index.md');
      if (!e.isDirectory() || !existsSync(file)) continue;
      const { data, body } = frontMatter(await readFile(file, 'utf8'), file);
      for (const k of ['title', 'short', 'date', 'kind', 'topic', 'cover', 'coverAlt']) if (!data[k]) throw new Error(`${file}: ${k} is missing`);
      found.push({ slug: e.name, dir: path.join(d, e.name), body, order: 0, ...data });
    }
  }
  found.sort((a, b) => b.date.localeCompare(a.date) || Number(b.order) - Number(a.order));
  const slugs = new Set(found.map((a) => a.slug));
  for (const a of found) {
    const ctx = { slug: a.slug, dir: a.dir, slugs, toc: [], files: new Set([a.cover]), later: new Set() };
    a.html = markdown(a.body, ctx);
    a.toc = ctx.toc;
    a.files = ctx.files;
    a.coverSize = sizeOf(path.join(a.dir, a.cover));
    a.words = a.body.replace(/```[\s\S]*?```|^:.*$/gm, ' ').replace(/[#>*|`]/g, ' ').split(/\s+/).filter(Boolean).length;
    a.minutes = Math.max(1, Math.round(a.words / 220));
    if (ctx.later.size) console.log(`${a.slug}: links wait for ${[...ctx.later].join(', ')}`);
  }
  return found;
}

const coverUrl = (a) => `/blog/${a.slug}/${a.cover}`;
const meta = (a) => `<span class="btopic">${esc(a.topic)}</span><time datetime="${a.date}">${longDate(a.date)}</time><span>${a.minutes} min read</span>`;
const card = (a, eager) => `<a class="bcard" href="/blog/${a.slug}"><span class="bpic"><img src="${coverUrl(a)}" width="${a.coverSize[0]}" height="${a.coverSize[1]}"${eager ? '' : ' loading="lazy"'} decoding="async" alt="${esc(a.coverAlt)}"></span><span class="bbody"><span class="bmeta">${meta(a)}</span><strong>${esc(a.title)}</strong><span class="bshort">${esc(a.short)}</span></span></a>`;

// The newest article on the home page
export const homeCard = (articles) => (articles.length ? `<section class="hsec" aria-labelledby="h-blog"><div class="wrap">
  <h2 id="h-blog">From the blog</h2>
  <div class="blist first">${card(articles[0])}</div>
  <p class="more-link note"><a class="more" href="/blog">All articles<svg class="icon rarrow" aria-hidden="true"><use href="#i-arrow"/></svg></a></p>
</div></section>` : '');

const headTags = ({ title, text, url, image, size, article }) => `<title>${esc(title)}</title>
<meta name="description" content="${esc(text)}">
<link rel="canonical" href="${ORIGIN}${url}">
<meta property="og:type" content="${article ? 'article' : 'website'}">
<meta property="og:site_name" content="HOI4 Factory">
<meta property="og:title" content="${esc(article ? article.title : title)}">
<meta property="og:description" content="${esc(text)}">
<meta property="og:url" content="${ORIGIN}${url}">
<meta property="og:image" content="${ORIGIN}${image}">
<meta property="og:image:width" content="${size[0]}">
<meta property="og:image:height" content="${size[1]}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="${esc(article ? article.title : title)}">
<meta name="twitter:description" content="${esc(text)}">
<meta name="twitter:image" content="${ORIGIN}${image}">${article ? `
<meta property="article:published_time" content="${article.date}">
<script type="application/ld+json">${JSON.stringify({ '@context': 'https://schema.org', '@type': 'BlogPosting', headline: article.title, datePublished: article.date, dateModified: article.updated || article.date, author: { '@type': 'Person', name: AUTHOR }, image: ORIGIN + image, description: text }).replace(/</g, '\\u003c')}</script>` : ''}`;

const page = (head, main) => `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
${head}
<meta name="theme-color" content="#070a16">
<link rel="icon" href="/brand-mark.png" type="image/png">
<link rel="alternate" type="application/rss+xml" title="${TITLE}" href="/blog/feed.xml">
<link rel="stylesheet" href="/style.css">
<link rel="stylesheet" href="/blog.css">
</head>
<body>
{{>icons}}
{{>header}}
<main id="main">
${main}
</main>
{{>footer}}
<script src="/site.js"></script>
<script src="/blog.js"></script>
</body>
</html>
`;

function articlePage(a, all) {
  const near = all.filter((x) => x !== a).sort((x, y) => Number(y.slug === a.next) - Number(x.slug === a.next));
  const toc = a.toc.map((t) => `<li><a href="#${t.id}">${t.text}</a></li>`).join('');
  return page(headTags({ title: `${a.title} | HOI4 Factory`, text: a.short, url: `/blog/${a.slug}`, image: coverUrl(a), size: a.coverSize, article: a }), `<article class="post">
<header class="phead"><div class="wrap">
  <p class="bmeta">${meta(a)}</p>
  <h1>${esc(a.title)}</h1>
  <p class="lead">${esc(a.short)}</p>
  <p class="byline">By ${AUTHOR}${a.updated && a.updated !== a.date ? `, updated ${longDate(a.updated)}` : ''}</p>
  <img class="pcover" src="${coverUrl(a)}" width="${a.coverSize[0]}" height="${a.coverSize[1]}" alt="${esc(a.coverAlt)}">
</div></header>
<div class="wrap pgrid${toc ? '' : ' notoc'}">
${toc ? `<nav class="toc" aria-label="On this page"><details open><summary>On this page</summary><ol>${toc}</ol></details></nav>` : ''}
<div class="prosebody">
${a.html}
</div>
</div>
</article>
${near.length ? `<section class="hsec" aria-labelledby="h-more"><div class="wrap"><h2 id="h-more">Read next</h2><div class="blist">${near.slice(0, 3).map((x) => card(x)).join('')}</div></div></section>` : ''}`);
}

function listPage(all) {
  const first = all.find((a) => a.kind !== 'news') || all[0];
  const part = (id, head, items) => (items.length ? `<h2 id="${id}">${head}</h2><div class="blist">${items.map((a) => card(a)).join('')}</div>` : '');
  return page(headTags({ title: TITLE, text: LEAD, url: '/blog', image: coverUrl(first), size: first.coverSize }), `<div class="bhead"><div class="wrap"><h1>Blog</h1><p class="lead">${LEAD}</p></div></div>
<div class="wrap bpage">
<div class="blist first">${card(first, true)}</div>
${part('news', 'News', all.filter((a) => a.kind === 'news' && a !== first))}
${part('articles', 'All articles', all.filter((a) => a.kind !== 'news' && a !== first))}
<p class="note rssline"><a href="/blog/feed.xml">Follow with RSS</a></p>
</div>`);
}

const feed = (all) => `<?xml version="1.0" encoding="utf-8"?>
<rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom" xmlns:dc="http://purl.org/dc/elements/1.1/"><channel><title>${TITLE}</title><link>${ORIGIN}/blog</link><atom:link href="${ORIGIN}/blog/feed.xml" rel="self" type="application/rss+xml"/><description>${LEAD}</description><language>en</language>
${all.map((a) => `<item><title>${esc(a.title)}</title><link>${ORIGIN}/blog/${a.slug}</link><guid>${ORIGIN}/blog/${a.slug}</guid><pubDate>${new Date(`${a.date}T17:00:00Z`).toUTCString()}</pubDate><dc:creator>${AUTHOR}</dc:creator><category>${esc(a.topic)}</category><description>${esc(a.short)}</description></item>`).join('\n')}
</channel></rss>
`;

export async function buildBlog(articles, distDir, render) {
  if (!articles.length) return;
  await mkdir(path.join(distDir, 'blog'), { recursive: true });
  for (const f of ['blog.css', 'blog.js']) await copyFile(path.join(here, f), path.join(distDir, f));
  await writeFile(path.join(distDir, 'blog.html'), render(listPage(articles)));
  await writeFile(path.join(distDir, 'blog', 'feed.xml'), feed(articles));
  for (const a of articles) {
    await writeFile(path.join(distDir, 'blog', `${a.slug}.html`), render(articlePage(a, articles)));
    for (const f of a.files) {
      const to = path.join(distDir, 'blog', a.slug, f);
      await mkdir(path.dirname(to), { recursive: true });
      await copyFile(path.join(a.dir, f), to);
    }
    console.log(`wrote dist/blog/${a.slug}.html ${a.words} words, ${a.minutes} min, ${a.files.size} files`);
  }
}
