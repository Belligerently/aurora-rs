//! A tour of the aurora crate: L and R change page, START quits.
#![no_std]

extern crate alloc;

use alloc::sync::Arc;
use aurora::g2d::{self, Atlas, Rect};
use aurora::g3d::Texture;
use aurora::ui::{self, List, Theme, Ui};
use aurora::{fs, log, net, system, *};
use core::sync::atomic::{AtomicU32, Ordering};

aurora::main!(main);

const PAGES: [&str; 7] = ["Drawing", "Input", "System", "Files & network", "Memory", "Controls", "Server"];
const PORT: u16 = 7777;
const BG: Color = Color::rgb(16, 18, 24);
const DIM: Color = Color::rgb(169, 175, 188);

struct Tour {
    page: usize,
    frames: Arc<AtomicU32>,
    paint: Vec<(i32, i32)>,
    files: Vec<String>,
    net: Vec<String>,
    chunks: Vec<Vec<u8>>,
    atlas: Option<(Texture, Vec<Rect>)>,
    note: String,
    c: Controls,
    s: Server,
}

#[derive(Default)]
struct Server {
    listener: Option<net::TcpListener>,
    client: Option<(net::TcpStream, String)>,
    pending: Vec<u8>,
    clients: u32,
    lines: Vec<String>,
    error: String,
}

#[derive(Default)]
struct Controls {
    tab: usize,
    taps: u32,
    sound: bool,
    light: bool,
    volume: f32,
    list: List,
    picked: String,
    answer: String,
    name: String,
    password: String,
    port: String,
}

fn main() {
    let mut t = Tour { page: 0, frames: Arc::new(AtomicU32::new(0)), paint: Vec::new(), files: Vec::new(), net: Vec::new(), chunks: Vec::new(), atlas: None, note: String::new(), c: Controls { sound: true, volume: 0.6, ..Default::default() }, s: Server::default() };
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
            3 => files_and_net(&mut t, down),
            4 => memory(&mut t, down),
            5 => controls(&mut t.c),
            _ => server(&mut t.s, down),
        }
        if t.page != 6 && t.s.listener.is_some() {
            // The listener holds the one TCP connection, which the Files &
            // network page needs for its HTTPS request.
            t.s = Server::default();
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

fn memory(t: &mut Tour, down: Keys) {
    if down.contains(Keys::A) {
        let mut v = Vec::new();
        if v.try_reserve_exact(1 << 20).is_ok() {
            v.resize(1 << 20, 1u8);
            t.chunks.push(v);
            log!("kept another 1 MB, {} in all", t.chunks.len());
            t.note = format!("Kept {} MB", t.chunks.len());
        } else {
            t.note = "No room for another 1 MB".into();
        }
    }
    if down.contains(Keys::B) {
        t.chunks.clear();
        log!("let go of the kept memory");
        t.note = "Let go of the kept memory".into();
    }
    if down.contains(Keys::X) {
        t.note = match build_atlas() {
            Ok((tex, rects)) => {
                log!("built a 128 x 128 atlas of {} pictures", rects.len());
                let n = format!("Packed {} pictures into one 128 x 128 texture", rects.len());
                t.atlas = Some((tex, rects));
                n
            }
            Err(e) => format!("Atlas: {e}"),
        };
    }
    if down.contains(Keys::Y) {
        log::clear();
        log!("log cleared");
        t.note = "Cleared the log".into();
    }
    if down.contains(Keys::SELECT) {
        log!("asking for 64 MB on purpose");
        let big: Vec<u8> = vec![7; 64 << 20]; // more than the heap: stops the app
        t.note = format!("{}", big[1]);
    }

    let h = system::heap();
    let top = Screen::Top;
    top.print(20, 44, Font::Regular, Color::WHITE, &format!("{h}"));
    let bar = 360 * h.used as i64 / h.total as i64;
    top.rect(20, 68, 360, 10, Color::rgb(44, 48, 60));
    top.rect(20, 68, bar as i32, 10, system::accent());
    top.print(20, 84, Font::Small, DIM, "A keep 1 MB   B let go   X atlas   Y clear log   SELECT run out");
    top.print(20, 100, Font::Small, Color::WHITE, &t.note);
    top.print(20, 120, Font::Small, DIM, &log::path());
    let text = fs::read_to_string(&log::path()).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    for (i, l) in lines.iter().skip(lines.len().saturating_sub(5)).enumerate() {
        top.print(20, 136 + i as i32 * 15, Font::Small, Color::WHITE, l);
    }

    if let Some((tex, rects)) = &t.atlas {
        if let Ok(mut f) = g2d::begin(Screen::Bottom) {
            f.rect(0.0, 0.0, 320.0, 240.0, BG, 255);
            f.image_scaled(tex, g2d::rect(0, 0, 128, 128), 32.0, 40.0, 128.0, 128.0);
            for (i, r) in rects.iter().enumerate() {
                let x = 180.0 + (i % 4) as f32 * 34.0;
                let y = 40.0 + (i / 4) as f32 * 34.0;
                f.image_part(tex, *r, x, y);
            }
            let _ = f.end();
        }
        Screen::Bottom.print(32, 176, Font::Small, DIM, "The atlas, and each picture drawn from it");
    } else {
        Screen::Bottom.print(8, 8, Font::Small, DIM, "X builds an atlas.");
    }
}

/// Twelve small pictures made in code, packed into one texture.
fn build_atlas() -> aurora::Result<(Texture, Vec<Rect>)> {
    let mut atlas = Atlas::new(128, 128)?;
    let mut rects = Vec::new();
    for i in 0..12i32 {
        let size = 32 - (i % 4) * 4;
        let hue = [Color::rgb(232, 116, 116), Color::rgb(116, 173, 232), Color::rgb(161, 193, 129), Color::rgb(222, 193, 132)][(i % 4) as usize];
        let mut px = vec![Color(0); (size * size) as usize];
        for y in 0..size {
            for x in 0..size {
                let (dx, dy) = (x * 2 - size + 1, y * 2 - size + 1);
                let inside = if i / 4 == 0 { dx * dx + dy * dy <= size * size } else if i / 4 == 1 { true } else { dx.abs() + dy.abs() <= size };
                if inside {
                    px[(y * size + x) as usize] = Color(hue.0 | 0xFF00_0000);
                }
            }
        }
        rects.push(atlas.add(&px, size, size).ok_or(aurora::Error("the atlas is full".into()))?);
    }
    Ok((atlas.build()?, rects))
}

const FRUIT: [&str; 14] = [
    "Apple", "Banana", "Cherry", "Date", "Elderberry", "Fig", "Grape", "Honeydew", "Kiwi", "Lemon", "Mango", "Nectarine", "Orange", "Pear",
];

fn controls(c: &mut Controls) {
    let theme = if c.light { Theme::light() } else { Theme::system() };
    let ui = Ui::with_theme(Screen::Bottom, theme);
    ui.clear();
    ui.tabs(&["Buttons", "List", "Message", "Keys"], &mut c.tab);
    match c.tab {
        0 => {
            if ui.button(16, 40, 136, 36, "Tap me") {
                c.taps += 1;
            }
            if ui.button_primary(168, 40, 136, 36, "Main choice") {
                c.taps += 10;
            }
            ui.toggle(16, 86, 288, "Sound", &mut c.sound);
            ui.toggle(16, 120, 288, "Light theme", &mut c.light);
            ui.note(16, 160, &format!("Volume {}%", (c.volume * 100.0) as i32));
            ui.slider(28, 174, 264, &mut c.volume);
            ui.progress(16, 210, 288, 12, c.volume);
        }
        1 => {
            if let Some(i) = c.list.show(&ui, 16, 38, 288, 192, &FRUIT) {
                c.picked = format!("Picked {}", FRUIT[i]);
            }
        }
        3 => {
            ui.centered(44, Font::Regular, "Type with the stylus; B deletes.");
            if ui.button_primary(40, 72, 240, 36, "Your name")
                && let Some(n) = ui::keyboard_with(&theme, "Your name", &c.name, ui::Kind::Text, Some(24))
            {
                c.name = n;
            }
            if ui.button(40, 120, 240, 36, "A password")
                && let Some(p) = ui::keyboard_with(&theme, "A password (not saved)", "", ui::Kind::Password, Some(32))
            {
                c.password = p;
            }
            if ui.button(40, 168, 240, 36, "A port number")
                && let Some(p) = ui::keyboard_with(&theme, "Port, 1 to 65535", &c.port, ui::Kind::Number, Some(5))
            {
                c.port = p;
            }
        }
        _ => {
            ui.centered(60, Font::Regular, "A message box waits for a choice.");
            if ui.button_primary(60, 100, 200, 40, "Delete save...") {
                let i = ui::message_with(
                    &theme,
                    "Delete your save?",
                    "Your 3 stars and best time on every level will be gone. This can't be undone.",
                    &["Delete", "Keep"],
                );
                c.answer = format!("You chose {}", ["Delete", "Keep"][i]);
            }
            if ui.button(60, 152, 200, 36, "Just a note") {
                ui::message_with(&theme, "Saved", "Your game was saved.", &[]);
                c.answer = "Closed the note".into();
            }
        }
    }
    let top = Screen::Top;
    let lines = [
        format!("Taps: {}", c.taps),
        format!("Sound {}, {} theme", if c.sound { "on" } else { "off" }, if c.light { "light" } else { "dark" }),
        format!("Volume {:.2}", c.volume),
        format!("List: {} (row {}, Up/Down and A work too)", if c.picked.is_empty() { "nothing yet" } else { &c.picked }, c.list.selected + 1),
        format!("Message: {}", if c.answer.is_empty() { "not shown yet" } else { &c.answer }),
        format!("Name: {}", if c.name.is_empty() { "-" } else { &c.name }),
        format!("Password: {} characters, {}", c.password.chars().count(), if c.password.is_empty() { "none yet".into() } else { format!("starts with {}", c.password.chars().next().unwrap()) }),
        format!("Port: {}", match c.port.parse::<u16>() { Ok(p) if p > 0 => format!("{p}"), _ if c.port.is_empty() => "-".into(), _ => format!("{} is not a port", c.port) }),
    ];
    for (i, l) in lines.iter().enumerate() {
        top.print(20, 46 + i as i32 * 21, Font::Regular, Color::WHITE, l);
    }
}

fn server(s: &mut Server, down: Keys) {
    let ui = Ui::new(Screen::Bottom);
    ui.clear();
    let running = s.listener.is_some();
    if ui.button_primary(60, 24, 200, 40, if running { "Stop server" } else { "Start server" }) || down.contains(Keys::A) {
        if running {
            *s = Server { clients: s.clients, ..Default::default() };
        } else {
            s.error.clear();
            match net::TcpListener::bind(PORT) {
                Ok(l) => s.listener = Some(l),
                Err(e) => s.error = e.0,
            }
        }
    }
    if let Some(l) = &s.listener
        && s.client.is_none()
    {
        match l.try_accept() {
            Ok(Some((mut c, from))) => {
                s.clients += 1;
                s.lines.push(format!("{from} connected"));
                let _ = c.write_all(b"Hello from the 3DS. Type a line and it comes back in capitals; bye ends.\n");
                s.client = Some((c, from));
            }
            Ok(None) => {}
            Err(e) => s.error = e.0,
        }
    }
    let mut end = false;
    if let Some((c, from)) = &mut s.client {
        let mut buf = [0u8; 256];
        match c.try_read(&mut buf) {
            Ok(Some(0)) => {
                s.lines.push(format!("{from} left"));
                end = true;
            }
            Ok(Some(n)) => s.pending.extend_from_slice(&buf[..n]),
            Ok(None) => {}
            Err(e) => {
                s.lines.push(format!("{e}"));
                end = true;
            }
        }
        while let Some(i) = s.pending.iter().position(|&b| b == b'\n') {
            let line: Vec<u8> = s.pending.drain(..=i).collect();
            let text = String::from_utf8_lossy(&line).trim().to_string();
            if text == "bye" {
                let _ = c.write_all(b"Bye!\n");
                s.lines.push(format!("{from} said bye"));
                end = true;
                break;
            }
            let _ = c.write_all(format!("{}\n", text.to_uppercase()).as_bytes());
            s.lines.push(format!("> {text}"));
        }
    }
    if end {
        s.client = None;
        s.pending.clear();
    }
    let n = s.lines.len();
    if n > 7 {
        s.lines.drain(..n - 7);
    }

    let state = match (&s.listener, &s.client) {
        (None, _) => "Not listening".into(),
        (Some(_), None) => format!("Waiting on port {PORT}"),
        (Some(_), Some((_, from))) => format!("{from} is connected"),
    };
    ui.centered(84, Font::Regular, &state);
    ui.centered(108, Font::Small, &format!("{} client{} so far", s.clients, if s.clients == 1 { "" } else { "s" }));
    if !s.error.is_empty() {
        for (i, l) in ui::wrap(&s.error, Font::Small, 288).iter().enumerate() {
            ui.centered(136 + i as i32 * 14, Font::Small, l);
        }
    }

    let top = Screen::Top;
    let addr = net::address().unwrap_or_else(|| "(joins Wi-Fi when started)".into());
    top.print(20, 46, Font::Regular, Color::WHITE, "A or the button: start or stop listening");
    top.print(20, 68, Font::Regular, system::accent(), &format!("nc {addr} {PORT}"));
    for (i, l) in s.lines.iter().enumerate() {
        top.print(20, 96 + i as i32 * 17, Font::Small, Color::WHITE, l);
    }
}
