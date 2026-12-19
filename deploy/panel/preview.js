// Added to the panel build at deploy time (deploy/panel/build.mjs), not part of web/.
// Shows the preview line, and a plain notice instead of a broken page when the server is down.
(function () {
  'use strict';
  var css =
    '.hf-preview{position:sticky;top:0;z-index:2147483000;display:flex;flex-wrap:wrap;gap:4px 12px;align-items:center;justify-content:center;padding:8px 16px;background:#16203a;color:#e8edf6;border-bottom:1px solid #2f3f63;font:14px/1.4 Inter,ui-sans-serif,system-ui,-apple-system,"Segoe UI",sans-serif;text-align:center}' +
    '.hf-preview b{color:#fff}.hf-preview a{color:#9bb4ff;text-underline-offset:3px}' +
    '.hf-down{position:fixed;inset:0;z-index:2147483001;display:grid;place-items:center;padding:24px;background:#080c14;color:#e8edf6;font:16px/1.5 Inter,ui-sans-serif,system-ui,-apple-system,"Segoe UI",sans-serif}' +
    '.hf-down section{max-width:34rem;padding:32px;border:1px solid #26344a;border-radius:14px;background:#101725}' +
    '.hf-down h1{margin:0 0 12px;font-size:24px;line-height:1.25}.hf-down p{margin:0 0 12px;color:#cfd8e6}' +
    '.hf-down .row{display:flex;flex-wrap:wrap;gap:12px;margin-top:20px}' +
    '.hf-down button,.hf-down a.btn{min-height:40px;padding:8px 16px;border-radius:10px;font:inherit;font-weight:600;text-decoration:none;cursor:pointer}' +
    '.hf-down button{border:0;color:#fff;background:linear-gradient(135deg,#5d89ff,#8666ff)}' +
    '.hf-down button.ghost{border:1px solid #394982;background:transparent;color:#e8edf6}' +
    '.hf-down a.btn{border:1px solid #394982;color:#e8edf6;background:transparent;display:inline-flex;align-items:center}' +
    '.hf-down :focus-visible,.hf-preview :focus-visible{outline:2px solid #9bb4ff;outline-offset:3px}';
  var style = document.createElement('style');
  style.textContent = css;
  document.head.appendChild(style);

  var bar = document.createElement('div');
  bar.className = 'hf-preview';
  bar.setAttribute('role', 'note');
  bar.innerHTML =
    '<span><b>Preview of the latest build.</b> Not fully connected to a server yet. Projects and agent tasks come later.</span>' +
    '<a href="https://hoi4factory.app">About HOI4 Factory</a>';
  document.body.insertBefore(bar, document.body.firstChild);

  function showDown() {
    if (document.querySelector('.hf-down')) return;
    var down = document.createElement('div');
    down.className = 'hf-down';
    down.innerHTML =
      '<section role="alert" aria-labelledby="hf-down-title">' +
      '<h1 id="hf-down-title">This preview is not connected to a server</h1>' +
      '<p>This is the latest build of the HOI4 Factory web interface. Sign-in and every page after it need the HOI4 Factory server, which is not connected to this preview yet.</p>' +
      '<p>Nothing here is broken on your side. The server comes later.</p>' +
      '<div class="row"><button type="button" id="hf-look">Look at the interface anyway</button>' +
      '<button type="button" id="hf-retry" class="ghost">Try again</button>' +
      '<a class="btn" href="https://hoi4factory.app">Go to hoi4factory.app</a></div>' +
      '</section>';
    document.body.appendChild(down);
    document.getElementById('hf-retry').addEventListener('click', function () { location.reload(); });
    var look = document.getElementById('hf-look');
    look.addEventListener('click', function () {
      down.remove();
      bar.querySelector('span').innerHTML = '<b>Preview of the latest build.</b> Not connected to a server: pages that need one show an error.';
    });
    look.focus();
  }

  var done = false;
  var timer = setTimeout(function () { if (!done) { done = true; showDown(); } }, 10000);
  fetch('/readyz', { cache: 'no-store', credentials: 'same-origin' })
    .then(function (r) { if (!done) { done = true; clearTimeout(timer); if (!r.ok) showDown(); } })
    .catch(function () { if (!done) { done = true; clearTimeout(timer); showDown(); } });
})();
