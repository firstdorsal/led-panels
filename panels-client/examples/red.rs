use panels_client::{Panel, Rgb};

fn main() -> panels_client::Result<()> {
    let mut panel = Panel::find()?;
    panel.clear()?;
    panel.fill(Rgb::red())?;
    panel.show()?;
    println!("Displaying solid red. Press Ctrl+C to exit.");
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}
