//! Settings application

use alloc::boxed::Box;
use crate::drivers::framebuffer::Rect;
use crate::gui::window_manager::WindowManager;
use crate::gui::widgets::Label;
use crate::serial_println;

/// Launch Settings
pub fn launch(wm: &mut WindowManager) {
    let rect = Rect::new(180, 140, 300, 200);
    let id = wm.create_window("Settings", rect);

    let label = Label::new("rust-OS v0.1.0\n\nA Windows 3.1-style OS\nwritten in Rust");
    wm.set_window_content(id, Box::new(label));

    serial_println!("Settings window opened");
}
