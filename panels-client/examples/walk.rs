use panels_client::{SenderHub, Rgb};
use std::time::Duration;
use std::thread::sleep;

fn main() -> panels_client::Result<()> {
    let mut hub = SenderHub::find()?;

    println!("Walking through pixels (x,y)...");
    println!("Press Ctrl+C to stop.");

    loop {
        for y in 0..10u8 {
            for x in 0..10u8 {
                hub.clear_all()?;
                hub.pixel_all(x, y, Rgb::red())?;
                hub.show_all()?;
                println!("Pixel ({}, {}) - should be red", x, y);
                sleep(Duration::from_millis(100));
            }
        }
    }
}
