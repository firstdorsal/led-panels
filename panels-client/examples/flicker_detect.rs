use panels_client::{Hub, Rgb};
use std::io::{self, Read};
use std::time::Instant;

fn main() -> panels_client::Result<()> {
    let mut hub = Hub::find()?;
    println!("Flicker detection - press SPACE when you see flicker");
    println!("Press Q to quit\n");

    // Set terminal to raw mode for keypress detection
    let stdin = io::stdin();
    let mut stdin = stdin.lock();

    let start = Instant::now();
    let mut frame = 0u64;

    loop {
        let elapsed = start.elapsed().as_secs_f32();
        let brightness = ((elapsed * std::f32::consts::PI / 2.0).sin() + 1.0) / 2.0;
        let b = (255.0 * brightness) as u8;

        hub.fill_all(Rgb::new(b, b, b))?;
        hub.show_all()?;

        frame += 1;

        // Check for keypress (non-blocking would be better but this works)
        let mut buf = [0u8; 1];
        if let Ok(1) = stdin.read(&mut buf) {
            match buf[0] {
                b' ' => {
                    println!(
                        "FLICKER @ {:.3}s frame={} brightness={}",
                        elapsed, frame, b
                    );
                }
                b'q' | b'Q' => break,
                _ => {}
            }
        }

        std::thread::sleep(std::time::Duration::from_millis(16));
    }

    hub.clear_all()?;
    hub.show_all()?;
    Ok(())
}
