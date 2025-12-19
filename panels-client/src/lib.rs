use serialport::SerialPort;
use std::io::{BufRead, BufReader, Write};
use std::time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum PanelError {
    #[error("Serial port error: {0}")]
    Serial(#[from] serialport::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Device error: {0}")]
    Device(String),
    #[error("Timeout waiting for response")]
    Timeout,
    #[error("Invalid response: {0}")]
    InvalidResponse(String),
    #[error("CRC mismatch")]
    CrcMismatch,
}

pub type Result<T> = std::result::Result<T, PanelError>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn black() -> Self {
        Self::new(0, 0, 0)
    }

    pub fn white() -> Self {
        Self::new(255, 255, 255)
    }

    pub fn red() -> Self {
        Self::new(255, 0, 0)
    }

    pub fn green() -> Self {
        Self::new(0, 255, 0)
    }

    pub fn blue() -> Self {
        Self::new(0, 0, 255)
    }

    pub fn from_hsv(h: f32, s: f32, v: f32) -> Self {
        let h = h % 360.0;
        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;

        let (r, g, b) = if h < 60.0 {
            (c, x, 0.0)
        } else if h < 120.0 {
            (x, c, 0.0)
        } else if h < 180.0 {
            (0.0, c, x)
        } else if h < 240.0 {
            (0.0, x, c)
        } else if h < 300.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };

        Self::new(
            ((r + m) * 255.0) as u8,
            ((g + m) * 255.0) as u8,
            ((b + m) * 255.0) as u8,
        )
    }
}

/// CRC-16-CCITT calculation for binary frame verification
pub fn crc16_ccitt(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &byte in data {
        crc ^= (byte as u16) << 8;
        for _ in 0..8 {
            if crc & 0x8000 != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// Sender Hub - connects to the RS-485 sender hub via USB serial
pub struct SenderHub {
    port: Box<dyn SerialPort>,
    reader: BufReader<Box<dyn SerialPort>>,
}

impl SenderHub {
    /// Connect to a sender hub on the given serial port
    pub fn connect(port_name: &str) -> Result<Self> {
        let port = serialport::new(port_name, 115200)
            .timeout(Duration::from_millis(500))
            .open()?;

        let reader_port = port.try_clone()?;
        let reader = BufReader::new(reader_port);

        let mut hub = Self { port, reader };

        // Small delay to let firmware settle
        std::thread::sleep(Duration::from_millis(100));

        // Drain any startup messages
        hub.drain_input();

        Ok(hub)
    }

    /// Find and connect to the first available sender hub
    pub fn find() -> Result<Self> {
        let ports = serialport::available_ports()?;

        for port_info in ports {
            if let serialport::SerialPortType::UsbPort(usb) = &port_info.port_type {
                // Check for Pico USB IDs
                if usb.vid == 0x2E8A {
                    match Self::connect(&port_info.port_name) {
                        Ok(hub) => return Ok(hub),
                        Err(e) => eprintln!("Failed to connect to {}: {}", port_info.port_name, e),
                    }
                }
            }
        }

        Err(PanelError::Device("No sender hub found".to_string()))
    }

    /// Drain any pending input from the serial port
    fn drain_input(&mut self) {
        let mut buf = [0u8; 256];
        loop {
            match self.port.read(&mut buf) {
                Ok(0) => break,
                Ok(_) => continue,
                Err(_) => break,
            }
        }
    }

    /// Send a raw command (for debugging)
    pub fn send_raw(&mut self, cmd: &str) -> Result<()> {
        writeln!(self.port, "{}", cmd)?;
        self.port.flush()?;
        Ok(())
    }

    /// Send raw bytes (for binary data)
    pub fn send_raw_bytes(&mut self, data: &[u8]) -> Result<()> {
        self.port.write_all(data)?;
        self.port.flush()?;
        Ok(())
    }

    /// Send command to a specific panel and wait for response
    /// panel_id 0 = broadcast (no response expected)
    fn send_command(&mut self, panel_id: u8, cmd: &str) -> Result<Option<String>> {
        let full_cmd = format!("{} {}", panel_id, cmd);
        writeln!(self.port, "{}", full_cmd)?;
        self.port.flush()?;

        // Broadcast commands don't get responses
        if panel_id == 0 {
            return Ok(None);
        }

        // Read response
        loop {
            let mut response = String::new();
            match self.reader.read_line(&mut response) {
                Ok(0) => return Err(PanelError::Timeout),
                Ok(_) => {
                    let response = response.trim().to_string();

                    // Skip TX echo lines from sender hub
                    if response.starts_with("TX:") {
                        continue;
                    }
                    // Skip RX echo lines
                    if response.starts_with("RX:") {
                        continue;
                    }

                    // Parse response: "[panel_id] [status] [data...]"
                    let parts: Vec<&str> = response.splitn(2, ' ').collect();
                    if parts.len() < 2 {
                        continue;
                    }

                    let resp_id: u8 = parts[0].parse().unwrap_or(0);
                    if resp_id != panel_id {
                        continue; // Response from different panel
                    }

                    let status_and_data = parts[1];
                    if status_and_data.starts_with("err") {
                        return Err(PanelError::Device(status_and_data.to_string()));
                    }

                    return Ok(Some(status_and_data.to_string()));
                }
                Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {
                    return Err(PanelError::Timeout);
                }
                Err(e) => return Err(PanelError::Io(e)),
            }
        }
    }

    /// Send command to all panels (broadcast, no response)
    fn broadcast(&mut self, cmd: &str) -> Result<()> {
        self.send_command(0, cmd)?;
        Ok(())
    }

    /// Get a panel handle for sending commands to a specific panel
    pub fn panel(&mut self, id: u8) -> PanelHandle<'_> {
        PanelHandle { hub: self, id }
    }

    /// Ping a specific panel
    pub fn ping(&mut self, panel_id: u8) -> Result<()> {
        let response = self.send_command(panel_id, "ping")?;
        match response {
            Some(r) if r == "pong" => Ok(()),
            Some(r) => Err(PanelError::InvalidResponse(r)),
            None => Err(PanelError::Timeout),
        }
    }

    /// Get panel info (width, height, orientation)
    pub fn info(&mut self, panel_id: u8) -> Result<(u8, u8, u8)> {
        let response = self.send_command(panel_id, "info?")?;
        match response {
            Some(r) => {
                let parts: Vec<&str> = r.split_whitespace().collect();
                if parts.len() >= 4 && parts[0] == "info" {
                    let w: u8 = parts[1].parse().unwrap_or(10);
                    let h: u8 = parts[2].parse().unwrap_or(10);
                    let o: u8 = parts[3].parse().unwrap_or(0);
                    Ok((w, h, o))
                } else {
                    Err(PanelError::InvalidResponse(r))
                }
            }
            None => Err(PanelError::Timeout),
        }
    }

    /// Set a single pixel on a panel (x, y coordinates)
    pub fn pixel(&mut self, panel_id: u8, x: u8, y: u8, color: Rgb) -> Result<()> {
        let cmd = format!("pixel {} {} {} {} {}", x, y, color.r, color.g, color.b);
        self.send_command(panel_id, &cmd)?;
        Ok(())
    }

    /// Fill entire panel with a color
    pub fn fill(&mut self, panel_id: u8, color: Rgb) -> Result<()> {
        let cmd = format!("fill {} {} {}", color.r, color.g, color.b);
        self.send_command(panel_id, &cmd)?;
        Ok(())
    }

    /// Clear panel (all black)
    pub fn clear(&mut self, panel_id: u8) -> Result<()> {
        self.send_command(panel_id, "clear")?;
        Ok(())
    }

    /// Update display
    pub fn show(&mut self, panel_id: u8) -> Result<()> {
        self.send_command(panel_id, "show")?;
        Ok(())
    }

    /// Set brightness (0-255)
    pub fn brightness(&mut self, panel_id: u8, brightness: u8) -> Result<()> {
        let cmd = format!("bright {}", brightness);
        self.send_command(panel_id, &cmd)?;
        Ok(())
    }

    /// Fill a row with a color
    pub fn row(&mut self, panel_id: u8, y: u8, color: Rgb) -> Result<()> {
        let cmd = format!("row {} {} {} {}", y, color.r, color.g, color.b);
        self.send_command(panel_id, &cmd)?;
        Ok(())
    }

    /// Fill a column with a color
    pub fn col(&mut self, panel_id: u8, x: u8, color: Rgb) -> Result<()> {
        let cmd = format!("col {} {} {} {}", x, color.r, color.g, color.b);
        self.send_command(panel_id, &cmd)?;
        Ok(())
    }

    /// Fill a rectangle with a color
    pub fn rect(&mut self, panel_id: u8, x: u8, y: u8, w: u8, h: u8, color: Rgb) -> Result<()> {
        let cmd = format!("rect {} {} {} {} {} {} {}", x, y, w, h, color.r, color.g, color.b);
        self.send_command(panel_id, &cmd)?;
        Ok(())
    }

    // === Broadcast commands (to all panels) ===

    /// Fill all panels with a color (broadcast)
    pub fn fill_all(&mut self, color: Rgb) -> Result<()> {
        let cmd = format!("fill {} {} {}", color.r, color.g, color.b);
        self.broadcast(&cmd)
    }

    /// Clear all panels (broadcast)
    pub fn clear_all(&mut self) -> Result<()> {
        self.broadcast("clear")
    }

    /// Show on all panels (broadcast)
    pub fn show_all(&mut self) -> Result<()> {
        self.broadcast("show")
    }

    /// Set brightness on all panels (broadcast)
    pub fn brightness_all(&mut self, brightness: u8) -> Result<()> {
        let cmd = format!("bright {}", brightness);
        self.broadcast(&cmd)
    }

    /// Fill a row on all panels (broadcast)
    pub fn row_all(&mut self, y: u8, color: Rgb) -> Result<()> {
        let cmd = format!("row {} {} {} {}", y, color.r, color.g, color.b);
        self.broadcast(&cmd)
    }

    /// Fill a column on all panels (broadcast)
    pub fn col_all(&mut self, x: u8, color: Rgb) -> Result<()> {
        let cmd = format!("col {} {} {} {}", x, color.r, color.g, color.b);
        self.broadcast(&cmd)
    }

    /// Fill a rectangle on all panels (broadcast)
    pub fn rect_all(&mut self, x: u8, y: u8, w: u8, h: u8, color: Rgb) -> Result<()> {
        let cmd = format!("rect {} {} {} {} {} {} {}", x, y, w, h, color.r, color.g, color.b);
        self.broadcast(&cmd)
    }

    /// Set a pixel on all panels (broadcast)
    pub fn pixel_all(&mut self, x: u8, y: u8, color: Rgb) -> Result<()> {
        let cmd = format!("pixel {} {} {} {} {}", x, y, color.r, color.g, color.b);
        self.broadcast(&cmd)
    }

    // === Binary frame transfer ===

    /// Send a full frame to a panel using binary transfer
    /// pixels: 10x10 array of RGB values in row-major order (100 pixels)
    /// auto_show: if true, panel will call show automatically after receiving
    pub fn send_frame(&mut self, panel_id: u8, pixels: &[Rgb; 100], auto_show: bool) -> Result<()> {
        let flags = if auto_show { 1 } else { 0 };

        // Send frame command
        let cmd = format!("{} frame {}\n", panel_id, flags);
        self.port.write_all(cmd.as_bytes())?;
        self.port.flush()?;

        // Build pixel data (300 bytes: 100 pixels * 3 RGB bytes)
        let mut pixel_data = [0u8; 300];
        for (i, pixel) in pixels.iter().enumerate() {
            pixel_data[i * 3] = pixel.r;
            pixel_data[i * 3 + 1] = pixel.g;
            pixel_data[i * 3 + 2] = pixel.b;
        }

        // Calculate CRC
        let crc = crc16_ccitt(&pixel_data);

        // Build binary packet: SYNC + LEN(2) + DATA(300) + CRC(2)
        let mut packet = Vec::with_capacity(305);
        packet.push(0xAA); // SYNC
        packet.push(0x01); // LEN_H (300 = 0x012C)
        packet.push(0x2C); // LEN_L
        packet.extend_from_slice(&pixel_data);
        packet.push((crc >> 8) as u8); // CRC_H
        packet.push((crc & 0xFF) as u8); // CRC_L

        // Send binary packet
        self.port.write_all(&packet)?;
        self.port.flush()?;

        // Wait for response if not broadcast
        if panel_id != 0 {
            let response = loop {
                let mut line = String::new();
                match self.reader.read_line(&mut line) {
                    Ok(0) => return Err(PanelError::Timeout),
                    Ok(_) => {
                        let line = line.trim();
                        if line.starts_with("TX:") || line.starts_with("RX:") {
                            continue;
                        }
                        break line.to_string();
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {
                        return Err(PanelError::Timeout);
                    }
                    Err(e) => return Err(PanelError::Io(e)),
                }
            };

            let parts: Vec<&str> = response.splitn(2, ' ').collect();
            if parts.len() >= 2 {
                if parts[1].starts_with("err crc") {
                    return Err(PanelError::CrcMismatch);
                } else if parts[1].starts_with("err") {
                    return Err(PanelError::Device(parts[1].to_string()));
                }
            }
        }

        Ok(())
    }

    /// Send frame from a 2D array (more convenient API)
    pub fn send_frame_2d(&mut self, panel_id: u8, pixels: &[[Rgb; 10]; 10], auto_show: bool) -> Result<()> {
        let mut flat = [Rgb::black(); 100];
        for (y, row) in pixels.iter().enumerate() {
            for (x, &pixel) in row.iter().enumerate() {
                flat[y * 10 + x] = pixel;
            }
        }
        self.send_frame(panel_id, &flat, auto_show)
    }
}

/// Handle to send commands to a specific panel
pub struct PanelHandle<'a> {
    hub: &'a mut SenderHub,
    id: u8,
}

impl<'a> PanelHandle<'a> {
    pub fn ping(&mut self) -> Result<()> {
        self.hub.ping(self.id)
    }

    pub fn info(&mut self) -> Result<(u8, u8, u8)> {
        self.hub.info(self.id)
    }

    pub fn pixel(&mut self, x: u8, y: u8, color: Rgb) -> Result<()> {
        self.hub.pixel(self.id, x, y, color)
    }

    pub fn fill(&mut self, color: Rgb) -> Result<()> {
        self.hub.fill(self.id, color)
    }

    pub fn clear(&mut self) -> Result<()> {
        self.hub.clear(self.id)
    }

    pub fn show(&mut self) -> Result<()> {
        self.hub.show(self.id)
    }

    pub fn brightness(&mut self, b: u8) -> Result<()> {
        self.hub.brightness(self.id, b)
    }

    pub fn row(&mut self, y: u8, color: Rgb) -> Result<()> {
        self.hub.row(self.id, y, color)
    }

    pub fn col(&mut self, x: u8, color: Rgb) -> Result<()> {
        self.hub.col(self.id, x, color)
    }

    pub fn rect(&mut self, x: u8, y: u8, w: u8, h: u8, color: Rgb) -> Result<()> {
        self.hub.rect(self.id, x, y, w, h, color)
    }

    pub fn send_frame(&mut self, pixels: &[Rgb; 100], auto_show: bool) -> Result<()> {
        self.hub.send_frame(self.id, pixels, auto_show)
    }

    pub fn send_frame_2d(&mut self, pixels: &[[Rgb; 10]; 10], auto_show: bool) -> Result<()> {
        self.hub.send_frame_2d(self.id, pixels, auto_show)
    }

    /// Convenience: fill and immediately show
    pub fn fill_show(&mut self, color: Rgb) -> Result<()> {
        self.fill(color)?;
        self.show()
    }

    /// Convenience: clear and immediately show
    pub fn clear_show(&mut self) -> Result<()> {
        self.clear()?;
        self.show()
    }
}

/// List available serial ports that might be sender hubs
pub fn list_ports() -> Result<Vec<String>> {
    let ports = serialport::available_ports()?;
    Ok(ports
        .into_iter()
        .filter(|p| {
            matches!(
                &p.port_type,
                serialport::SerialPortType::UsbPort(usb) if usb.vid == 0x2E8A
            )
        })
        .map(|p| p.port_name)
        .collect())
}

// === Legacy compatibility layer ===
// These types maintain backward compatibility with old examples

/// Panel layout types for mapping (x, y) coordinates to LED indices
/// Note: With the new protocol, the receiver handles layout mapping internally.
/// This is kept for reference and potential client-side operations.
#[derive(Clone, Copy, Debug, Default)]
pub enum Layout {
    #[default]
    Hoibe,
    Sangria,
}

/// Hoibe layout: 10x10 grid, LED indices by (row, col)
pub const HOIBE_LAYOUT: [[usize; 10]; 10] = [
    [9, 10, 25, 26, 27, 28, 29, 30, 31, 32],
    [8, 11, 24, 93, 92, 79, 78, 65, 64, 33],
    [7, 12, 23, 94, 91, 80, 77, 66, 63, 34],
    [6, 13, 22, 95, 90, 81, 76, 67, 62, 35],
    [5, 14, 21, 96, 89, 82, 75, 68, 61, 36],
    [4, 15, 20, 97, 88, 83, 74, 69, 60, 37],
    [3, 16, 19, 98, 87, 84, 73, 70, 59, 38],
    [2, 17, 18, 99, 86, 85, 72, 71, 58, 39],
    [1, 50, 51, 52, 53, 54, 55, 56, 57, 40],
    [0, 49, 48, 47, 46, 45, 44, 43, 42, 41],
];

/// Sangria layout: 5x20 grid
pub const SANGRIA_LAYOUT: [[usize; 20]; 5] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19],
    [49, 48, 47, 46, 45, 44, 43, 42, 41, 40, 39, 38, 37, 36, 35, 32, 31, 28, 27, 20],
    [50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 34, 33, 30, 29, 26, 21],
    [99, 96, 95, 92, 91, 88, 87, 84, 83, 80, 79, 76, 75, 64, 65, 66, 67, 68, 25, 22],
    [98, 97, 94, 93, 90, 89, 86, 85, 82, 81, 78, 77, 74, 73, 72, 71, 70, 69, 24, 23],
];

impl Layout {
    pub fn index(&self, x: usize, y: usize) -> Option<usize> {
        match self {
            Layout::Hoibe => {
                if y < 10 && x < 10 {
                    Some(HOIBE_LAYOUT[y][x])
                } else {
                    None
                }
            }
            Layout::Sangria => {
                if y < 5 && x < 20 {
                    Some(SANGRIA_LAYOUT[y][x])
                } else {
                    None
                }
            }
        }
    }

    pub fn width(&self) -> usize {
        match self {
            Layout::Hoibe => 10,
            Layout::Sangria => 20,
        }
    }

    pub fn height(&self) -> usize {
        match self {
            Layout::Hoibe => 10,
            Layout::Sangria => 5,
        }
    }
}

// Type alias for backward compatibility
pub type Panel = SenderHub;
