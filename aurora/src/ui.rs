//! Ready-made controls for the touchscreen: buttons, toggles, tabs, sliders,
//! progress bars, lists, message boxes and a keyboard, in the user's accent colour.
//!
//! ```ignore
//! use aurora::ui::{self, Ui};
//!
//! let mut tab = 0;
//! let mut sound = true;
//! while app_loop() {
//!     let ui = Ui::new(Screen::Bottom);
//!     ui.clear();
//!     ui.tabs(&["Play", "Options"], &mut tab);
//!     if ui.button(20, 60, 130, 36, "Start") {
//!         // ...
//!     }
//!     ui.toggle(20, 110, 280, "Sound", &mut sound);
//!     if ui.button(170, 60, 130, 36, "Quit") && ui::message("Quit?", "Your progress is saved.", &["Quit", "Stay"]) == 0 {
//!         break;
//!     }
//! }
//! ```
//!
//! Controls are drawn the moment they are called and say what happened this
//! frame (a tap, a change), so the app keeps its own state. Make a [`Ui`] once
//! a frame, after `app_loop()`. They work on either screen; only the bottom
//! one takes touch.

use crate::{Color, Font, Keys, Screen, String, Touch, Vec, app_loop, vec, keys_down, millis, system, touch};


/// The colours controls are drawn in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Theme {
    /// Behind everything.
    pub background: Color,
    /// Buttons, bars and boxes.
    pub panel: Color,
    /// Borders and the parts of a panel that stand out.
    pub edge: Color,
    pub text: Color,
    /// Less important text.
    pub dim: Color,
    /// What is on, chosen or pressed.
    pub accent: Color,
    /// Text on the accent colour.
    pub on_accent: Color,
}

impl Theme {
    /// Dark, with the accent colour the user picked in Settings.
    pub fn system() -> Theme {
        let accent = system::accent();
        Theme {
            background: Color(0x15171D),
            panel: Color(0x252935),
            edge: Color(0x3A4050),
            text: Color(0xECEFF5),
            dim: Color(0x8A91A3),
            accent,
            on_accent: on(accent),
        }
    }
    /// Light, with the user's accent colour.
    pub fn light() -> Theme {
        let accent = system::accent();
        Theme {
            background: Color(0xF2F3F7),
            panel: Color(0xFFFFFF),
            edge: Color(0xD5D8E0),
            text: Color(0x15171D),
            dim: Color(0x6A7183),
            accent,
            on_accent: on(accent),
        }
    }
}

/// Black or white, whichever reads better on `c`.
fn on(c: Color) -> Color {
    let lum = c.r() as u32 * 299 + c.g() as u32 * 587 + c.b() as u32 * 114;
    if lum > 150_000 { Color(0x15171D) } else { Color(0xFFFFFF) }
}

/// The height of a row in a [`List`], and of a toggle.
pub const ROW_H: i32 = 32;
/// The height of a tab bar.
pub const TABS_H: i32 = 28;

/// Draws controls on one screen for one frame.
pub struct Ui {
    pub screen: Screen,
    pub theme: Theme,
    /// The touchscreen this frame (nothing held on the top screen).
    pub touch: Touch,
    /// Buttons pressed this frame.
    pub keys: Keys,
}

impl Ui {
    /// For this frame, in [`Theme::system`].
    pub fn new(screen: Screen) -> Ui {
        Ui::with_theme(screen, Theme::system())
    }

    pub fn with_theme(screen: Screen, theme: Theme) -> Ui {
        let touch = if screen == Screen::Bottom { touch() } else { Touch::default() };
        Ui { screen, theme, touch, keys: keys_down() }
    }

    /// Fills the screen with the background colour.
    pub fn clear(&self) {
        self.screen.clear(self.theme.background);
    }

    /// A rounded box in the panel colour.
    pub fn panel(&self, x: i32, y: i32, w: i32, h: i32) {
        self.screen.round_rect(x, y, w, h, 8, self.theme.panel);
    }

    /// Text in the theme's text colour. Returns its width.
    pub fn label(&self, x: i32, y: i32, font: Font, text: &str) -> i32 {
        self.screen.print(x, y, font, self.theme.text, text);
        font.width(text)
    }

    /// Text in the dim colour.
    pub fn note(&self, x: i32, y: i32, text: &str) {
        self.screen.print(x, y, Font::Small, self.theme.dim, text);
    }

    /// Text centred across the screen.
    pub fn centered(&self, y: i32, font: Font, text: &str) {
        self.screen.print((self.screen.width() - font.width(text)) / 2, y, font, self.theme.text, text);
    }

    /// A button; true on the frame it is tapped.
    pub fn button(&self, x: i32, y: i32, w: i32, h: i32, text: &str) -> bool {
        self.button_on(x, y, w, h, text, false)
    }

    /// A button drawn in the accent colour: the main choice on a screen.
    pub fn button_primary(&self, x: i32, y: i32, w: i32, h: i32, text: &str) -> bool {
        self.button_on(x, y, w, h, text, true)
    }

    fn button_on(&self, x: i32, y: i32, w: i32, h: i32, text: &str, primary: bool) -> bool {
        let t = &self.theme;
        let pressed = self.touch.held_in(x, y, w, h);
        let (fill, ink) = match (primary, pressed) {
            (true, false) => (t.accent, t.on_accent),
            (true, true) => (mix(t.accent, t.background, 80), t.on_accent),
            (false, false) => (t.panel, t.text),
            (false, true) => (t.edge, t.text),
        };
        self.screen.round_rect(x, y, w, h, 8.min(h / 2), fill);
        let font = if h >= 28 { Font::Regular } else { Font::Small };
        let fh = if font == Font::Regular { 14 } else { 11 };
        self.screen.print(x + (w - font.width(text)) / 2, y + (h - fh) / 2, font, ink, text);
        self.touch.tapped(x, y, w, h)
    }

    /// A row with a label and an on/off switch, `w` wide; tapping anywhere on
    /// it flips `on`. True when it changed.
    pub fn toggle(&self, x: i32, y: i32, w: i32, text: &str, on: &mut bool) -> bool {
        let t = &self.theme;
        let tapped = self.touch.tapped(x, y, w, ROW_H);
        if tapped {
            *on = !*on;
        }
        self.screen.print(x, y + (ROW_H - 14) / 2, Font::Regular, t.text, text);
        let (sw, sh) = (44, 24);
        let (sx, sy) = (x + w - sw, y + (ROW_H - sh) / 2);
        self.screen.round_rect(sx, sy, sw, sh, sh / 2, if *on { t.accent } else { t.edge });
        let knob = if *on { sx + sw - sh / 2 } else { sx + sh / 2 };
        self.screen.circle(knob, sy + sh / 2, sh / 2 - 3, Color(0xFFFFFF));
        tapped
    }

    /// A tab bar across the top of the screen. Tapping a tab sets `current`.
    /// True when it changed. For L and R too, change `current` yourself.
    pub fn tabs(&self, names: &[&str], current: &mut usize) -> bool {
        let t = &self.theme;
        let n = names.len().max(1);
        let sw = self.screen.width();
        let before = *current;
        self.screen.rect(0, 0, sw, TABS_H, t.panel);
        for i in 0..names.len() {
            let x0 = sw * i as i32 / n as i32;
            let w = sw * (i as i32 + 1) / n as i32 - x0;
            if self.touch.tapped(x0, 0, w, TABS_H) {
                *current = i;
            }
        }
        for (i, name) in names.iter().enumerate() {
            let x0 = sw * i as i32 / n as i32;
            let w = sw * (i as i32 + 1) / n as i32 - x0;
            let chosen = i == *current;
            if chosen {
                self.screen.rect(x0, 0, w, TABS_H, t.edge);
                self.screen.rect(x0, TABS_H - 3, w, 3, t.accent);
            }
            let font = if Font::Regular.width(name) + 8 <= w { Font::Regular } else { Font::Small };
            let fh = if font == Font::Regular { 14 } else { 11 };
            self.screen.print(x0 + (w - font.width(name)) / 2, (TABS_H - 3 - fh) / 2, font, if chosen { t.text } else { t.dim }, name);
        }
        *current != before
    }

    /// A progress bar; `done` from 0 to 1.
    pub fn progress(&self, x: i32, y: i32, w: i32, h: i32, done: f32) {
        let t = &self.theme;
        let r = h / 2;
        self.screen.round_rect(x, y, w, h, r, t.edge);
        let fill = (w as f32 * done.clamp(0.0, 1.0)) as i32;
        if fill > 0 {
            self.screen.round_rect(x, y, fill.max(h), h, r, t.accent);
        }
    }

    /// A slider `w` wide for `value` from 0 to 1, dragged with the stylus.
    /// True while it is changing.
    pub fn slider(&self, x: i32, y: i32, w: i32, value: &mut f32) -> bool {
        let t = &self.theme;
        let h = 24;
        let grab = self.touch.held && self.touch.y >= y - 8 && self.touch.y < y + h + 8 && self.touch.x >= x - 12 && self.touch.x < x + w + 12;
        let old = *value;
        if grab {
            *value = ((self.touch.x - x) as f32 / w as f32).clamp(0.0, 1.0);
        }
        let v = value.clamp(0.0, 1.0);
        let mid = y + h / 2;
        self.screen.round_rect(x, mid - 3, w, 6, 3, t.edge);
        let kx = x + (w as f32 * v) as i32;
        if kx > x {
            self.screen.round_rect(x, mid - 3, kx - x, 6, 3, t.accent);
        }
        self.screen.circle(kx, mid, if grab { 11 } else { 9 }, if grab { t.accent } else { Color(0xFFFFFF) });
        grab && *value != old
    }
}

/// `a` faded toward `b`: `amount` 0 is `a`, 255 is `b`.
fn mix(a: Color, b: Color, amount: u32) -> Color {
    let m = |x: u8, y: u8| ((x as u32 * (255 - amount) + y as u32 * amount) / 255) as u8;
    Color::rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// A scrolling list you can pick from with the stylus or the D-pad and A.
/// Keep one per list across frames: it remembers the choice and the scroll.
#[derive(Clone, Debug, Default)]
pub struct List {
    /// The highlighted row.
    pub selected: usize,
    /// The first row shown.
    pub top: usize,
    /// Where a drag started: (touch y, `top` then), while one is going on.
    drag: Option<(i32, usize)>,
    moved: bool,
}

impl List {
    pub fn new() -> List {
        List::default()
    }

    /// Draws `items` in the `w` x `h` box at (x, y). Returns the row chosen
    /// this frame: tapped, or highlighted when A was pressed. Up and Down move
    /// the highlight; dragging scrolls.
    pub fn show(&mut self, ui: &Ui, x: i32, y: i32, w: i32, h: i32, items: &[&str]) -> Option<usize> {
        let t = &ui.theme;
        let rows = (h / ROW_H).max(1) as usize;
        let n = items.len();
        let mut chosen = None;
        if n == 0 {
            ui.screen.round_rect(x, y, w, h, 8, t.panel);
            ui.screen.print(x + 12, y + (ROW_H - 11) / 2, Font::Small, t.dim, "Nothing here");
            return None;
        }
        if ui.keys.contains(Keys::DOWN) {
            self.selected = (self.selected + 1).min(n - 1);
        }
        if ui.keys.contains(Keys::UP) {
            self.selected = self.selected.saturating_sub(1);
        }
        if ui.keys.contains(Keys::A) && self.selected < n {
            chosen = Some(self.selected);
        }
        // Touch: a tap picks a row, a drag scrolls.
        let tc = &ui.touch;
        let inside = tc.x >= x && tc.x < x + w && tc.y >= y && tc.y < y + h;
        if tc.down && inside {
            self.drag = Some((tc.y, self.top));
            self.moved = false;
        }
        if let Some((start_y, start_top)) = self.drag {
            let dy = start_y - tc.y;
            if dy.abs() > 8 {
                self.moved = true;
            }
            if self.moved {
                let shift = dy / ROW_H;
                self.top = (start_top as i32 + shift).clamp(0, n.saturating_sub(rows) as i32) as usize;
            }
            if tc.up || !tc.held {
                if !self.moved && inside {
                    let row = self.top + ((tc.y - y) / ROW_H) as usize;
                    if row < n {
                        self.selected = row;
                        chosen = Some(row);
                    }
                }
                self.drag = None;
            }
        }
        self.selected = self.selected.min(n - 1);
        if self.drag.is_none() {
            if self.selected < self.top {
                self.top = self.selected;
            } else if self.selected >= self.top + rows {
                self.top = self.selected + 1 - rows;
            }
        }
        ui.screen.round_rect(x, y, w, h, 8, t.panel);
        for (i, item) in items.iter().enumerate().skip(self.top).take(rows) {
            let ry = y + (i - self.top) as i32 * ROW_H;
            let pressed = self.drag.is_some() && !self.moved && tc.held_in(x, ry, w, ROW_H);
            if i == self.selected || pressed {
                ui.screen.round_rect(x + 3, ry + 2, w - 6, ROW_H - 4, 6, if pressed { t.edge } else { mix(t.accent, t.panel, 170) });
                ui.screen.rect(x + 3, ry + 8, 3, ROW_H - 16, t.accent);
            }
            ui.screen.print(x + 14, ry + (ROW_H - 14) / 2, Font::Regular, t.text, item);
        }
        if n > rows {
            // Where the shown rows are in the whole list.
            let bar_h = (h * rows as i32 / n as i32).max(12);
            let bar_y = y + (h - bar_h) * self.top as i32 / (n - rows) as i32;
            ui.screen.round_rect(x + w - 6, bar_y, 3, bar_h, 1, t.dim);
        }
        chosen
    }
}

/// Shows a message on the bottom screen over what is there, and waits for a
/// choice. `buttons` are at most three, left to right; A picks the first and
/// B the last. Returns the index of the one chosen. The top screen stays as it
/// was. Returns the last button if the app is told to quit while waiting.
pub fn message(title: &str, text: &str, buttons: &[&str]) -> usize {
    message_with(&Theme::system(), title, text, buttons)
}

/// The same in a theme of your own.
pub fn message_with(theme: &Theme, title: &str, text: &str, buttons: &[&str]) -> usize {
    let buttons = if buttons.is_empty() { &["OK"][..] } else { &buttons[..buttons.len().min(3)] };
    let last = buttons.len() - 1;
    let s = Screen::Bottom;
    // What was on the screen, dimmed, to draw the box over each frame.
    let fb = s.framebuffer();
    let size = 320 * 240 * 3;
    let mut under: Vec<u8> = Vec::new();
    if !fb.is_null() && under.try_reserve_exact(size).is_ok() {
        under.extend_from_slice(unsafe { core::slice::from_raw_parts(fb, size) });
        for b in under.iter_mut() {
            *b = (*b as u32 * 2 / 5) as u8;
        }
    }
    let lines = wrap(text, Font::Regular, 256);
    let w = 280;
    let h = (44 + lines.len() as i32 * 18 + 56).min(232);
    let (x, y) = ((320 - w) / 2, (240 - h) / 2);
    // Wait for the stylus to lift, so the tap that opened this doesn't press a button.
    let mut armed = !touch().held;
    loop {
        if !app_loop() {
            return last;
        }
        let ui = Ui::with_theme(s, *theme);
        if under.len() == size {
            let fb = s.framebuffer();
            unsafe { core::ptr::copy_nonoverlapping(under.as_ptr(), fb, size) };
            s.mark();
        } else {
            s.clear(Color(0x08090C));
        }
        s.round_rect(x, y, w, h, 12, theme.panel);
        s.print(x + 16, y + 14, Font::Bold, theme.text, title);
        for (i, l) in lines.iter().enumerate() {
            s.print(x + 16, y + 40 + i as i32 * 18, Font::Regular, theme.dim, l);
        }
        let gap = 8;
        let bw = (w - 32 - gap * last as i32) / buttons.len() as i32;
        let mut picked = None;
        for (i, b) in buttons.iter().enumerate() {
            let bx = x + 16 + i as i32 * (bw + gap);
            let tapped = if i == 0 { ui.button_primary(bx, y + h - 48, bw, 34, b) } else { ui.button(bx, y + h - 48, bw, 34, b) };
            if tapped && armed {
                picked = Some(i);
            }
        }
        if !ui.touch.held {
            armed = true;
        }
        if ui.keys.contains(Keys::A) {
            picked = Some(0);
        }
        if ui.keys.contains(Keys::B) {
            picked = Some(last);
        }
        if let Some(i) = picked {
            // Read input again, so the app doesn't see the same press.
            crate::scan();
            return i;
        }
    }
}

/// Splits `text` into lines at most `width` pixels wide, at spaces where it can.
pub fn wrap(text: &str, font: Font, width: i32) -> Vec<String> {
    let mut out = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            let candidate = if line.is_empty() { String::from(word) } else { crate::format!("{line} {word}") };
            if font.width(&candidate) <= width || line.is_empty() {
                line = candidate;
            } else {
                out.push(core::mem::take(&mut line));
                line = String::from(word);
            }
        }
        out.push(line);
    }
    out
}

/// What a [`keyboard`] is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Letters, numbers and symbols.
    Text,
    /// The same, shown as dots; the last letter typed shows for a moment.
    Password,
    /// A number pad: digits, `.` and `-`, for ports, addresses and amounts.
    Number,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Key {
    Char(char),
    Shift,
    Back,
    Space,
    Done,
    Page(Page),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Letters,
    Numbers,
    Symbols,
    Pad,
}

/// One row of keys: each with its width in half-keys.
fn rows(page: Page, upper: bool) -> [Vec<(Key, i32)>; 4] {
    let chars = |s: &str| -> Vec<(Key, i32)> {
        s.chars().map(|c| (Key::Char(if upper { c.to_ascii_uppercase() } else { c }), 2)).collect()
    };
    let with = |mut v: Vec<(Key, i32)>, first: (Key, i32), last: (Key, i32)| {
        v.insert(0, first);
        v.push(last);
        v
    };
    let bottom = |page: Page| vec![(Key::Page(page), 4), (Key::Space, 10), (Key::Char('.'), 2), (Key::Done, 4)];
    match page {
        Page::Letters => [
            chars("qwertyuiop"),
            chars("asdfghjkl"),
            with(chars("zxcvbnm"), (Key::Shift, 3), (Key::Back, 3)),
            bottom(Page::Numbers),
        ],
        Page::Numbers => [
            chars("1234567890"),
            chars("-/:;()$&@\""),
            with(chars(",?!'_*"), (Key::Page(Page::Symbols), 4), (Key::Back, 4)),
            bottom(Page::Letters),
        ],
        Page::Symbols => [
            chars("[]{}#%^+=~"),
            chars("\\|<>`"),
            with(chars(",?!'_*"), (Key::Page(Page::Numbers), 4), (Key::Back, 4)),
            bottom(Page::Letters),
        ],
        Page::Pad => [
            vec![(Key::Char('1'), 5), (Key::Char('2'), 5), (Key::Char('3'), 5), (Key::Back, 5)],
            vec![(Key::Char('4'), 5), (Key::Char('5'), 5), (Key::Char('6'), 5), (Key::Char('-'), 5)],
            vec![(Key::Char('7'), 5), (Key::Char('8'), 5), (Key::Char('9'), 5), (Key::Char('.'), 5)],
            vec![(Key::Char('0'), 10), (Key::Done, 10)],
        ],
    }
}

/// Asks for text with a keyboard on the bottom screen, starting from `text`.
/// Returns what was typed when Done (or START) is pressed, or None for
/// Cancel. B deletes, and holding it or the delete key keeps deleting. The
/// top screen stays as it was, so the app can say there what the text is for.
///
/// ```ignore
/// if let Some(name) = ui::keyboard("Your name", "", ui::Kind::Text) {
///     // ...
/// }
/// ```
pub fn keyboard(prompt: &str, text: &str, kind: Kind) -> Option<String> {
    keyboard_with(&Theme::system(), prompt, text, kind, None)
}

/// The same in a theme of your own, and at most `max` characters long.
pub fn keyboard_with(theme: &Theme, prompt: &str, text: &str, kind: Kind, max: Option<usize>) -> Option<String> {
    let s = Screen::Bottom;
    let t = theme;
    let mut text = String::from(text);
    let mut page = if kind == Kind::Number { Page::Pad } else { Page::Letters };
    // Shift for the next letter, or on until tapped again (a double tap).
    let (mut shift, mut caps) = (false, false);
    let mut last_shift = 0u32;
    // When the last letter of a password was typed, to show it for a moment.
    let mut typed_at = 0u32;
    // When deleting started, and the next repeat, while it is held.
    let mut held_since: Option<u32> = None;
    let mut next_repeat = 0u32;
    // Wait for the stylus to lift, so the tap that opened this doesn't type.
    let mut armed = !touch().held;
    let (gap, top, key_h) = (4, 64, 40);
    loop {
        if !app_loop() {
            return None;
        }
        let ui = Ui::with_theme(s, *t);
        let now = millis();
        let keys = rows(page, shift || caps);
        let mut pressed: Option<Key> = None;
        let mut back_held = crate::keys_held().contains(Keys::B);

        ui.clear();
        // The prompt, Cancel and the text so far.
        s.print(10, 9, Font::Small, t.dim, prompt);
        let cancel = ui.button(248, 4, 66, 22, "Cancel") && armed;
        s.round_rect(6, 30, 308, 28, 6, t.panel);
        let shown: String = match kind {
            Kind::Password => {
                let n = text.chars().count();
                let mut v: String = core::iter::repeat_n('*', n).collect();
                if n > 0 && now.wrapping_sub(typed_at) < 1000 {
                    v.pop();
                    v.push(text.chars().last().unwrap());
                }
                v
            }
            _ => text.clone(),
        };
        // Show the end of the text when it is too wide.
        let mut start = 0;
        let chars: Vec<char> = shown.chars().collect();
        let mut visible: String = shown.clone();
        while Font::Regular.width(&visible) > 288 && start < chars.len() {
            start += 1;
            visible = chars[start..].iter().collect();
        }
        s.print(14, 37, Font::Regular, t.text, &visible);
        let tw = Font::Regular.width(&visible);
        if (now / 500).is_multiple_of(2) {
            s.rect(15 + tw, 35, 2, 18, t.accent);
        }

        // The keys.
        for (r, row) in keys.iter().enumerate() {
            let units: i32 = row.iter().map(|k| k.1).sum();
            let unit = 312 * 10 / 20; // a half-key, times 10
            let mut x = (3120 - units * unit) / 2 + 40; // times 10, centred, from x = 4
            let y = top + r as i32 * (key_h + gap);
            for &(key, u) in row {
                let (x0, x1) = (x / 10, (x + u * unit) / 10);
                let (kx, kw) = (x0 + gap / 2, x1 - x0 - gap);
                x += u * unit;
                let down = ui.touch.held_in(kx - gap / 2, y - gap / 2, kw + gap, key_h + gap);
                if armed && ui.touch.tapped(kx - gap / 2, y - gap / 2, kw + gap, key_h + gap) {
                    pressed = Some(key);
                }
                if key == Key::Back && down && armed {
                    back_held = true;
                }
                let special = !matches!(key, Key::Char(_) | Key::Space);
                let lit = key == Key::Shift && (shift || caps);
                let (fill, ink) = if key == Key::Done || lit {
                    (if down { mix(t.accent, t.background, 80) } else { t.accent }, t.on_accent)
                } else if down {
                    (t.edge, t.text)
                } else if special {
                    (mix(t.panel, t.edge, 128), t.text)
                } else {
                    (t.panel, t.text)
                };
                s.round_rect(kx, y, kw, key_h, 6, fill);
                let mut buf = [0u8; 4];
                let label: &str = match key {
                    Key::Char(c) => c.encode_utf8(&mut buf),
                    Key::Shift => if caps { "CAPS" } else { "shift" },
                    Key::Back => "del",
                    Key::Space => "space",
                    Key::Done => "Done",
                    Key::Page(Page::Letters) => "ABC",
                    Key::Page(Page::Numbers) => "123",
                    Key::Page(Page::Symbols) => "#+=",
                    Key::Page(Page::Pad) => "",
                };
                let font = if (matches!(key, Key::Char(_)) && page != Page::Pad) || key == Key::Done { Font::Bold } else if special || key == Key::Space { Font::Small } else { Font::Title };
                let fh = match font {
                    Font::Title => 20,
                    Font::Small => 11,
                    _ => 14,
                };
                s.print(kx + (kw - font.width(label)) / 2, y + (key_h - fh) / 2, font, ink, label);
            }
        }
        if !ui.touch.held {
            armed = true;
        }
        if cancel {
            crate::scan();
            return None;
        }
        if ui.keys.contains(Keys::START) {
            pressed = Some(Key::Done);
        }

        // Deleting: once at first, then over and over while held.
        if back_held {
            match held_since {
                None => {
                    held_since = Some(now);
                    next_repeat = now.wrapping_add(450);
                    text.pop();
                }
                Some(_) if now.wrapping_sub(next_repeat) < 0x8000_0000 => {
                    next_repeat = now.wrapping_add(60);
                    text.pop();
                }
                _ => {}
            }
        } else {
            held_since = None;
        }

        let room = max.is_none_or(|m| text.chars().count() < m);
        match pressed {
            Some(Key::Char(c)) if room => {
                text.push(c);
                typed_at = now;
                if shift && !caps {
                    shift = false;
                }
            }
            Some(Key::Space) if room => text.push(' '),
            Some(Key::Shift) => {
                if caps {
                    caps = false;
                    shift = false;
                } else if shift && now.wrapping_sub(last_shift) < 400 {
                    caps = true;
                } else {
                    shift = !shift;
                }
                last_shift = now;
            }
            Some(Key::Page(p)) => page = p,
            Some(Key::Done) => {
                crate::scan();
                return Some(text);
            }
            _ => {}
        }
    }
}
