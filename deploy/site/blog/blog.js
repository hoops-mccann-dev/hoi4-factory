// The blog: contents that follow, copy buttons, pictures that open, loops that play while they are seen, drawings to click through.
(function () {
  var all = function (sel, root) { return Array.prototype.slice.call((root || document).querySelectorAll(sel)); };
  var reduced = matchMedia('(prefers-reduced-motion: reduce)').matches;

  var toc = document.querySelector('.toc details');
  if (toc && innerWidth <= 1000) toc.open = false;
  var links = all('.toc a');
  var heads = links.map(function (a) { return document.getElementById(a.getAttribute('href').slice(1)); });
  function follow() {
    var now = 0;
    heads.forEach(function (h, i) { if (h && h.getBoundingClientRect().top < 140) now = i; });
    links.forEach(function (a, i) { a.classList.toggle('on', i === now); });
  }
  if (links.length) { addEventListener('scroll', follow, { passive: true }); follow(); }

  all('.copy').forEach(function (b) {
    b.addEventListener('click', function () {
      navigator.clipboard.writeText(b.closest('.code').querySelector('code').textContent).then(function () {
        b.textContent = 'Copied';
        setTimeout(function () { b.textContent = 'Copy'; }, 1600);
      });
    });
  });

  var big;
  all('a[data-zoom]').forEach(function (a) {
    a.addEventListener('click', function (e) {
      if (e.metaKey || e.ctrlKey || !window.HTMLDialogElement) return;
      e.preventDefault();
      if (!big) {
        big = document.createElement('dialog');
        big.className = 'big';
        big.innerHTML = '<button type="button">Close</button><div class="bwrap"><img alt=""></div>';
        document.body.appendChild(big);
        big.addEventListener('click', function (ev) {
          if (ev.target.tagName === 'IMG') big.classList.toggle('full'); else big.close();
        });
      }
      var inner = a.querySelector('img');
      var img = big.querySelector('img');
      // on a phone a wide picture opens large and is moved with the finger, because fitted it would be no bigger than before
      big.classList.toggle('full', innerWidth <= 700 && inner.naturalWidth > inner.naturalHeight);
      img.src = inner.currentSrc || inner.src;
      img.alt = inner.alt;
      big.showModal();
    });
  });

  var loops = all('video.loop');
  // a recording and its still are fetched only when it comes near the screen
  var still = function (v) { v.poster = v.getAttribute('data-poster'); };
  if (!window.IntersectionObserver) loops.forEach(still);
  else {
    var near = new IntersectionObserver(function (es) {
      es.forEach(function (e) { if (e.isIntersecting) { still(e.target); near.unobserve(e.target); } });
    }, { rootMargin: '600px 0px' });
    loops.forEach(function (v) { near.observe(v); });
  }
  if (loops.length && !reduced && window.IntersectionObserver) {
    var seen = new IntersectionObserver(function (es) {
      es.forEach(function (e) { if (e.isIntersecting) { var p = e.target.play(); if (p) p.catch(function () {}); } else e.target.pause(); });
    }, { threshold: 0.35 });
    loops.forEach(function (v) { seen.observe(v); });
  }

  all('.walk').forEach(function (w) {
    var read = function (n) { return w.getAttribute(n).split('|').map(function (s) { return s.split(' ').map(Number); }); };
    var wide = read('data-spots');
    var phone = read('data-spots-phone');
    var narrow = matchMedia('(max-width: 700px)');
    var lamp = w.querySelector('.lamp');
    var steps = all('.wsteps li', w);
    var play = w.querySelector('.wplay');
    var at = 0;
    var timer = 0;
    function show(i, still) {
      at = (i + steps.length) % steps.length;
      var p = (narrow.matches ? phone : wide)[at];
      lamp.style.left = p[0] + '%';
      lamp.style.top = p[1] + '%';
      lamp.style.width = p[2] + '%';
      lamp.style.height = p[3] + '%';
      steps.forEach(function (s, k) { s.classList.toggle('on', k === at); });
      if (still || !narrow.matches) return;
      // on a phone the drawing is taller than the screen: bring the lit part between the header and the text below
      var stage = w.querySelector('.stage').getBoundingClientRect();
      var top = stage.top + stage.height * p[1] / 100;
      var end = top + stage.height * p[3] / 100;
      var low = innerHeight - w.querySelector('.walkbar').offsetHeight - 16;
      if (top < 84 || end > low) scrollBy({ top: top - (84 + Math.max(0, low - 84 - (end - top)) / 2), behavior: reduced ? 'auto' : 'smooth' });
    }
    function stop() { clearInterval(timer); timer = 0; play.setAttribute('aria-label', 'Play all steps'); }
    w.querySelector('.wprev').addEventListener('click', function () { stop(); show(at - 1); });
    w.querySelector('.wnext').addEventListener('click', function () { stop(); show(at + 1); });
    play.addEventListener('click', function () {
      if (timer) { stop(); return; }
      show(at === steps.length - 1 ? 0 : at + 1);
      play.setAttribute('aria-label', 'Stop');
      timer = setInterval(function () { if (at === steps.length - 1) stop(); else show(at + 1); }, 3800);
    });
    // a click on a part of the drawing goes to its step
    w.querySelector('.stage').addEventListener('click', function (e) {
      var r = e.currentTarget.getBoundingClientRect();
      var x = (e.clientX - r.left) / r.width * 100;
      var y = (e.clientY - r.top) / r.height * 100;
      var hit = -1;
      (narrow.matches ? phone : wide).forEach(function (p, i) { if (x >= p[0] && x <= p[0] + p[2] && y >= p[1] && y <= p[1] + p[3]) hit = i; });
      if (hit >= 0) { stop(); show(hit); }
    });
    if (narrow.addEventListener) narrow.addEventListener('change', function () { show(at, true); });
    show(0, true);
  });
})();
