//! Buttons, the touchscreen, the Circle Pad and the C-stick. `app_loop()`
//! reads them once a frame.

use crate::sys;

/// A set of buttons.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub struct Keys(pub u32);

impl Keys {
    pub const NONE: Keys = Keys(0);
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
    /// New 3DS only.
    pub const ZL: Keys = Keys(1 << 14);
    /// New 3DS only.
    pub const ZR: Keys = Keys(1 << 15);
    pub const TOUCH: Keys = Keys(1 << 20);
    pub const CSTICK_RIGHT: Keys = Keys(1 << 24);
    pub const CSTICK_LEFT: Keys = Keys(1 << 25);
    pub const CSTICK_UP: Keys = Keys(1 << 26);
    pub const CSTICK_DOWN: Keys = Keys(1 << 27);
    pub const CPAD_RIGHT: Keys = Keys(1 << 28);
    pub const CPAD_LEFT: Keys = Keys(1 << 29);
    pub const CPAD_UP: Keys = Keys(1 << 30);
    pub const CPAD_DOWN: Keys = Keys(1 << 31);
    pub const DPAD: Keys = Keys(0xF0);
    pub const CPAD: Keys = Keys(0xF000_0000);
    pub const CSTICK: Keys = Keys(0x0F00_0000);

    const NAMES: [(Keys, &'static str); 23] = [
        (Keys::A, "A"), (Keys::B, "B"), (Keys::X, "X"), (Keys::Y, "Y"), (Keys::L, "L"), (Keys::R, "R"),
        (Keys::ZL, "ZL"), (Keys::ZR, "ZR"), (Keys::UP, "Up"), (Keys::DOWN, "Down"), (Keys::LEFT, "Left"),
        (Keys::RIGHT, "Right"), (Keys::START, "Start"), (Keys::SELECT, "Select"), (Keys::TOUCH, "Touch"),
        (Keys::CPAD_UP, "Pad Up"), (Keys::CPAD_DOWN, "Pad Down"), (Keys::CPAD_LEFT, "Pad Left"),
        (Keys::CPAD_RIGHT, "Pad Right"), (Keys::CSTICK_UP, "Stick Up"), (Keys::CSTICK_DOWN, "Stick Down"),
        (Keys::CSTICK_LEFT, "Stick Left"), (Keys::CSTICK_RIGHT, "Stick Right"),
    ];

    /// True when every button in `k` is in the set.
    pub const fn contains(self, k: Keys) -> bool {
        self.0 & k.0 == k.0
    }
    /// True when any button in `k` is in the set.
    pub const fn intersects(self, k: Keys) -> bool {
        self.0 & k.0 != 0
    }
    pub const fn any(self) -> bool {
        self.0 != 0
    }
    pub const fn is_empty(self) -> bool {
        self.0 == 0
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

impl core::ops::BitAnd for Keys {
    type Output = Keys;
    fn bitand(self, o: Keys) -> Keys {
        Keys(self.0 & o.0)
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

/// Buttons let go since the last frame.
pub fn keys_up() -> Keys {
    Keys(unsafe { sys::hid_keys_up() })
}

/// Reads the buttons now, for a loop that doesn't use `app_loop()`.
pub fn scan() {
    unsafe { sys::hid_scan() }
}

/// Shows the screens and waits for one of `keys`; returns the one pressed.
pub fn wait_for(keys: Keys) -> Keys {
    Keys(unsafe { sys::hid_wait(keys.0) })
}

/// The touchscreen this frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Touch {
    /// Touching now.
    pub held: bool,
    /// Touched since the last frame.
    pub down: bool,
    /// Let go since the last frame.
    pub up: bool,
    /// Where, on the bottom screen (320 x 240): where the stylus is or last was, -1 before the first touch.
    pub x: i32,
    pub y: i32,
}

impl Touch {
    /// Touching now inside the `w` x `h` rectangle at (x, y).
    pub fn held_in(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        self.held && self.x >= x && self.y >= y && self.x < x + w && self.y < y + h
    }
    /// Touched since the last frame inside the rectangle: a tap on a button.
    pub fn tapped(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        self.down && self.held_in(x, y, w, h)
    }
}

pub fn touch() -> Touch {
    unsafe {
        Touch {
            held: sys::hid_touch_held(),
            down: sys::hid_touch_down(),
            up: sys::hid_touch_up(),
            x: sys::hid_touch_x(),
            y: sys::hid_touch_y(),
        }
    }
}

/// The Circle Pad, -127..127 each way, right and up positive, 0 in a small dead zone.
pub fn circle_pad() -> (i32, i32) {
    let (mut x, mut y) = (0, 0);
    unsafe { sys::hid_cpad(&mut x, &mut y) };
    (x, y)
}

/// The New 3DS's C-stick, or None without one. Asking once at the start also turns on ZL and ZR.
pub fn c_stick() -> Option<(i32, i32)> {
    if !unsafe { sys::hid_cstick_present() } {
        return None;
    }
    let (mut x, mut y) = (0, 0);
    unsafe { sys::hid_cstick(&mut x, &mut y) };
    Some((x, y))
}
