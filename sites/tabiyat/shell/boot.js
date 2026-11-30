// tabiyat.shop start-up screen. Inlined into index.html by
// scripts/patch-web-shell.sh; runs before the Makepad module script.
//
// The ring shows real progress: the wasm download is counted as it streams
// (the decoded size is written into data-wasm-bytes at build time). After
// the download the page still has to compile and fetch its fonts and
// pictures, so the status changes to "Starting". The screen fades out when
// Makepad removes its own `.canvas_loader` element, which it does once the
// canvas has painted.
(function () {
  var boot = document.getElementById('boot');
  if (!boot) return;
  var arc = document.getElementById('boot-arc');
  var mark = document.getElementById('boot-mark');
  var status = document.getElementById('boot-status');
  var help = document.getElementById('boot-help');
  var tag = document.getElementById('boot-tag');
  var total = Number(boot.getAttribute('data-wasm-bytes')) || 0;
  var RING = 377;
  var DOWNLOAD_SHARE = 0.9; // the rest of the ring fills when the canvas paints
  var got = 0;
  var finished = false;
  var failed = false;

  function setProgress(p) {
    if (p < 0) p = 0;
    if (p > 1) p = 1;
    arc.style.strokeDashoffset = String(RING * (1 - p));
    mark.setAttribute('aria-valuenow', String(Math.round(p * 100)));
  }
  // 0. Words in the visitor's language. The screen shows before lang-nav.js
  // and the wasm run, so it reads the same choice they do (`#l=` in the URL,
  // else the stored pick, else the browser's language) and loads the same
  // /i18n pack — the browser then has it ready for the page. English until
  // the pack is in, or if it fails.
  var words = {};
  function T(key, english) {
    return words[key] || english;
  }
  // What the status line says: a function, so it can be said again in the
  // visitor's language once the pack is in.
  var saying = function () { return T("boot_loading", "Loading…"); };
  var slow = false;
  function say(text) {
    saying = text;
    var now = typeof text === 'function' ? text() : text;
    var shown = slow ? now + ' ' + T("boot_slow", "A slow connection can take a little longer.") : now;
    if (status.textContent !== shown) status.textContent = shown;
  }
  var lines = (tag.getAttribute('data-lines') || '').split('|').filter(Boolean);
  var lineKeys = (tag.getAttribute('data-keys') || '').split('|');
  var lineAt = 0;
  function line(i) {
    return T(lineKeys[i] || '', lines[i]);
  }
  function paintWords() {
    tag.textContent = line(lineAt);
    mark.setAttribute('aria-label', 'Tabiyat · ' + T("boot_loading", "Loading…"));
    var keyed = boot.querySelectorAll('[data-i18n]');
    for (var i = 0; i < keyed.length; i++) {
      var el = keyed[i];
      if (!el.hasAttribute('data-i18n-en')) el.setAttribute('data-i18n-en', el.textContent);
      el.textContent = T(el.getAttribute('data-i18n'), el.getAttribute('data-i18n-en'));
    }
    say(saying);
  }
  function wantedLang() {
    var m = /(?:^|[#&])l=([A-Za-z]{2,3}(?:-[A-Za-z]{2,4})?)(?:&|$)/.exec(location.hash || '');
    if (m) return m[1];
    try {
      var stored = localStorage.getItem('gotigin.site.lang');
      if (stored && /^[A-Za-z]{2,3}(-[A-Za-z]{2,4})?$/.test(stored)) return stored;
    } catch (e) {}
    // The browser's first language, as lang-nav.js reads it (zh-TW → zh-Hant,
    // hi-IN → hi). A language with no pack just keeps this screen in English.
    try {
      var asked = String((navigator.languages && navigator.languages[0]) || navigator.language || '')
        .replace(/_/g, '-').toLowerCase().split('-');
      if (asked[0] === 'zh' && /^(hant|tw|hk|mo)$/.test(asked[asked.length - 1] || '')) return 'zh-Hant';
      if (asked[0] === 'pt' && asked[1] === 'br') return 'pt-BR';
      if (asked[0] === 'es' && asked[1] === 'mx') return 'es-MX';
      if (/^[a-z]{2,3}$/.test(asked[0])) return asked[0];
    } catch (e) {}
    return '';
  }
  // Packs other languages read (sites/_shared/i18n/site_i18n.rs table_language).
  var TABLE = { 'pt-BR': 'pt', 'es-MX': 'es', yue: 'zh-Hant', gom: 'kok' };
  var RTL = /^(ar|ur|fa|he|dv|ps|sd|ks|yi|ckb|ug)(-|$)/;
  var lang = wantedLang();
  if (lang && lang !== 'en' && window.fetch) {
    boot.setAttribute('lang', lang);
    if (RTL.test(lang)) boot.setAttribute('dir', 'rtl');
    try {
      window.fetch('/i18n/' + encodeURIComponent(TABLE[lang] || lang) + '.tsv')
        .then(function (res) { return res.ok ? res.text() : ''; })
        .then(function (text) {
          if (/^\s*</.test(text)) return; // an HTML fallback page, not a pack
          text.split('\n').forEach(function (row) {
            var tab = row.indexOf('\t');
            if (tab < 1 || row.charAt(0) === '#') return;
            var value = row.slice(tab + 1).replace(/\r$/, '');
            if (value.indexOf('@@EN@@ ') === 0) return; // untranslated stand-in
            words[row.slice(0, tab)] = value.replace(/\\(n|t|\\)/g, function (_, c) {
              return c === 'n' ? '\n' : c === 't' ? '\t' : '\\';
            });
          });
          if (!finished) paintWords();
        })
        .catch(function () {});
    } catch (e) {}
  }

  // 1. Count the wasm bytes as they arrive.
  var nativeFetch = window.fetch;
  if (nativeFetch && window.ReadableStream && window.Response && total > 0) {
    window.fetch = function (input) {
      var url = typeof input === 'string' ? input : (input && input.url) || '';
      var pending = nativeFetch.apply(this, arguments);
      if (!/\.wasm(\?|$)/.test(url)) return pending;
      pending.catch(function () {
        fail(function () { return T("boot_load_failed", "This page could not be loaded. Check the connection."); });
      });
      return pending.then(function (res) {
        try {
          if (!res.ok) {
            var code = res.status;
            fail(function () { return T("boot_load_failed", "This page could not be loaded. Check the connection.") + ' (' + code + ')'; });
            return res;
          }
          if (!res.body) return res;
          var reader = res.body.getReader();
          var counted = new ReadableStream({
            pull: function (controller) {
              return reader.read().then(function (step) {
                if (step.done) {
                  controller.close();
                  window.fetch = nativeFetch;
                  if (!finished && !failed) {
                    setProgress(DOWNLOAD_SHARE);
                    say(function () { return T("boot_starting", "Starting…"); });
                  }
                  return;
                }
                got += step.value.byteLength;
                if (!finished && !failed) {
                  var part = Math.min(1, got / total);
                  setProgress(part * DOWNLOAD_SHARE);
                  var pct = Math.round(part * 100);
                  say(function () { return T("boot_loading", "Loading…") + ' ' + pct + '%'; });
                }
                controller.enqueue(step.value);
              });
            },
            cancel: function (reason) {
              return reader.cancel(reason);
            }
          });
          return new Response(counted, { status: res.status, statusText: res.statusText, headers: res.headers });
        } catch (e) {
          return res;
        }
      });
    };
  }

  // 2. A second line that changes, so a long wait is not a still picture.
  var still = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  var lineTimer = 0;
  if (lines.length > 1 && !still) {
    lineTimer = window.setInterval(function () {
      tag.classList.add('boot-tag--out');
      window.setTimeout(function () {
        lineAt = (lineAt + 1) % lines.length;
        tag.textContent = line(lineAt);
        tag.classList.remove('boot-tag--out');
      }, 320);
    }, 2800);
  }

  // 3. Say so when it is slow, and say so when it failed.
  var slowTimer = window.setTimeout(function () {
    if (finished || failed) return;
    slow = true;
    say(saying);
  }, 15000);
  function fail(text) {
    if (finished || failed) return;
    failed = true;
    window.clearInterval(lineTimer);
    window.clearTimeout(slowTimer);
    boot.classList.add('boot--failed');
    boot.setAttribute('aria-busy', 'false');
    slow = false;
    say(text);
    help.hidden = false;
  }
  var reload = document.getElementById('boot-reload');
  if (reload) reload.addEventListener('click', function () { location.reload(); });
  // Only a failure of the page's own start-up counts: the Makepad module
  // script is inline, so its errors carry this page's address. Errors from
  // other scripts (analytics, a blocked request) do not stop the canvas.
  window.addEventListener('error', function (event) {
    var from = (event && event.filename) || '';
    if (from && from.split('#')[0].split('?')[0] === location.href.split('#')[0].split('?')[0]) {
      fail(function () { return T("boot_start_failed", "This page could not start."); });
    }
  });
  try {
    var probe = document.createElement('canvas');
    if (!(probe.getContext('webgl2') || probe.getContext('webgl'))) {
      fail(function () { return T("boot_no_webgl", "This page needs WebGL, which this browser has switched off."); });
    }
  } catch (e) {}

  // 4. Leave when the canvas has painted.
  function finish() {
    if (finished) return;
    finished = true;
    window.clearInterval(lineTimer);
    window.clearTimeout(slowTimer);
    window.fetch = nativeFetch;
    if (failed) {
      boot.classList.remove('boot--failed');
      help.hidden = true;
    }
    setProgress(1);
    boot.setAttribute('aria-busy', 'false');
    boot.classList.add('boot--done');
    window.setTimeout(function () {
      if (boot.parentNode) boot.parentNode.removeChild(boot);
    }, 400);
  }
  function loaderGone() {
    return document.getElementsByClassName('canvas_loader').length === 0;
  }
  if (window.MutationObserver) {
    var watch = new MutationObserver(function () {
      if (loaderGone()) {
        watch.disconnect();
        finish();
      }
    });
    watch.observe(document.body, { childList: true });
  } else {
    var poll = window.setInterval(function () {
      if (loaderGone()) {
        window.clearInterval(poll);
        finish();
      }
    }, 100);
  }
})();
