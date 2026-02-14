// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use serde::Serialize;
use std::sync::{Mutex, OnceLock};


#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}



#[derive(Serialize)]
struct GameStepResult {
    rows: usize,
    cols: usize,
    alive: u64,
    generation: u64,
    grid: Vec<u8>,
}

struct GameState {
    rows: usize,
    cols: usize,
    grid: Vec<u8>,
    next: Vec<u8>,
    generation: u64,
}

impl GameState {
    fn new(rows: usize, cols: usize) -> Self {
        let len = rows * cols;
        Self {
            rows,
            cols,
            grid: vec![0; len],
            next: vec![0; len],
            generation: 0,
        }
    }

    fn resize(&mut self, rows: usize, cols: usize) {
        if self.rows == rows && self.cols == cols {
            return;
        }
        self.rows = rows;
        self.cols = cols;
        let len = rows * cols;
        self.grid = vec![0; len];
        self.next = vec![0; len];
        self.generation = 0;
    }
}

static GAME: OnceLock<Mutex<GameState>> = OnceLock::new();

fn with_game_state<F, R>(f: F) -> R
where
    F: FnOnce(&mut GameState) -> R,
{
    let mutex = GAME.get_or_init(|| Mutex::new(GameState::new(128, 128)));
    let mut guard = mutex.lock().expect("game state lock poisoned");
    f(&mut guard)
}

fn snapshot(state: &GameState) -> GameStepResult {
    let alive = state.grid.iter().map(|&v| v as u64).sum();
    GameStepResult {
        rows: state.rows,
        cols: state.cols,
        alive,
        generation: state.generation,
        grid: state.grid.clone(),
    }
}

#[tauri::command]
fn init_game(rows: usize, cols: usize) -> GameStepResult {
    let rows = rows.clamp(32, 2048);
    let cols = cols.clamp(32, 2048);
    with_game_state(|state| {
        state.resize(rows, cols);
        snapshot(state)
    })
}

#[tauri::command]
fn clear_game() -> GameStepResult {
    with_game_state(|state| {
        for cell in state.grid.iter_mut() {
            *cell = 0;
        }
        state.generation = 0;
        snapshot(state)
    })
}

#[tauri::command]
fn set_cells(cells: Vec<(usize, usize)>, value: u8) -> Result<GameStepResult, String> {
    let value = if value == 0 { 0 } else { 1 };
    Ok(with_game_state(|state| {
        for (r, c) in cells {
            if r < state.rows && c < state.cols {
                let idx = r * state.cols + c;
                state.grid[idx] = value;
            }
        }
        snapshot(state)
    }))
}

#[tauri::command]
fn step_game(steps: u32, wrap: bool) -> Result<GameStepResult, String> {
    let steps = steps.clamp(1, 1000);
    Ok(with_game_state(|state| {
        let rows = state.rows as isize;
        let cols = state.cols as isize;

        for _ in 0..steps {
            for y in 0..rows {
                for x in 0..cols {
                    let mut count = 0u8;
                    for dy in -1..=1 {
                        for dx in -1..=1 {
                            if dy == 0 && dx == 0 {
                                continue;
                            }
                            let mut ny = y + dy;
                            let mut nx = x + dx;

                            if wrap {
                                ny = (ny + rows) % rows;
                                nx = (nx + cols) % cols;
                            }

                            if ny < 0 || ny >= rows || nx < 0 || nx >= cols {
                                continue;
                            }

                            let nidx = (ny as usize) * state.cols + (nx as usize);
                            count += state.grid[nidx];
                        }
                    }

                    let idx = (y as usize) * state.cols + (x as usize);
                    let alive = state.grid[idx] == 1;
                    state.next[idx] = if alive {
                        if count == 2 || count == 3 { 1 } else { 0 }
                    } else {
                        if count == 3 { 1 } else { 0 }
                    };
                }
            }

            std::mem::swap(&mut state.grid, &mut state.next);
            state.generation += 1;
        }

        snapshot(state)
    }))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            init_game,
            clear_game,
            set_cells,
            step_game
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
