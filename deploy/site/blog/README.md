# The blog of hoi4factory.app

One article is one folder: `articles/<slug>/index.md` with its pictures and `drawings/`. The slug is the address, `/blog/<slug>`. A new article needs no code. Without an article the site shows no blog at all.

```bash
node deploy/site/blog/preview.mjs <drafts folder> <out folder>   # one HTML file for each article, opens without a server
python deploy/site/blog/draw/draw.py <article folder> [name]     # drawings/<name>.py to .excalidraw and .svg
```

The drawings need `npm ci` in `draw/`, Python with Pillow and an installed Playwright Chromium. The site build needs none of them, because the SVG files are committed.

## Head of an article

```yaml
---
title: "How an agent builds a Hearts of Iron IV mod"
short: "One or two sentences. They stand in the list, under the title and in the share card."
date: 2026-12-26
updated: 2026-12-26        # optional
kind: article              # or news, for a short note on a release
topic: Workflow            # one or two words, or the name of the tool
order: 9                   # optional, among articles of one day the highest comes first
next: hoi4-agent-tools     # optional, slug of the article that is offered first at the end
cover: cover.jpg           # 1280 x 720, a real result. It is the title picture and the share picture
coverAlt: "What the picture shows"
---
```

## Text

`##` and `###` headings, paragraphs, lists, tables, `**bold**`, `*italic*`, `` `code` ``, links and quotes as in Markdown. `##` headings make the table of contents. A link to `/blog/<slug>` stays plain text until that article is public.

| Block | Use |
|---|---|
| `::figure src="tree.webp" alt="..." caption="..."` | A picture, GIF or .mp4 loop (with a .jpg of the same name as its first frame). `size="text"` or `size="small"` makes it narrower |
| `::pair left="a.webp" leftAlt="..." leftLabel="Before" right="b.webp" rightAlt="..." rightLabel="After" caption="..."` | Two pictures to compare |
| `::row src="a.webp, b.webp, c.webp" alt="... \| ... \| ..." caption="..."` | Several small pictures in a row, one alt text for each |
| `::drawing name="loop" alt="..." caption="..."` | A drawing from `drawings/`. With `loop.steps.json` it is clicked through |
| `:::sides caption="..."` then two code blocks, then `:::` | What was asked and what came back, beside each other |
| `::youtube id="..." title="..."` | A video |
| `> [!NOTE]`, `[!TIP]`, `[!LIMIT]`, `[!FAULT]` | A box. FAULT is headed "What went wrong" |

A code block starts with ```` ```hoi4 A label ````, `json` or no language.

## Drawings

Python with `draw/kit.py`, whose head explains the calls. The result is a real .excalidraw file, which can also be opened and changed on excalidraw.com and exported with `node draw/export.mjs <drawings folder> <name>`. Every drawing has a wide version (`Drawing("name", 1000)`, no text under 17) and a phone version (`Drawing("name-phone", 370)`, no text under 15), with the same keys.

Colours say who acts, the same everywhere: `you` gold, `agent` violet, `tool` blue, `file` grey, `game` green, `bad` red and dashed for what goes wrong. A drawing explains a mechanism. It has a few boxes with short words, and never repeats the paragraph above it.

`<name>.steps.json` is a list of `{ "at": key, "title": "...", "text": "..." }`. The keys are the names of the boxes.
