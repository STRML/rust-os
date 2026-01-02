//! Desktop for rust-OS.
//!
//! Shows the teal background with application icons.

use alloc::vec::Vec;
use alloc::string::String;
use crate::drivers::framebuffer::{Framebuffer, Rect, Color, colors};

/// Desktop icon
#[derive(Clone)]
pub struct DesktopIcon {
    pub name: String,
    pub rect: Rect,
    pub app_id: &'static str,
    pub selected: bool,
}

impl DesktopIcon {
    pub fn new(name: &str, x: i32, y: i32, app_id: &'static str) -> Self {
        Self {
            name: String::from(name),
            rect: Rect::new(x, y, 64, 64),
            app_id,
            selected: false,
        }
    }

    pub fn render(&self, fb: &mut Framebuffer) {
        // Draw icon background if selected
        if self.selected {
            fb.fill_rect(self.rect, colors::NAVY);
        }

        // Draw simple icon (just a square for now)
        let icon_rect = Rect::new(
            self.rect.x + 16,
            self.rect.y + 4,
            32,
            32,
        );
        fb.fill_rect(icon_rect, colors::WHITE);
        fb.draw_rect(icon_rect, colors::BLACK);

        // Draw icon label
        let text_y = self.rect.y + 40;
        let text_color = if self.selected { colors::WHITE } else { colors::WHITE };
        fb.draw_text(self.rect.x + 4, text_y, &self.name, text_color);
    }
}

/// The desktop
pub struct Desktop {
    pub icons: Vec<DesktopIcon>,
    pub background_color: Color,
}

impl Desktop {
    pub fn new() -> Self {
        let mut icons = Vec::new();

        // Create default icons
        icons.push(DesktopIcon::new("Notepad", 20, 20, "notepad"));
        icons.push(DesktopIcon::new("Files", 20, 100, "file_browser"));
        icons.push(DesktopIcon::new("Settings", 20, 180, "settings"));
        icons.push(DesktopIcon::new("Mines", 20, 260, "minesweeper"));

        Self {
            icons,
            background_color: colors::TEAL,
        }
    }

    pub fn render(&self, fb: &mut Framebuffer) {
        // Clear with desktop color
        fb.clear(self.background_color);

        // Draw icons
        for icon in &self.icons {
            icon.render(fb);
        }
    }

    /// Find icon at position
    pub fn icon_at(&self, x: i32, y: i32) -> Option<usize> {
        for (i, icon) in self.icons.iter().enumerate() {
            if icon.rect.contains(x, y) {
                return Some(i);
            }
        }
        None
    }

    /// Select an icon
    pub fn select_icon(&mut self, index: Option<usize>) {
        for (i, icon) in self.icons.iter_mut().enumerate() {
            icon.selected = Some(i) == index;
        }
    }
}

impl Default for Desktop {
    fn default() -> Self {
        Self::new()
    }
}
