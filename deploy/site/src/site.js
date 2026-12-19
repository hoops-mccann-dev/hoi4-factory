// Download button, platform detection and a client-side refresh of the HOI4 Agentic Setup release.
(function () {
  var API = 'https://api.github.com/repos/klimPaskov/HOI4-Mod-Setup/releases/latest';
  var btn = document.getElementById('dl-primary');
  var label = document.getElementById('dl-label');
  var alt = document.getElementById('dl-alt');
  var ua = navigator.userAgent || '';
  var plat = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || '';
  var os = '';
  if (/android|iphone|ipad|ipod/i.test(ua)) os = '';
  else if (/win/i.test(plat) || /windows/i.test(ua)) os = 'Windows';
  else if (/mac/i.test(plat) || /macintosh|mac os x/i.test(ua)) os = 'macOS';
  else if (/linux|cros|x11/i.test(plat + ua)) os = 'Linux';
  var arch = ''; // 'x86' or 'arm' when the browser tells us, otherwise unknown

  function pick() {
    if (!btn) return;
    var d = btn.dataset;
    var url = '';
    if (os === 'Windows') url = d.win;
    else if (os === 'Linux') url = d.linux;
    else if (os === 'macOS') url = arch === 'x86' ? (d.macX64 || d.macArm) : (d.macArm || d.macX64);
    if (url) {
      btn.href = url;
      label.textContent = 'Download for ' + os;
    }
    if (os === 'macOS' && alt && d.macArm && d.macX64) {
      var intel = arch === 'x86';
      alt.textContent = '';
      alt.appendChild(document.createTextNode(intel ? 'Apple silicon Mac? ' : 'Intel Mac? '));
      var a = document.createElement('a');
      a.href = intel ? d.macArm : d.macX64;
      a.textContent = intel ? 'Get the Apple silicon build.' : 'Get the Intel build.';
      alt.appendChild(a);
      alt.hidden = false;
    }
  }
  pick();
  if (os === 'macOS' && navigator.userAgentData && navigator.userAgentData.getHighEntropyValues) {
    navigator.userAgentData.getHighEntropyValues(['architecture']).then(function (v) {
      arch = v.architecture === 'x86' ? 'x86' : (v.architecture === 'arm' ? 'arm' : '');
      pick();
    }).catch(function () {});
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

  if (!window.fetch) return;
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
      var map = { win: 'win', 'mac-arm': 'macArm', 'mac-x64': 'macX64', linux: 'linux' };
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
  }).catch(function () {});
})();
