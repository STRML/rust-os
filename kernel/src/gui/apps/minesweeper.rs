//! Minesweeper game

use alloc::boxed::Box;
use alloc::vec::Vec;
use alloc::string::String;
use crate::drivers::framebuffer::{Framebuffer, Rect, colors};
use crate::gui::window_manager::WindowManager;
use crate::gui::widgets::Widget;
use crate::serial_println;

const GRID_SIZE: usize = 9;
const CELL_SIZE: u32 = 20;
const NUM_MINES: usize = 10;

#[derive(Clone, Copy, PartialEq)]
enum CellState {
    Hidden,
    Revealed,
    Flagged,
}

struct Cell {
    has_mine: bool,
    state: CellState,
    adjacent_mines: u8,
}

pub struct MinesweeperGame {
    grid: Vec<Vec<Cell>>,
    game_over: bool,
    won: bool,
}

impl MinesweeperGame {
    pub fn new() -> Self {
        let mut grid = Vec::new();

        // Initialize empty grid
        for _ in 0..GRID_SIZE {
            let mut row = Vec::new();
            for _ in 0..GRID_SIZE {
                row.push(Cell {
                    has_mine: false,
                    state: CellState::Hidden,
                    adjacent_mines: 0,
                });
            }
            grid.push(row);
        }

        // Place mines (simple pattern for demo)
        let mine_positions = [
            (0, 0), (2, 3), (4, 4), (6, 1), (8, 8),
            (1, 5), (3, 7), (5, 2), (7, 6), (8, 0),
        ];
        for (x, y) in mine_positions {
            if x < GRID_SIZE && y < GRID_SIZE {
                grid[y][x].has_mine = true;
            }
        }

        // Calculate adjacent mine counts
        for y in 0..GRID_SIZE {
            for x in 0..GRID_SIZE {
                if !grid[y][x].has_mine {
                    let mut count = 0u8;
                    for dy in -1i32..=1 {
                        for dx in -1i32..=1 {
                            let nx = x as i32 + dx;
                            let ny = y as i32 + dy;
                            if nx >= 0 && nx < GRID_SIZE as i32 && ny >= 0 && ny < GRID_SIZE as i32 {
                                if grid[ny as usize][nx as usize].has_mine {
                                    count += 1;
                                }
                            }
                        }
                    }
                    grid[y][x].adjacent_mines = count;
                }
            }
        }

        Self {
            grid,
            game_over: false,
            won: false,
        }
    }
}

impl MinesweeperGame {
    fn reveal(&mut self, x: usize, y: usize) {
        if x >= GRID_SIZE || y >= GRID_SIZE || self.game_over {
            return;
        }

        let cell = &mut self.grid[y][x];
        if cell.state != CellState::Hidden {
            return;
        }

        cell.state = CellState::Revealed;

        if cell.has_mine {
            self.game_over = true;
            self.won = false;
            // Reveal all mines
            for row in &mut self.grid {
                for c in row {
                    if c.has_mine {
                        c.state = CellState::Revealed;
                    }
                }
            }
        } else if cell.adjacent_mines == 0 {
            // Flood fill reveal empty cells
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx >= 0 && nx < GRID_SIZE as i32 && ny >= 0 && ny < GRID_SIZE as i32 {
                        self.reveal(nx as usize, ny as usize);
                    }
                }
            }
        }

        // Check win condition
        let mut all_safe_revealed = true;
        for row in &self.grid {
            for c in row {
                if !c.has_mine && c.state != CellState::Revealed {
                    all_safe_revealed = false;
                }
            }
        }
        if all_safe_revealed && !self.game_over {
            self.game_over = true;
            self.won = true;
        }
    }
}

impl Widget for MinesweeperGame {
    fn render(&self, fb: &mut Framebuffer, rect: Rect) {
        for y in 0..GRID_SIZE {
            for x in 0..GRID_SIZE {
                let cell = &self.grid[y][x];
                let cell_rect = Rect::new(
                    rect.x + (x as u32 * CELL_SIZE) as i32,
                    rect.y + (y as u32 * CELL_SIZE) as i32,
                    CELL_SIZE,
                    CELL_SIZE,
                );

                match cell.state {
                    CellState::Hidden => {
                        fb.fill_rect(cell_rect, colors::BUTTON_FACE);
                        fb.draw_bevel(cell_rect, true);
                    }
                    CellState::Flagged => {
                        fb.fill_rect(cell_rect, colors::BUTTON_FACE);
                        fb.draw_bevel(cell_rect, true);
                        fb.draw_text(cell_rect.x + 5, cell_rect.y + 2, "F", colors::RED);
                    }
                    CellState::Revealed => {
                        fb.fill_rect(cell_rect, colors::LIGHT_GRAY);
                        fb.draw_rect(cell_rect, colors::DARK_GRAY);

                        if cell.has_mine {
                            fb.draw_text(cell_rect.x + 5, cell_rect.y + 2, "*", colors::BLACK);
                        } else if cell.adjacent_mines > 0 {
                            let num = char::from_digit(cell.adjacent_mines as u32, 10)
                                .map(|c| {
                                    let mut s = String::new();
                                    s.push(c);
                                    s
                                })
                                .unwrap_or_default();
                            fb.draw_text(cell_rect.x + 5, cell_rect.y + 2, &num, colors::BLUE);
                        }
                    }
                }
            }
        }

        // Game over message
        if self.game_over {
            let msg = if self.won { "You Win!" } else { "Game Over" };
            fb.draw_text(rect.x + 50, rect.y + 200, msg, colors::RED);
        }
    }

    fn handle_click(&mut self, x: i32, y: i32) {
        if self.game_over {
            return;
        }

        // Convert click position to grid cell
        let cell_x = x / CELL_SIZE as i32;
        let cell_y = y / CELL_SIZE as i32;

        if cell_x >= 0 && cell_x < GRID_SIZE as i32 && cell_y >= 0 && cell_y < GRID_SIZE as i32 {
            self.reveal(cell_x as usize, cell_y as usize);
        }
    }
}

/// Launch Minesweeper
pub fn launch(wm: &mut WindowManager) {
    let rect = Rect::new(250, 80, 220, 250);
    let id = wm.create_window("Minesweeper", rect);

    let game = MinesweeperGame::new();
    wm.set_window_content(id, Box::new(game));

    serial_println!("Minesweeper window opened");
}
