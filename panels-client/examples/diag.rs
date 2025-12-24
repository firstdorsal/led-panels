use panels_client::{Hub, Rgb};
use std::time::Duration;

fn main() -> panels_client::Result<()> {
    let mut hub = Hub::find()?;
    println!("Diagnostic test pattern");

    loop {
        // Red
        println!("RED");
        hub.fill_all(Rgb::red())?;
        hub.show_all()?;
        std::thread::sleep(Duration::from_secs(1));

        // Green
        println!("GREEN");
        hub.fill_all(Rgb::green())?;
        hub.show_all()?;
        std::thread::sleep(Duration::from_secs(1));

        // Blue
        println!("BLUE");
        hub.fill_all(Rgb::blue())?;
        hub.show_all()?;
        std::thread::sleep(Duration::from_secs(1));

        // White
        println!("WHITE");
        hub.fill_all(Rgb::white())?;
        hub.show_all()?;
        std::thread::sleep(Duration::from_secs(1));

        // Gradient
        println!("GRADIENT");
        let mut pixels = [Rgb::black(); 100];
        for y in 0..10 {
            for x in 0..10 {
                let r = (x * 25) as u8;
                let g = (y * 25) as u8;
                let b = ((x + y) * 12) as u8;
                pixels[y * 10 + x] = Rgb::new(r, g, b);
            }
        }
        hub.frame_all(&pixels, 0x01)?;
        std::thread::sleep(Duration::from_secs(2));
    }
}
