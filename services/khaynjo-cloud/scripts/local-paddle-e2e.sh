#!/usr/bin/env bash
# Isolated local/LAN Paddle sandbox E2E — thin wrapper around dev-up.sh --paddle.
#   Auth  = Firebase Auth Emulator (0.0.0.0:9099)
#   API   = local khaynjo-cloud + Paddle sandbox keys (0.0.0.0)
#   Pay   = Paddle sandbox checkout
#   Hook  = ngrok → local API (PADDLE_NTF_LOCAL_ID only; api.khaynjo.com untouched)
#
# Chrome Paddle dashboard: MEARAJ (Gotigin).
# Prefer: ./scripts/dev-up.sh --paddle
set -euo pipefail
cd "$(dirname "$0")"
exec ./dev-up.sh --paddle
