#!/usr/bin/env bash
# Fail if any catalogue language pack of kumkaj.com is missing an EN key.
# Aliases (pt-BR, es-MX, yue, gom) fold to their parent table — no TSV of their own.
#
#   ./scripts/check-ui-translations.sh                  # kumkaj.com (sites/kumkaj/translations)
#   ./scripts/check-ui-translations.sh --site kumkaj    # the same
#
# (In the product repositories this script also checks an app: --app <app>.)
#
# Sites: every pack has every locale.rs EN key (no "@@EN@@ " stand-in, none
# empty, {placeholders} kept) — the same rules as `cargo test -p <site>-site`.
#
# Bash + gawk only.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SITE="all"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --app) echo "this repository has no apps — the apps are in the product repositories" >&2; exit 2 ;;
    --site) SITE="${2:-}"; shift 2 ;;
    -h|--help)
      sed -n '2,13p' "$0"
      exit 0
      ;;
    *) echo "unknown arg: $1" >&2; exit 2 ;;
  esac
done

# A website: sites/<site>/src/locale.rs `pub const EN` rows against
# sites/<site>/translations/<table>.tsv for every table language of the
# shared catalogue (sites/_shared/i18n/languages.rs).
check_site() {
  local site="$1"
  local locale="$ROOT/sites/$site/src/locale.rs"
  local tr="$ROOT/sites/$site/translations"
  [[ -f "$locale" ]] || { echo "$site: missing sites/$site/src/locale.rs" ; return 1; }

  gawk -v site="$site" -v tr="$tr" -v langs="$ROOT/sites/_shared/i18n/languages.rs" '
    function table_code(c) {
      if (c == "pt-BR") return "pt"
      if (c == "es-MX") return "es"
      if (c == "yue") return "zh-Hant"
      if (c == "gom") return "kok"
      return c
    }
    function holders(s,   out, rest) {
      out = ""; rest = s
      while (match(rest, /\{[a-z_]+\}/)) {
        out = out substr(rest, RSTART, RLENGTH) " "
        rest = substr(rest, RSTART + RLENGTH)
      }
      return out
    }
    function sorted(s,   a, n, i, out) {
      n = split(s, a, " "); asort(a); out = ""
      for (i = 1; i <= n; i++) if (a[i] != "") out = out a[i] " "
      return out
    }
    BEGIN {
      while ((getline line < ARGV[1]) > 0) {
        if (line ~ /^pub const EN: &\[\(&str, &str\)\] = &\[/) { in_en = 1; continue }
        if (in_en && line ~ /^\];/) in_en = 0
        if (in_en && match(line, /^[[:space:]]*\("([a-z0-9_]+)", "((\\.|[^"\\])*)"\),[[:space:]]*$/, m)) {
          keys[++nkeys] = m[1]; key_set[m[1]] = 1; want[m[1]] = sorted(holders(m[2]))
        }
      }
      close(ARGV[1])
      if (nkeys < 5) { print site ": read only " nkeys " EN rows from locale.rs"; exit 1 }
      while ((getline line < langs) > 0) {
        if (match(line, /code:[[:space:]]*"([^"]+)"/, m) && m[1] != "en") {
          t = table_code(m[1])
          if (!(t in seen)) { seen[t] = 1; tables[++ntables] = t }
        }
      }
      close(langs)
      for (ti = 1; ti <= ntables; ti++) {
        code = tables[ti]; path = tr "/" code ".tsv"
        delete table
        if ((getline line < path) < 0) { gaps[++ng] = site ": missing translations/" code ".tsv"; continue }
        do {
          if (line ~ /^[[:space:]]*$/ || line ~ /^#/) continue
          i = index(line, "\t"); if (i == 0) continue
          table[substr(line, 1, i - 1)] = substr(line, i + 1)
        } while ((getline line < path) > 0)
        close(path)
        for (ki = 1; ki <= nkeys; ki++) {
          k = keys[ki]
          if (!(k in table)) { gaps[++ng] = site "/" code " has no row for " k; continue }
          v = table[k]
          if (index(v, "@@EN@@ ") == 1) stand[code]++
          else if (v ~ /^[[:space:]]*$/) gaps[++ng] = site "/" code " " k " is empty"
          else if (sorted(holders(v)) != want[k]) gaps[++ng] = site "/" code " " k " changes the {placeholders}"
        }
        for (k in table) if (!(k in key_set)) gaps[++ng] = site "/" code ": stale key " k
        if (stand[code] > 0) gaps[++ng] = site "/" code ": " stand[code] " rows still hold the English stand-in"
      }
      for (i = 1; i <= ng; i++) print gaps[i]
      exit (ng > 0 ? 1 : 0)
    }
  ' "$locale"
}

# Thai, Lao, Khmer and Burmese packs carry U+200B between words: Makepad
# breaks their rows there (vendor patch line_break_uax14). A run of more
# than 24 letters of the script with no mark is copy written without them.
check_word_marks() {
  local dir="$1" label="$2" code
  for code in th lo km my; do
    [[ -f "$dir/$code.tsv" ]] || continue
    LC_ALL=C.UTF-8 gawk -F'\t' -v who="$label/$code" -v code="$code" -v pack="$dir/$code.tsv" '
      BEGIN {
        if (code == "th") run = "[฀-๿]+"
        else if (code == "lo") run = "[຀-໿]+"
        else if (code == "km") run = "[ក-៿᧠-᧿]+"
        else run = "[က-႟ꧠ-꧿ꩠ-ꩿ]+"
      }
      /^#/ || NF < 2 { next }
      {
        s = $2
        while (match(s, run)) {
          if (RLENGTH > 24) {
            print who " " $1 ": " RLENGTH " letters without a word mark (node scripts/mark-words.mjs " code " " pack ")"
            bad = 1
            break
          }
          s = substr(s, RSTART + RLENGTH)
        }
      }
      END { exit bad }
    ' "$dir/$code.tsv" || return 1
  done
}

if [[ -n "$SITE" ]]; then
  sites=()
  if [[ "$SITE" == "all" ]]; then
    sites=(kumkaj)
  else
    sites=("$SITE")
  fi
  site_gaps="$(mktemp)"
  trap 'rm -f "$site_gaps"' EXIT
  ok=1
  for site in "${sites[@]}"; do
    check_site "$site" >>"$site_gaps" || ok=0
    check_word_marks "$ROOT/sites/$site/translations" "$site" >>"$site_gaps" || ok=0
  done
  n="$(wc -l <"$site_gaps" | tr -d ' ')"
  if [[ "$ok" -ne 0 && "$n" -eq 0 ]]; then
    echo "Site translations complete for: ${sites[*]}"
    exit 0
  fi
  echo "$n site translation gaps:" >&2
  head -n 80 "$site_gaps" | sed 's/^/  /' >&2
  [[ "$n" -gt 80 ]] && echo "  … $((n - 80)) more" >&2
  echo "Translate them for real (docs/DEV.md § Languages); ./scripts/scaffold-site-translations.sh <site> adds new keys." >&2
  exit 1
fi

