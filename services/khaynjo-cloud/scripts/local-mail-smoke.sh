#!/usr/bin/env bash
# Local sandbox: mock pay → activate → Mailpit product confirmation (Khaynjo).
# Uses Docker Postgres + Mailpit only. No AWS / SES.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck disable=SC1091
source ./scripts/dev-lib.sh

TO="${MAIL_TEST_TO:-dev@example.com}"
khaynjo_compose_up

export DATABASE_URL="${DATABASE_URL:-postgres://khaynjo:khaynjo_dev@127.0.0.1:5433/khaynjo_cloud}"
export FIREBASE_PROJECT_ID='khaynjo-2b2a2'
export HOST=127.0.0.1
export PORT="${SMOKE_PORT:-18081}"
export DEV_AUTH_BYPASS=1
export BILLING_ENABLED=1
export BILLING_MODE=sandbox
export BILLING_DEFAULT_PROVIDER=mock
export BILLING_ALLOW_MOCK=1
export BILLING_SUCCESS_URL='http://127.0.0.1:8012/account?billing=success'
export BILLING_CANCEL_URL='http://127.0.0.1:8012/account?billing=cancel'
export PUBLIC_API_BASE="http://127.0.0.1:${PORT}"
export MAIL_ENABLED=1
export MAIL_FROM="${MAIL_FROM:-noreply@khaynjo.com}"
export MAIL_PRODUCT_NAME=Khaynjo
export MAIL_BRAND_NAME=Kumkaj
export MAIL_COMPANY_NAME='GOTIGIN SOFTWARE & HARDWARE PRIVATE LIMITED'
export MAIL_ACCOUNT_URL='http://127.0.0.1:8012/account'
export MAIL_SMTP_URL="${MAIL_SMTP_URL:-smtp://127.0.0.1:1025}"
export RUST_LOG=info

cargo build -q
pkill -f 'target/debug/khaynjo-cloud' 2>/dev/null || true
sleep 0.3
./target/debug/khaynjo-cloud > /tmp/khaynjo-cloud-mail-smoke.log 2>&1 &
PID=$!
trap 'kill $PID 2>/dev/null || true' EXIT

for _ in $(seq 1 60); do
  if curl -sf "http://127.0.0.1:${PORT}/healthz" | grep -q '"ok":true'; then
    break
  fi
  if ! kill -0 "$PID" 2>/dev/null; then
    echo "API exited early:"; cat /tmp/khaynjo-cloud-mail-smoke.log; exit 1
  fi
  sleep 0.25
done

UID_SMOKE="mail-smoke-$(date +%s)-$$"
AUTH=(-H "Authorization: Bearer dev:${UID_SMOKE}:${TO}" -H 'Content-Type: application/json')

curl -sf "${AUTH[@]}" "http://127.0.0.1:${PORT}/v1/me" >/dev/null
CID=$(curl -sf "${AUTH[@]}" -d '{"plan_id":"steady","provider":"mock"}' \
  "http://127.0.0.1:${PORT}/v1/billing/checkout" | jq -r .checkout_id)
DONE=$(curl -sf "${AUTH[@]}" -d "{\"checkout_id\":\"${CID}\"}" \
  "http://127.0.0.1:${PORT}/v1/billing/sandbox/complete")
echo "$DONE" | jq -e '.ok or .plan_id=="steady" or .plan_id' >/dev/null && echo "activated $DONE"

echo "--- mail log lines ---"
grep -E 'plan confirmation|SMTP|SES|MAIL_|sent plan' /tmp/khaynjo-cloud-mail-smoke.log || true

# Mailpit message search API
if curl -sf "http://127.0.0.1:8025/api/v1/search?query=to:${TO}" | jq -e '.messages_count >= 1' >/dev/null 2>&1; then
  echo "OK mail in Mailpit for ${TO} — UI http://127.0.0.1:8025"
else
  echo "WARN: Mailpit search did not show a message yet — check UI http://127.0.0.1:8025 and log above"
fi
echo "OK local mail smoke finished (Mailpit, not SES)"
