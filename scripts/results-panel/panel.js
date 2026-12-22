/* Results panel. Shows window.RESULTS_PANEL (made by scripts/results_panel.py) in #results-panel.
   Every text from the item file is set as text, never as markup. The page asks nothing and keeps nothing. */
(function (root) {
  "use strict";

  const VIEWER = "https://cdn.jsdelivr.net/npm/@google/model-viewer@4.0.0/dist/model-viewer.min.js";
  const KINDS = { model: "3D models", portrait: "Portraits", icons: "Icons", window: "Windows", picture: "Pictures" };
  const oneLine = t => String(t).replace(/\s+/g, " ").trim();

  // The message of the "Something is wrong" button. The reader ends it with their own words.
  const wrongText = (d, it) => "Something is wrong with \"" + oneLine(it.name) + "\" [" + it.id + "] in the results panel \"" + oneLine(d.title) + "\" (panel " + d.code + "): ";

  function start(d, host) {
    const doc = host.ownerDocument;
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
    const image = (p, alt, lazy) => el("img", "", null, { src: p.src, alt, width: p.w, height: p.h, ...(lazy ? { loading: "lazy", decoding: "async" } : {}) });
    host.textContent = "";

    // Filter, only when there is something to filter
    const kinds = [...new Set(d.items.map(it => it.kind))], rows = [];
    if (kinds.length > 1) {
      const bar = el("div", "sp-row sp-filter", null, { role: "group", "aria-label": "Show" }), all = [];
      const show = kind => { rows.forEach(r => { r.hidden = !!kind && r.dataset.kind !== kind; }); all.forEach(([b, k]) => b.setAttribute("aria-pressed", String(k === kind))); };
      for (const k of ["", ...kinds]) { const b = button("", k ? KINDS[k] : "All", () => show(k)); all.push([b, k]); bar.append(b); }
      host.append(bar); show("");
    }

    // Full screen: one picture at a time, a model to turn, or a prototype
    const box = el("dialog", "sp-box"), top = el("div", "sp-top"), title = el("b"), stage = el("div", "sp-stage"), low = el("div", "sp-low");
    top.append(title, button("", "Close", () => box.close()));
    box.append(top, stage, low); host.append(box);
    let onKey = null, stop = null;
    box.addEventListener("close", () => { if (box.open) return; if (stop) stop(); stop = onKey = null; stage.textContent = low.textContent = ""; });
    box.addEventListener("keydown", e => { if (onKey) onKey(e); });
    function open(name, under) {
      if (stop) stop();
      stop = onKey = null;
      stage.textContent = low.textContent = "";
      title.textContent = name;
      if (under) title.append(el("span", "", under));
      box.setAttribute("aria-label", name);
      if (!box.open) box.showModal();
    }

    function pictures(it, list, at) {
      const p = list[at];
      open(it.name, p.label + (list.length > 1 ? ", " + (at + 1) + " of " + list.length : ""));
      const img = el("img", "", null, { src: p.full, alt: p.label + ": " + it.name, draggable: "false" });
      stage.append(img);
      const go = by => pictures(it, list, (at + by + list.length) % list.length);
      if (list.length > 1) low.append(button("", "Previous", () => { go(-1); low.firstChild.focus(); }), button("", "Next", () => { go(1); low.lastChild.focus(); }));
      const W = p.fw, H = p.fh, touches = new Map();
      let z = 1, x = 0, y = 0, fit = 1, vw = 0, vh = 0, moved = 0, startX = 0, before = null;
      const paint = () => {
        const free = (size, view, at) => size <= view ? (view - size) / 2 : Math.min(0, Math.max(view - size, at));
        x = free(W * z, vw, x); y = free(H * z, vh, y);
        img.style.transform = "translate(" + x + "px," + y + "px) scale(" + z + ")";
      };
      const zoom = (to, cx, cy) => { to = Math.min(Math.max(to, fit), Math.max(4, fit * 6)); x = cx - (cx - x) * to / z; y = cy - (cy - y) * to / z; z = to; paint(); };
      const lay = () => {
        vw = stage.clientWidth; vh = stage.clientHeight; fit = Math.min(vw / W, vh / H, Math.max(1, Math.min(3, 480 / Math.max(W, H))));
        // A long strip starts large at its left end, so it can be read and pulled along.
        z = W / H > 2.4 * vw / vh && W / H > 2 ? Math.min(vh * 0.62 / H, 1.5) : fit; if (z < fit) z = fit;
        x = z > fit ? 0 : (vw - W * z) / 2; y = (vh - H * z) / 2; paint();
      };
      img.width = W; img.height = H; lay();
      const place = e => { const r = stage.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
      const down = e => { touches.set(e.pointerId, place(e)); stage.setPointerCapture(e.pointerId); if (touches.size === 1) { moved = 0; startX = e.clientX; } else moved = 99; before = null; };
      const move = e => {
        if (!touches.has(e.pointerId)) return;
        const old = touches.get(e.pointerId), now = place(e);
        touches.set(e.pointerId, now);
        if (touches.size === 1) { moved = Math.max(moved, Math.abs(e.clientX - startX)); x += now[0] - old[0]; y += now[1] - old[1]; paint(); return; }
        const [a, b] = [...touches.values()], far = Math.hypot(a[0] - b[0], a[1] - b[1]), mid = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
        if (before) { x += mid[0] - before.mid[0]; y += mid[1] - before.mid[1]; zoom(z * far / before.far, mid[0], mid[1]); }
        before = { far, mid };
      };
      const up = e => {
        if (!touches.delete(e.pointerId)) return;
        before = null;
        if (touches.size || e.type === "pointercancel") return;
        const by = e.clientX - startX;
        if (moved < 6) { const [cx, cy] = place(e); if (z > fit * 1.05) zoom(fit, cx, cy); else zoom(Math.max(fit * 2.5, 1), cx, cy); }
        else if (W * z <= vw + 1 && Math.abs(by) > 60 && moved < 99 && list.length > 1) go(by < 0 ? 1 : -1);
      };
      const wheel = e => { e.preventDefault(); const [cx, cy] = place(e); zoom(z * Math.exp(-e.deltaY * 0.0016), cx, cy); };
      const on = [["pointerdown", down], ["pointermove", move], ["pointerup", up], ["pointercancel", up], ["wheel", wheel, { passive: false }]];
      on.forEach(([n, f, o]) => stage.addEventListener(n, f, o));
      root.addEventListener("resize", lay);
      stop = () => { on.forEach(([n, f]) => stage.removeEventListener(n, f)); root.removeEventListener("resize", lay); };
      onKey = e => {
        if (e.key === "ArrowRight" && list.length > 1) go(1);
        else if (e.key === "ArrowLeft" && list.length > 1) go(-1);
        else if (e.key === "+" || e.key === "=") zoom(z * 1.4, vw / 2, vh / 2);
        else if (e.key === "-") zoom(z / 1.4, vw / 2, vh / 2);
      };
    }

    let viewer = null;
    function model(it) {
      open(it.name, "Drag to turn, pinch or scroll to come closer");
      const say = el("p", "sp-dark", "Loading the model"), dead = () => { say.className = ""; say.textContent = "The model did not load here. The pictures show it."; };
      stage.append(say);
      let here = true;
      stop = () => { here = false; };
      viewer = viewer || new Promise((ok, no) => {
        const s = el("script", "", null, { type: "module", src: VIEWER });
        s.onload = ok; s.onerror = () => { viewer = null; no(); };
        doc.head.append(s);
      });
      viewer.then(() => {
        if (!here) return;
        const v = el("model-viewer", "", null, { src: it.model, alt: it.name + ", to turn", "camera-controls": "", "interaction-prompt": "none", "shadow-intensity": "0.7", "shadow-softness": "0.9",
          "camera-orbit": "28deg 82deg 105%", "min-camera-orbit": "auto auto 20%", "max-camera-orbit": "auto 100deg 220%", exposure: "1.05", "field-of-view": "30deg", "animation-name": "idle" });
        v.addEventListener("error", () => { v.remove(); low.textContent = ""; dead(); });
        v.addEventListener("load", () => {
          say.remove();
          const have = v.availableAnimations || [], calm = root.matchMedia && root.matchMedia("(prefers-reduced-motion: reduce)").matches, all = [];
          // Each movement brings its own extent, so that a long thrust or a fall stays in the frame. The reader's angle is kept.
          const frame = name => {
            const f = (it.frames || {})[name];
            if (!f) return;
            const [x, y, z, wide, high] = f, t = Math.tan(Math.PI / 12), o = v.getCameraOrbit();
            const far = Math.max(1.12 * high / t + 0.7 * wide, 1.05 * wide / (t * v.clientWidth / v.clientHeight));
            v.minCameraOrbit = "auto auto " + far * 0.2 + "m"; v.maxCameraOrbit = "auto 100deg " + far * 2 + "m";
            v.cameraTarget = x + "m " + y + "m " + z + "m";
            v.cameraOrbit = o.theta + "rad " + o.phi + "rad " + far + "m";
          };
          const play = async name => { frame(name); v.animationName = name; await v.updateComplete; v.currentTime = 0; v.play(); all.forEach(([b, n]) => b.setAttribute("aria-pressed", String(n === name))); hold.textContent = "Pause"; };
          const hold = button("", "Pause", () => { if (v.paused) { v.play(); hold.textContent = "Pause"; } else { v.pause(); hold.textContent = "Play"; } });
          for (const s of it.moves || []) if (have.includes(s.move)) { const b = button("", s.label, () => play(s.move)); all.push([b, s.move]); low.append(b); }
          if (all.length) { low.append(hold); play(all[0][1]).then(() => { if (calm) { v.pause(); hold.textContent = "Play"; } }); }
        });
        stage.prepend(v);
      }, () => { if (here) dead(); });
    }

    function prototype(it) {
      open(it.name, "Working prototype");
      stage.append(el("iframe", "", null, { src: it.prototype, title: "Prototype of " + it.name }));
    }

    function item(it) {
      const r = el("article", "sp-item sp-" + it.kind, null, { "aria-label": it.name, "data-kind": it.kind });
      r.append(el("h2", "", it.name), el("p", "", it.text), el("p", "sp-state", it.state));
      const list = [...(it.pictures || []), ...(it.icons || []), ...(it.sheets || [])];
      const look = p => pictures(it, list, list.indexOf(p));
      const figure = p => {
        const f = el("figure"), v = button("sp-view", null, () => look(p), { "aria-label": "Full screen: " + p.label });
        f.style.flexGrow = p.w / p.h; // equal heights in one row
        v.append(image(p, p.label + ": " + it.name, true));
        f.append(v);
        if (!p.alone) f.append(el("figcaption", "", p.label));
        return f;
      };
      let side = null;
      if (it.pictures && it.pictures.length) {
        side = el("div", "sp-pics" + (it.pictures.some(p => p.w / p.h > 1.1) && it.kind !== "model" && it.kind !== "portrait" ? " sp-wide" : ""));
        it.pictures.forEach(p => side.append(figure(p)));
        side.style.setProperty("--most", Math.round(it.pictures.reduce((a, p) => a + p.w / p.h, 0) * 100) / 100); // so that a row is never taller than a screen
        r.append(side);
      }
      const beside = it.kind === "model" ? el("div", "sp-beside") : r; // a model has its controls beside the pictures on a wide screen
      const act = el("div", "sp-row sp-act");
      if (it.compare) {
        const [a, b] = it.pictures, wrap = el("div"), s = el("div", "sp-slide"), ends = el("div", "sp-ends");
        const range = el("input", "", null, { type: "range", min: 0, max: 100, step: 0.5, value: 50, "aria-label": "Slide between " + a.label + " and " + b.label });
        range.addEventListener("input", () => s.style.setProperty("--at", range.value + "%"));
        s.append(image(a, a.label, true), image(b, b.label, true), el("i"), range);
        ends.append(el("span", "sp-label", a.label), el("span", "sp-label", b.label)); ends.style.paddingTop = "8px";
        wrap.append(s, ends); wrap.hidden = true; side.after(wrap);
        const t = button("", "Compare with a slider", () => { wrap.hidden = !wrap.hidden; side.hidden = !wrap.hidden; t.textContent = wrap.hidden ? "Compare with a slider" : "Show side by side"; });
        act.append(t);
      }
      if (it.prototype) act.append(/^https?:/.test(it.prototype) ? el("a", "sp-link", "Open the prototype", { href: it.prototype, target: "_blank", rel: "noopener" }) : button("", "Try the prototype", () => prototype(it)));
      if (it.model) act.append(button("sp-main", "Turn the model and see it move", () => model(it)));
      if (act.childNodes.length) beside.append(act);
      if (it.icons) {
        for (const [label, times] of [["At game size", 1], ["Enlarged", it.times]]) {
          const set = el("div", "sp-set"), g = el("div", "sp-tray");
          for (const p of it.icons) {
            const img = image(p, p.label, true); img.width = p.w * times; img.height = p.h * times; img.style.width = img.width + "px";
            if (times === 1) g.append(img);
            else { const b = button("sp-view", null, () => look(p), { "aria-label": "Full screen: " + p.label, title: p.label }); b.style.width = "auto"; b.append(img); g.append(b); }
          }
          set.append(el("div", "sp-label", label), g); r.append(set);
        }
      }
      if (it.map || it.sheets) {
        const more = el("div", "sp-more");
        if (it.map) { const m = el("div"), i = image(it.map, it.name + " at map size", true); i.className = "sp-map"; m.append(el("div", "sp-label", "At map size"), i); more.append(m); }
        if (it.sheets) { const m = el("div"), g = el("div", "sp-row sp-moves"); it.sheets.forEach(p => g.append(button("", p.name, () => look(p), { "aria-label": "Review sheet: " + p.name }))); m.append(el("div", "sp-label", "Review sheets, frame by frame"), g); more.append(m); }
        beside.append(more);
      }
      if (beside !== r) { const body = el("div", "sp-body"); body.append(side, beside); r.append(body); }
      const foot = el("div", "sp-foot"), said = el("span", "sp-said", "", { role: "status" });
      foot.append(button("sp-wrong", "Something is wrong", () => {
        const text = wrongText(d, it);
        const manual = () => { said.textContent = "Copying was blocked. Copy this by hand and add what is wrong:"; said.append(el("code", "", text)); };
        try { root.navigator.clipboard.writeText(text).then(() => { said.textContent = "Copied. Paste it into the chat and add what is wrong."; }, manual); } catch { manual(); }
      }), said);
      r.append(foot);
      return r;
    }
    d.items.forEach(it => { const r = item(it); rows.push(r); host.append(r); });
  }

  if (typeof module !== "undefined" && module.exports) module.exports = { wrongText };
  else if (root.RESULTS_PANEL) start(root.RESULTS_PANEL, root.document.getElementById("results-panel"));
})(typeof window !== "undefined" ? window : globalThis);
