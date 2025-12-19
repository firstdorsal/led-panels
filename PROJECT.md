# RS-485 LED Panel System - Technische Spezifikation

## Projektübersicht

Ein System bestehend aus einem **Sender Hub** und **5 Panel Receivern**, die über RS-485 kommunizieren. Jedes Panel steuert WS2812B LED-Strips und hat einen ADXL345 Beschleunigungssensor.

---

## Hardware-Architektur

```
                    ┌─────────────┐
                    │   24V PSU   │
                    │   200W      │
                    └──────┬──────┘
                           │
                    ┌──────▼──────┐
                    │ SENDER HUB  │
                    │   (Pico)    │
                    └──────┬──────┘
                           │
          ┌────────┬───────┼───────┬────────┐
          │        │       │       │        │
       ┌──▼──┐  ┌──▼──┐ ┌──▼──┐ ┌──▼──┐ ┌──▼──┐
       │ P1  │  │ P2  │ │ P3  │ │ P4  │ │ P5  │
       └─────┘  └─────┘ └─────┘ └─────┘ └─────┘
       Panel Receivers (jeweils mit Pico)
```

---

## Kabel-Belegung (4-Draht, LIYCY 4×0.75mm²)

| Pin | Funktion | Beschreibung    |
| --- | -------- | --------------- |
| 1   | +24V     | Stromversorgung |
| 2   | GND      | Masse           |
| 3   | RS-485 A | Datenleitung +  |
| 4   | RS-485 B | Datenleitung -  |

---

## Sender Hub

### Komponenten

-   U1: Raspberry Pi Pico
-   U2: MAX485 Modul
-   J11: XL4015 DC-DC Wandler (24V → 5V)
-   J1-J5: Panel-Ausgänge (4-Pin)
-   J6: 24V Eingang (2-Pin)
-   C1: 100nF (MAX485 Entkopplung)
-   C2: 100µF (Pico Stromglättung)
-   R1: 120Ω (RS-485 Terminierung)

### GPIO-Belegung Sender

| GPIO | Pin | Funktion     | Verbindung       |
| ---- | --- | ------------ | ---------------- |
| GP0  | 1   | UART TX      | → MAX485 DI      |
| GP1  | 2   | UART RX      | ← MAX485 RO      |
| GP2  | 4   | RS-485 DE/RE | → MAX485 DE + RE |

### RS-485 Steuerung (Sender)

```python
# DE/RE Pin Steuerung
# HIGH (1) = Senden aktiviert
# LOW (0)  = Empfangen aktiviert

import machine

TX_PIN = 0
RX_PIN = 1
DE_RE_PIN = 2

uart = machine.UART(0, baudrate=115200, tx=machine.Pin(TX_PIN), rx=machine.Pin(RX_PIN))
de_re = machine.Pin(DE_RE_PIN, machine.Pin.OUT)

def send_data(data):
    de_re.value(1)  # Senden aktivieren
    uart.write(data)
    # Warten bis gesendet
    import time
    time.sleep_us(len(data) * 100)  # ~100µs pro Byte bei 115200 baud
    de_re.value(0)  # Zurück auf Empfangen

def receive_data():
    de_re.value(0)  # Empfangen aktivieren
    return uart.read()
```

---

## Panel Receiver

### Komponenten

-   U2: Raspberry Pi Pico
-   U1: MAX485 Modul
-   U3: 74HCT125 (Level Shifter 3.3V → 5V)
-   J1: Eingang vom Hub (4-Pin)
-   J2: XL4015 DC-DC Wandler (24V → 5V)
-   J3: LED-Ausgang Kette 1 (3-Pin: Data, 5V, GND)
-   J5: LED-Ausgang Kette 2 (3-Pin: Data, 5V, GND)
-   J4: ADXL345 Sensor (8-Pin)
-   R1, R2: 4.7kΩ (I2C Pull-ups)
-   R3, R4: 330Ω (LED Daten-Schutz)
-   R5: 120Ω (RS-485 Terminierung)
-   C1: 100nF (74HCT125 Entkopplung)
-   C2: 1000µF (LED Stromglättung)

### GPIO-Belegung Receiver

| GPIO | Pin | Funktion     | Verbindung                        |
| ---- | --- | ------------ | --------------------------------- |
| GP0  | 1   | UART TX      | → MAX485 DI                       |
| GP1  | 2   | UART RX      | ← MAX485 RO                       |
| GP2  | 4   | RS-485 DE/RE | → MAX485 DE + RE                  |
| GP4  | 6   | I2C SDA      | → ADXL345 SDA (mit 4.7kΩ Pull-up) |
| GP5  | 7   | I2C SCL      | → ADXL345 SCL (mit 4.7kΩ Pull-up) |
| GP6  | 9   | Interrupt    | ← ADXL345 INT1                    |
| GP16 | 21  | LED Data 1   | → 74HCT125 → J5.1 (Kette 2)       |
| GP17 | 22  | LED Data 2   | → 74HCT125 → J3.1 (Kette 1)       |

### LED-Ausgänge

```
GP16 → 74HCT125 Pin 2 → Pin 3 → 330Ω → J5.1 (LED Kette 2)
GP17 → 74HCT125 Pin 5 → Pin 6 → 330Ω → J3.1 (LED Kette 1)
```

**Hinweis:** GP16 geht zu Kette 2, GP17 zu Kette 1 (leicht vertauscht im Layout)

### LED-Connector Belegung (J3, J5)

| Pin | Funktion          |
| --- | ----------------- |
| 1   | Data (zu LED DIN) |
| 2   | +5V               |
| 3   | GND               |

---

## ADXL345 Beschleunigungssensor

### Anschluss (J4, 8-Pin Header)

| Pin | Name | Verbindung         |
| --- | ---- | ------------------ |
| 1   | GND  | GND                |
| 2   | VCC  | 3.3V               |
| 3   | CS   | 3.3V (I2C Modus)   |
| 4   | INT1 | GP6                |
| 5   | INT2 | nicht verbunden    |
| 6   | SDO  | GND (Adresse 0x53) |
| 7   | SDA  | GP4                |
| 8   | SCL  | GP5                |

### I2C Konfiguration

```python
import machine

I2C_SDA = 4
I2C_SCL = 5
ADXL345_ADDR = 0x53
INT1_PIN = 6

i2c = machine.I2C(0, sda=machine.Pin(I2C_SDA), scl=machine.Pin(I2C_SCL), freq=400000)

# Interrupt Pin
int1 = machine.Pin(INT1_PIN, machine.Pin.IN)
```

### ADXL345 Register (wichtigste)

| Register    | Adresse   | Beschreibung                 |
| ----------- | --------- | ---------------------------- |
| DEVID       | 0x00      | Device ID (sollte 0xE5 sein) |
| POWER_CTL   | 0x2D      | Power Control                |
| DATA_FORMAT | 0x31      | Datenformat                  |
| DATAX0/X1   | 0x32/0x33 | X-Achse Daten                |
| DATAY0/Y1   | 0x34/0x35 | Y-Achse Daten                |
| DATAZ0/Z1   | 0x36/0x37 | Z-Achse Daten                |
| INT_ENABLE  | 0x2E      | Interrupt aktivieren         |
| INT_MAP     | 0x2F      | Interrupt Mapping            |
| TAP_THRESH  | 0x1D      | Tap Schwellwert              |
| TAP_DUR     | 0x21      | Tap Dauer                    |

---

## WS2812B LED-Strips

### Spezifikationen

-   Betriebsspannung: 5V
-   Datenprotokoll: Proprietär (800kHz)
-   Farbreihenfolge: GRB (typisch)
-   Strom pro LED: max 60mA (weiß, volle Helligkeit)

### Anschluss

```
Controller → 74HCT125 → 330Ω → LED Strip DIN
                              → VCC (+5V)
                              → GND
```

**Wichtig:** Pfeile auf LED-Strip zeigen Datenrichtung. Anschluss immer an **DIN** Seite!

### MicroPython Beispiel

```python
import machine
import neopixel

LED_PIN_1 = 16  # Kette 2
LED_PIN_2 = 17  # Kette 1
NUM_LEDS = 60   # Anzahl LEDs pro Kette

# NeoPixel initialisieren
strip1 = neopixel.NeoPixel(machine.Pin(LED_PIN_1), NUM_LEDS)
strip2 = neopixel.NeoPixel(machine.Pin(LED_PIN_2), NUM_LEDS)

# LED setzen (Index, (R, G, B))
strip1[0] = (255, 0, 0)  # Erste LED rot
strip1.write()           # Daten senden

# Alle LEDs setzen
def fill(strip, color):
    for i in range(len(strip)):
        strip[i] = color
    strip.write()

fill(strip1, (0, 255, 0))  # Alle grün
```

---

## RS-485 Protokoll-Vorschlag

### Frame-Format

```
| START | ADDR | CMD | LEN | DATA... | CRC |
|   1   |  1   |  1  |  1  |  0-252  |  2  |
```

| Feld  | Bytes | Beschreibung                              |
| ----- | ----- | ----------------------------------------- |
| START | 1     | Start-Byte (0xAA)                         |
| ADDR  | 1     | Panel-Adresse (0x01-0x05, 0xFF=Broadcast) |
| CMD   | 1     | Befehl                                    |
| LEN   | 1     | Länge der Daten                           |
| DATA  | 0-252 | Nutzdaten                                 |
| CRC   | 2     | CRC-16 Prüfsumme                          |

### Befehle

| CMD  | Name        | Beschreibung                          |
| ---- | ----------- | ------------------------------------- |
| 0x01 | SET_COLOR   | Farbe setzen (R, G, B)                |
| 0x02 | SET_LED     | Einzelne LED setzen (Index, R, G, B)  |
| 0x03 | SET_RANGE   | Bereich setzen (Start, Ende, R, G, B) |
| 0x04 | SET_PATTERN | Muster setzen                         |
| 0x10 | GET_ACCEL   | Beschleunigung abfragen               |
| 0x11 | GET_TAP     | Tap-Status abfragen                   |
| 0x20 | SET_ADDR    | Adresse setzen                        |
| 0xF0 | PING        | Verbindungstest                       |
| 0xF1 | ACK         | Bestätigung                           |

### Beispiel-Implementierung

```python
import struct

START_BYTE = 0xAA
BROADCAST = 0xFF

def calc_crc16(data):
    crc = 0xFFFF
    for byte in data:
        crc ^= byte
        for _ in range(8):
            if crc & 1:
                crc = (crc >> 1) ^ 0xA001
            else:
                crc >>= 1
    return crc

def build_frame(addr, cmd, data=b''):
    frame = bytes([START_BYTE, addr, cmd, len(data)]) + data
    crc = calc_crc16(frame)
    return frame + struct.pack('<H', crc)

def parse_frame(frame):
    if len(frame) < 6 or frame[0] != START_BYTE:
        return None

    addr = frame[1]
    cmd = frame[2]
    length = frame[3]

    if len(frame) < 4 + length + 2:
        return None

    data = frame[4:4+length]
    crc_received = struct.unpack('<H', frame[4+length:6+length])[0]
    crc_calc = calc_crc16(frame[:4+length])

    if crc_received != crc_calc:
        return None

    return {'addr': addr, 'cmd': cmd, 'data': data}
```

---

## Software-Adressierung

Jedes Panel speichert seine Adresse im Flash. Beim ersten Start oder auf Befehl kann eine neue Adresse vergeben werden.

```python
import json

CONFIG_FILE = 'config.json'

def load_config():
    try:
        with open(CONFIG_FILE, 'r') as f:
            return json.load(f)
    except:
        return {'address': 0x01}

def save_config(config):
    with open(CONFIG_FILE, 'w') as f:
        json.dump(config, f)

config = load_config()
MY_ADDRESS = config['address']
```

---

## Stromversorgung

### Übersicht

| Komponente            | Spannung  | Max. Strom   |
| --------------------- | --------- | ------------ |
| Netzteil              | 24V       | 8.33A (200W) |
| DC-DC pro Panel       | 24V → 5V  | ~3A          |
| Pico                  | 5V (VSYS) | ~100mA       |
| MAX485                | 5V        | ~10mA        |
| 74HCT125              | 5V        | ~10mA        |
| ADXL345               | 3.3V      | ~0.1mA       |
| LEDs (60 Stück, weiß) | 5V        | ~3.6A max    |

### Netzteil-Berechnung

5 Panels × (100mA Elektronik + 2A LEDs realistisch) = **~10.5A bei 5V**

Bei 85% DC-DC Effizienz: 10.5A × 5V / 0.85 / 24V = **~2.6A bei 24V**

200W Netzteil (8.33A @ 24V) ist ausreichend mit Reserve.

---

## Dateien

-   Schaltpläne: KiCad Projekt
-   Transcript: `/mnt/transcripts/2025-12-06-16-09-37-rs485-led-panel-pcb-design-kicad.txt`

---

## Nächste Schritte

1. [ ] Sender Hub Code: UART + RS-485 Steuerung
2. [ ] Receiver Code: UART + RS-485 + LED-Steuerung
3. [ ] ADXL345 Treiber: I2C Kommunikation
4. [ ] Protokoll: Frame-Handling implementieren
5. [ ] Adressierung: Config-System
6. [ ] Patterns: LED-Animationen
7. [ ] Interaktion: Tap/Shake Erkennung
