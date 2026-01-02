//! TextBox widget for text editing

use alloc::string::String;
use pc_keyboard::DecodedKey;
use crate::drivers::framebuffer::{Framebuffer, Rect, colors};
use crate::drivers::keyboard::KeyEvent;
use super::Widget;

pub struct TextBox {
    pub text: String,
    pub cursor: usize,
    pub scroll_offset: usize,
}

impl TextBox {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            cursor: 0,
            scroll_offset: 0,
        }
    }

    pub fn with_text(text: &str) -> Self {
        let len = text.len();
        Self {
            text: String::from(text),
            cursor: len,
            scroll_offset: 0,
        }
    }
}

impl Widget for TextBox {
    fn render(&self, fb: &mut Framebuffer, rect: Rect) {
        // Background
        fb.fill_rect(rect, colors::WHITE);
        fb.draw_rect(rect, colors::DARK_GRAY);

        // Text
        let text_x = rect.x + 2;
        let text_y = rect.y + 2;

        // Simple single-line rendering
        let visible_text: String = self.text.chars().skip(self.scroll_offset).collect();
        fb.draw_text(text_x, text_y, &visible_text, colors::BLACK);

        // Draw cursor
        let cursor_x = text_x + ((self.cursor - self.scroll_offset) * 8) as i32;
        if cursor_x < rect.right() - 2 {
            fb.vline(cursor_x, rect.y + 2, rect.bottom() - 2, colors::BLACK);
        }
    }

    fn handle_key(&mut self, event: KeyEvent) {
        match event.key {
            DecodedKey::Unicode(c) => {
                if c == '\x08' {
                    // Backspace
                    if self.cursor > 0 {
                        self.cursor -= 1;
                        self.text.remove(self.cursor);
                    }
                } else if c == '\n' || c == '\r' {
                    self.text.push('\n');
                    self.cursor += 1;
                } else if !c.is_control() {
                    self.text.insert(self.cursor, c);
                    self.cursor += 1;
                }
            }
            DecodedKey::RawKey(_key) => {
                // Handle arrow keys, etc. if needed
            }
        }
    }
}

impl Default for TextBox {
    fn default() -> Self {
        Self::new()
    }
}
