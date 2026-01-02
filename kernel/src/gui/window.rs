//! Window management for rust-OS.

use alloc::string::String;
use alloc::boxed::Box;
use crate::drivers::framebuffer::{Framebuffer, Rect, Color, colors};
use super::widgets::Widget;

/// Unique window identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WindowId(pub usize);

/// Window state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowState {
    Normal,
    Minimized,
    Maximized,
}

/// Window chrome dimensions
pub const TITLE_BAR_HEIGHT: u32 = 20;
pub const BORDER_WIDTH: u32 = 4;
pub const BUTTON_SIZE: u32 = 16;

/// A window in the GUI
pub struct Window {
    pub id: WindowId,
    pub title: String,
    pub rect: Rect,
    pub state: WindowState,
    pub content: Option<Box<dyn Widget>>,
    pub closable: bool,
    pub resizable: bool,
}

impl Window {
    pub fn new(id: WindowId, title: &str, rect: Rect) -> Self {
        Self {
            id,
            title: String::from(title),
            rect,
            state: WindowState::Normal,
            content: None,
            closable: true,
            resizable: true,
        }
    }

    /// Get the client area (content area inside window chrome)
    pub fn client_rect(&self) -> Rect {
        Rect::new(
            self.rect.x + BORDER_WIDTH as i32,
            self.rect.y + TITLE_BAR_HEIGHT as i32 + BORDER_WIDTH as i32,
            self.rect.width - 2 * BORDER_WIDTH,
            self.rect.height - TITLE_BAR_HEIGHT - 2 * BORDER_WIDTH,
        )
    }

    /// Get the title bar rectangle
    pub fn title_bar_rect(&self) -> Rect {
        Rect::new(
            self.rect.x + BORDER_WIDTH as i32,
            self.rect.y + BORDER_WIDTH as i32,
            self.rect.width - 2 * BORDER_WIDTH,
            TITLE_BAR_HEIGHT - BORDER_WIDTH,
        )
    }

    /// Get the close button rectangle
    pub fn close_button_rect(&self) -> Rect {
        let title_bar = self.title_bar_rect();
        Rect::new(
            title_bar.right() - BUTTON_SIZE as i32 - 2,
            title_bar.y + 2,
            BUTTON_SIZE,
            BUTTON_SIZE,
        )
    }

    /// Render the window
    pub fn render(&self, fb: &mut Framebuffer, focused: bool) {
        // Draw outer border (3D beveled)
        fb.fill_rect(self.rect, colors::BUTTON_FACE);
        fb.draw_bevel(self.rect, true);

        // Draw inner border
        let inner = Rect::new(
            self.rect.x + 1,
            self.rect.y + 1,
            self.rect.width - 2,
            self.rect.height - 2,
        );
        fb.draw_bevel(inner, true);

        // Draw title bar
        let title_bar = self.title_bar_rect();
        let title_color = if focused { colors::TITLE_BAR } else { colors::DARK_GRAY };
        fb.fill_rect(title_bar, title_color);

        // Draw title text
        fb.draw_text(
            title_bar.x + 4,
            title_bar.y + 3,
            &self.title,
            colors::TITLE_TEXT,
        );

        // Draw close button
        if self.closable {
            let close_btn = self.close_button_rect();
            fb.fill_rect(close_btn, colors::BUTTON_FACE);
            fb.draw_bevel(close_btn, true);
            // Draw X
            fb.draw_text(
                close_btn.x + 4,
                close_btn.y + 1,
                "X",
                colors::BLACK,
            );
        }

        // Draw client area background
        let client = self.client_rect();
        fb.fill_rect(client, colors::WINDOW_BG);

        // Render content widget if present
        if let Some(ref content) = self.content {
            content.render(fb, client);
        }
    }

    /// Check if a point is in the title bar (for dragging)
    pub fn hit_title_bar(&self, x: i32, y: i32) -> bool {
        let title_bar = self.title_bar_rect();
        let close_btn = self.close_button_rect();
        title_bar.contains(x, y) && !close_btn.contains(x, y)
    }

    /// Check if a point is on the close button
    pub fn hit_close_button(&self, x: i32, y: i32) -> bool {
        self.closable && self.close_button_rect().contains(x, y)
    }

    /// Set content widget
    pub fn set_content(&mut self, widget: Box<dyn Widget>) {
        self.content = Some(widget);
    }
}
