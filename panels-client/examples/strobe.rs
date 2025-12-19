use panels_client::SenderHub;
use std::time::Instant;

fn main() -> panels_client::Result<()> {
    println!("Looking for panel...");
    let mut hub = SenderHub::find()?;
    println!("Connected!");

    println!("STROBE LIGHT - Press Ctrl+C to stop\n");
    println!("WARNING: May cause seizures in photosensitive individuals!\n");

    let start = Instant::now();
    let mut frame_count = 0u64;
    let mut on = true;

    loop {
        // Alternate between white and black using fill command
        if on {
            hub.send_raw("fill 255 255 255")?;
        } else {
            hub.send_raw("fill 0 0 0")?;
        }
        on = !on;

        frame_count += 1;

        // Print FPS every second
        let elapsed = start.elapsed().as_secs_f32();
        if frame_count % 50 == 0 {
            println!("FPS: {:.1}", frame_count as f32 / elapsed);
        }

        // Delay between flashes (try faster!)
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
}
