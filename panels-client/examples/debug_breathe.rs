use panels_client::{Panel, Rgb};
use std::io::{BufRead, BufReader, Write};
use std::time::{Duration, Instant};

fn main() -> panels_client::Result<()> {
    // Find and connect to panel
    let ports = serialport::available_ports()?;
    let port_name = ports
        .iter()
        .find(|p| {
            matches!(
                &p.port_type,
                serialport::SerialPortType::UsbPort(usb) if usb.vid == 0x2E8A
            )
        })
        .map(|p| p.port_name.clone())
        .ok_or_else(|| panels_client::PanelError::Device("No panel found".to_string()))?;

    println!("Connecting to {}...", port_name);

    let mut port = serialport::new(&port_name, 115200)
        .timeout(Duration::from_secs(2))
        .open()?;

    let mut reader = BufReader::new(port.try_clone()?);

    // Helper to send command and read response (just one line for OK/ERR)
    let send_cmd = |port: &mut Box<dyn serialport::SerialPort>,
                    reader: &mut BufReader<Box<dyn serialport::SerialPort>>,
                    cmd: &str|
     -> std::io::Result<String> {
        writeln!(port, "{}", cmd)?;
        port.flush()?;

        let mut line = String::new();

        // Read lines until we get OK or ERR (skip debug lines)
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) => return Ok("".to_string()),
                Ok(_) => {
                    let trimmed = line.trim();
                    if trimmed.starts_with("DBG:") {
                        // Print debug output immediately
                        println!("{}", trimmed);
                        continue;
                    }
                    if trimmed == "OK" || trimmed.starts_with("ERR") || trimmed.starts_with("DEBUG:") || trimmed == "PONG" {
                        return Ok(trimmed.to_string());
                    }
                    // Skip other unexpected lines
                }
                Err(e) if e.kind() == std::io::ErrorKind::TimedOut => return Ok("TIMEOUT".to_string()),
                Err(e) => return Err(e),
            }
        }
    };

    // Small delay to let firmware settle
    std::thread::sleep(Duration::from_millis(100));

    // Ping to verify connection
    let resp = send_cmd(&mut port, &mut reader, "PING")?;
    println!("PING response: {}", resp);

    // Enable debug mode
    let resp = send_cmd(&mut port, &mut reader, "DEBUG")?;
    println!("DEBUG response: {}", resp);

    println!("\nBreathing with debug output... Press Ctrl+C to exit.\n");

    let start = Instant::now();

    loop {
        let elapsed = start.elapsed().as_secs_f32();

        // Sine wave for smooth breathing: 0 to 1 to 0, period = 4 seconds
        let brightness = ((elapsed * std::f32::consts::PI / 2.0).sin() + 1.0) / 2.0;
        let b = (255.0 * brightness) as u8;

        // Fill (debug output is printed by send_cmd)
        send_cmd(&mut port, &mut reader, &format!("FILL {} {} {}", b, b, b))?;

        // Show (debug output is printed by send_cmd)
        send_cmd(&mut port, &mut reader, "SHOW")?;

        // ~60 FPS
        std::thread::sleep(Duration::from_millis(16));
    }
}
