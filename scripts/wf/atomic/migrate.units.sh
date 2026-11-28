#!/usr/bin/env bash
# migrate units.sh — standalone shell form of ../../../specs/run/wf/atomic/migrate.units.yaml.
# Convert every size value of this node to an explicit unit (the size
# sweep's node step, before the new binaries go live)
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --dry-run, --check, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
DRY_RUN="${DRY_RUN:-false}"
CHECK="${CHECK:-false}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --dry-run) DRY_RUN="$2"; shift 2 ;;
    --check) CHECK="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: units"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex cfgs migrate units --dry-run "${DRY_RUN}" --check "${CHECK}"

log "migrate units complete."
