//! Framebuffer driver for rust-OS.
//!
//! Provides basic drawing primitives for the GUI.

use spin::Mutex;
use lazy_static::lazy_static;
use alloc::vec::Vec;
use core::ptr;

use crate::serial_println;

/// Color in BGRA format (as used by most framebuffers)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub b: u8,
    pub g: u8,
    pub r: u8,
    pub a: u8,
}

impl Color {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn from_rgb(rgb: u32) -> Self {
        Self {
            r: ((rgb >> 16) & 0xFF) as u8,
            g: ((rgb >> 8) & 0xFF) as u8,
            b: (rgb & 0xFF) as u8,
            a: 255,
        }
    }

    pub fn to_u32(self) -> u32 {
        (self.a as u32) << 24 | (self.r as u32) << 16 | (self.g as u32) << 8 | (self.b as u32)
    }
}

/// Windows 3.1 color palette
pub mod colors {
    use super::Color;

    pub const BLACK: Color = Color::from_rgb(0x000000);
    pub const WHITE: Color = Color::from_rgb(0xFFFFFF);
    pub const DARK_GRAY: Color = Color::from_rgb(0x808080);
    pub const LIGHT_GRAY: Color = Color::from_rgb(0xC0C0C0);
    pub const NAVY: Color = Color::from_rgb(0x000080);
    pub const TEAL: Color = Color::from_rgb(0x008080);
    pub const RED: Color = Color::from_rgb(0xFF0000);
    pub const GREEN: Color = Color::from_rgb(0x00FF00);
    pub const BLUE: Color = Color::from_rgb(0x0000FF);
    pub const YELLOW: Color = Color::from_rgb(0xFFFF00);

    // Windows 3.1 specific
    pub const TITLE_BAR: Color = NAVY;
    pub const TITLE_TEXT: Color = WHITE;
    pub const BUTTON_FACE: Color = LIGHT_GRAY;
    pub const BUTTON_HIGHLIGHT: Color = WHITE;
    pub const BUTTON_SHADOW: Color = DARK_GRAY;
    pub const DESKTOP: Color = TEAL;
    pub const WINDOW_BG: Color = WHITE;
}

/// Rectangle structure
#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self { x, y, width, height }
    }

    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x
            && px < self.x + self.width as i32
            && py >= self.y
            && py < self.y + self.height as i32
    }

    pub fn right(&self) -> i32 {
        self.x + self.width as i32
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.height as i32
    }
}

/// Framebuffer information
pub struct FramebufferInfo {
    pub addr: *mut u8,
    pub width: usize,
    pub height: usize,
    pub pitch: usize,
    pub bpp: usize,
}

lazy_static! {
    /// Global framebuffer instance
    pub static ref FRAMEBUFFER: Mutex<Option<Framebuffer>> = Mutex::new(None);
}

/// Framebuffer with double buffering
pub struct Framebuffer {
    front: *mut u8,
    back: Vec<u8>,
    pub width: usize,
    pub height: usize,
    pitch: usize,
    bpp: usize,
}

unsafe impl Send for Framebuffer {}
unsafe impl Sync for Framebuffer {}

impl Framebuffer {
    /// Initialize framebuffer from Limine
    pub fn new(info: FramebufferInfo) -> Self {
        let buffer_size = info.pitch * info.height;
        let back = alloc::vec![0u8; buffer_size];

        Self {
            front: info.addr,
            back,
            width: info.width,
            height: info.height,
            pitch: info.pitch,
            bpp: info.bpp,
        }
    }

    /// Clear the back buffer with a color
    pub fn clear(&mut self, color: Color) {
        let pixel = color.to_u32();
        let pixels = self.back.len() / 4;
        let ptr = self.back.as_mut_ptr() as *mut u32;

        // Use direct writes - back buffer is regular RAM, not MMIO
        for i in 0..pixels {
            unsafe { *ptr.add(i) = pixel; }
        }
    }

    /// Set a pixel in the back buffer
    #[inline]
    pub fn set_pixel(&mut self, x: i32, y: i32, color: Color) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }

        let offset = (y as usize) * self.pitch + (x as usize) * (self.bpp / 8);
        if offset + 4 <= self.back.len() {
            let ptr = self.back.as_mut_ptr().wrapping_add(offset) as *mut u32;
            // Direct write - back buffer is regular RAM
            unsafe { *ptr = color.to_u32(); }
        }
    }

    /// Draw a filled rectangle (optimized with direct scanline writes)
    pub fn fill_rect(&mut self, rect: Rect, color: Color) {
        let pixel = color.to_u32();

        // Clamp bounds once at start
        let x_start = rect.x.max(0) as usize;
        let x_end = rect.right().min(self.width as i32) as usize;
        let y_start = rect.y.max(0) as usize;
        let y_end = rect.bottom().min(self.height as i32) as usize;

        if x_start >= x_end || y_start >= y_end {
            return;
        }

        let bpp = self.bpp / 8;
        let width = x_end - x_start;

        for y in y_start..y_end {
            let row_offset = y * self.pitch + x_start * bpp;
            let ptr = unsafe { self.back.as_mut_ptr().add(row_offset) as *mut u32 };
            for x in 0..width {
                unsafe { *ptr.add(x) = pixel; }
            }
        }
    }

    /// Draw a rectangle outline
    pub fn draw_rect(&mut self, rect: Rect, color: Color) {
        // Top and bottom
        for x in rect.x..rect.right() {
            self.set_pixel(x, rect.y, color);
            self.set_pixel(x, rect.bottom() - 1, color);
        }
        // Left and right
        for y in rect.y..rect.bottom() {
            self.set_pixel(rect.x, y, color);
            self.set_pixel(rect.right() - 1, y, color);
        }
    }

    /// Draw a horizontal line
    pub fn hline(&mut self, x1: i32, x2: i32, y: i32, color: Color) {
        let (start, end) = if x1 < x2 { (x1, x2) } else { (x2, x1) };
        for x in start..=end {
            self.set_pixel(x, y, color);
        }
    }

    /// Draw a vertical line
    pub fn vline(&mut self, x: i32, y1: i32, y2: i32, color: Color) {
        let (start, end) = if y1 < y2 { (y1, y2) } else { (y2, y1) };
        for y in start..=end {
            self.set_pixel(x, y, color);
        }
    }

    /// Draw a 3D beveled border (Windows 3.1 style)
    pub fn draw_bevel(&mut self, rect: Rect, raised: bool) {
        let (tl, br) = if raised {
            (colors::BUTTON_HIGHLIGHT, colors::BUTTON_SHADOW)
        } else {
            (colors::BUTTON_SHADOW, colors::BUTTON_HIGHLIGHT)
        };

        // Top and left (light)
        self.hline(rect.x, rect.right() - 1, rect.y, tl);
        self.vline(rect.x, rect.y, rect.bottom() - 1, tl);

        // Bottom and right (dark)
        self.hline(rect.x, rect.right() - 1, rect.bottom() - 1, br);
        self.vline(rect.right() - 1, rect.y, rect.bottom() - 1, br);
    }

    /// Draw text using the built-in bitmap font
    pub fn draw_text(&mut self, x: i32, y: i32, text: &str, color: Color) {
        use noto_sans_mono_bitmap::{get_raster, RasterizedChar, FontWeight, RasterHeight};

        let mut cursor_x = x;
        let char_height = RasterHeight::Size16;

        for c in text.chars() {
            if let Some(raster) = get_raster(c, FontWeight::Regular, char_height) {
                self.draw_char(cursor_x, y, &raster, color);
                cursor_x += raster.width() as i32;
            } else if c == ' ' {
                cursor_x += 8; // Space width
            }
        }
    }

    fn draw_char(&mut self, x: i32, y: i32, raster: &noto_sans_mono_bitmap::RasterizedChar, color: Color) {
        for (row, row_data) in raster.raster().iter().enumerate() {
            for (col, &intensity) in row_data.iter().enumerate() {
                if intensity > 128 {
                    self.set_pixel(x + col as i32, y + row as i32, color);
                }
            }
        }
    }

    /// Flip back buffer to front buffer
    pub fn flip(&mut self) {
        unsafe {
            ptr::copy_nonoverlapping(
                self.back.as_ptr(),
                self.front,
                self.back.len(),
            );
        }
    }
}

/// Initialize the framebuffer from Limine response
pub fn init(fb: &limine::framebuffer::Framebuffer) {
    let info = FramebufferInfo {
        addr: fb.addr() as *mut u8,
        width: fb.width() as usize,
        height: fb.height() as usize,
        pitch: fb.pitch() as usize,
        bpp: fb.bpp() as usize,
    };

    let framebuffer = Framebuffer::new(info);
    *FRAMEBUFFER.lock() = Some(framebuffer);

    serial_println!("Framebuffer initialized: {}x{}", fb.width(), fb.height());
}

/// Get access to the framebuffer for drawing
pub fn with_framebuffer<F, R>(f: F) -> Option<R>
where
    F: FnOnce(&mut Framebuffer) -> R,
{
    FRAMEBUFFER.lock().as_mut().map(f)
}
