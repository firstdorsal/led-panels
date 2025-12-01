use panels_client::{Panel, Rgb};
use std::time::Duration;
use std::thread::sleep;

fn main() -> panels_client::Result<()> {
    let mut panel = Panel::find()?;

    println!("Diagnostic: sending FILL red + SHOW 5 times with 2s delay");
    println!("Watch if the LED pattern changes between updates...");

    for i in 1..=5 {
        println!("Update {}...", i);
        panel.clear()?;
        panel.fill(Rgb::red())?;
        panel.show()?;
        sleep(Duration::from_secs(2));
    }

    println!("Done. Did the pattern change between updates?");
    Ok(())
}
