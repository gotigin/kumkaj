#!/usr/bin/env bash
# Hard rule: kumkaj.com shows the full language catalogue (docs/WEBSITES.md;
# .cursor/rules/languages-countries-floor.mdc).
#
#   ./scripts/check-language-parity.sh
#
# Checks sites/kumkaj:
#   - the catalogue (sites/_shared/i18n/languages.rs) holds every language of the
#     catalogue floor (scripts/language-floor.txt)
#   - the §06 WordChips, the language picker (lang-nav.js) and the translation
#     tables all cover that catalogue
#
# One product per repository since 2026-12-13. In the old shared workspace the
# catalogue was cut from the apps' LANGUAGES (apps/khaynjo/src/locale.rs) and this
# script compared the four apps with each other ("no app may miss a language
# another app has"). There are no apps in this repository: languages.rs is the
# catalogue here, and every repository holds the same floor list instead —
# languages may be added, none of the listed ones may be dropped.
#
# To take a catalogue change from the apps: copy the LANGUAGES table from a
# product repository into sites/_shared/i18n/languages.rs, then run
# ./scripts/sync-kumkaj-lang-chips.sh and ./scripts/scaffold-site-translations.sh kumkaj.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SITE=kumkaj
CATALOGUE="$ROOT/sites/_shared/i18n/languages.rs"

extract_codes() {
  local locale="$1"
  gawk '
    /pub const LANGUAGES/ { in_l = 1 }
    in_l && match($0, /code:[[:space:]]*"([^"]+)"/, m) { print m[1] }
    in_l && /^];/ { in_l = 0 }
  ' "$locale"
}

tsv_stems() {
  local dir="$1"
  find "$dir" -maxdepth 1 -name '*.tsv' -printf '%f\n' | sed 's/\.tsv$//' | sort
}

ref_codes="$(extract_codes "$CATALOGUE")"
ref_n="$(printf '%s\n' "$ref_codes" | grep -c . || true)"

if [[ "$ref_n" -lt 100 ]]; then
  echo "error: sites/_shared/i18n/languages.rs only has $ref_n codes — parse failed?" >&2
  exit 1
fi

# The catalogue floor: every language listed there must be in the catalogue.
FLOOR_FILE="$ROOT/scripts/language-floor.txt"
floor_codes="$(grep -vE '^[[:space:]]*(#|$)' "$FLOOR_FILE" | LC_ALL=C sort)"
floor_n="$(printf '%s\n' "$floor_codes" | grep -c . || true)"
if [[ "$floor_n" -lt 115 ]]; then
  echo "error: scripts/language-floor.txt lists $floor_n languages — the floor is 115+ (.cursor/rules/languages-countries-floor.mdc)" >&2
  exit 1
fi
missing="$(LC_ALL=C comm -23 <(printf '%s\n' "$floor_codes") <(printf '%s\n' "$ref_codes" | LC_ALL=C sort))"
if [[ -n "$missing" ]]; then
  echo "error: sites/_shared/i18n/languages.rs is below the catalogue floor — missing: $(printf '%s ' $missing)" >&2
  exit 1
fi

fail=0

# kumkaj.com §06 chips must list every catalogue language (native_name).
KUMKAJ_UI="$ROOT/sites/$SITE/src/ui.rs"
chips="$(grep -c 'WordChip{' "$KUMKAJ_UI" || true)"
if [[ "$chips" != "$ref_n" ]]; then
  echo "error: sites/kumkaj WordChip count is $chips, the catalogue has $ref_n — run ./scripts/sync-kumkaj-lang-chips.sh" >&2
  fail=1
fi

# The language picker offers the same catalogue in the same order, and the site
# carries the shared lang-nav.js / site-i18n.js.
nav_codes="$(gawk '/var LANGS = \[/ { s = $0; while (match(s, /"code": "([^"]+)"/, m)) { print m[1]; s = substr(s, RSTART + RLENGTH) } }' "$ROOT/sites/_shared/chrome/lang-nav.js")"
if [[ "$nav_codes" != "$ref_codes" ]]; then
  echo "error: sites/_shared/chrome/lang-nav.js LANGS differs from the catalogue (codes or order)" >&2
  fail=1
fi
for js in lang-nav.js site-i18n.js; do
  if ! cmp -s "$ROOT/sites/_shared/chrome/$js" "$ROOT/sites/$SITE/static/js/$js"; then
    echo "error: sites/$SITE/static/js/$js is not the shared copy — run ./scripts/sync-site-i18n.sh" >&2
    fail=1
  fi
done
if [[ ! -f "$ROOT/sites/$SITE/src/locale.rs" ]]; then
  echo "error: sites/$SITE/src/locale.rs missing (site language support)" >&2
  fail=1
fi

# One translation table per catalogue language, except English (the source) and
# the languages that read another table (pt-BR es-MX yue gom) — the same set
# scripts/scaffold-site-translations.sh writes.
want_tsv="$(printf '%s\n' "$ref_codes" | grep -vxE 'en|pt-BR|es-MX|yue|gom' | sort)"
tsv="$(tsv_stems "$ROOT/sites/$SITE/translations" 2>/dev/null || true)"
if [[ "$tsv" != "$want_tsv" ]]; then
  echo "error: sites/$SITE/translations does not hold one table per catalogue language — run ./scripts/scaffold-site-translations.sh $SITE" >&2
  only_want="$(comm -23 <(printf '%s\n' "$want_tsv") <(printf '%s\n' "$tsv") || true)"
  only_have="$(comm -13 <(printf '%s\n' "$want_tsv") <(printf '%s\n' "$tsv") || true)"
  [[ -n "$only_want" ]] && echo "  no table for: $(printf '%s ' $only_want)" >&2
  [[ -n "$only_have" ]] && echo "  table without a catalogue language: $(printf '%s ' $only_have)" >&2
  fail=1
fi

if [[ "$fail" -ne 0 ]]; then
  echo "language check FAILED — kumkaj.com must show the full catalogue" >&2
  exit 1
fi

echo "language check OK: the catalogue has $ref_n languages (floor: $floor_n), kumkaj chips=$chips, $(printf '%s\n' "$tsv" | grep -c .) translation tables; picker and tables are on the same catalogue"
