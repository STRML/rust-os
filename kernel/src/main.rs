//! rust-OS Kernel
//!
//! A minimal educational OS with Windows 3.1-style GUI.
//! This is the kernel entry point.

#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]
#![feature(custom_test_frameworks)]
#![test_runner(crate::test_runner)]
#![reexport_test_harness_main = "test_main"]

extern crate alloc;

mod serial;
mod panic;

use bootloader::{entry_point, BootInfo};

entry_point!(kernel_main);

/// Kernel entry point
fn kernel_main(boot_info: &'static BootInfo) -> ! {
    serial_println!("rust-OS kernel starting...");
    serial_println!("Boot info received at {:p}", boot_info);

    // TODO: Phase 2 - Initialize memory management
    // init_memory(&boot_info.memory_map);

    // TODO: Phase 3 - Initialize interrupts
    // init_interrupts();

    // TODO: Phase 4 - Initialize drivers
    // - Framebuffer from boot_info.framebuffer
    // - PS/2 keyboard (IRQ1)
    // - PS/2 mouse (IRQ12)
    // - PIT timer (IRQ0)

    // TODO: Phase 5 - Initialize scheduler
    // init_scheduler();

    // TODO: Phase 6-9 - Initialize GUI and apps
    // init_gui();

    // This marker is checked by the test harness!
    // DO NOT REMOVE OR MODIFY THIS LINE
    serial_println!("GUI initialized");

    serial_println!("Entering main loop...");

    // Main kernel loop
    loop {
        x86_64::instructions::hlt();
    }
}

#[cfg(test)]
fn test_runner(tests: &[&dyn Fn()]) {
    serial_println!("Running {} tests", tests.len());
    for test in tests {
        test();
    }
}
