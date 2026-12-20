/* HOI4 Factory: the signed-in state of the shared header, on every page of the site and the docs.
 *
 * Loaded right after <header class="site"> without defer, so it runs before the first paint.
 * A hint in localStorage (address, display name, picture version: no secret) shows the account at once
 * for a returning visitor, then GET /api/v1/auth/me with the session cookie confirms or clears it.
 * Other scripts call window.HFAccount.set(account) after sign-in or sign-up and
 * window.HFAccount.clear() after sign-out, and listen for the "hf-account" event.
 */
(function () {
  'use strict';
  var API = 'https://api.hoi4factory.app/api/v1';
  var KEY = 'hf-account';
  var current = null;

  function all(sel) { return Array.prototype.slice.call(document.querySelectorAll(sel)); }

  function nameOf(a) { return (a.display_name || '').trim() || a.email || 'Your account'; }
  function initialOf(a) { return (nameOf(a).replace(/[^\p{L}\p{N}]/gu, '').charAt(0) || '?').toUpperCase(); }
  // The avatar is the profile picture, or one initial in one neutral style when there is none.
  // The picture is served only to its owner: the session cookie goes along because the page and
  // the API share the site. A picture that fails to load falls back to the initial.
  function paint(el, a) {
    el.textContent = '';
    el.removeAttribute('style');
    var initial = function () { el.textContent = initialOf(a); el.classList.remove('haspic'); };
    if (a && a.picture_version) {
      var img = document.createElement('img');
      img.alt = '';
      img.decoding = 'async';
      img.onerror = function () { if (img.parentNode === el) initial(); };
      img.src = API + '/account/picture?v=' + encodeURIComponent(a.picture_version);
      el.appendChild(img);
      el.classList.add('haspic');
    } else initial();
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
      all('.acct .av, [data-acct-av]').forEach(function (el) { paint(el, a); });
      all('.acct .aname, [data-acct-name]').forEach(function (el) { el.textContent = nameOf(a); });
      all('.acct .aemail, [data-acct-email]').forEach(function (el) { el.textContent = a.email || ''; el.hidden = !a.display_name; });
    }
    all('.signin, .m-signin').forEach(function (el) { el.hidden = !!a; });
    all('[data-acct-out]').forEach(function (el) { el.hidden = !!a; });
    all('[data-acct-in]').forEach(function (el) { el.hidden = !a; });
    all('.m-acct').forEach(function (el) { el.hidden = !a; });
  }

  function save(a) {
    try {
      if (a) localStorage.setItem(KEY, JSON.stringify({ id: a.id || '', email: a.email || '', display_name: a.display_name || '', picture_version: a.picture_version || null }));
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
    paint: paint,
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
