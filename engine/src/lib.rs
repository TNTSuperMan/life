use std::sync::Mutex;
use once_cell::sync::Lazy;

mod screen;
mod step;

const BOARD_WIDTH: usize = 341;
const BOARD_SIZE: usize = BOARD_WIDTH * BOARD_WIDTH;

static BOARD: Lazy<Mutex<[u8; BOARD_SIZE]>> =
    Lazy::new(|| Mutex::new([0; BOARD_SIZE]));

#[no_mangle]
pub extern "C" fn alloc_board() -> *mut u8 {
    let mut board = vec![0; BOARD_SIZE].into_boxed_slice();
    let ptr = board.as_mut_ptr();
    std::mem::forget(board);
    ptr
}

#[no_mangle]
pub extern "C" fn initialize_board(ptr: *mut u8) {
    let raw_board = unsafe { std::slice::from_raw_parts(ptr, BOARD_SIZE) };

    let mut board = [0; BOARD_SIZE];
    board.copy_from_slice(raw_board);

    let mut global_board = BOARD.lock().unwrap();
    *global_board = board;
}

#[no_mangle]
pub extern "C" fn step() {
    let mut board = BOARD.lock().unwrap();
    *board = step::step(*board);
}

#[no_mangle]
pub extern "C" fn generate_screen() -> *const u8 {
    let board = BOARD.lock().unwrap();
    let screen = screen::generate_screen(*board);
    let buf = Box::new(screen);
    Box::into_raw(buf) as *const u8
}

#[no_mangle]
pub extern "C" fn free_screen(ptr: *const u8) {
    if !ptr.is_null() {
        unsafe {
            let _: Box<[u8; BOARD_SIZE * 4]> = Box::from_raw(ptr as *mut [u8; BOARD_SIZE * 4]);
        }
    }
}
