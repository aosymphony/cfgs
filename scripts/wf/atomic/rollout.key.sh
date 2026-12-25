#!/usr/bin/env bash
# rollout key.sh — standalone shell form of ../../../specs/run/wf/atomic/rollout.key.yaml.
# Roll a new value out node by node: each node's override, the bake
# time, the health gate; a failed gate puts the nodes done back
# 1 step(s).
# Required (export as environment variables): KEY, VALUE, NODES
# Optional (--flag, or environment variable): --workflow, --workload,
# --bake-secs, --health-command, --allow-warn, --dry-run, --time-
# limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${KEY:?required — set the KEY environment variable}"
: "${VALUE:?required — set the VALUE environment variable}"
: "${NODES:?required — set the NODES environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
BAKE_SECS="${BAKE_SECS:-30}"
HEALTH_COMMAND="${HEALTH_COMMAND:-}"
ALLOW_WARN="${ALLOW_WARN:-true}"
DRY_RUN="${DRY_RUN:-false}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --bake-secs) BAKE_SECS="$2"; shift 2 ;;
    --health-command) HEALTH_COMMAND="$2"; shift 2 ;;
    --allow-warn) ALLOW_WARN="$2"; shift 2 ;;
    --dry-run) DRY_RUN="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: key"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex cfgs rollout key --key "${KEY}" --value "${VALUE}" --nodes "${NODES}" --bake-secs "${BAKE_SECS}" --health-command "${HEALTH_COMMAND}" --allow-warn "${ALLOW_WARN}" --dry-run "${DRY_RUN}"

log "rollout key complete."
