// Download button, platform detection, a client-side refresh of the HOI4 Agentic Setup release and a nav highlight.
(function () {
  var API = 'https://api.github.com/repos/klimPaskov/HOI4-Mod-Setup/releases/latest';
  var btn = document.getElementById('dl-primary');
  var label = document.getElementById('dl-label');
  var alt = document.getElementById('dl-alt');
  var ua = navigator.userAgent || '';
  var plat = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || '';
  var touch = (navigator.maxTouchPoints || 0) > 1;
  var small = Math.min(screen.width || 9999, screen.height || 9999) < 820;
  var mobile = /android|iphone|ipad|ipod|mobile/i.test(ua) || (touch && small) || (touch && /mac/i.test(plat) && /macintosh/i.test(ua) && small);
  var os = '';
  if (mobile) os = 'mobile';
  else if (/win/i.test(plat) || /windows/i.test(ua)) os = 'Windows';
  else if (/mac/i.test(plat) || /macintosh|mac os x/i.test(ua)) os = 'macOS';
  else if (/linux|cros|x11/i.test(plat + ua)) os = 'Linux';

  function setAlt(text, href, linkText) {
    if (!alt) return;
    alt.textContent = '';
    if (!text && !linkText) return;
    if (text) alt.appendChild(document.createTextNode(text + ' '));
    if (href) {
      var a = document.createElement('a');
      a.href = href;
      a.textContent = linkText;
      alt.appendChild(a);
    }
  }

  function pick() {
    if (!btn) return;
    var d = btn.dataset;
    if (os === 'mobile') {
      btn.href = '#setup';
      label.textContent = 'Get the desktop app';
      setAlt('HOI4 Agentic Setup runs on Windows, macOS and Linux computers.', '', '');
      return;
    }
    if (os === 'Windows' && d.win) {
      btn.href = d.win;
      label.textContent = 'Download for Windows';
    } else if (os === 'Linux' && d.linux) {
      btn.href = d.linux;
      label.textContent = 'Download for Linux (AppImage)';
      if (d.linuxDeb) setAlt('Debian or Ubuntu?', d.linuxDeb, 'Get the .deb package.');
    } else if (os === 'macOS' && (d.macArm || d.macX64)) {
      // Apple silicon is the default, because browsers cannot reliably tell the chip. Intel is the secondary link.
      btn.href = d.macArm || d.macX64;
      label.textContent = 'Download for Mac (Apple silicon)';
      if (d.macArm && d.macX64) setAlt('Intel Mac?', d.macX64, 'Get the Intel build (without HOI4 Agent Tools and 3D).');
    }
  }
  function syncStep() {
    var s = document.getElementById('gs-dl');
    if (s && btn && os !== 'mobile') s.href = btn.href;
  }
  pick();
  syncStep();
  var fr = document.getElementById('firstrun');
  if (fr && (os === 'Windows' || os === 'macOS' || os === 'Linux')) {
    Array.prototype.forEach.call(fr.querySelectorAll('a[data-os]'), function (a) {
      if (a.getAttribute('data-os') === os) { fr.textContent = ''; a.textContent = 'First run on ' + os; fr.appendChild(a); }
    });
  }

  function kind(n) {
    if (/\.sig$|\.app\.tar\.gz$|^latest\.json$/i.test(n)) return '';
    if (/windows|\.exe$|\.msi$/i.test(n)) return 'win';
    if (/\.dmg$/i.test(n)) return /arm64|aarch64|apple/i.test(n) ? 'mac-arm' : (/x64|x86_64|intel|amd64/i.test(n) ? 'mac-x64' : '');
    if (/appimage$/i.test(n)) return 'linux';
    if (/\.deb$/i.test(n)) return 'linux-deb';
    return '';
  }
  function mb(n) { return n >= 1048576 ? (n / 1048576).toFixed(1) + ' MB' : Math.max(1, Math.round(n / 1024)) + ' KB'; }

  if (window.fetch && (btn || document.querySelector('.platforms'))) {
    fetch(API, { headers: { Accept: 'application/vnd.github+json' } }).then(function (r) {
      return r.ok ? r.json() : null;
    }).then(function (rel) {
      if (!rel || !rel.assets || !rel.tag_name) return;
      var found = {};
      rel.assets.forEach(function (a) {
        var k = kind(a.name);
        if (k && !found[k] && /^https:\/\/github\.com\//.test(a.browser_download_url)) found[k] = a;
      });
      if (btn) {
        var map = { win: 'win', 'mac-arm': 'macArm', 'mac-x64': 'macX64', linux: 'linux', 'linux-deb': 'linuxDeb' };
        Object.keys(map).forEach(function (k) { if (found[k]) btn.dataset[map[k]] = found[k].browser_download_url; });
      }
      Array.prototype.forEach.call(document.querySelectorAll('.platforms a[data-p]'), function (el) {
        var a = found[el.getAttribute('data-p')];
        if (!a) return;
        el.href = a.browser_download_url;
        var s = el.querySelector('small');
        if (s) s.textContent = el.getAttribute('data-note') + ', ' + mb(a.size);
      });
      Array.prototype.forEach.call(document.querySelectorAll('.js-ver'), function (el) { el.textContent = rel.tag_name; });
      var date = String(rel.published_at || '').slice(0, 10);
      if (date) Array.prototype.forEach.call(document.querySelectorAll('.js-date'), function (el) { el.textContent = 'Released ' + date; });
      pick();
      syncStep();
    }).catch(function () {});
  }

  // Big video card: play in place with the no-cookie YouTube player. Without script it is a plain link.
  var vs = document.querySelector('a.vstage[data-yt]');
  if (vs) {
    vs.addEventListener('click', function (e) {
      e.preventDefault();
      var f = document.createElement('iframe');
      f.src = 'https://www.youtube-nocookie.com/embed/' + vs.getAttribute('data-yt') + '?autoplay=1';
      f.title = vs.getAttribute('aria-label').replace(/^Play /, '');
      f.allow = 'autoplay; accelerometer; encrypted-media; gyroscope; picture-in-picture; fullscreen';
      f.referrerPolicy = 'strict-origin-when-cross-origin';
      f.allowFullscreen = true;
      var box = document.createElement('div');
      box.className = 'vstage';
      box.appendChild(f);
      vs.replaceWith(box);
      f.focus();
    });
  }

  // Pictures that open large in a dialog.
  var dlg = document.getElementById('lightbox');
  if (dlg && typeof dlg.showModal === 'function') {
    var big = dlg.querySelector('img');
    var cap = dlg.querySelector('.lbcap');
    var closeBtn = dlg.querySelector('.lbclose');
    var opener = null;
    Array.prototype.forEach.call(document.querySelectorAll('button.shot'), function (b) {
      b.addEventListener('click', function () {
        var src = b.querySelector('img');
        opener = b;
        big.src = src.currentSrc || src.src;
        big.alt = src.alt;
        cap.textContent = b.querySelector('.cap').textContent;
        dlg.showModal();
        closeBtn.focus();
      });
    });
    closeBtn.addEventListener('click', function () { dlg.close(); });
    // The dialog fills its whole box, so a click that lands on the dialog itself is a click on the backdrop.
    dlg.addEventListener('click', function (e) { if (e.target === dlg) dlg.close(); });
    // The close button is the only control, so Tab stays on it.
    dlg.addEventListener('keydown', function (e) { if (e.key === 'Tab') { e.preventDefault(); closeBtn.focus(); } });
    dlg.addEventListener('close', function () { if (opener) opener.focus(); });
  }

  // Phone menu: close on a link click, on Escape and on a click outside.
  var menu = document.querySelector('details.menu');
  if (menu) {
    menu.addEventListener('click', function (e) { if (e.target.closest && e.target.closest('a')) menu.removeAttribute('open'); });
    document.addEventListener('keydown', function (e) { if (e.key === 'Escape') menu.removeAttribute('open'); });
    document.addEventListener('click', function (e) { if (!menu.contains(e.target)) menu.removeAttribute('open'); });
  }

  // Highlight the nav link of the section in view on the home page.
  var links = document.querySelectorAll('nav.main a[href^="/#"]');
  if (links.length && 'IntersectionObserver' in window && document.getElementById('get-started')) {
    var targets = { 'get-started': 'get-started', tools: 'tools', community: 'community' };
    var io = new IntersectionObserver(function (entries) {
      entries.forEach(function (e) {
        if (!e.isIntersecting) return;
        var want = '/#' + targets[e.target.id];
        Array.prototype.forEach.call(links, function (l) {
          if (l.getAttribute('href') === want) l.setAttribute('aria-current', 'true'); else l.removeAttribute('aria-current');
        });
      });
    }, { rootMargin: '-40% 0px -55% 0px' });
    Object.keys(targets).forEach(function (id) { var el = document.getElementById(id); if (el) io.observe(el); });
  }
})();
