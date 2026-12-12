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
