#!/usr/bin/env bash
# Local smoke — Docker Postgres (+ Mailpit). Do not point at AWS RDS.
# Never set DEV_AUTH_BYPASS=1 on AWS.
# Billing: mock sandbox path (no Paddle keys required).
# Full LAN stack: ./scripts/dev-up.sh
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck disable=SC1091
source ./scripts/dev-lib.sh
khaynjo_compose_up

export DATABASE_URL='postgres://khaynjo:khaynjo_dev@127.0.0.1:5433/khaynjo_cloud'
export FIREBASE_PROJECT_ID='khaynjo-2b2a2'
export HOST=127.0.0.1
# Avoid clashing with whatever else may already own :8080 on a busy host.
export PORT="${PORT:-18080}"
export DEV_AUTH_BYPASS=1
export BILLING_ENABLED=1
export BILLING_MODE=sandbox
export BILLING_DEFAULT_PROVIDER=mock
export BILLING_ALLOW_MOCK=1
export BILLING_SUCCESS_URL='http://127.0.0.1:8012/account?billing=success'
export BILLING_CANCEL_URL='http://127.0.0.1:8012/account?billing=cancel'
export PUBLIC_API_BASE="http://127.0.0.1:${PORT}"
export MAIL_ENABLED=0
export RUST_LOG=info

cargo build -q
pkill -f 'target/debug/khaynjo-cloud' 2>/dev/null || true
sleep 0.3
./target/debug/khaynjo-cloud > /tmp/khaynjo-cloud-smoke.log 2>&1 &
PID=$!
trap 'kill $PID 2>/dev/null || true' EXIT
ready=0
for _ in $(seq 1 40); do
  if ! kill -0 "$PID" 2>/dev/null; then
    echo "khaynjo-cloud exited early — log:"
    cat /tmp/khaynjo-cloud-smoke.log
    exit 1
  fi
  if curl -sf "http://127.0.0.1:${PORT}/healthz" | grep -q '"ok":true'; then
    ready=1
    break
  fi
  sleep 0.25
done
if [[ "$ready" != 1 ]]; then
  echo "healthz never became ready on :${PORT}"
  cat /tmp/khaynjo-cloud-smoke.log
  exit 1
fi

# The checks are scripts/shop-smoke.sh — sign-in, an account's shops, each
# shop's own entitlement and what it gates, mock checkout. (The block that
# stood here bought the removed steady / swift / priority plans.) It makes two
# new accounts and three new shops in this database on every run. Its "after
# the term" checks need PSQL (a psql command for this API's database, see
# that script's header) and print SKIP without it.
echo "=== khaynjo-cloud local smoke (incl. billing mock) ==="
BASE="http://127.0.0.1:${PORT}" ./scripts/shop-smoke.sh
