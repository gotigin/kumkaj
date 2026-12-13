#!/usr/bin/env bash
# Keep kumkaj.com's language packs in step with its English (locale.rs EN).
#
#   ./scripts/scaffold-ui-translations.sh --site kumkaj
#   ./scripts/scaffold-ui-translations.sh              # the same
#   (both run ./scripts/scaffold-site-translations.sh kumkaj)
#
# In the product repositories this script also scaffolds an app's packs
# (--app <app>). This repository has no apps.
# Bash only.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

case "${1:-}" in
  "") exec "$ROOT/scripts/scaffold-site-translations.sh" kumkaj ;;
  --site) exec "$ROOT/scripts/scaffold-site-translations.sh" "${2:?--site needs a site: kumkaj}" ;;
  --app)
    echo "this repository has no apps — the apps are in the product repositories" >&2
    exit 2
    ;;
  -h|--help)
    sed -n '2,10p' "$0"
    exit 0
    ;;
  *) echo "unknown arg: $1" >&2; exit 2 ;;
esac
