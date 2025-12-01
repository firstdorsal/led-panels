use panels_client::{Panel, Rgb};

fn main() -> panels_client::Result<()> {
    let mut panel = Panel::find()?;

    println!("Breathing white animation... Press Ctrl+C to exit.");

    // Brightness levels: 0, 10, 20, ... 250, 255
    let up: Vec<u8> = (0..=25).map(|i| (i * 10).min(255) as u8).collect();
    let down: Vec<u8> = up.iter().copied().rev().skip(1).collect();

    loop {
        // Fade up
        for &b in &up {
            println!("RGB({}, {}, {})", b, b, b);
            panel.fill(Rgb::new(b, b, b))?;
            panel.show()?;
            std::thread::sleep(std::time::Duration::from_millis(100));
        }

        // Fade down (skip 255 since we just showed it)
        for &b in &down {
            println!("RGB({}, {}, {})", b, b, b);
            panel.fill(Rgb::new(b, b, b))?;
            panel.show()?;
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
}
