// kirano.shop start-up screen. Inlined into index.html by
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
  var nativeFetch = window.fetch;

  // 0. The visitor's language. This screen shows before lang-nav.js runs, so
  // it reads the same choice (`#l=` in the link, else the one the picker
  // stored) and the pack the page is about to load anyway
  // (/i18n/<code>.tsv, keys from src/locale.rs). Words the packs do not
  // carry are left out for other languages rather than shown in English:
  // the status shows only the percentage, and a failure says the packs'
  // general "Something went wrong."
  var lang = 'en';
  try {
    var picked = /(?:^#|&)l=([^&]+)/.exec(location.hash || '');
    lang = picked ? decodeURIComponent(picked[1]) : localStorage.getItem('gotigin.site.lang') || 'en';
  } catch (e) {}
  lang = String(lang).trim();
  var english = !/^[A-Za-z]{2,3}(-[A-Za-z]{2,4})?$/.test(lang) || /^en$/i.test(lang);
  var words = {}; // key → text, once the pack is here
  function t(key, en) {
    return (!english && words[key]) || en;
  }
  // Same table rule as site_i18n::table_language; pack files are lower case
  // apart from zh-Hant.
  var TABLES = { 'pt-br': 'pt', 'es-mx': 'es', yue: 'zh-Hant', gom: 'kok', 'zh-hant': 'zh-Hant' };
  var table = TABLES[lang.toLowerCase()] || lang.toLowerCase();
  var rtl = /^(ar|ur|fa|he|dv|ps|sd|ks|yi|ckb|ug)$/.test(table.split('-')[0]);

  var state = 'loading'; // loading | progress | starting | failed
  var percent = 0;
  var problem = '';
  var slow = false;
  function render() {
    var text;
    if (state === 'failed') {
      text = t('acct_err_generic', problem);
    } else if (english) {
      text = state === 'progress' ? 'Loading ' + percent + '%' : state === 'starting' ? 'Starting…' : 'Loading…';
      if (slow) text += ' A slow connection can take a little longer.';
    } else {
      text = state === 'progress' ? percent + '%' : '';
    }
    if (status.textContent !== text) status.textContent = text;
  }
  function say(next, pct) {
    state = next;
    if (pct !== undefined) percent = pct;
    render();
  }

  // 1. Count the wasm bytes as they arrive.
  if (nativeFetch && window.ReadableStream && window.Response && total > 0) {
    window.fetch = function (input) {
      var url = typeof input === 'string' ? input : (input && input.url) || '';
      var pending = nativeFetch.apply(this, arguments);
      if (!/\.wasm(\?|$)/.test(url)) return pending;
      pending.catch(function () {
        fail('This page could not be loaded. Check the connection.');
      });
      return pending.then(function (res) {
        try {
          if (!res.ok) {
            fail('This page could not be loaded (' + res.status + ').');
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
                    say('starting');
                  }
                  return;
                }
                got += step.value.byteLength;
                if (!finished && !failed) {
                  var part = Math.min(1, got / total);
                  setProgress(part * DOWNLOAD_SHARE);
                  say('progress', Math.round(part * 100));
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
  var lines = (tag.getAttribute('data-lines') || '').split('|').filter(Boolean);
  var still = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  var lineAt = 0;
  var lineTimer = 0;
  var waiting = false; // for the visitor's words (below): keep the line empty
  if (lines.length > 1 && !still) {
    lineTimer = window.setInterval(function () {
      if (waiting) return;
      tag.classList.add('boot-tag--out');
      window.setTimeout(function () {
        lineAt = (lineAt + 1) % lines.length;
        tag.textContent = lines[lineAt];
        tag.classList.remove('boot-tag--out');
      }, 320);
    }, 2800);
  }

  // 3. Say so when it is slow, and say so when it failed.
  var slowTimer = window.setTimeout(function () {
    if (finished || failed) return;
    slow = true;
    render();
  }, 15000);
  function fail(text) {
    if (finished || failed) return;
    failed = true;
    window.clearInterval(lineTimer);
    window.clearTimeout(slowTimer);
    boot.classList.add('boot--failed');
    boot.setAttribute('aria-busy', 'false');
    slow = false;
    problem = text;
    say('failed');
    help.hidden = false;
  }
  var reload = document.getElementById('boot-reload');
  if (reload) reload.addEventListener('click', function () { location.reload(); });

  // The visitor's words, once the pack is here (see 0.). The second line
  // is the four chapters the page walks through, in their own names.
  function showWords() {
    boot.setAttribute('lang', lang);
    boot.setAttribute('dir', rtl ? 'rtl' : 'ltr');
    var chapters = ['chapter_counter_sell', 'chapter_khata', 'chapter_buy_stock', 'chapter_day_book']
      .map(function (key) { return words[key]; });
    var mine = [
      words.busy_counter_no_internet_still,
      chapters.every(Boolean) ? chapters.join(' · ') : '',
      words.free_forever_on_your_devices
    ].filter(Boolean);
    if (mine.length) lines = mine;
    tag.textContent = lines[lineAt % lines.length] || '';
    var links = help.getElementsByTagName('a');
    for (var i = 0; i < links.length; i++) {
      var key = (links[i].getAttribute('href') || '').replace(/^\//, '');
      links[i].textContent = t(key, links[i].textContent);
    }
    if (reload) reload.textContent = t('boot_reload', reload.textContent);
    render();
  }
  if (!english && nativeFetch) {
    // Neutral until the words arrive (a pack is a small file, and the page
    // loads it next anyway: the second request is served from the cache).
    tag.textContent = '';
    waiting = true;
    mark.setAttribute('aria-label', 'Kirano');
    render();
    nativeFetch('/i18n/' + encodeURIComponent(table) + '.tsv', { cache: 'default' })
      .then(function (res) { return res.ok ? res.text() : ''; })
      .then(function (text) {
        // An HTML fallback page is not a pack; stand-in rows stay English.
        if (/^\s*</.test(text)) text = '';
        text.split('\n').forEach(function (row) {
          var tab = row.indexOf('\t');
          if (tab < 1 || row.charAt(0) === '#') return;
          var value = row.slice(tab + 1).replace(/\r$/, '');
          if (value.indexOf('@@EN@@ ') === 0) return;
          words[row.slice(0, tab).trim()] = value.replace(/\\(n|t|\\)/g, function (_, c) {
            return c === 'n' ? '\n' : c === 't' ? '\t' : '\\';
          });
        });
      })
      .catch(function () {})
      .then(function () { waiting = false; })
      .then(function () {
        // No pack (offline, unknown code): the page stays English, so does this.
        if (!words.busy_counter_no_internet_still) {
          english = true;
          tag.textContent = lines[lineAt % lines.length] || '';
          render();
          return;
        }
        if (!finished) showWords();
      });
  }
  // Only a failure of the page's own start-up counts: the Makepad module
  // script is inline, so its errors carry this page's address. Errors from
  // other scripts (analytics, a blocked request) do not stop the canvas.
  window.addEventListener('error', function (event) {
    var from = (event && event.filename) || '';
    if (from && from.split('#')[0].split('?')[0] === location.href.split('#')[0].split('?')[0]) {
      fail('This page could not start.');
    }
  });
  try {
    var probe = document.createElement('canvas');
    if (!(probe.getContext('webgl2') || probe.getContext('webgl'))) {
      fail('This page needs WebGL, which this browser has switched off.');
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
