use panels_client::{MultiPanelDisplay, Panel, PanelConfig, Rgb, Rotation};
use std::time::Duration;

fn main() -> panels_client::Result<()> {
    let mut panel = Panel::find()?;

    // Configure multi-panel display (panels listed in chain order):
    // - Panel 1 (first in chain): on RIGHT (x=10-19), rotation 0 (default)
    // - Panel 2 (second in chain): on LEFT (x=0-9), rotation 1 (90° CCW)
    let display = MultiPanelDisplay::new(vec![
        PanelConfig::new(10, 0, Rotation::R0), // Panel 1: right (first in chain)
        PanelConfig::new(0, 0, Rotation::R1),  // Panel 2: left (second in chain)
    ]);

    // Configure firmware for this display layout
    panel.configure_for_display(&display)?;

    println!(
        "Display: {}x{} ({} LEDs) - scanning white bar left to right",
        display.width(),
        display.height(),
        display.total_leds()
    );
    println!("Press Ctrl+C to exit");

    loop {
        for col in 0..display.width() {
            // Clear all
            panel.clear()?;

            // Draw white vertical bar at current column
            panel.fill_global_col(&display, col, Rgb::white())?;

            panel.show()?;

            std::thread::sleep(Duration::from_millis(100));
        }
    }
}
