<p align="center"><img src="assets/logo.png" width="700" alt="Aurora RS"></p>

# aurora-rs

Write apps for [AuroraOS](https://github.com/TeamAuroraOS/AuroraOS) in Rust.

```rust
#![no_std]

use aurora::*;

aurora::main!(main);

fn main() {
    while app_loop() {
        if keys_down().contains(Keys::START) {
            break;
        }
        Screen::Top.clear(Color::BLACK);
        Screen::Top.print(10, 10, Font::Title, Color::WHITE, "Hello from Rust!");
        Screen::Top.print(10, 220, Font::Small, Color::WHITE, &format!("{} fps", fps()));
    }
}
```

Your Rust code is linked with the AuroraOS SDK's C runtime, the same one
`sdk/aurcc.py` uses for C apps, so everything the OS gives C apps is there
underneath, and the result is an ordinary `AURC` app for `SD:/Aurora/Apps/C`.
It builds on **stable Rust**: no nightly, and no changes to AuroraOS.

Apps are `#![no_std]` with `alloc`, so `Vec`, `String`, `Box`, `Arc`,
`format!` and the rest of `core` and `alloc` work, and memory comes from the
runtime's 16 MB heap. `print!` and `println!` write to the on-screen console.
A panic shows its message and where it happened, then waits for A.

## What's in the crate

| | |
|--|--|
| `aurora::*` | `app_loop()`, `fps()`, `delta()`, `millis()`; `Screen` with every drawing call (pixels, rectangles, rounded and see-through ones, gradients, lines, circles, triangles, text in five fonts, images, the framebuffer); `Image` (PNG, JPEG, BMP); `Keys`, `keys_down()`/`held()`/`up()`, `touch()`, `circle_pad()`, `c_stick()`; `print!`, `println!` |
| `aurora::fs` | `read`, `write`, `read_to_string`, `read_dir`, `create_dir`, `remove_file`, `remove_dir`, `rename`, `exists`, and `File` for a piece at a time, on the SD card and in romfs |
| `aurora::sound` | `Sound::load("romfs:/jump.wav")`, `play()`, `play_volume()`, a looping music voice |
| `aurora::music` | streamed `.qoa` songs: play, pause, fade, seek, loop points |
| `aurora::net` | joining Wi-Fi, `resolve`, `ping`, HTTP and HTTPS `get`/`post`/`request`, `download` of any size with progress, `Stream` for big replies, `TcpStream`, `TcpListener` for a server, `UdpSocket` |
| `aurora::system` | the date and time, the battery, Old or New 3DS, the user's name, language and accent colour, power off and reboot, the app's folder, memory used and free (`heap()`) |
| `aurora::log` | `log!` lines in the app's `log.txt` that survive a crash |
| `aurora::ui` | ready-made controls on the bottom screen in a light or dark `Theme`: buttons, toggles, tabs, a slider, a progress bar, a scrolling `List`, `message()` boxes, and a `keyboard()` for text, passwords and numbers |
| `aurora::g3d` | 3D on the top screen: `Mesh` (cubes, boxes, planes, spheres, your own triangles), glTF and .g3d `Model`s with their nodes, `Animator` for skins and clips, `Texture`s and render targets, light, a HUD on top, stereoscopic 3D, and collision (`World` rays, ground, and a walking `Body`) |
| `aurora::g2d` | 2D drawn by the GPU on either screen: images, `Atlas`es, `Sprite`s that turn, scale, flip and tint, `Sheet`s and `Anim`s, `Tilemap`s, layers, additive blending, a scrolling and zooming camera, shapes and text |
| `aurora::math` | `Vec3`, `Mat4`, and `sin`, `cos`, `sqrt` and the other float functions `core` leaves out |
| `aurora::camera` | the front and back cameras: frames, drawing them, saving a .bmp |
| `aurora::console` | where the console is, its colours, and the cursor |
| `aurora::sys` | the raw C API, for anything the safe modules don't cover |

Errors are `aurora::Error`, which says what failed and why ("cannot read
/no/such/file: No such file or directory").

A frame borrows what it draws, so the compiler won't let a mesh or texture be
freed before the frame that uses it is drawn:

```rust
let mut frame = g3d::begin(&camera)?;
frame.draw(&cube, &Mat4::rotate_y(spin));
frame.text(Font::Small, 8.0, 8.0, Color::WHITE, "HUD"); // 2D on top
frame.end()?;
```

**Status: young.** It runs on a real Old 3DS (AuroraOS Beta 9). Not covered
yet: video, JSON and Aurora Menu plugins; `aurora::sys` is the way to them
until then.

**Versions.** The current release is **0.0.5**; the SDK grows a step at a
time, and what changed in each is in [CHANGELOG.md](CHANGELOG.md). A new app
depends on the release it was made with:

```toml
aurora = { git = "https://github.com/Belligerently/aurora-rs", tag = "v0.0.5" }
```

Change the tag to move an app to a newer release, then run `cargo update -p aurora`.

## Setting up

You need:

- Rust 1.89 or newer, with the ARMv5TE target:
  `rustup target add armv5te-unknown-linux-gnueabi`
- devkitARM (`arm-none-eabi-gcc` on `PATH`) and Python 3.9 or newer, as for
  the AuroraOS C SDK
- a checkout of [AuroraOS](https://github.com/TeamAuroraOS/AuroraOS), for the
  SDK runtime

## Making an app

```sh
python3 tools/aurora-rs.py new MyGame
python3 tools/aurora-rs.py build MyGame --aurora ~/AuroraOS    # MyGame.bin
```

Copy the `.bin` to `SD:/Aurora/Apps/C/` and open it from the Home Menu. An
icon (`*.icon` or a 32x32 `icon.png`) and a `romfs/` folder in the app's folder
are picked up as with `aurcc.py`. `--aurora` can also come from `AURORA`.

Three examples:

- `examples/hello` bounces a square, shows the buttons you hold, and panics
  on SELECT so you can see what that looks like.
- `examples/tour` has seven pages (L and R): drawing with the stylus, the
  buttons, Circle Pad, C-stick and touchscreen, the system, files and the
  network (writing, reading and listing files, joining Wi-Fi, a ping and an
  HTTPS request), memory (the heap, the log, an atlas, and running out), and the ready-made
  controls (buttons, toggles, tabs, a slider, a list, message boxes and the
  keyboard), and a
  server on port 7777 that `nc` from a computer can talk to.
- `examples/gpu` walks a ball round a 3D world of crates (it collides and
  climbs) with a HUD and a label that follows the pyramid, while the bottom
  screen bounces hundreds of GPU sprites over a tilemap and sets off
  animated sparks where you touch. Its textures are drawn in code, so it
  needs no files.

```sh
python3 tools/aurora-rs.py build examples/tour --aurora ~/AuroraOS -o RustTour.bin
```

## How it works

The 3DS runs apps on its ARM9, an ARM946E-S (ARMv5TE). Rust has no target for
AuroraOS, but its prebuilt `armv5te-unknown-linux-gnueabi` library is plain
ARMv5TE code, and an app that uses only `core` and `alloc` never touches
anything Linux-specific. `.cargo/config.toml` builds for that target with
`target-cpu=arm946e-s` and static relocation; `tools/aurora-rs.py` builds the
crate as a static library, then uses `aurcc.py`'s own code to link it with the
runtime, the linker script and the app header.

The `aurora` crate supplies what a `no_std` program needs from the platform:
an allocator over `malloc`, the panic handler, and the C `main` (through
`aurora::main!`). Apps abort on panic, so it also defines the three unwinding
routines that Rust's prebuilt library names, which keeps GCC's unwinder out.
ARMv5TE has no atomic instructions, and Rust's Linux library would do atomics
through the Linux kernel; an app runs on one core with interrupts masked, so
the crate's own `__sync_*` routines do them as plain reads and writes.

devkitARM's C makes enums as small as their values allow (`Screen` is one
byte), where Rust's Linux build uses four. Calls don't mind, since small
arguments travel in a register either way, but a C struct with an enum in it
needs the C size on the Rust side.

## License

GPL-3.0, the same as AuroraOS, whose SDK runtime every app links (see
`LICENSE`).
