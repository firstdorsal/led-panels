use panels_client::{SenderHub, Rgb};

fn main() -> panels_client::Result<()> {
    let mut hub = SenderHub::find()?;

    println!("Displaying Bayer pattern (RGGB)...");

    hub.clear_all()?;

    // Bayer pattern: RGGB repeating 2x2
    // R G R G R G ...
    // G B G B G B ...
    // R G R G R G ...
    // G B G B G B ...

    for y in 0..10u8 {
        for x in 0..10u8 {
            let color = match (x % 2, y % 2) {
                (0, 0) => Rgb::red(),   // Top-left of 2x2: Red
                (1, 0) => Rgb::green(), // Top-right of 2x2: Green
                (0, 1) => Rgb::green(), // Bottom-left of 2x2: Green
                (1, 1) => Rgb::blue(),  // Bottom-right of 2x2: Blue
                _ => unreachable!(),
            };
            hub.pixel_all(x, y, color)?;
        }
    }

    hub.show_all()?;

    println!("Bayer pattern displayed! Press Ctrl+C to exit.");
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}
