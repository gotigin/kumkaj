#!/usr/bin/env bash
# One-command Khaynjo cloud local/LAN stack (no AWS).
#   ./scripts/dev-up.sh          # Paddle sandbox checkout (pay / cancel / decline)
#   ./scripts/dev-up.sh --mock   # unpaid mock only (API smoke; no payment UI)
#
# Default path does NOT need ngrok: after overlay pay, the site confirms the
# transaction with Paddle's API via POST /v1/billing/confirm.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck disable=SC1091
source ./scripts/dev-lib.sh

PADDLE=1
for arg in "$@"; do
  case "$arg" in
    --mock) PADDLE=0 ;;
    --paddle) PADDLE=1 ;; # obsolete alias; default already does this
    -h|--help)
      sed -n '2,7p' "$0"
      exit 0
      ;;
    *)
      echo "Unknown arg: $arg" >&2
      exit 1
      ;;
  esac
done

khaynjo_load_development_env
LAN_IP="$(khaynjo_detect_lan_ip)"
ADVERTISE="${LAN_IP:-127.0.0.1}"

khaynjo_stop_pids
khaynjo_compose_up

echo "== Auth Emulator :${AUTH_EMU_PORT} (0.0.0.0) =="
khaynjo_start_auth_emulator

khaynjo_apply_dev_api_env "$ADVERTISE"
if [[ "$PADDLE" -eq 1 ]]; then
  export BILLING_DEFAULT_PROVIDER=paddle
  export BILLING_ALLOW_MOCK=0
  : "${PADDLE_API_KEY:?Paddle sandbox API key required in .env.development}"
  : "${PADDLE_WEBHOOK_SECRET:?PADDLE_WEBHOOK_SECRET required in .env.development}"
  : "${PADDLE_CLIENT_TOKEN:?PADDLE_CLIENT_TOKEN required in .env.development}"
else
  export BILLING_DEFAULT_PROVIDER=mock
  export BILLING_ALLOW_MOCK=1
fi

echo "== Cloud API :${PORT_API} (0.0.0.0) =="
khaynjo_build_and_start_api

echo "== Site :${PORT_SITE} (0.0.0.0) =="
khaynjo_start_site "$ADVERTISE"

MODE_LABEL="paddle-sandbox"
[[ "$PADDLE" -eq 0 ]] && MODE_LABEL="mock"
khaynjo_print_banner "$LAN_IP" "$MODE_LABEL"
if [[ "$PADDLE" -eq 1 ]]; then
  echo " Checkout: /shop → Live cloud (configure) or support → Pay with Paddle (sandbox overlay)"
  echo " Cards: 4242… success · 4000…0002 decline · close overlay = cancel"
  echo " Activation: overlay pay → /v1/billing/confirm (no ngrok required)"
else
  echo " Mock mode: unpaid activate only — no pay/cancel/decline UI."
fi

trap 'khaynjo_stop_pids' EXIT
echo "Stack running — Ctrl+C to stop (or ./khaynjo-dev stop from workspace root)."
while true; do
  if [[ -f /tmp/khaynjo-cloud-local.pid ]] && ! kill -0 "$(cat /tmp/khaynjo-cloud-local.pid)" 2>/dev/null; then
    echo "API died — see /tmp/khaynjo-cloud-local.log" >&2
    exit 1
  fi
  sleep 2
done
