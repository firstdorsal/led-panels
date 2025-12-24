use panels_client::{Hub, Rgb};

fn main() -> panels_client::Result<()> {
    let mut hub = Hub::find()?;
    println!("Scanning rows bottom to top - Ctrl+C to stop");

    loop {
        // Bottom to top (y=9 to y=0)
        for y in (0..10).rev() {
            hub.clear_all()?;
            hub.row_all(y, Rgb::white())?;
            hub.show_all()?;
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
}
