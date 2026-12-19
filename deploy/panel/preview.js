// Added to the panel build at deploy time (deploy/panel/build.mjs), not part of web/.
// Shows the preview line, and a plain notice instead of a broken page when no server answers.
// Its colours follow the app's own theme (the system, or the app's Theme control).
(function () {
  'use strict';
  var css =
    ':root{--hfp-bg:#eef2fb;--hfp-fg:#1b2333;--hfp-line:#c9d3e8;--hfp-link:#3557c9;--hfp-card:#ffffff;--hfp-canvas:#f5f6f8;--hfp-soft:#4a5468}' +
    '@media (prefers-color-scheme:dark){:root:not([data-theme=light]){--hfp-bg:#16203a;--hfp-fg:#e8edf6;--hfp-line:#2f3f63;--hfp-link:#9bb4ff;--hfp-card:#101725;--hfp-canvas:#080c14;--hfp-soft:#cfd8e6}}' +
    ':root[data-theme=dark]{--hfp-bg:#16203a;--hfp-fg:#e8edf6;--hfp-line:#2f3f63;--hfp-link:#9bb4ff;--hfp-card:#101725;--hfp-canvas:#080c14;--hfp-soft:#cfd8e6}' +
    '.hf-preview{position:sticky;top:0;z-index:2147483000;display:flex;flex-wrap:wrap;gap:2px 12px;align-items:center;justify-content:center;padding:8px 16px;background:var(--hfp-bg);color:var(--hfp-fg);border-bottom:1px solid var(--hfp-line);font:14px/1.45 Inter,ui-sans-serif,system-ui,-apple-system,"Segoe UI",sans-serif;text-align:center}' +
    '.hf-preview a{color:var(--hfp-link);text-underline-offset:3px}' +
    'html.hf-locked{overflow:hidden}' +
    '.hf-down{position:fixed;inset:0;z-index:2147483001;display:grid;place-items:center;padding:24px;overflow:auto;background:var(--hfp-canvas);color:var(--hfp-fg);font:16px/1.55 Inter,ui-sans-serif,system-ui,-apple-system,"Segoe UI",sans-serif}' +
    '.hf-down section{width:100%;max-width:34rem;padding:32px;border:1px solid var(--hfp-line);border-radius:14px;background:var(--hfp-card)}' +
    '.hf-down h1{margin:0 0 12px;font-size:24px;line-height:1.25}.hf-down p{margin:0 0 12px;color:var(--hfp-soft)}' +
    '.hf-down .row{display:flex;flex-wrap:wrap;gap:12px;margin-top:20px}' +
    '.hf-down button{min-height:40px;padding:8px 16px;border-radius:10px;font:inherit;font-weight:600;cursor:pointer}' +
    '.hf-down button.primary{border:0;color:#fff;background:linear-gradient(135deg,#5d89ff,#8666ff)}' +
    '.hf-down button.ghost{border:1px solid var(--hfp-line);background:transparent;color:var(--hfp-fg)}' +
    '.hf-down .more{margin:18px 0 0;font-size:14px}.hf-down .more a{color:var(--hfp-link);text-underline-offset:3px}' +
    '.hf-down :focus-visible,.hf-preview :focus-visible{outline:2px solid #5d89ff;outline-offset:3px}';
  var style = document.createElement('style');
  style.textContent = css;
  document.head.appendChild(style);

  var bar = document.createElement('div');
  bar.className = 'hf-preview';
  bar.setAttribute('role', 'note');
  bar.innerHTML =
    '<span><b>Preview of the latest build.</b> Projects and agent tasks come later.</span>' +
    '<a href="https://hoi4factory.app">About HOI4 Factory</a>';
  document.body.insertBefore(bar, document.body.firstChild);

  function showDown() {
    if (document.querySelector('.hf-down')) return;
    bar.querySelector('span').innerHTML =
      '<b>Preview with no server connected.</b> Pages that need the server say they cannot reach HOI4 Factory.';
    var down = document.createElement('div');
    down.className = 'hf-down';
    down.innerHTML =
      '<section role="dialog" aria-modal="true" aria-labelledby="hf-down-title" aria-describedby="hf-down-text">' +
      '<h1 id="hf-down-title">This preview has no server yet</h1>' +
      '<p id="hf-down-text">This is the latest build of the HOI4 Factory web interface. You can look around it. Signing in, projects and agent tasks need the HOI4 Factory server, which is not connected to this preview yet.</p>' +
      '<div class="row"><button type="button" class="primary" id="hf-look">Look around the interface</button>' +
      '<button type="button" class="ghost" id="hf-retry">Check again</button></div>' +
      '<p class="more"><a href="https://hoi4factory.app">What HOI4 Factory is, and the tools you can use today</a></p>' +
      '</section>';
    document.body.appendChild(down);
    document.documentElement.classList.add('hf-locked');
    document.getElementById('hf-retry').addEventListener('click', function () { location.reload(); });
    document.getElementById('hf-look').addEventListener('click', function () {
      down.remove();
      document.documentElement.classList.remove('hf-locked');
    });
  }

  var done = false;
  var timer = setTimeout(function () { if (!done) { done = true; showDown(); } }, 10000);
  fetch('/readyz', { cache: 'no-store', credentials: 'same-origin' })
    .then(function (r) { if (!done) { done = true; clearTimeout(timer); if (!r.ok) showDown(); } })
    .catch(function () { if (!done) { done = true; clearTimeout(timer); showDown(); } });
})();
