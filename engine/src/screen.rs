use crate::BOARD_SIZE;

pub fn generate_screen(board: [u8; BOARD_SIZE]) -> [u8; BOARD_SIZE * 4] {
    let mut screen = [0xFFu8; BOARD_SIZE * 4];

    for (i, &cell) in board.iter().enumerate() {
        if cell != 0 {
            screen[i * 4 + 0] = 0;
            screen[i * 4 + 1] = 0;
            screen[i * 4 + 2] = 0;
        }
    }

    screen
}
