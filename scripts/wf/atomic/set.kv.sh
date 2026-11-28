#!/usr/bin/env bash
# set kv.sh — standalone shell form of ../../../specs/run/wf/atomic/set.kv.yaml.
# Change one key-value where it lives
# 1 step(s).
# Required (export as environment variables): KEY, VALUE
# Optional (--flag, or environment variable): --workflow, --workload,
# --family, --node, --dry-run, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${KEY:?required — set the KEY environment variable}"
: "${VALUE:?required — set the VALUE environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
FAMILY="${FAMILY:-}"
NODE="${NODE:-}"
DRY_RUN="${DRY_RUN:-false}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --family) FAMILY="$2"; shift 2 ;;
    --node) NODE="$2"; shift 2 ;;
    --dry-run) DRY_RUN="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: kv"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex cfgs set kv "${KEY}" "${VALUE}" --family "${FAMILY}" --node "${NODE}" --dry-run "${DRY_RUN}"

log "set kv complete."
