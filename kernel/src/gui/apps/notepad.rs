//\! Notepad application

use alloc::boxed::Box;
use crate::drivers::framebuffer::Rect;
use crate::gui::window_manager::WindowManager;
use crate::gui::widgets::TextBox;
use crate::serial_println;

/// Launch Notepad
pub fn launch(wm: &mut WindowManager) {
    let rect = Rect::new(150, 100, 400, 300);
    let id = wm.create_window("Notepad", rect);

    let textbox = TextBox::with_text("Welcome to rust-OS Notepad\!\n\nType here...");
    wm.set_window_content(id, Box::new(textbox));

    serial_println\!("Notepad window opened");
}

/// Launch Notepad pre-loaded with a file from RamFS (capped at 64 KB).
/// Uses lossy UTF-8 decoding: invalid bytes become U+FFFD, not a whole-content fallback.
pub fn launch_with_path(wm: &mut WindowManager, title: &str, path: &str) {
    use alloc::format;
    use alloc::string::String;

    let content: String = {
        let fs = crate::fs::FS.lock();
        match fs.read_file(path) {
            Some(bytes) => {
                // Cap at 64 KB to protect the 16 MB heap
                let capped = &bytes[..bytes.len().min(65_536)];
                // Lossy decode: bad bytes become U+FFFD replacement chars
                String::from_utf8_lossy(capped).into_owned()
            }
            None => String::from("[file not found]"),
        }
    };

    let window_title = format\!("{} - Notepad", title);
    let rect = Rect::new(170, 110, 420, 320);
    let id = wm.create_window(&window_title, rect);
    let tb = TextBox::with_text(&content);
    wm.set_window_content(id, Box::new(tb));
    serial_println\!("Notepad opened: {}", path);
}
