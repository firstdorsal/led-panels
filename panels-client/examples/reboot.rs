use panels_client::Panel;

fn main() -> panels_client::Result<()> {
    println!("Connecting to /dev/ttyACM0...");
    let mut panel = Panel::connect("/dev/ttyACM0")?;
    println!("Connected! Rebooting Pico to bootloader mode...");
    panel.reboot_to_bootloader()?;
    println!("Done - Pico should now be in USB bootloader mode");
    Ok(())
}
