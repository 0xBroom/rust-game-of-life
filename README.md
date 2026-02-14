# Rust-Backed Game of Life (Tauri + Vue + Vite)

This project is a desktop Game of Life built with Tauri and Vue. The simulation runs in Rust, while the UI renders the grid and handles input.

## Features

- Rust-owned Game of Life simulation
- Interactive canvas (click or drag to add cells)
- Play/Pause, Step, Randomize, Clear
- Adjustable speed, cell size, rows, columns, density
- Optional edge wrapping and grid overlay

## Tech Stack

- Tauri (Rust backend)
- Vue 3 (UI)
- Vite (frontend tooling)
- TypeScript

## Getting Started

### Install dependencies
```/dev/null/command.sh#L1-1
npm install
```

### Run the app (dev)
```/dev/null/command.sh#L1-1
npm run tauri dev
```

### Build the .exe
```bash
npm run tauri build
```
After the build finishes, Tauri puts the executable in `src-tauri/target/release/`:

## Notes

- The simulation runs in Rust and returns the full grid to the UI each step.
- For larger grids, expect heavier CPU and IPC usage.

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/)
- [Vue - Official](https://marketplace.visualstudio.com/items?itemName=Vue.volar)
- [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode)
- [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
