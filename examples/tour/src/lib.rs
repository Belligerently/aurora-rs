//! A tour of the aurora crate: L and R change page, START quits.
#![no_std]

extern crate alloc;

use alloc::sync::Arc;
use aurora::{fs, net, system, *};
use core::sync::atomic::{AtomicU32, Ordering};

aurora::main!(main);

const PAGES: [&str; 4] = ["Drawing", "Input", "System", "Files & network"];
const BG: Color = Color::rgb(16, 18, 24);
const DIM: Color = Color::rgb(169, 175, 188);

struct Tour {
    page: usize,
    frames: Arc<AtomicU32>,
    paint: Vec<(i32, i32)>,
    files: Vec<String>,
    net: Vec<String>,
}

fn main() {
    let mut t = Tour { page: 0, frames: Arc::new(AtomicU32::new(0)), paint: Vec::new(), files: Vec::new(), net: Vec::new() };
    let counter = Arc::clone(&t.frames);
    let _ = c_stick(); // turns on ZL, ZR and the C-stick on a New 3DS
    while app_loop() {
        counter.fetch_add(1, Ordering::Relaxed);
        let down = keys_down();
        if down.contains(Keys::START) {
            break;
        }
        if down.contains(Keys::R) {
            t.page = (t.page + 1) % PAGES.len();
        }
        if down.contains(Keys::L) {
            t.page = (t.page + PAGES.len() - 1) % PAGES.len();
        }
        let top = Screen::Top;
        top.gradient(0, 0, 400, 240, BG, Color::rgb(30, 34, 44));
        top.print(10, 8, Font::Title, system::accent(), PAGES[t.page]);
        top.print(300, 12, Font::Small, DIM, &format!("{} / {}   L R", t.page + 1, PAGES.len()));
        Screen::Bottom.clear(BG);
        match t.page {
            0 => drawing(&mut t),
            1 => input(),
            2 => system_page(&t),
            _ => files_and_net(&mut t, down),
        }
        top.print(10, 222, Font::Small, DIM, &format!("{} fps   START quits", fps()));
    }
}

fn drawing(t: &mut Tour) {
    let top = Screen::Top;
    let ms = millis() as i32;
    top.round_rect(20, 50, 110, 70, 12, Color::rgb(116, 173, 232));
    top.circle(200, 85, 35, Color::rgb(161, 193, 129));
    top.circle_outline(200, 85, 42, Color::WHITE);
    top.triangle((290, 120), (340, 50), (390, 120), Color::rgb(222, 193, 132));
    top.rect_blend(60 + (ms / 10) % 280, 140, 60, 60, Color::rgb(208, 114, 119), 160);
    top.rect_outline(20, 140, 360, 60, 2, DIM);
    for i in 0..18 {
        top.line(20 + i * 20, 210, 30 + i * 20, 200 + (i % 2) * 10, system::accent());
    }
    let b = Screen::Bottom;
    let touch = touch();
    if touch.held {
        t.paint.push((touch.x, touch.y));
        if t.paint.len() > 2000 {
            t.paint.remove(0);
        }
    }
    if keys_down().contains(Keys::B) {
        t.paint.clear();
    }
    for &(x, y) in &t.paint {
        b.circle(x, y, 3, system::accent());
    }
    b.print(8, 8, Font::Small, DIM, "Draw with the stylus. B clears.");
}

fn input() {
    let top = Screen::Top;
    let held: Vec<_> = keys_held().names().collect();
    top.print(20, 50, Font::Regular, Color::WHITE, &format!("Held: {}", if held.is_empty() { "nothing".into() } else { held.join(" ") }));
    let (x, y) = circle_pad();
    top.circle_outline(90, 140, 50, DIM);
    top.circle(90 + x * 50 / 127, 140 - y * 50 / 127, 8, system::accent());
    top.print(20, 196, Font::Small, DIM, &format!("Circle Pad {x}, {y}"));
    match c_stick() {
        Some((cx, cy)) => {
            top.circle_outline(260, 140, 50, DIM);
            top.circle(260 + cx * 50 / 127, 140 - cy * 50 / 127, 8, system::accent());
            top.print(190, 196, Font::Small, DIM, &format!("C-stick {cx}, {cy}"));
        }
        None => {
            top.print(190, 135, Font::Small, DIM, "No C-stick (Old 3DS)");
        }
    }
    let t = touch();
    let b = Screen::Bottom;
    if t.held {
        b.line(t.x, 0, t.x, 240, DIM);
        b.line(0, t.y, 320, t.y, DIM);
        b.circle(t.x, t.y, 6, system::accent());
    }
    b.print(8, 8, Font::Small, DIM, &format!("Touch: {}", if t.held { format!("{}, {}", t.x, t.y) } else { "lift".into() }));
}

fn system_page(t: &Tour) {
    let top = Screen::Top;
    let now = system::now().map_or("unknown".into(), |d| format!("{}-{:02}-{:02} {:02}:{:02}:{:02}", d.year, d.month, d.day, d.hour, d.minute, d.second));
    let name = system::user_name();
    let lines = [
        format!("Time: {now}"),
        format!("Battery: {}{}", system::battery().map_or("?".into(), |b| format!("{b}%")), if system::charging() { ", charging" } else { "" }),
        format!("Temperature: {}", system::battery_temperature().map_or("?".into(), |c| format!("{c} C"))),
        format!("Console: {}", if system::is_new3ds() { "New 3DS" } else { "Old 3DS" }),
        format!("User: {}   Language: {:?}", if name.is_empty() { "not set" } else { &name }, system::language()),
        format!("App folder: {}", system::app_dir()),
        format!("Frames counted through an Arc: {}", t.frames.load(Ordering::Relaxed)),
    ];
    for (i, l) in lines.iter().enumerate() {
        top.print(20, 46 + i as i32 * 22, Font::Regular, Color::WHITE, l);
    }
    Screen::Bottom.round_rect(20, 20, 280, 60, 10, system::accent());
    Screen::Bottom.print(32, 40, Font::Bold, BG, "Your accent colour");
}

fn files_and_net(t: &mut Tour, down: Keys) {
    if down.contains(Keys::A) {
        t.files.clear();
        let dir = system::app_dir();
        let path = format!("{dir}/hello.txt");
        let msg = format!("Written from Rust at {} ms\n", millis());
        t.files.push(match fs::write(&path, &msg).and_then(|_| fs::read_to_string(&path)) {
            Ok(back) => format!("Wrote and read back {}: \"{}\"", path, back.trim()),
            Err(e) => format!("Files: {e}"),
        });
        match fs::read_dir(&dir) {
            Ok(entries) => {
                for e in entries.take(6) {
                    t.files.push(format!("  {}{}  {} bytes", e.name, if e.is_dir { "/" } else { "" }, e.size));
                }
            }
            Err(e) => t.files.push(format!("{e}")),
        }
        t.files.push(format!("Missing file: {}", fs::read("/no/such/file").err().map_or("found?".into(), |e| e.0)));
    }
    if down.contains(Keys::X) {
        t.net.clear();
        t.net.push(match net::connect() {
            Ok(()) => format!("Joined Wi-Fi as {}", net::address().unwrap_or_default()),
            Err(e) => format!("Wi-Fi: {e}"),
        });
        t.net.push(match net::ping("1.1.1.1") {
            Ok(ms) => format!("Ping 1.1.1.1: {ms} ms"),
            Err(e) => format!("Ping: {e}"),
        });
        t.net.push(match net::get("https://example.com/") {
            Ok(r) => format!("GET example.com: {} ({} bytes, {})", r.status, r.body.len(), r.header("content-type").unwrap_or("?")),
            Err(e) => format!("GET: {e}"),
        });
    }
    let top = Screen::Top;
    top.print(20, 46, Font::Regular, Color::WHITE, "A: write, read and list files   X: network");
    for (i, l) in t.files.iter().chain(t.net.iter()).enumerate() {
        top.print(20, 72 + i as i32 * 15, Font::Small, Color::WHITE, l);
    }
}
