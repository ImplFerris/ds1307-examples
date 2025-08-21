#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]

use defmt::info;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_hal::time::{Duration, Instant};
use esp_println as _;

use ds1307_rtc::{control::RtcPowerControl, Rtc};
use ds1307_rtc::{DateTime, Ds1307};
use esp_hal::time::Rate;

#[panic_handler]
fn panic(err: &core::panic::PanicInfo) -> ! {
    loop {
        defmt::error!("Error:{:?}", err);
    }
}

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    // generator version: 0.4.0

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    let i2c_bus = esp_hal::i2c::master::I2c::new(
        peripherals.I2C0,
        esp_hal::i2c::master::Config::default().with_frequency(Rate::from_khz(400)),
    )
    .unwrap()
    .with_scl(peripherals.GPIO22)
    .with_sda(peripherals.GPIO21);

    let mut rtc = Ds1307::new(i2c_bus);
    let dt = DateTime::new(2025, 8, 21, 20, 11, 30).unwrap();
    rtc.set_datetime(&dt).unwrap();

    let dt = rtc.get_datetime().unwrap();
    info!("After setting the time:");
    print_time(dt);

    let delay_start = Instant::now();
    while delay_start.elapsed() < Duration::from_minutes(1) {}

    let dt = rtc.get_datetime().unwrap();
    info!("After x Delay, before halting the clock:");
    print_time(dt);

    // Halting the clock
    rtc.halt_clock().unwrap();

    let delay_start = Instant::now();
    while delay_start.elapsed() < Duration::from_minutes(1) {}

    // Starting the clock again
    rtc.start_clock().unwrap();

    let dt = rtc.get_datetime().unwrap();
    info!("After x Delay, started the clock:");

    print_time(dt);

    loop {
        info!("Hello world!");
        let delay_start = Instant::now();
        while delay_start.elapsed() < Duration::from_millis(500) {}
    }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v1.0.0-beta.1/examples/src/bin
}

fn print_time(dt: DateTime) {
    info!("Hour: {}", dt.hour());
    info!("Minute: {}", dt.minute());
    info!("Seconds: {}", dt.second());
}
