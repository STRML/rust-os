//\! File Browser application — Windows 3.1-style file manager

use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::format;
use core::sync::atomic::{AtomicI32, Ordering};

use crate::drivers::framebuffer::{Framebuffer, Rect, colors};
use crate::drivers::keyboard::KeyEvent;
use crate::gui::widgets::{Widget, PendingAction};
use crate::gui::window_manager::WindowManager;
use crate::serial_println;

// Layout constants (i32 for arithmetic; cast to u32 only at Rect::new call sites)
const PATH_BAR_HEIGHT: i32 = 20;
const STATUS_BAR_HEIGHT: i32 = 18;
const ITEM_HEIGHT: i32 = 16;
/// Double-click window: 50 ticks @ 100 Hz PIT = 500 ms
const DOUBLE_CLICK_TICKS: u64 = 50;

/// A single entry in the directory listing
struct DirEntry {
    name: String,   // clean name (no trailing slash)
    is_dir: bool,
    size: usize,    // 0 for dirs
}

/// Windows 3.1-style file browser widget
pub struct FileBrowserWidget {
    current_path: String,
    entries: Vec<DirEntry>,
    selected_idx: Option<usize>,
    scroll_offset: usize,
    last_click_time: u64,
    last_click_idx: Option<usize>,
    status_msg: String,
    last_render_height: AtomicI32,  // set during render(&self), read in handle_click()
    pending: Option<PendingAction>,
}

impl FileBrowserWidget {
    pub fn new() -> Self {
        let mut fb = Self {
            current_path: String::from("/"),
            entries: Vec::new(),
            selected_idx: None,
            scroll_offset: 0,
            last_click_time: 0,
            last_click_idx: None,
            status_msg: String::new(),
            last_render_height: AtomicI32::new(280),
            pending: None,
        };
        fb.load_dir();
        fb
    }

    /// Load entries for `current_path` from global RamFS.
    /// Single lock acquisition: collects all names AND file sizes in one scope.
    fn load_dir(&mut self) {
        self.entries.clear();
        self.selected_idx = None;
        self.scroll_offset = 0;
        // Reset double-click tracking so post-navigation clicks don't inherit stale state
        self.last_click_time = 0;
        self.last_click_idx = None;

        // Collect everything in one lock scope to avoid repeated acquisition
        let (mut dirs, mut files): (Vec<String>, Vec<(String, usize)>) = {
            let fs = crate::fs::FS.lock();
            let raw = fs.list_dir(&self.current_path);
            let mut dirs = Vec::new();
            let mut files = Vec::new();
            for name in raw {
                if name.ends_with('/') {
                    dirs.push(name.trim_end_matches('/').to_string());
                } else {
                    let file_path = if self.current_path == "/" {
                        format\!("/{}", name)
                    } else {
                        format\!("{}/{}", self.current_path, name)
                    };
                    let size = fs.read_file(&file_path).map(|b| b.len()).unwrap_or(0);
                    files.push((name, size));
                }
            }
            (dirs, files)
        }; // ← FS lock released here

        dirs.sort();
        files.sort_by(|a, b| a.0.cmp(&b.0));

        // Parent entry first (except at root)
        if self.current_path \!= "/" {
            self.entries.push(DirEntry { name: String::from(".."), is_dir: true, size: 0 });
        }
        for d in dirs {
            self.entries.push(DirEntry { name: d, is_dir: true, size: 0 });
        }
        for (name, size) in files {
            self.entries.push(DirEntry { name, is_dir: false, size });
        }

        let dir_count = self.entries.iter().filter(|e| e.is_dir && e.name \!= "..").count();
        let file_count = self.entries.iter().filter(|e| \!e.is_dir).count();
        self.status_msg = format\!("{} file(s), {} dir(s)", file_count, dir_count);
        serial_println\!("FileBrowser: {} entries at {}", self.entries.len(), self.current_path);
    }

    /// Build child path from current_path and a name (no trailing slash)
    fn child_path(&self, name: &str) -> String {
        if self.current_path == "/" {
            format\!("/{}", name)
        } else {
            format\!("{}/{}", self.current_path, name)
        }
    }

    /// Navigate into a directory (or ".." to go up)
    fn enter_dir(&mut self, name: &str) {
        if name == ".." {
            if let Some(pos) = self.current_path.rfind('/') {
                self.current_path = if pos == 0 {
                    String::from("/")
                } else {
                    self.current_path[..pos].to_string()
                };
            }
        } else {
            self.current_path = self.child_path(name);
        }
        self.load_dir();
    }

    /// Request to open a file. Only .txt files are supported; others show a message.
    fn open_file(&mut self, name: &str) {
        if \!name.ends_with(".txt") {
            self.status_msg = format\!("Cannot open '{}': only .txt files supported", name);
            return;
        }
        let path = self.child_path(name);
        serial_println\!("FileBrowser: signalling open {}", path);
        self.pending = Some(PendingAction::OpenPathInNotepad {
            path,
            title: name.to_string(),
        });
    }

    /// Activate the currently selected entry
    fn activate_selected(&mut self) {
        if let Some(idx) = self.selected_idx {
            if let Some(entry) = self.entries.get(idx) {
                if entry.is_dir {
                    let name = entry.name.clone();
                    self.enter_dir(&name);
                } else {
                    let name = entry.name.clone();
                    self.open_file(&name);
                }
            }
        }
    }

    /// How many items fit in the list area given total client height
    fn visible_rows(&self, client_h: i32) -> usize {
        let list_h = client_h - PATH_BAR_HEIGHT - STATUS_BAR_HEIGHT;
        if list_h <= 0 { 0 } else { (list_h / ITEM_HEIGHT) as usize }
    }
}

impl Widget for FileBrowserWidget {
    fn render(&self, fb: &mut Framebuffer, rect: Rect) {
        // Record height so handle_click() can guard against clicks in the status bar area.
        // AtomicI32 gives us interior mutability through &self while remaining Sync.
        self.last_render_height.store(rect.height as i32, Ordering::Relaxed);

        // ── Full background ──
        fb.fill_rect(rect, colors::WHITE);

        // ── Path bar ──
        let path_rect = Rect::new(rect.x, rect.y, rect.width, PATH_BAR_HEIGHT as u32);
        fb.fill_rect(path_rect, colors::LIGHT_GRAY);
        fb.draw_bevel(path_rect, false);
        fb.draw_text(rect.x + 4, rect.y + 3, &self.current_path, colors::BLACK);

        // ── Status bar ──
        let status_y = rect.y + rect.height as i32 - STATUS_BAR_HEIGHT;
        let status_rect = Rect::new(rect.x, status_y, rect.width, STATUS_BAR_HEIGHT as u32);
        fb.fill_rect(status_rect, colors::LIGHT_GRAY);
        fb.draw_bevel(status_rect, false);
        fb.draw_text(rect.x + 4, status_y + 2, &self.status_msg, colors::BLACK);

        // ── File list ──
        let list_y = rect.y + PATH_BAR_HEIGHT;
        let list_h = rect.height as i32 - PATH_BAR_HEIGHT - STATUS_BAR_HEIGHT;
        if list_h <= 0 { return; }
        let list_rect = Rect::new(rect.x, list_y, rect.width, list_h as u32);
        fb.fill_rect(list_rect, colors::WHITE);

        let visible = self.visible_rows(rect.height as i32);
        let start = self.scroll_offset;
        let end = (start + visible).min(self.entries.len());

        for (row, idx) in (start..end).enumerate() {
            let entry = &self.entries[idx];
            let item_y = list_y + row as i32 * ITEM_HEIGHT;
            let item_rect = Rect::new(rect.x, item_y, rect.width, ITEM_HEIGHT as u32);

            let is_selected = self.selected_idx == Some(idx);
            let (bg, fg) = if is_selected {
                (colors::NAVY, colors::WHITE)
            } else if entry.is_dir {
                (colors::WHITE, colors::DARK_GRAY)
            } else {
                (colors::WHITE, colors::BLACK)
            };

            fb.fill_rect(item_rect, bg);

            // Selection marker
            if is_selected {
                fb.draw_text(rect.x + 2, item_y + 1, ">", fg);
            }

            // Label: "[..]" for parent, "[DIR] name" for dirs, "      name" for files
            let label = if entry.name == ".." {
                String::from("[..]")
            } else if entry.is_dir {
                format\!("[DIR] {}", entry.name)
            } else {
                format\!("      {}", entry.name)
            };
            fb.draw_text(rect.x + 12, item_y + 1, &label, fg);

            // File size (right side) — always shown for files, including zero-byte files
            if \!entry.is_dir {
                let size_str = format\!("{} B", entry.size);
                let size_x = rect.x + rect.width as i32 - size_str.len() as i32 * 8 - 4;
                if size_x > rect.x + rect.width as i32 / 2 {
                    fb.draw_text(size_x, item_y + 1, &size_str, fg);
                }
            }
        }

        // Scroll position indicator (top-right of status bar)
        if self.entries.len() > visible && visible > 0 {
            let indicator = format\!("{}/{}", self.scroll_offset + 1, self.entries.len());
            let ind_x = rect.x + rect.width as i32 - indicator.len() as i32 * 8 - 4;
            fb.draw_text(ind_x, status_y + 2, &indicator, colors::DARK_GRAY);
        }
    }

    fn handle_key(&mut self, event: KeyEvent) {
        use pc_keyboard::DecodedKey;
        match event.key {
            DecodedKey::Unicode('\n') | DecodedKey::Unicode('\r') => {
                self.activate_selected();
            }
            DecodedKey::Unicode('\x08') => {
                // Backspace = navigate up
                if self.current_path \!= "/" {
                    self.enter_dir("..");
                }
            }
            DecodedKey::RawKey(pc_keyboard::KeyCode::ArrowUp) => {
                match self.selected_idx {
                    Some(idx) if idx > 0 => {
                        self.selected_idx = Some(idx - 1);
                        if idx - 1 < self.scroll_offset {
                            self.scroll_offset = idx - 1;
                        }
                    }
                    None if \!self.entries.is_empty() => {
                        self.selected_idx = Some(0);
                    }
                    _ => {}
                }
            }
            DecodedKey::RawKey(pc_keyboard::KeyCode::ArrowDown) => {
                let max_idx = self.entries.len().saturating_sub(1);
                match self.selected_idx {
                    Some(idx) if idx < max_idx => {
                        let new_idx = idx + 1;
                        self.selected_idx = Some(new_idx);
                        // Scroll down if new selection is below visible window
                        let visible = self.visible_rows(self.last_render_height.load(Ordering::Relaxed));
                        if visible > 0 && new_idx >= self.scroll_offset + visible {
                            self.scroll_offset = new_idx.saturating_sub(visible.saturating_sub(1));
                        }
                    }
                    None if \!self.entries.is_empty() => {
                        self.selected_idx = Some(0);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn handle_click(&mut self, _x: i32, y: i32) {
        // Guard: ignore clicks in path bar or status bar areas
        let total_h = self.last_render_height.load(Ordering::Relaxed);
        if y < PATH_BAR_HEIGHT || y >= total_h - STATUS_BAR_HEIGHT {
            return;
        }
        let list_y = y - PATH_BAR_HEIGHT;
        if list_y < 0 { return; }

        let row_idx = (list_y / ITEM_HEIGHT) as usize + self.scroll_offset;
        if row_idx >= self.entries.len() {
            return;
        }

        let now = crate::interrupts::get_ticks();
        let is_double = self.last_click_idx == Some(row_idx)
            && now.saturating_sub(self.last_click_time) < DOUBLE_CLICK_TICKS;

        self.selected_idx = Some(row_idx);
        self.last_click_time = now;
        self.last_click_idx = Some(row_idx);

        if is_double {
            self.activate_selected();
        }
    }

    fn take_pending_action(&mut self) -> Option<PendingAction> {
        self.pending.take()
    }
}

/// Launch the File Browser window
pub fn launch(wm: &mut WindowManager) {
    let rect = Rect::new(180, 100, 400, 280);
    let id = wm.create_window("File Manager", rect);
    wm.set_window_content(id, Box::new(FileBrowserWidget::new()));
    serial_println\!("File Browser window opened");
}
