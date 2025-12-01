use panels_client::{Panel, Rgb};
use std::thread::sleep;
use std::time::Duration;
use std::io::{self, Write};

fn main() -> panels_client::Result<()> {
    let mut panel = Panel::find()?;

    println!("Testing RED color. Watch the first 5 LEDs.");
    println!("Current order: RGB");

    // Set first 5 LEDs to pure red
    panel.clear()?;
    for i in 0..5 {
        panel.set(i, Rgb::new(255, 0, 0))?;
    }
    panel.show()?;

    println!("What color do you see? (This helps identify the color order)");
    println!("Press Enter to continue...");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    // Now test green
    panel.clear()?;
    for i in 0..5 {
        panel.set(i, Rgb::new(0, 255, 0))?;
    }
    panel.show()?;

    println!("Now testing GREEN. What color do you see?");
    println!("Press Enter to continue...");
    io::stdin().read_line(&mut input).unwrap();

    // Now test blue
    panel.clear()?;
    for i in 0..5 {
        panel.set(i, Rgb::new(0, 0, 255))?;
    }
    panel.show()?;

    println!("Now testing BLUE. What color do you see?");
    println!("Press Enter to exit...");
    io::stdin().read_line(&mut input).unwrap();

    panel.clear_show()?;
    Ok(())
}
