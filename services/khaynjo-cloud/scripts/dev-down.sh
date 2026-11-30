#!/usr/bin/env bash
# Stop Khaynjo local/LAN cloud stack started by dev-up.sh (leaves Docker volumes).
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck disable=SC1091
source ./scripts/dev-lib.sh
khaynjo_stop_pids
# Keep Postgres + Mailpit data; stop containers so ports free.
(cd "$KHAYNJO_CLOUD_ROOT" && docker compose stop) || true
echo "Khaynjo local stack stopped (compose containers stopped; volumes kept)."
echo "To remove containers: docker compose down"
