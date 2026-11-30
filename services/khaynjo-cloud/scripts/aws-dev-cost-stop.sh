#!/usr/bin/env bash
# Prefer: ../../khaynjo-dev   (auto-idles AWS when you develop)
# This script remains as a thin alias.
set -euo pipefail
cd "$(dirname "$0")"
# shellcheck disable=SC1091
source ./aws-idle.sh
khaynjo_aws_idle_stop
