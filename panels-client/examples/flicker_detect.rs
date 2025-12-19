use panels_client::{SenderHub, Rgb};
use std::io::{self, Read};
use std::time::Instant;

fn main() -> panels_client::Result<()> {
    // Set terminal to raw mode for keypress detection
    let _guard = RawModeGuard::new();

    let mut hub = SenderHub::find()?;
    println!("Breathing animation - press SPACE when you see flicker, Q to quit");
    println!("Each keypress logs: elapsed_time, frame#, brightness");
    println!();

    let start = Instant::now();
    let mut frame: u64 = 0;
    let mut stdin = io::stdin();
    let mut buf = [0u8; 1];

    loop {
        let elapsed = start.elapsed().as_secs_f32();
        let brightness = ((elapsed * std::f32::consts::PI / 2.0).sin() + 1.0) / 2.0;
        let b = (255.0 * brightness) as u8;

        hub.fill_all(Rgb::new(b, b, b))?;
        hub.show_all()?;
        frame += 1;

        // Non-blocking key check
        if let Ok(1) = stdin.read(&mut buf) {
            match buf[0] {
                b' ' => {
                    println!("FLICKER @ {:.3}s frame={} brightness={}", elapsed, frame, b);
                }
                b'q' | b'Q' => {
                    println!("\nExiting.");
                    break;
                }
                _ => {}
            }
        }

        std::thread::sleep(std::time::Duration::from_millis(16));
    }

    Ok(())
}

struct RawModeGuard;

impl RawModeGuard {
    fn new() -> Self {
        // Set terminal to raw mode with non-blocking input
        unsafe {
            let mut termios: libc::termios = std::mem::zeroed();
            libc::tcgetattr(0, &mut termios);
            termios.c_lflag &= !(libc::ICANON | libc::ECHO);
            termios.c_cc[libc::VMIN] = 0;
            termios.c_cc[libc::VTIME] = 0;
            libc::tcsetattr(0, libc::TCSANOW, &termios);
        }
        Self
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        // Restore terminal
        unsafe {
            let mut termios: libc::termios = std::mem::zeroed();
            libc::tcgetattr(0, &mut termios);
            termios.c_lflag |= libc::ICANON | libc::ECHO;
            libc::tcsetattr(0, libc::TCSANOW, &termios);
        }
    }
}
