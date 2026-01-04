#include <Arduino.h>
#include <Adafruit_NeoPixel.h>
#include <EEPROM.h>
#include <Wire.h>
#include <tusb.h>
#include <pico/unique_id.h>

// Panel Receiver - Binary Protocol
// RS-485: GP0=TX, GP1=RX, GP2=DE/RE
// LEDs: GP16=Chain2, GP17=Chain1
// I2C: GP4=SDA, GP5=SCL (ADXL345)

#define TX_PIN 0
#define RX_PIN 1
#define DE_RE_PIN 2
#define ONBOARD_LED 25

#define LED_PIN_1 17
#define LED_PIN_2 16
#define LEDS_PER_CHAIN 50

#define I2C_SDA 4
#define I2C_SCL 5
#define ADXL345_ADDR 0x53

#define EEPROM_ADDR_ID 0
#define EEPROM_ADDR_TYPE 1
#define DEFAULT_ID 1

// Panel types
#define PANEL_10x10 0
#define PANEL_20x5  1

// Protocol constants
#define SYNC_BYTE     0xAA
#define MAX_PACKET    320

#define CMD_PING      0x01
#define CMD_FILL      0x02
#define CMD_CLEAR     0x03
#define CMD_SHOW      0x04
#define CMD_BRIGHT    0x05
#define CMD_PIXEL     0x06
#define CMD_ROW       0x07
#define CMD_COL       0x08
#define CMD_RECT      0x09
#define CMD_FRAME     0x0A
#define CMD_FRAME_RLE 0x0B
#define CMD_INFO      0x10
#define CMD_ID_SET    0x11
#define CMD_ID_GET    0x12

// LED layout for 10x10 panel
const uint8_t LAYOUT_10x10[10][10] = {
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

// LED layout for 20x5 panel
const uint8_t LAYOUT_20x5[5][20] = {
    {0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19},
    {49, 48, 47, 46, 45, 44, 43, 42, 41, 40, 39, 38, 37, 36, 35, 32, 31, 28, 27, 20},
    {50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 34, 33, 30, 29, 26, 21},
    {99, 96, 95, 92, 91, 88, 87, 84, 83, 80, 79, 76, 75, 64, 65, 66, 67, 68, 25, 22},
    {98, 97, 94, 93, 90, 89, 86, 85, 82, 81, 78, 77, 74, 73, 72, 71, 70, 69, 24, 23},
};

Adafruit_NeoPixel strip1(LEDS_PER_CHAIN, LED_PIN_1, NEO_RGB + NEO_KHZ800);
Adafruit_NeoPixel strip2(LEDS_PER_CHAIN, LED_PIN_2, NEO_RGB + NEO_KHZ800);

uint8_t panelId = DEFAULT_ID;
uint8_t panelType = PANEL_10x10;
uint8_t brightness = 50;
uint8_t orientation = 0;
bool accelAvailable = false;

// Panel dimensions based on type
uint8_t panelWidth() { return (panelType == PANEL_20x5) ? 20 : 10; }
uint8_t panelHeight() { return (panelType == PANEL_20x5) ? 5 : 10; }

// Receive state
uint8_t rxBuffer[MAX_PACKET];
uint16_t rxLen = 0;
bool receiving = false;
unsigned long rxStartTime = 0;

// Activity LED
unsigned long lastActivityBlink = 0;
int activityBlinkCount = 0;
unsigned long lastHeartbeat = 0;
unsigned long lastOrientationUpdate = 0;

// CRC-8 (polynomial 0x07)
uint8_t crc8(const uint8_t* data, size_t len) {
    uint8_t crc = 0x00;
    for (size_t i = 0; i < len; i++) {
        crc ^= data[i];
        for (int j = 0; j < 8; j++) {
            if (crc & 0x80) crc = (crc << 1) ^ 0x07;
            else crc <<= 1;
        }
    }
    return crc;
}

// ADXL345
void writeAccelReg(uint8_t reg, uint8_t value) {
    Wire.beginTransmission(ADXL345_ADDR);
    Wire.write(reg);
    Wire.write(value);
    Wire.endTransmission();
}

bool initAccel() {
    Wire.setSDA(I2C_SDA);
    Wire.setSCL(I2C_SCL);
    Wire.begin();
    Wire.beginTransmission(ADXL345_ADDR);
    Wire.write(0x00);
    if (Wire.endTransmission() != 0) return false;
    Wire.requestFrom(ADXL345_ADDR, 1);
    if (Wire.available() && Wire.read() == 0xE5) {
        writeAccelReg(0x31, 0x08);
        writeAccelReg(0x2C, 0x0A);
        writeAccelReg(0x2D, 0x08);
        return true;
    }
    return false;
}

void updateOrientation() {
    if (!accelAvailable) return;
    Wire.beginTransmission(ADXL345_ADDR);
    Wire.write(0x32);
    Wire.endTransmission();
    Wire.requestFrom(ADXL345_ADDR, 6);
    if (Wire.available() < 6) return;
    int16_t x = Wire.read() | (Wire.read() << 8);
    int16_t y = Wire.read() | (Wire.read() << 8);
    Wire.read(); Wire.read(); // z
    int16_t absX = abs(x), absY = abs(y);
    if (absY > absX) orientation = (y > 0) ? 1 : 3;
    else orientation = (x > 0) ? 2 : 0;
}

void loadSettings() {
    EEPROM.begin(256);
    uint8_t id = EEPROM.read(EEPROM_ADDR_ID);
    if (id > 0 && id < 255) panelId = id;
    uint8_t type = EEPROM.read(EEPROM_ADDR_TYPE);
    if (type <= PANEL_20x5) panelType = type;
}

void saveSettings() {
    EEPROM.write(EEPROM_ADDR_ID, panelId);
    EEPROM.write(EEPROM_ADDR_TYPE, panelType);
    EEPROM.commit();
}

void setLed(uint8_t index, uint8_t r, uint8_t g, uint8_t b) {
    if (index < 50) strip1.setPixelColor(index, strip1.Color(r, g, b));
    else if (index < 100) strip2.setPixelColor(index - 50, strip2.Color(r, g, b));
}

void setPixelXY(uint8_t x, uint8_t y, uint8_t r, uint8_t g, uint8_t b) {
    uint8_t w = panelWidth();
    uint8_t h = panelHeight();
    if (x >= w || y >= h) return;

    uint8_t tx, ty;
    if (panelType == PANEL_20x5) {
        // 20x5 orientation (only 0 and 2 make sense for wide panel)
        switch (orientation) {
            case 2: tx = w - 1 - x; ty = h - 1 - y; break;
            default: tx = x; ty = y; break;
        }
        setLed(LAYOUT_20x5[ty][tx], r, g, b);
    } else {
        // 10x10 orientation
        switch (orientation) {
            case 1: tx = 9 - y; ty = x; break;
            case 2: tx = 9 - x; ty = 9 - y; break;
            case 3: tx = y; ty = 9 - x; break;
            default: tx = x; ty = y; break;
        }
        setLed(LAYOUT_10x10[ty][tx], r, g, b);
    }
}

void fillAll(uint8_t r, uint8_t g, uint8_t b) {
    uint32_t c = strip1.Color(r, g, b);
    strip1.fill(c);
    strip2.fill(c);
}

void clearAll() { strip1.clear(); strip2.clear(); }

void showAll() {
    noInterrupts();
    strip1.show();
    strip2.show();
    interrupts();
}

void setBrightness(uint8_t b) {
    brightness = b;
    strip1.setBrightness(b);
    strip2.setBrightness(b);
}

void triggerActivityBlink() {
    activityBlinkCount = 6;
    lastActivityBlink = millis();
    digitalWrite(ONBOARD_LED, HIGH);
}

// Send response packet
void sendResponse(uint8_t cmd, const uint8_t* data, uint8_t dataLen) {
    uint8_t pkt[20];
    uint16_t len = 6 + dataLen;  // SYNC + LEN(2) + CMD + ID + data + CRC
    pkt[0] = SYNC_BYTE;
    pkt[1] = (len >> 8) & 0xFF;
    pkt[2] = len & 0xFF;
    pkt[3] = cmd;
    pkt[4] = panelId;
    for (int i = 0; i < dataLen; i++) pkt[5 + i] = data[i];
    pkt[len - 1] = crc8(&pkt[1], len - 2);

    digitalWrite(DE_RE_PIN, HIGH);
    delayMicroseconds(50);
    Serial1.write(pkt, len);
    Serial1.flush();
    delayMicroseconds(50);
    digitalWrite(DE_RE_PIN, LOW);
}

void processPacket() {
    if (rxLen < 6) return;

    uint16_t len = ((uint16_t)rxBuffer[1] << 8) | rxBuffer[2];
    if (len != rxLen) return;

    uint8_t calcCrc = crc8(&rxBuffer[1], len - 2);
    uint8_t recvCrc = rxBuffer[len - 1];
    if (calcCrc != recvCrc) return;

    uint8_t cmd = rxBuffer[3];
    uint8_t targetId = rxBuffer[4];
    uint8_t* params = &rxBuffer[5];
    uint16_t paramLen = len - 6;

    // Check if for us (0 = broadcast)
    if (targetId != 0 && targetId != panelId) return;

    triggerActivityBlink();
    bool respond = (targetId != 0);

    switch (cmd) {
        case CMD_PING:
            if (respond) sendResponse(CMD_PING, nullptr, 0);
            break;

        case CMD_FILL:
            if (paramLen >= 3) {
                fillAll(params[0], params[1], params[2]);
                if (respond) sendResponse(CMD_FILL, nullptr, 0);
            }
            break;

        case CMD_CLEAR:
            clearAll();
            if (respond) sendResponse(CMD_CLEAR, nullptr, 0);
            break;

        case CMD_SHOW:
            showAll();
            if (respond) sendResponse(CMD_SHOW, nullptr, 0);
            break;

        case CMD_BRIGHT:
            if (paramLen >= 1) {
                setBrightness(params[0]);
                if (respond) sendResponse(CMD_BRIGHT, nullptr, 0);
            }
            break;

        case CMD_PIXEL:
            if (paramLen >= 5) {
                setPixelXY(params[0], params[1], params[2], params[3], params[4]);
                if (respond) sendResponse(CMD_PIXEL, nullptr, 0);
            }
            break;

        case CMD_ROW:
            if (paramLen >= 4) {
                uint8_t y = params[0];
                for (int x = 0; x < panelWidth(); x++)
                    setPixelXY(x, y, params[1], params[2], params[3]);
                if (respond) sendResponse(CMD_ROW, nullptr, 0);
            }
            break;

        case CMD_COL:
            if (paramLen >= 4) {
                uint8_t x = params[0];
                for (int y = 0; y < panelHeight(); y++)
                    setPixelXY(x, y, params[1], params[2], params[3]);
                if (respond) sendResponse(CMD_COL, nullptr, 0);
            }
            break;

        case CMD_RECT:
            if (paramLen >= 7) {
                uint8_t rx = params[0], ry = params[1];
                uint8_t rw = params[2], rh = params[3];
                for (int py = ry; py < ry + rh && py < 10; py++)
                    for (int px = rx; px < rx + rw && px < 10; px++)
                        setPixelXY(px, py, params[4], params[5], params[6]);
                if (respond) sendResponse(CMD_RECT, nullptr, 0);
            }
            break;

        case CMD_FRAME:
            if (paramLen >= 301) {  // flags + 300 bytes (100 pixels)
                uint8_t flags = params[0];
                uint8_t* pixels = &params[1];
                uint8_t w = panelWidth();
                uint8_t h = panelHeight();
                for (int y = 0; y < h; y++)
                    for (int x = 0; x < w; x++) {
                        int idx = (y * w + x) * 3;
                        setPixelXY(x, y, pixels[idx], pixels[idx+1], pixels[idx+2]);
                    }
                if (flags & 0x01) showAll();
                if (respond) sendResponse(CMD_FRAME, nullptr, 0);
            }
            break;

        case CMD_FRAME_RLE:
            if (paramLen >= 1) {
                uint8_t flags = params[0];
                uint8_t* rle = &params[1];
                int rleLen = paramLen - 1;
                int pixel = 0;
                int i = 0;
                while (i + 3 < rleLen && pixel < 100) {
                    uint8_t count = rle[i];
                    uint8_t r = rle[i+1], g = rle[i+2], b = rle[i+3];
                    for (int j = 0; j < count && pixel < 100; j++, pixel++) {
                        setPixelXY(pixel % 10, pixel / 10, r, g, b);
                    }
                    i += 4;
                }
                if (flags & 0x01) showAll();
                if (respond) sendResponse(CMD_FRAME_RLE, nullptr, 0);
            }
            break;

        case CMD_INFO: {
            uint8_t info[4] = {panelWidth(), panelHeight(), orientation, panelType};
            if (respond) sendResponse(CMD_INFO, info, 4);
            break;
        }

        case CMD_ID_SET:
            if (paramLen >= 1 && params[0] > 0 && params[0] < 255) {
                panelId = params[0];
                saveSettings();
                if (respond) sendResponse(CMD_ID_SET, nullptr, 0);
            }
            break;

        case CMD_ID_GET: {
            uint8_t id = panelId;
            if (respond) sendResponse(CMD_ID_GET, &id, 1);
            break;
        }
    }
}

void setup() {
    Serial.begin(115200);
    Serial1.setTX(TX_PIN);
    Serial1.setRX(RX_PIN);
    Serial1.begin(115200);

    pinMode(DE_RE_PIN, OUTPUT);
    digitalWrite(DE_RE_PIN, LOW);
    pinMode(ONBOARD_LED, OUTPUT);

    loadSettings();
    accelAvailable = initAccel();
    if (accelAvailable) updateOrientation();

    strip1.begin();
    strip2.begin();
    setBrightness(brightness);
    clearAll();
    showAll();

}

// USB debug commands
char usbBuffer[64];
int usbLen = 0;

void processUsbCommand(const char* cmd) {
    if (strcmp(cmd, "id?") == 0) {
        Serial.print("ID: ");
        Serial.println(panelId);
    } else if (strncmp(cmd, "id ", 3) == 0) {
        int id = atoi(cmd + 3);
        if (id > 0 && id < 255) {
            panelId = id;
            saveSettings();
            Serial.print("ID set to ");
            Serial.println(panelId);
        }
    } else if (strcmp(cmd, "accel?") == 0) {
        if (!accelAvailable) { Serial.println("No accelerometer"); return; }
        Wire.beginTransmission(ADXL345_ADDR);
        Wire.write(0x32);
        Wire.endTransmission();
        Wire.requestFrom(ADXL345_ADDR, 6);
        if (Wire.available() >= 6) {
            int16_t x = Wire.read() | (Wire.read() << 8);
            int16_t y = Wire.read() | (Wire.read() << 8);
            int16_t z = Wire.read() | (Wire.read() << 8);
            Serial.printf("x=%d y=%d z=%d orient=%d\n", x, y, z, orientation);
        }
    } else if (strcmp(cmd, "type?") == 0) {
        Serial.printf("Type: %d (%s)\n", panelType, panelType == PANEL_20x5 ? "20x5" : "10x10");
    } else if (strcmp(cmd, "type 10x10") == 0 || strcmp(cmd, "type 0") == 0) {
        panelType = PANEL_10x10;
        saveSettings();
        Serial.println("Type set to 10x10");
    } else if (strcmp(cmd, "type 20x5") == 0 || strcmp(cmd, "type 1") == 0) {
        panelType = PANEL_20x5;
        saveSettings();
        Serial.println("Type set to 20x5");
    } else if (strcmp(cmd, "help") == 0) {
        Serial.println("USB commands: id?, id N, type?, type 10x10/20x5, accel?, help");
    } else {
        Serial.println("Unknown. Type 'help'");
    }
}

void loop() {
    unsigned long now = millis();

    // Identify when terminal connects
    static bool lastConnected = false;
    bool connected = tud_cdc_connected();
    if (connected && !lastConnected) {
        delay(100);
        pico_unique_board_id_t id;
        pico_get_unique_board_id(&id);
        Serial.print("=== PANEL RECEIVER ID=");
        Serial.print(panelId);
        Serial.print(" TYPE=");
        Serial.print(panelType == PANEL_20x5 ? "20x5" : "10x10");
        Serial.print(" BOARD=");
        for (int i = 0; i < PICO_UNIQUE_BOARD_ID_SIZE_BYTES; i++) {
            if (id.id[i] < 0x10) Serial.print("0");
            Serial.print(id.id[i], HEX);
        }
        Serial.println(" ===");
    }
    lastConnected = connected;

    // Activity blink
    if (activityBlinkCount > 0 && now - lastActivityBlink >= 50) {
        lastActivityBlink = now;
        activityBlinkCount--;
        digitalWrite(ONBOARD_LED, activityBlinkCount % 2);
    } else if (activityBlinkCount == 0 && now - lastHeartbeat >= 500) {
        lastHeartbeat = now;
        digitalWrite(ONBOARD_LED, !digitalRead(ONBOARD_LED));
    }

    // Orientation update
    if (accelAvailable && now - lastOrientationUpdate >= 500) {
        lastOrientationUpdate = now;
        updateOrientation();
    }

    // Receive timeout
    if (receiving && now - rxStartTime > 100) {
        receiving = false;
        rxLen = 0;
    }

    // RS-485 input
    while (Serial1.available()) {
        uint8_t c = Serial1.read();
        if (!receiving) {
            if (c == SYNC_BYTE) {
                receiving = true;
                rxLen = 0;
                rxBuffer[rxLen++] = c;
                rxStartTime = now;
            }
        } else {
            if (rxLen < MAX_PACKET) rxBuffer[rxLen++] = c;
            if (rxLen >= 3) {
                uint16_t expectedLen = ((uint16_t)rxBuffer[1] << 8) | rxBuffer[2];
                if (rxLen >= expectedLen) {
                    processPacket();
                    receiving = false;
                    rxLen = 0;
                }
            }
        }
    }

    // USB debug input
    while (Serial.available()) {
        char c = Serial.read();
        if (c == '\n' || c == '\r') {
            if (usbLen > 0) {
                usbBuffer[usbLen] = '\0';
                processUsbCommand(usbBuffer);
                usbLen = 0;
            }
        } else if (usbLen < 63) {
            usbBuffer[usbLen++] = c;
        }
    }
}
