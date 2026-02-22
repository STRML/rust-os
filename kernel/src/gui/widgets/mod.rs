//\! UI Widgets for rust-OS.

use alloc::string::String;
use crate::drivers::framebuffer::{Framebuffer, Rect};
use crate::drivers::keyboard::KeyEvent;

pub mod button;
pub mod textbox;
pub mod label;
pub mod menu;
pub mod scrollbar;

pub use button::Button;
pub use textbox::TextBox;
pub use label::Label;
pub use menu::{Menu, MenuBar, MenuItem};
pub use scrollbar::{Scrollbar, Orientation};

/// Action a widget wants the window manager to perform after its tick.
/// Carries minimal data — heavy loading (file content) happens in the handler.
pub enum PendingAction {
    /// Open a file from RamFS in Notepad
    OpenPathInNotepad { path: String, title: String },
}

/// Widget trait for all UI elements
pub trait Widget: Send + Sync {
    fn render(&self, fb: &mut Framebuffer, rect: Rect);
    fn handle_key(&mut self, _event: KeyEvent) {}
    fn handle_click(&mut self, _x: i32, _y: i32) {}
    /// Return a pending action and clear it. Called once per tick by the WM.
    fn take_pending_action(&mut self) -> Option<PendingAction> { None }
}
