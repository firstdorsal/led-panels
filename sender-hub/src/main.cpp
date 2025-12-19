#include <Arduino.h>

// Sender Hub - Protocol Test
// RS-485: GP0=TX, GP1=RX, GP2=DE/RE

#define TX_PIN 0
#define RX_PIN 1
#define DE_RE_PIN 2
#define LED_PIN 25

// Binary frame buffer
uint8_t binaryBuffer[310];  // SYNC + LEN(2) + DATA(300) + CRC(2) + margin
uint16_t binaryReceived = 0;
bool binaryMode = false;
int binaryPanelId = 0;
int binaryFlags = 0;
unsigned long binaryStartTime = 0;

void setup() {
    Serial.begin(115200);

    Serial1.setTX(TX_PIN);
    Serial1.setRX(RX_PIN);
    Serial1.begin(115200);

    pinMode(DE_RE_PIN, OUTPUT);
    digitalWrite(DE_RE_PIN, LOW);

    pinMode(LED_PIN, OUTPUT);

    delay(100);
}

void rs485Send(const char* data) {
    digitalWrite(LED_PIN, HIGH);  // LED on while transmitting
    digitalWrite(DE_RE_PIN, HIGH);
    delayMicroseconds(50);
    Serial1.print(data);
    Serial1.print("\n");
    Serial1.flush();
    delayMicroseconds(50);
    digitalWrite(DE_RE_PIN, LOW);
    digitalWrite(LED_PIN, LOW);
}

void rs485SendBinary(const uint8_t* data, size_t len) {
    digitalWrite(LED_PIN, HIGH);
    digitalWrite(DE_RE_PIN, HIGH);
    delayMicroseconds(50);
    Serial1.write(data, len);
    Serial1.flush();
    delayMicroseconds(50);
    digitalWrite(DE_RE_PIN, LOW);
    digitalWrite(LED_PIN, LOW);
}

void sendCommand(const char* cmd) {
    Serial.print("TX: ");
    Serial.println(cmd);
    rs485Send(cmd);
}

// Read response with timeout
bool readResponse(char* buf, size_t bufSize, unsigned long timeoutMs = 100) {
    unsigned long start = millis();
    size_t idx = 0;

    while (millis() - start < timeoutMs) {
        while (Serial1.available() && idx < bufSize - 1) {
            char c = Serial1.read();
            if (c == '\n') {
                buf[idx] = '\0';
                return true;
            } else if (c >= 32) {
                buf[idx++] = c;
            }
        }
    }
    buf[idx] = '\0';
    return idx > 0;
}

void printResponse() {
    char buf[128];
    if (readResponse(buf, sizeof(buf))) {
        Serial.print("RX: ");
        Serial.println(buf);
    } else {
        Serial.println("RX: (no response)");
    }
}

char inputBuffer[128];
int inputLen = 0;

void processInput(const char* input) {
    char cmd[128];

    // If input starts with a digit, it's a raw protocol command - pass through directly
    if (input[0] >= '0' && input[0] <= '9') {
        rs485Send(input);
        return;
    }

    if (strcmp(input, "ping") == 0) {
        sendCommand("1 ping");
        printResponse();
    }
    else if (strcmp(input, "info") == 0) {
        sendCommand("1 info?");
        printResponse();
    }
    else if (strcmp(input, "id") == 0) {
        sendCommand("1 id?");
        printResponse();
    }
    else if (strncmp(input, "fill ", 5) == 0) {
        snprintf(cmd, sizeof(cmd), "0 fill %s", input + 5);
        sendCommand(cmd);
        sendCommand("0 show");
    }
    else if (strcmp(input, "clear") == 0) {
        sendCommand("0 clear");
        sendCommand("0 show");
    }
    else if (strncmp(input, "pixel ", 6) == 0) {
        snprintf(cmd, sizeof(cmd), "0 pixel %s", input + 6);
        sendCommand(cmd);
        sendCommand("0 show");
    }
    else if (strncmp(input, "row ", 4) == 0) {
        snprintf(cmd, sizeof(cmd), "0 row %s", input + 4);
        sendCommand(cmd);
        sendCommand("0 show");
    }
    else if (strncmp(input, "col ", 4) == 0) {
        snprintf(cmd, sizeof(cmd), "0 col %s", input + 4);
        sendCommand(cmd);
        sendCommand("0 show");
    }
    else if (strncmp(input, "rect ", 5) == 0) {
        snprintf(cmd, sizeof(cmd), "0 rect %s", input + 5);
        sendCommand(cmd);
        sendCommand("0 show");
    }
    else if (strncmp(input, "bright ", 7) == 0) {
        snprintf(cmd, sizeof(cmd), "0 bright %s", input + 7);
        sendCommand(cmd);
    }
    else if (strncmp(input, "raw ", 4) == 0) {
        // Send raw command
        sendCommand(input + 4);
        printResponse();
    }
    else if (strncmp(input, "frame ", 6) == 0) {
        // Binary frame: "frame <panel_id> <flags>"
        int panelId = 0, flags = 0;
        sscanf(input + 6, "%d %d", &panelId, &flags);
        binaryPanelId = panelId;
        binaryFlags = flags;
        binaryMode = true;
        binaryReceived = 0;
        binaryStartTime = millis();
    }
    else {
        Serial.println("Unknown command. Available:");
        Serial.println("  ping, info, id, clear");
        Serial.println("  fill R G B");
        Serial.println("  pixel X Y R G B");
        Serial.println("  row Y R G B");
        Serial.println("  col X R G B");
        Serial.println("  rect X Y W H R G B");
        Serial.println("  bright 0-255");
        Serial.println("  raw <protocol command>");
    }
}

void printWelcome() {
    Serial.println();
    Serial.println("========================================");
    Serial.println("  SENDER HUB - RS-485 Panel Controller");
    Serial.println("========================================");
    Serial.println("Commands: ping, info, fill, pixel, clear,");
    Serial.println("          row, col, rect, bright, raw");
    Serial.println();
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

    // Heartbeat
    static unsigned long lastBlink = 0;
    if (millis() - lastBlink >= 500) {
        lastBlink = millis();
        digitalWrite(LED_PIN, !digitalRead(LED_PIN));
    }

    // Binary mode timeout
    if (binaryMode && (millis() - binaryStartTime > 200)) {
        binaryMode = false;
        Serial.println("Binary timeout");
    }

    // Read USB serial input
    while (Serial.available()) {
        uint8_t c = Serial.read();

        if (binaryMode) {
            // Receiving binary frame data
            if (binaryReceived < sizeof(binaryBuffer)) {
                binaryBuffer[binaryReceived++] = c;
            }

            // Check if we have complete packet (SYNC + LEN(2) + DATA + CRC(2))
            if (binaryReceived >= 3) {
                uint16_t len = ((uint16_t)binaryBuffer[1] << 8) | binaryBuffer[2];
                if (binaryReceived >= len + 5) {
                    // Forward frame command + binary data over RS-485
                    char cmd[32];
                    snprintf(cmd, sizeof(cmd), "%d frame %d", binaryPanelId, binaryFlags);
                    rs485Send(cmd);
                    rs485SendBinary(binaryBuffer, binaryReceived);
                    binaryMode = false;
                }
            }
        } else {
            if (c == '\n' || c == '\r') {
                if (inputLen > 0) {
                    inputBuffer[inputLen] = '\0';
                    processInput(inputBuffer);
                    inputLen = 0;
                }
            } else if (inputLen < sizeof(inputBuffer) - 1) {
                inputBuffer[inputLen++] = c;
            }
        }
    }

    // Echo any RS-485 responses (with hex debug)
    while (Serial1.available()) {
        char c = Serial1.read();
        Serial.print("[");
        Serial.print((uint8_t)c, HEX);
        Serial.print("]");
    }
}
