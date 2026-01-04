# Panels Project

## Board IDs (for flashing correct device)
- **Sender Hub**: `50445059387E441C`
- **Receiver ID=5 (20x5)**: `504450593062F01C`

## RS-485 Panel System
- Sender Hub forwards binary packets from USB to RS-485 bus
- Panel Receivers listen on RS-485 and control LEDs
- Binary protocol: `[SYNC 0xAA][LEN(2)][CMD][PANEL_ID][PARAMS...][CRC8]`
- Baud rate: 115200

### Hardware Fix Required
- Some MAX485 modules have pull-up resistors on DE/RE pins to 5V
- The Pico's 3.3V GPIO can't overcome this pull-up
- **Fix:** Add 1kΩ resistor from GPIO2 to GND on sender hub
- This allows the Pico to pull DE/RE LOW for receive mode

## Hardware Setup
- Raspberry Pi Pico (RP2040)
- 100 WS2811 LEDs (10x10 grid - Hoibe layout)
- 3.3V from Pico stepped up to 5V for LED data signal
- External 5V PSU for LED power (sufficient for 100 LEDs)
- LED_PIN = GPIO 2

## Firmware (pico-firmware-pio)
- PlatformIO with Arduino framework
- Adafruit NeoPixel library
- **Use NEO_KHZ400** (400kHz works better than 800kHz - 800kHz increases flickering)
- Serial protocol at 115200 baud
- Commands: PING, COUNT, DEBUG, SET, FILL, CLEAR, SHOW, STATS, REBOOT
- `noInterrupts()`/`interrupts()` around `strip.show()` for timing protection
- Flash with: `cd pico-firmware-pio && ./flash.sh`

## Rust Client (panels-client)
- `lib.rs` handles serial communication and panel abstraction
- `send_command()` skips lines starting with "DBG:" for debug mode compatibility
- Layout mappings: HOIBE_LAYOUT (10x10), SANGRIA_LAYOUT (5x20)

## Flicker Investigation Status

### Tried and Ruled Out:
1. **Firmware timing** - Debug output shows rock-solid timing:
   - `strip.show()` consistently ~5821us at 400kHz
   - Frame intervals consistent at ~23ms
   - No timing glitches detected

2. **800kHz mode** - Made flickering WORSE, reverted to 400kHz

3. **Brightness limiting** - Tested 50% brightness, didn't conclusively help

### Current Status:
- Flicker occurs intermittently during breathing animation
- Firmware timing is NOT the cause (verified with debug output)
- Root cause still unknown

### Tools Created:
- `examples/debug_breathe.rs` - Shows timing info from firmware
- `examples/flicker_detect.rs` - Press SPACE when you see flicker to log timestamp/brightness

### Flicker Detection Results:
```
FLICKER @ 18.303s frame=803 brightness=69
FLICKER @ 20.035s frame=879 brightness=134
FLICKER @ 33.274s frame=1459 brightness=243
FLICKER @ 43.065s frame=1888 brightness=0
FLICKER @ 51.122s frame=2241 brightness=2
FLICKER @ 55.893s frame=2450 brightness=106
FLICKER @ 58.543s frame=2566 brightness=31
FLICKER @ 59.249s frame=2597 brightness=9
```

**Analysis**: Flicker occurs at random brightness levels (0-243), no correlation with brightness.
This rules out power issues. Points to **signal integrity** - occasional bit errors.

### Additional Observation:
- Whole panel goes dark (not individual LEDs)
- Flicker duration varies
- This indicates data line glitch at start of chain, not individual LED issue

### Root Cause Found:
Using **PEMENOL bidirectional MOSFET level shifter** - these are too slow for WS2811!
- Designed for I2C (slow), not fast single-wire protocols
- MOSFET + pull-up resistor = sluggish rise/fall times
- Corrupts WS2811 timing causing random dropouts

### Fix:
- 3.3V direct does NOT work (WS2811 needs 5V logic)
- **Solution**: Replace MOSFET shifter with **74HCT245** or **74AHCT125**
  - These accept 3.3V as valid "high" input
  - Output clean 5V at high speed
  - Standard fix for WS2811 level shifting
