//! LED Panel Client Library - Binary Protocol
//!
//! Protocol: [SYNC 0xAA][LEN][CMD][PANEL_ID][PARAMS...][CRC8]

use serialport::SerialPort;
use std::io::Write;
use std::time::Duration;

// Protocol constants
const SYNC_BYTE: u8 = 0xAA;

// Commands
const CMD_PING: u8 = 0x01;
const CMD_FILL: u8 = 0x02;
const CMD_CLEAR: u8 = 0x03;
const CMD_SHOW: u8 = 0x04;
const CMD_BRIGHT: u8 = 0x05;
const CMD_PIXEL: u8 = 0x06;
const CMD_ROW: u8 = 0x07;
const CMD_COL: u8 = 0x08;
const CMD_RECT: u8 = 0x09;
const CMD_FRAME: u8 = 0x0A;
const CMD_FRAME_RLE: u8 = 0x0B;
const CMD_INFO: u8 = 0x10;
const CMD_ID_SET: u8 = 0x11;
const CMD_ID_GET: u8 = 0x12;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Serial error: {0}")]
    Serial(#[from] serialport::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Device error: {0}")]
    Device(String),
    #[error("Timeout")]
    Timeout,
    #[error("CRC mismatch")]
    CrcMismatch,
}

pub type Result<T> = std::result::Result<T, Error>;

/// RGB color
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub const fn black() -> Self { Self::new(0, 0, 0) }
    pub const fn white() -> Self { Self::new(255, 255, 255) }
    pub const fn red() -> Self { Self::new(255, 0, 0) }
    pub const fn green() -> Self { Self::new(0, 255, 0) }
    pub const fn blue() -> Self { Self::new(0, 0, 255) }

    pub fn from_hsv(h: f32, s: f32, v: f32) -> Self {
        let h = h % 360.0;
        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;
        let (r, g, b) = match (h / 60.0) as u8 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        Self::new(
            ((r + m) * 255.0) as u8,
            ((g + m) * 255.0) as u8,
            ((b + m) * 255.0) as u8,
        )
    }
}

/// CRC-8 (polynomial 0x07)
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

/// Panel controller hub
pub struct Hub {
    port: Box<dyn SerialPort>,
}

impl Hub {
    /// Connect to hub on given port
    pub fn connect(port_name: &str) -> Result<Self> {
        let port = serialport::new(port_name, 115200)
            .timeout(Duration::from_millis(100))
            .open()?;
        let mut hub = Self { port };
        std::thread::sleep(Duration::from_millis(50));
        hub.drain();
        Ok(hub)
    }

    /// Find and connect to first available hub
    pub fn find() -> Result<Self> {
        for port in serialport::available_ports()? {
            if let serialport::SerialPortType::UsbPort(usb) = &port.port_type {
                if usb.vid == 0x2E8A {
                    if let Ok(hub) = Self::connect(&port.port_name) {
                        return Ok(hub);
                    }
                }
            }
        }
        Err(Error::Device("No hub found".into()))
    }

    fn drain(&mut self) {
        let mut buf = [0u8; 256];
        while self.port.read(&mut buf).unwrap_or(0) > 0 {}
    }

    /// Build and send a packet
    fn send(&mut self, cmd: u8, panel_id: u8, params: &[u8]) -> Result<()> {
        let len = 6 + params.len() as u16; // SYNC + LEN(2) + CMD + ID + params + CRC
        let mut pkt = Vec::with_capacity(len as usize);
        pkt.push(SYNC_BYTE);
        pkt.push((len >> 8) as u8);   // LEN high byte
        pkt.push((len & 0xFF) as u8); // LEN low byte
        pkt.push(cmd);
        pkt.push(panel_id);
        pkt.extend_from_slice(params);
        let crc = crc8(&pkt[1..]); // CRC over everything except SYNC
        pkt.push(crc);
        self.port.write_all(&pkt)?;
        self.port.flush()?;
        Ok(())
    }

    // === Targeted commands (to specific panel) ===

    pub fn ping(&mut self, id: u8) -> Result<()> {
        self.send(CMD_PING, id, &[])
    }

    pub fn fill(&mut self, id: u8, color: Rgb) -> Result<()> {
        self.send(CMD_FILL, id, &[color.r, color.g, color.b])
    }

    pub fn clear(&mut self, id: u8) -> Result<()> {
        self.send(CMD_CLEAR, id, &[])
    }

    pub fn show(&mut self, id: u8) -> Result<()> {
        self.send(CMD_SHOW, id, &[])
    }

    pub fn brightness(&mut self, id: u8, b: u8) -> Result<()> {
        self.send(CMD_BRIGHT, id, &[b])
    }

    pub fn pixel(&mut self, id: u8, x: u8, y: u8, color: Rgb) -> Result<()> {
        self.send(CMD_PIXEL, id, &[x, y, color.r, color.g, color.b])
    }

    pub fn row(&mut self, id: u8, y: u8, color: Rgb) -> Result<()> {
        self.send(CMD_ROW, id, &[y, color.r, color.g, color.b])
    }

    pub fn col(&mut self, id: u8, x: u8, color: Rgb) -> Result<()> {
        self.send(CMD_COL, id, &[x, color.r, color.g, color.b])
    }

    pub fn rect(&mut self, id: u8, x: u8, y: u8, w: u8, h: u8, color: Rgb) -> Result<()> {
        self.send(CMD_RECT, id, &[x, y, w, h, color.r, color.g, color.b])
    }

    /// Send full frame (100 pixels)
    /// flags: 0x01 = auto-show
    pub fn frame(&mut self, id: u8, pixels: &[Rgb; 100], flags: u8) -> Result<()> {
        let mut params = Vec::with_capacity(301);
        params.push(flags);
        for p in pixels {
            params.push(p.r);
            params.push(p.g);
            params.push(p.b);
        }
        self.send(CMD_FRAME, id, &params)
    }

    /// Send frame from 2D array
    pub fn frame_2d(&mut self, id: u8, pixels: &[[Rgb; 10]; 10], flags: u8) -> Result<()> {
        let mut flat = [Rgb::black(); 100];
        for (y, row) in pixels.iter().enumerate() {
            for (x, &p) in row.iter().enumerate() {
                flat[y * 10 + x] = p;
            }
        }
        self.frame(id, &flat, flags)
    }

    /// Send RLE-compressed frame (efficient for solid colors)
    /// Data format: [count, r, g, b, count, r, g, b, ...]
    pub fn frame_rle(&mut self, id: u8, rle_data: &[u8], flags: u8) -> Result<()> {
        let mut params = Vec::with_capacity(1 + rle_data.len());
        params.push(flags);
        params.extend_from_slice(rle_data);
        self.send(CMD_FRAME_RLE, id, &params)
    }

    /// Fill with RLE (most efficient for solid colors)
    pub fn fill_rle(&mut self, id: u8, color: Rgb, auto_show: bool) -> Result<()> {
        let flags = if auto_show { 0x01 } else { 0x00 };
        self.frame_rle(id, &[100, color.r, color.g, color.b], flags)
    }

    pub fn info(&mut self, id: u8) -> Result<()> {
        self.send(CMD_INFO, id, &[])
    }

    pub fn set_id(&mut self, current_id: u8, new_id: u8) -> Result<()> {
        self.send(CMD_ID_SET, current_id, &[new_id])
    }

    pub fn get_id(&mut self, id: u8) -> Result<()> {
        self.send(CMD_ID_GET, id, &[])
    }

    // === Broadcast commands (to all panels, id=0) ===

    pub fn fill_all(&mut self, color: Rgb) -> Result<()> {
        self.fill(0, color)
    }

    pub fn clear_all(&mut self) -> Result<()> {
        self.clear(0)
    }

    pub fn show_all(&mut self) -> Result<()> {
        self.show(0)
    }

    pub fn brightness_all(&mut self, b: u8) -> Result<()> {
        self.brightness(0, b)
    }

    pub fn pixel_all(&mut self, x: u8, y: u8, color: Rgb) -> Result<()> {
        self.pixel(0, x, y, color)
    }

    pub fn row_all(&mut self, y: u8, color: Rgb) -> Result<()> {
        self.row(0, y, color)
    }

    pub fn col_all(&mut self, x: u8, color: Rgb) -> Result<()> {
        self.col(0, x, color)
    }

    pub fn rect_all(&mut self, x: u8, y: u8, w: u8, h: u8, color: Rgb) -> Result<()> {
        self.rect(0, x, y, w, h, color)
    }

    pub fn frame_all(&mut self, pixels: &[Rgb; 100], flags: u8) -> Result<()> {
        self.frame(0, pixels, flags)
    }

    pub fn frame_2d_all(&mut self, pixels: &[[Rgb; 10]; 10], flags: u8) -> Result<()> {
        self.frame_2d(0, pixels, flags)
    }

    // === Convenience methods ===

    /// Fill and show in one call
    pub fn fill_show(&mut self, id: u8, color: Rgb) -> Result<()> {
        self.fill(id, color)?;
        self.show(id)
    }

    /// Fill all and show
    pub fn fill_show_all(&mut self, color: Rgb) -> Result<()> {
        self.fill_all(color)?;
        self.show_all()
    }

    /// Clear and show
    pub fn clear_show(&mut self, id: u8) -> Result<()> {
        self.clear(id)?;
        self.show(id)
    }

    /// Clear all and show
    pub fn clear_show_all(&mut self) -> Result<()> {
        self.clear_all()?;
        self.show_all()
    }

    /// Get a panel handle for cleaner API
    pub fn panel(&mut self, id: u8) -> Panel<'_> {
        Panel { hub: self, id }
    }
}

/// Handle to a specific panel
pub struct Panel<'a> {
    hub: &'a mut Hub,
    id: u8,
}

impl<'a> Panel<'a> {
    pub fn ping(&mut self) -> Result<()> { self.hub.ping(self.id) }
    pub fn fill(&mut self, color: Rgb) -> Result<()> { self.hub.fill(self.id, color) }
    pub fn clear(&mut self) -> Result<()> { self.hub.clear(self.id) }
    pub fn show(&mut self) -> Result<()> { self.hub.show(self.id) }
    pub fn brightness(&mut self, b: u8) -> Result<()> { self.hub.brightness(self.id, b) }
    pub fn pixel(&mut self, x: u8, y: u8, color: Rgb) -> Result<()> {
        self.hub.pixel(self.id, x, y, color)
    }
    pub fn row(&mut self, y: u8, color: Rgb) -> Result<()> { self.hub.row(self.id, y, color) }
    pub fn col(&mut self, x: u8, color: Rgb) -> Result<()> { self.hub.col(self.id, x, color) }
    pub fn rect(&mut self, x: u8, y: u8, w: u8, h: u8, color: Rgb) -> Result<()> {
        self.hub.rect(self.id, x, y, w, h, color)
    }
    pub fn frame(&mut self, pixels: &[Rgb; 100], flags: u8) -> Result<()> {
        self.hub.frame(self.id, pixels, flags)
    }
    pub fn frame_2d(&mut self, pixels: &[[Rgb; 10]; 10], flags: u8) -> Result<()> {
        self.hub.frame_2d(self.id, pixels, flags)
    }
    pub fn fill_show(&mut self, color: Rgb) -> Result<()> {
        self.hub.fill_show(self.id, color)
    }
    pub fn clear_show(&mut self) -> Result<()> {
        self.hub.clear_show(self.id)
    }
}

/// List available serial ports (Pico devices)
pub fn list_ports() -> Result<Vec<String>> {
    Ok(serialport::available_ports()?
        .into_iter()
        .filter(|p| matches!(&p.port_type, serialport::SerialPortType::UsbPort(u) if u.vid == 0x2E8A))
        .map(|p| p.port_name)
        .collect())
}
