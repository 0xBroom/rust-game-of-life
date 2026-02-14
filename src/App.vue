<script setup lang="ts">
import {
    computed,
    onBeforeUnmount,
    onMounted,
    reactive,
    ref,
    watch,
} from "vue";
import { invoke } from "@tauri-apps/api/core";

type GameStepResult = {
    rows: number;
    cols: number;
    alive: number;
    generation: number;
    grid: number[];
};

const canvasRef = ref<HTMLCanvasElement | null>(null);
const state = reactive({
    rows: 60,
    cols: 90,
    cellSize: 10,
    running: false,
    wrap: true,
    speedMs: 80,
    density: 0.25,
});

const generation = ref(0);
const aliveCount = ref(0);
const drawGrid = ref(true);

const gridData = ref<Uint8Array>(new Uint8Array());
let timer: number | null = null;
let inFlight = false;

const canvasWidth = computed(() => state.cols * state.cellSize);
const canvasHeight = computed(() => state.rows * state.cellSize);

function updateFromResult(result: GameStepResult) {
    state.rows = result.rows;
    state.cols = result.cols;
    generation.value = result.generation;
    aliveCount.value = result.alive;
    gridData.value = Uint8Array.from(result.grid);
    render();
}

async function initGame() {
    const result = await invoke<GameStepResult>("init_game", {
        rows: state.rows,
        cols: state.cols,
    });
    updateFromResult(result);
}

async function stepGame(steps = 1) {
    if (inFlight) return;
    inFlight = true;
    try {
        const result = await invoke<GameStepResult>("step_game", {
            steps,
            wrap: state.wrap,
        });
        updateFromResult(result);
    } finally {
        inFlight = false;
    }
}

async function setCells(cells: Array<[number, number]>, value: number) {
    if (cells.length === 0) return;
    const result = await invoke<GameStepResult>("set_cells", {
        cells,
        value,
    });
    updateFromResult(result);
}

function start() {
    if (timer !== null) return;
    state.running = true;
    timer = window.setInterval(() => {
        stepGame(1);
    }, state.speedMs);
}

function stop() {
    if (timer !== null) {
        window.clearInterval(timer);
        timer = null;
    }
    state.running = false;
}

function toggleRun() {
    if (state.running) stop();
    else start();
}

async function clearGrid() {
    stop();
    const result = await invoke<GameStepResult>("clear_game");
    updateFromResult(result);
}

async function randomize() {
    await initGame();
    const cells: Array<[number, number]> = [];
    const total = state.rows * state.cols;
    for (let idx = 0; idx < total; idx++) {
        if (Math.random() < state.density) {
            const r = Math.floor(idx / state.cols);
            const c = idx % state.cols;
            cells.push([r, c]);
        }
    }
    await setCells(cells, 1);
}

function render() {
    const canvas = canvasRef.value;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    ctx.fillStyle = "#0b0f1a";
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    const data = gridData.value;
    if (data.length === 0) return;

    ctx.fillStyle = "#61dafb";
    for (let r = 0; r < state.rows; r++) {
        for (let c = 0; c < state.cols; c++) {
            const idx = r * state.cols + c;
            if (data[idx] === 1) {
                ctx.fillRect(
                    c * state.cellSize,
                    r * state.cellSize,
                    state.cellSize,
                    state.cellSize,
                );
            }
        }
    }

    if (drawGrid.value) {
        ctx.strokeStyle = "rgba(255,255,255,0.08)";
        ctx.lineWidth = 1;
        for (let r = 0; r <= state.rows; r++) {
            const y = r * state.cellSize;
            ctx.beginPath();
            ctx.moveTo(0, y);
            ctx.lineTo(canvas.width, y);
            ctx.stroke();
        }
        for (let c = 0; c <= state.cols; c++) {
            const x = c * state.cellSize;
            ctx.beginPath();
            ctx.moveTo(x, 0);
            ctx.lineTo(x, canvas.height);
            ctx.stroke();
        }
    }
}

function cellFromEvent(e: PointerEvent | MouseEvent) {
    const canvas = canvasRef.value;
    if (!canvas) return null;
    const rect = canvas.getBoundingClientRect();
    const x = e.clientX - rect.left;
    const y = e.clientY - rect.top;
    const c = Math.floor(x / state.cellSize);
    const r = Math.floor(y / state.cellSize);
    if (r < 0 || r >= state.rows || c < 0 || c >= state.cols) return null;
    return { r, c };
}

async function handleCanvasClick(e: MouseEvent) {
    const cell = cellFromEvent(e);
    if (!cell) return;
    const idx = cell.r * state.cols + cell.c;
    const current = gridData.value[idx] ?? 0;
    const nextValue = current === 1 ? 0 : 1;
    await setCells([[cell.r, cell.c]], nextValue);
}

let painting = false;

async function handlePointerDown(e: PointerEvent) {
    painting = true;
    await handlePointerMove(e);
}

function handlePointerUp() {
    painting = false;
}

async function handlePointerMove(e: PointerEvent) {
    if (!painting) return;
    const cell = cellFromEvent(e);
    if (!cell) return;
    await setCells([[cell.r, cell.c]], 1);
}

watch(
    () => [state.rows, state.cols],
    () => {
        initGame();
    },
);

watch(
    () => state.cellSize,
    () => {
        render();
    },
);

watch(
    () => state.speedMs,
    () => {
        if (state.running) {
            stop();
            start();
        }
    },
);

watch(
    () => state.wrap,
    () => {
        if (state.running) {
            stop();
            start();
        }
    },
);

onMounted(() => {
    initGame();
});

onBeforeUnmount(() => {
    stop();
});
</script>

<template>
    <main class="app">
        <div class="layout">
            <aside class="sidebar">
                <header class="header">
                    <div>
                        <h1>Game of Life</h1>
                        <p class="subtitle">
                            Rust-backed simulation. Click or drag to add cells.
                        </p>
                    </div>
                    <div class="stats">
                        <div>
                            <span>Generation</span
                            ><strong>{{ generation }}</strong>
                        </div>
                        <div>
                            <span>Alive</span><strong>{{ aliveCount }}</strong>
                        </div>
                    </div>
                </header>

                <section class="controls">
                    <button class="primary" @click="toggleRun">
                        {{ state.running ? "Pause" : "Play" }}
                    </button>
                    <button @click="stepGame(1)" :disabled="state.running">
                        Step
                    </button>
                    <button @click="randomize">Randomize</button>
                    <button @click="clearGrid">Clear</button>

                    <label class="toggle">
                        <input type="checkbox" v-model="state.wrap" />
                        Wrap edges
                    </label>
                    <label class="toggle">
                        <input type="checkbox" v-model="drawGrid" />
                        Grid
                    </label>
                </section>

                <section class="sliders">
                    <label>
                        Speed (ms)
                        <input
                            type="range"
                            min="20"
                            max="300"
                            step="10"
                            v-model.number="state.speedMs"
                        />
                        <span>{{ state.speedMs }}</span>
                    </label>
                    <label>
                        Cell size
                        <input
                            type="range"
                            min="6"
                            max="20"
                            step="1"
                            v-model.number="state.cellSize"
                        />
                        <span>{{ state.cellSize }}</span>
                    </label>
                    <label>
                        Rows
                        <input
                            type="range"
                            min="32"
                            max="512"
                            step="8"
                            v-model.number="state.rows"
                        />
                        <span>{{ state.rows }}</span>
                    </label>
                    <label>
                        Columns
                        <input
                            type="range"
                            min="32"
                            max="512"
                            step="8"
                            v-model.number="state.cols"
                        />
                        <span>{{ state.cols }}</span>
                    </label>
                    <label>
                        Density
                        <input
                            type="range"
                            min="0.05"
                            max="0.6"
                            step="0.05"
                            v-model.number="state.density"
                        />
                        <span>{{ state.density.toFixed(2) }}</span>
                    </label>
                </section>
            </aside>

            <section class="main-panel">
                <div class="canvas-wrap">
                    <canvas
                        ref="canvasRef"
                        class="board"
                        :width="canvasWidth"
                        :height="canvasHeight"
                        @click="handleCanvasClick"
                        @pointerdown="handlePointerDown"
                        @pointerup="handlePointerUp"
                        @pointerleave="handlePointerUp"
                        @pointermove="handlePointerMove"
                    />
                </div>
            </section>
        </div>
    </main>
</template>

<style scoped>
.app {
    min-height: 100vh;
    padding: 20px;
    background: radial-gradient(circle at top, #182033, #0a0f1a 55%);
    color: #e7f2ff;
}

.layout {
    display: flex;
    gap: 18px;
    align-items: stretch;
}

.sidebar {
    width: 320px;
    min-width: 280px;
    display: flex;
    flex-direction: column;
    gap: 16px;
}

.main-panel {
    flex: 1;
    display: flex;
    justify-content: center;
    align-items: flex-start;
    padding: 8px 0;
}

.header {
    width: 100%;
    display: flex;
    justify-content: space-between;
    align-items: flex-end;
    gap: 16px;
    flex-wrap: wrap;
}

.header h1 {
    margin: 0 0 4px;
    font-size: 2rem;
}

.subtitle {
    margin: 0;
    opacity: 0.8;
}

.stats {
    display: flex;
    gap: 16px;
}

.stats div {
    background: rgba(255, 255, 255, 0.08);
    padding: 8px 12px;
    border-radius: 10px;
    display: grid;
    gap: 2px;
    min-width: 110px;
}

.stats span {
    font-size: 0.75rem;
    opacity: 0.7;
}

.controls {
    width: 100%;
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: center;
}

.controls button {
    border: none;
    background: #1d2b44;
    color: #e7f2ff;
    padding: 10px 16px;
    border-radius: 10px;
    cursor: pointer;
    transition:
        transform 0.1s ease,
        background 0.2s ease;
}

.controls button:hover:not(:disabled) {
    background: #24375a;
}

.controls button:active:not(:disabled) {
    transform: translateY(1px);
}

.controls button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
}

.controls .primary {
    background: #3b82f6;
    color: white;
}

.controls .primary:hover {
    background: #4f8df7;
}

.toggle {
    display: inline-flex;
    gap: 8px;
    align-items: center;
    background: rgba(255, 255, 255, 0.08);
    padding: 8px 12px;
    border-radius: 10px;
}

.sliders {
    width: 100%;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: 12px;
}

.sliders label {
    display: grid;
    gap: 6px;
    background: rgba(255, 255, 255, 0.08);
    padding: 10px 12px;
    border-radius: 10px;
    font-size: 0.9rem;
}

.sliders input[type="range"] {
    width: 100%;
}

.canvas-wrap {
    width: 100%;
    display: flex;
    justify-content: center;
}

.board {
    border-radius: 12px;
    box-shadow: 0 12px 30px rgba(0, 0, 0, 0.35);
    background: #0b0f1a;
    touch-action: none;
}
</style>
