use serialport::SerialPort;
use std::io::{Read, Write};
use std::time::Duration;

const SYNC_BYTE: u8 = 0xAA;
const CMD_INFO: u8 = 0x10;

fn crc8(data: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &byte in data {
        crc ^= byte;
        for _ in 0..8 {
            if crc & 0x80 != 0 {
                crc = (crc << 1) ^ 0x07;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let port_name = "/dev/ttyACM0";  // Sender hub

    println!("Opening {}...", port_name);
    let mut port = serialport::new(port_name, 115200)
        .timeout(Duration::from_millis(500))
        .open()?;

    std::thread::sleep(Duration::from_millis(100));

    // Drain any pending data
    let mut drain_buf = [0u8; 256];
    while port.read(&mut drain_buf).unwrap_or(0) > 0 {}

    println!("Sending INFO command to panel ID 1...\n");

    // Build INFO packet for panel ID 5
    let panel_id: u8 = 5;
    let len: u16 = 6; // SYNC + LEN(2) + CMD + ID + CRC
    let mut pkt = Vec::new();
    pkt.push(SYNC_BYTE);
    pkt.push((len >> 8) as u8);
    pkt.push((len & 0xFF) as u8);
    pkt.push(CMD_INFO);
    pkt.push(panel_id);
    let crc = crc8(&pkt[1..]);
    pkt.push(crc);

    println!("TX: {:02X?}", pkt);
    port.write_all(&pkt)?;
    port.flush()?;

    println!("\nWaiting for response...");
    std::thread::sleep(Duration::from_millis(50));

    // Try to read any response
    let mut buf = [0u8; 64];
    let mut total_read = 0;

    for attempt in 0..5 {
        match port.read(&mut buf[total_read..]) {
            Ok(n) if n > 0 => {
                println!("Read {} bytes: {:02X?}", n, &buf[total_read..total_read+n]);
                total_read += n;
            }
            Ok(_) => {
                println!("Attempt {}: No data", attempt + 1);
            }
            Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {
                println!("Attempt {}: Timeout", attempt + 1);
            }
            Err(e) => {
                println!("Attempt {}: Error: {}", attempt + 1, e);
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }

    if total_read > 0 {
        println!("\nTotal received: {:02X?}", &buf[..total_read]);
    } else {
        println!("\nNo response received.");
        println!("\nPossible issues:");
        println!("  - Panel not connected to RS-485 bus");
        println!("  - Panel not powered");
        println!("  - Panel ID not set to 1");
        println!("  - RS-485 wiring issue (A/B swapped?)");
    }

    Ok(())
}
