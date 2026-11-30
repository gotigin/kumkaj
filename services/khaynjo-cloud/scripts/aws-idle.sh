#!/usr/bin/env bash
# Quiet helpers: keep Khaynjo AWS API idle during local/LAN development.
# Sourced or called — never hard-fails the local stack if AWS is unavailable.
# shellcheck shell=bash

khaynjo_aws_pick_profile() {
  export AWS_DEFAULT_REGION="${AWS_DEFAULT_REGION:-ap-south-1}"
  local p
  for p in "${AWS_PROFILE:-}" default gotigin; do
    [[ -z "$p" ]] && continue
    if AWS_PROFILE="$p" aws sts get-caller-identity >/dev/null 2>&1; then
      export AWS_PROFILE="$p"
      return 0
    fi
  done
  return 1
}

# Scale Khaynjo ECS → 0. Soft: prints one line; does not exit non-zero for callers.
khaynjo_aws_idle_stop() {
  local root cluster service
  root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
  if [[ -f "$root/local/aws-gotigin/ap-south-1.env" ]]; then
    # shellcheck disable=SC1090
    set -a; source "$root/local/aws-gotigin/ap-south-1.env"; set +a
  fi
  cluster="${ECS_CLUSTER:-khaynjo-cloud}"
  service="${ECS_SERVICE:-khaynjo-cloud}"
  if ! khaynjo_aws_pick_profile; then
    echo "AWS idle: skipped (not logged in). Local stack is fine. Later: aws login"
    return 0
  fi
  if aws ecs update-service --cluster "$cluster" --service "$service" --desired-count 0 \
    --query 'service.desiredCount' --output text >/tmp/khaynjo-aws-idle.out 2>/tmp/khaynjo-aws-idle.err; then
    echo "AWS idle: Khaynjo API desiredCount=$(cat /tmp/khaynjo-aws-idle.out) — no Fargate while you develop locally"
  else
    echo "AWS idle: could not scale down ($(head -1 /tmp/khaynjo-aws-idle.err)). Local stack still OK."
  fi
  return 0
}

khaynjo_aws_idle_start() {
  local root cluster service count
  root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
  if [[ -f "$root/local/aws-gotigin/ap-south-1.env" ]]; then
    set -a; source "$root/local/aws-gotigin/ap-south-1.env"; set +a
  fi
  cluster="${ECS_CLUSTER:-khaynjo-cloud}"
  service="${ECS_SERVICE:-khaynjo-cloud}"
  count="${ECS_DESIRED_COUNT:-1}"
  khaynjo_aws_pick_profile || {
    echo "AWS: not logged in. Run: aws login   (region ap-south-1)" >&2
    return 1
  }
  aws ecs update-service --cluster "$cluster" --service "$service" --desired-count "$count" \
    --query 'service.{name:serviceName,desired:desiredCount,running:runningCount}' --output table
  echo "Hosted API: https://api.khaynjo.com/healthz (may take a minute)"
}
