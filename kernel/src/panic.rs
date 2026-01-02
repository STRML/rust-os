//! Panic handler for the kernel.

use core::panic::PanicInfo;
use crate::serial_println;

/// Kernel panic handler.
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    serial_println!("\n");
    serial_println!("==================================================");
    serial_println!("KERNEL PANIC!");
    serial_println!("==================================================");

    if let Some(location) = info.location() {
        serial_println!(
            "Location: {}:{}:{}",
            location.file(),
            location.line(),
            location.column()
        );
    }

    if let Some(message) = info.message() {
        serial_println!("Message: {}", message);
    }

    serial_println!("==================================================");
    serial_println!("\n");

    // Halt the CPU
    loop {
        x86_64::instructions::hlt();
    }
}
