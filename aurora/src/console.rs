//! The text console, which `print!` and `println!` write to. It starts on the
//! top screen at the first output, draws into the screen like the drawing
//! functions (so `clear()` on that screen erases it), wraps and scrolls, and
//! shows at the next `app_loop()`. "\x0c" clears it.

use crate::{Color, Screen, c_text, sys};
use core::fmt::Write;

/// Puts the console on a screen, cleared, with the cursor top left.
pub fn init(s: Screen) {
    unsafe { sys::con_init(s as i32) }
}

pub fn clear() {
    unsafe { sys::con_clear() }
}

/// Colours for text written from now on; `bg` also fills the screen on `clear()`.
pub fn color(fg: Color, bg: Color) {
    unsafe { sys::con_color(fg.0, bg.0) }
}

/// Moves the cursor to a column and row, from 0.
pub fn move_to(col: i32, row: i32) {
    unsafe { sys::con_move(col, row) }
}

/// 50 on the top screen, 40 on the bottom.
pub fn cols() -> i32 {
    unsafe { sys::con_cols() }
}

/// 30.
pub fn rows() -> i32 {
    unsafe { sys::con_rows() }
}

pub fn write(text: &str) {
    let t = c_text(text);
    unsafe {
        sys::printf(c"%s".as_ptr(), t.as_ptr());
        sys::fflush(core::ptr::null_mut());
    }
}

struct Console;

impl Write for Console {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        write(s);
        Ok(())
    }
}

#[doc(hidden)]
pub fn write_fmt(args: core::fmt::Arguments) {
    let _ = Console.write_fmt(args);
}
