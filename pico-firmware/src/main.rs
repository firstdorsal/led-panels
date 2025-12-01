#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp::bind_interrupts;
use embassy_rp::peripherals::{PIO0, USB};
use embassy_rp::pio::{Common, Config, FifoJoin, Instance, InterruptHandler as PioInterruptHandler, Pio, PioPin, ShiftConfig, ShiftDirection, StateMachine};
use embassy_rp::usb::{Driver, InterruptHandler as UsbInterruptHandler};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::mutex::Mutex;
use embassy_time::Timer;
use embassy_usb::class::cdc_acm::{CdcAcmClass, State};
use embassy_usb::driver::EndpointError;
use embassy_usb::UsbDevice;
use fixed::types::U24F8;
use panic_halt as _;
use smart_leds::RGB8;
use static_cell::StaticCell;

const NUM_LEDS: usize = 100;

bind_interrupts!(struct Irqs {
    USBCTRL_IRQ => UsbInterruptHandler<USB>;
    PIO0_IRQ_0 => PioInterruptHandler<PIO0>;
});

static LEDS: Mutex<CriticalSectionRawMutex, [RGB8; NUM_LEDS]> = Mutex::new([RGB8::new(0, 0, 0); NUM_LEDS]);
static LED_UPDATE: Mutex<CriticalSectionRawMutex, bool> = Mutex::new(false);

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());

    // PIO WS2811 setup - using GPIO2 for LED data
    let Pio { mut common, sm0, .. } = Pio::new(p.PIO0, Irqs);
    let ws2811 = Ws2811::new(&mut common, sm0, p.PIN_2);

    // USB setup
    let driver = Driver::new(p.USB, Irqs);

    static CONFIG_DESC: StaticCell<[u8; 256]> = StaticCell::new();
    static BOS_DESC: StaticCell<[u8; 256]> = StaticCell::new();
    static CONTROL_BUF: StaticCell<[u8; 64]> = StaticCell::new();
    static STATE: StaticCell<State> = StaticCell::new();

    let mut config = embassy_usb::Config::new(0x2E8A, 0x000A);
    config.manufacturer = Some("PanelController");
    config.product = Some("LED Panel");
    config.serial_number = Some("001");
    config.max_power = 100;
    config.max_packet_size_0 = 64;

    let config_desc = CONFIG_DESC.init([0; 256]);
    let bos_desc = BOS_DESC.init([0; 256]);
    let control_buf = CONTROL_BUF.init([0; 64]);
    let state = STATE.init(State::new());

    let mut builder = embassy_usb::Builder::new(
        driver,
        config,
        config_desc,
        bos_desc,
        &mut [],
        control_buf,
    );

    let class = CdcAcmClass::new(&mut builder, state, 64);
    let usb = builder.build();

    spawner.must_spawn(usb_task(usb));
    spawner.must_spawn(serial_task(class));
    spawner.must_spawn(led_task(ws2811));
}

#[embassy_executor::task]
async fn usb_task(mut usb: UsbDevice<'static, Driver<'static, USB>>) {
    usb.run().await;
}

#[embassy_executor::task]
async fn serial_task(mut class: CdcAcmClass<'static, Driver<'static, USB>>) {
    let mut buf = [0u8; 64];
    let mut line_buf = [0u8; 512];
    let mut line_pos = 0usize;

    loop {
        class.wait_connection().await;

        loop {
            match class.read_packet(&mut buf).await {
                Ok(n) if n > 0 => {
                    for &byte in &buf[..n] {
                        if byte == b'\n' || byte == b'\r' {
                            if line_pos > 0 {
                                let response = process_command(&line_buf[..line_pos]).await;
                                let _ = class.write_packet(response.as_bytes()).await;
                                let _ = class.write_packet(b"\r\n").await;
                                line_pos = 0;
                            }
                        } else if line_pos < line_buf.len() {
                            line_buf[line_pos] = byte;
                            line_pos += 1;
                        }
                    }
                }
                Err(EndpointError::BufferOverflow) => {}
                Err(EndpointError::Disabled) => break,
                Ok(_) => {}
            }
        }
    }
}

async fn process_command(line: &[u8]) -> &'static str {
    let Ok(line) = core::str::from_utf8(line) else {
        return "ERR:INVALID_UTF8";
    };

    let mut parts = line.split_whitespace();
    let Some(cmd) = parts.next() else {
        return "ERR:NO_CMD";
    };

    if cmd.eq_ignore_ascii_case("SET") {
        let (Some(idx), Some(r), Some(g), Some(b)) = (
            parts.next().and_then(|s| s.parse::<usize>().ok()),
            parts.next().and_then(|s| s.parse::<u8>().ok()),
            parts.next().and_then(|s| s.parse::<u8>().ok()),
            parts.next().and_then(|s| s.parse::<u8>().ok()),
        ) else {
            return "ERR:SET_ARGS";
        };
        if idx >= NUM_LEDS {
            return "ERR:INDEX";
        }
        {
            let mut leds = LEDS.lock().await;
            leds[idx] = RGB8::new(r, g, b);
        }
        "OK"
    } else if cmd.eq_ignore_ascii_case("FILL") {
        let (Some(r), Some(g), Some(b)) = (
            parts.next().and_then(|s| s.parse::<u8>().ok()),
            parts.next().and_then(|s| s.parse::<u8>().ok()),
            parts.next().and_then(|s| s.parse::<u8>().ok()),
        ) else {
            return "ERR:FILL_ARGS";
        };
        {
            let mut leds = LEDS.lock().await;
            for led in leds.iter_mut() {
                *led = RGB8::new(r, g, b);
            }
        }
        "OK"
    } else if cmd.eq_ignore_ascii_case("CLEAR") {
        {
            let mut leds = LEDS.lock().await;
            for led in leds.iter_mut() {
                *led = RGB8::new(0, 0, 0);
            }
        }
        "OK"
    } else if cmd.eq_ignore_ascii_case("SHOW") {
        {
            let mut update = LED_UPDATE.lock().await;
            *update = true;
        }
        "OK"
    } else if cmd.eq_ignore_ascii_case("PING") {
        "PONG"
    } else if cmd.eq_ignore_ascii_case("COUNT") {
        "100"
    } else if cmd.eq_ignore_ascii_case("REBOOT") {
        embassy_rp::rom_data::reset_to_usb_boot(0, 0);
        "OK" // Never reached
    } else {
        "ERR:UNKNOWN_CMD"
    }
}

pub struct Ws2811<'d, P: Instance, const S: usize> {
    sm: StateMachine<'d, P, S>,
}

impl<'d, P: Instance, const S: usize> Ws2811<'d, P, S> {
    pub fn new(
        common: &mut Common<'d, P>,
        mut sm: StateMachine<'d, P, S>,
        pin: impl PioPin,
    ) -> Self {
        // WS2811 PIO timing for 400kHz
        // At 4MHz PIO clock (250ns/cycle), 10 cycles = 2.5µs per bit
        // T1=2: short high pulse (500ns) for '0' bit - T0H
        // T2=3: extended high for '1' bit
        // T3=5: low pulse (1250ns) - T1L for '1' bit
        // Timing: '0'=500ns high + 2000ns low, '1'=1250ns high + 1250ns low
        let prg = pio::pio_asm!(
            ".side_set 1",
            ".define public T1 2",
            ".define public T2 3",
            ".define public T3 5",
            ".wrap_target",
            "bitloop:",
            "  out x, 1       side 0 [T3 - 1]",
            "  jmp !x do_zero side 1 [T1 - 1]",
            "  jmp bitloop    side 1 [T2 - 1]",
            "do_zero:",
            "  nop            side 0 [T2 - 1]",
            ".wrap"
        );

        let mut cfg = Config::default();
        let out_pin = common.make_pio_pin(pin);

        cfg.set_out_pins(&[&out_pin]);
        cfg.set_set_pins(&[&out_pin]);
        sm.set_pin_dirs(embassy_rp::pio::Direction::Out, &[&out_pin]);
        cfg.use_program(&common.load_program(&prg.program), &[&out_pin]);

        // 400kHz * 10 cycles = 4MHz, 125MHz / 4MHz = 31.25
        cfg.clock_divider = U24F8::from_num(31.25f32);

        cfg.shift_out = ShiftConfig {
            auto_fill: true,
            direction: ShiftDirection::Left,
            threshold: 24,
        };
        cfg.fifo_join = FifoJoin::TxOnly;

        sm.set_config(&cfg);
        sm.set_enable(true);

        Self { sm }
    }

    pub async fn write(&mut self, colors: &[RGB8]) {
        for color in colors {
            // RGB order for WS2811
            let word: u32 = ((color.r as u32) << 24) | ((color.g as u32) << 16) | ((color.b as u32) << 8);
            self.sm.tx().wait_push(word).await;
        }
    }
}

#[embassy_executor::task]
async fn led_task(mut ws2811: Ws2811<'static, PIO0, 0>) {
    loop {
        let should_update = {
            let mut update = LED_UPDATE.lock().await;
            let val = *update;
            *update = false;
            val
        };

        if should_update {
            let leds = {
                let leds = LEDS.lock().await;
                *leds
            };
            ws2811.write(&leds).await;
            // Wait for PIO FIFO to drain and all data to be transmitted
            // At 800kHz: 100 LEDs * 24 bits * 1.25us/bit = 3ms, plus reset delay (>280us)
            // Using 5ms total to ensure complete transmission + reset
            Timer::after_millis(5).await;
        }

        Timer::after_millis(1).await;
    }
}
