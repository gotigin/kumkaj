#!/usr/bin/env bash
# One-command Khaynjo cloud local/LAN stack (no AWS).
#   ./scripts/dev-up.sh           # mock billing (no Paddle keys required)
#   ./scripts/dev-up.sh --paddle  # Paddle sandbox + ngrok local webhook only
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck disable=SC1091
source ./scripts/dev-lib.sh

PADDLE=0
for arg in "$@"; do
  case "$arg" in
    --paddle) PADDLE=1 ;;
    -h|--help)
      sed -n '2,5p' "$0"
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
  : "${PADDLE_WEBHOOK_SECRET:?}"
  : "${PADDLE_CLIENT_TOKEN:?}"
  : "${PADDLE_NTF_LOCAL_ID:?set PADDLE_NTF_LOCAL_ID in .env.development}"
else
  export BILLING_DEFAULT_PROVIDER=mock
  export BILLING_ALLOW_MOCK=1
fi

echo "== Cloud API :${PORT_API} (0.0.0.0) =="
khaynjo_build_and_start_api

API_TUN=""
SITE_TUN=""
if [[ "$PADDLE" -eq 1 ]]; then
  command -v ngrok >/dev/null || { echo "need ngrok for --paddle"; exit 1; }
  CLOUDFLARED="${CLOUDFLARED:-$(command -v cloudflared || true)}"
  [[ -x /tmp/cloudflared ]] && CLOUDFLARED=/tmp/cloudflared
  if [[ -z "${CLOUDFLARED:-}" || ! -x "${CLOUDFLARED}" ]]; then
    echo "Fetching cloudflared to /tmp/cloudflared (Paddle HTTPS return URL)…"
    ARCH="$(uname -m)"
    case "$ARCH" in
      x86_64|amd64) CF_ARCH=amd64 ;;
      aarch64|arm64) CF_ARCH=arm64 ;;
      *) echo "unsupported arch for cloudflared: $ARCH" >&2; exit 1 ;;
    esac
    curl -fsSL "https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-linux-${CF_ARCH}" \
      -o /tmp/cloudflared
    chmod +x /tmp/cloudflared
    CLOUDFLARED=/tmp/cloudflared
  fi

  echo "== ngrok → API (PADDLE_NTF_LOCAL_ID only; api.khaynjo.com untouched) =="
  ngrok http "$PORT_API" --log=stdout >/tmp/ngrok-khaynjo.log 2>&1 &
  echo $! > /tmp/ngrok-khaynjo.pid
  for _ in $(seq 1 40); do
    API_TUN=$(curl -sS http://127.0.0.1:4040/api/tunnels 2>/dev/null | jq -r '[.tunnels[]? | select(.public_url | startswith("https:"))][0].public_url // empty' 2>/dev/null || true)
    [[ -n "$API_TUN" ]] && break
    sleep 0.25
  done
  [[ -n "$API_TUN" ]] || { echo "ngrok failed"; exit 1; }
  echo "$API_TUN" > /tmp/ngrok-khaynjo.url

  PATCH=$(curl -sS -X PATCH \
    -H "Authorization: Bearer ${PADDLE_API_KEY}" -H "Paddle-Version: 1" -H "Content-Type: application/json" \
    -d "{\"destination\":\"${API_TUN}/v1/billing/webhooks/paddle\"}" \
    "https://sandbox-api.paddle.com/notification-settings/${PADDLE_NTF_LOCAL_ID}")
  echo "$PATCH" > /tmp/paddle_ntf_local_patch.json
  NEW_SECRET=$(jq -r '.data.endpoint_secret_key // empty' /tmp/paddle_ntf_local_patch.json)
  if [[ -n "$NEW_SECRET" ]]; then
    sed -i "s|^PADDLE_WEBHOOK_SECRET=.*|PADDLE_WEBHOOK_SECRET=${NEW_SECRET}|" .env.development
    export PADDLE_WEBHOOK_SECRET="$NEW_SECRET"
    kill "$(cat /tmp/khaynjo-cloud-local.pid)" 2>/dev/null || true
    sleep 0.4
    khaynjo_load_development_env
    khaynjo_apply_dev_api_env "$ADVERTISE"
    export BILLING_DEFAULT_PROVIDER=paddle
    export BILLING_ALLOW_MOCK=0
    khaynjo_build_and_start_api
  fi
fi

echo "== Site :${PORT_SITE} (0.0.0.0) =="
khaynjo_start_site "$ADVERTISE"

if [[ "$PADDLE" -eq 1 ]]; then
  echo "== HTTPS return URL (Paddle) =="
  "$CLOUDFLARED" tunnel --url "http://127.0.0.1:${PORT_SITE}" --no-autoupdate >/tmp/cloudflared-site.log 2>&1 &
  echo $! > /tmp/cloudflared-site.pid
  for _ in $(seq 1 50); do
    SITE_TUN=$(grep -oE 'https://[a-z0-9-]+\.trycloudflare\.com' /tmp/cloudflared-site.log | head -1 || true)
    [[ -n "$SITE_TUN" ]] && break
    sleep 0.3
  done
  [[ -n "$SITE_TUN" ]] || { echo "site tunnel failed"; exit 1; }
  echo "$SITE_TUN" > /tmp/cloudflared-site.url
  curl -sS -X PATCH \
    -H "Authorization: Bearer ${PADDLE_API_KEY}" -H "Paddle-Version: 1" -H "Content-Type: application/json" \
    -d "{\"default_url\":\"${SITE_TUN}/account\"}" \
    https://sandbox-api.paddle.com/settings/checkout-url >/tmp/paddle_checkout_url.json
fi

MODE_LABEL="mock"
[[ "$PADDLE" -eq 1 ]] && MODE_LABEL="paddle-sandbox"
khaynjo_print_banner "$LAN_IP" "$MODE_LABEL"
if [[ "$PADDLE" -eq 1 ]]; then
  echo " Paddle webhook → ${API_TUN}/v1/billing/webhooks/paddle"
  echo " Return URL     → ${SITE_TUN}/account"
  echo " Product path: /shop → Steady → Checkout → /account?checkout=steady"
fi

# Keep script attached so Ctrl+C / exit runs cleanup when run foreground.
trap 'khaynjo_stop_pids' EXIT
echo "Stack running — Ctrl+C to stop (or ./scripts/dev-down.sh from another shell)."
while true; do
  if [[ -f /tmp/khaynjo-cloud-local.pid ]] && ! kill -0 "$(cat /tmp/khaynjo-cloud-local.pid)" 2>/dev/null; then
    echo "API died — see /tmp/khaynjo-cloud-local.log" >&2
    exit 1
  fi
  sleep 2
done
