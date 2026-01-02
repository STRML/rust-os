//! Scrollbar widget for Windows 3.1-style UI

use crate::drivers::framebuffer::{Framebuffer, Rect, colors};
use super::Widget;

/// Orientation of the scrollbar
#[derive(Clone, Copy, PartialEq)]
pub enum Orientation {
    Horizontal,
    Vertical,
}

/// A Windows 3.1-style scrollbar
pub struct Scrollbar {
    orientation: Orientation,
    min_value: u32,
    max_value: u32,
    current_value: u32,
    page_size: u32,
    dragging: bool,
}

impl Scrollbar {
    pub fn new(orientation: Orientation) -> Self {
        Self {
            orientation,
            min_value: 0,
            max_value: 100,
            current_value: 0,
            page_size: 10,
            dragging: false,
        }
    }

    pub fn vertical() -> Self {
        Self::new(Orientation::Vertical)
    }

    pub fn horizontal() -> Self {
        Self::new(Orientation::Horizontal)
    }

    pub fn set_range(&mut self, min: u32, max: u32) {
        self.min_value = min;
        self.max_value = max;
        self.current_value = self.current_value.clamp(min, max);
    }

    pub fn set_value(&mut self, value: u32) {
        self.current_value = value.clamp(self.min_value, self.max_value);
    }

    pub fn get_value(&self) -> u32 {
        self.current_value
    }

    pub fn set_page_size(&mut self, size: u32) {
        self.page_size = size;
    }

    pub fn scroll_up(&mut self) {
        if self.current_value > self.min_value {
            self.current_value = self.current_value.saturating_sub(1);
        }
    }

    pub fn scroll_down(&mut self) {
        if self.current_value < self.max_value {
            self.current_value = (self.current_value + 1).min(self.max_value);
        }
    }

    pub fn page_up(&mut self) {
        self.current_value = self.current_value.saturating_sub(self.page_size);
        self.current_value = self.current_value.max(self.min_value);
    }

    pub fn page_down(&mut self) {
        self.current_value = (self.current_value + self.page_size).min(self.max_value);
    }

    fn calculate_thumb_rect(&self, rect: Rect) -> Rect {
        const BUTTON_SIZE: u32 = 16;
        const MIN_THUMB_SIZE: u32 = 16;

        let range = self.max_value.saturating_sub(self.min_value);
        if range == 0 {
            return Rect::new(rect.x, rect.y, 0, 0);
        }

        match self.orientation {
            Orientation::Vertical => {
                let track_height = rect.height.saturating_sub(BUTTON_SIZE * 2);
                let thumb_size = ((self.page_size as u64 * track_height as u64) / (range as u64 + self.page_size as u64)) as u32;
                let thumb_size = thumb_size.max(MIN_THUMB_SIZE).min(track_height);

                let available = track_height.saturating_sub(thumb_size);
                let position = if range > 0 {
                    ((self.current_value - self.min_value) as u64 * available as u64 / range as u64) as u32
                } else {
                    0
                };

                Rect::new(
                    rect.x,
                    rect.y + BUTTON_SIZE as i32 + position as i32,
                    rect.width,
                    thumb_size,
                )
            }
            Orientation::Horizontal => {
                let track_width = rect.width.saturating_sub(BUTTON_SIZE * 2);
                let thumb_size = ((self.page_size as u64 * track_width as u64) / (range as u64 + self.page_size as u64)) as u32;
                let thumb_size = thumb_size.max(MIN_THUMB_SIZE).min(track_width);

                let available = track_width.saturating_sub(thumb_size);
                let position = if range > 0 {
                    ((self.current_value - self.min_value) as u64 * available as u64 / range as u64) as u32
                } else {
                    0
                };

                Rect::new(
                    rect.x + BUTTON_SIZE as i32 + position as i32,
                    rect.y,
                    thumb_size,
                    rect.height,
                )
            }
        }
    }
}

impl Widget for Scrollbar {
    fn render(&self, fb: &mut Framebuffer, rect: Rect) {
        const BUTTON_SIZE: u32 = 16;

        match self.orientation {
            Orientation::Vertical => {
                // Draw track background
                fb.fill_rect(rect, colors::LIGHT_GRAY);
                fb.draw_rect(rect, colors::DARK_GRAY);

                // Up button
                let up_btn = Rect::new(rect.x, rect.y, rect.width, BUTTON_SIZE);
                fb.fill_rect(up_btn, colors::BUTTON_FACE);
                fb.draw_bevel(up_btn, true);
                // Draw up arrow
                let arrow_x = rect.x + (rect.width / 2) as i32;
                let arrow_y = rect.y + 4;
                fb.draw_text(arrow_x - 3, arrow_y, "^", colors::BLACK);

                // Down button
                let down_btn = Rect::new(
                    rect.x,
                    rect.y + rect.height as i32 - BUTTON_SIZE as i32,
                    rect.width,
                    BUTTON_SIZE,
                );
                fb.fill_rect(down_btn, colors::BUTTON_FACE);
                fb.draw_bevel(down_btn, true);
                // Draw down arrow
                let arrow_y = down_btn.y + 4;
                fb.draw_text(arrow_x - 3, arrow_y, "v", colors::BLACK);

                // Draw thumb
                let thumb = self.calculate_thumb_rect(rect);
                if thumb.width > 0 && thumb.height > 0 {
                    fb.fill_rect(thumb, colors::BUTTON_FACE);
                    fb.draw_bevel(thumb, true);
                }
            }
            Orientation::Horizontal => {
                // Draw track background
                fb.fill_rect(rect, colors::LIGHT_GRAY);
                fb.draw_rect(rect, colors::DARK_GRAY);

                // Left button
                let left_btn = Rect::new(rect.x, rect.y, BUTTON_SIZE, rect.height);
                fb.fill_rect(left_btn, colors::BUTTON_FACE);
                fb.draw_bevel(left_btn, true);
                fb.draw_text(rect.x + 4, rect.y + 2, "<", colors::BLACK);

                // Right button
                let right_btn = Rect::new(
                    rect.x + rect.width as i32 - BUTTON_SIZE as i32,
                    rect.y,
                    BUTTON_SIZE,
                    rect.height,
                );
                fb.fill_rect(right_btn, colors::BUTTON_FACE);
                fb.draw_bevel(right_btn, true);
                fb.draw_text(right_btn.x + 4, rect.y + 2, ">", colors::BLACK);

                // Draw thumb
                let thumb = self.calculate_thumb_rect(rect);
                if thumb.width > 0 && thumb.height > 0 {
                    fb.fill_rect(thumb, colors::BUTTON_FACE);
                    fb.draw_bevel(thumb, true);
                }
            }
        }
    }
}
