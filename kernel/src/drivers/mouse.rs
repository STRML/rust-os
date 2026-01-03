//! PS/2 Mouse driver.

use spin::Mutex;
use lazy_static::lazy_static;
use alloc::collections::VecDeque;
use x86_64::instructions::port::Port;

use crate::serial_println;

/// Maximum number of queued mouse events
const MAX_QUEUE_SIZE: usize = 64;

lazy_static! {
    /// Queue of mouse events
    static ref MOUSE_QUEUE: Mutex<VecDeque<MouseEvent>> = Mutex::new(VecDeque::new());

    /// Current mouse state
    static ref MOUSE_STATE: Mutex<MouseState> = Mutex::new(MouseState::default());
}

/// Mouse button state
#[derive(Debug, Clone, Copy, Default)]
pub struct MouseButtons {
    pub left: bool,
    pub right: bool,
    pub middle: bool,
}

/// Mouse movement event
#[derive(Debug, Clone, Copy)]
pub struct MouseEvent {
    pub dx: i16,
    pub dy: i16,
    pub buttons: MouseButtons,
}

/// Internal mouse state for packet parsing
#[derive(Default)]
struct MouseState {
    packet_index: usize,
    packets: [u8; 3],
    x: i32,
    y: i32,
}

/// Add a mouse packet byte from the interrupt handler
pub fn add_packet(byte: u8) {
    let mut state = MOUSE_STATE.lock();

    // First byte must have bit 3 set (always 1 in PS/2 protocol)
    if state.packet_index == 0 && (byte & 0x08) == 0 {
        // Resync
        return;
    }

    let idx = state.packet_index;
    state.packets[idx] = byte;
    state.packet_index += 1;

    if state.packet_index == 3 {
        state.packet_index = 0;

        let status = state.packets[0];
        let mut dx = state.packets[1] as i16;
        let mut dy = state.packets[2] as i16;

        // Handle sign extension
        if status & 0x10 != 0 {
            dx -= 256;
        }
        if status & 0x20 != 0 {
            dy -= 256;
        }

        // PS/2 mouse Y is inverted
        dy = -dy;

        let buttons = MouseButtons {
            left: status & 0x01 != 0,
            right: status & 0x02 != 0,
            middle: status & 0x04 != 0,
        };

        let event = MouseEvent { dx, dy, buttons };

        let mut queue = MOUSE_QUEUE.lock();
        if queue.len() < MAX_QUEUE_SIZE {
            queue.push_back(event);
        }
    }
}

/// Poll for the next mouse event
pub fn poll_event() -> Option<MouseEvent> {
    MOUSE_QUEUE.lock().pop_front()
}

/// Check if there are pending mouse events
pub fn has_event() -> bool {
    !MOUSE_QUEUE.lock().is_empty()
}

/// Wait for PS/2 controller to be ready for input
fn wait_for_write() {
    let mut status_port: Port<u8> = Port::new(0x64);
    for _ in 0..100_000 {
        if unsafe { status_port.read() } & 0x02 == 0 {
            return;
        }
    }
}

/// Wait for PS/2 controller to have data
fn wait_for_read() {
    let mut status_port: Port<u8> = Port::new(0x64);
    for _ in 0..100_000 {
        if unsafe { status_port.read() } & 0x01 != 0 {
            return;
        }
    }
}

/// Send a command to the PS/2 controller
fn send_command(cmd: u8) {
    wait_for_write();
    let mut cmd_port: Port<u8> = Port::new(0x64);
    unsafe { cmd_port.write(cmd) };
}

/// Send data to the PS/2 mouse
fn send_mouse_data(data: u8) {
    send_command(0xD4); // Write to mouse
    wait_for_write();
    let mut data_port: Port<u8> = Port::new(0x60);
    unsafe { data_port.write(data) };
}

/// Read data from PS/2 controller
fn read_data() -> u8 {
    wait_for_read();
    let mut data_port: Port<u8> = Port::new(0x60);
    unsafe { data_port.read() }
}

/// Initialize the PS/2 mouse
pub fn init() {
    // Disable interrupts during init to prevent race conditions
    // (interrupt handler would steal the ACK bytes)
    x86_64::instructions::interrupts::disable();

    // Enable auxiliary device (mouse)
    send_command(0xA8);

    // Get compaq status byte
    send_command(0x20);
    let status = read_data();

    // Enable IRQ12 and disable mouse clock disable
    let status = (status | 0x02) & !0x20;
    send_command(0x60);
    wait_for_write();
    let mut data_port: Port<u8> = Port::new(0x60);
    unsafe { data_port.write(status) };

    // Set defaults
    send_mouse_data(0xF6);
    let _ = read_data(); // ACK

    // Enable mouse
    send_mouse_data(0xF4);
    let _ = read_data(); // ACK

    // Re-enable interrupts now that init is complete
    x86_64::instructions::interrupts::enable();

    serial_println!("Mouse initialized");
}
