use panels_client::{SenderHub, Rgb};
use std::time::Instant;

fn main() -> panels_client::Result<()> {
    let mut hub = SenderHub::find()?;

    println!("Breathing white animation... Press Ctrl+C to exit.");

    let start = Instant::now();

    loop {
        let elapsed = start.elapsed().as_secs_f32();

        // Sine wave for smooth breathing: 0 to 1 to 0, period = 4 seconds
        let brightness = ((elapsed * std::f32::consts::PI / 2.0).sin() + 1.0) / 2.0;

        let b = (255.0 * brightness) as u8;

        // Broadcast to all panels
        hub.fill_all(Rgb::new(b, b, b))?;
        hub.show_all()?;

        // ~60 FPS
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
}
