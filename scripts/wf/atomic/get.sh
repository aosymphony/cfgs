#!/usr/bin/env bash
# get.sh — standalone shell form of ../../../specs/run/wf/atomic/get.yaml.
# One setting's value in force for a family, where it comes from and
# every layer behind it: `get <key>` (the global one) or `get <family>
# <key>`
# 1 step(s).
# Required (export as environment variables): ARGS
# Optional (--flag, or environment variable): --workflow, --workload,
# --family, --for, --json
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${ARGS:?required — set the ARGS environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
FAMILY="${FAMILY:-}"
FOR="${FOR:-}"
JSON="${JSON:-false}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --family) FAMILY="$2"; shift 2 ;;
    --for) FOR="$2"; shift 2 ;;
    --json) JSON="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: get"
timeout 28800 aoex cfgs get --family "${FAMILY}" --for "${FOR}" --json "${JSON}" ${ARGS}

log "get complete."
