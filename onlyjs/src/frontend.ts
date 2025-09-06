const canvas = document.querySelector("canvas")!;
const ctx = canvas.getContext("2d")!;

let board = new Uint8Array(65536).map(() => Math.round(Math.random()));

function step() {
    const after = new Uint8Array(65536);
    board.forEach((cell, i) => {
        const round =
            (board[i + 1      ]??0) +
            (board[i + 1 + 256]??0) +
            (board[i     + 256]??0) +
            (board[i - 1 + 256]??0) +
            (board[i - 1      ]??0) +
            (board[i - 1 - 256]??0) +
            (board[i     - 256]??0) +
            (board[i + 1 - 256]??0);
        if(!cell) {
            after[i] = round === 3 ? 1 : 0;
        } else if(round === 2 || round === 3) {
            after[i] = 1;
        }
    });

    board = after;
}

function draw() {
    const image = new Uint8ClampedArray(65536*4).fill(255);
    board.forEach((e, i) => {
        if(e) {
            image[i * 4] = 0;
            image[i * 4 + 1] = 0;
            image[i * 4 + 2] = 0;
        }
    });
    ctx.putImageData(new ImageData(image, 256), 0, 0);
}

document.getElementById("step")!.onclick = () => {
    step();
    draw();
}

requestAnimationFrame(function loop(){
    step();
    draw();
    requestAnimationFrame(loop);
})