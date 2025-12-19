use panels_client::{SenderHub, Rgb};
use std::thread::sleep;
use std::time::Duration;

fn main() -> panels_client::Result<()> {
    let mut hub = SenderHub::find()?;

    println!("Lighting up corners to test layout orientation:");
    println!("  (0,0) = RED    - should be top-left");
    println!("  (9,0) = GREEN  - should be top-right");
    println!("  (0,9) = BLUE   - should be bottom-left");
    println!("  (9,9) = WHITE  - should be bottom-right");
    println!();
    println!("Press Ctrl+C to exit.");

    hub.clear_all()?;

    // Top-left (0,0) = RED
    hub.pixel_all(0, 0, Rgb::red())?;

    // Top-right (9,0) = GREEN
    hub.pixel_all(9, 0, Rgb::green())?;

    // Bottom-left (0,9) = BLUE
    hub.pixel_all(0, 9, Rgb::blue())?;

    // Bottom-right (9,9) = WHITE
    hub.pixel_all(9, 9, Rgb::white())?;

    hub.show_all()?;

    loop {
        sleep(Duration::from_secs(1));
    }
}
