#!/usr/bin/env bash
# force.sh — standalone shell form of ../../../specs/run/wf/atomic/force.yaml.
# FORCE a global value over every family and account — one setting or
# a whole group; `--clear` lifts it. Needs `configure` on ao
# 1 step(s).
# Required (export as environment variables): ITEM
# Optional (--flag, or environment variable): --workflow, --workload,
# --clear
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${ITEM:?required — set the ITEM environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
CLEAR="${CLEAR:-false}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --clear) CLEAR="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: force"
timeout 28800 aoex cfgs force --clear "${CLEAR}" "${ITEM}"

log "force complete."
