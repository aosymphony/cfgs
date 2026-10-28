#!/usr/bin/env bash
# set.sh — standalone shell form of ../../../specs/run/wf/atomic/set.yaml.
# Change one setting where it lives
# 1 step(s).
# Required (export as environment variables): KEY, VALUE
# Optional (--flag, or environment variable): --workflow, --workload,
# --family
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${KEY:?required — set the KEY environment variable}"
: "${VALUE:?required — set the VALUE environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
FAMILY="${FAMILY:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --family) FAMILY="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: set"
timeout 28800 aoex cfgs set --family "${FAMILY}" "${KEY}" "${VALUE}"

log "set complete."
