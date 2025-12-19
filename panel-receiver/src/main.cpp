#include <Arduino.h>
#include <Adafruit_NeoPixel.h>
#include <EEPROM.h>
#include <Wire.h>

// Panel Receiver - Protocol Implementation
// RS-485: GP0=TX, GP1=RX, GP2=DE/RE
// LEDs: GP16=Chain2, GP17=Chain1
// I2C: GP4=SDA, GP5=SCL (ADXL345)

#define TX_PIN 0
#define RX_PIN 1
#define DE_RE_PIN 2
#define ONBOARD_LED 25

#define LED_PIN_1 17  // Chain 1 (indices 0-49)
#define LED_PIN_2 16  // Chain 2 (indices 50-99)
#define LEDS_PER_CHAIN 50

#define I2C_SDA 4
#define I2C_SCL 5
#define ADXL345_ADDR 0x53

#define EEPROM_ADDR_ID 0
#define DEFAULT_ID 1

// Activity LED timing
unsigned long lastActivityBlink = 0;
int activityBlinkCount = 0;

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

Adafruit_NeoPixel strip1(LEDS_PER_CHAIN, LED_PIN_1, NEO_RGB + NEO_KHZ800);
Adafruit_NeoPixel strip2(LEDS_PER_CHAIN, LED_PIN_2, NEO_RGB + NEO_KHZ800);

uint8_t panelId = DEFAULT_ID;
uint8_t brightness = 50;
uint8_t orientation = 0;  // Auto-detected from accelerometer
bool accelAvailable = false;
unsigned long lastOrientationUpdate = 0;

// ADXL345 functions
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

    // Check device ID
    Wire.beginTransmission(ADXL345_ADDR);
    Wire.write(0x00);  // DEVID register
    if (Wire.endTransmission() != 0) return false;

    Wire.requestFrom(ADXL345_ADDR, 1);
    if (Wire.available() && Wire.read() == 0xE5) {
        // Configure: +/-2g, full resolution, 100Hz
        writeAccelReg(0x31, 0x08);  // DATA_FORMAT: full resolution
        writeAccelReg(0x2C, 0x0A);  // BW_RATE: 100Hz
        writeAccelReg(0x2D, 0x08);  // POWER_CTL: measure mode
        return true;
    }
    return false;
}

void updateOrientation() {
    if (!accelAvailable) return;

    // Read acceleration data
    Wire.beginTransmission(ADXL345_ADDR);
    Wire.write(0x32);  // DATAX0
    Wire.endTransmission();

    Wire.requestFrom(ADXL345_ADDR, 6);
    if (Wire.available() < 6) return;

    int16_t x = Wire.read() | (Wire.read() << 8);
    int16_t y = Wire.read() | (Wire.read() << 8);
    int16_t z = Wire.read() | (Wire.read() << 8);

    // Determine orientation from gravity direction
    // Panel is mounted vertically, so we look at X and Y axes
    // Orientation 0: normal (connector at bottom)
    // Orientation 1: 90° CW
    // Orientation 2: 180° (upside down)
    // Orientation 3: 270° CW (90° CCW)

    int16_t absX = abs(x);
    int16_t absY = abs(y);

    // Accelerometer mounted with Y+ down, X+ left on panel
    if (absY > absX) {
        orientation = (y > 0) ? 1 : 3;
    } else {
        orientation = (x > 0) ? 2 : 0;
    }
}

// Buffer for commands
char cmdBuffer[256];
int cmdLen = 0;

// Binary frame reception
bool binaryMode = false;
uint8_t binaryFlags = 0;
uint16_t binaryLen = 0;
uint16_t binaryReceived = 0;
uint8_t binaryBuffer[305];  // SYNC + LEN(2) + DATA(300) + CRC(2)
unsigned long binaryStartTime = 0;

void loadSettings() {
    EEPROM.begin(256);
    uint8_t storedId = EEPROM.read(EEPROM_ADDR_ID);
    if (storedId > 0 && storedId < 255) {
        panelId = storedId;
    }
}

void saveSettings() {
    EEPROM.write(EEPROM_ADDR_ID, panelId);
    EEPROM.commit();
}

void setLed(uint8_t index, uint8_t r, uint8_t g, uint8_t b) {
    if (index < 50) {
        strip1.setPixelColor(index, strip1.Color(r, g, b));
    } else if (index < 100) {
        strip2.setPixelColor(index - 50, strip2.Color(r, g, b));
    }
}

void setPixelXY(uint8_t x, uint8_t y, uint8_t r, uint8_t g, uint8_t b) {
    if (x >= 10 || y >= 10) return;

    // Apply orientation transform
    uint8_t tx, ty;
    switch (orientation) {
        case 1:  // 90° CW
            tx = 9 - y;
            ty = x;
            break;
        case 2:  // 180°
            tx = 9 - x;
            ty = 9 - y;
            break;
        case 3:  // 270° CW
            tx = y;
            ty = 9 - x;
            break;
        default:  // 0° normal
            tx = x;
            ty = y;
            break;
    }

    uint8_t index = LAYOUT[ty][tx];
    setLed(index, r, g, b);
}

void fillAll(uint8_t r, uint8_t g, uint8_t b) {
    uint32_t color = strip1.Color(r, g, b);
    strip1.fill(color);
    strip2.fill(color);
}

void clearAll() {
    strip1.clear();
    strip2.clear();
}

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

void rs485Send(const char* data) {
    digitalWrite(DE_RE_PIN, HIGH);
    delayMicroseconds(50);
    Serial1.print(data);
    Serial1.flush();
    delayMicroseconds(50);
    digitalWrite(DE_RE_PIN, LOW);
}

void respond(const char* msg) {
    char buf[128];
    snprintf(buf, sizeof(buf), "%d %s\n", panelId, msg);
    rs485Send(buf);
    // Also echo to USB for debugging
    Serial.print(buf);
}

uint16_t crc16_ccitt(const uint8_t* data, size_t len) {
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

void processFrame() {
    // Binary buffer: [SYNC][LEN_H][LEN_L][DATA...][CRC_H][CRC_L]
    if (binaryReceived < 5) {
        respond("ERR SIZE");
        return;
    }

    if (binaryBuffer[0] != 0xAA) {
        respond("ERR SYNC");
        return;
    }

    uint16_t len = ((uint16_t)binaryBuffer[1] << 8) | binaryBuffer[2];
    if (len != 300) {
        respond("ERR SIZE");
        return;
    }

    if (binaryReceived < len + 5) {
        respond("ERR SIZE");
        return;
    }

    uint8_t* pixelData = &binaryBuffer[3];
    uint16_t receivedCrc = ((uint16_t)binaryBuffer[3 + len] << 8) | binaryBuffer[4 + len];
    uint16_t calcCrc = crc16_ccitt(pixelData, len);

    if (receivedCrc != calcCrc) {
        respond("ERR CRC");
        return;
    }

    // Apply pixel data (row-major RGB)
    for (int y = 0; y < 10; y++) {
        for (int x = 0; x < 10; x++) {
            int idx = (y * 10 + x) * 3;
            setPixelXY(x, y, pixelData[idx], pixelData[idx + 1], pixelData[idx + 2]);
        }
    }

    if (binaryFlags & 0x01) {  // AUTO_SHOW
        showAll();
    }

    respond("OK");
}

void processCommand(const char* cmd) {
    int addr;
    char command[32];

    // Parse address and command
    if (sscanf(cmd, "%d %31s", &addr, command) < 2) {
        return;  // Invalid format
    }

    // Check if this command is for us (addr 0 = broadcast, or our ID)
    if (addr != 0 && addr != panelId) {
        return;
    }

    bool shouldRespond = (addr != 0);  // Don't respond to broadcasts

    // Find params (skip address and command)
    const char* params = cmd;
    while (*params && *params != ' ') params++;  // Skip address
    while (*params == ' ') params++;
    while (*params && *params != ' ') params++;  // Skip command
    while (*params == ' ') params++;

    // Handle commands (case-insensitive)
    if (strcmp(command, "ping") == 0) {
        if (shouldRespond) respond("pong");
    }
    else if (strcmp(command, "id?") == 0) {
        if (shouldRespond) {
            char buf[32];
            snprintf(buf, sizeof(buf), "id %d", panelId);
            respond(buf);
        }
    }
    else if (strcmp(command, "id") == 0) {
        int newId;
        if (sscanf(params, "%d", &newId) == 1 && newId > 0 && newId < 255) {
            panelId = newId;
            saveSettings();
            if (shouldRespond) respond("ok");
        } else {
            if (shouldRespond) respond("err invalid");
        }
    }
    else if (strcmp(command, "info?") == 0) {
        if (shouldRespond) {
            char buf[64];
            snprintf(buf, sizeof(buf), "info 10 10 %d", orientation);
            respond(buf);
        }
    }
    else if (strcmp(command, "orientation?") == 0) {
        if (shouldRespond) {
            char buf[32];
            snprintf(buf, sizeof(buf), "orientation %d", orientation);
            respond(buf);
        }
    }
    else if (strcmp(command, "orientation") == 0) {
        int newOrientation;
        if (sscanf(params, "%d", &newOrientation) == 1 && newOrientation >= 0 && newOrientation <= 3) {
            orientation = newOrientation;
            if (shouldRespond) respond("ok");
        } else {
            if (shouldRespond) respond("err params");
        }
    }
    else if (strcmp(command, "pixel") == 0) {
        int x, y, r, g, b;
        if (sscanf(params, "%d %d %d %d %d", &x, &y, &r, &g, &b) == 5) {
            setPixelXY(x, y, r, g, b);
            if (shouldRespond) respond("ok");
        } else {
            if (shouldRespond) respond("err params");
        }
    }
    else if (strcmp(command, "fill") == 0) {
        int r, g, b;
        if (sscanf(params, "%d %d %d", &r, &g, &b) == 3) {
            fillAll(r, g, b);
            if (shouldRespond) respond("ok");
        } else {
            if (shouldRespond) respond("err params");
        }
    }
    else if (strcmp(command, "clear") == 0) {
        clearAll();
        if (shouldRespond) respond("ok");
    }
    else if (strcmp(command, "show") == 0) {
        showAll();
        if (shouldRespond) respond("ok");
    }
    else if (strcmp(command, "bright") == 0) {
        int b;
        if (sscanf(params, "%d", &b) == 1 && b >= 0 && b <= 255) {
            setBrightness(b);
            if (shouldRespond) respond("ok");
        } else {
            if (shouldRespond) respond("err params");
        }
    }
    else if (strcmp(command, "row") == 0) {
        int y, r, g, b;
        if (sscanf(params, "%d %d %d %d", &y, &r, &g, &b) == 4 && y >= 0 && y < 10) {
            for (int x = 0; x < 10; x++) {
                setPixelXY(x, y, r, g, b);
            }
            if (shouldRespond) respond("ok");
        } else {
            if (shouldRespond) respond("err params");
        }
    }
    else if (strcmp(command, "col") == 0) {
        int x, r, g, b;
        if (sscanf(params, "%d %d %d %d", &x, &r, &g, &b) == 4 && x >= 0 && x < 10) {
            for (int y = 0; y < 10; y++) {
                setPixelXY(x, y, r, g, b);
            }
            if (shouldRespond) respond("ok");
        } else {
            if (shouldRespond) respond("err params");
        }
    }
    else if (strcmp(command, "rect") == 0) {
        int x, y, w, h, r, g, b;
        if (sscanf(params, "%d %d %d %d %d %d %d", &x, &y, &w, &h, &r, &g, &b) == 7) {
            for (int py = y; py < y + h && py < 10; py++) {
                for (int px = x; px < x + w && px < 10; px++) {
                    if (px >= 0 && py >= 0) {
                        setPixelXY(px, py, r, g, b);
                    }
                }
            }
            if (shouldRespond) respond("ok");
        } else {
            if (shouldRespond) respond("err params");
        }
    }
    else if (strcmp(command, "frame") == 0) {
        int flags = 0;
        sscanf(params, "%d", &flags);
        binaryFlags = flags;
        binaryMode = true;
        binaryReceived = 0;
        binaryStartTime = millis();
    }
    else {
        if (shouldRespond) respond("err unknown");
    }
}

void setup() {
    Serial.begin(115200);  // USB debug

    Serial1.setTX(TX_PIN);
    Serial1.setRX(RX_PIN);
    Serial1.begin(115200);

    pinMode(DE_RE_PIN, OUTPUT);
    digitalWrite(DE_RE_PIN, LOW);  // Receive mode

    pinMode(ONBOARD_LED, OUTPUT);

    loadSettings();

    // Initialize accelerometer for auto-orientation
    accelAvailable = initAccel();
    if (accelAvailable) {
        updateOrientation();
    }

    strip1.begin();
    strip2.begin();
    setBrightness(brightness);
    clearAll();
    showAll();

    delay(100);
}

void printAccelDebug() {
    if (!accelAvailable) {
        Serial.println("Accelerometer not available");
        return;
    }
    Wire.beginTransmission(ADXL345_ADDR);
    Wire.write(0x32);
    Wire.endTransmission();
    Wire.requestFrom(ADXL345_ADDR, 6);
    if (Wire.available() < 6) {
        Serial.println("Failed to read accelerometer");
        return;
    }
    int16_t x = Wire.read() | (Wire.read() << 8);
    int16_t y = Wire.read() | (Wire.read() << 8);
    int16_t z = Wire.read() | (Wire.read() << 8);
    Serial.print("Accel: x=");
    Serial.print(x);
    Serial.print(" y=");
    Serial.print(y);
    Serial.print(" z=");
    Serial.print(z);
    Serial.print(" orientation=");
    Serial.println(orientation);
}

void printWelcome() {
    Serial.println();
    Serial.println("========================================");
    Serial.println("  PANEL RECEIVER - LED Panel Controller");
    Serial.println("========================================");
    Serial.print("Panel ID: ");
    Serial.println(panelId);
    Serial.println("Commands: ping, fill r g b, clear, show,");
    Serial.println("          pixel x y r g b, bright n,");
    Serial.println("          orientation?, orientation 0-3, accel?");
    Serial.println();
}

unsigned long lastHeartbeat = 0;

void triggerActivityBlink() {
    activityBlinkCount = 6;  // 3 on/off cycles
    lastActivityBlink = millis();
    digitalWrite(ONBOARD_LED, HIGH);
}

void loop() {
    // Detect terminal connection and print welcome
    static bool wasConnected = false;
    if (Serial && !wasConnected) {
        wasConnected = true;
        delay(100);  // Let terminal settle
        printWelcome();
    } else if (!Serial) {
        wasConnected = false;
    }

    unsigned long now = millis();

    // Activity blink (fast) takes priority over heartbeat
    if (activityBlinkCount > 0) {
        if (now - lastActivityBlink >= 50) {  // 50ms per state = fast blink
            lastActivityBlink = now;
            activityBlinkCount--;
            digitalWrite(ONBOARD_LED, activityBlinkCount % 2);
        }
    }
    // Heartbeat LED (slow)
    else if (now - lastHeartbeat >= 500) {
        lastHeartbeat = now;
        digitalWrite(ONBOARD_LED, !digitalRead(ONBOARD_LED));
    }

    // Periodic orientation update from accelerometer
    if (accelAvailable && (now - lastOrientationUpdate >= 500)) {
        lastOrientationUpdate = now;
        updateOrientation();
    }

    // Binary mode timeout
    if (binaryMode && (now - binaryStartTime > 100)) {
        binaryMode = false;
        respond("ERR TIMEOUT");
    }

    // Read serial data
    while (Serial1.available()) {
        uint8_t c = Serial1.read();

        if (binaryMode) {
            // Receiving binary frame data
            if (binaryReceived < sizeof(binaryBuffer)) {
                binaryBuffer[binaryReceived++] = c;
            }

            // Check if we have complete packet
            if (binaryReceived >= 3) {
                uint16_t len = ((uint16_t)binaryBuffer[1] << 8) | binaryBuffer[2];
                if (binaryReceived >= len + 5) {
                    triggerActivityBlink();
                    processFrame();
                    binaryMode = false;
                }
            }
        } else {
            // ASCII command mode
            // Debug: show raw bytes
            Serial.print("[");
            Serial.print(c, HEX);
            Serial.print("]");

            if (c == '\n') {
                cmdBuffer[cmdLen] = '\0';
                if (cmdLen > 0) {
                    triggerActivityBlink();
                    Serial.print("RX: ");
                    Serial.println(cmdBuffer);
                    processCommand(cmdBuffer);
                }
                cmdLen = 0;
            } else if (c >= 32 && cmdLen < sizeof(cmdBuffer) - 1) {
                cmdBuffer[cmdLen++] = c;
            }
        }
    }

    // Also accept commands from USB serial for debugging
    static char usbBuffer[256];
    static int usbLen = 0;
    static bool usbBinaryMode = false;
    static uint8_t usbBinaryFlags = 0;
    static uint16_t usbBinaryReceived = 0;
    static unsigned long usbBinaryStartTime = 0;

    // USB binary mode timeout
    if (usbBinaryMode && (now - usbBinaryStartTime > 100)) {
        usbBinaryMode = false;
        Serial.println("USB binary timeout");
    }

    while (Serial.available()) {
        uint8_t c = Serial.read();

        if (usbBinaryMode) {
            if (binaryReceived < sizeof(binaryBuffer)) {
                binaryBuffer[binaryReceived++] = c;
            }
            if (binaryReceived >= 3) {
                uint16_t len = ((uint16_t)binaryBuffer[1] << 8) | binaryBuffer[2];
                if (binaryReceived >= len + 5) {
                    binaryFlags = usbBinaryFlags;
                    triggerActivityBlink();
                    processFrame();
                    usbBinaryMode = false;
                    binaryReceived = 0;
                }
            }
        } else {
            if (c == '\n' || c == '\r') {
                if (usbLen > 0) {
                    usbBuffer[usbLen] = '\0';
                    // Handle debug commands
                    if (strcmp(usbBuffer, "accel?") == 0) {
                        printAccelDebug();
                    } else if (strncmp(usbBuffer, "frame", 5) == 0) {
                        // Binary frame mode via USB
                        int flags = 0;
                        if (usbBuffer[5] == ' ') {
                            sscanf(usbBuffer + 6, "%d", &flags);
                        }
                        usbBinaryFlags = flags;
                        usbBinaryMode = true;
                        binaryReceived = 0;
                        usbBinaryStartTime = millis();
                    } else {
                        // Process as if it came addressed to us
                        char fullCmd[270];
                        snprintf(fullCmd, sizeof(fullCmd), "%d %s", panelId, usbBuffer);
                        processCommand(fullCmd);
                    }
                    usbLen = 0;
                }
            } else if (c >= 32 && usbLen < (int)sizeof(usbBuffer) - 1) {
                usbBuffer[usbLen++] = c;
            }
        }
    }
}
