use panels_client::{Panel, Rgb, Layout};

fn main() -> panels_client::Result<()> {
    let mut panel = Panel::find()?;
    let layout = Layout::Hoibe;

    println!("Displaying Bayer pattern (RGGB)...");

    panel.clear()?;

    // Bayer pattern: RGGB repeating 2x2
    // R G R G R G ...
    // G B G B G B ...
    // R G R G R G ...
    // G B G B G B ...

    for y in 0..layout.height() {
        for x in 0..layout.width() {
            let color = match (x % 2, y % 2) {
                (0, 0) => Rgb::red(),   // Top-left of 2x2: Red
                (1, 0) => Rgb::green(), // Top-right of 2x2: Green
                (0, 1) => Rgb::green(), // Bottom-left of 2x2: Green
                (1, 1) => Rgb::blue(),  // Bottom-right of 2x2: Blue
                _ => unreachable!(),
            };
            panel.set_xy(layout, x, y, color)?;
        }
    }

    panel.show()?;

    println!("Bayer pattern displayed! Press Ctrl+C to exit.");
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}
