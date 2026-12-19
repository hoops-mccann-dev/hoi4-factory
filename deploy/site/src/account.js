/* HOI4 Factory account page: profile, synced settings, security and data.
 * Talks only to the accounts API with the session cookie. Never logs or stores a password.
 */
(function () {
  'use strict';
  var API = 'https://api.hoi4factory.app/api/v1';
  var TIMEOUT_MS = 12000;
  var COLOURS = ['red', 'orange', 'amber', 'green', 'teal', 'blue', 'indigo', 'purple', 'pink', 'slate'];

  // Settings shared with HOI4 Agentic Setup, by their key in /sync/preferences. Unknown keys are kept.
  // The setup assistant: the labels are the ones HOI4 Agentic Setup shows. Older desktop builds
  // stored it as aiProvider, so that is read as a fallback, and only assistant is written.
  var ASSISTANTS = [
    ['free', 'Free model'], ['claude_account', 'Claude'], ['codex', 'Codex'], ['gemini_account', 'Gemini (account, experimental)'],
    ['grok_account', 'Grok (account, experimental)'], ['claude', 'Claude API key'], ['gemini', 'Gemini API key'], ['grok', 'Grok API key'],
    ['openai', 'OpenAI API key'], ['kimi', 'Kimi'], ['glm', 'GLM'], ['deepseek', 'DeepSeek'], ['openrouter', 'OpenRouter'],
    ['local', 'Local model'], ['custom', 'Other provider']
  ];
  var PREFS = [{
    key: 'assistant', fallback: 'aiProvider', label: 'Setup assistant', default: 'free',
    help: 'The AI that analyzes and prepares your mod in HOI4 Agentic Setup. Keys and sign-ins stay on each computer.',
    options: ASSISTANTS.map(function (a) { return { value: a[0], label: a[1] }; })
  }];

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
    var row = $('p-colours');
    row.textContent = '';
    var choices = [''].concat(COLOURS);
    choices.forEach(function (c) {
      var id = 'sw-' + (c || 'auto');
      var lab = document.createElement('label');
      lab.className = 'sw';
      lab.title = c ? c.charAt(0).toUpperCase() + c.slice(1) : 'Automatic';
      var inp = document.createElement('input');
      inp.type = 'radio'; inp.name = 'avatar_color'; inp.value = c; inp.id = id;
      inp.checked = (account.avatar_color || '') === c;
      inp.setAttribute('aria-label', lab.title);
      var dot = document.createElement('span');
      dot.className = 'swdot' + (c ? '' : ' auto');
      dot.style.background = window.HFAccount ? (c ? window.HFAccount.colour(c) : window.HFAccount.autoColour(account)) : '';
      if (!c) { dot.textContent = 'Auto'; }
      lab.appendChild(inp); lab.appendChild(dot);
      row.appendChild(lab);
    });
  }

  function onProfile(e) {
    e.preventDefault();
    err($('profile-error'), '');
    var name = $('p-name').value.trim();
    var picked = document.querySelector('input[name="avatar_color"]:checked');
    var colour = picked ? picked.value : '';
    var payload = { display_name: name, avatar_color: colour || null };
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
        err($('profile-error'), 'Changing your profile opens with the next accounts update. Your name and colour are not saved yet.');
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
      else text($('ac-status'), message(r));
    });
  }

  // ---------- settings ----------
  function renderPrefs() {
    var list = $('prefs-list');
    list.textContent = '';
    show($('prefs-empty'), !PREFS.length);
    show($('prefs-save').parentNode, !!PREFS.length);
    PREFS.forEach(function (p) {
      var has = function (k) { return k && Object.prototype.hasOwnProperty.call(prefsData, k) && prefsData[k] !== null && prefsData[k] !== ''; };
      var v = has(p.key) ? prefsData[p.key] : has(p.fallback) ? prefsData[p.fallback] : p.default;
      var row = document.createElement('div');
      row.className = 'pref';
      var id = 'pref-' + p.key.replace(/[^a-z0-9]+/gi, '-');
      var info = document.createElement('div');
      info.className = 'preftext';
      var lab = document.createElement('label');
      lab.htmlFor = id; lab.textContent = p.label;
      info.appendChild(lab);
      if (p.help) { var h = document.createElement('span'); h.className = 'prefhelp'; h.textContent = p.help; info.appendChild(h); }
      row.appendChild(info);
      var ctl;
      if (p.type === 'boolean') {
        ctl = document.createElement('input');
        ctl.type = 'checkbox'; ctl.className = 'switch'; ctl.checked = !!v; ctl.setAttribute('role', 'switch');
      } else if (p.options) {
        ctl = document.createElement('select');
        var opts = p.options.slice();
        if (typeof v === 'string' && !opts.some(function (o) { return o.value === v; })) opts.unshift({ value: v, label: v });
        opts.forEach(function (o) { var op = document.createElement('option'); op.value = o.value; op.textContent = o.label; if (o.value === v) op.selected = true; ctl.appendChild(op); });
      } else {
        ctl = document.createElement('input'); ctl.type = 'text'; ctl.value = v == null ? '' : v;
      }
      ctl.id = id; ctl.dataset.key = p.key; ctl.dataset.type = p.type || 'string';
      row.appendChild(ctl);
      list.appendChild(row);
    });
  }

  function loadPrefs() {
    return api('GET', '/sync/preferences').then(function (r) {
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

  function onPrefs(e) {
    e.preventDefault();
    err($('prefs-error'), '');
    var next = {};
    for (var k in prefsData) if (Object.prototype.hasOwnProperty.call(prefsData, k)) next[k] = prefsData[k];
    Array.prototype.forEach.call($('prefs-list').querySelectorAll('[data-key]'), function (c) {
      next[c.dataset.key] = c.dataset.type === 'boolean' ? c.checked : c.value;
    });
    var btn = $('prefs-save');
    busy(btn, true, 'Saving...');
    api('PUT', '/sync/preferences', { preferences: next, base_version: prefsVersion }).then(function (r) {
      busy(btn, false);
      if (r.ok && r.data) {
        prefsData = r.data.preferences || next; prefsVersion = r.data.version || prefsVersion + 1;
        renderPrefs(); flash($('prefs-ok'));
      } else if (r.status === 409) {
        loadPrefs().then(function () { err($('prefs-error'), MESSAGES.conflict); });
      } else err($('prefs-error'), message(r));
    });
  }

  // ---------- security ----------
  function onPassword(e) {
    e.preventDefault();
    err($('pw-error'), '');
    var cur = $('pw-current').value, nw = $('pw-new').value;
    if (!cur || !nw) { err($('pw-error'), 'Enter your current password and a new one.'); return; }
    if (nw.length < 10) { err($('pw-error'), 'Use a new password of at least 10 characters.'); return; }
    var btn = $('pw-save');
    busy(btn, true, 'Changing...');
    api('POST', '/account/password', { current_password: cur, new_password: nw }).then(function (r) {
      busy(btn, false);
      $('pw-current').value = ''; $('pw-new').value = '';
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
        btn.type = 'button'; btn.className = 'btn small'; btn.textContent = s.current ? 'Sign out here' : 'Sign out';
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
        m.textContent = [p.mod_folder, p.updated_at ? 'synced ' + ago(p.updated_at) : ''].filter(Boolean).join(' \u00b7 ');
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
      show($('pw-form'), account.has_password !== false);
      show($('pw-github'), account.has_password === false);
      setState('ready');
      loadPrefs(); loadSessions(); loadProjects();
      if (location.hash) { var t = document.querySelector(location.hash); if (t) t.scrollIntoView(); }
    });
  }

  $('profile-form').addEventListener('submit', onProfile);
  $('p-resend').addEventListener('click', onResend);
  $('prefs-form').addEventListener('submit', onPrefs);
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
