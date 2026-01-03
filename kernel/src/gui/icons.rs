//! Desktop icons for rust-OS (Windows 3.1 style pixel art)

use crate::drivers::framebuffer::{Framebuffer, Color, colors};

/// Draw a notepad/document icon at position
pub fn draw_notepad(fb: &mut Framebuffer, x: i32, y: i32) {
    // Document with folded corner - 32x32
    let w = colors::WHITE;
    let b = colors::BLACK;
    let g = colors::LIGHT_GRAY;
    let n = colors::NAVY;

    // Main document body (white with black outline)
    for dy in 0..28 {
        for dx in 0..24 {
            fb.set_pixel(x + dx + 2, y + dy + 4, w);
        }
    }

    // Folded corner (top right)
    for dy in 0..6 {
        for dx in 0..(6 - dy) {
            fb.set_pixel(x + 20 + dx, y + dy + 4, g);
        }
    }

    // Outline
    for dx in 0..20 {
        fb.set_pixel(x + dx + 2, y + 4, b);
        fb.set_pixel(x + dx + 2, y + 31, b);
    }
    for dy in 0..28 {
        fb.set_pixel(x + 2, y + dy + 4, b);
        fb.set_pixel(x + 25, y + dy + 4, b);
    }
    // Fold line
    for i in 0..6 {
        fb.set_pixel(x + 20, y + 4 + i, b);
        fb.set_pixel(x + 20 + i, y + 10, b);
    }

    // Text lines (blue)
    for line in 0..5 {
        let ly = y + 14 + line * 3;
        let line_width = if line == 4 { 10 } else { 14 };
        for dx in 0..line_width {
            fb.set_pixel(x + 6 + dx, ly, n);
        }
    }
}

/// Draw a folder icon at position
pub fn draw_folder(fb: &mut Framebuffer, x: i32, y: i32) {
    // Classic folder - 32x32
    let y_base = colors::YELLOW;
    let y_dark = Color::from_rgb(0xC0A000);
    let b = colors::BLACK;

    // Folder tab (top)
    for dy in 0..4 {
        for dx in 0..10 {
            fb.set_pixel(x + dx + 2, y + dy + 6, y_base);
        }
    }
    fb.set_pixel(x + 12, y + 8, y_base);
    fb.set_pixel(x + 12, y + 9, y_base);

    // Main folder body
    for dy in 0..18 {
        for dx in 0..26 {
            fb.set_pixel(x + dx + 2, y + dy + 10, y_base);
        }
    }

    // Folder front (darker yellow for 3D effect)
    for dy in 0..14 {
        for dx in 0..24 {
            fb.set_pixel(x + dx + 4, y + dy + 14, y_dark);
        }
    }

    // Outline - tab
    for dx in 0..11 {
        fb.set_pixel(x + dx + 2, y + 6, b);
    }
    fb.set_pixel(x + 2, y + 7, b);
    fb.set_pixel(x + 2, y + 8, b);
    fb.set_pixel(x + 2, y + 9, b);
    fb.set_pixel(x + 12, y + 7, b);
    fb.set_pixel(x + 13, y + 8, b);
    fb.set_pixel(x + 13, y + 9, b);

    // Outline - body
    for dx in 0..27 {
        fb.set_pixel(x + dx + 2, y + 10, b);
        fb.set_pixel(x + dx + 2, y + 27, b);
    }
    for dy in 0..18 {
        fb.set_pixel(x + 2, y + dy + 10, b);
        fb.set_pixel(x + 28, y + dy + 10, b);
    }
}

/// Draw a settings/control panel icon at position
pub fn draw_settings(fb: &mut Framebuffer, x: i32, y: i32) {
    // Gear/cog icon - 32x32
    let g = colors::LIGHT_GRAY;
    let d = colors::DARK_GRAY;
    let b = colors::BLACK;

    // Draw gear teeth (8 teeth around)
    let cx = x + 16;
    let cy = y + 16;

    // Outer gear body
    for dy in -8..=8 {
        for dx in -8..=8 {
            let dist_sq = dx * dx + dy * dy;
            if dist_sq <= 64 {
                fb.set_pixel(cx + dx, cy + dy, g);
            }
        }
    }

    // Gear teeth (simplified - 4 cardinal + 4 diagonal)
    // Top
    for dx in -3..=3 {
        for dy in -12..-8 {
            fb.set_pixel(cx + dx, cy + dy, g);
        }
    }
    // Bottom
    for dx in -3..=3 {
        for dy in 8..12 {
            fb.set_pixel(cx + dx, cy + dy, g);
        }
    }
    // Left
    for dy in -3..=3 {
        for dx in -12..-8 {
            fb.set_pixel(cx + dx, cy + dy, g);
        }
    }
    // Right
    for dy in -3..=3 {
        for dx in 8..12 {
            fb.set_pixel(cx + dx, cy + dy, g);
        }
    }
    // Diagonal teeth
    for i in 0..4 {
        // Top-left
        fb.set_pixel(cx - 8 + i, cy - 10 + i, g);
        fb.set_pixel(cx - 9 + i, cy - 9 + i, g);
        fb.set_pixel(cx - 10 + i, cy - 8 + i, g);
        // Top-right
        fb.set_pixel(cx + 8 - i, cy - 10 + i, g);
        fb.set_pixel(cx + 9 - i, cy - 9 + i, g);
        fb.set_pixel(cx + 10 - i, cy - 8 + i, g);
        // Bottom-left
        fb.set_pixel(cx - 8 + i, cy + 10 - i, g);
        fb.set_pixel(cx - 9 + i, cy + 9 - i, g);
        fb.set_pixel(cx - 10 + i, cy + 8 - i, g);
        // Bottom-right
        fb.set_pixel(cx + 8 - i, cy + 10 - i, g);
        fb.set_pixel(cx + 9 - i, cy + 9 - i, g);
        fb.set_pixel(cx + 10 - i, cy + 8 - i, g);
    }

    // Inner hole (dark)
    for dy in -3..=3 {
        for dx in -3..=3 {
            let dist_sq = dx * dx + dy * dy;
            if dist_sq <= 9 {
                fb.set_pixel(cx + dx, cy + dy, d);
            }
        }
    }

    // Center dot
    fb.set_pixel(cx, cy, b);
}

/// Draw a minesweeper/bomb icon at position
pub fn draw_minesweeper(fb: &mut Framebuffer, x: i32, y: i32) {
    // Bomb/mine icon - 32x32
    let b = colors::BLACK;
    let d = colors::DARK_GRAY;
    let w = colors::WHITE;
    let r = colors::RED;

    let cx = x + 16;
    let cy = y + 16;

    // Main bomb body (circle)
    for dy in -7..=7 {
        for dx in -7..=7 {
            let dist_sq = dx * dx + dy * dy;
            if dist_sq <= 49 {
                fb.set_pixel(cx + dx, cy + dy, b);
            }
        }
    }

    // Spikes
    // Top
    for i in 0..5 {
        fb.set_pixel(cx, cy - 8 - i, b);
        fb.set_pixel(cx - 1, cy - 8 - i, b);
        fb.set_pixel(cx + 1, cy - 8 - i, b);
    }
    // Bottom
    for i in 0..5 {
        fb.set_pixel(cx, cy + 8 + i, b);
    }
    // Left
    for i in 0..5 {
        fb.set_pixel(cx - 8 - i, cy, b);
    }
    // Right
    for i in 0..5 {
        fb.set_pixel(cx + 8 + i, cy, b);
    }
    // Diagonals
    for i in 0..4 {
        fb.set_pixel(cx - 6 - i, cy - 6 - i, b);
        fb.set_pixel(cx + 6 + i, cy - 6 - i, b);
        fb.set_pixel(cx - 6 - i, cy + 6 + i, b);
        fb.set_pixel(cx + 6 + i, cy + 6 + i, b);
    }

    // Highlight (shine)
    fb.set_pixel(cx - 3, cy - 3, w);
    fb.set_pixel(cx - 2, cy - 3, w);
    fb.set_pixel(cx - 3, cy - 2, w);

    // Fuse
    fb.set_pixel(cx + 1, cy - 9, d);
    fb.set_pixel(cx + 2, cy - 10, d);
    fb.set_pixel(cx + 3, cy - 11, r);
    fb.set_pixel(cx + 4, cy - 11, r);
    fb.set_pixel(cx + 3, cy - 12, r);
}

/// Draw icon by app_id
pub fn draw_icon(fb: &mut Framebuffer, x: i32, y: i32, app_id: &str) {
    match app_id {
        "notepad" => draw_notepad(fb, x, y),
        "file_browser" => draw_folder(fb, x, y),
        "settings" => draw_settings(fb, x, y),
        "minesweeper" => draw_minesweeper(fb, x, y),
        _ => {
            // Default: simple square
            for dy in 4..36 {
                for dx in 4..28 {
                    fb.set_pixel(x + dx, y + dy, colors::WHITE);
                }
            }
        }
    }
}
