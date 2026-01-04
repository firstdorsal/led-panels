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

    // Discover panels
    let panels = hub.discover(10)?;
    if panels.is_empty() {
        println!("No panels found!");
        return Ok(());
    }

    println!("Found {} panel(s):", panels.len());
    for p in &panels {
        println!("  Panel {} - {}x{}", p.id, p.width, p.height);
    }
    println!("\nBayer dithering - Ctrl+C to stop");

    let start = Instant::now();

    loop {
        let elapsed = start.elapsed().as_secs_f32();
        let threshold = ((elapsed * 0.5).sin() + 1.0) * 8.0;

        for panel in &panels {
            let w = panel.width as usize;
            let h = panel.height as usize;
            let mut pixels = vec![Rgb::black(); w * h];

            for y in 0..h {
                for x in 0..w {
                    let bayer_val = BAYER[y % 4][x % 4] as f32;
                    let on = bayer_val < threshold;
                    pixels[y * w + x] = if on { Rgb::white() } else { Rgb::black() };
                }
            }

            hub.frame_slice(panel.id, &pixels, 0x01)?;
        }

        std::thread::sleep(std::time::Duration::from_millis(33));
    }
}
