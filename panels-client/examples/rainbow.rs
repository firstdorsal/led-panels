use panels_client::{SenderHub, Rgb};
use std::time::Instant;

fn main() -> panels_client::Result<()> {
    let mut hub = SenderHub::find()?;

    println!("Rainbow hue cycle - all LEDs same color");
    println!("Press Ctrl+C to stop\n");

    let start = Instant::now();

    loop {
        let elapsed = start.elapsed().as_secs_f32();

        // Cycle through hues: one full cycle every 30 seconds (very slow)
        let hue = (elapsed * 12.0) % 360.0;
        let color = Rgb::from_hsv(hue, 1.0, 1.0);

        // Broadcast to all panels
        hub.fill_all(color)?;
        hub.show_all()?;

        // ~10 FPS - slower updates
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}
