//! Programmable Interval Timer (PIT) driver.
//!
//! Configures the 8253/8254 PIT for system timing.

use x86_64::instructions::port::Port;
use crate::serial_println;

/// PIT frequency (1.193182 MHz)
const PIT_FREQUENCY: u32 = 1193182;

/// Target frequency for timer ticks (100 Hz = 10ms per tick)
const TARGET_FREQUENCY: u32 = 100;

/// PIT I/O ports
const PIT_CHANNEL0: u16 = 0x40;
const PIT_COMMAND: u16 = 0x43;

/// Initialize the PIT to fire at TARGET_FREQUENCY Hz
pub fn init() {
    let divisor = PIT_FREQUENCY / TARGET_FREQUENCY;

    // Channel 0, lobyte/hibyte, square wave, binary
    let command: u8 = 0x36;

    unsafe {
        let mut cmd_port: Port<u8> = Port::new(PIT_COMMAND);
        let mut data_port: Port<u8> = Port::new(PIT_CHANNEL0);

        cmd_port.write(command);
        data_port.write((divisor & 0xFF) as u8);        // Low byte
        data_port.write(((divisor >> 8) & 0xFF) as u8); // High byte
    }

    serial_println!("PIT initialized at {} Hz", TARGET_FREQUENCY);
}

/// Get the tick period in milliseconds
pub const fn tick_period_ms() -> u32 {
    1000 / TARGET_FREQUENCY
}
