const wasm = await WebAssembly.instantiateStreaming(fetch("/wasm"));

const { alloc_board, initialize_board, step, generate_screen, free_screen, memory } = wasm.instance.exports as {
    alloc_board(): number;
    initialize_board(ptr: number): void;
    step(): void;
    generate_screen(): number;
    free_screen(ptr: number): void;
    memory: WebAssembly.Memory
};

const canvas = document.querySelector("canvas")!;
const ctx = canvas.getContext("2d")!;

const BOARD_WIDTH = 300;
const BOARD_LEN = BOARD_WIDTH * BOARD_WIDTH;

const board_ptr = alloc_board();
const board: Uint8Array|null = new Uint8Array(memory.buffer, board_ptr, BOARD_LEN);
const init = new Uint8Array(BOARD_LEN).map(()=>Math.round(Math.random()))

init[0] = 1;
init[1] = 1;
init[256] = 1;
init[256] = 1;

board.set(init);
initialize_board(board_ptr);

document.getElementById("step")!.onclick = () => {
    step();

    const screen_ptr = generate_screen();
    const screen = new Uint8ClampedArray(memory.buffer, screen_ptr, BOARD_LEN*4);
    const image = new ImageData(screen, BOARD_WIDTH);
    ctx.putImageData(image, 0, 0);
    free_screen(screen_ptr);
}
requestAnimationFrame(function loop(){
    step();

    const screen_ptr = generate_screen();
    const screen = new Uint8ClampedArray(memory.buffer, screen_ptr, BOARD_LEN*4);
    const image = new ImageData(screen, BOARD_WIDTH);
    ctx.putImageData(image, 0, 0);
    free_screen(screen_ptr);
    requestAnimationFrame(loop);
})