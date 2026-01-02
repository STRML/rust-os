//! Label widget for displaying text

use alloc::string::String;
use crate::drivers::framebuffer::{Framebuffer, Rect, Color, colors};
use super::Widget;

pub struct Label {
    pub text: String,
    pub color: Color,
}

impl Label {
    pub fn new(text: &str) -> Self {
        Self {
            text: String::from(text),
            color: colors::BLACK,
        }
    }

    pub fn with_color(text: &str, color: Color) -> Self {
        Self {
            text: String::from(text),
            color,
        }
    }
}

impl Widget for Label {
    fn render(&self, fb: &mut Framebuffer, rect: Rect) {
        fb.draw_text(rect.x, rect.y, &self.text, self.color);
    }
}
