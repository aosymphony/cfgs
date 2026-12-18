#!/usr/bin/env bash
# list changes.sh — standalone shell form of ../../../specs/run/wf/atomic/list.changes.yaml.
# The changes of the key-values: who set, reset or forced which,
# where, when, and from what to what
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --key, --settings-group, --since, --output, --time-limit, --memory-
# limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
KEY="${KEY:-}"
SETTINGS_GROUP="${SETTINGS_GROUP:-}"
SINCE="${SINCE:-}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --key) KEY="$2"; shift 2 ;;
    --settings-group) SETTINGS_GROUP="$2"; shift 2 ;;
    --since) SINCE="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: changes"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex cfgs list changes --key "${KEY}" --group "${SETTINGS_GROUP}" --since "${SINCE}" --output "${OUTPUT}"

log "list changes complete."
