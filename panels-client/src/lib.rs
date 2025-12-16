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
}

pub type Result<T> = std::result::Result<T, PanelError>;

#[derive(Clone, Copy, Debug, Default)]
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
}

pub struct Panel {
    port: Box<dyn SerialPort>,
    reader: BufReader<Box<dyn SerialPort>>,
    layout: Layout,
}

impl Panel {
    /// Connect to a panel on the given serial port
    pub fn connect(port_name: &str) -> Result<Self> {
        let port = serialport::new(port_name, 115200)
            .timeout(Duration::from_secs(2))
            .open()?;

        let reader_port = port.try_clone()?;
        let reader = BufReader::new(reader_port);

        let mut panel = Self { port, reader, layout: Layout::default() };

        // Small delay to let firmware settle
        std::thread::sleep(Duration::from_millis(100));

        // Verify connection with ping
        panel.ping()?;

        Ok(panel)
    }

    /// Find and connect to the first available panel
    pub fn find() -> Result<Self> {
        let ports = serialport::available_ports()?;

        for port_info in ports {
            // Try to connect to USB serial devices
            if let serialport::SerialPortType::UsbPort(usb) = &port_info.port_type {
                // Check for Pico USB IDs
                if usb.vid == 0x2E8A {
                    match Self::connect(&port_info.port_name) {
                        Ok(panel) => return Ok(panel),
                        Err(e) => eprintln!("Failed to connect to {}: {}", port_info.port_name, e),
                    }
                }
            }
        }

        Err(PanelError::Device("No panel found".to_string()))
    }

    fn send_command(&mut self, cmd: &str) -> Result<String> {
        // Send command
        writeln!(self.port, "{}", cmd)?;
        self.port.flush()?;

        // Read response, skipping any debug lines
        loop {
            let mut response = String::new();
            self.reader.read_line(&mut response)?;
            let response = response.trim().to_string();

            // Skip debug output lines
            if response.starts_with("DBG:") {
                continue;
            }

            if response.starts_with("ERR") {
                return Err(PanelError::Device(response));
            }

            return Ok(response);
        }
    }

    /// Ping the panel to check connection
    pub fn ping(&mut self) -> Result<()> {
        // Retry a few times in case of leftover garbage in buffer
        for _ in 0..3 {
            let response = self.send_command("PING")?;
            if response == "PONG" {
                return Ok(());
            }
            // Empty response means garbage, try again
            if response.is_empty() {
                continue;
            }
            return Err(PanelError::InvalidResponse(response));
        }
        Err(PanelError::InvalidResponse("empty after retries".to_string()))
    }

    /// Get the number of LEDs on the panel
    pub fn led_count(&mut self) -> Result<usize> {
        let response = self.send_command("COUNT")?;
        response
            .parse()
            .map_err(|_| PanelError::InvalidResponse(response))
    }

    /// Set the active LED count (runtime configuration, no reflash needed)
    pub fn set_led_count(&mut self, count: usize) -> Result<()> {
        let response = self.send_command(&format!("SETCOUNT {}", count))?;
        if response.starts_with("OK:") {
            Ok(())
        } else {
            Err(PanelError::Device(response))
        }
    }

    /// Set a single LED color (does not update display until show() is called)
    pub fn set(&mut self, index: usize, color: Rgb) -> Result<()> {
        self.send_command(&format!("SET {} {} {} {}", index, color.r, color.g, color.b))?;
        Ok(())
    }

    /// Fill all LEDs with a color (does not update display until show() is called)
    pub fn fill(&mut self, color: Rgb) -> Result<()> {
        self.send_command(&format!("FILL {} {} {}", color.r, color.g, color.b))?;
        Ok(())
    }

    /// Clear all LEDs (set to black, does not update display until show() is called)
    pub fn clear(&mut self) -> Result<()> {
        self.send_command("CLEAR")?;
        Ok(())
    }

    /// Update the LED display with the current buffer
    pub fn show(&mut self) -> Result<()> {
        self.send_command("SHOW")?;
        Ok(())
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

    /// Convenience: set and immediately show
    pub fn set_show(&mut self, index: usize, color: Rgb) -> Result<()> {
        self.set(index, color)?;
        self.show()
    }

    /// Reboot the panel into USB bootloader mode for flashing
    pub fn reboot_to_bootloader(&mut self) -> Result<()> {
        // Send reboot command - device will disconnect
        let _ = writeln!(self.port, "REBOOT");
        let _ = self.port.flush();
        Ok(())
    }

    /// Get the panel width in pixels
    pub fn width(&self) -> usize {
        self.layout.width()
    }

    /// Get the panel height in pixels
    pub fn height(&self) -> usize {
        self.layout.height()
    }

    /// Fill an entire row with a color (does not update display until show() is called)
    /// Row 0 is at the top, row (height-1) is at the bottom
    pub fn fill_row(&mut self, row: usize, color: Rgb) -> Result<()> {
        if row >= self.layout.height() {
            return Err(PanelError::Device(format!("Row {} out of bounds", row)));
        }
        for col in 0..self.layout.width() {
            if let Some(index) = self.layout.index(col, row) {
                self.set(index, color)?;
            }
        }
        Ok(())
    }

    /// Fill an entire column with a color (does not update display until show() is called)
    pub fn fill_col(&mut self, col: usize, color: Rgb) -> Result<()> {
        if col >= self.layout.width() {
            return Err(PanelError::Device(format!("Column {} out of bounds", col)));
        }
        for row in 0..self.layout.height() {
            if let Some(index) = self.layout.index(col, row) {
                self.set(index, color)?;
            }
        }
        Ok(())
    }
}

/// List available serial ports that might be panels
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

/// Panel layout types for mapping (x, y) coordinates to LED indices
#[derive(Clone, Copy, Debug, Default)]
pub enum Layout {
    /// Hoibe panel layout (10x10)
    #[default]
    Hoibe,
    /// Sangria panel layout (5x20)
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

/// Sangria layout: 5x20 grid, LED indices by (row, col)
pub const SANGRIA_LAYOUT: [[usize; 20]; 5] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19],
    [49, 48, 47, 46, 45, 44, 43, 42, 41, 40, 39, 38, 37, 36, 35, 32, 31, 28, 27, 20],
    [50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 34, 33, 30, 29, 26, 21],
    [99, 96, 95, 92, 91, 88, 87, 84, 83, 80, 79, 76, 75, 64, 65, 66, 67, 68, 25, 22],
    [98, 97, 94, 93, 90, 89, 86, 85, 82, 81, 78, 77, 74, 73, 72, 71, 70, 69, 24, 23],
];

impl Layout {
    /// Get the LED index for a given (x, y) coordinate
    /// Returns None if coordinates are out of bounds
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

    /// Get panel width in pixels
    pub fn width(&self) -> usize {
        match self {
            Layout::Hoibe => 10,
            Layout::Sangria => 20,
        }
    }

    /// Get panel height in pixels
    pub fn height(&self) -> usize {
        match self {
            Layout::Hoibe => 10,
            Layout::Sangria => 5,
        }
    }
}

/// Rotation of a panel (which numbered edge is up)
/// Edge numbers go 0, 1, 2, 3 counter-clockwise
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rotation {
    #[default]
    R0 = 0, // Edge 0 up (default)
    R1 = 1, // Edge 1 up (90° CCW)
    R2 = 2, // Edge 2 up (180°)
    R3 = 3, // Edge 3 up (270° CCW)
}

impl Rotation {
    /// Transform local panel coordinates based on rotation
    /// Input: (x, y) in rotated space, panel_size (assumes square)
    /// Output: (x, y) in physical panel space
    pub fn transform(&self, x: usize, y: usize, size: usize) -> (usize, usize) {
        let max = size - 1;
        match self {
            Rotation::R0 => (x, y),
            Rotation::R1 => (max - y, x),      // 90° CCW
            Rotation::R2 => (max - x, max - y),
            Rotation::R3 => (y, max - x),      // 270° CCW (90° CW)
        }
    }
}

/// Configuration for a single panel in a multi-panel setup
#[derive(Clone, Copy, Debug)]
pub struct PanelConfig {
    /// X offset of this panel in the combined display
    pub x_offset: usize,
    /// Y offset of this panel in the combined display
    pub y_offset: usize,
    /// Rotation of this panel
    pub rotation: Rotation,
    /// LED index offset (calculated automatically based on chain order)
    led_offset: usize,
    /// Layout type for this panel
    pub layout: Layout,
}

impl PanelConfig {
    /// Create a new panel config. Panels are specified in chain order
    /// (first panel in vec = first in LED chain = LED indices 0-99)
    pub fn new(x_offset: usize, y_offset: usize, rotation: Rotation) -> Self {
        Self {
            x_offset,
            y_offset,
            rotation,
            led_offset: 0, // Calculated by MultiPanelDisplay
            layout: Layout::Hoibe,
        }
    }

    /// Create with a specific layout
    pub fn with_layout(x_offset: usize, y_offset: usize, rotation: Rotation, layout: Layout) -> Self {
        Self {
            x_offset,
            y_offset,
            rotation,
            led_offset: 0,
            layout,
        }
    }

    /// Get the number of LEDs in this panel
    pub fn led_count(&self) -> usize {
        self.layout.width() * self.layout.height()
    }

    /// Get width of this panel (accounting for rotation)
    pub fn width(&self) -> usize {
        match self.rotation {
            Rotation::R0 | Rotation::R2 => self.layout.width(),
            Rotation::R1 | Rotation::R3 => self.layout.height(),
        }
    }

    /// Get height of this panel (accounting for rotation)
    pub fn height(&self) -> usize {
        match self.rotation {
            Rotation::R0 | Rotation::R2 => self.layout.height(),
            Rotation::R1 | Rotation::R3 => self.layout.width(),
        }
    }
}

/// Multi-panel display configuration
pub struct MultiPanelDisplay {
    panels: Vec<PanelConfig>,
    width: usize,
    height: usize,
}

impl MultiPanelDisplay {
    /// Create a new multi-panel display from panel configurations.
    /// Panels must be in chain order (first panel = LED indices 0-99, etc.)
    pub fn new(panels: Vec<PanelConfig>) -> Self {
        // Calculate LED offsets based on chain order
        let mut panels_with_offsets = panels;
        let mut offset = 0;
        for panel in &mut panels_with_offsets {
            panel.led_offset = offset;
            offset += panel.led_count();
        }

        let width = panels_with_offsets.iter()
            .map(|p| p.x_offset + p.width())
            .max()
            .unwrap_or(0);
        let height = panels_with_offsets.iter()
            .map(|p| p.y_offset + p.height())
            .max()
            .unwrap_or(0);
        Self { panels: panels_with_offsets, width, height }
    }

    /// Get combined display width
    pub fn width(&self) -> usize {
        self.width
    }

    /// Get combined display height
    pub fn height(&self) -> usize {
        self.height
    }

    /// Get total LED count across all panels
    pub fn total_leds(&self) -> usize {
        self.panels.iter()
            .map(|p| p.led_offset + p.led_count())
            .max()
            .unwrap_or(0)
    }

    /// Convert global (x, y) to LED index
    /// Returns None if coordinate is not on any panel
    pub fn global_to_led(&self, x: usize, y: usize) -> Option<usize> {
        for panel in &self.panels {
            // Check if this coordinate is within this panel's bounds
            if x >= panel.x_offset && x < panel.x_offset + panel.width()
                && y >= panel.y_offset && y < panel.y_offset + panel.height()
            {
                // Convert to local panel coordinates
                let local_x = x - panel.x_offset;
                let local_y = y - panel.y_offset;

                // Apply rotation to get physical panel coordinates
                let size = panel.layout.width(); // Assumes square panels
                let (phys_x, phys_y) = panel.rotation.transform(local_x, local_y, size);

                // Get LED index within panel and add offset
                if let Some(local_idx) = panel.layout.index(phys_x, phys_y) {
                    return Some(panel.led_offset + local_idx);
                }
            }
        }
        None
    }
}

impl Panel {
    /// Configure the panel for a multi-panel display.
    /// This sets the LED count in the firmware to match the total LEDs needed.
    pub fn configure_for_display(&mut self, display: &MultiPanelDisplay) -> Result<()> {
        self.set_led_count(display.total_leds())
    }

    /// Set a pixel in a multi-panel display
    pub fn set_global(&mut self, display: &MultiPanelDisplay, x: usize, y: usize, color: Rgb) -> Result<()> {
        if let Some(led_idx) = display.global_to_led(x, y) {
            self.set(led_idx, color)
        } else {
            // Silently ignore out-of-bounds (allows drawing off-screen)
            Ok(())
        }
    }

    /// Fill a vertical column in a multi-panel display
    pub fn fill_global_col(&mut self, display: &MultiPanelDisplay, col: usize, color: Rgb) -> Result<()> {
        for y in 0..display.height() {
            self.set_global(display, col, y, color)?;
        }
        Ok(())
    }
}

impl Panel {
    /// Set a pixel at (x, y) coordinates using the specified layout
    pub fn set_xy(&mut self, layout: Layout, x: usize, y: usize, color: Rgb) -> Result<()> {
        if let Some(index) = layout.index(x, y) {
            self.set(index, color)
        } else {
            Err(PanelError::Device(format!("Coordinates ({}, {}) out of bounds", x, y)))
        }
    }

    /// Set a pixel at (x, y) using Hoibe layout (convenience method)
    pub fn set_pixel(&mut self, x: usize, y: usize, color: Rgb) -> Result<()> {
        self.set_xy(Layout::Hoibe, x, y, color)
    }
}
