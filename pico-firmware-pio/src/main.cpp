#include <Arduino.h>
#include <Adafruit_NeoPixel.h>

#define LED_PIN 2
#define MAX_LEDS 1000  // Maximum supported LEDs (buffer size)

Adafruit_NeoPixel strip(MAX_LEDS, LED_PIN, NEO_RGB + NEO_KHZ400);

String inputBuffer = "";
bool debugMode = false;
unsigned long frameCount = 0;
unsigned long lastShowTime = 0;
unsigned long lastFillR = 0, lastFillG = 0, lastFillB = 0;
int activeLeds = 100;  // Default to 100, configurable via SETCOUNT


void processCommand(const String& cmd);

// Helper to parse hex digit
inline int hexDigit(char c) {
    if (c >= '0' && c <= '9') return c - '0';
    if (c >= 'A' && c <= 'F') return c - 'A' + 10;
    if (c >= 'a' && c <= 'f') return c - 'a' + 10;
    return -1;
}

void setup() {
    Serial.begin(115200);
    inputBuffer.reserve(2048);  // Reserve space for FRAME commands

    strip.begin();
    strip.clear();
    strip.show();
}

void loop() {
    while (Serial.available()) {
        char c = Serial.read();
        if (c == '\n' || c == '\r') {
            if (inputBuffer.length() > 0) {
                processCommand(inputBuffer);
                inputBuffer = "";
            }
        } else {
            if (inputBuffer.length() < 2000) {
                inputBuffer += c;
            } else if (debugMode) {
                Serial.println("DBG:BUFFER_OVERFLOW");
            }
        }
    }
}

void processCommand(const String& cmd) {
    String upper = cmd;
    upper.toUpperCase();

    if (upper.startsWith("PING")) {
        Serial.println("PONG");
    }
    else if (upper.startsWith("COUNT")) {
        Serial.println(activeLeds);
    }
    else if (upper.startsWith("SETCOUNT ")) {
        int count;
        if (sscanf(cmd.c_str() + 9, "%d", &count) == 1) {
            if (count > 0 && count <= MAX_LEDS) {
                activeLeds = count;
                strip.updateLength(activeLeds);
                Serial.print("OK:");
                Serial.println(activeLeds);
            } else {
                Serial.println("ERR:COUNT_RANGE");
            }
        } else {
            Serial.println("ERR:SETCOUNT_ARGS");
        }
    }
    else if (upper.startsWith("DEBUG")) {
        debugMode = !debugMode;
        Serial.print("DEBUG:");
        Serial.println(debugMode ? "ON" : "OFF");
    }
    else if (upper.startsWith("SET ")) {
        int idx, r, g, b;
        if (sscanf(cmd.c_str() + 4, "%d %d %d %d", &idx, &r, &g, &b) == 4) {
            if (idx >= 0 && idx < activeLeds) {
                strip.setPixelColor(idx, strip.Color(r, g, b));
                Serial.println("OK");
            } else {
                Serial.println("ERR:INDEX");
            }
        } else {
            Serial.println("ERR:SET_ARGS");
        }
    }
    else if (upper.startsWith("FILL ")) {
        int r, g, b;
        if (sscanf(cmd.c_str() + 5, "%d %d %d", &r, &g, &b) == 3) {
            strip.fill(strip.Color(r, g, b));
            lastFillR = r;
            lastFillG = g;
            lastFillB = b;
            Serial.println("OK");
        } else {
            Serial.println("ERR:FILL_ARGS");
        }
    }
    else if (upper.startsWith("CLEAR")) {
        strip.clear();
        lastFillR = lastFillG = lastFillB = 0;
        Serial.println("OK");
    }
    else if (upper.startsWith("FRAME ")) {
        // Parse hex data: FRAME RRGGBBRRGGBB... (6 hex chars per LED)
        const char* hex = cmd.c_str() + 6;
        int len = strlen(hex);
        int numLeds = len / 6;

        if (numLeds > activeLeds) numLeds = activeLeds;

        for (int i = 0; i < numLeds; i++) {
            int r = (hexDigit(hex[i*6]) << 4) | hexDigit(hex[i*6 + 1]);
            int g = (hexDigit(hex[i*6 + 2]) << 4) | hexDigit(hex[i*6 + 3]);
            int b = (hexDigit(hex[i*6 + 4]) << 4) | hexDigit(hex[i*6 + 5]);
            strip.setPixelColor(i, strip.Color(r, g, b));
        }

        // Auto-show after frame
        noInterrupts();
        strip.show();
        interrupts();

        frameCount++;
        Serial.println("OK");
    }
    else if (upper.startsWith("SHOW")) {
        unsigned long now = micros();
        unsigned long sinceLast = now - lastShowTime;

        noInterrupts();
        unsigned long showStart = micros();
        strip.show();
        unsigned long showEnd = micros();
        interrupts();

        unsigned long showDuration = showEnd - showStart;
        lastShowTime = now;
        frameCount++;

        if (debugMode) {
            // Format: DBG:SHOW frame# duration_us since_last_us r g b
            Serial.print("DBG:SHOW ");
            Serial.print(frameCount);
            Serial.print(" ");
            Serial.print(showDuration);
            Serial.print("us ");
            Serial.print(sinceLast);
            Serial.print("us RGB=");
            Serial.print(lastFillR);
            Serial.print(",");
            Serial.print(lastFillG);
            Serial.print(",");
            Serial.println(lastFillB);
        }
        Serial.println("OK");
    }
    else if (upper.startsWith("STATS")) {
        Serial.print("STATS:frames=");
        Serial.print(frameCount);
        Serial.print(",uptime=");
        Serial.print(millis());
        Serial.println("ms");
    }
    else if (upper.startsWith("REBOOT")) {
        Serial.println("OK");
        delay(100);
        rp2040.rebootToBootloader();
    }
    else {
        Serial.println("ERR:UNKNOWN_CMD");
    }
}
