/* Review panel. Shows window.REVIEW_PANEL (made by scripts/review_panel.py) in #review-panel.
   Every text from the item file is set as text, never as markup. Marks are kept in this browser only.
   They are a draft: only the message the reader sends in the chat is an answer. */
(function (root) {
  "use strict";

  const items = d => d.sections.flatMap(s => s.items);
  const amount = (n, unit) => (Math.round(n * 10) / 10).toLocaleString("en-US") + (unit ? " " + unit : "");
  const sum = list => list.reduce((a, it) => a + (it.size || 0), 0);
  const oneLine = t => String(t).replace(/\s+/g, " ").trim();
  const choice = (it, m) => it.options.find(o => o.name === m.answers[it.id]);

  // An item can be a group of parts. All parts are ticked at first, m.off holds what the reader unticked.
  const ticked = (it, m) => it.parts.list.filter(p => !(m.off[it.id] || []).includes(p.name));
  const chosenSize = (it, m) => it.parts && it.parts.option === m.answers[it.id] ? sum(ticked(it, m)) : it.size || 0;

  // The total of a section: the sizes of the items answered with the option it counts.
  function totals(d, m) {
    return d.sections.filter(s => s.total).map(s => ({
      label: s.total.label,
      unit: s.total.unit,
      value: s.items.filter(it => m.answers[it.id] === s.total.option).reduce((a, it) => a + chosenSize(it, m), 0),
    }));
  }

  // The message for the chat. Each item is named with its id, so the reader of the answers cannot mix two up.
  function answerText(d, m) {
    const all = items(d), done = all.filter(it => choice(it, m)), out = [];
    out.push("My answers from the review panel \"" + oneLine(d.title) + "\" (panel " + d.code + ", " + done.length + " of " + all.length + " answered):");
    const ref = it => oneLine(it.name) + " [" + it.id + "]";
    const which = it => {
      if (!it.parts || it.parts.option !== m.answers[it.id]) return "";
      const on = ticked(it, m), rest = it.parts.list.filter(p => !on.includes(p)), names = l => l.map(p => oneLine(p.name)).join(", ");
      return " (" + names(on) + (rest.length ? "; not chosen: " + names(rest) : "") + ")";
    };
    for (const s of d.sections) {
      const names = [...new Set(s.items.flatMap(it => it.options.map(o => o.name)))];
      const lines = [], same = s.items.every(it => it.options.length === names.length);
      // Same options everywhere: grouped by answer. Otherwise one line per item.
      if (!same) lines.push(...s.items.filter(it => choice(it, m)).map(it => "- " + ref(it) + ": " + oneLine(m.answers[it.id]) + which(it)));
      else for (const name of names) {
        const hit = s.items.filter(it => m.answers[it.id] === name);
        if (hit.length) lines.push("- " + oneLine(name) + (hit.length > 1 ? " (" + hit.length + ")" : "") + ": " + hit.map(it => ref(it) + which(it)).join(", "));
      }
      if (lines.length) out.push("", oneLine(s.title), ...lines);
    }
    const noted = all.filter(it => (m.notes[it.id] || "").trim());
    if (noted.length) out.push("", "Notes", ...noted.map(it => "- " + ref(it) + ": " + oneLine(m.notes[it.id])));
    const open = all.filter(it => !choice(it, m));
    if (open.length) out.push("", "Left open (" + open.length + "): " + open.map(ref).join(", "));
    if ((m.general || "").trim()) out.push("", "General note: " + m.general.trim());
    return out.join("\n");
  }

  // Recommendations fill the open items only, so an answer already given stays.
  function accept(list, m) {
    let filled = 0, kept = 0, single = 0;
    for (const it of list) {
      if (!choice(it, m) && it.single) single++; // a loss for good, or something only the reader knows, is answered by hand
      else if (!choice(it, m)) { m.answers[it.id] = it.recommended; filled++; }
      else if (m.answers[it.id] !== it.recommended) kept++;
    }
    return { filled, kept, single };
  }

  // Marks from an older visit: drop what the item file no longer has.
  function clean(d, saved) {
    const m = { answers: {}, notes: {}, off: {}, general: "" };
    if (!saved || typeof saved !== "object") return m;
    for (const it of items(d)) {
      const a = (saved.answers || {})[it.id], n = (saved.notes || {})[it.id];
      if (it.options.some(o => o.name === a)) m.answers[it.id] = a;
      if (typeof n === "string" && n) m.notes[it.id] = n;
      const off = it.parts && it.parts.list.map(p => p.name).filter(x => ((saved.off || {})[it.id] || []).includes(x));
      if (off && off.length) m.off[it.id] = off;
    }
    if (typeof saved.general === "string") m.general = saved.general;
    return m;
  }

  function start(d, host) {
    const doc = host.ownerDocument, inChat = typeof root.sendPrompt === "function";
    const key = "review-panel:" + d.id + ":" + d.code; // a changed list starts without old marks
    let m, before = null, openOnly = false, uid = 0, player = null, playing = null;
    try { m = clean(d, JSON.parse(root.localStorage.getItem(key))); } catch { m = clean(d, null); }

    function el(tag, cls, text, attrs) {
      const e = doc.createElement(tag);
      if (cls) e.className = cls;
      if (text !== undefined && text !== null) e.textContent = text;
      for (const k in attrs || {}) e.setAttribute(k, attrs[k]);
      return e;
    }
    const button = (cls, text, act, attrs) => {
      const b = el("button", cls, text, { type: "button", ...attrs });
      b.addEventListener("click", act);
      return b;
    };
    const save = () => { try { root.localStorage.setItem(key, JSON.stringify(m)); } catch { /* the marks last until the page closes */ } };

    host.textContent = "";
    host.className = "rp" + (inChat ? "" : " rp-page");
    const rows = [], heads = [];

    // Top bar
    const top = el("div", "rp-top"), bar = el("div", "rp-bar"), left = el("div");
    const count = el("div", "rp-count", null, { "aria-live": "polite" }), track = el("div", "rp-track"), fill = el("i");
    track.append(fill); left.append(count, track);
    const tools = el("div", "rp-tools"), seg = el("div", "rp-seg", null, { role: "group", "aria-label": "Show" });
    const bAll = button("", "All", () => filter(false)), bOpen = button("", "Unanswered", () => filter(true));
    seg.append(bAll, bOpen);
    const every = button("", d.accept || "Accept all recommendations", () => bulk(items(d), ""));
    tools.append(seg, every);
    bar.append(left, tools);
    const say = el("div", "rp-say", null, { role: "status" });
    top.append(bar, say); host.append(top);

    const none = el("p", "rp-none", "Everything is answered. Your answers are ready to send.");
    none.hidden = true; host.append(none);

    for (const s of d.sections) host.append(section(s));

    // End: general note, the answers as text, send
    const end = el("div", "rp-end"), g = el("div");
    const gl = el("label", "", "Anything to add?", { for: "rp-general" });
    const gt = el("textarea", "", null, { id: "rp-general", rows: 2 });
    gt.value = m.general;
    gt.addEventListener("input", () => { m.general = gt.value; save(); paint(); });
    g.append(gl, gt);
    const seen = el("details", "rp-more"), out = el("pre", "rp-out");
    seen.append(el("summary", "", "Read my answers as text"), out);
    end.append(g, seen, el("p", "rp-keys", "Keyboard: J and K move between items, 1 to 9 pick an answer, Enter takes " + (d.accept ? "the first choice" : "the recommendation") + ", N adds a note, U shows only unanswered items." + (items(d).some(it => it.sounds) ? " P plays the sound." : "")));
    host.append(end);
    const foot = el("div", "rp-send rp-bar"), sums = el("div", "rp-count");
    const send = button("rp-main", inChat ? "Send my answers" : "Copy my answers", deliver);
    const ft = el("div", "rp-tools");
    end.append(button("rp-link", "Clear all my answers", () => { keep(); m = clean(d, null); gt.value = ""; rows.forEach(r => r.note(false)); changed(); tell2("Cleared.", true); }));
    end.lastChild.style.justifySelf = "start"; const bLow = button("rp-low", "", () => { filter(!openOnly); top.scrollIntoView(); });
    if (!inChat) ft.append(bLow, el("span", "rp-next", "Then paste them into the chat"));
    ft.append(send);
    foot.append(sums, ft); host.append(foot);

    const box = el("dialog", "rp-box", null, { "aria-label": "Picture" }); host.append(box);
    box.addEventListener("click", e => { if (e.target === box || e.target.tagName === "IMG") box.close(); });

    function section(s) {
      const sec = el("section", "rp-sec"), small = s.items.length >= 12 && s.items.every(plain);
      const head = el("div", "rp-head"), t = el("div"), info = el("p");
      t.append(el("h3", "", s.title));
      if (s.text) t.append(el("p", "", s.text));
      if (s.lost) t.append(el("p", "", (d.accept ? "" : "What is lost: ") + s.lost));
      t.append(info); head.append(t);
      const all = button("", "", () => bulk(s.items, s.title));
      if (s.items.length > 1 && !(d.accept && d.sections.length < 2)) head.append(all);
      sec.append(head);
      heads.push({ s, info, sec, all });
      const recs = [...new Set(s.items.map(it => it.recommended))];
      if (small && recs.length < 5 && !d.accept) {
        // Many small items: grouped by recommendation, so the exceptions stand out.
        for (const r of recs) {
          const list = s.items.filter(it => it.recommended === r), h = el("h4", "rp-sub", "Recommended: " + r + " ");
          const size = sum(list), unit = (list.find(it => it.unit) || {}).unit;
          h.append(el("span", "", list.length + (list.length === 1 ? " item" : " items") + (size ? ", " + amount(size, unit) : "")));
          const part = el("div"); part.append(h); list.forEach(it => part.append(row(it))); sec.append(part);
        }
      } else s.items.forEach(it => sec.append(row(it)));
      return sec;
    }
    function plain(it) {
      return !it.parts && !it.command && (!it.pictures || it.pictures.length === 1) && it.options.length < 4 && it.options.every(o => !o.text && !o.picture && o.name.length < 13);
    }

    function row(it) {
      const small = plain(it), r = el("article", "rp-item" + (small ? " rp-line" : ""), null, { tabindex: "-1", "aria-label": it.name });
      const body = el("div"), name = el("div", "rp-name", it.name);
      if (it.size !== undefined) name.append(el("span", "rp-size", amount(it.size, it.unit)));
      body.append(name, el("p", "rp-text", it.text));
      const fact = (label, text) => { const p = el("p", "rp-fact"); p.append(el("b", "", label + " "), text); body.append(p); };
      if (it.why) fact("Why:", it.why);
      if (it.lost) fact("What is lost:", it.lost);
      if (it.single) body.append(el("p", "rp-fact rp-own", "Needs your own answer" + (it.single === true ? ", because the loss is for good." : ": " + it.single)));
      if (it.step) fact("Your step:", it.step);
      if (it.command) body.append(command(it.command));
      if (it.sounds) { const g = el("div", "rp-sounds"); it.sounds.forEach(x => g.append(sound(it, x))); body.append(g); }
      const boxes = it.parts ? parts(it, body) : [];
      const buttons = [], shown = it.options.some(o => o.picture);
      const opt = (o, i) => {
        const b = button("", null, () => pick(it, o.name), { "aria-pressed": "false", title: "Key " + (i + 1) });
        b.append(el("span", "rp-lab", o.name));
        if (o.name === it.recommended && !d.accept) b.firstChild.append(el("span", "rp-tag", "Recommended"));
        if (o.text) b.append(el("small", "", o.text));
        buttons.push([b, o.name]);
        return b;
      };
      const gallery = (it.pictures || []).map(p => ({ src: p.src, label: p.label || "" }))
        .concat(it.options.filter(o => o.picture).map(o => ({ src: o.picture, label: o.name, option: o })));
      const picture = (p, extra) => {
        const f = el("figure", "rp-pic"); f.style.margin = 0;
        const v = button("rp-view", null, () => enlarge(it, gallery, gallery.findIndex(x => x.src === p.src && x.label === p.label), f), { "aria-label": "Enlarge picture: " + (p.label || it.name) });
        v.append(el("img", "", null, { src: p.src, alt: p.label || it.name, loading: "lazy" }));
        f.append(v);
        if (extra) f.append(extra); else if (p.label) f.append(el("figcaption", "", p.label));
        return f;
      };
      if (it.pictures) { const g = el("div", "rp-pics rp-n" + it.pictures.length); it.pictures.forEach(p => g.append(picture({ src: p.src, label: p.label || "" }))); body.append(g); }
      const opts = el("div", shown ? "rp-pics rp-n" + it.options.filter(o => o.picture).length : "rp-opts", null, { role: "group", "aria-label": "Answer for " + it.name });
      if (!shown && it.options.some(o => o.text || o.name.length > 28)) opts.classList.add("rp-long");
      const rest = el("div", "rp-opts");
      it.options.forEach((o, i) => {
        const b = opt(o, i);
        if (!shown) opts.append(b);
        else if (o.picture) { const w = el("div", "rp-opts"); w.append(b); opts.append(picture({ src: o.picture, label: o.name }, w)); }
        else rest.append(b);
      });
      const under = el("div", "rp-foot");
      if (it.more) {
        const x = el("details", "rp-more"), w = el("div"); let ul = null;
        for (const line of it.more.split("\n").map(l => l.trim()).filter(Boolean)) {
          if (/^[-*] /.test(line)) { if (!ul) w.append(ul = el("ul")); ul.append(el("li", "", line.slice(2))); }
          else { ul = null; w.append(el("p", "", line)); }
        }
        x.append(el("summary", "", "Show more"), w); under.append(x);
      }
      const id = "rp-note-" + (++uid), note = el("div", "rp-note"), ta = el("textarea", "", null, { id, rows: 2 });
      note.append(el("label", "", "Your note", { for: id }), ta);
      const nb = button("rp-link", "Add note", () => { show(note.hidden); if (!note.hidden) ta.focus(); });
      const show = on => { note.hidden = !on; nb.textContent = m.notes[it.id] ? "Edit note" : on ? "Close note" : "Add note"; nb.setAttribute("aria-expanded", String(on)); if (!on) ta.value = m.notes[it.id] || ""; };
      ta.addEventListener("input", () => { if (ta.value.trim()) m.notes[it.id] = ta.value; else delete m.notes[it.id]; save(); paint(); });
      ta.value = m.notes[it.id] || ""; show(!!ta.value);
      if (small) { opts.append(nb); if (it.more) body.append(under); r.append(body, opts, note); }
      else { (rest.childNodes.length ? rest : shown || opts.classList.contains("rp-long") ? under : opts).append(nb); r.append(body, opts); if (rest.childNodes.length) r.append(rest); if (under.childNodes.length) r.append(under); r.append(note); }
      rows.push({ it, r, buttons, boxes, note: show, focusNote: () => { show(true); ta.focus(); } });
      return r;
    }

    // All sounds share one player, so a new one stops the last. The phone keeps a player that a tap has started.
    function sound(it, x) {
      const b = button("rp-play", null, () => {
        if (playing === b) return hush();
        hush();
        if (!player) {
          player = new root.Audio();
          player.addEventListener("ended", hush);
          player.addEventListener("timeupdate", () => { if (playing && player.duration) playing.style.setProperty("--at", 100 * player.currentTime / player.duration + "%"); });
        }
        playing = b; b.classList.add("rp-on", "rp-heard"); label();
        player.src = x.url || x.src;
        player.play().catch(e => { if (playing === b && e.name !== "AbortError") { hush(); word.textContent = "Did not play, tap again"; } });
      }), word = el("span");
      const label = () => { word.textContent = (playing === b ? "Stop" : b.classList.contains("rp-heard") ? "Play again" : "Play") + (x.label ? ": " + x.label : ""); b.setAttribute("aria-label", word.textContent + ", " + it.name); };
      b.hush = label; b.append(el("i"), word); label();
      // Loaded ahead, so that a short sound starts at the tap. Without it the file itself is played.
      try { root.fetch(x.src).then(r => r.ok ? r.blob() : null).then(f => { if (f) x.url = root.URL.createObjectURL(f); }).catch(() => {}); } catch { /* the file itself is played */ }
      return b;
    }
    function hush() {
      const b = playing;
      playing = null;
      if (player) player.pause();
      if (b) { b.classList.remove("rp-on"); b.style.removeProperty("--at"); b.hush(); }
    }

    function command(text) {
      const w = el("div", "rp-cmd"), code = el("code", "", text), b = button("", "Copy command", () => {
        const manual = () => { root.getSelection().selectAllChildren(code); b.textContent = "Selected, copy it by hand"; };
        try { root.navigator.clipboard.writeText(text).then(() => { b.textContent = "Copied"; }, manual); } catch { manual(); }
      });
      w.append(code, b);
      return w;
    }
    function parts(it, body) {
      const g = el("div", "rp-parts", null, { role: "group", "aria-label": it.parts.option + ": which of them" }), list = [];
      for (const p of it.parts.list) {
        const l = el("label"), c = el("input", "", null, { type: "checkbox" }), t = el("span", "", p.name);
        if (p.size !== undefined) t.append(el("span", "rp-size", amount(p.size, it.unit)));
        if (p.text) t.append(el("small", "", p.text));
        c.addEventListener("change", () => {
          const off = new Set(m.off[it.id] || []);
          if (c.checked) off.delete(p.name); else off.add(p.name);
          m.off[it.id] = [...off];
          // A tick says what the option covers, so it chooses the option. Nothing ticked is no answer.
          if (off.size < it.parts.list.length) m.answers[it.id] = it.parts.option;
          else if (m.answers[it.id] === it.parts.option) delete m.answers[it.id];
          before = null; tell(""); changed();
        });
        l.append(c, t); g.append(l); list.push([c, p.name]);
      }
      body.append(el("p", "rp-which", it.parts.option + ": which of them?"), g);
      return list;
    }

    function pick(it, name) {
      if (it.parts && name === it.parts.option && !ticked(it, m).length) delete m.off[it.id];
      if (m.answers[it.id] === name) delete m.answers[it.id]; else m.answers[it.id] = name;
      before = null; tell(""); changed();
    }
    const keep = () => { before = JSON.stringify(m); };
    function bulk(list, where) {
      keep();
      const { filled, kept, single } = accept(list, m);
      changed();
      tell((filled ? (d.accept ? d.accept + ": " + filled + (filled === 1 ? " item" : " items") : "Accepted " + filled + (filled === 1 ? " recommendation" : " recommendations")) + (where ? " in " + where : "") + "." + (kept ? " Your " + kept + " other " + (kept === 1 ? "answer" : "answers") + " stayed." : "") : single ? "" : "Nothing was open here, so your answers stayed as they are.")
        + (single ? " " + single + (single === 1 ? " item needs" : " items need") + " your own answer." : ""), !!filled);
    }
    function tell(text, undo, where) {
      const to = where || say;
      to.textContent = text;
      if (undo) to.append(button("rp-link rp-undo", "Undo", () => { m = clean(d, JSON.parse(before)); gt.value = m.general; rows.forEach(r => { r.note(false); r.note(!!m.notes[r.it.id]); }); changed(); tell("Undone.", false, to); }));
    }
    function changed() { save(); paint(); }
    function filter(on) {
      openOnly = on;
      for (const x of rows) x.r.hidden = on && !!choice(x.it, m);
      for (const h of heads) {
        h.sec.hidden = on && h.s.items.every(it => choice(it, m));
        for (const p of h.sec.querySelectorAll(".rp-sub")) p.parentNode.hidden = [...p.parentNode.querySelectorAll(".rp-item")].every(r => r.hidden);
      }
      none.hidden = !on || heads.some(h => !h.sec.hidden);
      paint();
    }
    function paint() {
      const all = items(d), n = all.filter(it => choice(it, m)).length;
      count.textContent = n + " of " + all.length + " answered";
      fill.style.width = (100 * n / all.length) + "%";
      bAll.setAttribute("aria-pressed", String(!openOnly)); bOpen.setAttribute("aria-pressed", String(openOnly));
      every.hidden = !all.some(it => !choice(it, m) && !it.single);
      bOpen.textContent = "Unanswered (" + (all.length - n) + ")";
      bLow.textContent = openOnly ? "Show all" : (all.length - n) + " left";
      for (const x of rows) {
        for (const [c, name] of x.boxes) c.checked = !(m.off[x.it.id] || []).includes(name);
        x.r.classList.toggle("rp-done", !!choice(x.it, m));
        for (const [b, name] of x.buttons) b.setAttribute("aria-pressed", String(m.answers[x.it.id] === name));
      }
      for (const h of heads) {
        const left = h.s.items.filter(it => !choice(it, m) && !it.single).length;
        h.all.textContent = d.accept ? d.accept + " (" + left + ")" : left === 1 ? "Accept 1 recommendation" : "Accept " + left + " recommendations"; h.all.hidden = !left;
        const own = h.s.items.filter(it => !choice(it, m) && it.single).length;
        const k = h.s.items.filter(it => choice(it, m)).length, size = sum(h.s.items), unit = (h.s.items.find(it => it.unit) || {}).unit;
        h.info.textContent = k + " of " + h.s.items.length + " answered" + (size && unit ? ", " + amount(size, unit) + " in total" : "") + (own ? ". " + own + (own === 1 ? " needs" : " need") + " your own answer" : "");
      }
      sums.textContent = "";
      const t = totals(d, m).filter(x => x.value);
      sums.append(n + " of " + all.length, el("span", "rp-word", " answered"));
      if (t.length) sums.append(el("span", "rp-sum", t.map(x => x.label + ": " + amount(x.value, x.unit)).join(", ")));
      out.textContent = answerText(d, m);
    }
    function deliver() {
      if (!Object.keys(m.answers).length && !Object.keys(m.notes).length && !m.general.trim()) return tell2("Answer at least one item first.");
      const text = answerText(d, m);
      if (inChat) { root.sendPrompt(text); return tell2("Your answers are in the message box. Send the message to make them count."); }
      const manual = () => { seen.open = true; root.getSelection().selectAllChildren(out); seen.scrollIntoView({ block: "center" }); tell2("Copying was blocked. The text is selected, so copy it by hand and send it in the chat."); };
      try { root.navigator.clipboard.writeText(text).then(() => tell2("Copied. Paste it into the chat and send it to make it count."), manual); } catch { manual(); }
    }
    const msg = el("p", "rp-say", null, { role: "status" }); msg.style.flexBasis = "100%"; foot.append(msg);
    const tell2 = (t, undo) => tell(t, undo, msg);

    function enlarge(it, list, i, fig) {
      if (inChat) { fig.classList.toggle("rp-big"); return; } // a dialog has no fixed place in a chat frame
      const draw = () => {
        const p = list[i], f = el("figure"), c = el("figcaption"), nav = el("div", "rp-tools");
        c.append(el("span", "", it.name + (p.label ? ": " + p.label : "") + (p.option && p.option.text ? ", " + p.option.text : "") + (p.option && p.option.name === it.recommended ? " (recommended)" : "") + (list.length > 1 ? ", " + (i + 1) + " of " + list.length : "")));
        if (p.option) nav.append(button("rp-main", (m.answers[it.id] === p.option.name ? "Chosen: " : "Choose ") + p.option.name, () => { if (m.answers[it.id] !== p.option.name) pick(it, p.option.name); draw(); }));
        if (list.length > 1) nav.append(button("", "Previous", () => step(-1)), button("", "Next", () => step(1)));
        nav.append(button("", "Close", () => box.close())); c.append(nav);
        f.append(c, el("img", "", null, { src: p.src, alt: p.label || it.name }));
        box.replaceChildren(f);
      };
      const step = by => { i = (i + by + list.length) % list.length; draw(); };
      box.onkeydown = e => { if (list.length > 1 && (e.key === "ArrowLeft" || e.key === "ArrowRight")) { e.preventDefault(); step(e.key === "ArrowLeft" ? -1 : 1); } };
      draw(); box.showModal();
    }

    doc.addEventListener("keydown", e => {
      if (e.ctrlKey || e.metaKey || e.altKey || box.open || (/^(TEXTAREA|INPUT|SELECT)$/.test(e.target.tagName) && e.target.type !== "checkbox")) {
        if (e.key === "Escape" && e.target.tagName === "TEXTAREA") { const x = e.target.closest(".rp-item"); (x || e.target).focus(); if (!x) e.target.blur(); }
        return;
      }
      const seenRows = rows.filter(x => !x.r.hidden && !x.r.closest("[hidden]")).sort((a, b) => a.r.compareDocumentPosition(b.r) & 4 ? -1 : 1);
      const at = seenRows.findIndex(x => x.r.contains(doc.activeElement)), cur = seenRows[at], k = e.key.toLowerCase();
      const go = i => { const x = seenRows[Math.max(0, Math.min(seenRows.length - 1, i))]; if (x) { x.r.focus({ preventScroll: true }); x.r.scrollIntoView({ block: "nearest" }); } };
      if (k === "j") go(at + 1);
      else if (k === "k") go(at < 0 ? 0 : at - 1);
      else if (k === "u") filter(!openOnly);
      else if (cur && /^[1-9]$/.test(k) && cur.it.options[k - 1]) pick(cur.it, cur.it.options[k - 1].name);
      else if (cur && k === "n") cur.focusNote();
      else if (cur && k === "p" && cur.it.sounds) cur.r.querySelector(".rp-play").click();
      else if (cur && k === "enter" && e.target === cur.r) { if (m.answers[cur.it.id] !== cur.it.recommended) pick(cur.it, cur.it.recommended); go(at + 1); }
      else return;
      e.preventDefault();
    });
    paint();
  }

  if (typeof module === "object" && module.exports) module.exports = { answerText, accept, clean, totals, start };
  else {
    const host = document.getElementById("review-panel");
    if (host && root.REVIEW_PANEL) start(root.REVIEW_PANEL, host);
  }
})(typeof window === "object" ? window : globalThis);
