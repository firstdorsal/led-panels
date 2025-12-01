use panels_client::{Panel, Rgb};
use std::thread::sleep;
use std::time::Duration;

fn main() -> panels_client::Result<()> {
    println!("Looking for panel...");
    let mut panel = Panel::find()?;
    println!("Connected!");

    let count = panel.led_count()?;
    println!("Panel has {} LEDs", count);

    // Clear first
    panel.clear_show()?;
    sleep(Duration::from_millis(500));

    // Fill with red
    println!("Red...");
    panel.fill_show(Rgb::red())?;
    sleep(Duration::from_secs(1));

    // Fill with green
    println!("Green...");
    panel.fill_show(Rgb::green())?;
    sleep(Duration::from_secs(1));

    // Fill with blue
    println!("Blue...");
    panel.fill_show(Rgb::blue())?;
    sleep(Duration::from_secs(1));

    // Rainbow chase
    println!("Rainbow chase...");
    for _ in 0..3 {
        for i in 0..count {
            let hue = (i * 360 / count) as u16;
            let color = hsv_to_rgb(hue, 255, 128);
            panel.set(i, color)?;
        }
        panel.show()?;
        sleep(Duration::from_millis(50));
    }

    // Clear
    println!("Done!");
    panel.clear_show()?;

    Ok(())
}

fn hsv_to_rgb(h: u16, s: u8, v: u8) -> Rgb {
    if s == 0 {
        return Rgb::new(v, v, v);
    }

    let h = h % 360;
    let region = h / 60;
    let remainder = ((h % 60) as u32 * 255 / 60) as u8;

    let s = s as u32;
    let v = v as u32;

    let p = ((v * (255 - s)) / 255) as u8;
    let q = ((v * (255 - (s * remainder as u32) / 255)) / 255) as u8;
    let t = ((v * (255 - (s * (255 - remainder as u32)) / 255)) / 255) as u8;
    let v = v as u8;

    match region {
        0 => Rgb::new(v, t, p),
        1 => Rgb::new(q, v, p),
        2 => Rgb::new(p, v, t),
        3 => Rgb::new(p, q, v),
        4 => Rgb::new(t, p, v),
        _ => Rgb::new(v, p, q),
    }
}
