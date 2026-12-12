#!/usr/bin/env bash
# Desktop live-dev for THIS app (Moklanjo): loads
# apps/moklanjo/env/development.env then runs with --hot --remote.
# Usage: ./apps/moklanjo/scripts/dev.sh   or: cargo moklanjo-dev
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"
# shellcheck source=../../../scripts/load-kumkaj-env.sh
source "$ROOT/scripts/load-kumkaj-env.sh"
export KUMKAJ_ROOT="$ROOT"
export KUMKAJ_APP_DIR="$ROOT/apps/moklanjo"
export KUMKAJ_ENV_DIR="$KUMKAJ_APP_DIR/env"
load_kumkaj_env development
# Development = complete local (src/endpoints.rs): this build talks only to the
# local stack on this machine — Auth Emulator :$KUMKAJ_DEV_AUTH_PORT, cloud API
# :$KUMKAJ_DEV_API_PORT, site pages :$KUMKAJ_DEV_SITE_PORT (env/development.env).
# build.rs refuses a host that is not loopback or the LAN.
export KUMKAJ_DEV_HOST="${KUMKAJ_DEV_HOST:-127.0.0.1}"
echo "Local stack for this build (http://$KUMKAJ_DEV_HOST — Auth :$KUMKAJ_DEV_AUTH_PORT, API :$KUMKAJ_DEV_API_PORT, site :$KUMKAJ_DEV_SITE_PORT):"
"$ROOT/scripts/dev-stack.sh" moklanjo status || true
echo "Start it: ./sites/moklanjo/scripts/preview-web.sh   (or: scripts/dev-stack.sh moklanjo up)"
exec cargo run -p kumkaj-moklanjo -- "$@" --hot --remote
