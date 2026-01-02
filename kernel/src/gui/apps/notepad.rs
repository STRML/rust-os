//! Notepad application

use alloc::boxed::Box;
use crate::drivers::framebuffer::Rect;
use crate::gui::window_manager::WindowManager;
use crate::gui::widgets::TextBox;
use crate::serial_println;

/// Launch Notepad
pub fn launch(wm: &mut WindowManager) {
    let rect = Rect::new(150, 100, 400, 300);
    let id = wm.create_window("Notepad", rect);

    let textbox = TextBox::with_text("Welcome to rust-OS Notepad!\n\nType here...");
    wm.set_window_content(id, Box::new(textbox));

    serial_println!("Notepad window opened");
}
