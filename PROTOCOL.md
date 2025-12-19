# RS-485 Panel Communication Protocol

## Overview

This protocol defines communication between a Sender Hub and multiple Panel Receivers over RS-485.

- **Baud rate**: 115200
- **Format**: ASCII text commands terminated by newline (`\n`)
- **Addressing**: Each receiver has a unique ID (1-255), ID 0 = broadcast to all

## Physical Layer

- RS-485 half-duplex bus
- Sender controls bus direction (sends commands, receives responses)
- Receivers listen and only respond when addressed

## Frame Format

```
[ADDR] [COMMAND] [PARAMS...]\n
```

- `ADDR`: 1-byte panel ID (0 = broadcast, no response expected)
- `COMMAND`: ASCII command name
- `PARAMS`: Space-separated parameters

## Response Format

```
[ADDR] OK [DATA...]\n
[ADDR] ERR [MESSAGE]\n
```

## Commands

### Identity & Status

| Command | Parameters | Response | Description |
|---------|------------|----------|-------------|
| `PING` | - | `PONG` | Check if panel is alive |
| `ID?` | - | `ID [id]` | Get panel ID |
| `ID` | `[new_id]` | `OK` | Set panel ID (stored in flash) |
| `INFO?` | - | `INFO [width] [height] [orientation]` | Get panel info |

### Orientation (from accelerometer)

| Orientation | Value | Description |
|-------------|-------|-------------|
| UP | 0 | Normal orientation |
| RIGHT | 1 | Rotated 90° CW |
| DOWN | 2 | Rotated 180° |
| LEFT | 3 | Rotated 90° CCW |
| FACE_UP | 4 | Lying flat, LEDs up |
| FACE_DOWN | 5 | Lying flat, LEDs down |

The receiver uses orientation to determine effective width/height:
- UP/DOWN: width=10, height=10
- LEFT/RIGHT: width=10, height=10 (rotated)

### LED Control

| Command | Parameters | Response | Description |
|---------|------------|----------|-------------|
| `PIXEL` | `[x] [y] [r] [g] [b]` | `OK` | Set pixel at (x,y) to RGB |
| `FILL` | `[r] [g] [b]` | `OK` | Fill entire panel with color |
| `CLEAR` | - | `OK` | Clear panel (all black) |
| `SHOW` | - | `OK` | Update display |
| `BRIGHT` | `[0-255]` | `OK` | Set brightness |

### Batch Operations (for efficiency)

| Command | Parameters | Response | Description |
|---------|------------|----------|-------------|
| `ROW` | `[y] [r] [g] [b]` | `OK` | Fill entire row |
| `COL` | `[x] [r] [g] [b]` | `OK` | Fill entire column |
| `RECT` | `[x] [y] [w] [h] [r] [g] [b]` | `OK` | Fill rectangle |

### Binary Data Transfer

For efficient full-frame updates, binary mode transfers raw pixel data.

#### Frame Command

```
[ADDR] FRAME [flags]\n
[binary header + pixel data + CRC]
```

**Flags** (bitfield):
- Bit 0: `AUTO_SHOW` - automatically call SHOW after frame received
- Bit 1: `COMPRESSED` - data is RLE compressed (future)
- Bit 2-7: Reserved

#### Binary Packet Structure

```
+--------+--------+--------+------------------+--------+--------+
| SYNC   | LEN_H  | LEN_L  | PIXEL DATA       | CRC_H  | CRC_L  |
| 0xAA   | 1 byte | 1 byte | LEN bytes        | 1 byte | 1 byte |
+--------+--------+--------+------------------+--------+--------+
```

- **SYNC**: Magic byte `0xAA` to mark start of binary data
- **LEN_H, LEN_L**: 16-bit big-endian length of pixel data (max 65535)
- **PIXEL DATA**: Raw RGB bytes in row-major order
- **CRC_H, CRC_L**: CRC-16-CCITT of pixel data only

#### Pixel Data Format

Pixels are sent in **row-major order** (left-to-right, top-to-bottom):

```
Pixel (0,0) R G B | Pixel (1,0) R G B | ... | Pixel (9,0) R G B |
Pixel (0,1) R G B | Pixel (1,1) R G B | ... | Pixel (9,1) R G B |
...
Pixel (0,9) R G B | Pixel (1,9) R G B | ... | Pixel (9,9) R G B |
```

For a 10x10 panel: 100 pixels × 3 bytes = **300 bytes**

#### CRC-16-CCITT

- Polynomial: 0x1021
- Initial value: 0xFFFF
- No final XOR

```c
uint16_t crc16_ccitt(const uint8_t *data, size_t len) {
    uint16_t crc = 0xFFFF;
    for (size_t i = 0; i < len; i++) {
        crc ^= (uint16_t)data[i] << 8;
        for (int j = 0; j < 8; j++) {
            if (crc & 0x8000)
                crc = (crc << 1) ^ 0x1021;
            else
                crc <<= 1;
        }
    }
    return crc;
}
```

#### Response

```
[ADDR] OK\n           # Success
[ADDR] ERR CRC\n      # CRC mismatch
[ADDR] ERR TIMEOUT\n  # Binary data not received in time
[ADDR] ERR SIZE\n     # Length doesn't match expected frame size
```

#### Timing

- After sending `FRAME` command, sender must begin binary data within **10ms**
- Receiver times out if binary data not complete within **100ms**
- Minimum inter-byte gap: none (stream continuously)

#### Example: Full Frame Update

```
# Sender initiates frame transfer with auto-show
> 1 FRAME 1\n

# Sender immediately sends binary packet:
# SYNC=0xAA, LEN=300 (0x012C), 300 bytes RGB data, CRC16
> [0xAA] [0x01] [0x2C] [R0 G0 B0 R1 G1 B1 ... R99 G99 B99] [CRC_H] [CRC_L]

# Receiver responds
< 1 OK
```

#### Broadcast Frame

For synchronized updates across all panels:

```
> 0 FRAME 1\n
> [binary data...]
# No response (broadcast)
```

Each panel applies the same frame data. For different content per panel,
send individual addressed frames.

#### Partial Frame Update (Future)

```
[ADDR] FRAMEAT [x] [y] [w] [h] [flags]\n
[binary header + pixel data + CRC]
```

Updates only a rectangular region. Pixel count = w × h.

## Receiver Implementation Details

### LED Layout

The panel is 10x10 pixels with two LED chains of 50 LEDs each:
- Chain 1 (GP17): Physical LEDs 0-49
- Chain 2 (GP16): Physical LEDs 0-49

The receiver stores a layout mapping table (based on HOIBE_LAYOUT):

```c
// HOIBE_LAYOUT: maps (x,y) to LED index (0-99)
const uint8_t LAYOUT[10][10] = {
    {9, 10, 25, 26, 27, 28, 29, 30, 31, 32},
    {8, 11, 24, 93, 92, 79, 78, 65, 64, 33},
    {7, 12, 23, 94, 91, 80, 77, 66, 63, 34},
    {6, 13, 22, 95, 90, 81, 76, 67, 62, 35},
    {5, 14, 21, 96, 89, 82, 75, 68, 61, 36},
    {4, 15, 20, 97, 88, 83, 74, 69, 60, 37},
    {3, 16, 19, 98, 87, 84, 73, 70, 59, 38},
    {2, 17, 18, 99, 86, 85, 72, 71, 58, 39},
    {1, 50, 51, 52, 53, 54, 55, 56, 57, 40},
    {0, 49, 48, 47, 46, 45, 44, 43, 42, 41},
};
```

The receiver splits this into two chains:
- If LED index < 50: Chain 1, physical index = LED index
- If LED index >= 50: Chain 2, physical index = LED index - 50

### Orientation Adjustment

When the accelerometer detects rotation, the receiver transforms coordinates:
- Sender always uses (0,0) = top-left
- Receiver rotates internally based on physical orientation

## Example Communication

```
# Sender asks for panel info
> 1 INFO?
< 1 OK 10 10 0

# Sender sets pixel at (5,3) to red
> 1 PIXEL 5 3 255 0 0
< 1 OK

# Sender updates display
> 1 SHOW
< 1 OK

# Broadcast fill (no response)
> 0 FILL 0 0 255
> 0 SHOW
```

## Hardware Pins (Receiver)

| Function | GPIO | Description |
|----------|------|-------------|
| RS-485 TX | GP0 | UART TX → MAX485 DI |
| RS-485 RX | GP1 | UART RX ← MAX485 RO |
| RS-485 DE/RE | GP2 | Direction control |
| LED Chain 1 | GP17 | → 74HCT125 → LEDs |
| LED Chain 2 | GP16 | → 74HCT125 → LEDs |
| I2C SDA | GP4 | ADXL345 accelerometer |
| I2C SCL | GP5 | ADXL345 accelerometer |

## Future Extensions

- Binary frame transfer for video
- Panel chaining (receiver relays to next panel)
- Animation commands (fade, scroll)
- Sensor data reporting (temperature, etc.)
- OTA firmware updates
