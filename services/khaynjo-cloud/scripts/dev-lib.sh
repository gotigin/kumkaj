# Shared helpers for Khaynjo cloud local/LAN boot. Sourced by dev-up / smoke / paddle.
# shellcheck shell=bash

KHAYNJO_CLOUD_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
KHAYNJO_WS="$(cd "$KHAYNJO_CLOUD_ROOT/../.." && pwd)"
KHAYNJO_SITE="$KHAYNJO_WS/sites/khaynjo"
KHAYNJO_SITE_PUBLIC="$KHAYNJO_SITE/public"

# Ports (override before source if needed)
PORT_API="${PORT_API:-18080}"
PORT_SITE="${PORT_SITE:-8012}"
AUTH_EMU_PORT="${AUTH_EMU_PORT:-9099}"
MAILPIT_SMTP_PORT="${MAILPIT_SMTP_PORT:-1025}"
MAILPIT_UI_PORT="${MAILPIT_UI_PORT:-8025}"

khaynjo_detect_lan_ip() {
  local ip=""
  if command -v ip >/dev/null 2>&1; then
    ip="$(ip -4 route get 1.1.1.1 2>/dev/null | awk '{for (i=1;i<=NF;i++) if ($i=="src") {print $(i+1); exit}}' || true)"
  fi
  if [[ -z "$ip" ]] && command -v hostname >/dev/null 2>&1; then
    ip="$(hostname -I 2>/dev/null | awk '{print $1}' || true)"
  fi
  case "$ip" in
    10.*|172.1[6-9].*|172.2[0-9].*|172.3[0-1].*|192.168.*) echo "$ip" ;;
    *) echo "" ;;
  esac
}

khaynjo_is_private_ipv4() {
  case "$1" in
    10.*|172.1[6-9].*|172.2[0-9].*|172.3[0-1].*|192.168.*|127.0.0.1|localhost) return 0 ;;
    *) return 1 ;;
  esac
}

khaynjo_guard_dev_env() {
  local mode="${BILLING_MODE:-sandbox}"
  mode="$(echo "$mode" | tr '[:upper:]' '[:lower:]')"
  if [[ "$mode" == "live" || "$mode" == "production" ]]; then
    echo "REFUSE: BILLING_MODE=$BILLING_MODE — local/LAN stack must stay sandbox." >&2
    exit 1
  fi
  local key="${PADDLE_API_KEY:-}"
  local tok="${PADDLE_CLIENT_TOKEN:-}"
  if [[ -n "$key" && "$key" == *"_live_"* ]]; then
    echo "REFUSE: PADDLE_API_KEY looks live — use sandbox (_sdbx) keys in .env.development." >&2
    exit 1
  fi
  if [[ -n "$tok" && "$tok" != test_* ]]; then
    echo "REFUSE: PADDLE_CLIENT_TOKEN must start with test_ for local/LAN sandbox." >&2
    exit 1
  fi
}

khaynjo_load_development_env() {
  local envf="$KHAYNJO_CLOUD_ROOT/.env.development"
  if [[ ! -f "$envf" ]]; then
    echo "missing $envf — copy from .env.example and fill sandbox Paddle keys." >&2
    exit 1
  fi
  set -a
  # shellcheck disable=SC1090
  source "$envf"
  set +a
  khaynjo_guard_dev_env
}

khaynjo_compose_up() {
  (cd "$KHAYNJO_CLOUD_ROOT" && docker compose up -d)
  local i
  for i in $(seq 1 40); do
    if docker exec khaynjo-cloud-db pg_isready -U khaynjo -d khaynjo_cloud >/dev/null 2>&1; then
      return 0
    fi
    sleep 0.25
  done
  echo "Postgres in docker compose never became ready" >&2
  exit 1
}

khaynjo_compose_down() {
  (cd "$KHAYNJO_CLOUD_ROOT" && docker compose down) || true
}

khaynjo_stop_pids() {
  for f in /tmp/khaynjo-cloud-local.pid /tmp/khaynjo-auth-emu.pid /tmp/khaynjo-site-8012.pid \
           /tmp/ngrok-khaynjo.pid /tmp/cloudflared-site.pid /tmp/firebase-auth-emu.pid; do
    if [[ -f "$f" ]]; then
      kill "$(cat "$f")" 2>/dev/null || true
      rm -f "$f"
    fi
  done
  pkill -f 'target/debug/khaynjo-cloud' 2>/dev/null || true
  pkill -f "serve-dir .*--port ${PORT_SITE}" 2>/dev/null || true
  pkill -f "firebase.*emulators.*khaynjo" 2>/dev/null || true
  pkill -f 'ngrok http' 2>/dev/null || true
  pkill -f 'cloudflared tunnel --url' 2>/dev/null || true
}

khaynjo_apply_dev_api_env() {
  local lan_ip="${1:-}"
  local advertise="${lan_ip:-127.0.0.1}"
  export DATABASE_URL="${DATABASE_URL:-postgres://khaynjo:khaynjo_dev@127.0.0.1:5433/khaynjo_cloud}"
  export FIREBASE_PROJECT_ID="${FIREBASE_PROJECT_ID:-khaynjo-2b2a2}"
  export HOST=0.0.0.0
  export PORT="$PORT_API"
  export RUST_LOG="${RUST_LOG:-info}"
  export BILLING_ENABLED=1
  export BILLING_MODE=sandbox
  unset DEV_AUTH_BYPASS || true
  export FIREBASE_AUTH_EMULATOR_HOST="127.0.0.1:${AUTH_EMU_PORT}"
  export BILLING_SUCCESS_URL="http://${advertise}:${PORT_SITE}/account?billing=success"
  export BILLING_CANCEL_URL="http://${advertise}:${PORT_SITE}/account?billing=cancel"
  export PUBLIC_API_BASE="http://${advertise}:${PORT_API}"
  export MAIL_ENABLED="${MAIL_ENABLED:-1}"
  export MAIL_SMTP_URL="${MAIL_SMTP_URL:-smtp://127.0.0.1:${MAILPIT_SMTP_PORT}}"
  export MAIL_FROM="${MAIL_FROM:-noreply@khaynjo.com}"
  export MAIL_PRODUCT_NAME="${MAIL_PRODUCT_NAME:-Khaynjo}"
  export MAIL_BRAND_NAME="${MAIL_BRAND_NAME:-Kumkaj}"
  export MAIL_COMPANY_NAME="${MAIL_COMPANY_NAME:-GOTIGIN SOFTWARE & HARDWARE PRIVATE LIMITED}"
  export MAIL_ACCOUNT_URL="http://${advertise}:${PORT_SITE}/account"
}

khaynjo_start_auth_emulator() {
  # firebase.json host must be 0.0.0.0 for LAN devices
  (
    cd "$KHAYNJO_SITE"
    npx -y firebase-tools@latest emulators:start --only auth --project khaynjo-2b2a2 \
      >/tmp/firebase-auth-emu.log 2>&1
  ) &
  echo $! > /tmp/firebase-auth-emu.pid
  local i
  for i in $(seq 1 60); do
    if curl -sf "http://127.0.0.1:${AUTH_EMU_PORT}/" >/dev/null 2>&1; then
      return 0
    fi
    if rg -q "Auth Emulator|emulators.*ready|Error:" /tmp/firebase-auth-emu.log 2>/dev/null; then
      if rg -q "Error:" /tmp/firebase-auth-emu.log 2>/dev/null && ! rg -q "Auth Emulator" /tmp/firebase-auth-emu.log 2>/dev/null; then
        sleep 0.5
      else
        # still warming
        :
      fi
    fi
    sleep 0.5
  done
  # Soft check — emulator sometimes answers only on identitytoolkit paths
  if curl -sf "http://127.0.0.1:${AUTH_EMU_PORT}/identitytoolkit.googleapis.com/" >/dev/null 2>&1; then
    return 0
  fi
  echo "Auth Emulator did not become ready on :${AUTH_EMU_PORT}" >&2
  tail -30 /tmp/firebase-auth-emu.log >&2 || true
  exit 1
}

khaynjo_build_and_start_api() {
  (cd "$KHAYNJO_CLOUD_ROOT" && cargo build -q)
  pkill -f 'target/debug/khaynjo-cloud' 2>/dev/null || true
  sleep 0.2
  (
    cd "$KHAYNJO_CLOUD_ROOT"
    ./target/debug/khaynjo-cloud > /tmp/khaynjo-cloud-local.log 2>&1 &
    echo $! > /tmp/khaynjo-cloud-local.pid
  )
  local i
  for i in $(seq 1 50); do
    if curl -sf "http://127.0.0.1:${PORT_API}/healthz" | grep -q '"ok":true'; then
      return 0
    fi
    if [[ -f /tmp/khaynjo-cloud-local.pid ]] && ! kill -0 "$(cat /tmp/khaynjo-cloud-local.pid)" 2>/dev/null; then
      echo "khaynjo-cloud exited early:" >&2
      cat /tmp/khaynjo-cloud-local.log >&2
      exit 1
    fi
    sleep 0.25
  done
  echo "API healthz never ready on :${PORT_API}" >&2
  cat /tmp/khaynjo-cloud-local.log >&2
  exit 1
}

khaynjo_inject_account_boot() {
  # Optional inject — client also auto-detects private LAN / loopback.
  # Prefer same-host relative style using LAN advertise IP for explicitness.
  local advertise="${1:-127.0.0.1}"
  local account_html="$KHAYNJO_SITE_PUBLIC/account/index.html"
  [[ -f "$account_html" ]] || return 0
  local inject
  inject=$(cat <<EOF
  <script>
    window.__KUMKAJ_CLOUD_API__ = "http://${advertise}:${PORT_API}";
    window.__KUMKAJ_AUTH_EMULATOR__ = "http://${advertise}:${AUTH_EMU_PORT}";
  </script>
EOF
)
  awk -v inj="$inject" '
    /^[[:space:]]*<script>[[:space:]]*$/ { buf = $0; hold = 1; next }
    hold {
      buf = buf "\n" $0
      if ($0 ~ /<\/script>/) {
        if (buf !~ /__KUMKAJ_CLOUD_API__/) print buf
        hold = 0; buf = ""
      }
      next
    }
    /<script src="\/js\/account.js" defer><\/script>/ { print inj }
    { print }
  ' "$account_html" > "$account_html.new" && mv -f "$account_html.new" "$account_html"
}

khaynjo_ensure_site_public() {
  if [[ ! -f "$KHAYNJO_SITE_PUBLIC/index.html" ]]; then
    echo "missing $KHAYNJO_SITE_PUBLIC/index.html — run: ./sites/khaynjo/scripts/preview-web.sh --no-serve" >&2
    echo "(or full preview-web.sh once to stage public/)" >&2
    # Try a lightweight stage: require public already; fail clearly
    exit 1
  fi
  (
    cd "$KHAYNJO_SITE"
    npm run build:firebase >/tmp/khaynjo-build-firebase.log 2>&1
    npm run build:account >/tmp/khaynjo-build-account.log 2>&1
    npm run build:shop >/tmp/khaynjo-build-shop.log 2>&1
  )
  rsync -a "$KHAYNJO_SITE/static/js/" "$KHAYNJO_SITE_PUBLIC/js/"
  rsync -a "$KHAYNJO_SITE/static/account/" "$KHAYNJO_SITE_PUBLIC/account/"
  rsync -a "$KHAYNJO_SITE/static/shop/" "$KHAYNJO_SITE_PUBLIC/shop/"
}

khaynjo_start_site() {
  local advertise="${1:-127.0.0.1}"
  khaynjo_ensure_site_public
  khaynjo_inject_account_boot "$advertise"
  pkill -f "serve-dir .*--port ${PORT_SITE}" 2>/dev/null || true
  (cd "$KHAYNJO_WS" && cargo build -q -p serve-dir)
  "$KHAYNJO_WS/target/debug/serve-dir" "$KHAYNJO_SITE_PUBLIC" --bind 0.0.0.0 --port "$PORT_SITE" \
    >/tmp/khaynjo-site-8012.log 2>&1 &
  echo $! > /tmp/khaynjo-site-8012.pid
}

khaynjo_print_banner() {
  local lan_ip="${1:-}"
  local mode="${2:-paddle-sandbox}"
  cat <<EOF

══════════════════════════════════════════════════════════════
 DEV STACK — Auth Emulator · local API · Docker DB · Mailpit
 Mode: ${mode} · BILLING_MODE=sandbox · no AWS
══════════════════════════════════════════════════════════════
 Site     http://127.0.0.1:${PORT_SITE}/account
$( [[ -n "$lan_ip" ]] && echo "          http://${lan_ip}:${PORT_SITE}/account   ← open from phone / other till" )
 API      http://127.0.0.1:${PORT_API}/healthz
$( [[ -n "$lan_ip" ]] && echo "          http://${lan_ip}:${PORT_API}/healthz" )
 Auth     emulator :${AUTH_EMU_PORT} (bind 0.0.0.0)
 Mailpit  http://127.0.0.1:${MAILPIT_UI_PORT}
$( [[ -n "$lan_ip" ]] && echo "          http://${lan_ip}:${MAILPIT_UI_PORT}" )
 Firewall allow LAN: ${PORT_SITE}, ${PORT_API}, ${AUTH_EMU_PORT}, ${MAILPIT_UI_PORT}
 Stop with: ./khaynjo-dev stop   (from kumkaj-workspace root)
══════════════════════════════════════════════════════════════
EOF
}
