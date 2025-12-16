#!/usr/bin/env bash
set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
FIRMWARE="$SCRIPT_DIR/.pio/build/pico/firmware.uf2"
SERIAL_PORT="${1:-/dev/ttyACM0}"
BOOTLOADER_LABEL="RPI-RP2"

echo "=== Building firmware ==="
pio run

echo "=== Sending REBOOT command to $SERIAL_PORT ==="
if [ -e "$SERIAL_PORT" ]; then
    # Try multiple times to get the serial port
    REBOOT_SENT=false
    for attempt in {1..5}; do
        # Kill any processes using the serial port
        if command -v fuser &> /dev/null; then
            fuser -k "$SERIAL_PORT" 2>/dev/null || true
            sleep 0.5
        fi
        # Try to open port, configure, send reboot, close - all in one go
        if exec 3<>"$SERIAL_PORT" 2>/dev/null; then
            stty -F "$SERIAL_PORT" 115200 raw -echo 2>/dev/null || true
            printf 'REBOOT\r\n' >&3
            exec 3>&-
            REBOOT_SENT=true
            echo "Reboot command sent (attempt $attempt)"
            break
        else
            echo "Attempt $attempt: Port busy, retrying..."
            sleep 1
        fi
    done
    if [ "$REBOOT_SENT" = "false" ]; then
        echo "WARNING: Could not send reboot command. Put device in bootloader mode manually."
    fi
else
    echo "Serial port $SERIAL_PORT not found. Is the device connected?"
    echo "Put the device in bootloader mode manually (hold BOOTSEL and plug in USB)"
fi

echo "=== Waiting for bootloader drive ==="
for i in {1..30}; do
    if [ -e "/dev/disk/by-label/$BOOTLOADER_LABEL" ]; then
        echo "Bootloader drive detected!"
        break
    fi
    echo -n "."
    sleep 0.5
done
echo

if [ ! -e "/dev/disk/by-label/$BOOTLOADER_LABEL" ]; then
    echo "ERROR: Bootloader drive not found after 15 seconds"
    echo "Please put the device in bootloader mode manually"
    exit 1
fi

echo "=== Mounting bootloader drive ==="
MOUNT_OUTPUT=$(udisksctl mount -b "/dev/disk/by-label/$BOOTLOADER_LABEL" 2>&1) || true
MOUNT_PATH=$(echo "$MOUNT_OUTPUT" | grep -oP 'at \K/[^\s]+' || udisksctl info -b "/dev/disk/by-label/$BOOTLOADER_LABEL" | grep MountPoints | awk '{print $2}')

if [ -z "$MOUNT_PATH" ] || [ ! -d "$MOUNT_PATH" ]; then
    echo "ERROR: Failed to determine mount path"
    exit 1
fi

echo "=== Copying firmware to $MOUNT_PATH ==="
cp "$FIRMWARE" "$MOUNT_PATH/"

echo "=== Waiting for device to reboot ==="
sleep 2

echo "=== Done! Firmware flashed successfully ==="
