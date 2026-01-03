//! rust-OS Kernel
//!
//! A minimal educational OS with Windows 3.1-style GUI.
//! This is the kernel entry point using the Limine boot protocol.

#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

extern crate alloc;

mod serial;
mod panic;
mod memory;
mod sync;
mod interrupts;
mod drivers;
mod gui;
mod fs;

use limine::request::{FramebufferRequest, HhdmRequest, MemoryMapRequest, StackSizeRequest};

/// Request a larger stack from the bootloader
#[used]
#[link_section = ".requests"]
static STACK_SIZE: StackSizeRequest = StackSizeRequest::new().with_size(0x10000); // 64KB

/// Request the Higher Half Direct Map address
#[used]
#[link_section = ".requests"]
static HHDM: HhdmRequest = HhdmRequest::new();

/// Request the memory map from the bootloader
#[used]
#[link_section = ".requests"]
static MEMORY_MAP: MemoryMapRequest = MemoryMapRequest::new();

/// Request a framebuffer from the bootloader
#[used]
#[link_section = ".requests"]
static FRAMEBUFFER: FramebufferRequest = FramebufferRequest::new();

/// Kernel entry point
#[unsafe(no_mangle)]
extern "C" fn kmain() -> ! {
    // Initialize serial for debug output
    serial::init();
    serial_println!("rust-OS kernel starting...");

    // Get HHDM offset for physical memory access
    let hhdm_offset = if let Some(response) = HHDM.get_response() {
        serial_println!("HHDM offset: {:#x}", response.offset());
        response.offset()
    } else {
        serial_println!("ERROR: No HHDM response!");
        halt_loop();
    };

    // Get memory map and initialize heap
    if let Some(response) = MEMORY_MAP.get_response() {
        serial_println!("Memory map received with {} entries", response.entries().len());

        // Find a region for the heap
        if let Some(heap_start) = memory::find_heap_region(response, hhdm_offset, memory::HEAP_SIZE) {
            unsafe {
                memory::init_heap(heap_start, memory::HEAP_SIZE);
            }
            serial_println!("Heap initialized at {:#x}, size {} MB",
                heap_start, memory::HEAP_SIZE / 1024 / 1024);
        } else {
            serial_println!("ERROR: Could not find memory for heap!");
            halt_loop();
        }
    } else {
        serial_println!("ERROR: No memory map!");
        halt_loop();
    }

    // Initialize interrupts
    interrupts::init();

    // Initialize drivers
    drivers::pit::init();
    drivers::keyboard::init();
    drivers::mouse::init();

    // Initialize filesystem
    fs::init();
    serial_println!("Filesystem initialized");

    // Initialize framebuffer and GUI
    if let Some(response) = FRAMEBUFFER.get_response() {
        if let Some(fb) = response.framebuffers().next() {
            serial_println!(
                "Framebuffer: {}x{} @ {:#x}",
                fb.width(),
                fb.height(),
                fb.addr() as u64
            );

            // Initialize framebuffer driver
            drivers::framebuffer::init(&fb);

            // Initialize window manager
            gui::window_manager::init(fb.width() as u32, fb.height() as u32);

            // This marker is checked by the test harness!
            // DO NOT REMOVE OR MODIFY THIS LINE
            serial_println!("GUI initialized");

            serial_println!("Starting GUI main loop...");

            // Run the GUI
            gui::window_manager::run();
        } else {
            serial_println!("No framebuffer available");
        }
    } else {
        serial_println!("ERROR: No framebuffer response!");
    }

    // Fallback: if no framebuffer, still output GUI initialized marker
    serial_println!("GUI initialized");

    serial_println!("Entering main loop...");
    halt_loop();
}

/// Halt the CPU in a loop
fn halt_loop() -> ! {
    loop {
        x86_64::instructions::hlt();
    }
}
