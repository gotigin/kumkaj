#!/usr/bin/env bash
# Owner rule (2026-12-10): dev = complete local, deploy = complete production — for every site and
# app. Static checks that kumkaj.com keeps the two apart (this repo holds the brand site only).
# No network, no servers, nothing started.
#
#   scripts/check-dev-prod-split.sh
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
STACK="$ROOT/scripts/dev-stack.sh"
fail=0
bad() { echo "FAIL $*"; fail=1; }

# 1. The rule every site page uses (local page → local services; real domain → production only).
node "$ROOT/sites/_shared/client/dev-mode.test.mjs" >/dev/null || bad "sites/_shared/client/dev-mode.test.mjs"

stack_port() { # <site> <VAR>: the port scripts/dev-stack.sh gives that site
  sed -n "s/^ *$1) .*[ ;]$2=\([0-9]*\).*/\1/p" "$STACK" | head -1
}

# 2. Each site: one switch (client/site-env.js), its ports match the dev stack, firebase-init uses
#    it, Analytics never on a local page, no endpoint hard-coded anywhere else, bundles rebuilt.
for site in kumkaj; do
  env="$ROOT/sites/$site/client/site-env.js"
  init="$ROOT/sites/$site/client/firebase-init.js"
  if [[ ! -f "$env" ]]; then bad "$site: client/site-env.js missing"; continue; fi
  auth="$(sed -nE 's/.*authEmulatorOrigin\((SITE, *)?([0-9]+)\).*/\2/p' "$env")"
  [[ -n "$auth" && "$auth" == "$(stack_port "$site" AUTH_PORT)" ]] \
    || bad "$site: Auth Emulator port in site-env.js (${auth:-none}) ≠ dev-stack.sh ($(stack_port "$site" AUTH_PORT))"
  api="$(sed -nE 's/.*cloudApiBase\((SITE, *)?"[^"]*", *([0-9]+)\).*/\2/p' "$env")"
  [[ "$api" == "$(stack_port "$site" API_PORT)" ]] \
    || bad "$site: cloud API port in site-env.js (${api:-none}) ≠ dev-stack.sh ($(stack_port "$site" API_PORT))"

  grep -q 'from "./site-env.js"' "$init" || bad "$site: firebase-init.js does not import ./site-env.js"
  grep -q 'connectAuthEmulator(auth, AUTH_EMULATOR' "$init" || bad "$site: firebase-init.js does not connect the Auth Emulator"
  if grep -q 'getAnalytics(' "$init"; then
    grep -q 'if (!LOCAL_DEV)' "$init" || bad "$site: Analytics in firebase-init.js is not limited to the real domain (!LOCAL_DEV)"
  fi
  for f in "$ROOT/sites/$site/client/"*.js; do
    [[ "$f" == "$env" ]] && continue
    grep -q 'initializeApp(\|getAnalytics(' "$f" && [[ "$f" != "$init" ]] \
      && bad "$site: $(basename "$f") starts Firebase/Analytics itself (only firebase-init.js may)"
    hits="$(grep -nE 'https?://api\.|identitytoolkit|securetoken|:9099|(127\.0\.0\.1|localhost):[0-9]{4}' "$f" | grep -vE '^[0-9]+: *//' || true)"
    [[ -z "$hits" ]] || bad "$site: endpoint outside site-env.js in $(basename "$f"): $hits"
  done

  # preview-web.sh serves static/js as it is (deploy rebuilds): it must be built from these sources.
  grep -q "$auth" "$ROOT/sites/$site/static/js/firebase-init.js" \
    || bad "$site: static/js/firebase-init.js is not built from client/ (no :$auth) — run npm run build in sites/$site"
  if [[ -n "$api" ]]; then
    grep -q "$api" "$ROOT/sites/$site/static/js/account.js" \
      || bad "$site: static/js/account.js is not built from client/ (no :$api) — run npm run build in sites/$site"
  fi
  # Every local server whose pages load firebase-init.js must start the stack (else a dead
  # emulator sign-in popup). run-web.sh of kumkaj/moklanjo/kirano/tabiyat serves the bare wasm
  # package (no firebase-init.js); khaynjo's patches it in.
  for s in preview-web.sh run-web.sh; do
    f="$ROOT/sites/$site/scripts/$s"
    [[ -f "$f" ]] || continue
    loads_auth=0
    if [[ "$s" == preview-web.sh ]]; then
      loads_auth=1
    elif grep -q 'patch-web-shell.sh' "$f" \
      && grep -q 'firebase-init' "$ROOT/sites/$site/scripts/patch-web-shell.sh" 2>/dev/null; then
      loads_auth=1
    fi
    if [[ "$loads_auth" == 1 ]]; then
      grep -q 'dev-stack.sh" '"$site"' up' "$f" || bad "$site: $s serves pages with Firebase Auth but does not start the local stack"
    fi
  done
done

# 3. (Cloud APIs: checked in each product's own repository — the brand site has none.)

# 4. Dev scripts: stop only what they started (no kill by name or port), no unpinned downloads.
hits="$(grep -nE '^[^#]*(pkill -f|killall|fuser -k|firebase-tools@latest)' \
  "$ROOT/scripts/"*.sh "$ROOT/sites/"*/scripts/*.sh 2>/dev/null || true)"
[[ -z "$hits" ]] || bad "dev scripts kill by name/port or download tools: $hits"

# 5. (Apps: checked in each product's own repository — the brand site has none.)

# 6. authDomain in each firebase-init.js must be listed in SITE.productionHosts (site-env.js).
for site in kumkaj; do
  init="$ROOT/sites/$site/client/firebase-init.js"
  env="$ROOT/sites/$site/client/site-env.js"
  [[ -f "$init" && -f "$env" ]] || continue
  domain="$(sed -nE 's/.*authDomain:[[:space:]]*"([^"]+)".*/\1/p' "$init" | head -1)"
  [[ -n "$domain" ]] || { bad "$site: firebase-init.js has no authDomain"; continue; }
  grep -qE "productionHosts:[[:space:]]*\[[^]]*\"$domain\"" "$env" \
    || grep -q "\"$domain\"" "$env" \
    || bad "$site: authDomain $domain is not in SITE.productionHosts (client/site-env.js)"
done

# 7. (Cloud smoke scripts: checked in each product's own repository.)

# 8. Previews that start the stack must stop only what they recorded (stop-recorded).
for site in kumkaj; do
  f="$ROOT/sites/$site/scripts/preview-web.sh"
  grep -q 'dev-stack.sh" '"$site"' up' "$f" || continue
  grep -q 'stop-recorded' "$f" || bad "$site: preview-web.sh starts the stack but does not use stop-recorded"
done

# 9. Static HTML with absolute production site URLs must load local-links.js (rewrites on local pages).
for site in kumkaj; do
  while IFS= read -r -d '' f; do
    if grep -qE 'https://(kumkaj\.com|moklanjo\.com|khaynjo\.com|kirano\.shop|tabiyat\.shop|wadhu\.com|gotigin\.com|ghalbol\.com)' "$f" \
      && ! grep -q 'local-links\.js' "$f"; then
      bad "$site: $(echo "$f" | sed "s#$ROOT/sites/$site/##") has production hrefs without local-links.js"
    fi
  done < <(find "$ROOT/sites/$site/static" -name '*.html' -print0 2>/dev/null)
done

if [[ "$fail" -ne 0 ]]; then
  echo "check-dev-prod-split: FAILED"
  exit 1
fi
echo "check-dev-prod-split: ok (1 site, dev scripts)"
