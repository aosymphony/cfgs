#!/usr/bin/env bash
# get key.sh — standalone shell form of ../../../specs/run/wf/atomic/get.key.yaml.
# Show the value of one key-value in force and where it comes from
# 1 step(s).
# Required (export as environment variables): KEY
# Optional (--flag, or environment variable): --workflow, --workload,
# --family, --account, --node, --run-family, --run-suite, --output,
# --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${KEY:?required — set the KEY environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
FAMILY="${FAMILY:-}"
ACCOUNT="${ACCOUNT:-}"
NODE="${NODE:-}"
RUN_FAMILY="${RUN_FAMILY:-}"
RUN_SUITE="${RUN_SUITE:-}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --family) FAMILY="$2"; shift 2 ;;
    --account) ACCOUNT="$2"; shift 2 ;;
    --node) NODE="$2"; shift 2 ;;
    --run-family) RUN_FAMILY="$2"; shift 2 ;;
    --run-suite) RUN_SUITE="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: key"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex cfgs get key --key "${KEY}" --family "${FAMILY}" --account "${ACCOUNT}" --node "${NODE}" --for "${RUN_FAMILY}" --suite "${RUN_SUITE}" --output "${OUTPUT}"

log "get key complete."
