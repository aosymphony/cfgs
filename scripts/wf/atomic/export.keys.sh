#!/usr/bin/env bash
# export keys.sh — standalone shell form of ../../../specs/run/wf/atomic/export.keys.yaml.
# Write the configuration as one YAML file: every value stored at a
# layer and every forced key
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --catalogue-family, --settings-group, --file, --time-limit,
# --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
CATALOGUE_FAMILY="${CATALOGUE_FAMILY:-}"
SETTINGS_GROUP="${SETTINGS_GROUP:-}"
FILE="${FILE:-}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --catalogue-family) CATALOGUE_FAMILY="$2"; shift 2 ;;
    --settings-group) SETTINGS_GROUP="$2"; shift 2 ;;
    --file) FILE="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: keys"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex cfgs export keys --catalogue-family "${CATALOGUE_FAMILY}" --group "${SETTINGS_GROUP}" --file "${FILE}"

log "export keys complete."
