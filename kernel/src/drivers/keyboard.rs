//! PS/2 Keyboard driver.

use pc_keyboard::{layouts, DecodedKey, HandleControl, Keyboard, ScancodeSet1};
use spin::Mutex;
use lazy_static::lazy_static;
use alloc::collections::VecDeque;

use crate::serial_println;

/// Maximum number of queued key events
const MAX_QUEUE_SIZE: usize = 64;

lazy_static! {
    /// Keyboard decoder
    static ref KEYBOARD: Mutex<Keyboard<layouts::Us104Key, ScancodeSet1>> =
        Mutex::new(Keyboard::new(
            ScancodeSet1::new(),
            layouts::Us104Key,
            HandleControl::Ignore,
        ));

    /// Queue of decoded key events
    static ref KEY_QUEUE: Mutex<VecDeque<KeyEvent>> = Mutex::new(VecDeque::new());
}

/// A keyboard event
#[derive(Debug, Clone, Copy)]
pub struct KeyEvent {
    pub key: DecodedKey,
}

/// Add a scancode from the interrupt handler
pub fn add_scancode(scancode: u8) {
    let mut keyboard = KEYBOARD.lock();
    if let Ok(Some(key_event)) = keyboard.add_byte(scancode) {
        if let Some(key) = keyboard.process_keyevent(key_event) {
            let mut queue = KEY_QUEUE.lock();
            if queue.len() < MAX_QUEUE_SIZE {
                queue.push_back(KeyEvent { key });
            }
        }
    }
}

/// Poll for the next key event
pub fn poll_key() -> Option<KeyEvent> {
    KEY_QUEUE.lock().pop_front()
}

/// Check if there are pending key events
pub fn has_key() -> bool {
    !KEY_QUEUE.lock().is_empty()
}

/// Initialize the keyboard
pub fn init() {
    serial_println!("Keyboard initialized");
}
