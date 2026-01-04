use panels_client::Hub;

fn main() -> panels_client::Result<()> {
    let mut hub = Hub::find()?;
    println!("Discovering panels...\n");

    let panels = hub.discover(10)?; // Check IDs 1-10

    if panels.is_empty() {
        println!("No panels found.");
    } else {
        println!("Found {} panel(s):\n", panels.len());
        for p in &panels {
            println!("  Panel {}", p.id);
            println!("    Size: {}x{} ({} pixels)", p.width, p.height, p.pixel_count());
            println!("    Type: {:?}", p.panel_type);
            println!("    Orientation: {}", p.orientation);
            println!();
        }
    }

    Ok(())
}
