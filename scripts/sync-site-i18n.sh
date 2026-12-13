#!/usr/bin/env bash
# Sync the shared website language pieces into kumkaj.com.
#
#   ./scripts/sync-site-i18n.sh
#
# - sites/kumkaj/static/js/{lang-nav,site-i18n}.js ← sites/_shared/chrome/
# - sites/kumkaj/static/fonts/*.ttf ← sites/_shared/chrome/fonts/ (the Ol Chiki, Meetei
#   Mayek and Thaana faces lang-nav.js offers last in the font stack)
# Run after changing either script. Bash only.
#
# sites/_shared/i18n/languages.rs is NOT written here. The old shared workspace cut
# it from apps/khaynjo/src/locale.rs; this repository has no apps, so that file is
# the catalogue itself (scripts/check-language-parity.sh checks it).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SITES=(kumkaj)

for site in "${SITES[@]}"; do
  js="$ROOT/sites/$site/static/js"
  mkdir -p "$js"
  cp -f "$ROOT/sites/_shared/chrome/lang-nav.js" "$js/lang-nav.js"
  cp -f "$ROOT/sites/_shared/chrome/site-i18n.js" "$js/site-i18n.js"
  mkdir -p "$ROOT/sites/$site/static/fonts"
  cp -f "$ROOT/sites/_shared/chrome/fonts/"*.ttf "$ROOT/sites/$site/static/fonts/"
done
echo "lang-nav.js + site-i18n.js + fonts → ${SITES[*]}"
