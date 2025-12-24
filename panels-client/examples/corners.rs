use panels_client::{Hub, Rgb};

fn main() -> panels_client::Result<()> {
    let mut hub = Hub::find()?;

    println!("Corners test:");
    println!("  (0,0) RED = top-left");
    println!("  (9,0) GREEN = top-right");
    println!("  (0,9) BLUE = bottom-left");
    println!("  (9,9) WHITE = bottom-right");

    hub.clear_all()?;
    hub.pixel_all(0, 0, Rgb::red())?;
    hub.pixel_all(9, 0, Rgb::green())?;
    hub.pixel_all(0, 9, Rgb::blue())?;
    hub.pixel_all(9, 9, Rgb::white())?;
    hub.show_all()?;

    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}
