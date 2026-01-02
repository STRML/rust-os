//! Button widget

use alloc::string::String;
use crate::drivers::framebuffer::{Framebuffer, Rect, colors};
use super::Widget;

pub struct Button {
    pub text: String,
    pub pressed: bool,
}

impl Button {
    pub fn new(text: &str) -> Self {
        Self {
            text: String::from(text),
            pressed: false,
        }
    }
}

impl Widget for Button {
    fn render(&self, fb: &mut Framebuffer, rect: Rect) {
        fb.fill_rect(rect, colors::BUTTON_FACE);
        fb.draw_bevel(rect, !self.pressed);

        // Center text
        let text_x = rect.x + 4;
        let text_y = rect.y + (rect.height as i32 - 16) / 2;
        fb.draw_text(text_x, text_y, &self.text, colors::BLACK);
    }
}
