use eframe::egui;
use std::{collections::HashSet, sync::LazyLock};
use rand::{Rng, RngExt}; // Added for generating noise

const GRID_W: i32 = 150;
const GRID_H: i32 = 100;
const CELL_SIZE: i32 = 10;
const GRID_PAD: i32 = 2;
const BOTTOM_BUFFER: f32 = 50.0;

// Exact size calculations for the grid canvas area
static GRID_WIDTH_PX: LazyLock<f32> =
    LazyLock::new(|| (GRID_W * (CELL_SIZE + GRID_PAD) + GRID_PAD) as f32);
static GRID_HEIGHT_PX: LazyLock<f32> =
    LazyLock::new(|| (GRID_H * (CELL_SIZE + GRID_PAD) + GRID_PAD) as f32);

// Total window size: grid area + spacing for controls at the bottom
static WINDOW_W: LazyLock<f32> = LazyLock::new(|| *GRID_WIDTH_PX);
static WINDOW_H: LazyLock<f32> = LazyLock::new(|| *GRID_HEIGHT_PX + BOTTOM_BUFFER);

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([*WINDOW_W, *WINDOW_H])
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(
        "Game of Life",
        options,
        Box::new(|_cc| Ok(Box::<MyApp>::default())),
    )
}

type GameGrid = [[bool; GRID_W as usize]; GRID_H as usize];

struct MyApp {
    game: GameGrid,
    alive_cells: HashSet<(i32, i32)>,
    paused: bool,
    speed: f32,
    last_tick_time: f64,
    prev_game: GameGrid,
}

impl MyApp {
    fn check_neighbor_cont(&self, pos_x: i32, pos_y: i32) -> i32 {
        let mut count = 0;
        for x in -1..=1 {
            let absolute_x = pos_x + x;
            if absolute_x < 0 || absolute_x >= GRID_W {
                continue;
            }
            for y in -1..=1 {
                let absolute_y = pos_y + y;
                if absolute_y < 0 || absolute_y >= GRID_H || (y == 0 && x == 0) {
                    continue;
                }
                if self.game[absolute_y as usize][absolute_x as usize] {
                    count += 1;
                }
            }
        }
        count
    }

    fn get_new_state(current_state: &bool, alive_neighbor_cnt: i32) -> bool {
        if *current_state {
            return !(alive_neighbor_cnt < 2 || alive_neighbor_cnt > 3);
        }
        alive_neighbor_cnt == 3
    }

    fn update_game(&mut self, tick_time: f64) {
        let tick_interval = 0.5 / self.speed as f64;
        if self.paused || tick_time - self.last_tick_time < tick_interval {
            return;
        }
        self.last_tick_time = tick_time;
        let mut new_game = self.game; // Copy the grid
        for y in 0..GRID_H {
            for x in 0..GRID_W {
                let neighbors = self.check_neighbor_cont(x, y);
                let current_state = self.game[y as usize][x as usize];
                new_game[y as usize][x as usize] = Self::get_new_state(&current_state, neighbors);
            }
        }
        self.prev_game = self.game;
        self.game = new_game; // Replace with new generation
    }
}

// feature 2: Modified the default constructor to initialize the grid with random noise
impl Default for MyApp {
    fn default() -> Self {
        let mut rng = rand::rng();
        let mut initial_grid = [[false; GRID_W as usize]; GRID_H as usize];

        // Fill grid with ~30% alive cells for a good starting layout
        for y in 0..GRID_H as usize {
            for x in 0..GRID_W as usize {
                initial_grid[y][x] = rng.random_bool(0.3); 
            }
        }

        Self {
            game: initial_grid,
            prev_game: [[false; GRID_W as usize]; GRID_H as usize],
            alive_cells: HashSet::new(),
            paused: false,
            speed: 1.0,
            last_tick_time: 0.0,
        }
    }
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if !self.paused {
            ui.ctx().request_repaint();
        }

        ui.vertical(|ui| {
            let current_time = ui.ctx().input(|i| i.time);
            self.update_game(current_time);

            let old_spacing = ui.spacing_mut().item_spacing;
            ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);

            let (response, painter) = ui.allocate_painter(
                egui::vec2(*GRID_WIDTH_PX, *GRID_HEIGHT_PX),
                egui::Sense::click(),
            );

            let canvas_rect = egui::Rect::from_min_size(
                response.rect.min,
                egui::vec2(*GRID_WIDTH_PX, *GRID_HEIGHT_PX),
            );

            let line_color = egui::Color32::BLACK;
            painter.rect_filled(canvas_rect, 0.0, line_color);

            // Handle clicks
            if response.clicked() {
                if let Some(mouse_pos) = response.interact_pointer_pos() {
                    let local_x = mouse_pos.x - canvas_rect.min.x;
                    let local_y = mouse_pos.y - canvas_rect.min.y;
                    let grid_x = (local_x as i32) / (CELL_SIZE + GRID_PAD);
                    let grid_y = (local_y as i32) / (CELL_SIZE + GRID_PAD);

                    if grid_x >= 0 && grid_x < GRID_W && grid_y >= 0 && grid_y < GRID_H {
                        self.game[grid_y as usize][grid_x as usize] =
                            !self.game[grid_y as usize][grid_x as usize];
                    }
                }
            }

            // Draw cells
            for y in 0..GRID_H {
                let y_pos =
                    canvas_rect.min.y + (y * (CELL_SIZE + GRID_PAD)) as f32 + GRID_PAD as f32;
                for x in 0..GRID_W {
                    let x_pos =
                        canvas_rect.min.x + (x * (CELL_SIZE + GRID_PAD)) as f32 + GRID_PAD as f32;

                    let cell_color = if self.game[y as usize][x as usize] {
                        egui::Color32::BLACK // Alive
                    } else {
                        egui::Color32::WHITE // Dead
                    };

                    painter.rect_filled(
                        egui::Rect::from_min_size(
                            egui::pos2(x_pos, y_pos),
                            egui::vec2(CELL_SIZE as f32, CELL_SIZE as f32),
                        ),
                        0.0,
                        cell_color,
                    );
                }
            }

            ui.spacing_mut().item_spacing = old_spacing;
            ui.separator();

            ui.horizontal(|ui| {
                ui.checkbox(&mut self.paused, "Paused");
                
                // Feature 1: Clear Button
                if ui.button("Clear").clicked() {
                    self.game = [[false; GRID_W as usize]; GRID_H as usize];
                }

                ui.label("Speed:");
                ui.add(egui::Slider::new(&mut self.speed, 0.1..=5.0));
            });
        });
    }
}