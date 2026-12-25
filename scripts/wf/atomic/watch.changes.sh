#!/usr/bin/env bash
# watch changes.sh — standalone shell form of ../../../specs/run/wf/atomic/watch.changes.yaml.
# Wait for the next change of a key-value and say it (key, layer,
# family, action, generation — never the value)
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --generation, --timeout-secs, --output, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
GENERATION="${GENERATION:-}"
TIMEOUT_SECS="${TIMEOUT_SECS:-60}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --generation) GENERATION="$2"; shift 2 ;;
    --timeout-secs) TIMEOUT_SECS="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: changes"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex cfgs watch changes --after "${GENERATION}" --timeout-secs "${TIMEOUT_SECS}" --output "${OUTPUT}"

log "watch changes complete."
