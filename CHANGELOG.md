# Changelog

## 0.0.5

An on-screen keyboard.

- `ui::keyboard(prompt, text, kind)`: asks for text on the bottom screen and
  returns it when Done (or START) is pressed, or None for Cancel.
  `ui::keyboard_with` takes a theme and a longest length too.
- `ui::Kind::Text` has letters, a `123` page and a `#+=` page; shift is for
  one letter, and a double tap keeps capitals on. `Kind::Password` shows
  stars, with the last letter typed for a moment. `Kind::Number` is a large
  pad of digits, `.` and `-`.
- B deletes, and holding it or the delete key keeps deleting.
- The tour's Controls page has a Keys tab for all of these.

## 0.0.4

Servers.

- `net::TcpListener`: `bind(port)` keeps a port open between clients;
  `try_accept()` returns a client or nothing without waiting, so the screens
  keep going, and `accept()` waits for one. AuroraOS has one TCP connection
  at a time, so it takes one client at a time and listens again once that
  client's connection is dropped.
- `net::accept_one` uses it, and stops listening after its one client.
- The tour has a Server page: start it, run `nc <3DS address> 7777` on a
  computer, and lines come back in capitals.

## 0.0.3

Ready-made controls for the bottom screen.

- `aurora::ui`: `Ui` draws buttons, toggles, tabs, a slider and a progress
  bar, and works them with the stylus, in a `Theme` (the dark system one or
  a light one, both following the user's accent colour).
- `ui::List`: a scrolling list you tap, drag or move through with Up, Down
  and A, with a scrollbar.
- `ui::message()`: a box over the dimmed screen with a title, wrapped text
  and up to three buttons; A picks the first and B the last.
- The tour has a Controls page for all of these.

## 0.0.2

Tools for finding out where memory goes.

- `system::heap()`: memory used and free, shown as "3.2 MB used, 12.8 MB
  free"; `system::Bytes` formats sizes the same way.
- Running out of memory now says what the app asked for and how much was
  left, instead of only "memory allocation of N bytes failed".
- `log!` and `aurora::log`: lines in the app's `log.txt`, with the time and
  memory in use, written straight to the card so they survive a crash. They
  still work with no memory left, and panics are logged once a log exists.
- `g2d::Atlas`: packs many small pictures into one texture, each with a
  1-pixel edge so smoothing doesn't blend in its neighbours.
- The tour has a Memory page for all of these.

## 0.0.1

The first release.

- `aurora`: `app_loop`, `Screen` drawing (shapes, gradients, text in five
  fonts, images), `Image` (PNG, JPEG, BMP), buttons, touch, Circle Pad and
  C-stick, `print!`/`println!`, and `aurora::Error`.
- `aurora::fs`: files and folders on the SD card and in romfs.
- `aurora::sound` and `aurora::music`: WAV sounds and streamed `.qoa` music.
- `aurora::net`: Wi-Fi, DNS, ping, HTTP and HTTPS, downloads, streams, TCP
  and UDP.
- `aurora::system`: date and time, battery, model, user settings, power.
- `aurora::g3d`: meshes, glTF and .g3d models, animation, textures, light,
  stereoscopic 3D and collision.
- `aurora::g2d`: GPU sprites, sheets, tilemaps, layers and a camera;
  `texture_from_pixels` for textures made in code.
- `aurora::math`, `aurora::camera`, `aurora::console`, and the raw C API in
  `aurora::sys`.
- `tools/aurora-rs.py`: `new` and `build`, with icons and romfs.
- Examples: `hello`, `tour` and `gpu`.

Tested on an Old 3DS running AuroraOS Beta 9.
