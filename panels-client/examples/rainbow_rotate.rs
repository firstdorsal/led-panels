use panels_client::{SenderHub, Rgb, crc16_ccitt};
use std::io::Write;
use std::time::Instant;

fn main() -> panels_client::Result<()> {
    println!("Looking for panel...");
    let mut hub = SenderHub::find()?;
    println!("Connected!");

    println!("Rotating rainbow gradient");
    println!("Press Ctrl+C to stop\n");

    let start = Instant::now();

    loop {
        let elapsed = start.elapsed().as_secs_f32();

        // Rotation angle - one full rotation every 4 seconds
        let angle = elapsed * 90.0;

        // Build pixel data
        let mut pixel_data = [0u8; 300];
        for y in 0..10 {
            for x in 0..10 {
                let cx = x as f32 - 4.5;
                let cy = y as f32 - 4.5;
                let pixel_angle = cy.atan2(cx).to_degrees() + 180.0;
                let dist = (cx * cx + cy * cy).sqrt();
                let hue = (pixel_angle + angle + dist * 20.0) % 360.0;
                let color = Rgb::from_hsv(hue, 1.0, 1.0);

                let idx = (y * 10 + x) * 3;
                pixel_data[idx] = color.r;
                pixel_data[idx + 1] = color.g;
                pixel_data[idx + 2] = color.b;
            }
        }

        // Send frame command: panel_id=1, flags=1 (AUTO_SHOW)
        hub.send_raw("frame 1 1")?;

        // Build and send binary packet
        let crc = crc16_ccitt(&pixel_data);
        let mut packet = Vec::with_capacity(305);
        packet.push(0xAA);
        packet.push(0x01);
        packet.push(0x2C);
        packet.extend_from_slice(&pixel_data);
        packet.push((crc >> 8) as u8);
        packet.push((crc & 0xFF) as u8);

        hub.send_raw_bytes(&packet)?;

        // ~30 FPS
        std::thread::sleep(std::time::Duration::from_millis(33));
    }
}
