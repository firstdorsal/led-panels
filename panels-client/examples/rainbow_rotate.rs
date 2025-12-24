use panels_client::{Hub, Rgb};
use std::time::Instant;

fn main() -> panels_client::Result<()> {
    let mut hub = Hub::find()?;
    println!("Rainbow rotate - Ctrl+C to stop");

    let start = Instant::now();

    loop {
        let elapsed = start.elapsed().as_secs_f32();
        let angle = elapsed * 90.0;

        let mut pixels = [Rgb::black(); 100];
        for y in 0..10 {
            for x in 0..10 {
                let cx = x as f32 - 4.5;
                let cy = y as f32 - 4.5;
                let pixel_angle = cy.atan2(cx).to_degrees() + 180.0;
                let dist = (cx * cx + cy * cy).sqrt();
                let hue = (pixel_angle + angle + dist * 20.0) % 360.0;
                pixels[y * 10 + x] = Rgb::from_hsv(hue, 1.0, 1.0);
            }
        }

        hub.frame_all(&pixels, 0x01)?; // 0x01 = auto-show
        std::thread::sleep(std::time::Duration::from_millis(33));
    }
}
