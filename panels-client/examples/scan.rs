use panels_client::{Panel, Rgb};

fn main() -> panels_client::Result<()> {
    let mut panel = Panel::find()?;
    let height = panel.height();

    println!("White line scan animation... Press Ctrl+C to exit.");

    loop {
        // Scan from bottom to top
        for row in (0..height).rev() {
            // Clear all LEDs
            panel.fill(Rgb::new(0, 0, 0))?;

            // Light up the entire row
            panel.fill_row(row, Rgb::new(255, 255, 255))?;

            panel.show()?;
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
}
