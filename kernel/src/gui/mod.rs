//! GUI system for rust-OS.
//!
//! Implements a Windows 3.1-style windowing system.

pub mod window;
pub mod desktop;
pub mod window_manager;
pub mod widgets;
pub mod apps;
pub mod icons;

pub use window::{Window, WindowId};
pub use desktop::Desktop;
pub use window_manager::WindowManager;
pub use crate::drivers::framebuffer::{Color, Rect, colors};
