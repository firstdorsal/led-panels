use panels_client::{Panel, Rgb};
use std::thread::sleep;
use std::time::Duration;

fn main() -> panels_client::Result<()> {
    let mut panel = Panel::find()?;

    // Clear all
    panel.clear_show()?;
    sleep(Duration::from_millis(500));

    // Light only first 10 LEDs red
    for i in 0..10 {
        panel.set(i, Rgb::red())?;
    }
    panel.show()?;

    println!("First 10 LEDs should be red. Press Ctrl+C to exit.");
    loop {
        sleep(Duration::from_secs(1));
    }
}
