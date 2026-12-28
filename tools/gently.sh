#!/usr/bin/env bash
# Runs a build or a test so that it stays out of the way of whoever works on this computer: it only gets the time of
# the processor and the disk nobody else wants, at most six cores, and its files leave the memory first.
# The other tools call themselves through it, so there is no need to put it in front of them.
# Usage: tools/gently.sh <command …>
#        CORES=2 tools/gently.sh …  fewer cores
#        SHARE=50 tools/gently.sh … half as much time as any other program instead of what is left over, for when
#                                   something else keeps the processor busy all the time and nothing is left
#        GENTLE=1 <command …>       without it, for example on a build server
set -euo pipefail
export GENTLE=1
command=(nice -n 19 ionice -c 3 "$@")
if [[ -S ${XDG_RUNTIME_DIR:-/nowhere}/systemd/private ]] && command -v systemd-run >/dev/null; then
    limits=(-p "CPUWeight=${SHARE:-idle}" -p IOWeight=1 -p "CPUQuota=$((${CORES:-6} * 100))%" -p MemoryHigh=8G)
    systemd-run --user --scope -q --collect "${limits[@]}" true 2>/dev/null &&
        exec systemd-run --user --scope -q --collect "${limits[@]}" -- "${command[@]}"
fi
exec "${command[@]}"
