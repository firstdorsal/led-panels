// WebSerial API wrapper for LED panel communication

export interface SerialConnection {
    port: SerialPort;
    reader: ReadableStreamDefaultReader<Uint8Array>;
    writer: WritableStreamDefaultWriter<Uint8Array>;
}

// Check if WebSerial is supported
export const isWebSerialSupported = (): boolean => {
    return 'serial' in navigator;
};

// Request and connect to a serial port
export const connectToPort = async (): Promise<SerialConnection> => {
    if (!isWebSerialSupported()) {
        throw new Error('WebSerial API is not supported in this browser. Please use Chrome or Edge.');
    }

    // Request port with filter for Raspberry Pi Pico
    const port = await navigator.serial.requestPort({
        filters: [{ usbVendorId: 0x2e8a }], // Raspberry Pi vendor ID
    });

    await port.open({ baudRate: 115200 });

    if (!port.readable || !port.writable) {
        throw new Error('Failed to open port streams');
    }

    const reader = port.readable.getReader();
    const writer = port.writable.getWriter();

    const conn = { port, reader, writer };
    startReading(conn);
    return conn;
};

// Disconnect from serial port
export const disconnectFromPort = async (conn: SerialConnection): Promise<void> => {
    try {
        conn.reader.releaseLock();
        conn.writer.releaseLock();
        await conn.port.close();
    } catch (e) {
        console.error('Error disconnecting:', e);
    }
};

// Text encoder/decoder for serial communication
const encoder = new TextEncoder();
const decoder = new TextDecoder();

// Shared buffer for incoming serial data
let readBuffer = '';

// Start continuous reading on a connection
export const startReading = (conn: SerialConnection): void => {
    const readLoop = async () => {
        try {
            while (true) {
                const { value, done } = await conn.reader.read();
                if (done) break;
                if (value) {
                    readBuffer += decoder.decode(value);
                }
            }
        } catch {
            // Reader was released, that's fine
        }
    };
    readLoop();
};

// Send a command without waiting for response (fire-and-forget)
export const sendRaw = async (conn: SerialConnection, command: string): Promise<void> => {
    const data = encoder.encode(command + '\n');
    await conn.writer.write(data);
};

// Send a command and wait for response
export const sendCommand = async (
    conn: SerialConnection,
    command: string,
    timeout = 500
): Promise<string> => {
    // Clear buffer before sending
    readBuffer = '';

    // Send command with newline
    const data = encoder.encode(command + '\n');
    await conn.writer.write(data);

    // Wait for response to arrive
    const startTime = Date.now();
    while (Date.now() - startTime < timeout) {
        // Check if we have a complete line
        if (readBuffer.includes('\n')) {
            break;
        }
        await new Promise((r) => setTimeout(r, 10));
    }

    // Parse response from buffer
    const response = readBuffer;
    readBuffer = '';

    const lines = response.split('\n').filter((line) => line.trim() !== '');
    for (const line of lines) {
        const trimmed = line.trim();
        if (trimmed.startsWith('DBG:')) {
            continue; // Skip debug output
        }
        if (trimmed.startsWith('ERR')) {
            throw new Error(`Device error: ${trimmed}`);
        }
        if (trimmed) {
            return trimmed;
        }
    }

    // For commands like CLEAR/SHOW that return OK
    return 'OK';
};

// Get list of previously authorized ports
export const getAuthorizedPorts = async (): Promise<SerialPort[]> => {
    if (!isWebSerialSupported()) {
        return [];
    }
    return navigator.serial.getPorts();
};

// Try to auto-connect to a previously authorized Pico port
export const autoConnect = async (): Promise<SerialConnection | null> => {
    if (!isWebSerialSupported()) {
        return null;
    }

    const ports = await navigator.serial.getPorts();

    // Find a Pico port (vendor ID 0x2e8a)
    for (const port of ports) {
        const info = port.getInfo();
        if (info.usbVendorId === 0x2e8a) {
            try {
                // Check if port is already open
                if (!port.readable || !port.writable) {
                    await port.open({ baudRate: 115200 });
                }

                if (!port.readable || !port.writable) {
                    continue;
                }

                const reader = port.readable.getReader();
                const writer = port.writable.getWriter();

                const conn = { port, reader, writer };
                startReading(conn);
                return conn;
            } catch (e) {
                console.error('Auto-connect failed for port:', e);
                // Port might already be open or in use
            }
        }
    }

    return null;
};
