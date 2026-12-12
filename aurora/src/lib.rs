//! Write AuroraOS apps in Rust, on top of the SDK's C runtime.
//!
//! ```ignore
//! #![no_std]
//! use aurora::*;
//!
//! aurora::main!(main);
//! fn main() {
//!     while app_loop() {
//!         if keys_down().contains(Keys::START) { break }
//!         Screen::Top.clear(Color::BLACK);
//!         Screen::Top.print(10, 10, Font::Title, Color::WHITE, "Hello from Rust!");
//!     }
//! }
//! ```
//!
//! `use aurora::*` brings in the frame loop, drawing, input, `print!`, and
//! `Vec`, `String`, `Box`, `format!` and `vec!`. Files, sound, music, the
//! network, the camera and the system are modules: `aurora::fs`, `sound`,
//! `music`, `net`, `camera` and `system`. `aurora::sys` is the raw C API.
#![no_std]

extern crate alloc;
pub use alloc::{borrow::ToOwned, boxed::Box, format, string::String, string::ToString, vec, vec::Vec};

pub mod camera;
pub mod console;
pub mod fs;
pub mod g2d;
pub mod g3d;
mod gfx;
mod input;
pub mod log;
pub mod math;
pub mod music;
pub mod net;
mod platform;
pub mod sound;
pub mod sys;
pub mod system;
pub mod ui;

pub use gfx::*;
pub use input::*;

use core::ffi::{CStr, c_char};

/// Runs `$f` as the app. Returning from it goes back to the Home Menu.
#[macro_export]
macro_rules! main {
    ($f:path) => {
        #[unsafe(export_name = "main")]
        extern "C" fn __aurora_main(_argc: i32, _argv: *const *const u8) -> i32 {
            $f();
            0
        }
    };
}

/// Writes to the on-screen console.
#[macro_export]
macro_rules! print {
    ($($t:tt)*) => { $crate::console::write_fmt(format_args!($($t)*)) };
}

/// Writes a line to the on-screen console.
#[macro_export]
macro_rules! println {
    () => { $crate::print!("\n") };
    ($($t:tt)*) => { $crate::console::write_fmt(format_args!("{}\n", format_args!($($t)*))) };
}

/// Shows the last frame, waits for the next one and reads input. False once
/// the app should quit (HOME was pressed, or `app_quit()`).
pub fn app_loop() -> bool {
    unsafe { sys::app_loop() }
}

/// Makes the next `app_loop()` return false.
pub fn app_quit() {
    unsafe { sys::app_quit() }
}

/// Frames shown in the last second.
pub fn fps() -> i32 {
    unsafe { sys::app_fps() }
}

/// Seconds since the last frame, for movement that doesn't depend on the frame rate.
pub fn delta() -> f32 {
    unsafe { sys::app_delta() }
}

/// How many fixed `step`-second updates to run this frame (at most `max`).
pub fn steps(step: f32, max: i32) -> i32 {
    unsafe { sys::app_steps(step, max) }
}

/// Milliseconds since the app started, not counting time with the lid closed.
pub fn millis() -> u32 {
    unsafe { sys::sys_millis() }
}

/// Text with a NUL on the end, for C. A NUL inside `text` ends it there.
pub(crate) fn c_text(text: &str) -> Vec<u8> {
    let mut v = Vec::with_capacity(text.len() + 1);
    v.extend(text.bytes().take_while(|&b| b != 0));
    v.push(0);
    v
}

/// A C string as an owned `String` ("" for NULL).
pub(crate) fn from_c(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    String::from_utf8_lossy(unsafe { CStr::from_ptr(p) }.to_bytes()).into_owned()
}

/// Why something failed, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(pub String);

impl Error {
    pub(crate) fn from_c(p: *const c_char, otherwise: &str) -> Error {
        let m = from_c(p);
        Error(if m.is_empty() { otherwise.into() } else { m })
    }
}

/// Runs a C call that gives None on failure. The error says `what` failed,
/// and why when the C library set `errno`.
pub(crate) fn c_call<T>(what: impl FnOnce() -> String, f: impl FnOnce() -> Option<T>) -> Result<T> {
    unsafe { *sys::__errno() = 0 };
    f().ok_or_else(|| {
        let e = unsafe { *sys::__errno() };
        let why = if e != 0 { from_c(unsafe { sys::strerror(e) }) } else { String::new() };
        Error(if why.is_empty() { what() } else { format!("{}: {why}", what()) })
    })
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

impl core::error::Error for Error {}

pub type Result<T> = core::result::Result<T, Error>;
