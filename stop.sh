#!/usr/bin/env bash
# SPINE Anti-Sycophancy Reality Gateway & HUD Stopper
# Stops standalone :8080 gateway and :3333 Vite HUD listeners without killing IDE MCP stdio workers or this script.
set -u

echo "Stopping SPINE standalone services..."

SELF_PID="$$"
PARENT_PID="${PPID:-0}"

is_mcp_worker() {
    local pid="$1"
    local cmd=""
    if [ -r "/proc/$pid/cmdline" ]; then
        cmd="$(tr '\0' ' ' < "/proc/$pid/cmdline" 2>/dev/null || true)"
    else
        cmd="$(ps -p "$pid" -o args= 2>/dev/null || true)"
    fi
    case " $cmd " in
        *" mcp "*) return 0 ;;
        *) return 1 ;;
    esac
}

stop_port_listeners() {
    local port="$1"
    local label="$2"
    local preserve_mcp="$3"
    local pids=""

    if command -v lsof >/dev/null 2>&1; then
        pids="$(lsof -tiTCP:"$port" -sTCP:LISTEN 2>/dev/null || true)"
    elif command -v ss >/dev/null 2>&1; then
        pids="$(ss -ltnp "sport = :$port" 2>/dev/null | sed -n 's/.*pid=\([0-9][0-9]*\).*/\1/p' | sort -u)"
    elif command -v fuser >/dev/null 2>&1; then
        pids="$(fuser "${port}/tcp" 2>/dev/null || true)"
    fi

    for pid in $pids; do
        if [ "$pid" = "$SELF_PID" ] || [ "$pid" = "$PARENT_PID" ]; then
            continue
        fi
        if [ "$preserve_mcp" = "1" ] && is_mcp_worker "$pid"; then
            echo "Preserving IDE MCP co-hosted gateway on port $port (PID: $pid)"
            continue
        fi
        echo "Stopping $label on port $port (PID: $pid)"
        kill -TERM "$pid" 2>/dev/null || true
    done
}

stop_port_listeners 8080 "SPINE Gateway" 1
stop_port_listeners 3333 "SPINE Vite HUD" 0

echo "SPINE standalone services stopped."
