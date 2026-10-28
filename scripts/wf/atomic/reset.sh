#!/usr/bin/env bash
# reset.sh — standalone shell form of ../../../specs/run/wf/atomic/reset.yaml.
# Reset to inherited: the value stored at that layer is removed (an
# estate setting: back to its default). `--group G` resets every
# setting of the group at that layer
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --family, --g, --key
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
FAMILY="${FAMILY:-}"
G="${G:-}"
KEY="${KEY:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --family) FAMILY="$2"; shift 2 ;;
    --g) G="$2"; shift 2 ;;
    --key) KEY="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: reset"
timeout 28800 aoex cfgs reset --family "${FAMILY}" --group "${G}" "${KEY}"

log "reset complete."
