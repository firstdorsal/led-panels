use panels_client::{Hub, Rgb};
use std::time::Instant;

fn main() -> panels_client::Result<()> {
    let mut hub = Hub::find()?;
    println!("Breathing animation - Ctrl+C to stop");

    let start = Instant::now();

    loop {
        let elapsed = start.elapsed().as_secs_f32();
        let brightness = ((elapsed * std::f32::consts::PI / 2.0).sin() + 1.0) / 2.0;
        let b = (255.0 * brightness) as u8;

        hub.fill_all(Rgb::new(b, b, b))?;
        hub.show_all()?;

        std::thread::sleep(std::time::Duration::from_millis(16));
    }
}
