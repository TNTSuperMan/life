use crate::BOARD_SIZE;

pub fn step(board: [bool; BOARD_SIZE]) -> [bool; BOARD_SIZE] {
    let mut after = [false; BOARD_SIZE];

    for (i, &cell) in board.iter().enumerate() {
        let count: u8 =
            (*board.get(i.wrapping_add(1)                  ).unwrap_or(&false) as u8) +
            (*board.get(i.wrapping_add(1).wrapping_add(256)).unwrap_or(&false) as u8) +
            (*board.get(i                .wrapping_add(256)).unwrap_or(&false) as u8) +
            (*board.get(i.wrapping_sub(1).wrapping_add(256)).unwrap_or(&false) as u8) +
            (*board.get(i.wrapping_sub(1)                  ).unwrap_or(&false) as u8) +
            (*board.get(i.wrapping_sub(1).wrapping_sub(256)).unwrap_or(&false) as u8) +
            (*board.get(i                .wrapping_sub(256)).unwrap_or(&false) as u8) +
            (*board.get(i.wrapping_add(1).wrapping_sub(256)).unwrap_or(&false) as u8);
        if count > 8 {
            unreachable!();
        }
        if !cell  {
            after[i] = count == 3;
        } else {
            match count {
                2 => { after[i] = true; }
                3 => { after[i] = true; }
                _ => {}
            }
        }
    }

    after
}
