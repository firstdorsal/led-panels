use panels_client::{Hub, Rgb};
use std::time::Instant;

fn main() -> panels_client::Result<()> {
    let mut hub = Hub::find()?;
    println!("Rainbow hue cycle - Ctrl+C to stop");

    let start = Instant::now();

    loop {
        let elapsed = start.elapsed().as_secs_f32();
        let hue = (elapsed * 12.0) % 360.0;
        let color = Rgb::from_hsv(hue, 1.0, 1.0);

        hub.fill_all(color)?;
        hub.show_all()?;

        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}
