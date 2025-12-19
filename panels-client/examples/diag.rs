use panels_client::{SenderHub, Rgb};
use std::time::Duration;
use std::thread::sleep;

fn main() -> panels_client::Result<()> {
    let mut hub = SenderHub::find()?;

    println!("Diagnostic: sending FILL red + SHOW 5 times with 2s delay");
    println!("Watch if the LED pattern changes between updates...");

    for i in 1..=5 {
        println!("Update {}...", i);
        hub.clear_all()?;
        hub.fill_all(Rgb::red())?;
        hub.show_all()?;
        sleep(Duration::from_secs(2));
    }

    println!("Done. Did the pattern change between updates?");
    Ok(())
}
