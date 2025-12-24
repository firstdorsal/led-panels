use panels_client::{Hub, Rgb};
use std::time::Instant;

// 4x4 Bayer dithering matrix
const BAYER: [[u8; 4]; 4] = [
    [0, 8, 2, 10],
    [12, 4, 14, 6],
    [3, 11, 1, 9],
    [15, 7, 13, 5],
];

fn main() -> panels_client::Result<()> {
    let mut hub = Hub::find()?;
    println!("Bayer dithering animation - Ctrl+C to stop");

    let start = Instant::now();

    loop {
        let elapsed = start.elapsed().as_secs_f32();
        let threshold = ((elapsed * 0.5).sin() + 1.0) * 8.0; // 0-16 range

        let mut pixels = [Rgb::black(); 100];
        for y in 0..10 {
            for x in 0..10 {
                let bayer_val = BAYER[y % 4][x % 4] as f32;
                let on = bayer_val < threshold;
                pixels[y * 10 + x] = if on { Rgb::white() } else { Rgb::black() };
            }
        }

        hub.frame_all(&pixels, 0x01)?;
        std::thread::sleep(std::time::Duration::from_millis(33));
    }
}
