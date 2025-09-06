use crate::{BOARD_SIZE, BOARD_WIDTH};

pub fn step(board: [u8; BOARD_SIZE]) -> [u8; BOARD_SIZE] {
    let mut after = [0u8; BOARD_SIZE];

    for (i, &cell) in board.iter().enumerate() {
        let count: u8 =
            (*board.get(i.wrapping_add(1)                          ).unwrap_or(&0) as u8) +
            (*board.get(i.wrapping_add(1).wrapping_add(BOARD_WIDTH)).unwrap_or(&0) as u8) +
            (*board.get(i                .wrapping_add(BOARD_WIDTH)).unwrap_or(&0) as u8) +
            (*board.get(i.wrapping_sub(1).wrapping_add(BOARD_WIDTH)).unwrap_or(&0) as u8) +
            (*board.get(i.wrapping_sub(1)                          ).unwrap_or(&0) as u8) +
            (*board.get(i.wrapping_sub(1).wrapping_sub(BOARD_WIDTH)).unwrap_or(&0) as u8) +
            (*board.get(i                .wrapping_sub(BOARD_WIDTH)).unwrap_or(&0) as u8) +
            (*board.get(i.wrapping_add(1).wrapping_sub(BOARD_WIDTH)).unwrap_or(&0) as u8);
        if count > 8 {
            unreachable!();
        }
        if cell == 0 {
            after[i] = if count == 3 { 1 } else { 0 };
        } else {
            match count {
                2 => { after[i] = 1; }
                3 => { after[i] = 1; }
                _ => {}
            }
        }
    }

    after
}
