//! The console: time, the battery, the user's settings, power, and where the app is.

use crate::{Color, String, from_c, sys};

/// Microseconds since the app started, not counting time with the lid closed.
pub fn micros() -> u64 {
    unsafe { sys::sys_micros() }
}

/// Waits; HOME and the lid still work meanwhile.
pub fn sleep(ms: u32) {
    unsafe { sys::sys_sleep(ms) }
}

/// The date and time on the console's clock.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct DateTime {
    pub year: i32,
    /// 1..12
    pub month: u8,
    /// 1..31
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    /// 0 Sunday .. 6 Saturday
    pub weekday: u8,
}

pub fn now() -> Option<DateTime> {
    let mut t = sys::SysTime::default();
    unsafe { sys::sys_time(&mut t) }.then_some(DateTime {
        year: t.year,
        month: t.month as u8,
        day: t.day as u8,
        hour: t.hour as u8,
        minute: t.minute as u8,
        second: t.second as u8,
        weekday: t.weekday as u8,
    })
}

/// Charge 0..100.
pub fn battery() -> Option<u8> {
    match unsafe { sys::sys_battery() } {
        n if n >= 0 => Some(n as u8),
        _ => None,
    }
}

/// Charge in tenths of a percent, 0..1000.
pub fn battery_tenths() -> Option<u16> {
    match unsafe { sys::sys_battery_tenths() } {
        n if n >= 0 => Some(n as u16),
        _ => None,
    }
}

pub fn charging() -> bool {
    unsafe { sys::sys_charging() }
}

/// The battery's temperature in °C.
pub fn battery_temperature() -> Option<i32> {
    match unsafe { sys::sys_battery_temperature() } {
        -1000 => None,
        t => Some(t),
    }
}

pub fn battery_millivolts() -> Option<u32> {
    match unsafe { sys::sys_battery_millivolts() } {
        n if n > 0 => Some(n as u32),
        _ => None,
    }
}

pub fn is_new3ds() -> bool {
    unsafe { sys::sys_is_new3ds() }
}

/// The user's name from Settings, or "" when it isn't set.
pub fn user_name() -> String {
    from_c(unsafe { sys::sys_user_name() })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Language {
    English,
    Spanish,
    French,
    Portuguese,
}

pub fn language() -> Language {
    match unsafe { sys::sys_language() } {
        1 => Language::Spanish,
        2 => Language::French,
        3 => Language::Portuguese,
        _ => Language::English,
    }
}

/// The accent colour the user chose.
pub fn accent() -> Color {
    Color(unsafe { sys::sys_accent() })
}

pub fn power_off() -> ! {
    unsafe { sys::sys_power_off() }
}

pub fn reboot() -> ! {
    unsafe { sys::sys_reboot() }
}

/// Whether the app was started from the Home Menu (rather than booted on its own).
pub fn from_home() -> bool {
    unsafe { sys::app_from_home() }
}

/// The app's .bin, such as "sdmc:/Aurora/Apps/C/MyGame.bin".
pub fn app_path() -> String {
    from_c(unsafe { sys::app_path() })
}

/// The app's own data folder, made before it starts.
pub fn app_dir() -> String {
    from_c(unsafe { sys::app_dir() })
}

/// The size of an app's heap: everything `Vec`, `Box`, `String`, images and
/// textures are made in.
pub const HEAP_SIZE: usize = 16 * 1024 * 1024;

/// How much of the app's memory is in use, in bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Heap {
    /// In use now.
    pub used: usize,
    /// Not in use: the free pieces inside the heap plus what it has not yet
    /// grown into. Free memory can be in pieces, so one request this big can
    /// still fail.
    pub free: usize,
    /// The whole heap, `HEAP_SIZE`.
    pub total: usize,
}

/// How much memory the app is using and has left.
///
/// ```ignore
/// let h = system::heap();
/// Screen::Top.print(8, 8, Font::Small, Color::WHITE, &format!("{h}")); // "3.2 MB used, 12.8 MB free"
/// ```
pub fn heap() -> Heap {
    let m = unsafe { sys::mallinfo() };
    Heap { used: m.uordblks, free: HEAP_SIZE.saturating_sub(m.arena) + m.fordblks, total: HEAP_SIZE }
}

impl core::fmt::Display for Heap {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{} used, {} free", Bytes(self.used), Bytes(self.free))
    }
}

/// A size in bytes, shown as B, KB or MB ("640 B", "48.2 KB", "3.1 MB").
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bytes(pub usize);

impl core::fmt::Display for Bytes {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        let n = self.0;
        if n < 1024 {
            write!(f, "{n} B")
        } else if n < 1024 * 1024 {
            write!(f, "{}.{} KB", n / 1024, n % 1024 * 10 / 1024)
        } else {
            write!(f, "{}.{} MB", n >> 20, ((n & 0xFFFFF) * 10) >> 20)
        }
    }
}
