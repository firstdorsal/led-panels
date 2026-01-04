#!/usr/bin/env bash
# Flash a specific Pico board by its serial ID
# Usage: ./flash.sh <project> [board_id]
# Example: ./flash.sh sender-hub
# Example: ./flash.sh panel-receiver 504450593062F01C

set -e

# Known board IDs
declare -A KNOWN_BOARDS=(
    ["50445059387E441C"]="sender-hub"
    ["504450593062F01C"]="panel-receiver"
)

PROJECT="$1"
TARGET_ID="$2"

if [ -z "$PROJECT" ]; then
    echo "Usage: $0 <project> [board_id]"
    echo ""
    echo "Projects: sender-hub, panel-receiver"
    echo ""
    echo "Known boards:"
    for id in "${!KNOWN_BOARDS[@]}"; do
        echo "  $id = ${KNOWN_BOARDS[$id]}"
    done
    echo ""
    echo "Connected Picos:"
    for dev in /dev/ttyACM*; do
        [ -e "$dev" ] || continue
        serial=$(udevadm info -q property --name="$dev" 2>/dev/null | grep "ID_SERIAL_SHORT=" | cut -d= -f2)
        if [ -n "$serial" ]; then
            name="${KNOWN_BOARDS[$serial]:-unknown}"
            echo "  $dev: $serial ($name)"
        fi
    done
    exit 1
fi

# Find connected Picos
find_pico_by_id() {
    local target="$1"
    for dev in /dev/ttyACM*; do
        [ -e "$dev" ] || continue
        serial=$(udevadm info -q property --name="$dev" 2>/dev/null | grep "ID_SERIAL_SHORT=" | cut -d= -f2)
        if [ "$serial" = "$target" ]; then
            echo "$dev"
            return 0
        fi
    done
    return 1
}

# Auto-detect board ID from project name if not specified
if [ -z "$TARGET_ID" ]; then
    for id in "${!KNOWN_BOARDS[@]}"; do
        if [ "${KNOWN_BOARDS[$id]}" = "$PROJECT" ]; then
            TARGET_ID="$id"
            break
        fi
    done
fi

if [ -z "$TARGET_ID" ]; then
    echo "Error: Could not determine target board ID for project '$PROJECT'"
    echo "Please specify board ID explicitly or add it to KNOWN_BOARDS"
    exit 1
fi

echo "Looking for board: $TARGET_ID"

DEV=$(find_pico_by_id "$TARGET_ID")
if [ -z "$DEV" ]; then
    echo "Error: Board $TARGET_ID not found"
    echo ""
    echo "Connected Picos:"
    for dev in /dev/ttyACM*; do
        [ -e "$dev" ] || continue
        serial=$(udevadm info -q property --name="$dev" 2>/dev/null | grep "ID_SERIAL_SHORT=" | cut -d= -f2)
        if [ -n "$serial" ]; then
            name="${KNOWN_BOARDS[$serial]:-unknown}"
            echo "  $dev: $serial ($name)"
        fi
    done
    exit 1
fi

echo "Found at: $DEV"
echo "Flashing $PROJECT..."

cd "/home/paul/projects/panels/$PROJECT"
pio run -t upload --upload-port "$DEV"

echo ""
echo "Done! You can monitor with:"
echo "  pio device monitor -b 115200 -p $DEV --echo"
