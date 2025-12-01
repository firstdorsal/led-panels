use panels_client::{Panel, Rgb};
use std::time::Instant;

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Rgb {
    let h = h % 360.0;
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;

    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    Rgb::new(
        ((r + m) * 255.0) as u8,
        ((g + m) * 255.0) as u8,
        ((b + m) * 255.0) as u8,
    )
}

fn main() -> panels_client::Result<()> {
    let mut panel = Panel::find()?;

    println!("Rainbow hue cycle - all LEDs same color");
    println!("Press Ctrl+C to stop\n");

    let start = Instant::now();

    loop {
        let elapsed = start.elapsed().as_secs_f32();

        // Cycle through hues: one full cycle every 30 seconds (very slow)
        let hue = (elapsed * 12.0) % 360.0;
        let color = hsv_to_rgb(hue, 1.0, 1.0);

        // Use FILL for fast update (single command)
        panel.fill(color)?;
        panel.show()?;

        // ~10 FPS - slower updates
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}
