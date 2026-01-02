//! Menu widget for Windows 3.1-style dropdown menus

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use crate::drivers::framebuffer::{Framebuffer, Rect, colors};
use super::Widget;

/// A menu item
#[derive(Clone)]
pub struct MenuItem {
    pub label: String,
    pub enabled: bool,
}

impl MenuItem {
    pub fn new(label: &str) -> Self {
        Self {
            label: String::from(label),
            enabled: true,
        }
    }

    pub fn disabled(label: &str) -> Self {
        Self {
            label: String::from(label),
            enabled: false,
        }
    }
}

/// A dropdown menu
pub struct Menu {
    items: Vec<MenuItem>,
    selected_index: Option<usize>,
    is_open: bool,
}

impl Menu {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            selected_index: None,
            is_open: false,
        }
    }

    pub fn add_item(&mut self, item: MenuItem) {
        self.items.push(item);
    }

    pub fn open(&mut self) {
        self.is_open = true;
    }

    pub fn close(&mut self) {
        self.is_open = false;
        self.selected_index = None;
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn select_item(&mut self, index: usize) {
        if index < self.items.len() && self.items[index].enabled {
            self.selected_index = Some(index);
        }
    }

    pub fn get_selected(&self) -> Option<&MenuItem> {
        self.selected_index.and_then(|i| self.items.get(i))
    }

    pub fn item_count(&self) -> usize {
        self.items.len()
    }
}

impl Default for Menu {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for Menu {
    fn render(&self, fb: &mut Framebuffer, rect: Rect) {
        if !self.is_open {
            return;
        }

        const ITEM_HEIGHT: u32 = 20;
        let menu_height = (self.items.len() as u32) * ITEM_HEIGHT;

        let menu_rect = Rect::new(
            rect.x,
            rect.y,
            rect.width,
            menu_height,
        );

        // Draw menu background
        fb.fill_rect(menu_rect, colors::BUTTON_FACE);
        fb.draw_bevel(menu_rect, true);

        // Draw items
        for (i, item) in self.items.iter().enumerate() {
            let item_rect = Rect::new(
                rect.x + 2,
                rect.y + (i as u32 * ITEM_HEIGHT) as i32 + 2,
                rect.width - 4,
                ITEM_HEIGHT - 2,
            );

            let is_selected = self.selected_index == Some(i);

            if is_selected && item.enabled {
                fb.fill_rect(item_rect, colors::NAVY);
                fb.draw_text(item_rect.x + 4, item_rect.y + 2, &item.label, colors::WHITE);
            } else {
                let text_color = if item.enabled {
                    colors::BLACK
                } else {
                    colors::DARK_GRAY
                };
                fb.draw_text(item_rect.x + 4, item_rect.y + 2, &item.label, text_color);
            }
        }
    }
}

/// A menu bar containing multiple menus
pub struct MenuBar {
    menus: Vec<(String, Menu)>,
    active_menu: Option<usize>,
}

impl MenuBar {
    pub fn new() -> Self {
        Self {
            menus: Vec::new(),
            active_menu: None,
        }
    }

    pub fn add_menu(&mut self, name: &str, menu: Menu) {
        self.menus.push((String::from(name), menu));
    }

    pub fn open_menu(&mut self, index: usize) {
        // Close any open menu first
        if let Some(i) = self.active_menu {
            if i < self.menus.len() {
                self.menus[i].1.close();
            }
        }

        if index < self.menus.len() {
            self.menus[index].1.open();
            self.active_menu = Some(index);
        }
    }

    pub fn close_all(&mut self) {
        for (_, menu) in &mut self.menus {
            menu.close();
        }
        self.active_menu = None;
    }
}

impl Default for MenuBar {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for MenuBar {
    fn render(&self, fb: &mut Framebuffer, rect: Rect) {
        const MENU_BAR_HEIGHT: u32 = 20;

        // Draw menu bar background
        let bar_rect = Rect::new(rect.x, rect.y, rect.width, MENU_BAR_HEIGHT);
        fb.fill_rect(bar_rect, colors::BUTTON_FACE);

        // Draw menu titles
        let mut x_offset = 4i32;
        for (i, (name, _)) in self.menus.iter().enumerate() {
            let is_active = self.active_menu == Some(i);
            let text_width = (name.len() as u32 * 8) + 8;

            if is_active {
                let title_rect = Rect::new(
                    rect.x + x_offset - 2,
                    rect.y,
                    text_width + 4,
                    MENU_BAR_HEIGHT,
                );
                fb.fill_rect(title_rect, colors::NAVY);
                fb.draw_text(rect.x + x_offset, rect.y + 2, name, colors::WHITE);
            } else {
                fb.draw_text(rect.x + x_offset, rect.y + 2, name, colors::BLACK);
            }

            x_offset += text_width as i32 + 8;
        }

        // Draw dropdown for active menu
        if let Some(active_idx) = self.active_menu {
            if active_idx < self.menus.len() {
                let (_, menu) = &self.menus[active_idx];

                // Calculate dropdown position
                let mut menu_x = 4i32;
                for i in 0..active_idx {
                    menu_x += (self.menus[i].0.len() as i32 * 8) + 16;
                }

                let dropdown_rect = Rect::new(
                    rect.x + menu_x,
                    rect.y + MENU_BAR_HEIGHT as i32,
                    120,
                    (menu.item_count() as u32 * 20) + 4,
                );

                menu.render(fb, dropdown_rect);
            }
        }
    }
}
