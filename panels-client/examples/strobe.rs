use panels_client::{Hub, Rgb};
use std::time::Instant;

fn main() -> panels_client::Result<()> {
    let mut hub = Hub::find()?;
    println!("STROBE - Ctrl+C to stop");

    let start = Instant::now();
    let mut frame = 0u64;
    let mut on = true;

    loop {
        let color = if on { Rgb::white() } else { Rgb::black() };
        hub.fill_all(color)?;
        hub.show_all()?;
        on = !on;

        frame += 1;
        if frame % 50 == 0 {
            println!("FPS: {:.1}", frame as f32 / start.elapsed().as_secs_f32());
        }

        std::thread::sleep(std::time::Duration::from_millis(40));
    }
}
