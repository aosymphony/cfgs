#!/usr/bin/env bash
# list keys.sh — standalone shell form of ../../../specs/run/wf/atomic/list.keys.yaml.
# List the keys by group with their values in force and where each
# comes from
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --catalogue-family, --family, --settings-group, --scope, --run-
# family, --run-suite, --output, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
CATALOGUE_FAMILY="${CATALOGUE_FAMILY:-}"
FAMILY="${FAMILY:-}"
SETTINGS_GROUP="${SETTINGS_GROUP:-}"
SCOPE="${SCOPE:-}"
RUN_FAMILY="${RUN_FAMILY:-}"
RUN_SUITE="${RUN_SUITE:-}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --catalogue-family) CATALOGUE_FAMILY="$2"; shift 2 ;;
    --family) FAMILY="$2"; shift 2 ;;
    --settings-group) SETTINGS_GROUP="$2"; shift 2 ;;
    --scope) SCOPE="$2"; shift 2 ;;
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

log "Step 1/1: keys"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex cfgs list keys --catalogue-family "${CATALOGUE_FAMILY}" --family "${FAMILY}" --group "${SETTINGS_GROUP}" --scope "${SCOPE}" --for "${RUN_FAMILY}" --suite "${RUN_SUITE}" --output "${OUTPUT}"

log "list keys complete."
