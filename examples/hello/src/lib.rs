//! Hello from Rust: a bouncing square, the buttons held, and the frame rate.
#![no_std]

use aurora::*;

aurora::main!(main);

fn main() {
    let (mut x, mut y, mut dx, mut dy) = (40, 60, 2, 1);
    let mut presses = 0u32;
    let mut last = String::from("none yet");
    while app_loop() {
        let down = keys_down();
        if down.contains(Keys::START) {
            break;
        }
        if down.any() {
            presses += 1;
            last = down.names().collect::<Vec<_>>().join(" + ");
        }

        let top = Screen::Top;
        (x, y) = (x + dx, y + dy);
        if x <= 0 || x + 40 >= top.width() { dx = -dx }
        if y <= 40 || y + 40 >= top.height() { dy = -dy }
        top.clear(Color::rgb(16, 18, 24));
        top.print(10, 8, Font::Title, Color::rgb(88, 222, 140), "Hello from Rust!");
        top.rect(x, y, 40, 40, Color::rgb(116, 173, 232));
        top.print(10, 220, Font::Small, Color::WHITE, &format!("{} fps", fps()));

        let bottom = Screen::Bottom;
        bottom.clear(Color::BLACK);
        let held: Vec<_> = keys_held().names().collect();
        bottom.print(10, 10, Font::Regular, Color::WHITE, &format!("Holding: {}", if held.is_empty() { "nothing".into() } else { held.join(" ") }));
        bottom.print(10, 34, Font::Regular, Color::WHITE, &format!("Last press: {last} ({presses} so far)"));
        bottom.print(10, 214, Font::Small, Color::rgb(169, 175, 188), "START quits    SELECT panics");
        if down.contains(Keys::SELECT) {
            panic!("SELECT was pressed, to show what a panic looks like");
        }
    }
}
