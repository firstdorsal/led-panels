#include <Arduino.h>

// Sender Hub - Binary Protocol
// RS-485: GP0=TX, GP1=RX, GP2=DE/RE

#define TX_PIN 0
#define RX_PIN 1
#define DE_RE_PIN 2
#define LED_PIN 25

// Protocol constants
#define SYNC_BYTE 0xAA
#define MAX_PACKET_SIZE 320

// Commands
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

// Receive buffer
uint8_t rxBuffer[MAX_PACKET_SIZE];
uint16_t rxLen = 0;
unsigned long rxStartTime = 0;
bool receiving = false;

// CRC-8 (polynomial 0x07)
uint8_t crc8(const uint8_t* data, size_t len) {
    uint8_t crc = 0x00;
    for (size_t i = 0; i < len; i++) {
        crc ^= data[i];
        for (int j = 0; j < 8; j++) {
            if (crc & 0x80)
                crc = (crc << 1) ^ 0x07;
            else
                crc <<= 1;
        }
    }
    return crc;
}

void rs485SendPacket(const uint8_t* data, size_t len) {
    digitalWrite(LED_PIN, HIGH);
    digitalWrite(DE_RE_PIN, HIGH);
    delayMicroseconds(50);
    Serial1.write(data, len);
    Serial1.flush();
    delayMicroseconds(50);
    digitalWrite(DE_RE_PIN, LOW);
    digitalWrite(LED_PIN, LOW);
}

void processPacket() {
    // Validate minimum size: SYNC + LEN(2) + CMD + PANEL_ID + CRC = 6 bytes
    if (rxLen < 6) return;

    uint16_t len = ((uint16_t)rxBuffer[1] << 8) | rxBuffer[2];
    if (len != rxLen) return;  // Length mismatch

    // Verify CRC (over bytes 1 to len-2, excluding SYNC and CRC)
    uint8_t calcCrc = crc8(&rxBuffer[1], len - 2);
    uint8_t recvCrc = rxBuffer[len - 1];
    if (calcCrc != recvCrc) {
        Serial.println("CRC error");
        return;
    }

    // Forward entire packet to RS-485
    rs485SendPacket(rxBuffer, rxLen);
}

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

void loop() {
    unsigned long now = millis();

    // Heartbeat LED
    static unsigned long lastBlink = 0;
    if (now - lastBlink >= 500) {
        lastBlink = now;
        digitalWrite(LED_PIN, !digitalRead(LED_PIN));
    }

    // Receive timeout
    if (receiving && (now - rxStartTime > 100)) {
        receiving = false;
        rxLen = 0;
    }

    // Read USB serial
    while (Serial.available()) {
        uint8_t c = Serial.read();

        if (!receiving) {
            if (c == SYNC_BYTE) {
                receiving = true;
                rxLen = 0;
                rxBuffer[rxLen++] = c;
                rxStartTime = now;
            }
        } else {
            if (rxLen < MAX_PACKET_SIZE) {
                rxBuffer[rxLen++] = c;
            }

            // Check if we have length bytes (2 bytes)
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

    // Forward RS-485 responses to USB
    while (Serial1.available()) {
        uint8_t c = Serial1.read();
        Serial.write(c);
    }
}
