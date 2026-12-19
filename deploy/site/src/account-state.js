/* HOI4 Factory: the signed-in state of the shared header, on every page of the site and the docs.
 *
 * Loaded right after <header class="site"> without defer, so it runs before the first paint.
 * A hint in localStorage (address, display name, colour: no secret) shows the account at once
 * for a returning visitor, then GET /api/v1/auth/me with the session cookie confirms or clears it.
 * Other scripts call window.HFAccount.set(account) after sign-in or sign-up and
 * window.HFAccount.clear() after sign-out, and listen for the "hf-account" event.
 */
(function () {
  'use strict';
  var API = 'https://api.hoi4factory.app/api/v1';
  var KEY = 'hf-account';
  // The accounts service stores a palette name. Each shade keeps white text readable.
  var SHADES = { red: '#d63a3f', orange: '#d4531a', amber: '#b26b00', green: '#22874f', teal: '#0d8085', blue: '#2d6bd8', indigo: '#5753d0', purple: '#8a46c2', pink: '#c93a8f', slate: '#56657a' };
  var NAMES = ['red', 'orange', 'amber', 'green', 'teal', 'blue', 'indigo', 'purple', 'pink', 'slate'];
  var current = null;

  function all(sel) { return Array.prototype.slice.call(document.querySelectorAll(sel)); }

  function nameOf(a) { return (a.display_name || '').trim() || a.email || 'Your account'; }
  function initialOf(a) { return (nameOf(a).replace(/[^\p{L}\p{N}]/gu, '').charAt(0) || '?').toUpperCase(); }
  function colourOf(a) {
    if (a.avatar_color && SHADES[a.avatar_color]) return SHADES[a.avatar_color];
    // No colour chosen: derive one from the account id (the address for an older hint).
    var s = String(a.id || a.email || '').toLowerCase(), h = 0;
    for (var i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) | 0;
    return SHADES[NAMES[Math.abs(h) % NAMES.length]];
  }

  function apply(a) {
    current = a || null;
    document.documentElement.setAttribute('data-acct', a ? 'in' : 'out');
    all('.acct').forEach(function (el) {
      el.hidden = !a;
      if (!a) { el.removeAttribute('open'); return; }
      el.querySelector('summary').setAttribute('aria-label', 'Your account: ' + nameOf(a));
    });
    if (a) {
      all('.acct .av, [data-acct-av]').forEach(function (el) { el.textContent = initialOf(a); el.style.background = colourOf(a); });
      all('.acct .aname, [data-acct-name]').forEach(function (el) { el.textContent = nameOf(a); });
      all('.acct .aemail, [data-acct-email]').forEach(function (el) { el.textContent = a.email || ''; el.hidden = !a.display_name; });
    }
    all('.signin, .m-signin').forEach(function (el) { el.hidden = !!a; });
    all('.m-acct').forEach(function (el) { el.hidden = !a; });
  }

  function save(a) {
    try {
      if (a) localStorage.setItem(KEY, JSON.stringify({ id: a.id || '', email: a.email || '', display_name: a.display_name || '', avatar_color: a.avatar_color || '' }));
      else localStorage.removeItem(KEY);
    } catch (e) { /* storage blocked: the header still follows the session */ }
  }

  function emit() {
    var ev;
    try { ev = new CustomEvent('hf-account', { detail: current }); } catch (e) { ev = document.createEvent('CustomEvent'); ev.initCustomEvent('hf-account', false, false, current); }
    window.dispatchEvent(ev);
  }

  function set(a) { save(a); apply(a); emit(); }
  function clear() { save(null); apply(null); emit(); }

  function signout() {
    return fetch(API + '/auth/signout', { method: 'POST', credentials: 'include', headers: { Accept: 'application/json' } })
      .then(function (r) { if (r.status >= 500) throw new Error('server'); }, function () { throw new Error('network'); })
      .then(function () {
        clear();
        if (/^\/account(\/|$)/.test(location.pathname)) location.href = '/signin';
      });
  }

  var hint = null;
  try { hint = JSON.parse(localStorage.getItem(KEY) || 'null'); } catch (e) { hint = null; }
  apply(hint && hint.email ? hint : null);

  window.HFAccount = {
    api: API,
    get: function () { return current; },
    colour: function (name) { return SHADES[name] || ''; },
    autoColour: function (a) { return colourOf({ id: a && a.id, email: a && a.email }); },
    set: set,
    clear: clear,
    signout: signout,
    // 'checking' until the session answers, then 'up' or 'down'.
    status: 'checking'
  };

  fetch(API + '/auth/me', { credentials: 'include', headers: { Accept: 'application/json' } }).then(function (r) {
    if (r.status === 401 || r.status === 403) { window.HFAccount.status = 'up'; clear(); return; }
    if (!r.ok) { window.HFAccount.status = 'down'; emit(); return; }
    return r.json().then(function (d) {
      window.HFAccount.status = 'up';
      if (d && d.account) set(d.account); else clear();
    });
  }, function () {
    // Offline or blocked: keep what the hint showed.
    window.HFAccount.status = 'down';
    emit();
  });

  function wire() {
    all('details.acct').forEach(function (menu) {
      menu.addEventListener('click', function (e) { if (e.target.closest && e.target.closest('a')) menu.removeAttribute('open'); });
      document.addEventListener('keydown', function (e) { if (e.key === 'Escape' && menu.open) { menu.removeAttribute('open'); menu.querySelector('summary').focus(); } });
      document.addEventListener('click', function (e) { if (!menu.contains(e.target)) menu.removeAttribute('open'); });
      var btn = menu.querySelector('.asignout');
      if (btn) btn.addEventListener('click', function () {
        btn.disabled = true;
        btn.textContent = 'Signing out...';
        signout().then(function () {
          btn.disabled = false; btn.textContent = 'Sign out';
        }, function () {
          btn.disabled = false; btn.textContent = 'Could not sign out. Try again';
        });
      });
    });
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', wire); else wire();
})();
