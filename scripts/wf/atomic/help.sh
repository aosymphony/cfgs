#!/usr/bin/env bash
# help.sh — standalone shell form of ../../../specs/run/wf/atomic/help.yaml.
# Explain the settings: with no topic the command, the scopes, the
# layers, the stores, the permissions and every family's settings by
# group; with a family, a group or a key, that part in full — values
# with their meanings, default, where it is stored, who may change it,
# when a change counts, examples and the current value
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --topic
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
TOPIC="${TOPIC:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --topic) TOPIC="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: help"
timeout 28800 aoex cfgs help "${TOPIC}"

log "help complete."
