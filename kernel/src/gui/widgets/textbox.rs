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

        let text_x = rect.x + 2;
        let mut text_y = rect.y + 2;
        let char_width = 8;
        let line_height = 16;
        let max_chars_per_line = ((rect.width - 4) / char_width as u32) as usize;
        let max_lines = ((rect.height - 4) / line_height as u32) as usize;

        // Word wrap rendering
        let mut current_line = String::new();
        let mut lines_drawn = 0;

        for c in self.text.chars() {
            if c == '\n' || current_line.len() >= max_chars_per_line {
                if lines_drawn < max_lines {
                    fb.draw_text(text_x, text_y, &current_line, colors::BLACK);
                    text_y += line_height;
                    lines_drawn += 1;
                }
                current_line.clear();
                if c != '\n' {
                    current_line.push(c);
                }
            } else {
                current_line.push(c);
            }
        }

        // Draw remaining text
        if !current_line.is_empty() && lines_drawn < max_lines {
            fb.draw_text(text_x, text_y, &current_line, colors::BLACK);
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
