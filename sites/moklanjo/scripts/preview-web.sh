#!/usr/bin/env bash
# Build the same release wasm tree deploy uses, stage it under public/, and
# serve on http://127.0.0.1:8011 — catch layout/cache/content bugs
# before Firebase (no hosting cost).
#
#   ./sites/moklanjo/scripts/preview-web.sh
#   ./sites/moklanjo/scripts/preview-web.sh --no-build
#
# Faster iteration (debug wasm): ./sites/moklanjo/scripts/run-web.sh
# Native window: ./sites/moklanjo/scripts/run-desktop.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
SITE="$ROOT/sites/moklanjo"
OUT="$SITE/public"
WASM_PKG="$ROOT/target/makepad-wasm-app/release/moklanjo-site"
PORT="${PORT:-8011}"
DO_BUILD=1

for arg in "$@"; do
  case "$arg" in
    --no-build) DO_BUILD=0 ;;
    -h|--help)
      sed -n '2,14p' "$0"
      exit 0
      ;;
    *)
      echo "Unknown arg: $arg" >&2
      exit 1
      ;;
  esac
done

# A port already in use (another preview or run-web of this site, or any other program) is
# refused, never taken — checked before any build.
if (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null; then
  echo "error: port $PORT is already in use (another preview of this site?) — stop that first" >&2
  exit 1
fi

present_privacy() {
  local PRIVACY_MD="$ROOT/apps/moklanjo/docs/PRIVACY.md"
  local PRIVACY_TMPL="$SITE/privacy-template.html"
  if [[ ! -f "$PRIVACY_MD" ]]; then
    echo "error: missing $PRIVACY_MD" >&2
    exit 1
  fi
  if ! command -v pandoc >/dev/null 2>&1; then
    echo "error: pandoc required to present privacy at /privacy" >&2
    exit 1
  fi
  mkdir -p "$OUT/privacy"
  pandoc "$PRIVACY_MD" \
    -f markdown \
    -t html5 \
    --template="$PRIVACY_TMPL" \
    --metadata title="Privacy — Moklanjo" \
    -V lang=en \
    -V preview_v="$PREVIEW_V" \
    -o "$OUT/privacy/index.html"
  cp "$PRIVACY_MD" "$OUT/privacy.md"
  echo "Presented /privacy from $PRIVACY_MD"
}
present_cancellation() {
  local CANCELLATION_MD="$ROOT/apps/moklanjo/docs/CANCELLATION.md"
  local CANCELLATION_TMPL="$SITE/cancellation-template.html"
  if [[ ! -f "$CANCELLATION_MD" ]]; then
    echo "error: missing $CANCELLATION_MD" >&2
    exit 1
  fi
  if [[ ! -f "$CANCELLATION_TMPL" ]]; then
    echo "error: missing $CANCELLATION_TMPL" >&2
    exit 1
  fi
  mkdir -p "$OUT/cancellation"
  pandoc "$CANCELLATION_MD" \
    -f markdown \
    -t html5 \
    --template="$CANCELLATION_TMPL" \
    --metadata title="Cancellation — Moklanjo" \
    -V lang=en \
    -V preview_v="$PREVIEW_V" \
    -o "$OUT/cancellation/index.html"
  cp "$CANCELLATION_MD" "$OUT/cancellation.md"
  echo "Presented /cancellation from $CANCELLATION_MD"
}



if [[ "$DO_BUILD" -eq 1 ]]; then
  echo "1/3 Build Makepad wasm (moklanjo-site, release, --no-threads)"
  (
    cd "$ROOT"
    # -Z trim-paths: panic locations and file!() say /rustc/<hash>/library/…,
    # /cargo/registry/<id>/<crate>-<version>/… or a workspace-relative path,
    # never $HOME/.rustup or $HOME/.cargo (cargo-makepad sets RUSTFLAGS itself;
    # arguments after `build` reach cargo as they are).
    cargo run -q --manifest-path vendor/makepad-full/tools/cargo_makepad/Cargo.toml -- \
      wasm --no-threads --strip build -p moklanjo-site --release \
      -Z trim-paths --config 'profile.release.trim-paths="object"'
  )
  if [[ ! -f "$WASM_PKG/index.html" || ! -f "$WASM_PKG/moklanjo-site.wasm" ]]; then
    echo "error: wasm package incomplete at $WASM_PKG" >&2
    exit 1
  fi

  echo "2/3 Stage $OUT (= wasm + static shell)"
  rm -rf "$OUT"
  mkdir -p "$OUT"
  # cargo-makepad writes a .br twin beside every file; Firebase Hosting
  # compresses on its own and never serves those.
  rsync -a --delete --exclude='*.br' "$WASM_PKG/" "$OUT/"
  rsync -a "$SITE/static/" "$OUT/"
  # Language packs (site i18n): the wasm and site-i18n.js fetch /i18n/<code>.tsv.
  mkdir -p "$OUT/i18n"
  cp "$SITE"/translations/*.tsv "$OUT/i18n/"
  "$SITE/scripts/patch-web-shell.sh" "$OUT/index.html"
  # Fonts: only the characters this site draws (the repo keeps them whole).
  "$SITE/scripts/subset-fonts.sh" "$OUT"
  PREVIEW="$SITE/static/media/link-preview.jpg"
  if [[ ! -f "$PREVIEW" ]]; then
    echo "error: missing sites/moklanjo/static/media/link-preview.jpg — run sites/moklanjo/scripts/make-link-preview.sh" >&2
    exit 1
  fi
  PREVIEW_V="$(sha256sum "$PREVIEW" | cut -c1-10)"
  PREVIEW_URL="https://moklanjo.com/media/link-preview.jpg?v=$PREVIEW_V"
  present_privacy
  present_cancellation

  # Cache-bust og/twitter image on secondary shells (same sha10 as home).
  for secondary in privacy terms cancellation account shop; do
    f="$OUT/$secondary/index.html"
    [[ -f "$f" ]] || continue
    sed -i -E "s#(https://moklanjo\.com/media/link-preview\.jpg)(\?v=[0-9a-f]+)?\"#\1?v=${PREVIEW_V}\"#g" "$f"
  done


  BUILD_ID="preview-$(date -u +%Y%m%d%H%M%S)"
  INDEX="$OUT/index.html"
  TMP="$OUT/index.html.tmp"
  # Title, description and link-preview tags live in shell/head.html (one copy
  # for deploy and preview). Crawlers and chat apps read this HTML only — they
  # never run the wasm.
  # PREVIEW_URL already set above (sha10 of link-preview.jpg).
  HEAD_INJECT="$(sed -e "s|__BUILD_ID__|$BUILD_ID|g" -e "s|__PREVIEW_URL__|$PREVIEW_URL|g" "$SITE/shell/head.html")"
  BODY_INJECT='        <link rel="stylesheet" href="./css/auth-nav.css?v='"$BUILD_ID"'">
        <script src="./js/lang-nav.js?v='"$BUILD_ID"'" defer></script>
        <script src="./js/auth-nav.js?v='"$BUILD_ID"'" defer></script>
        <!-- Start-up screen words in the language the visitor chose (shell/boot.js). -->
        <script src="./js/site-i18n.js?v='"$BUILD_ID"'" defer></script>
        <noscript><p>Moklanjo — courier operating system. Cloud plans (ex-tax/yr): Free forever ₹0 · Steady ₹6,000 · Swift ₹14,000 · Priority ₹28,000 · Custom quote — <a href="/shop">/shop</a>. <a href="/privacy">Privacy</a> · <a href="/terms">Terms</a> · <a href="/cancellation">Cancellation</a></p></noscript>
    </body>'
  # As deploy-firebase.sh does: the home loads Firebase Auth when the bundle is
  # staged, so the signed-in chip (#auth= / #authmenu) can be checked here.
  if [[ -f "$OUT/js/firebase-init.js" ]]; then
    BODY_INJECT='        <script src="./js/firebase-init.js?v='"$BUILD_ID"'" defer></script>
'"$BODY_INJECT"
  fi
  awk -v head="$HEAD_INJECT" -v body="$BODY_INJECT" -v bid="$BUILD_ID" '
    BEGIN { done_title=0; done_body=0 }
    /<title>moklanjo-site<\/title>/ && !done_title {
      print head
      done_title=1
      next
    }
    {
      gsub(/\.\/makepad_platform\/web_gl\.js/, "./makepad_platform/web_gl.js?v=" bid)
      gsub(/\.\/moklanjo-site\.wasm/, "./moklanjo-site.wasm?v=" bid)
    }
    /<\/body>/ && !done_body {
      print body
      done_body=1
      next
    }
    { print }
    END {
      if (!done_title) exit 2
      if (!done_body) exit 3
    }
  ' "$INDEX" > "$TMP"
  mv "$TMP" "$INDEX"
  printf '%s\n' "$BUILD_ID" > "$OUT/build-id.txt"
  # /shop and /account load the site's own scripts and styles (lang-nav.js,
  # site-i18n.js, shop.css …) from their <head>: give them the build too, so
  # new HTML never runs beside an older cached script or style sheet.
  for secondary in account shop; do
    f="$OUT/$secondary/index.html"
    [[ -f "$f" ]] || continue
    sed -i -E "s#((src|href)=\"/(js|css)/[A-Za-z0-9._-]+\.(js|css))\"#\1?v=$BUILD_ID\"#g" "$f"
  done
  echo "Staged build-id=$BUILD_ID"
else
  if [[ ! -f "$OUT/index.html" ]]; then
    echo "error: $OUT missing — run without --no-build first" >&2
    exit 1
  fi
  # Keep JS bundles in step with client/ even when skipping a wasm rebuild.
  rsync -a "$SITE/static/js/" "$OUT/js/"
fi

echo "3/3 Serve $OUT at http://127.0.0.1:${PORT}/ (Ctrl+C to stop)"
echo "    Open that URL in a private window if an old tab still looks cached."
# (the server below takes the directory itself)
# Dev = complete local: this site's Firebase Auth Emulator (and product API/DB/Mailpit)
# via scripts/dev-stack.sh runs while this server does; pages served here sign in only there
# and load no Analytics. When this script stops (Ctrl+C, or a TERM to it), it stops only what
# its own start started — an emulator that was already running keeps running.
# DEV_STACK=0 serves the files alone (then nothing can sign in).
if [[ "${DEV_STACK:-1}" != "0" ]]; then
  mkdir -p "$SITE/.dev"
  STACK_RECORD="$SITE/.dev/started-by-$$"
  : > "$STACK_RECORD"
  trap '"$ROOT/scripts/dev-stack.sh" moklanjo stop-recorded "$STACK_RECORD"; rm -f "$STACK_RECORD"' EXIT
  trap 'exit 130' INT TERM
  DEV_STACK_RECORD="$STACK_RECORD" "$ROOT/scripts/dev-stack.sh" moklanjo up
fi
# The server runs as a child, so a TERM to this script (not only Ctrl+C) stops it and the stack.
cargo run -q --manifest-path "$ROOT/Cargo.toml" -p serve-dir -- "$OUT" --bind 127.0.0.1 --port "$PORT" &
SERVER=$!
trap 'kill -TERM "$SERVER" 2>/dev/null || true; exit 130' INT TERM
wait "$SERVER"
