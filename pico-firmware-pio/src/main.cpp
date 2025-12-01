#include <Arduino.h>
#include <Adafruit_NeoPixel.h>

#define LED_PIN 2
#define NUM_LEDS 100

Adafruit_NeoPixel strip(NUM_LEDS, LED_PIN, NEO_RGB + NEO_KHZ400);

String inputBuffer = "";
bool updatePending = false;

void processCommand(const String& cmd);

void setup() {
    Serial.begin(115200);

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
            if (inputBuffer.length() < 512) {
                inputBuffer += c;
            }
        }
    }

    if (updatePending) {
        strip.show();
        updatePending = false;
    }
}

void processCommand(const String& cmd) {
    String upper = cmd;
    upper.toUpperCase();

    if (upper.startsWith("PING")) {
        Serial.println("PONG");
    }
    else if (upper.startsWith("COUNT")) {
        Serial.println(NUM_LEDS);
    }
    else if (upper.startsWith("SET ")) {
        int idx, r, g, b;
        if (sscanf(cmd.c_str() + 4, "%d %d %d %d", &idx, &r, &g, &b) == 4) {
            if (idx >= 0 && idx < NUM_LEDS) {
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
            Serial.println("OK");
        } else {
            Serial.println("ERR:FILL_ARGS");
        }
    }
    else if (upper.startsWith("CLEAR")) {
        strip.clear();
        Serial.println("OK");
    }
    else if (upper.startsWith("SHOW")) {
        updatePending = true;
        Serial.println("OK");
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
