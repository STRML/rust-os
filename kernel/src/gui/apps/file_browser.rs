//! File Browser application

use alloc::boxed::Box;
use crate::drivers::framebuffer::Rect;
use crate::gui::window_manager::WindowManager;
use crate::gui::widgets::Label;
use crate::serial_println;

/// Launch File Browser
pub fn launch(wm: &mut WindowManager) {
    let rect = Rect::new(200, 120, 350, 250);
    let id = wm.create_window("File Browser", rect);

    let label = Label::new("Documents/\n  readme.txt\n  hello.txt");
    wm.set_window_content(id, Box::new(label));

    serial_println!("File Browser window opened");
}
