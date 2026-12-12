//! Write AuroraOS apps in Rust, on top of the SDK's C runtime.
//!
//! ```ignore
//! #![no_std]
//! #![no_main]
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
#![no_std]

extern crate alloc;
pub use alloc::{boxed::Box, format, string::String, vec, vec::Vec};

use core::ffi::{c_char, c_int, c_void};

mod sys {
    use super::*;
    unsafe extern "C" {
        pub fn app_loop() -> bool;
        pub fn app_quit();
        pub fn app_fps() -> c_int;
        pub fn hid_keys_down() -> u32;
        pub fn hid_keys_held() -> u32;
        pub fn hid_wait(keys: u32) -> u32;
        pub fn gfx_clear(s: c_int, color: u32);
        pub fn gfx_rect(s: c_int, x: c_int, y: c_int, w: c_int, h: c_int, color: u32);
        pub fn gfx_print(s: c_int, x: c_int, y: c_int, font: c_int, color: u32, fmt: *const c_char, ...) -> c_int;
        pub fn gfx_text_width(font: c_int, text: *const c_char) -> c_int;
        pub fn sys_millis() -> u32;
        pub fn printf(fmt: *const c_char, ...) -> c_int;
        pub fn exit(code: c_int) -> !;
        pub fn malloc(n: usize) -> *mut c_void;
        pub fn memalign(align: usize, n: usize) -> *mut c_void;
        pub fn free(p: *mut c_void);
    }
}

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

/// Shows the last frame, waits for the next one and reads input. False once the app should quit.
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

/// Milliseconds since the app started, not counting time with the lid closed.
pub fn millis() -> u32 {
    unsafe { sys::sys_millis() }
}

/// A set of buttons.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Keys(pub u32);

impl Keys {
    pub const A: Keys = Keys(1 << 0);
    pub const B: Keys = Keys(1 << 1);
    pub const SELECT: Keys = Keys(1 << 2);
    pub const START: Keys = Keys(1 << 3);
    pub const RIGHT: Keys = Keys(1 << 4);
    pub const LEFT: Keys = Keys(1 << 5);
    pub const UP: Keys = Keys(1 << 6);
    pub const DOWN: Keys = Keys(1 << 7);
    pub const R: Keys = Keys(1 << 8);
    pub const L: Keys = Keys(1 << 9);
    pub const X: Keys = Keys(1 << 10);
    pub const Y: Keys = Keys(1 << 11);
    const NAMES: [(Keys, &str); 12] = [
        (Keys::A, "A"), (Keys::B, "B"), (Keys::X, "X"), (Keys::Y, "Y"), (Keys::L, "L"), (Keys::R, "R"),
        (Keys::UP, "Up"), (Keys::DOWN, "Down"), (Keys::LEFT, "Left"), (Keys::RIGHT, "Right"),
        (Keys::START, "Start"), (Keys::SELECT, "Select"),
    ];

    pub fn contains(self, k: Keys) -> bool {
        self.0 & k.0 == k.0
    }
    pub fn any(self) -> bool {
        self.0 != 0
    }
    /// The names of the buttons in the set, such as "A" and "Up".
    pub fn names(self) -> impl Iterator<Item = &'static str> {
        Self::NAMES.into_iter().filter(move |(k, _)| self.contains(*k)).map(|(_, n)| n)
    }
}

impl core::ops::BitOr for Keys {
    type Output = Keys;
    fn bitor(self, o: Keys) -> Keys {
        Keys(self.0 | o.0)
    }
}

/// Buttons pressed since the last frame.
pub fn keys_down() -> Keys {
    Keys(unsafe { sys::hid_keys_down() })
}

/// Buttons held now.
pub fn keys_held() -> Keys {
    Keys(unsafe { sys::hid_keys_held() })
}

/// Shows the screens and waits for one of `keys`; returns the one pressed.
pub fn wait_for(keys: Keys) -> Keys {
    Keys(unsafe { sys::hid_wait(keys.0) })
}

/// A 0xRRGGBB colour.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Color(pub u32);

impl Color {
    pub const BLACK: Color = Color(0x000000);
    pub const WHITE: Color = Color(0xFFFFFF);
    pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
        Color((r as u32) << 16 | (g as u32) << 8 | b as u32)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Font {
    /// The built-in 8x8 font.
    Mono = 0,
    Small,
    Regular,
    Bold,
    Title,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    /// 400 x 240.
    Top = 0,
    /// 320 x 240, the touchscreen.
    Bottom = 1,
}

/// `text` with a NUL on the end, for C.
fn c_text(text: &str) -> Vec<u8> {
    let mut v = Vec::with_capacity(text.len() + 1);
    v.extend(text.bytes().filter(|&b| b != 0));
    v.push(0);
    v
}

impl Screen {
    pub const fn width(self) -> i32 {
        match self {
            Screen::Top => 400,
            Screen::Bottom => 320,
        }
    }
    pub const fn height(self) -> i32 {
        240
    }
    pub fn clear(self, color: Color) {
        unsafe { sys::gfx_clear(self as c_int, color.0) }
    }
    pub fn rect(self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        unsafe { sys::gfx_rect(self as c_int, x, y, w, h, color.0) }
    }
    /// Draws `text` with its top left at (x, y); returns its height.
    pub fn print(self, x: i32, y: i32, font: Font, color: Color, text: &str) -> i32 {
        let t = c_text(text);
        unsafe { sys::gfx_print(self as c_int, x, y, font as c_int, color.0, c"%s".as_ptr(), t.as_ptr()) }
    }
}

/// The width of the widest line of `text`.
pub fn text_width(font: Font, text: &str) -> i32 {
    let t = c_text(text);
    unsafe { sys::gfx_text_width(font as c_int, t.as_ptr() as *const c_char) }
}

/// Writes to the on-screen console, like C's printf("%s").
pub fn console(text: &str) {
    let t = c_text(text);
    unsafe { sys::printf(c"%s".as_ptr(), t.as_ptr()) };
}

// ---- What a no_std program needs from the platform ----

struct Malloc;

unsafe impl core::alloc::GlobalAlloc for Malloc {
    unsafe fn alloc(&self, l: core::alloc::Layout) -> *mut u8 {
        unsafe {
            if l.align() <= 8 { sys::malloc(l.size()) as *mut u8 } else { sys::memalign(l.align(), l.size()) as *mut u8 }
        }
    }
    unsafe fn dealloc(&self, p: *mut u8, _: core::alloc::Layout) {
        unsafe { sys::free(p as *mut c_void) }
    }
}

#[global_allocator]
static ALLOC: Malloc = Malloc;

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    console(&format!("\nThe app stopped: {}\n", info.message()));
    if let Some(l) = info.location() {
        console(&format!("at {}:{}\n", l.file(), l.line()));
    }
    console("\nPress A to go back.\n");
    wait_for(Keys::A);
    unsafe { sys::exit(1) }
}

// Rust's prebuilt ARMv5TE library carries unwind tables that name these
// routines. Panics abort here, so nothing ever unwinds; defining them keeps
// GCC's unwinder (and its section symbols) out of the app.
#[unsafe(no_mangle)]
extern "C" fn __aeabi_unwind_cpp_pr0() -> ! {
    unsafe { sys::exit(1) }
}
#[unsafe(no_mangle)]
extern "C" fn __aeabi_unwind_cpp_pr1() -> ! {
    unsafe { sys::exit(1) }
}
#[unsafe(no_mangle)]
extern "C" fn _Unwind_Resume() -> ! {
    unsafe { sys::exit(1) }
}
