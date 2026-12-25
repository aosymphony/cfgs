#!/usr/bin/env bash
# import keys.sh — standalone shell form of ../../../specs/run/wf/atomic/import.keys.yaml.
# Write the values of a file `export keys` wrote — every entry checked
# before any is written
# 1 step(s).
# Required (export as environment variables): FILE
# Optional (--flag, or environment variable): --workflow, --workload,
# --dry-run, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${FILE:?required — set the FILE environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
DRY_RUN="${DRY_RUN:-false}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --dry-run) DRY_RUN="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: keys"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex cfgs import keys --file "${FILE}" --dry-run "${DRY_RUN}"

log "import keys complete."
