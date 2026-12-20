/* HOI4 Factory account page: profile, synced settings, security and data.
 * Talks only to the accounts API with the session cookie. Never logs or stores a password.
 */
(function () {
  'use strict';
  var API = 'https://api.hoi4factory.app/api/v1';
  var TIMEOUT_MS = 12000;
  var PICTURE_SIZE = 256;
  var PICTURE_LIMIT = 64 * 1024;

  // Setup defaults: the synced preferences, with the keys, labels and help lines of the shared
  // field list (ACCOUNT-FIELDS.md in HOI4 Agentic Setup). Each change is one PATCH of one key, so the
  // desktop app, the web edition and the site never overwrite each other. Unknown keys are kept.
  // aiProvider is an older name of assistant: read as a fallback, never written.
  function opts(list) { return list.map(function (o) { return { value: o[0], label: o[1] }; }); }
  var CLIENTS = [['claude_code', 'Claude Code'], ['codex', 'Codex'], ['cursor', 'Cursor'], ['qoder', 'Qoder'], ['opencode', 'OpenCode'],
    ['github_copilot', 'GitHub Copilot (VS Code)'], ['gemini_cli', 'Gemini CLI'], ['antigravity', 'Antigravity'], ['grok_build', 'Grok Build'],
    ['kilo_code', 'Kilo Code'], ['kiro', 'Kiro'], ['qwen_code', 'Qwen Code'], ['cline', 'Cline'], ['devin_desktop', 'Devin Desktop'],
    ['augment', 'Augment (Auggie CLI)'], ['continue', 'Continue'], ['aider', 'Aider']];
  var PREFS = [
    { key: 'assistant', fallback: 'aiProvider', label: 'Setup assistant', help: 'The AI that reads your mod and suggests the setup.',
      options: opts([['free', 'Free model (no sign-up needed)'], ['claude_account', 'Claude'], ['codex', 'Codex'], ['gemini_account', 'Gemini (account, experimental)'],
        ['grok_account', 'Grok (account, experimental)'], ['claude', 'Claude API key'], ['gemini', 'Gemini API key'], ['grok', 'Grok API key'],
        ['kimi', 'Kimi'], ['glm', 'GLM'], ['deepseek', 'DeepSeek'], ['openrouter', 'OpenRouter'], ['local', 'Local model'], ['custom', 'Other provider']]) },
    { key: 'coding_client', label: 'Main coding client', help: 'The client your agent runs in.', options: opts(CLIENTS) },
    // An empty list is a real value here: no other clients.
    { key: 'extra_clients', label: 'Other coding clients', help: 'Setup also writes their files, so you can switch later.', type: 'list', options: opts(CLIENTS), without: 'coding_client', keepEmpty: true },
    { key: 'agent_permissions', label: 'Command permissions', help: 'Whether the agent asks before it runs commands in a mod.', options: opts([['ask_each_time', 'Ask each time'], ['run_without_asking', 'Run without asking']]) },
    { key: 'components', label: 'Components', help: 'The parts ticked when you start a new mod.', type: 'list', options: opts([['docs.source', 'Source workflow documentation']]) },
    { key: 'workflows', label: 'Workflows', help: 'The workflows ticked when you start a new mod.', type: 'list', options: opts([['workflow.3d', '3D models'], ['workflow.live_tools', 'HOI4 Live Tools'], ['workflow.super_events', 'Super Events']]) },
    { key: 'git_mode', label: 'Git', help: 'How Setup prepares Git in a new mod.', options: opts([['initialize', 'Initialize a Git repository'], ['skip', 'Skip Git setup']]) },
    { key: 'imagegen_route', label: 'Image generation', help: 'Where hoi4-imagegen makes pictures.', options: opts([['chatgpt_login', 'ChatGPT sign-in'], ['openai', 'OpenAI'], ['gemini', 'Gemini'], ['fal', 'fal'], ['comfyui', 'ComfyUI']]) },
    { key: 'portraits_route', label: 'Portraits', help: 'Off, ComfyUI on this computer, or RunPod.', options: opts([['disabled', 'Off'], ['local', 'ComfyUI on this computer'], ['runpod', 'RunPod']]) },
    { key: 'models_3d_route', label: '3D models', help: 'Tripo\'s MCP server, the Tripo website, or Meshy.', options: opts([['mcp', 'Tripo MCP'], ['website', 'Tripo website']]) }
  ];

  var body = document.body;
  var account = null;
  var prefsVersion = 0;
  var prefsData = {};

  function $(id) { return document.getElementById(id); }
  function show(node, on) { if (node) { if (on) node.removeAttribute('hidden'); else node.setAttribute('hidden', ''); } }
  function text(node, t) { if (node) node.textContent = t || ''; }
  function err(node, t) { text(node, t); show(node, !!t); }
  function flash(node) { show(node, true); clearTimeout(node._t); node._t = setTimeout(function () { show(node, false); }, 4000); }

  function api(method, path, payload) {
    var ctl = typeof AbortController === 'function' ? new AbortController() : null;
    var timer = ctl ? setTimeout(function () { ctl.abort(); }, TIMEOUT_MS) : null;
    var init = { method: method, credentials: 'include', headers: { Accept: 'application/json' } };
    if (ctl) init.signal = ctl.signal;
    if (payload !== undefined) { init.headers['Content-Type'] = 'application/json'; init.body = JSON.stringify(payload); }
    return fetch(API + path, init).then(function (r) {
      if (timer) clearTimeout(timer);
      var type = r.headers.get('content-type') || '';
      var parse = type.indexOf('json') >= 0 ? r.json().catch(function () { return null; }) : Promise.resolve(null);
      return parse.then(function (d) { return { ok: r.ok, status: r.status, data: d, error: d && d.error ? d.error : null, raw: r }; });
    }, function () {
      if (timer) clearTimeout(timer);
      return { network: true, ok: false, status: 0, data: null, error: null };
    });
  }

  var MESSAGES = {
    invalid_credentials: 'That password is not correct.',
    rate_limited: 'Too many attempts. Wait a minute and try again.',
    conflict: 'These settings were changed on another device. The latest version is loaded: make your change again.',
    version_conflict: 'These settings were changed on another device. The latest version is loaded: make your change again.',
    unauthenticated: 'Your session ended. Sign in again.',
    mail_unavailable: 'Email is not available right now. Try again later.'
  };
  function message(r, fallback) {
    if (!r || r.network) return 'Could not reach the accounts service. Check your connection and try again.';
    var e = r.error || {};
    if (e.code === 'invalid_request' && e.message) return e.message;
    if (MESSAGES[e.code]) return MESSAGES[e.code];
    if (r.status === 409) return MESSAGES.conflict;
    if (r.status === 429) return MESSAGES.rate_limited;
    if (r.status === 401) return MESSAGES.unauthenticated;
    if (r.status >= 500) return 'Something went wrong on our side. Try again in a moment.';
    return e.message || fallback || 'Something went wrong. Try again.';
  }

  function busy(btn, on, label) {
    if (!btn) return;
    btn.disabled = on;
    if (on) { btn.setAttribute('data-label', btn.textContent); if (label) btn.textContent = label; }
    else if (btn.hasAttribute('data-label')) { btn.textContent = btn.getAttribute('data-label'); btn.removeAttribute('data-label'); }
  }

  function setState(s) { body.dataset.state = s; }

  function date(iso) {
    if (!iso) return '';
    var d = new Date(iso);
    if (isNaN(d)) return '';
    return d.toLocaleDateString(undefined, { year: 'numeric', month: 'long', day: 'numeric' });
  }
  function ago(iso) {
    var d = new Date(iso); if (isNaN(d)) return '';
    var s = Math.round((Date.now() - d.getTime()) / 1000);
    if (s < 90) return 'just now';
    var m = Math.round(s / 60); if (m < 60) return m + ' minutes ago';
    var h = Math.round(m / 60); if (h < 36) return h + (h === 1 ? ' hour ago' : ' hours ago');
    return date(iso);
  }
  function device(ua) {
    ua = ua || '';
    if (!ua) return 'Unknown device';
    if (/hoi4.?agentic.?setup|tauri/i.test(ua)) return 'HOI4 Agentic Setup' + (/windows/i.test(ua) ? ' on Windows' : /mac os|macintosh/i.test(ua) ? ' on macOS' : /linux/i.test(ua) ? ' on Linux' : '');
    var b = /edg\//i.test(ua) ? 'Edge' : /opr\//i.test(ua) ? 'Opera' : /firefox\//i.test(ua) ? 'Firefox' : /chrome\//i.test(ua) ? 'Chrome' : /safari\//i.test(ua) ? 'Safari' : /curl|python|node|reqwest/i.test(ua) ? 'A program' : 'A browser';
    var o = /windows/i.test(ua) ? 'Windows' : /iphone|ipad/i.test(ua) ? 'iOS' : /android/i.test(ua) ? 'Android' : /mac os|macintosh/i.test(ua) ? 'macOS' : /linux/i.test(ua) ? 'Linux' : '';
    return b + (o ? ' on ' + o : '');
  }

  // ---------- profile ----------
  function renderProfile() {
    text($('p-email'), account.email);
    // Without a display name the name line already is the address.
    show($('p-email'), !!(account.display_name || '').trim());
    show($('p-verified'), account.email_verified);
    show($('p-unverified'), !account.email_verified);
    show($('p-verify'), !account.email_verified);
    text($('p-since'), account.created_at ? 'Member since ' + date(account.created_at) : '');
    $('p-name').value = account.display_name || '';
    var has = !!account.picture_version;
    $('p-avatar').setAttribute('aria-label', has ? 'Change profile picture' : 'Add a profile picture');
    text($('p-upload'), has ? 'Replace picture' : 'Upload a picture');
    show($('p-remove'), has);
  }

  // ---------- profile picture: changed on the avatar itself ----------
  function menuOpen(on) {
    show($('p-avmenu'), on);
    $('p-avatar').setAttribute('aria-expanded', on ? 'true' : 'false');
    if (on) $('p-upload').focus();
  }
  function pictureMessage(r) {
    if (r && (r.status === 404 || r.status === 405)) return 'Profile pictures are not available yet. Try again later.';
    if (r && r.status === 429) return 'Too many pictures in a short time. Wait a few minutes and try again.';
    if (r && (r.status === 413 || r.status === 415) && r.error && r.error.message) return r.error.message;
    if (r && r.status === 413) return 'That picture is too large. Use a smaller one.';
    return message(r);
  }
  function pictureDone(version) {
    account.picture_version = version || null;
    if (window.HFAccount) window.HFAccount.set(account);
    renderProfile();
    text($('ac-status'), version ? 'Profile picture saved.' : 'Profile picture removed.');
  }

  var crop = { img: null };
  function drawCrop() {
    var img = crop.img; if (!img) return;
    var c = $('crop-canvas'), g = c.getContext('2d');
    var w = img.naturalWidth, h = img.naturalHeight;
    var side = Math.min(w, h) / parseFloat($('crop-zoom').value);
    var sx = (w - side) * parseFloat($('crop-x').value), sy = (h - side) * parseFloat($('crop-y').value);
    g.clearRect(0, 0, PICTURE_SIZE, PICTURE_SIZE);
    g.imageSmoothingQuality = 'high';
    g.drawImage(img, sx, sy, side, side, 0, 0, PICTURE_SIZE, PICTURE_SIZE);
  }
  function onFile() {
    var f = $('p-file').files && $('p-file').files[0];
    $('p-file').value = '';
    if (!f) return;
    err($('pic-error'), '');
    if (!/^image\/(png|jpeg|webp)$/.test(f.type)) { err($('pic-error'), 'Use a PNG, JPEG or WebP picture.'); return; }
    var url = URL.createObjectURL(f);
    var img = new Image();
    img.onload = function () {
      crop.img = img;
      $('crop-zoom').value = 1; $('crop-x').value = 0.5; $('crop-y').value = 0.5;
      err($('crop-error'), '');
      drawCrop();
      $('crop').showModal();
    };
    img.onerror = function () { URL.revokeObjectURL(url); err($('pic-error'), 'That file could not be read as a picture.'); };
    img.src = url;
  }
  function closeCrop() {
    if (crop.img) { URL.revokeObjectURL(crop.img.src); crop.img = null; }
    if ($('crop').open) $('crop').close();
    $('p-avatar').focus();
  }
  // WebP where the browser writes it, lowering the quality until it fits, else PNG.
  function encode(canvas) {
    var qs = [0.9, 0.8, 0.7, 0.6, 0.5, 0.4];
    function attempt(i) {
      return new Promise(function (res) { canvas.toBlob(res, 'image/webp', qs[i]); }).then(function (b) {
        if (b && b.type === 'image/webp') return b.size <= PICTURE_LIMIT || i === qs.length - 1 ? b : attempt(i + 1);
        return new Promise(function (res) { canvas.toBlob(res, 'image/png'); });
      });
    }
    return attempt(0);
  }
  function onCropUse(e) {
    e.preventDefault();
    var btn = $('crop-use');
    err($('crop-error'), '');
    busy(btn, true, 'Saving...');
    encode($('crop-canvas')).then(function (blob) {
      if (!blob) throw new Error('encode');
      return fetch(API + '/account/picture', { method: 'PUT', credentials: 'include', headers: { 'Content-Type': blob.type, Accept: 'application/json' }, body: blob })
        .then(function (r) { return r.json().catch(function () { return null; }).then(function (d) { return { ok: r.ok, status: r.status, data: d, error: d && d.error ? d.error : null }; }); },
          function () { return { network: true, ok: false, status: 0 }; });
    }).then(function (r) {
      busy(btn, false);
      if (r.ok && r.data) { closeCrop(); pictureDone(r.data.picture_version); }
      else err($('crop-error'), pictureMessage(r));
    }, function () { busy(btn, false); err($('crop-error'), 'Your browser could not prepare the picture. Try another one.'); });
  }
  function onRemovePicture() {
    menuOpen(false);
    err($('pic-error'), '');
    api('DELETE', '/account/picture').then(function (r) {
      if (r.ok) pictureDone(null);
      else err($('pic-error'), pictureMessage(r));
      $('p-avatar').focus();
    });
  }

  function onProfile(e) {
    e.preventDefault();
    err($('profile-error'), '');
    var name = $('p-name').value.trim();
    var payload = { display_name: name };
    var btn = $('profile-save');
    busy(btn, true, 'Saving...');
    api('PATCH', '/account/profile', payload).then(function (r) {
      busy(btn, false);
      if (r.ok && r.data && r.data.account) {
        account = r.data.account;
        if (window.HFAccount) window.HFAccount.set(account);
        renderProfile();
        flash($('profile-ok'));
      } else if (r.status === 404 || r.status === 405) {
        err($('profile-error'), 'Changing your name is not available yet. Try again later.');
      } else {
        err($('profile-error'), message(r));
      }
    });
  }

  function onResend() {
    var b = $('p-resend');
    busy(b, true, 'Sending...');
    api('POST', '/auth/resend-verification').then(function (r) {
      busy(b, false);
      if (r.ok) { text($('ac-status'), r.data && r.data.already_verified ? 'Your email address is already verified.' : 'Verification email sent. Check your inbox.'); }
      else text($('ac-status'), r.status === 429 ? 'Too many emails in a short time. Wait a few minutes and try again.' : message(r));
    });
  }

  // ---------- setup defaults ----------
  function has(k) { return k && Object.prototype.hasOwnProperty.call(prefsData, k) && prefsData[k] !== null && prefsData[k] !== ''; }
  function valueOf(p) { return has(p.key) ? prefsData[p.key] : has(p.fallback) ? prefsData[p.fallback] : undefined; }
  function labelOf(p, v) { var o = (p.options || []).filter(function (x) { return x.value === v; })[0]; return o ? o.label : v; }

  // One key per request: PATCH {"set"} or {"remove"}. Before the merge route is live the server
  // answers 404 or 405, and the change goes as a whole-object PUT on the latest version instead.
  function savePref(key, value) {
    var patch = value === undefined ? { remove: [key] } : { set: {} };
    if (value !== undefined) patch.set[key] = value;
    return api('PATCH', '/sync/preferences', patch).then(function (r) {
      if (r.status !== 404 && r.status !== 405) return r;
      return api('GET', '/sync/preferences').then(function (g) {
        if (!g.ok || !g.data) return g;
        var next = {}, cur = g.data.preferences || {};
        for (var k in cur) if (Object.prototype.hasOwnProperty.call(cur, k)) next[k] = cur[k];
        if (value === undefined) delete next[key]; else next[key] = value;
        return api('PUT', '/sync/preferences', { preferences: next, base_version: g.data.version || 0 });
      });
    }).then(function (r) {
      if (r.ok && r.data) { prefsData = r.data.preferences || prefsData; prefsVersion = r.data.version || prefsVersion; }
      return r;
    });
  }

  window.addEventListener('resize', function () { Array.prototype.forEach.call(document.querySelectorAll('.mselsum'), function (x) { if (x._fit) x._fit(); }); });
  function closeAllMsel(except) {
    Array.prototype.forEach.call(document.querySelectorAll('.msel.open'), function (d) { if (d !== except && d._close) d._close(false); });
  }
  document.addEventListener('click', function (e) { if (!e.target.closest('.msel')) closeAllMsel(null); });

  function renderPrefs() {
    var list = $('prefs-list');
    list.textContent = '';
    PREFS.forEach(function (p) {
      var v = valueOf(p);
      var row = document.createElement('div');
      row.className = 'pref';
      var id = 'pref-' + p.key.replace(/[^a-z0-9]+/gi, '-');
      var info = document.createElement('div');
      info.className = 'preftext';
      var lab = document.createElement('label');
      lab.className = 'preflabel';
      lab.htmlFor = id;
      lab.id = id + '-label';
      lab.textContent = p.label;
      info.appendChild(lab);
      var help = document.createElement('span'); help.className = 'prefhelp'; help.id = id + '-help'; help.textContent = p.help; info.appendChild(help);
      row.appendChild(info);
      var ctl = document.createElement('div'); ctl.className = 'prefctl';
      var state = document.createElement('span'); state.className = 'prefstate'; state.setAttribute('role', 'status'); state.setAttribute('aria-live', 'polite');
      var report = function (r) {
        state.classList.toggle('bad', !r.ok);
        state.textContent = r.ok ? 'Saved' : message(r, 'Not saved.');
        if (r.ok) { clearTimeout(state._t); state._t = setTimeout(function () { state.textContent = ''; }, 3000); }
      };
      if (p.type === 'list') {
        // A multi-select dropdown: closed it reads like the other dropdowns and shows the choice,
        // open it lists every option with a tick. Arrows move, Space or Enter ticks, Escape closes.
        var main = valueOf(PREFS.filter(function (x) { return x.key === p.without; })[0] || {});
        var stored = Array.isArray(v) ? v.slice() : undefined;
        var chosen = stored ? stored.slice() : [];
        var listOpts = p.options.slice();
        chosen.forEach(function (cid) { if (!listOpts.some(function (o) { return o.value === cid; })) listOpts.push({ value: cid, label: cid + ' (not offered here)' }); });
        listOpts = listOpts.filter(function (o) { return o.value !== main; });
        var dd = document.createElement('div'); dd.className = 'msel';
        var btn = document.createElement('button');
        btn.type = 'button'; btn.id = id; btn.className = 'mselbtn';
        btn.setAttribute('aria-haspopup', 'listbox'); btn.setAttribute('aria-expanded', 'false'); btn.setAttribute('aria-controls', id + '-list');
        btn.setAttribute('aria-describedby', help.id);
        var sum = document.createElement('span'); sum.className = 'mselsum';
        var chev = document.createElementNS('http://www.w3.org/2000/svg', 'svg'); chev.setAttribute('class', 'icon mselchev'); chev.setAttribute('aria-hidden', 'true');
        var use = document.createElementNS('http://www.w3.org/2000/svg', 'use'); use.setAttribute('href', '#i-chevron'); chev.appendChild(use);
        btn.appendChild(sum); btn.appendChild(chev);
        var lb = document.createElement('ul');
        lb.id = id + '-list'; lb.className = 'msellist'; lb.setAttribute('role', 'listbox'); lb.setAttribute('aria-multiselectable', 'true');
        lb.setAttribute('aria-labelledby', lab.id); lb.hidden = true;
        var items = listOpts.map(function (o) {
          var li = document.createElement('li');
          li.setAttribute('role', 'option'); li.tabIndex = -1; li.dataset.value = o.value;
          li.setAttribute('aria-selected', chosen.indexOf(o.value) >= 0 ? 'true' : 'false');
          var tick = document.createElement('span'); tick.className = 'mseltick'; tick.setAttribute('aria-hidden', 'true');
          li.appendChild(tick); li.appendChild(document.createTextNode(o.label));
          lb.appendChild(li);
          return li;
        });
        var summarise = function () {
          var names = listOpts.filter(function (o) { return chosen.indexOf(o.value) >= 0; }).map(function (o) { return o.label; });
          sum.textContent = names.length ? names.join(', ') : stored ? 'None' : 'Not chosen yet';
          btn.setAttribute('aria-label', p.label + ': ' + sum.textContent);
          // The names while they fit the box, else a count, as in HOI4 Agentic Setup.
          if (names.length > 1 && sum.isConnected && sum.scrollWidth > sum.clientWidth) sum.textContent = names.length + ' chosen';
        };
        sum._fit = summarise;
        var open = function (focusIdx) {
          closeAllMsel(dd);
          lb.hidden = false; btn.setAttribute('aria-expanded', 'true'); dd.classList.add('open');
          cue();
          var i = typeof focusIdx === 'number' ? focusIdx : Math.max(0, items.findIndex(function (li) { return li.getAttribute('aria-selected') === 'true'; }));
          if (items[i]) items[i].focus();
        };
        var close = function (refocus) {
          if (lb.hidden) return;
          lb.hidden = true; btn.setAttribute('aria-expanded', 'false'); dd.classList.remove('open');
          if (refocus) btn.focus();
        };
        dd._close = close;
        var toggle = function (li) {
          var val = li.dataset.value, at = chosen.indexOf(val);
          if (at >= 0) chosen.splice(at, 1); else chosen.push(val);
          li.setAttribute('aria-selected', at >= 0 ? 'false' : 'true');
          // Keep the order of the list, so every device writes the same array.
          chosen = listOpts.map(function (o) { return o.value; }).filter(function (x) { return chosen.indexOf(x) >= 0; });
          var next = chosen.length || p.keepEmpty ? chosen.slice() : undefined;
          stored = next;
          summarise();
          state.classList.remove('bad'); state.textContent = 'Saving...';
          savePref(p.key, next).then(report);
        };
        btn.addEventListener('click', function () { if (lb.hidden) open(); else close(false); });
        btn.addEventListener('keydown', function (e) {
          if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { e.preventDefault(); open(e.key === 'ArrowUp' ? items.length - 1 : undefined); }
        });
        var cue = function () { lb.classList.toggle('more', lb.scrollTop + lb.clientHeight < lb.scrollHeight - 2); };
        lb.addEventListener('scroll', cue);
        lb.addEventListener('click', function (e) { var li = e.target.closest('[role="option"]'); if (li) { toggle(li); li.focus(); } });
        lb.addEventListener('keydown', function (e) {
          var i = items.indexOf(document.activeElement);
          if (e.key === 'ArrowDown') { e.preventDefault(); items[Math.min(items.length - 1, i + 1)].focus(); }
          else if (e.key === 'ArrowUp') { e.preventDefault(); items[Math.max(0, i - 1)].focus(); }
          else if (e.key === 'Home') { e.preventDefault(); items[0].focus(); }
          else if (e.key === 'End') { e.preventDefault(); items[items.length - 1].focus(); }
          else if (e.key === ' ' || e.key === 'Enter') { e.preventDefault(); if (items[i]) toggle(items[i]); }
          else if (e.key === 'Escape') { e.preventDefault(); close(true); }
          else if (e.key === 'Tab') { close(false); }
        });
        summarise();
        dd.appendChild(btn); dd.appendChild(lb);
        ctl.appendChild(dd);
        requestAnimationFrame(summarise);
      } else {
        var sel = document.createElement('select');
        sel.id = id; sel.setAttribute('aria-describedby', help.id);
        var list2 = [{ value: '', label: 'Not chosen yet' }].concat(p.options);
        if (typeof v === 'string' && !p.options.some(function (o) { return o.value === v; })) list2.push({ value: v, label: v + ' (not offered here)' });
        list2.forEach(function (o) { var op = document.createElement('option'); op.value = o.value; op.textContent = o.label; if (o.value === (v || '')) op.selected = true; sel.appendChild(op); });
        sel.addEventListener('change', function () {
          state.classList.remove('bad'); state.textContent = 'Saving...';
          savePref(p.key, sel.value || undefined).then(function (r) {
            report(r);
            // The other coding clients never include the main one.
            if (r.ok && p.key === 'coding_client') renderPrefs();
          });
        });
        ctl.appendChild(sel);
      }
      ctl.appendChild(state);
      row.appendChild(ctl);
      list.appendChild(row);
    });
  }

  function loadPrefs() {
    return api('GET', '/sync/preferences').then(function (r) {
      err($('prefs-error'), '');
      if (r.ok && r.data) {
        prefsData = r.data.preferences || {};
        prefsVersion = r.data.version || 0;
        renderPrefs();
      } else {
        renderPrefs();
        err($('prefs-error'), message(r, 'Your settings could not be loaded.'));
      }
    });
  }

  // ---------- security ----------
  function onPassword(e) {
    e.preventDefault();
    err($('pw-error'), '');
    var cur = $('pw-current').value, nw = $('pw-new').value, nw2 = $('pw-new2').value;
    if (!cur || !nw) { err($('pw-error'), 'Enter your current password and a new one.'); return; }
    if (nw.length < 10) { err($('pw-error'), 'Use a new password of at least 10 characters.'); return; }
    if (nw !== nw2) { err($('pw-error'), 'The two new passwords are different. Type them again.'); return; }
    var btn = $('pw-save');
    busy(btn, true, 'Changing...');
    api('POST', '/account/password', { current_password: cur, new_password: nw }).then(function (r) {
      busy(btn, false);
      $('pw-current').value = ''; $('pw-new').value = ''; $('pw-new2').value = '';
      if (r.ok) { flash($('pw-ok')); loadSessions(); }
      else err($('pw-error'), message(r));
    });
  }

  function loadSessions() {
    var ul = $('sessions');
    return api('GET', '/account/sessions').then(function (r) {
      ul.textContent = '';
      if (!r.ok || !r.data) { err($('sessions-error'), message(r, 'Your sessions could not be loaded.')); return; }
      err($('sessions-error'), '');
      (r.data.sessions || []).forEach(function (s) {
        var li = document.createElement('li');
        li.className = 'rowl';
        var main = document.createElement('div');
        main.className = 'rowlt';
        var t = document.createElement('strong'); t.textContent = device(s.user_agent);
        main.appendChild(t);
        if (s.current) { var b = document.createElement('span'); b.className = 'okpill'; b.textContent = 'This device'; t.appendChild(document.createTextNode(' ')); t.appendChild(b); }
        var m = document.createElement('span'); m.className = 'rowlm';
        m.textContent = 'Signed in ' + date(s.created_at) + (s.last_seen_at ? ', last active ' + ago(s.last_seen_at) : '');
        main.appendChild(m);
        li.appendChild(main);
        var btn = document.createElement('button');
        btn.type = 'button'; btn.className = 'btn small'; btn.textContent = 'Sign out';
        btn.setAttribute('aria-label', 'Sign out ' + device(s.user_agent) + (s.current ? ', this device' : ''));
        btn.addEventListener('click', function () {
          busy(btn, true, 'Signing out...');
          api('DELETE', '/account/sessions/' + encodeURIComponent(s.id)).then(function (rr) {
            if (rr.ok || rr.status === 404) {
              if (s.current) { if (window.HFAccount) window.HFAccount.clear(); location.href = '/signin'; return; }
              loadSessions();
            } else { busy(btn, false); err($('sessions-error'), message(rr)); }
          });
        });
        li.appendChild(btn);
        ul.appendChild(li);
      });
    });
  }

  function onSignoutAll() {
    var btn = $('signout-all');
    busy(btn, true, 'Signing out...');
    api('POST', '/auth/signout-all').then(function (r) {
      busy(btn, false);
      if (r.ok || r.status === 401) { if (window.HFAccount) window.HFAccount.clear(); location.href = '/signin'; }
      else err($('sessions-error'), message(r));
    });
  }

  // ---------- data ----------
  function loadProjects() {
    var ul = $('projects');
    return api('GET', '/sync/projects').then(function (r) {
      ul.textContent = '';
      if (!r.ok || !r.data) { err($('projects-error'), message(r, 'Your projects could not be loaded.')); show($('projects-empty'), false); return; }
      var list = r.data.projects || [];
      show($('projects-empty'), !list.length);
      list.forEach(function (p) {
        var li = document.createElement('li');
        li.className = 'rowl';
        var main = document.createElement('div'); main.className = 'rowlt';
        var t = document.createElement('strong'); t.textContent = p.name || 'Unnamed project';
        var m = document.createElement('span'); m.className = 'rowlm';
        m.textContent = [p.mod_folder, p.updated_at ? 'Synced ' + ago(p.updated_at) : ''].filter(Boolean).join('. ');
        main.appendChild(t); main.appendChild(m);
        li.appendChild(main);
        ul.appendChild(li);
      });
    });
  }

  function onExport() {
    var btn = $('export');
    err($('export-error'), '');
    busy(btn, true, 'Preparing...');
    fetch(API + '/account/export', { credentials: 'include' }).then(function (r) {
      if (!r.ok) throw r;
      return r.blob();
    }).then(function (blob) {
      busy(btn, false);
      var a = document.createElement('a');
      a.href = URL.createObjectURL(blob);
      a.download = 'hoi4-account-export.json';
      document.body.appendChild(a); a.click(); a.remove();
      setTimeout(function () { URL.revokeObjectURL(a.href); }, 5000);
    }, function (r) {
      busy(btn, false);
      err($('export-error'), r && r.status ? message({ status: r.status }) : message({ network: true }));
    });
  }

  function onDeleteOpen() {
    show($('del-form'), true);
    show($('del-open'), false);
    show($('del-pw-field'), account.has_password !== false);
    text($('del-ask'), '');
    var ask = $('del-ask');
    var strong = document.createElement('strong'); strong.textContent = 'Are you sure?';
    ask.appendChild(strong);
    ask.appendChild(document.createTextNode(account.has_password !== false ? ' Type your email address and password to confirm.' : ' Type your email address to confirm.'));
    $('del-form').scrollIntoView({ block: 'nearest' });
    $('del-email').focus({ preventScroll: true });
  }
  function onDeleteCancel() {
    show($('del-form'), false);
    show($('del-open'), true);
    $('del-email').value = ''; $('del-pw').value = '';
    err($('del-error'), '');
  }
  function onDelete(e) {
    e.preventDefault();
    err($('del-error'), '');
    var typed = $('del-email').value.trim();
    if (typed.toLowerCase() !== (account.email || '').toLowerCase()) { err($('del-error'), 'Type your email address exactly as it shows above.'); return; }
    var payload = { confirm_email: typed };
    if (account.has_password !== false) {
      if (!$('del-pw').value) { err($('del-error'), 'Enter your password.'); return; }
      payload.password = $('del-pw').value;
    }
    var btn = $('del-confirm');
    busy(btn, true, 'Deleting...');
    api('DELETE', '/account', payload).then(function (r) {
      busy(btn, false);
      $('del-pw').value = '';
      if (r.ok) {
        if (window.HFAccount) window.HFAccount.clear();
        location.href = '/?account=deleted';
      } else err($('del-error'), message(r));
    });
  }

  // ---------- start ----------
  // Discord link and support sharing (accounts 0.4.0). An older server sends no "discord" key:
  // then the block says it is not available yet instead of offering a button that fails.
  var DISCORD_REASONS = {
    expired: 'The link took too long or was used already. Try Link Discord again.',
    denied: 'Discord was not linked, because the request was cancelled in Discord.',
    taken: 'That Discord account is already linked to another HOI4 Factory account. Unlink it there first.',
    failed: 'Discord could not be linked. Try again in a moment.'
  };
  function discordSoon() {
    show($('d-soon'), true); show($('d-on'), false); show($('d-off'), true);
    $('d-link').disabled = true;
  }
  function renderDiscord() {
    err($('d-error'), '');
    if (!account || !Object.prototype.hasOwnProperty.call(account, 'discord')) { discordSoon(); return; }
    show($('d-soon'), false);
    $('d-link').disabled = false;
    var d = account.discord;
    show($('d-off'), !d); show($('d-on'), !!d);
    if (!d) return;
    text($('d-user'), d.username || d.user_id);
    text($('d-since'), d.linked_at ? 'Linked ' + date(d.linked_at) : '');
    $('d-share').checked = !!account.support_sharing;
    loadReads();
  }
  // What read the setup state, in words: the service records a short context tag with each read.
  var READ_LABELS = { 'assistant:site': 'Chat on the website', 'assistant:web': 'Chat in the browser edition', 'assistant:desktop': 'Chat in the app', 'link-status': 'Discord link check' };
  function readLabel(context) {
    if (!context) return 'Help in Discord';
    if (READ_LABELS[context]) return READ_LABELS[context];
    if (context.indexOf('assistant:') === 0) return 'Chat';
    return 'Help in Discord';
  }
  function loadReads() {
    api('GET', '/account/support-reads').then(function (r) {
      var reads = r.ok && r.data && Array.isArray(r.data.reads) ? r.data.reads : [];
      var list = $('d-readlist'); list.textContent = '';
      reads.slice(0, 5).forEach(function (x) {
        var li = document.createElement('li');
        var what = document.createElement('span'); what.className = 'what'; what.textContent = readLabel(x.context);
        var when = document.createElement('time'); when.dateTime = x.at; when.title = date(x.at); when.textContent = ago(x.at);
        li.appendChild(what); li.appendChild(when);
        list.appendChild(li);
      });
      show($('d-noreads'), !reads.length);
    });
  }
  // Linking runs in this browser (accounts 0.6.0 and later): the start sets a cookie the callback checks, so a link
  // can only be finished by the browser that started it, and the linked Discord account may then also sign in.
  function onDiscordLink() {
    var btn = $('d-link');
    busy(btn, true, 'Opening Discord...'); err($('d-error'), '');
    location.href = API + '/auth/discord/start?link=1&return_to=' + encodeURIComponent('/account?discord=linked#discord');
  }
  function onDiscordUnlink() {
    var btn = $('d-unlink');
    busy(btn, true, 'Unlinking...'); err($('d-error'), '');
    api('DELETE', '/account/discord').then(function (r) {
      busy(btn, false);
      if (!r.ok) { err($('d-error'), message(r, 'Discord could not be unlinked. Try again.')); return; }
      account.discord = null; account.support_sharing = false;
      renderDiscord();
      text($('ac-status'), 'Discord unlinked. ChaosX Bot can no longer read your setup state.');
      $('d-link').focus();
    });
  }
  function onShare() {
    var box = $('d-share'), want = box.checked;
    box.disabled = true; err($('d-error'), '');
    api('PUT', '/account/support-sharing', { enabled: want }).then(function (r) {
      box.disabled = false;
      if (!r.ok) {
        box.checked = !want;
        err($('d-error'), r.error && r.error.code === 'discord_not_linked' ? 'Link Discord first, then turn this on.' : message(r, 'The change was not saved. Try again.'));
        return;
      }
      if (r.data && r.data.account) account = r.data.account; else account.support_sharing = want;
      text($('ac-status'), want ? 'ChaosX Bot can now read your setup state when you ask for help.' : 'ChaosX Bot can no longer read your setup state.');
    });
  }
  // Discord sends the person back with ?discord=linked or ?discord=error&reason=...
  function discordReturn() {
    var q = new URLSearchParams(location.search), d = q.get('discord'), e = q.get('error') || '';
    if (!d && e.indexOf('discord_') !== 0) return;
    // The sign-in link flow reports a failure as ?error=discord_<reason>.
    if (e.indexOf('discord_') === 0) err($('d-error'), DISCORD_REASONS[{ already_linked: 'taken', denied: 'denied', state_mismatch: 'expired', state_invalid: 'expired' }[e.slice(8)]] || DISCORD_REASONS.failed);
    else if (d === 'linked') text($('ac-status'), 'Discord linked. You can sign in with it and let ChaosX Bot see your setup state below.');
    else err($('d-error'), DISCORD_REASONS[q.get('reason')] || DISCORD_REASONS.failed);
    q.delete('discord'); q.delete('reason'); q.delete('error');
    history.replaceState(null, '', location.pathname + (q.toString() ? '?' + q : '') + '#discord');
    var t = $('discord'); if (t) t.scrollIntoView();
  }

  function load() {
    setState('loading');
    api('GET', '/auth/me').then(function (r) {
      if (r.status === 401 || r.status === 403) { if (window.HFAccount) window.HFAccount.clear(); setState('signedout'); return; }
      if (!r.ok || !r.data || !r.data.account) {
        text($('down-title'), r.network ? 'You are offline or the accounts service is not reachable' : 'The accounts service is having trouble');
        setState('down');
        return;
      }
      account = r.data.account;
      if (window.HFAccount) window.HFAccount.set(account);
      renderProfile();
      renderDiscord();
      show($('pw-form'), account.has_password !== false);
      show($('pw-github'), account.has_password === false);
      setState('ready');
      loadPrefs(); loadSessions(); loadProjects();
      if (location.search.indexOf('discord=') >= 0) discordReturn();
      else if (location.hash) { var t = document.querySelector(location.hash); if (t) t.scrollIntoView(); }
    });
  }

  $('profile-form').addEventListener('submit', onProfile);
  $('d-link').addEventListener('click', onDiscordLink);
  $('d-unlink').addEventListener('click', onDiscordUnlink);
  $('d-share').addEventListener('change', onShare);
  $('p-resend').addEventListener('click', onResend);
  $('p-avatar').addEventListener('click', function () { menuOpen($('p-avmenu').hidden); });
  $('p-upload').addEventListener('click', function () { menuOpen(false); $('p-file').click(); });
  $('p-remove').addEventListener('click', onRemovePicture);
  $('p-file').addEventListener('change', onFile);
  document.addEventListener('click', function (e) { if (!$('p-avmenu').hidden && !e.target.closest('.avwrap')) menuOpen(false); });
  document.addEventListener('keydown', function (e) { if (e.key === 'Escape' && !$('p-avmenu').hidden) { menuOpen(false); $('p-avatar').focus(); } });
  ['crop-zoom', 'crop-x', 'crop-y'].forEach(function (id) { $(id).addEventListener('input', drawCrop); });
  $('crop-form').addEventListener('submit', onCropUse);
  $('crop-cancel').addEventListener('click', closeCrop);
  $('crop').addEventListener('cancel', function (e) { e.preventDefault(); closeCrop(); });
  $('pw-form').addEventListener('submit', onPassword);
  $('signout-all').addEventListener('click', onSignoutAll);
  $('export').addEventListener('click', onExport);
  $('del-open').addEventListener('click', onDeleteOpen);
  $('del-cancel').addEventListener('click', onDeleteCancel);
  $('del-form').addEventListener('submit', onDelete);
  $('retry').addEventListener('click', load);
  window.addEventListener('hf-account', function (e) { if (!e.detail && body.dataset.state === 'ready') setState('signedout'); });
  window.addEventListener('online', function () { if (body.dataset.state === 'down') load(); });
  // The section nav marks the section you are reading.
  var navLinks = Array.prototype.slice.call(document.querySelectorAll('.acnav a')), spyQueued = false;
  function spy() {
    spyQueued = false;
    if (body.dataset.state !== 'ready') return;
    var current = navLinks[0];
    navLinks.forEach(function (a) { var s = document.querySelector(a.getAttribute('href')); if (s && s.getBoundingClientRect().top <= 140) current = a; });
    if (innerHeight + scrollY >= document.documentElement.scrollHeight - 2) current = navLinks[navLinks.length - 1];
    navLinks.forEach(function (a) { if (a === current) a.setAttribute('aria-current', 'true'); else a.removeAttribute('aria-current'); });
  }
  function queueSpy() { if (!spyQueued) { spyQueued = true; requestAnimationFrame(spy); } }
  window.addEventListener('scroll', queueSpy, { passive: true });
  window.addEventListener('resize', queueSpy);
  new MutationObserver(queueSpy).observe(body, { attributes: true, attributeFilter: ['data-state'] });
  load();
})();
