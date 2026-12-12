#!/usr/bin/env bash
# Local smoke — a throwaway Postgres only: never your dev database, never AWS RDS.
# Never set DEV_AUTH_BYPASS=1 on AWS.
# Billing: mock sandbox path (no Paddle keys required).
set -euo pipefail
cd "$(dirname "$0")/.."
# A throwaway Postgres (scripts/throwaway-services.sh), never your dev database: the API's
# migrations and the smoke's rows go into an empty database that vanishes when this script ends.
WS="$(cd ../.. && pwd)"
SMOKE_DB="moklanjo-smoke-$$"
trap '"$WS/scripts/throwaway-services.sh" stop "$SMOKE_DB"' EXIT
DATABASE_URL="$("$WS/scripts/throwaway-services.sh" postgres "$SMOKE_DB" moklanjo moklanjo_cloud)"
export DATABASE_URL
export FIREBASE_PROJECT_ID='moklanjo-com'
export HOST=127.0.0.1
# Avoid clashing with whatever else may already own :8080 on a busy host.
export PORT="${PORT:-18081}"
export DEV_AUTH_BYPASS=1
export BILLING_ENABLED=1
export BILLING_MODE=sandbox
export BILLING_DEFAULT_PROVIDER=mock
export BILLING_ALLOW_MOCK=1
export BILLING_SUCCESS_URL='http://127.0.0.1:8011/account?billing=success'
export BILLING_CANCEL_URL='http://127.0.0.1:8011/account?billing=cancel'
export PUBLIC_API_BASE="http://127.0.0.1:${PORT}"
export RUST_LOG=info

cargo build -q
if (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null; then echo "port $PORT is in use (a running dev stack? scripts/dev-stack.sh moklanjo down) — or set PORT=<free port>" >&2; exit 1; fi
sleep 0.3
./target/debug/moklanjo-cloud > /tmp/moklanjo-cloud-smoke.log 2>&1 &
PID=$!
trap 'kill $PID 2>/dev/null || true; "$WS/scripts/throwaway-services.sh" stop "$SMOKE_DB"' EXIT
ready=0
for _ in $(seq 1 40); do
  if ! kill -0 "$PID" 2>/dev/null; then
    echo "moklanjo-cloud exited early — log:"
    cat /tmp/moklanjo-cloud-smoke.log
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
  cat /tmp/moklanjo-cloud-smoke.log
  exit 1
fi

fail=0
req() {
  local name="$1" want="$2"
  shift 2
  local tmp code body
  tmp=$(mktemp)
  code=$(curl -sS "$@" -o "$tmp" -w '%{http_code}' || true)
  body=$(cat "$tmp")
  rm -f "$tmp"
  if [[ "$code" != "$want" ]]; then
    echo "FAIL $name status=$code want=$want body=$body"
    fail=1
  else
    echo "OK   $name ($code)"
  fi
}

# Fresh uid each run so a prior Steady activation does not break the Free check.
SMOKE_UID="smoke-user-$(date +%s)-$$"
AUTH=(-H "Authorization: Bearer dev:${SMOKE_UID}:smoke@example.com" -H 'Content-Type: application/json')

echo "=== moklanjo-cloud local smoke (incl. billing mock) ==="
req healthz 200 "http://127.0.0.1:${PORT}/healthz"
req me_no_auth 401 "http://127.0.0.1:${PORT}/v1/me"
req plans_no_auth 401 "http://127.0.0.1:${PORT}/v1/plans"
req me_bad_token 401 -H 'Authorization: Bearer not-a-jwt' "http://127.0.0.1:${PORT}/v1/me"

ME=$(curl -sf "${AUTH[@]}" "http://127.0.0.1:${PORT}/v1/me")
echo "$ME" | jq -e '.product_code=="moklanjo" and (.username|length>0) and (.account_id|length>0)' >/dev/null || { echo "FAIL me_ensure: $ME" >&2; exit 1; }
echo "OK   me_ensure $(jq -r .username <<<"$ME") $(jq -r '.account_id[:8]' <<<"$ME")..."

ME2=$(curl -sf "${AUTH[@]}" "http://127.0.0.1:${PORT}/v1/me")
AID1=$(echo "$ME" | jq -r .account_id)
AID2=$(echo "$ME2" | jq -r .account_id)
[[ "$AID1" == "$AID2" ]]
echo "OK   me_idempotent ${AID1:0:8}..."

PLANS=$(curl -sf "${AUTH[@]}" "http://127.0.0.1:${PORT}/v1/plans")
echo "$PLANS" | jq -e '([.[].plan_id]==["free","steady","swift","priority","custom"]) and any(.[]; .plan_id=="steady" and .checkout_ready)' >/dev/null || { echo "FAIL plans: $PLANS" >&2; exit 1; }
echo "OK   plans $(jq -c '[.[].plan_id]' <<<"$PLANS")"

SUB=$(curl -sf "${AUTH[@]}" "http://127.0.0.1:${PORT}/v1/me/subscription")
echo "$SUB" | jq -e '.plan_id=="free" and .status=="active"' >/dev/null || { echo "FAIL subscription: $SUB" >&2; exit 1; }
echo "OK   subscription $(jq -r '.plan_id + " " + .title' <<<"$SUB")"

CFG=$(curl -sf "${AUTH[@]}" "http://127.0.0.1:${PORT}/v1/billing/config")
echo "$CFG" | jq -e '.enabled==true and .mode=="sandbox" and (.providers|index("mock")!=null)' >/dev/null || { echo "FAIL billing_config: $CFG" >&2; exit 1; }
echo "OK   billing_config $(jq -r .default_provider <<<"$CFG") $(jq -c .providers <<<"$CFG")"

CO=$(curl -sf "${AUTH[@]}" -d '{"plan_id":"steady","provider":"mock"}' "http://127.0.0.1:${PORT}/v1/billing/checkout")
echo "$CO" | jq -e '.provider=="mock" and .plan_id=="steady" and (.checkout_id|length>0)' >/dev/null || { echo "FAIL checkout_mock: $CO" >&2; exit 1; }
jq -r .checkout_id <<<"$CO" > /tmp/moklanjo-checkout-id
echo "OK   checkout_mock $(jq -r '.checkout_id[:8]' <<<"$CO")..."
CID=$(cat /tmp/moklanjo-checkout-id)

DONE=$(curl -sf "${AUTH[@]}" -d "{\"checkout_id\":\"${CID}\"}" "http://127.0.0.1:${PORT}/v1/billing/sandbox/complete")
echo "$DONE" | jq -e '.ok==true and .plan_id=="steady" and (.ends_at|length>0)' >/dev/null || { echo "FAIL sandbox_complete: $DONE" >&2; exit 1; }
echo "OK   sandbox_complete $(jq -r '.plan_id' <<<"$DONE") ends $(jq -r '.ends_at[:10]' <<<"$DONE")"

SUB2=$(curl -sf "${AUTH[@]}" "http://127.0.0.1:${PORT}/v1/me/subscription")
echo "$SUB2" | jq -e '.plan_id=="steady" and .includes_live_cloud==true' >/dev/null || { echo "FAIL subscription_paid: $SUB2" >&2; exit 1; }
echo "OK   subscription_paid $(jq -r '.plan_id + " " + .title' <<<"$SUB2")"

# Idempotent complete
req sandbox_complete_replay 200 "${AUTH[@]}" -d "{\"checkout_id\":\"${CID}\"}" "http://127.0.0.1:${PORT}/v1/billing/sandbox/complete"

if [[ $fail -ne 0 ]]; then echo "SMOKE FAILED"; exit 1; fi
echo "SMOKE PASSED (mock-only local harness) for moklanjo-cloud (billing mock sandbox)"
