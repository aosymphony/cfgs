#!/usr/bin/env bash
# list kvs.sh — standalone shell form of ../../../specs/run/wf/atomic/list.kvs.yaml.
# List the key-values by group with their values in force and where
# each comes from
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --family, --settings-group, --scope, --run-family, --json,
# --catalogue, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
FAMILY="${FAMILY:-}"
SETTINGS_GROUP="${SETTINGS_GROUP:-}"
SCOPE="${SCOPE:-}"
RUN_FAMILY="${RUN_FAMILY:-}"
JSON="${JSON:-false}"
CATALOGUE="${CATALOGUE:-}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --family) FAMILY="$2"; shift 2 ;;
    --settings-group) SETTINGS_GROUP="$2"; shift 2 ;;
    --scope) SCOPE="$2"; shift 2 ;;
    --run-family) RUN_FAMILY="$2"; shift 2 ;;
    --json) JSON="$2"; shift 2 ;;
    --catalogue) CATALOGUE="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: kvs"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex cfgs list kvs "${CATALOGUE}" --family "${FAMILY}" --group "${SETTINGS_GROUP}" --scope "${SCOPE}" --for "${RUN_FAMILY}" --json "${JSON}"

log "list kvs complete."
