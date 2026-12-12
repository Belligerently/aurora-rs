//! A log file in the app's folder, `log.txt`, for finding out what happened
//! before a crash.
//!
//! ```ignore
//! aurora::log!("loading {name}");
//! ```
//!
//! Each line starts with the seconds since the app started and the memory in
//! use, and is written straight to the card, so the last lines are there even
//! if the app stops or the console is switched off. Writing takes almost no
//! memory, so it still works when the app has run out. A panic is logged too,
//! once the log exists. Lines are added to what earlier runs wrote: `clear()` at
//! the start for a fresh log.

use crate::{String, format, from_c, sys, system};
use core::ffi::c_char;
use core::fmt::{self, Write};

/// Where the log is, such as "sdmc:/Aurora/Apps/C/MyGame/log.txt".
pub fn path() -> String {
    format!("{}/log.txt", from_c(unsafe { sys::app_dir() }))
}

/// Empties the log.
pub fn clear() {
    with_path(|p| unsafe {
        let f = sys::fopen(p, c"wb".as_ptr());
        if !f.is_null() {
            sys::fclose(f);
        }
    });
}

/// Whether the log file is there.
pub fn exists() -> bool {
    with_path(|p| unsafe {
        let f = sys::fopen(p, c"rb".as_ptr());
        !f.is_null() && sys::fclose(f) == 0
    })
    .unwrap_or(false)
}

/// Adds a line. `aurora::log!` is the same with `format!`'s arguments.
pub fn write(line: &str) {
    write_fmt(format_args!("{line}"));
}

#[doc(hidden)]
pub fn write_fmt(args: fmt::Arguments) {
    with_path(|p| unsafe {
        let f = sys::fopen(p, c"ab".as_ptr());
        if f.is_null() {
            return;
        }
        // No buffer: newlib would take one from the heap.
        sys::setvbuf(f, core::ptr::null_mut(), sys::_IONBF, 0);
        let ms = crate::millis();
        let mut out = Out { f, buf: [0; 128], len: 0 };
        let _ = write!(out, "{:>5}.{:03}s {:>8}  ", ms / 1000, ms % 1000, system::Bytes(system::heap().used));
        let _ = out.write_fmt(args);
        let _ = out.write_str("\n");
        out.flush();
        sys::fclose(f);
    });
}

/// Runs `f` with the log's path as a C string built on the stack.
fn with_path<T>(f: impl FnOnce(*const c_char) -> T) -> Option<T> {
    let mut buf = [0u8; 256];
    let dir = unsafe { core::ffi::CStr::from_ptr(sys::app_dir()) }.to_bytes();
    let name = b"/log.txt\0";
    if dir.len() + name.len() > buf.len() {
        return None;
    }
    buf[..dir.len()].copy_from_slice(dir);
    buf[dir.len()..dir.len() + name.len()].copy_from_slice(name);
    Some(f(buf.as_ptr().cast()))
}

/// Collects text in a small buffer and writes it out when full.
struct Out {
    f: *mut sys::FILE,
    buf: [u8; 128],
    len: usize,
}

impl Out {
    fn flush(&mut self) {
        if self.len > 0 {
            unsafe { sys::fwrite(self.buf.as_ptr().cast(), 1, self.len, self.f) };
            self.len = 0;
        }
    }
}

impl Write for Out {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for &b in s.as_bytes() {
            if self.len == self.buf.len() {
                self.flush();
            }
            self.buf[self.len] = b;
            self.len += 1;
        }
        Ok(())
    }
}

/// Adds a line to the app's `log.txt`, with `format!`'s arguments.
#[macro_export]
macro_rules! log {
    ($($t:tt)*) => { $crate::log::write_fmt(format_args!($($t)*)) };
}
