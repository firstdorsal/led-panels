use panels_client::{Panel, Rgb};
use std::time::Duration;
use std::thread::sleep;

fn main() -> panels_client::Result<()> {
    let mut panel = Panel::find()?;

    println!("Walking through LEDs one by one...");
    println!("Watch for the LED where colors start going wrong.");
    println!("Press Ctrl+C to stop.");

    loop {
        for i in 0..100 {
            panel.clear()?;
            panel.set(i, Rgb::red())?;
            panel.show()?;
            println!("LED {} - should be red", i);
            sleep(Duration::from_millis(200));
        }
    }
}
