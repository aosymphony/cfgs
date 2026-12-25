#!/usr/bin/env bash
# rollback change.sh — standalone shell form of ../../../specs/run/wf/atomic/rollback.change.yaml.
# Put back the values of a version: every key-value changed after
# change N gets the value it had before
# 1 step(s).
# Required (export as environment variables): VERSION
# Optional (--flag, or environment variable): --workflow, --workload,
# --key, --dry-run, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${VERSION:?required — set the VERSION environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
KEY="${KEY:-}"
DRY_RUN="${DRY_RUN:-false}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --key) KEY="$2"; shift 2 ;;
    --dry-run) DRY_RUN="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: change"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex cfgs rollback change --to "${VERSION}" --key "${KEY}" --dry-run "${DRY_RUN}"

log "rollback change complete."
