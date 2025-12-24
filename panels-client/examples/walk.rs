use panels_client::{Hub, Rgb};
use std::collections::VecDeque;

fn main() -> panels_client::Result<()> {
    let mut hub = Hub::find()?;
    println!("Walking snake - Ctrl+C to stop");

    let mut trail: VecDeque<(u8, u8)> = VecDeque::new();
    let trail_len = 8;

    loop {
        for y in 0..10 {
            for x in 0..10 {
                trail.push_front((x, y));
                if trail.len() > trail_len {
                    trail.pop_back();
                }

                hub.clear_all()?;
                for (i, &(tx, ty)) in trail.iter().enumerate() {
                    let brightness = 255 - (i as u8 * 30);
                    hub.pixel_all(tx, ty, Rgb::new(brightness, brightness, brightness))?;
                }
                hub.show_all()?;
                std::thread::sleep(std::time::Duration::from_millis(30));
            }
        }
    }
}
