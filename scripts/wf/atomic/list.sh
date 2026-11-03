#!/usr/bin/env bash
# list.sh — standalone shell form of ../../../specs/run/wf/atomic/list.yaml.
# The settings by group, with their values in force and where each
# comes from (global · <product> · own · forced · account)
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --family, --run-family, --settings-group, --json, --scope,
# --catalogue
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
FAMILY="${FAMILY:-}"
RUN_FAMILY="${RUN_FAMILY:-}"
SETTINGS_GROUP="${SETTINGS_GROUP:-}"
JSON="${JSON:-false}"
SCOPE="${SCOPE:-}"
CATALOGUE="${CATALOGUE:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --family) FAMILY="$2"; shift 2 ;;
    --run-family) RUN_FAMILY="$2"; shift 2 ;;
    --settings-group) SETTINGS_GROUP="$2"; shift 2 ;;
    --json) JSON="$2"; shift 2 ;;
    --scope) SCOPE="$2"; shift 2 ;;
    --catalogue) CATALOGUE="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: list"
timeout 28800 aoex cfgs list --family "${FAMILY}" --for "${RUN_FAMILY}" --group "${SETTINGS_GROUP}" --json "${JSON}" --scope "${SCOPE}" "${CATALOGUE}"

log "list complete."
