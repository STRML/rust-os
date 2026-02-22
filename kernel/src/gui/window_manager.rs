//! Window manager for rust-OS.

use alloc::vec::Vec;
use alloc::boxed::Box;
use spin::Mutex;
use lazy_static::lazy_static;

use crate::drivers::framebuffer::{Framebuffer, Rect, with_framebuffer};
use crate::drivers::keyboard::{self, KeyEvent};
use crate::drivers::mouse::{self, MouseEvent};
use crate::serial_println;

use super::window::{Window, WindowId};
use super::desktop::Desktop;
use super::widgets::Widget;

/// Drag state
struct DragState {
    window_id: WindowId,
    offset_x: i32,
    offset_y: i32,
}

lazy_static! {
    /// Global window manager
    pub static ref WINDOW_MANAGER: Mutex<WindowManager> = Mutex::new(WindowManager::new());
}

/// The window manager
pub struct WindowManager {
    windows: Vec<Window>,
    next_id: usize,
    focused: Option<WindowId>,
    desktop: Desktop,
    drag: Option<DragState>,
    cursor_x: i32,
    cursor_y: i32,
    last_click_time: u64,
    last_left_down: bool,
    screen_width: u32,
    screen_height: u32,
}

impl WindowManager {
    pub fn new() -> Self {
        Self {
            windows: Vec::new(),
            next_id: 1,
            focused: None,
            desktop: Desktop::new(),
            drag: None,
            cursor_x: 100,
            cursor_y: 100,
            last_click_time: 0,
            last_left_down: false,
            screen_width: 800,
            screen_height: 600,
        }
    }

    /// Set screen dimensions
    pub fn set_screen_size(&mut self, width: u32, height: u32) {
        self.screen_width = width;
        self.screen_height = height;
        self.cursor_x = (width / 2) as i32;
        self.cursor_y = (height / 2) as i32;
    }

    /// Create a new window
    pub fn create_window(&mut self, title: &str, rect: Rect) -> WindowId {
        let id = WindowId(self.next_id);
        self.next_id += 1;

        let window = Window::new(id, title, rect);
        self.windows.push(window);
        self.focused = Some(id);

        serial_println!("{} window opened", title);
        id
    }

    /// Close a window
    pub fn close_window(&mut self, id: WindowId) {
        if let Some(pos) = self.windows.iter().position(|w| w.id == id) {
            self.windows.remove(pos);
            if self.focused == Some(id) {
                self.focused = self.windows.last().map(|w| w.id);
            }
        }
    }

    /// Get mutable access to a window
    pub fn get_window_mut(&mut self, id: WindowId) -> Option<&mut Window> {
        self.windows.iter_mut().find(|w| w.id == id)
    }

    /// Set window content
    pub fn set_window_content(&mut self, id: WindowId, content: Box<dyn Widget>) {
        if let Some(window) = self.get_window_mut(id) {
            window.set_content(content);
        }
    }

    /// Focus a window and bring to front
    fn focus_window(&mut self, id: WindowId) {
        if let Some(pos) = self.windows.iter().position(|w| w.id == id) {
            let window = self.windows.remove(pos);
            self.windows.push(window);
            self.focused = Some(id);
        }
    }

    /// Handle mouse input
    pub fn handle_mouse(&mut self, event: MouseEvent) {
        // Update cursor position
        self.cursor_x += event.dx as i32;
        self.cursor_y += event.dy as i32;

        // Clamp to screen
        self.cursor_x = self.cursor_x.clamp(0, self.screen_width as i32 - 1);
        self.cursor_y = self.cursor_y.clamp(0, self.screen_height as i32 - 1);

        let x = self.cursor_x;
        let y = self.cursor_y;

        // Handle dragging
        if let Some(ref drag) = self.drag {
            if event.buttons.left {
                // Continue dragging
                if let Some(window) = self.windows.iter_mut().find(|w| w.id == drag.window_id) {
                    window.rect.x = x - drag.offset_x;
                    window.rect.y = y - drag.offset_y;
                }
                return;
            } else {
                // Stop dragging
                self.drag = None;
            }
        }

        // Only process click on the button-down edge (false -> true)
        let left_edge = event.buttons.left && !self.last_left_down;
        self.last_left_down = event.buttons.left;

        // Check for clicks
        if left_edge {
            // Check windows from top to bottom (reverse order)
            for i in (0..self.windows.len()).rev() {
                let window = &self.windows[i];
                if window.rect.contains(x, y) {
                    let id = window.id;

                    // Check close button
                    if window.hit_close_button(x, y) {
                        self.close_window(id);
                        return;
                    }

                    // Check title bar for dragging
                    if window.hit_title_bar(x, y) {
                        let window = &self.windows[i];
                        self.drag = Some(DragState {
                            window_id: id,
                            offset_x: x - window.rect.x,
                            offset_y: y - window.rect.y,
                        });
                    } else {
                        // Click in client area - forward to widget
                        let client = window.client_rect();
                        if client.contains(x, y) {
                            if let Some(ref mut content) = self.windows[i].content {
                                content.handle_click(x - client.x, y - client.y);
                            }
                        }
                    }

                    // Focus window
                    self.focus_window(id);
                    return;
                }
            }

            // Click on desktop - check icons
            if let Some(icon_index) = self.desktop.icon_at(x, y) {
                self.desktop.select_icon(Some(icon_index));

                // Check for double-click
                let current_time = crate::interrupts::get_ticks();
                if current_time - self.last_click_time < 50 {
                    // Double-click - launch app
                    let app_id = self.desktop.icons[icon_index].app_id;
                    self.launch_app(app_id);
                }
                self.last_click_time = current_time;
            } else {
                self.desktop.select_icon(None);
            }
        }
    }

    /// Handle keyboard input
    pub fn handle_keyboard(&mut self, event: KeyEvent) {
        // Forward to focused window
        if let Some(focused_id) = self.focused {
            if let Some(window) = self.windows.iter_mut().find(|w| w.id == focused_id) {
                if let Some(ref mut content) = window.content {
                    content.handle_key(event);
                }
            }
        }
    }

    /// Launch an application
    pub fn launch_app(&mut self, app_id: &str) {
        use super::apps;

        match app_id {
            "notepad" => apps::notepad::launch(self),
            "file_browser" => apps::file_browser::launch(self),
            "settings" => apps::settings::launch(self),
            "minesweeper" => apps::minesweeper::launch(self),
            _ => serial_println!("Unknown app: {}", app_id),
        }
    }

    /// Render everything
    pub fn render(&self, fb: &mut Framebuffer) {
        // Render desktop
        self.desktop.render(fb);

        // Render windows (bottom to top)
        for window in &self.windows {
            let is_focused = self.focused == Some(window.id);
            window.render(fb, is_focused);
        }

        // Render cursor
        self.render_cursor(fb);

        // Flip to screen
        fb.flip();
    }

    fn render_cursor(&self, fb: &mut Framebuffer) {
        use crate::drivers::framebuffer::colors;

        let x = self.cursor_x;
        let y = self.cursor_y;

        // Draw a simple arrow cursor
        for i in 0..12 {
            fb.set_pixel(x, y + i, colors::WHITE);
            fb.set_pixel(x + 1, y + i, colors::BLACK);
        }
        for i in 0..8 {
            fb.set_pixel(x + i, y + i, colors::WHITE);
            fb.set_pixel(x + i + 1, y + i, colors::BLACK);
        }
    }

    /// Main event loop tick
    pub fn tick(&mut self) {
        // Process mouse events
        while let Some(event) = mouse::poll_event() {
            self.handle_mouse(event);
        }
        // Process keyboard events
        while let Some(event) = keyboard::poll_key() {
            self.handle_keyboard(event);
        }
        // Dispatch any pending widget actions
        self.dispatch_pending_actions();
    }

    /// Poll focused window's widget for a pending action and dispatch it.
    fn dispatch_pending_actions(&mut self) {
        use super::widgets::PendingAction;

        let action = if let Some(id) = self.focused {
            self.windows.iter_mut()
                .find(|w| w.id == id)
                .and_then(|w| w.content.as_mut())
                .and_then(|c| c.take_pending_action())
        } else {
            None
        };

        if let Some(action) = action {
            match action {
                PendingAction::OpenPathInNotepad { path, title } => {
                    super::apps::notepad::launch_with_path(self, &title, &path);
                }
            }
        }
    }
}

impl Default for WindowManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Initialize the window manager
pub fn init(width: u32, height: u32) {
    WINDOW_MANAGER.lock().set_screen_size(width, height);
    serial_println!("Window manager initialized");
}

/// Run the main GUI loop
pub fn run() -> ! {
    serial_println!("Entering run loop...");
    loop {
        // Process input
        WINDOW_MANAGER.lock().tick();

        // Render
        with_framebuffer(|fb| {
            WINDOW_MANAGER.lock().render(fb);
        });

        // Small delay
        for _ in 0..10000 {
            core::hint::spin_loop();
        }
    }
}
