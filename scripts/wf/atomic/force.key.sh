#!/usr/bin/env bash
# force key.sh — standalone shell form of ../../../specs/run/wf/atomic/force.key.yaml.
# FORCE a global value over every family and account — one key or a
# whole group; `--clear true` lifts it. Needs `configure` on ao
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --key, --settings-group, --clear, --dry-run, --time-limit, --memory-
# limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
KEY="${KEY:-}"
SETTINGS_GROUP="${SETTINGS_GROUP:-}"
CLEAR="${CLEAR:-false}"
DRY_RUN="${DRY_RUN:-false}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --key) KEY="$2"; shift 2 ;;
    --settings-group) SETTINGS_GROUP="$2"; shift 2 ;;
    --clear) CLEAR="$2"; shift 2 ;;
    --dry-run) DRY_RUN="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: key"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex cfgs force key --key "${KEY}" --group "${SETTINGS_GROUP}" --clear "${CLEAR}" --dry-run "${DRY_RUN}"

log "force key complete."
