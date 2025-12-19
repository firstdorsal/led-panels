use panels_client::{SenderHub, Rgb};

fn main() -> panels_client::Result<()> {
    let mut hub = SenderHub::find()?;

    println!("White line scan animation... Press Ctrl+C to exit.");

    loop {
        // Scan from bottom to top (rows 9 to 0)
        for row in (0..10).rev() {
            // Clear all LEDs
            hub.clear_all()?;

            // Light up the entire row (broadcast)
            hub.row_all(row, Rgb::white())?;

            hub.show_all()?;
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
}
