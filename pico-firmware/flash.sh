#!/usr/bin/env bash
set -e

cd "$(dirname "$0")"

echo "Building firmware..."
cargo build --release

echo "Converting to UF2..."
elf2uf2-rs target/thumbv6m-none-eabi/release/pico-firmware target/pico-firmware.uf2

# Try to reboot into bootloader via serial
if [ -e /dev/ttyACM0 ]; then
    echo "Sending REBOOT command..."
    echo "REBOOT" > /dev/ttyACM0 || true
    sleep 2
fi

echo "Flashing..."
picotool load -v -x target/pico-firmware.uf2

echo "Done!"
